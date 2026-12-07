use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LauncherConfig {
    pub ram_gb: u32,
    pub java_path: String,
    pub proxy_url: String,
    pub cf_api_key: String,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        let env_proxy = std::env::var("ALL_PROXY")
            .or_else(|_| std::env::var("HTTPS_PROXY"))
            .unwrap_or_default();
        Self {
            ram_gb: 4,
            java_path: String::new(),
            proxy_url: env_proxy,
            cf_api_key: String::new(),
        }
    }
}

pub fn config_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_owned());
    PathBuf::from(home).join(".config/madness-launcher/config.json")
}

impl LauncherConfig {
    pub fn load() -> Self {
        let path = config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<LauncherConfig>(&raw) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&path, &json).map_err(|e| e.to_string())?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }
}
