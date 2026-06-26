use std::sync::Arc;

use crate::{
    backend::{llamacpp::LlamaCppBackend, mock::MockBackend, InferenceBackend},
    models::registry::ModelRegistry,
    runtime::config::SparkConfig,
    server::rate_limit::RateLimiter,
    telemetry::metrics::RuntimeMetrics,
};

#[derive(Clone)]
pub struct AppState {
    pub config: SparkConfig,
    pub registry: Arc<ModelRegistry>,
    pub backend: Arc<dyn InferenceBackend>,
    pub metrics: Arc<RuntimeMetrics>,
    pub rate_limiter: Option<Arc<RateLimiter>>,
}

impl AppState {
    pub fn new(config: SparkConfig, registry: ModelRegistry) -> Self {
        let backend: Arc<dyn InferenceBackend> = match config.backend.kind.as_str() {
            "llamacpp" => Arc::new(LlamaCppBackend::new(config.backend.clone())),
            _ => Arc::new(MockBackend),
        };
        let rate_limiter = config
            .security
            .rate_limit_per_minute
            .map(|limit| Arc::new(RateLimiter::new(limit)));
        Self {
            config,
            registry: Arc::new(registry),
            backend,
            metrics: Arc::new(RuntimeMetrics::default()),
            rate_limiter,
        }
    }

    pub fn mock(config: SparkConfig) -> Self {
        let rate_limiter = config.security.rate_limit_per_minute.map(|limit| Arc::new(RateLimiter::new(limit)));
        Self {
            config,
            registry: Arc::new(ModelRegistry::default()),
            backend: Arc::new(MockBackend),
            metrics: Arc::new(RuntimeMetrics::default()),
            rate_limiter,
        }
    }
}
