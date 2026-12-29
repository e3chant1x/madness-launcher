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
    pub allow_unofficial_ports: bool,
    pub java_path: String,
    pub jvm_dir: String,
    pub proxy_url: String,
    pub ms_client_id: String,
    pub default_offline_nick: String,
    pub api_host: String,
    pub github_token: String,
    pub selected_instance_id: String,
    pub theme_idx: usize,
    pub theme_mode: u8,
    pub mono_theme_idx: usize,
    pub custom_mono_color: [u8; 4],
    pub custom_multi_colors: [[u8; 4]; 5],
    pub multi_palette_idx: Option<usize>,
    pub weather_idx: usize,
    pub ui_skin_idx: usize,
    pub season_idx: usize,
    pub wallpaper_path: String,
    pub music_vol: f32,
    pub show_orbs: bool,
    pub show_grid: bool,
    pub show_particles: bool,
    pub orb_speed: f32,
    pub snow_active: bool,
    pub snow_intensity: usize,
    pub active_profile_id: Option<String>,
    pub max_concurrent_clients: usize,
    pub afk: crate::afk_timer::AfkConfig,
}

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
            selected_instance_id: String::new(),
            theme_idx: 0,
            theme_mode: 0,
            mono_theme_idx: 0,
            custom_mono_color: Default::default(),
            custom_multi_colors: Default::default(),
            multi_palette_idx: None,
            weather_idx: 1,
            ui_skin_idx: 0,
            season_idx: 0,
            wallpaper_path: String::new(),
            music_vol: 0.45,
            show_orbs: true,
            show_grid: true,
            show_particles: true,
            orb_speed: 1.0,
            snow_active: true,
            snow_intensity: 90,
            active_profile_id: None,
            max_concurrent_clients: 2,
            afk: crate::afk_timer::AfkConfig::default(),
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
        let tmp_path = path.with_extension("json.tmp");
        fs::write(&tmp_path, &json).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
        fs::rename(&tmp_path, &path).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }
}
