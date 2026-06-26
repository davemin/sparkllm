use std::process::Command;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct DoctorReport {
    pub os: String,
    pub arch: String,
    pub is_arm64: bool,
    pub cuda_visible: bool,
    pub nvidia_smi: bool,
    pub llama_cpp_present: bool,
    pub warnings: Vec<String>,
}

pub fn doctor(llama_cpp_binary: &str) -> DoctorReport {
    let os = std::env::consts::OS.to_string();
    let arch = std::env::consts::ARCH.to_string();
    let is_arm64 = matches!(arch.as_str(), "aarch64" | "arm64");
    let nvidia_smi = Command::new("nvidia-smi").arg("-L").output().is_ok();
    let cuda_visible = std::env::var_os("CUDA_VISIBLE_DEVICES").is_some() || nvidia_smi;
    let llama_cpp_present = Command::new(llama_cpp_binary).arg("--help").output().is_ok();
    let mut warnings = Vec::new();

    if !is_arm64 {
        warnings.push("DGX Spark target is ARM64; this host is different".to_string());
    }
    if !nvidia_smi {
        warnings.push("nvidia-smi not found or not executable".to_string());
    }
    if !llama_cpp_present {
        warnings.push(format!("{} not found; llama.cpp backend cannot run yet", llama_cpp_binary));
    }

    DoctorReport {
        os,
        arch,
        is_arm64,
        cuda_visible,
        nvidia_smi,
        llama_cpp_present,
        warnings,
    }
}
