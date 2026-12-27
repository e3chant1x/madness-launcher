use crate::api::{base_dir, ModLoader};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub mc_version: String,
    pub loader_name: String,
    pub fabric_version: Option<String>,
    #[serde(default)]
    pub ram_gb: Option<u32>,
    #[serde(default)]
    pub jvm_args: String,
    #[serde(default)]
    pub gc_mode: crate::profiler::GcMode,
    #[serde(default)]
    pub use_patched_core: bool,
    #[serde(default)]
    pub enable_profiler: bool,
}

impl Instance {
    pub fn dir(&self) -> PathBuf {
        base_dir().join("instances").join(&self.id)
    }

    pub fn icon_path(&self) -> PathBuf {
        self.dir().join("icon.png")
    }

    pub fn mod_loader(&self) -> ModLoader {
        match self.loader_name.as_str() {
            "Fabric" => ModLoader::Fabric,
            "Forge" => ModLoader::Forge,
            "NeoForge" => ModLoader::NeoForge,
            "Horizon" | "Horizon (Rust + JVM Port)" => ModLoader::Horizon,
            _ => ModLoader::Vanilla,
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let d = self.dir();
        fs::create_dir_all(d.join("mods")).map_err(|e| e.to_string())?;
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(d.join("instance.json"), json).map_err(|e| e.to_string())
    }
}

pub fn slugify(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect();
    let trimmed = s.trim_matches('-');
    if trimmed.is_empty() { "default".to_owned() } else { trimmed.to_owned() }
}

pub fn list_instances() -> Vec<Instance> {
    let root = base_dir().join("instances");
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(&root) {
        for e in entries.flatten() {
            let meta = e.path().join("instance.json");
            if let Ok(raw) = fs::read_to_string(&meta) {
                if let Ok(inst) = serde_json::from_str::<Instance>(&raw) {
                    out.push(inst);
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn delete_instance(inst: &Instance) -> Result<(), String> {
    let res = fs::remove_dir_all(inst.dir()).map_err(|e| e.to_string());
    let _ = crate::cas::gc_unreferenced_blobs();
    res
}
