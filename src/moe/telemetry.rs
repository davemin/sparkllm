use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize)]
pub struct MoeTelemetry {
    pub expert_cache_hits: u64,
    pub expert_cache_misses: u64,
    pub expert_miss_rate: f32,
}
