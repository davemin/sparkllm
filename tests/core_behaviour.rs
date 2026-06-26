use std::collections::HashSet;

use sparkllm::models::registry::ModelRegistry;
use sparkllm::moe::expert_cache::{ExpertCache, ExpertKey};
use sparkllm::moe::quant_policy::QuantizationPolicy;
use sparkllm::moe::planner::MemoryPlanner;

#[test]
fn model_registry_loads_deepseek_v4_flash_manifest() {
    let registry = ModelRegistry::load_from_dir("configs/models").expect("registry loads");
    let model = registry.get("deepseek-v4-flash").expect("model exists");

    assert_eq!(model.model.repo, "deepseek-ai/DeepSeek-V4-Flash");
    assert_eq!(model.model.total_parameters, 284_000_000_000);
    assert_eq!(model.model.active_parameters_per_token, 13_000_000_000);
    assert_eq!(model.model.routed_experts, 256);
}

#[test]
fn quantization_policy_protects_sensitive_moe_components() {
    let policy = QuantizationPolicy::named("low_memory").expect("policy exists");

    assert!(policy.protected_components.contains(&"router".to_string()));
    assert!(policy.protected_components.contains(&"attention".to_string()));
    assert_eq!(policy.routed_experts, "iq2_xs");
    assert_eq!(policy.embeddings, "q8_0");
    assert_eq!(policy.layer_policy.first_layers, "q4_k_m");
}

#[test]
fn expert_cache_uses_lru_without_evicting_pinned_experts() {
    let pinned = HashSet::from([ExpertKey { layer_id: 0, expert_id: 7 }]);
    let mut cache = ExpertCache::new(2, pinned);

    cache.insert(ExpertKey { layer_id: 0, expert_id: 7 }, 100);
    cache.insert(ExpertKey { layer_id: 1, expert_id: 1 }, 200);
    assert!(cache.get(&ExpertKey { layer_id: 1, expert_id: 1 }).is_some());
    cache.insert(ExpertKey { layer_id: 2, expert_id: 2 }, 300);

    assert!(cache.get(&ExpertKey { layer_id: 0, expert_id: 7 }).is_some());
    assert!(cache.get(&ExpertKey { layer_id: 2, expert_id: 2 }).is_some());
    assert!(cache.stats().misses >= 1);
}

#[test]
fn memory_planner_flags_deepseek_v4_flash_as_risky_on_128gb_unified_memory() {
    let registry = ModelRegistry::load_from_dir("configs/models").expect("registry loads");
    let model = registry.get("deepseek-v4-flash").expect("model exists");
    let policy = QuantizationPolicy::named("low_memory").expect("policy exists");
    let plan = MemoryPlanner::estimate(model, &policy, 8192);

    assert!(plan.total_estimated_gb > 112.0);
    assert!(plan.risk_swap);
    assert!(!plan.recommendations.is_empty());
}
