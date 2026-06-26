use std::{env, fs, path::PathBuf};

use crate::errors::Result;

pub fn expand_home(path: &str) -> PathBuf {
    if path == "~" {
        return home_dir();
    }
    if let Some(rest) = path.strip_prefix("~/") {
        return home_dir().join(rest);
    }
    PathBuf::from(path)
}

pub fn ensure_dir(path: &str) -> Result<PathBuf> {
    let expanded = expand_home(path);
    fs::create_dir_all(&expanded)?;
    Ok(expanded)
}

fn home_dir() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}
