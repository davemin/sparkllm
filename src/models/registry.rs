use std::{collections::HashMap, fs, path::Path};

use crate::errors::{Result, SparkError};

use super::manifest::ModelManifest;

#[derive(Debug, Clone, Default)]
pub struct ModelRegistry {
    models: HashMap<String, ModelManifest>,
}

impl ModelRegistry {
    pub fn load_from_dir(dir: impl AsRef<Path>) -> Result<Self> {
        let dir = dir.as_ref();
        let mut registry = Self::default();
        if !dir.exists() {
            return Err(SparkError::Config(format!("model registry dir not found: {}", dir.display())));
        }

        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("toml") {
                continue;
            }
            let raw = fs::read_to_string(&path)?;
            let manifest: ModelManifest = toml::from_str(&raw)?;
            registry.models.insert(manifest.model.id.clone(), manifest);
        }
        Ok(registry)
    }

    pub fn get(&self, id: &str) -> Option<&ModelManifest> {
        self.models.get(id)
    }

    pub fn list(&self) -> Vec<ModelManifest> {
        let mut models: Vec<_> = self.models.values().cloned().collect();
        models.sort_by(|a, b| a.model.id.cmp(&b.model.id));
        models
    }
}
