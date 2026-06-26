use async_trait::async_trait;
use futures_util::{stream, StreamExt};

use crate::{
    backend::{process, BackendCompletion, InferenceBackend},
    errors::{Result, SparkError},
    openai::types::{ChatCompletionRequest, CompletionRequest, Usage},
    runtime::config::BackendConfig,
};

#[derive(Debug, Clone)]
pub struct LlamaCppBackend {
    config: BackendConfig,
}

impl LlamaCppBackend {
    pub fn new(config: BackendConfig) -> Self {
        Self { config }
    }

    fn model_path(&self) -> Result<String> {
        self.config.model_path.clone().ok_or_else(|| {
            SparkError::BackendNotFound(
                "backend.model_path is required for llama.cpp backend".to_string(),
            )
        })
    }

    fn chat_to_prompt(request: &ChatCompletionRequest) -> String {
        request
            .messages
            .iter()
            .map(|message| format!("{}: {}", message.role, message.content))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[async_trait]
impl InferenceBackend for LlamaCppBackend {
    fn name(&self) -> &'static str {
        "llamacpp"
    }

    async fn chat(&self, request: ChatCompletionRequest) -> Result<BackendCompletion> {
        let prompt = Self::chat_to_prompt(&request);
        let completion = CompletionRequest {
            model: request.model,
            prompt,
            temperature: request.temperature,
            top_p: request.top_p,
            top_k: request.top_k,
            max_tokens: request.max_tokens,
            stream: false,
        };
        self.complete(completion).await
    }

    async fn complete(&self, request: CompletionRequest) -> Result<BackendCompletion> {
        let model_path = self.model_path()?;
        let mut args = vec![
            "-m".to_string(),
            model_path,
            "-p".to_string(),
            request.prompt.clone(),
            "-n".to_string(),
            request.max_tokens.unwrap_or(1024).to_string(),
            "--temp".to_string(),
            request.temperature.unwrap_or(0.6).to_string(),
            "--top-p".to_string(),
            request.top_p.unwrap_or(0.95).to_string(),
        ];
        if self.config.mmap {
            args.push("--mmap".to_string());
        }
        if let Some(gpu_layers) = self.config.gpu_layers {
            args.push("-ngl".to_string());
            args.push(gpu_layers.to_string());
        }
        let text = process::run_command(&self.config.llama_cpp_binary, &args).await?;
        let prompt_tokens = request.prompt.split_whitespace().count() as u32;
        let completion_tokens = text.split_whitespace().count() as u32;
        Ok(BackendCompletion {
            text,
            usage: Usage {
                prompt_tokens,
                completion_tokens,
                total_tokens: prompt_tokens + completion_tokens,
            },
        })
    }

    async fn stream_chat(
        &self,
        request: ChatCompletionRequest,
    ) -> Result<futures_util::stream::BoxStream<'static, Result<String>>> {
        let completion = self.chat(request).await?;
        let chunks = completion
            .text
            .split_whitespace()
            .map(|word| Ok(format!("{} ", word)))
            .collect::<Vec<_>>();
        Ok(stream::iter(chunks).boxed())
    }
}
