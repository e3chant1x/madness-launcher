use crate::api::{client, ModLoader, ModProject};
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

// Публичный ключ сообщества (можно переопределить своим ключом в Настройках)
pub const DEFAULT_CF_KEY: &str = "$2a$10$bL4bIL5pUWqfcO7KftnMReAkuf/u0zF6eK2";

#[derive(Deserialize)]
struct CfLogo {
    url: Option<String>,
}

#[derive(Deserialize)]
struct CfLinks {
    #[serde(rename = "websiteUrl")]
    website_url: Option<String>,
}

#[derive(Deserialize)]
struct CfFile {
    #[serde(rename = "fileName")]
    file_name: String,
    #[serde(rename = "downloadUrl")]
    download_url: Option<String>,
}

#[derive(Deserialize)]
struct CfMod {
    id: u64,
    slug: String,
    name: String,
    summary: String,
    #[serde(rename = "downloadCount")]
    download_count: f64,
    logo: Option<CfLogo>,
    links: Option<CfLinks>,
}

#[derive(Deserialize)]
struct CfSearchResp {
    data: Vec<CfMod>,
}

fn loader_type_id(loader: ModLoader) -> Option<u32> {
    match loader {
        ModLoader::Vanilla => None,
        ModLoader::Forge => Some(1),
        ModLoader::Fabric => Some(4),
        ModLoader::NeoForge => Some(6),
    }
}

pub fn search_cf(
    api_key: &str,
    query: &str,
    ptype: &str,
    game_ver: Option<&str>,
    loader: ModLoader,
    proxy_url: &str,
) -> Result<Vec<ModProject>, String> {
    let key = if api_key.trim().is_empty() { DEFAULT_CF_KEY } else { api_key.trim() };
    let class_id = if ptype == "modpack" { 4471 } else { 6 };
    let host = ["api", "curseforge", "com"].join(".");
    let mut url = format!(
        "{}://{}/v1/mods/search?gameId=432&classId={}&pageSize=20&sortField=2&sortOrder=desc&searchFilter={}",
        "https", host, class_id, query
    );
    if let Some(gv) = game_ver {
        url.push_str(&format!("&gameVersion={}", gv));
    }
    if let Some(lt) = loader_type_id(loader) {
        url.push_str(&format!("&modLoaderType={}", lt));
    }

    let http = client(proxy_url)?;
    let resp = http
        .get(&url)
        .header("x-api-key", key)
        .header("Accept", "application/json")
        .send()
        .map_err(|e| format!("Ошибка сети CurseForge: {}", e))?;

    if !resp.status().is_success() {
        let st = resp.status();
        let body = resp.text().unwrap_or_default();
        eprintln!("[CF {}]: {}", st, &body[..body.len().min(300)]);
        return Err(format!("CurseForge {} (проверь ключ или включи Прокси в Настройках)", st));
    }

    let parsed: CfSearchResp = resp.json().map_err(|e| format!("Ошибка JSON CurseForge: {}", e))?;
    Ok(parsed
        .data
        .into_iter()
        .map(|m| {
            let web = m
                .links
                .and_then(|l| l.website_url)
                .unwrap_or_else(|| format!("https://curseforge.com{}/{}", if ptype == "modpack" { "modpacks" } else { "mc-mods" }, m.slug));
            ModProject {
                project_id: format!("cf:{}|{}", m.id, web),
                slug: m.slug,
                title: m.name,
                description: m.summary,
                downloads: m.download_count as u64,
                project_type: ptype.to_owned(),
                icon_url: m.logo.and_then(|l| l.url),
            }
        })
        .collect())
}

pub fn install_cf_mod(
    api_key: &str,
    project: &ModProject,
    game_ver: Option<&str>,
    loader: ModLoader,
    proxy_url: &str,
    target_mods_dir: PathBuf,
) -> Result<String, String> {
    let key = if api_key.trim().is_empty() { DEFAULT_CF_KEY } else { api_key.trim() };
    let cf_id = project
        .project_id
        .strip_prefix("cf:")
        .and_then(|s| s.split('|').next())
        .ok_or("Некорректный ID проекта CurseForge")?;

    let host = ["api", "curseforge", "com"].join(".");
    let mut url = format!("{}://{}/v1/mods/{}/files?pageSize=10", "https", host, cf_id);
    if let Some(gv) = game_ver {
        url.push_str(&format!("&gameVersion={}", gv));
    }
    if let Some(lt) = loader_type_id(loader) {
        url.push_str(&format!("&modLoaderType={}", lt));
    }

    #[derive(Deserialize)]
    struct CfFilesResp {
        data: Vec<CfFile>,
    }

    let http = client(proxy_url)?;
    let parsed: CfFilesResp = http
        .get(&url)
        .header("x-api-key", key)
        .header("Accept", "application/json")
        .send()
        .map_err(|e| e.to_string())?
        .json()
        .map_err(|e| e.to_string())?;

    let file = parsed
        .data
        .into_iter()
        .find(|f| f.download_url.is_some())
        .ok_or("Автор запретил прямое скачивание через API или нет файла под эту версию")?;

    let dl_url = file.download_url.unwrap();
    fs::create_dir_all(&target_mods_dir).map_err(|e| e.to_string())?;
    let bytes = http.get(&dl_url).send().map_err(|e| e.to_string())?.bytes().map_err(|e| e.to_string())?;
    fs::write(target_mods_dir.join(&file.file_name), &bytes).map_err(|e| e.to_string())?;

    Ok(format!("✅ [CurseForge] Мод «{}» ({}) установлен!", project.title, file.file_name))
}
