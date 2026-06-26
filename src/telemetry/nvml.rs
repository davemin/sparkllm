use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct NvmlSnapshot {
    pub available: bool,
    pub unified_memory_used_gb: Option<f32>,
    pub note: String,
}

pub fn snapshot() -> NvmlSnapshot {
    NvmlSnapshot {
        available: false,
        unified_memory_used_gb: None,
        note: "NVML binding placeholder. Native DGX build can replace this with nvml-wrapper.".to_string(),
    }
}
