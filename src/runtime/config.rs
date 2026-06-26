use std::{fs, net::IpAddr, path::Path};

use serde::{Deserialize, Serialize};

use crate::errors::{Result, SparkError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SparkConfig {
    pub server: ServerConfig,
    pub runtime: RuntimeConfig,
    pub backend: BackendConfig,
    pub paths: PathConfig,
    pub security: SecurityConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeConfig {
    pub default_model: String,
    pub context_size: u32,
    pub max_tokens: u32,
    pub temperature: f32,
    pub top_p: f32,
    pub top_k: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendConfig {
    pub kind: String,
    pub llama_cpp_binary: String,
    pub llama_server_binary: String,
    pub model_path: Option<String>,
    pub gpu_layers: Option<i32>,
    pub mmap: bool,
    pub endpoint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathConfig {
    pub models_dir: String,
    pub cache_dir: String,
    pub offload_dir: String,
    pub logs_dir: String,
    pub registry_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub rate_limit_per_minute: Option<u32>,
    pub allow_remote_bind: bool,
}

impl Default for SparkConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "127.0.0.1".to_string(),
                port: 11435,
                api_key: None,
            },
            runtime: RuntimeConfig {
                default_model: "deepseek-v4-flash".to_string(),
                context_size: 8192,
                max_tokens: 4096,
                temperature: 0.6,
                top_p: 0.95,
                top_k: 40,
            },
            backend: BackendConfig {
                kind: "mock".to_string(),
                llama_cpp_binary: "llama-cli".to_string(),
                llama_server_binary: "llama-server".to_string(),
                model_path: None,
                gpu_layers: Some(-1),
                mmap: true,
                endpoint: None,
            },
            paths: PathConfig {
                models_dir: "~/.sparkllm/models".to_string(),
                cache_dir: "~/.sparkllm/cache".to_string(),
                offload_dir: "~/.sparkllm/offload".to_string(),
                logs_dir: "~/.sparkllm/logs".to_string(),
                registry_dir: "configs/models".to_string(),
            },
            security: SecurityConfig {
                rate_limit_per_minute: Some(60),
                allow_remote_bind: false,
            },
        }
    }
}

impl SparkConfig {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let raw = fs::read_to_string(path)?;
        let config: SparkConfig = toml::from_str(&raw)?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        let host: IpAddr = self
            .server
            .host
            .parse()
            .map_err(|_| SparkError::Config(format!("invalid server host {}", self.server.host)))?;
        if host.is_unspecified() && !self.security.allow_remote_bind {
            return Err(SparkError::Config(
                "host 0.0.0.0 requires security.allow_remote_bind = true".to_string(),
            ));
        }
        if self.runtime.context_size == 0 {
            return Err(SparkError::Config("context_size must be greater than zero".to_string()));
        }
        Ok(())
    }
}
