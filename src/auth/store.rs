use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenStore {
    pub api_endpoint: String,
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_at: i64,
    pub user_name: Option<String>,
    pub org_name: Option<String>,
    pub space_name: Option<String>,
    pub org_guid: Option<String>,
    pub space_guid: Option<String>,
}

impl TokenStore {
    fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .context("could not find config directory")?
            .join("btpcli");

        std::fs::create_dir_all(&config_dir)
            .context("could not create config directory")?;

        Ok(config_dir.join("config.json"))
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;
        if !path.exists() {
            anyhow::bail!(
                "Not logged in. Run `btpcli login --api <endpoint>` first."
            );
        }
        let content = std::fs::read_to_string(&path)
            .context("could not read config file")?;
        let store: Self = serde_json::from_str(&content)
            .context("could not parse config file")?;
        Ok(store)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        let content = serde_json::to_string_pretty(self)
            .context("could not serialize config")?;
        std::fs::write(&path, content)
            .context("could not write config file")?;
        Ok(())
    }

    pub fn is_expired(&self) -> bool {
        let now = chrono::Utc::now().timestamp();
        now + 60 >= self.expires_at
    }
}
