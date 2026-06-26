use serde::Serialize;

use crate::{models::manifest::ModelManifest, moe::quant_policy::QuantizationPolicy};

#[derive(Debug, Clone, Serialize)]
pub struct MemoryPlan {
    pub model_id: String,
    pub policy: String,
    pub context_size: u32,
    pub estimated_weights_gb: f32,
    pub estimated_kv_cache_gb: f32,
    pub expert_cache_gb: f32,
    pub total_estimated_gb: f32,
    pub target_max_memory_gb: f32,
    pub risk_swap: bool,
    pub recommendations: Vec<String>,
}

pub struct MemoryPlanner;

impl MemoryPlanner {
    pub fn estimate(model: &ModelManifest, policy: &QuantizationPolicy, context_size: u32) -> MemoryPlan {
        let bits = match policy.name.as_str() {
            "quality" => 4.5,
            "balanced" => 3.2,
            "low_memory" => 2.55,
            "experimental_ultra_low" => 1.8,
            _ => 4.0,
        };
        let weights_gb = (model.model.total_parameters as f64 * bits / 8.0 / 1_000_000_000.0) as f32;
        let kv_cache_gb = ((context_size as f32 / 8192.0)
            * (model.model.layers as f32)
            * (model.model.hidden_size as f32)
            * 2.0
            * 2.0
            / 1_000_000_000.0)
            .max(1.0);
        let expert_cache_gb = if model.memory.expert_cache {
            model.memory.expert_cache_gb as f32
        } else {
            0.0
        };
        let total = weights_gb + kv_cache_gb + expert_cache_gb + model.memory.reserve_system_memory_gb as f32;
        let target = model.memory.target_max_memory_gb as f32;
        let risk_swap = total > target || model.model.total_parameters > 200_000_000_000;
        let mut recommendations = Vec::new();

        if model.model.total_parameters > 200_000_000_000 {
            recommendations.push("This is a 284B total MoE model; do not size it as a dense 13B model.".to_string());
        }
        if total > target {
            recommendations.push("Use a smaller GGUF, lower context to 4096, reduce expert_cache_gb, or enable SSD offload.".to_string());
        }
        if context_size > 8192 {
            recommendations.push("Start with context 4096 or 8192 on 128 GB unified memory, then scale cautiously.".to_string());
        }

        MemoryPlan {
            model_id: model.model.id.clone(),
            policy: policy.name.clone(),
            context_size,
            estimated_weights_gb: weights_gb,
            estimated_kv_cache_gb: kv_cache_gb,
            expert_cache_gb,
            total_estimated_gb: total,
            target_max_memory_gb: target,
            risk_swap,
            recommendations,
        }
    }
}
