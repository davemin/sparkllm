use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelManifest {
    pub model: ModelInfo,
    pub runtime: ModelRuntime,
    pub memory: ModelMemory,
    pub quantization: ModelQuantization,
    pub server: ModelServer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub family: String,
    pub source: String,
    pub repo: String,
    pub architecture: String,
    pub total_parameters: u64,
    pub active_parameters_per_token: u64,
    pub layers: u32,
    pub routed_experts: u32,
    pub experts_per_token: u32,
    pub shared_experts: u32,
    pub hidden_size: u32,
    pub moe_intermediate_size: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRuntime {
    pub backend: String,
    pub context_size: u32,
    pub max_tokens: u32,
    pub temperature: f32,
    pub top_p: f32,
    pub stream: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelMemory {
    pub unified_memory_gb: u32,
    pub target_max_memory_gb: u32,
    pub reserve_system_memory_gb: u32,
    pub mmap: bool,
    pub expert_cache: bool,
    pub expert_cache_gb: u32,
    pub allow_ssd_offload: bool,
    pub offload_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelQuantization {
    pub policy: String,
    pub routed_experts: String,
    pub frequent_experts: String,
    pub rare_experts: String,
    pub router: String,
    pub attention: String,
    pub shared_expert: String,
    pub embeddings: String,
    pub lm_head: String,
    pub norms: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelServer {
    pub openai_compatible: bool,
    pub host: String,
    pub port: u16,
}
