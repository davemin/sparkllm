use serde::{Deserialize, Serialize};

use crate::errors::{Result, SparkError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerPolicy {
    pub first_layers: String,
    pub middle_layers: String,
    pub last_layers: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantizationPolicy {
    pub name: String,
    pub routed_experts: String,
    pub frequent_experts: String,
    pub rare_experts: String,
    pub router: String,
    pub attention: String,
    pub shared_expert: String,
    pub embeddings: String,
    pub lm_head: String,
    pub norms: String,
    pub protected_components: Vec<String>,
    pub layer_policy: LayerPolicy,
}

impl QuantizationPolicy {
    pub fn named(name: &str) -> Result<Self> {
        match name {
            "quality" => Ok(Self::new(name, "q4_k_m", "q5_k_m", "q3_k_m", "q8_0", "q8_0", "q5_k_m")),
            "balanced" => Ok(Self::new(name, "q3_k_m", "q4_k_m", "iq2_xs", "q8_0", "q6_k", "q4_k_m")),
            "low_memory" => Ok(Self::new(name, "iq2_xs", "q3_k_m", "iq1_m", "q8_0", "q6_k", "q4_k_m")),
            "experimental_ultra_low" => Ok(Self::new(name, "iq1_m", "iq2_xs", "iq1_s", "q8_0", "q5_k_m", "iq2_xs")),
            other => Err(SparkError::QuantizationNotAvailable(other.to_string())),
        }
    }

    pub fn all() -> Vec<Self> {
        ["quality", "balanced", "low_memory", "experimental_ultra_low"]
            .iter()
            .filter_map(|name| Self::named(name).ok())
            .collect()
    }

    fn new(
        name: &str,
        routed_experts: &str,
        frequent_experts: &str,
        rare_experts: &str,
        router: &str,
        attention: &str,
        shared_expert: &str,
    ) -> Self {
        Self {
            name: name.to_string(),
            routed_experts: routed_experts.to_string(),
            frequent_experts: frequent_experts.to_string(),
            rare_experts: rare_experts.to_string(),
            router: router.to_string(),
            attention: attention.to_string(),
            shared_expert: shared_expert.to_string(),
            embeddings: "q8_0".to_string(),
            lm_head: "q8_0".to_string(),
            norms: "fp16".to_string(),
            protected_components: vec![
                "router".to_string(),
                "attention".to_string(),
                "embeddings".to_string(),
                "lm_head".to_string(),
                "norms".to_string(),
            ],
            layer_policy: LayerPolicy {
                first_layers: "q4_k_m".to_string(),
                middle_layers: routed_experts.to_string(),
                last_layers: "q4_k_m".to_string(),
            },
        }
    }
}
