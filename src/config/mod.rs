use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const CONFIG_FILE: &str = "config.toml";

#[derive(Debug, Serialize, Deserialize)]
pub struct ScoutConfig {
    pub version: String,
    pub data_directory: String,
    pub log_directory: String,
}

impl Default for ScoutConfig {
    fn default() -> Self {
        Self {
            version: "1".to_string(),
            data_directory: ".scout/data".to_string(),
            log_directory: ".scout/logs".to_string(),
        }
    }
}

impl ScoutConfig {
    pub fn create_default(scout_dir: &Path) -> Result<PathBuf> {
        let config = Self::default();

        let config_path = scout_dir.join(CONFIG_FILE);

        let contents =
            toml::to_string_pretty(&config).context("Failed to serialize SCOUT configuration")?;

        fs::write(&config_path, contents)
            .with_context(|| format!("Failed to write {}", config_path.display()))?;

        Ok(config_path)
    }

    pub fn load(scout_dir: &Path) -> Result<Self> {
        let config_path = scout_dir.join(CONFIG_FILE);

        let contents = fs::read_to_string(&config_path)
            .with_context(|| format!("Failed to read {}", config_path.display()))?;

        let config: Self =
            toml::from_str(&contents).context("Failed to parse SCOUT configuration")?;

        Ok(config)
    }
}
