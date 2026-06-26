use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct MemorySnapshot {
    pub system_memory_gb: Option<f32>,
    pub unified_memory_gb: Option<f32>,
    pub note: String,
}

pub fn snapshot() -> MemorySnapshot {
    MemorySnapshot {
        system_memory_gb: None,
        unified_memory_gb: Some(128.0),
        note: "NVML-backed unified memory accounting is exposed through telemetry::nvml in future builds".to_string(),
    }
}
