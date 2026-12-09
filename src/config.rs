use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const DEFAULT_MS_CLIENT_ID: &str = "00000000402b5328";
pub const DEFAULT_OFFLINE_NICK: &str = "Player";
pub const DEFAULT_JVM_DIR: &str = "/usr/lib/jvm";

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct LauncherConfig {
    pub ram_gb: u32,
    pub nvidia_offload: bool,
    #[serde(default)]
    pub allow_unofficial_ports: bool,
    pub java_path: String,
    pub jvm_dir: String,
    pub proxy_url: String,
    pub ms_client_id: String,
    pub default_offline_nick: String,
    pub api_host: String,
 #[serde(default)]
 pub github_token: String,
 #[serde(default)]
 pub theme_idx: usize,
    #[serde(default = "default_weather")]
    pub weather_idx: usize,
 #[serde(default = "default_true")]
 pub show_orbs: bool,
 #[serde(default = "default_true")]
 pub show_grid: bool,
 #[serde(default = "default_true")]
 pub show_particles: bool,
 #[serde(default = "default_orb_speed")]
 pub orb_speed: f32,
}

fn default_true() -> bool { true }
fn default_orb_speed() -> f32 { 1.0 }

impl Default for LauncherConfig {
    fn default() -> Self {
        let env_proxy = std::env::var("ALL_PROXY")
            .or_else(|_| std::env::var("HTTPS_PROXY"))
            .unwrap_or_default();
        Self {
            ram_gb: 4,
            nvidia_offload: false,
            allow_unofficial_ports: false,
            java_path: String::new(),
            jvm_dir: DEFAULT_JVM_DIR.to_owned(),
            proxy_url: env_proxy,
            ms_client_id: DEFAULT_MS_CLIENT_ID.to_owned(),
            default_offline_nick: DEFAULT_OFFLINE_NICK.to_owned(),
            api_host: ["api", "modrinth", "com"].join("."),
 github_token: String::new(),
 theme_idx: 0,
            weather_idx: 1,
 show_orbs: true,
 show_grid: true,
 show_particles: true,
 orb_speed: 1.0,
        }
    }
}

pub fn config_path() -> PathBuf {
    if let Some(proj) = directories::ProjectDirs::from("com", "e3chant1x", "madness-launcher") {
        return proj.config_dir().join("config.json");
    }
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| ".".to_owned());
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
            fs::create_dir_all(parent).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
        fs::write(&path, &json).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }
}

fn default_weather() -> usize { 1 }
