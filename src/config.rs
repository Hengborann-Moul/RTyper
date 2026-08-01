use std::{
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct Config {
    pub default_duration: Option<u64>,
    pub theme: Option<String>,
    pub layout: Option<String>,
}

pub fn database_path(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = explicit {
        return Ok(path.to_path_buf());
    }
    let dirs = ProjectDirs::from("", "RTyper", "RTyper")
        .context("could not determine the application data directory")?;
    Ok(dirs.data_dir().join("rtyper.db"))
}

pub fn load() -> Config {
    let path = env::var_os("RTYPER_CONFIG").map(PathBuf::from).or_else(|| {
        ProjectDirs::from("", "RTyper", "RTyper").map(|d| d.config_dir().join("config.toml"))
    });
    path.and_then(|path| fs::read_to_string(path).ok())
        .and_then(|contents| toml::from_str(&contents).ok())
        .unwrap_or_default()
}
