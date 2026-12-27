use crate::api::{client, download_client_by_id, install_fabric_profile};
use crate::instances::{slugify, Instance};
use crate::mod_versions::{load_manifest, record_installed_mod, InstalledModMeta, RemoteModVersion};
use crate::runner::LaunchProgress;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SharedModRef { pub pid: String, pub vid: String, pub title: String, pub fname: String }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SharedPackSnapshot {
    pub name: String, pub mc: String, pub loader: String, pub fabric: Option<String>,
    pub mods: Vec<SharedModRef>,
    #[serde(default)] pub configs: HashMap<String, String>,
}

pub fn encode_share_code(inst: &Instance) -> Result<String, String> {
    let mods = load_manifest(&inst.dir()).into_values()
        .filter(|m| !m.project_id.is_empty() && !m.version_id.is_empty())
        .map(|m| SharedModRef { pid: m.project_id, vid: m.version_id, title: m.title, fname: m.filename }).collect();
    let snap = SharedPackSnapshot { name: inst.name.clone(), mc: inst.mc_version.clone(), loader: inst.loader_name.clone(), fabric: inst.fabric_version.clone(), mods, configs: HashMap::new() };
    let hex: String = serde_json::to_vec(&snap).map_err(|e| e.to_string())?.iter().map(|b| format!("{:02x}", b)).collect();
    Ok(format!("MDNS2:{}", hex))
}

pub fn decode_share_code(code: &str) -> Result<SharedPackSnapshot, String> {
    let clean = code.trim().strip_prefix("MDNS2:").ok_or("Ожидается префикс MDNS2:")?;
    if clean.len() % 2 != 0 { return Err("Повреждённый код".to_owned()); }
    let mut bytes = Vec::with_capacity(clean.len() / 2);
    for i in (0..clean.len()).step_by(2) { bytes.push(u8::from_str_radix(&clean[i..i + 2], 16).map_err(|_| "Некорректный hex".to_owned())?); }
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

pub fn spawn_import_from_snapshot(snap: SharedPackSnapshot, api_host: String, proxy_url: String, prog: Arc<Mutex<LaunchProgress>>) {
    thread::spawn(move || {
        let res = import_snapshot_blocking(&snap, &api_host, &proxy_url, &prog);
        if let Ok(mut p) = prog.lock() { p.active = false; p.message = res.unwrap_or_else(|e| format!("Ошибка импорта: {}", e)); }
    });
}

fn import_snapshot_blocking(snap: &SharedPackSnapshot, api_host: &str, proxy_url: &str, prog: &Arc<Mutex<LaunchProgress>>) -> Result<String, String> {
    let inst = Instance { id: slugify(&snap.name), name: snap.name.clone(), mc_version: snap.mc.clone(), loader_name: snap.loader.clone(), fabric_version: snap.fabric.clone(), ram_gb: None, jvm_args: String::new(), gc_mode: Default::default(), use_patched_core: false, enable_profiler: false };
    inst.save()?;
    let (inst_dir, mods_dir) = (inst.dir(), inst.dir().join("mods"));
    for (rel_cfg, content) in &snap.configs {
        if !rel_cfg.contains("..") {
            let target = inst_dir.join("config").join(rel_cfg);
            if let Some(p) = target.parent() { let _ = fs::create_dir_all(p); }
            let _ = fs::write(target, content);
        }
    }
    let _ = download_client_by_id(&snap.mc, proxy_url);
    if let Some(ref fl) = snap.fabric { let _ = install_fabric_profile(&snap.mc, fl, proxy_url); }
    let base = format!("https://{}", api_host.trim().trim_start_matches("https://").trim_end_matches('/'));
    let http = client(proxy_url)?;
    let mut linked_cnt = 0usize;
    for (idx, m) in snap.mods.iter().enumerate() {
        if let Ok(mut p) = prog.lock() { p.done = idx + 1; p.message = format!("CAS: {} ({}/{})", m.title, idx + 1, snap.mods.len()); }
        let Ok(resp) = http.get(format!("{}/v2/version/{}", base, m.vid)).send() else { continue; };
        let Ok(ver) = resp.json::<RemoteModVersion>() else { continue; };
        let Some(file) = ver.files.iter().find(|f| f.primary).or(ver.files.first()) else { continue; };
        if let Ok((_, linked)) = crate::cas::install_mod_via_cas(&file.url, &file.filename, file.hashes.get("sha512").map(String::as_str), file.hashes.get("sha1").map(String::as_str), proxy_url, &mods_dir) {
            if linked { linked_cnt += 1; }
            record_installed_mod(&inst_dir, InstalledModMeta { project_id: m.pid.clone(), title: m.title.clone(), version_id: ver.id, version_number: ver.version_number, filename: file.filename.clone() });
        }
    }
    Ok(format!("Сборка «{}» развёрнута ({} модов, {} из CAS)!", snap.name, snap.mods.len(), linked_cnt))
}

pub fn cloud_push_github_gist(token: &str, proxy_url: &str, instances: &[Instance]) -> Result<String, String> {
    let tok = token.trim();
    if tok.is_empty() { return Err("Укажите GitHub Token (право gist).".to_owned()); }
    let mut snaps = Vec::new();
    for inst in instances {
        let mods = load_manifest(&inst.dir()).into_values().filter(|m| !m.project_id.is_empty()).map(|m| SharedModRef { pid: m.project_id, vid: m.version_id, title: m.title, fname: m.filename }).collect();
        let mut configs = HashMap::new();
        if let Ok(entries) = fs::read_dir(inst.dir().join("config")) {
            for e in entries.flatten().take(30) {
                let p = e.path();
                if p.is_file() && p.metadata().map(|m| m.len() < 65_536).unwrap_or(false) {
                    if let Ok(txt) = fs::read_to_string(&p) { configs.insert(e.file_name().to_string_lossy().into_owned(), txt); }
                }
            }
        }
        snaps.push(SharedPackSnapshot { name: inst.name.clone(), mc: inst.mc_version.clone(), loader: inst.loader_name.clone(), fabric: inst.fabric_version.clone(), mods, configs });
    }
    let http = client(proxy_url)?;
    let gh_api = "https://github.com";
    let list: serde_json::Value = http.get(gh_api).bearer_auth(tok).header("Accept", "application/vnd.github+json").send().map_err(|e| e.to_string())?.json().map_err(|e| e.to_string())?;
    let existing = list.as_array().and_then(|arr| arr.iter().find_map(|g| g["files"].get("madness-launcher-sync.json").and(g["id"].as_str())));
    let body = json!({ "description": "Madness Launcher v2.0 Cloud Sync", "public": false, "files": { "madness-launcher-sync.json": { "content": serde_json::to_string_pretty(&snaps).map_err(|e| e.to_string())? } } });
    let req = if let Some(gid) = existing { http.patch(format!("{}/{}", gh_api, gid)) } else { http.post(gh_api) };
    let resp = req.bearer_auth(tok).header("Accept", "application/vnd.github+json").json(&body).send().map_err(|e| e.to_string())?;
    if !resp.status().is_success() { return Err(format!("GitHub HTTP {}", resp.status())); }
    Ok(format!("Выгружено {} сборок в GitHub Gist.", snaps.len()))
}

pub fn cloud_pull_github_gist(token: &str, proxy_url: &str) -> Result<Vec<SharedPackSnapshot>, String> {
    let tok = token.trim();
    if tok.is_empty() { return Err("Укажите GitHub Token.".to_owned()); }
    let http = client(proxy_url)?;
    let gh_api = "https://github.com";
    let list: serde_json::Value = http.get(gh_api).bearer_auth(tok).header("Accept", "application/vnd.github+json").send().map_err(|e| e.to_string())?.json().map_err(|e| e.to_string())?;
    let gid = list.as_array().and_then(|arr| arr.iter().find_map(|g| g["files"].get("madness-launcher-sync.json").and(g["id"].as_str()))).ok_or("Gist не найден")?;
    let detail: serde_json::Value = http.get(format!("{}/{}", gh_api, gid)).bearer_auth(tok).header("Accept", "application/vnd.github+json").send().map_err(|e| e.to_string())?.json().map_err(|e| e.to_string())?;
    let content = detail["files"]["madness-launcher-sync.json"]["content"].as_str().ok_or("Пустой Gist")?;
    serde_json::from_str(content).map_err(|e| e.to_string())
}
