use std::path::Path;

use tokio::process::Command;

use crate::errors::{Result, SparkError};

pub async fn run_command(binary: &str, args: &[String]) -> Result<String> {
    if !Path::new(binary).exists() && binary.contains('/') {
        return Err(SparkError::BackendNotFound(binary.to_string()));
    }
    let output = Command::new(binary).args(args).output().await.map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            SparkError::BackendNotFound(binary.to_string())
        } else {
            SparkError::Io(err.to_string())
        }
    })?;
    if !output.status.success() {
        return Err(SparkError::BackendCrashed(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}
