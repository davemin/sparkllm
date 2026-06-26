use std::net::SocketAddr;

use clap::{Parser, Subcommand};

use crate::{
    backend::InferenceBackend,
    errors::{Result, SparkError},
    models::{downloader, registry::ModelRegistry},
    moe::{planner::MemoryPlanner, quant_policy::QuantizationPolicy},
    openai::types::{ChatCompletionRequest, ChatMessage},
    runtime::{config::SparkConfig, hardware, paths},
    server::{app_state::AppState, router},
};

#[derive(Debug, Parser)]
#[command(name = "sparkllm")]
#[command(about = "Local OpenAI-compatible LLM runtime for NVIDIA DGX Spark / GB10")]
pub struct Cli {
    #[arg(long, global = true, env = "SPARKLLM_CONFIG", default_value = "configs/sparkllm.example.toml")]
    pub config: String,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Serve,
    Run {
        model: String,
        prompt: String,
        #[arg(long)]
        system: Option<String>,
        #[arg(long)]
        temperature: Option<f32>,
        #[arg(long = "max-tokens")]
        max_tokens: Option<u32>,
        #[arg(long)]
        ctx: Option<u32>,
    },
    List,
    Models,
    Pull {
        model: String,
    },
    Ps,
    Stop,
    Rm {
        model: String,
    },
    Benchmark {
        model: String,
    },
    Doctor,
    Policy {
        #[command(subcommand)]
        command: PolicyCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum PolicyCommand {
    List,
    Plan {
        model: String,
        #[arg(long, default_value = "low_memory")]
        policy: String,
        #[arg(long, default_value_t = 8192)]
        ctx: u32,
    },
}

pub async fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Serve => serve(&cli.config).await,
        Command::Run {
            model,
            prompt,
            system,
            temperature,
            max_tokens,
            ctx,
        } => run_prompt(&cli.config, model, prompt, system, temperature, max_tokens, ctx).await,
        Command::List => list_installed(&cli.config),
        Command::Models => list_models(&cli.config),
        Command::Pull { model } => pull_model(&cli.config, &model),
        Command::Ps => {
            println!("sparkllm does not keep a daemon process table yet. Use your process manager or `ps aux | grep sparkllm`.");
            Ok(())
        }
        Command::Stop => {
            println!("No managed daemon to stop in this build. Stop the foreground `sparkllm serve` process.");
            Ok(())
        }
        Command::Rm { model } => remove_model(&cli.config, &model),
        Command::Benchmark { model } => benchmark(&cli.config, &model).await,
        Command::Doctor => doctor(&cli.config),
        Command::Policy { command } => match command {
            PolicyCommand::List => {
                for policy in QuantizationPolicy::all() {
                    println!("{}: routed_experts={}, attention={}, router={}", policy.name, policy.routed_experts, policy.attention, policy.router);
                }
                Ok(())
            }
            PolicyCommand::Plan { model, policy, ctx } => policy_plan(&cli.config, &model, &policy, ctx),
        },
    }
}

async fn serve(config_path: &str) -> Result<()> {
    let config = SparkConfig::load(config_path)?;
    if config.server.host == "0.0.0.0" {
        tracing::warn!("server is bound to 0.0.0.0; require an API key and firewall rules for non-local use");
    }
    ensure_runtime_dirs(&config)?;
    let registry = ModelRegistry::load_from_dir(&config.paths.registry_dir)?;
    let state = AppState::new(config.clone(), registry);
    let addr: SocketAddr = format!("{}:{}", config.server.host, config.server.port)
        .parse()
        .map_err(|err| SparkError::Config(format!("invalid bind address: {}", err)))?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("sparkllm serving OpenAI-compatible API at http://{}/v1", addr);
    axum::serve(listener, router::build_router(state)).await.map_err(|err| SparkError::Internal(err.to_string()))
}

async fn run_prompt(
    config_path: &str,
    model: String,
    prompt: String,
    system: Option<String>,
    temperature: Option<f32>,
    max_tokens: Option<u32>,
    ctx: Option<u32>,
) -> Result<()> {
    let mut config = SparkConfig::load(config_path)?;
    if let Some(ctx) = ctx {
        config.runtime.context_size = ctx;
    }
    let registry = ModelRegistry::load_from_dir(&config.paths.registry_dir)?;
    let state = AppState::new(config, registry);
    let mut messages = Vec::new();
    if let Some(system) = system {
        messages.push(ChatMessage {
            role: "system".to_string(),
            content: system,
        });
    }
    messages.push(ChatMessage {
        role: "user".to_string(),
        content: prompt,
    });
    let completion = state
        .backend
        .chat(ChatCompletionRequest {
            model,
            messages,
            temperature,
            top_p: None,
            top_k: None,
            max_tokens,
            stream: false,
        })
        .await?;
    println!("{}", completion.text.trim());
    Ok(())
}

fn list_installed(config_path: &str) -> Result<()> {
    let config = SparkConfig::load(config_path)?;
    let dir = paths::ensure_dir(&config.paths.models_dir)?;
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        println!("{}", entry.file_name().to_string_lossy());
    }
    Ok(())
}

fn list_models(config_path: &str) -> Result<()> {
    let config = SparkConfig::load(config_path)?;
    let registry = ModelRegistry::load_from_dir(&config.paths.registry_dir)?;
    for model in registry.list() {
        println!("{} [{}] {}", model.model.id, model.model.architecture, model.model.repo);
    }
    Ok(())
}

fn pull_model(config_path: &str, id: &str) -> Result<()> {
    let config = SparkConfig::load(config_path)?;
    let registry = ModelRegistry::load_from_dir(&config.paths.registry_dir)?;
    let manifest = registry
        .get(id)
        .ok_or_else(|| SparkError::ModelNotFound(id.to_string()))?;
    let message = downloader::prepare_model_placeholder(manifest, &config.paths.models_dir)?;
    println!("{}", message);
    Ok(())
}

fn remove_model(config_path: &str, id: &str) -> Result<()> {
    let config = SparkConfig::load(config_path)?;
    let path = safe_model_dir(&config.paths.models_dir, id)?;
    if !path.exists() {
        return Err(SparkError::ModelNotFound(id.to_string()));
    }
    std::fs::remove_dir_all(&path)?;
    println!("removed {}", path.display());
    Ok(())
}

fn safe_model_dir(models_dir: &str, id: &str) -> Result<std::path::PathBuf> {
    if id.is_empty()
        || id.contains('/')
        || id.contains('\\')
        || id.contains("..")
        || id.starts_with('.')
    {
        return Err(SparkError::InvalidRequest(format!("invalid model id: {}", id)));
    }
    Ok(paths::expand_home(models_dir).join(id))
}

async fn benchmark(config_path: &str, model: &str) -> Result<()> {
    let config = SparkConfig::load(config_path)?;
    let registry = ModelRegistry::load_from_dir(&config.paths.registry_dir)?;
    let state = AppState::new(config, registry);
    let started = std::time::Instant::now();
    let completion = state
        .backend
        .chat(ChatCompletionRequest {
            model: model.to_string(),
            messages: vec![ChatMessage {
                role: "user".to_string(),
                content: "Return a short JSON object with a hello field.".to_string(),
            }],
            temperature: Some(0.1),
            top_p: Some(0.95),
            top_k: Some(40),
            max_tokens: Some(128),
            stream: false,
        })
        .await?;
    let elapsed = started.elapsed();
    println!("first_token_latency_ms: {}", elapsed.as_millis());
    println!("total_latency_ms: {}", elapsed.as_millis());
    println!("completion_tokens: {}", completion.usage.completion_tokens);
    println!(
        "tokens_per_second: {:.2}",
        completion.usage.completion_tokens as f32 / elapsed.as_secs_f32().max(0.001)
    );
    println!("response: {}", completion.text.trim());
    Ok(())
}

fn doctor(config_path: &str) -> Result<()> {
    let config = SparkConfig::load(config_path)?;
    let report = hardware::doctor(&config.backend.llama_cpp_binary);
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

fn policy_plan(config_path: &str, model_id: &str, policy_name: &str, ctx: u32) -> Result<()> {
    let config = SparkConfig::load(config_path)?;
    let registry = ModelRegistry::load_from_dir(&config.paths.registry_dir)?;
    let model = registry
        .get(model_id)
        .ok_or_else(|| SparkError::ModelNotFound(model_id.to_string()))?;
    let policy = QuantizationPolicy::named(policy_name)?;
    let plan = MemoryPlanner::estimate(model, &policy, ctx);
    println!("{}", serde_json::to_string_pretty(&plan)?);
    Ok(())
}

fn ensure_runtime_dirs(config: &SparkConfig) -> Result<()> {
    paths::ensure_dir(&config.paths.models_dir)?;
    paths::ensure_dir(&config.paths.cache_dir)?;
    paths::ensure_dir(&config.paths.offload_dir)?;
    paths::ensure_dir(&config.paths.logs_dir)?;
    Ok(())
}
