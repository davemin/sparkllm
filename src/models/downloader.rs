use std::fs;

use crate::{
    errors::{Result, SparkError},
    models::manifest::ModelManifest,
    runtime::paths,
};

pub fn prepare_model_placeholder(manifest: &ModelManifest, models_dir: &str) -> Result<String> {
    if manifest.model.source == "huggingface" && std::env::var_os("HF_TOKEN").is_none() {
        let target = paths::ensure_dir(models_dir)?.join(&manifest.model.id);
        fs::create_dir_all(&target)?;
        let readme = target.join("README.sparkllm.txt");
        fs::write(
            &readme,
            format!(
                "Model {}\nRepo: {}\n\nHF_TOKEN is not set. Place a compatible GGUF or backend-supported model here, then set backend.model_path in config.\n",
                manifest.model.id, manifest.model.repo
            ),
        )?;
        return Err(SparkError::HfAuthRequired(format!(
            "set HF_TOKEN to download {}, or place local model files under {}",
            manifest.model.repo,
            target.display()
        )));
    }
    Ok(format!(
        "HF_TOKEN detected. Use scripts/download-model.sh {} to fetch artifacts explicitly.",
        manifest.model.repo
    ))
}
