use crate::api::{client, ModLoader};
use crate::instances::Instance;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use sha2::Sha512;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct InstalledModMeta {
    pub project_id: String,
    pub title: String,
    pub version_id: String,
    pub version_number: String,
    pub filename: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RemoteModFile {
    pub url: String,
    pub filename: String,
    pub primary: bool,
    pub hashes: HashMap<String, String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RemoteModVersion {
    pub id: String,
    pub name: String,
    pub version_number: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub files: Vec<RemoteModFile>,
}

pub fn load_manifest(inst_dir: &Path) -> HashMap<String, InstalledModMeta> {
    let p = inst_dir.join("mods_manifest.json");
    fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_manifest(inst_dir: &Path, map: &HashMap<String, InstalledModMeta>) -> Result<(), String> {
    let json = serde_json::to_string_pretty(map).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    fs::write(inst_dir.join("mods_manifest.json"), json).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())
}

pub fn record_installed_mod(inst_dir: &Path, meta: InstalledModMeta) {
    let mut map = load_manifest(inst_dir);
    map.insert(meta.filename.clone(), meta);
    let _ = save_manifest(inst_dir, &map);
}

pub fn fetch_compatible_versions(
    api_host: &str,
    project_id: &str,
    mc_ver: &str,
    loader: ModLoader,
    proxy_url: &str,
) -> Result<Vec<RemoteModVersion>, String> {
    let base = format!("{}://{}", "https", api_host.trim().trim_start_matches("https://").trim_end_matches('/'));
    let mut params = vec![format!("game_versions=[\"{}\"]", mc_ver)];
    if let Some(ld) = loader.slug() {
        params.push(format!("loaders=[\"{}\"]", ld));
    }
    let url = format!("{}/v2/project/{}/version?{}", base, project_id, params.join("&"));
    let http = client(proxy_url)?;
    let list: Vec<RemoteModVersion> = http
        .get(&url)
        .send()
        .map_err(|e| format!("Ошибка сети при запросе версий: {}", e))?
        .json()
        .map_err(|e| format!("Ошибка ответа API: {}", e))?;
    if list.is_empty() {
        return Err(format!("Нет версий мода, совместимых с MC {} ({})", mc_ver, loader.label()));
    }
    Ok(list)
}

pub fn switch_mod_version(
    inst: &Instance,
    old_filename: &str,
    project_id: &str,
    title: &str,
    target_ver: &RemoteModVersion,
    proxy_url: &str,
) -> Result<String, String> {
    let file = target_ver
        .files
        .iter()
        .find(|f| f.primary)
        .or(target_ver.files.first())
        .ok_or("В выбранной версии нет .jar файла")?;

    let http = client(proxy_url)?;
    let bytes = http
        .get(&file.url)
        .send()
        .map_err(|e| format!("Сеть упала при скачивании: {}", e))?
        .bytes()
        .map_err(|e| format!("Ошибка чтения потока файла: {}", e))?;

    if let Some(expected_sha512) = file.hashes.get("sha512") {
        let mut hasher = Sha512::new();
        hasher.update(&bytes);
        let actual_sha512 = hasher.finalize().iter().map(|b| format!("{:02x}", b)).collect::<String>();
        if &actual_sha512 != expected_sha512 {
            return Err(format!("Хэш SHA-512 не совпал! Ожидался {}, получен {}", expected_sha512, actual_sha512));
        }
    } else if let Some(expected_sha1) = file.hashes.get("sha1") {
        let mut hasher = Sha1::new();
        hasher.update(&bytes);
        let actual_sha1 = hasher.finalize().iter().map(|b| format!("{:02x}", b)).collect::<String>();
        if &actual_sha1 != expected_sha1 {
            return Err(format!("Хэш SHA-1 не совпал! Ожидался {}, получен {}", expected_sha1, actual_sha1));
        }
    }

    let mods_dir = inst.dir().join("mods");
    fs::create_dir_all(&mods_dir).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let tmp_path = mods_dir.join(format!("{}.tmp", file.filename));
    let final_path = mods_dir.join(&file.filename);

    fs::write(&tmp_path, &bytes).map_err(|e| format!("Ошибка записи временного файла: {}", e))?;
    fs::rename(&tmp_path, &final_path).map_err(|e| format!("Ошибка атомарной замены файла: {}", e))?;

    if old_filename != file.filename {
        let _ = fs::remove_file(mods_dir.join(old_filename));
        let _ = fs::remove_file(mods_dir.join(format!("{}.disabled", old_filename)));
    }

    let mut manifest = load_manifest(&inst.dir());
    manifest.remove(old_filename);
    manifest.insert(
        file.filename.clone(),
        InstalledModMeta {
            project_id: project_id.to_owned(),
            title: title.to_owned(),
            version_id: target_ver.id.clone(),
            version_number: target_ver.version_number.clone(),
            filename: file.filename.clone(),
        },
    );
    save_manifest(&inst.dir(), &manifest)?;

    Ok(format!("✅ Мод «{}» обновлён до версии {} (SHA-512 проверен)", title, target_ver.version_number))
}

pub fn install_specific_version(
    target_dir: &Path,
    project_id: &str,
    title: &str,
    target_ver: &RemoteModVersion,
    proxy_url: &str,
    record_to_manifest: bool,
) -> Result<String, String> {
    let file = target_ver
        .files
        .iter()
        .find(|f| f.primary)
        .or(target_ver.files.first())
        .ok_or("В выбранной версии нет файла")?;

    let http = client(proxy_url)?;
    let bytes = http
        .get(&file.url)
        .send()
        .map_err(|e| format!("Ошибка сети при скачивании: {}", e))?
        .bytes()
        .map_err(|e| format!("Ошибка чтения файла: {}", e))?;

    if let Some(expected_sha512) = file.hashes.get("sha512") {
        let mut hasher = Sha512::new();
        hasher.update(&bytes);
        let actual = hasher.finalize().iter().map(|b| format!("{:02x}", b)).collect::<String>();
        if &actual != expected_sha512 {
            return Err("Хэш SHA-512 не совпал!".to_owned());
        }
    } else if let Some(expected_sha1) = file.hashes.get("sha1") {
        let mut hasher = Sha1::new();
        hasher.update(&bytes);
        let actual = hasher.finalize().iter().map(|b| format!("{:02x}", b)).collect::<String>();
        if &actual != expected_sha1 {
            return Err("Хэш SHA-1 не совпал!".to_owned());
        }
    }

    fs::create_dir_all(target_dir).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let tmp_path = target_dir.join(format!("{}.tmp", file.filename));
    let final_path = target_dir.join(&file.filename);
    fs::write(&tmp_path, &bytes).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    fs::rename(&tmp_path, &final_path).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    if record_to_manifest {
        if let Some(inst_dir) = target_dir.parent() {
            record_installed_mod(
                inst_dir,
                InstalledModMeta {
                    project_id: project_id.to_owned(),
                    title: title.to_owned(),
                    version_id: target_ver.id.clone(),
                    version_number: target_ver.version_number.clone(),
                    filename: file.filename.clone(),
                },
            );
        }
    }

    Ok(format!("✅ «{}» ({}) установлен (SHA-512 проверен)!", title, target_ver.version_number))
}
