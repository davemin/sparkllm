use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;

#[derive(Debug, Default)]
pub struct RuntimeMetrics {
    requests: AtomicU64,
    prompt_tokens: AtomicU64,
    completion_tokens: AtomicU64,
    first_token_ms: AtomicU64,
    total_latency_ms: AtomicU64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MetricsSnapshot {
    pub requests: u64,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub first_token_ms: u64,
    pub total_latency_ms: u64,
    pub tokens_per_second: f32,
}

impl RuntimeMetrics {
    pub fn record(&self, prompt_tokens: u32, completion_tokens: u32, total_latency_ms: u64) {
        self.requests.fetch_add(1, Ordering::Relaxed);
        self.prompt_tokens.fetch_add(prompt_tokens as u64, Ordering::Relaxed);
        self.completion_tokens.fetch_add(completion_tokens as u64, Ordering::Relaxed);
        self.total_latency_ms.fetch_add(total_latency_ms, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> MetricsSnapshot {
        let completion_tokens = self.completion_tokens.load(Ordering::Relaxed);
        let total_latency_ms = self.total_latency_ms.load(Ordering::Relaxed);
        let tokens_per_second = if total_latency_ms > 0 {
            completion_tokens as f32 / (total_latency_ms as f32 / 1000.0)
        } else {
            0.0
        };
        MetricsSnapshot {
            requests: self.requests.load(Ordering::Relaxed),
            prompt_tokens: self.prompt_tokens.load(Ordering::Relaxed),
            completion_tokens,
            first_token_ms: self.first_token_ms.load(Ordering::Relaxed),
            total_latency_ms,
            tokens_per_second,
        }
    }
}
