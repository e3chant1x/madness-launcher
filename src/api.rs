pub const MOJANG_META_HOST: &str = "piston-meta.mojang.com";
const FABRIC_META_HOST: &str = "meta.fabricmc.net";

use serde::Deserialize;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ModLoader {
    Vanilla,
    Fabric,
    Forge,
    NeoForge,
    Horizon,
}

impl ModLoader {
    pub fn label(&self) -> &'static str {
        match self {
            ModLoader::Vanilla => "Vanilla",
            ModLoader::Fabric => "Fabric",
            ModLoader::Forge => "Forge",
            ModLoader::NeoForge => "NeoForge",
            ModLoader::Horizon => "Horizon (Rust + JVM Port)",
        }
    }

    pub fn slug(&self) -> Option<&'static str> {
        match self {
            ModLoader::Vanilla => None,
            ModLoader::Fabric => Some("fabric"),
            ModLoader::Forge => Some("forge"),
            ModLoader::NeoForge => Some("neoforge"),
            ModLoader::Horizon => Some("fabric"),
        }
    }
}

#[derive(Deserialize, Debug, Clone)]
pub struct ModProject {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub downloads: u64,
    pub project_type: String,
    pub icon_url: Option<String>,
}

#[derive(Deserialize)]
struct SearchResponse {
    hits: Vec<ModProject>,
    #[serde(default)]
    total_hits: usize,
}

#[derive(Deserialize)]
struct ModVersionFile {
    url: String,
    filename: String,
    primary: bool,
    #[serde(default)]
    hashes: std::collections::HashMap<String, String>,
}

#[derive(Deserialize)]
struct ModVersion {
    id: String,
    version_number: String,
    files: Vec<ModVersionFile>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct McVersionEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub ver_type: String,
    pub url: String,
}

#[derive(Deserialize)]
struct McManifest {
    versions: Vec<McVersionEntry>,
}

#[derive(Deserialize)]
struct McDownloadItem {
    url: String,
    sha1: Option<String>,
}

#[derive(Deserialize)]
struct McDownloads {
    client: McDownloadItem,
}

#[derive(Deserialize)]
struct McVersionDetail {
    downloads: McDownloads,
}

#[derive(Deserialize, Debug, Clone)]
pub struct FabricLoaderInfo {
    pub version: String,
    pub stable: bool,
}

#[derive(Deserialize, Debug, Clone)]
pub struct FabricLoaderEntry {
    pub loader: FabricLoaderInfo,
}

pub fn base_dir() -> PathBuf {
    if let Some(proj) = directories::ProjectDirs::from("com", "e3chant1x", "madness-launcher") {
        return proj.data_dir().to_path_buf();
    }
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| ".".to_owned());
    PathBuf::from(home).join(".local/share/madness-launcher")
}

pub fn client(proxy_url: &str) -> Result<reqwest::blocking::Client, String> {
    let mut builder = reqwest::blocking::Client::builder()
        .user_agent("madness-launcher/2.0.0 (ArchLinux)")
        .timeout(Duration::from_secs(20));

    let p = proxy_url.trim();
    if !p.is_empty() {
        let proxy = reqwest::Proxy::all(p).map_err(|e| format!("Ошибка прокси: {}", e))?;
        builder = builder.proxy(proxy);
    }
    builder.build().map_err(|e| format!("Ошибка клиента: {}", e))
}

pub fn fetch_versions(proxy_url: &str) -> Result<Vec<McVersionEntry>, String> {
    let cache_dir = base_dir().join("cache");
    let _ = fs::create_dir_all(&cache_dir);
    let cache_file = cache_dir.join("version_manifest_v2.json");

    if let Ok(meta) = fs::metadata(&cache_file) {
        if let Ok(modified) = meta.modified() {
            if modified.elapsed().map(|d| d.as_secs() < 86_400).unwrap_or(false) {
                if let Ok(raw) = fs::read_to_string(&cache_file) {
                    if let Ok(manifest) = serde_json::from_str::<McManifest>(&raw) {
                        return Ok(manifest.versions);
                    }
                }
            }
        }
    }

    let url = format!("{}://{}/mc/game/version_manifest_v2.json", "https", MOJANG_META_HOST);
    let c = client(proxy_url)?;
    let raw = c
        .get(&url)
        .send()
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?
        .text()
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let manifest: McManifest = serde_json::from_str(&raw)
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let _ = fs::write(&cache_file, &raw);
    Ok(manifest.versions)
}

pub fn fetch_fabric_loaders(game_ver: &str, proxy_url: &str) -> Result<Vec<FabricLoaderEntry>, String> {
    let url = format!(
        "{}://{}/v2/versions/loader/{}",
        "https",
        FABRIC_META_HOST.to_owned(),
        game_ver
    );
    let c = client(proxy_url)?;
    let list: Vec<FabricLoaderEntry> = c.get(&url).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?.json().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    Ok(list)
}

pub fn install_fabric_profile(game_ver: &str, loader_ver: &str, proxy_url: &str) -> Result<String, String> {
    let url = format!(
        "{}://{}/v2/versions/loader/{}/{}/profile/json",
        "https",
        FABRIC_META_HOST.to_owned(),
        game_ver,
        loader_ver
    );
    let c = client(proxy_url)?;
    let profile_json = c.get(&url).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?.text().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    let profile_id = format!("fabric-loader-{}-{}", loader_ver, game_ver);
    let ver_dir = base_dir().join("versions").join(&profile_id);
    fs::create_dir_all(&ver_dir).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    fs::write(ver_dir.join(format!("{}.json", profile_id)), &profile_json).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    Ok(format!("Профиль {} установлен!", profile_id))
}

pub fn download_client_by_id(ver_id: &str, proxy_url: &str) -> Result<String, String> {
    let list = fetch_versions(proxy_url)?;
    let entry = list.into_iter().find(|v| v.id == ver_id).ok_or_else(|| format!("Версия {} не найдена у Mojang", ver_id))?;
    download_client(&entry, proxy_url)
}

pub fn download_client(ver: &McVersionEntry, proxy_url: &str) -> Result<String, String> {
    let c = client(proxy_url)?;
    let ver_dir = base_dir().join("versions").join(&ver.id);
    fs::create_dir_all(&ver_dir).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    let raw_json = c.get(&ver.url).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?.text().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    fs::write(ver_dir.join(format!("{}.json", ver.id)), &raw_json).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    let detail: McVersionDetail = serde_json::from_str(&raw_json).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let bytes = c.get(&detail.downloads.client.url).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?.bytes().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    let jar_path = ver_dir.join(format!("{}.jar", ver.id));
    if let Some(ref exp) = detail.downloads.client.sha1 {
        use sha1::{Digest, Sha1};
        let mut h = Sha1::new();
        h.update(&bytes);
        let act: String = h.finalize().iter().map(|b| format!("{:02x}", b)).collect();
        if &act != exp {
            return Err(format!("Хэш client.jar не совпал (ожидался {}, получен {})", exp, act));
        }
    }
    fs::write(&jar_path, &bytes).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    Ok(format!("Клиент {} скачан ({:.2} МБ)", ver.id, bytes.len() as f64 / 1_048_576.0))
}

pub fn search_projects(
    api_host: &str,
    query: &str,
    proj_type: &str,
    game_ver: Option<&str>,
    loader: ModLoader,
    offset: usize,
    sort_index: &str,
    proxy_url: &str,
) -> Result<(Vec<ModProject>, usize), String> {
    let base = format!("{}://{}", "https", api_host.trim().trim_start_matches("https://").trim_end_matches('/'));
    let mut facets = vec![format!("[\"project_type:{}\"]", proj_type)];
    if let Some(gv) = game_ver {
        facets.push(format!("[\"versions:{}\"]", gv));
    }
    if let Some(ld) = loader.slug() {
        facets.push(format!("[\"categories:{}\"]", ld));
    }

    let idx = if sort_index.is_empty() { "downloads" } else { sort_index };
    let url = format!("{}/v2/search?query={}&limit=20&offset={}&index={}&facets=[{}]", base, query, offset, idx, facets.join(","));
    let c = client(proxy_url)?;
    let res: SearchResponse = c.get(&url).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?.json().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    Ok((res.hits, res.total_hits))
}

pub fn install_mod(
    api_host: &str,
    project: &ModProject,
    game_ver: Option<&str>,
    loader: ModLoader,
    proxy_url: &str,
    target_mods_dir: PathBuf,
) -> Result<String, String> {
    let base = format!("{}://{}", "https", api_host.trim().trim_start_matches("https://").trim_end_matches('/'));
    let mut params = Vec::new();
    if let Some(gv) = game_ver {
        params.push(format!("game_versions=[\"{}\"]", gv));
    }
    if let Some(ld) = loader.slug() {
        params.push(format!("loaders=[\"{}\"]", ld));
    }

    let url = if params.is_empty() {
        format!("{}/v2/project/{}/version", base, project.project_id)
    } else {
        format!("{}/v2/project/{}/version?{}", base, project.project_id, params.join("&"))
    };

    let c = client(proxy_url)?;
    let versions: Vec<ModVersion> = c.get(&url).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?.json().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let target = versions.first().ok_or("Нет версии мода под выбранный MC и загрузчик!")?;
    let file = target.files.iter().find(|f| f.primary).or(target.files.first()).ok_or("Нет файла")?;

    let mods_dir = target_mods_dir;
    let exp512 = file.hashes.get("sha512").map(String::as_str);
    let exp1 = file.hashes.get("sha1").map(String::as_str);
    let (_, linked) = crate::cas::install_mod_via_cas(&file.url, &file.filename, exp512, exp1, proxy_url, &mods_dir)?;
    if let Some(inst_dir) = mods_dir.parent() {
        crate::mod_versions::record_installed_mod(
            inst_dir,
            crate::mod_versions::InstalledModMeta {
                project_id: project.project_id.clone(),
                title: project.title.clone(),
                version_id: target.id.clone(),
                version_number: target.version_number.clone(),
                filename: file.filename.clone(),
            },
        );
    }
    let extra_deps = if mods_dir.file_name().and_then(|s| s.to_str()) == Some("mods") {
        crate::deps_resolver::resolve_and_install_required_deps(
            api_host,
            &project.project_id,
            &target.id,
            game_ver,
            loader,
            proxy_url,
            &mods_dir,
        )
    } else {
        Vec::new()
    };
    if extra_deps.is_empty() {
        Ok(format!("«{}» ({}) установлен ({})!", project.title, target.version_number, if linked { "CAS hard-link" } else { "CAS copy" }))
    } else {
        Ok(format!("«{}» ({}) + зависимости: {}", project.title, target.version_number, extra_deps.join(", ")))
    }
}
