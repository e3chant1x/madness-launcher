static PACK_INSTALL_LOCK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

use crate::api::{client, download_client_by_id, install_fabric_profile, ModLoader, ModProject};
use crate::instances::{slugify, Instance};
use crate::runner::LaunchProgress;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Read};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use zip::ZipArchive;

#[derive(Deserialize)]
struct PackEnv {
    client: Option<String>,
}

use std::path::{Component, Path, PathBuf};

fn safe_join_inside(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let rel_path = Path::new(rel);
    let mut clean = PathBuf::new();
    for comp in rel_path.components() {
        match comp {
            Component::Normal(p) => clean.push(p),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!("Небезопасный путь в архиве .mrpack (Path Traversal): {}", rel));
            }
        }
    }
    let joined = root.join(&clean);
    if !joined.starts_with(root) {
        return Err(format!("Путь выходит за пределы инстанса: {}", rel));
    }
    Ok(joined)
}

#[derive(Deserialize)]
struct PackFile {
    path: String,
    #[serde(default)]
    hashes: HashMap<String, String>,
    downloads: Vec<String>,
    env: Option<PackEnv>,
}

#[derive(Deserialize)]
struct MrpackIndex {
    name: String,
    dependencies: HashMap<String, String>,
    files: Vec<PackFile>,
}

#[derive(Deserialize)]
struct VerFile {
    url: String,
    primary: bool,
}

#[derive(Deserialize)]
struct VerInfo {
    id: String,
    files: Vec<VerFile>,
}

pub fn install_modpack_async(
    api_host: String,
    project: ModProject,
    game_ver: Option<String>,
    loader: ModLoader,
    preferred_ver_id: Option<String>,
    proxy_url: String,
    prog: Arc<Mutex<LaunchProgress>>,
) {
    if PACK_INSTALL_LOCK.swap(true, Ordering::SeqCst) {
        if let Ok(mut p) = prog.lock() {
            p.active = false;
            p.message = "⏳ Другая сборка уже устанавливается. Дождись завершения.".to_owned();
        }
        return;
    }
    thread::spawn(move || {
        struct LockGuard;
        impl Drop for LockGuard { fn drop(&mut self) { PACK_INSTALL_LOCK.store(false, Ordering::SeqCst); } }
        let _guard = LockGuard;
        let res = run_install(&api_host, &project, game_ver.as_deref(), loader, preferred_ver_id.as_deref(), &proxy_url, &prog);
        if let Ok(mut p) = prog.lock() {
            p.active = false;
            p.message = match res {
                Ok(msg) => msg,
                Err(e) => format!("❌ Ошибка установки модпака: {}", e),
            };
        }
    });
}

fn run_install(
    api_host: &str,
    project: &ModProject,
    game_ver: Option<&str>,
    loader: ModLoader,
    preferred_ver_id: Option<&str>,
    proxy_url: &str,
    prog: &Arc<Mutex<LaunchProgress>>,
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

    let http = client(proxy_url)?;
    let versions: Vec<VerInfo> = http.get(&url).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?.json().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let target = preferred_ver_id.and_then(|pid| versions.iter().find(|v| v.id == pid)).or_else(|| versions.first()).ok_or("Нет версии сборки под выбранный MC/загрузчик")?;
    let file = target.files.iter().find(|f| f.primary).or(target.files.first()).ok_or("Нет .mrpack файла")?;

    if let Ok(mut p) = prog.lock() {
        p.message = format!("Скачивание архива сборки «{}»...", project.title);
    }

    let zip_bytes = http.get(&file.url).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?.bytes().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let mut archive = ZipArchive::new(Cursor::new(zip_bytes)).map_err(|e| format!("Ошибка ZIP: {}", e))?;

    let mut index_str = String::new();
    archive
        .by_name("modrinth.index.json")
        .map_err(|_| "В архиве нет modrinth.index.json".to_owned())?
        .read_to_string(&mut index_str)
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    let index: MrpackIndex = serde_json::from_str(&index_str).map_err(|e| format!("Ошибка JSON индекса: {}", e))?;
    let mc_req = index.dependencies.get("minecraft").cloned().ok_or("В сборке не указана версия minecraft")?;
    let mut fab_req = index.dependencies.get("fabric-loader").cloned();
    if fab_req.is_some() {
        if let Ok(latest_list) = crate::api::fetch_fabric_loaders(&mc_req, proxy_url) {
            if let Some(newest) = latest_list.first() {
                fab_req = Some(newest.loader.version.clone());
            }
        }
    }

    let inst = Instance {
        id: slugify(&index.name),
        name: index.name.clone(),
        mc_version: mc_req.clone(),
        loader_name: if fab_req.is_some() { "Fabric".to_owned() } else { "Vanilla".to_owned() },
        fabric_version: fab_req.clone(),
        ram_gb: None,
        jvm_args: String::new(),
    };
    inst.save()?;
    let inst_dir = inst.dir();

    if let Ok(mut p) = prog.lock() {
        p.message = format!("Установка ядра MC {} для «{}»...", mc_req, index.name);
    }
    let _ = download_client_by_id(&mc_req, proxy_url);
    if let Some(ref fl) = fab_req {
        let _ = install_fabric_profile(&mc_req, fl, proxy_url);
    }

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
        let name = entry.name().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?.into_owned();
        if let Some(rel) = name.strip_prefix("overrides/") {
            if !rel.is_empty() && !name.ends_with('/') {
                let dest = safe_join_inside(&inst_dir, rel)?;
                if let Some(parent) = dest.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let mut buf = Vec::new();
                if entry.read_to_end(&mut buf).is_ok() {
                    let _ = fs::write(dest, buf);
                }
            }
        }
    }

    let tasks: Vec<(String, String, Option<String>)> = index
        .files
        .into_iter()
        .filter(|f| f.env.as_ref().and_then(|e| e.client.as_deref()) != Some("unsupported"))
        .filter_map(|f| {
            let sha = f.hashes.get("sha1").cloned();
            f.downloads.into_iter().next().map(|u| (u, f.path, sha))
        })
        .collect();

    let total = tasks.len();
    if let Ok(mut p) = prog.lock() {
        p.total = total;
        p.done = 0;
        p.message = format!("Установка модов сборки «{}»: 0 / {}", index.name, total);
    }

    let queue = Arc::new(Mutex::new(tasks));
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();

    for _ in 0..4 {
        let q = Arc::clone(&queue);
        let cnt = Arc::clone(&counter);
        let pr = Arc::clone(prog);
        let px = proxy_url.to_owned();
        let rt = inst_dir.clone();
        let pack_name = index.name.clone();

        handles.push(thread::spawn(move || {
            let Ok(hc) = client(&px) else { return };
            loop {
                let next = q.lock().unwrap_or_else(|e| e.into_inner()).pop();
                let Some((dl_url, rel_path, expected_sha1)) = next else { break };
                if let Ok(dest) = safe_join_inside(&rt, &rel_path) {
                    if !dest.exists() {
                        if let Some(parent) = dest.parent() {
                            let _ = fs::create_dir_all(parent);
                        }
                        if let Ok(resp) = hc.get(&dl_url).send() {
                            if let Ok(b) = resp.bytes() {
                                let hash_ok = if let Some(ref exp) = expected_sha1 {
                                    use sha1::{Digest, Sha1};
                                    let mut h = Sha1::new();
                                    h.update(&b);
                                    let act: String = h.finalize().iter().map(|byte| format!("{:02x}", byte)).collect();
                                    &act == exp
                                } else {
                                    true
                                };
                                if hash_ok {
                                    let _ = fs::write(&dest, &b);
                                } else {
                                    eprintln!("[MRPACK SHA1 MISMATCH]: {}", dest.display());
                                }
                            }
                        }
                    }
                }
                let done = cnt.fetch_add(1, Ordering::Relaxed) + 1;
                if let Ok(mut p) = pr.lock() {
                    p.done = done;
                    p.message = format!("Сборка «{}»: {} / {} модов", pack_name, done, total);
                }
            }
        }));
    }

    for h in handles {
        let _ = h.join();
    }

    let mut manifest = crate::mod_versions::load_manifest(&inst_dir);
    if let Ok(idx_again) = serde_json::from_str::<MrpackIndex>(&index_str) {
        for pf in idx_again.files {
            if let Some(dl) = pf.downloads.first() {
                let parts: Vec<&str> = dl.split('/').collect();
                if let Some(pos) = parts.iter().position(|&s| s == "data") {
                    if let (Some(&pid), Some(&vid)) = (parts.get(pos + 1), parts.get(pos + 3)) {
                        let fname = std::path::Path::new(&pf.path)
                            .file_name()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        if fname.ends_with(".jar") {
                            let title = fname.split('-').next().unwrap_or(&fname).to_owned();
                            manifest.insert(
                                fname.clone(),
                                crate::mod_versions::InstalledModMeta {
                                    project_id: pid.to_owned(),
                                    title,
                                    version_id: vid.to_owned(),
                                    version_number: "из сборки".to_owned(),
                                    filename: fname,
                                },
                            );
                        }
                    }
                }
            }
        }
        let _ = crate::mod_versions::save_manifest(&inst_dir, &manifest);
    }

    if let Ok(entries) = fs::read_dir(inst_dir.join("mods")) {
        for e in entries.flatten() {
            let fname = e.file_name().to_string_lossy().to_ascii_lowercase();
            if (fname.contains("controlify") || fname.contains("ixeris")) && fname.ends_with(".jar") {
                let mut disabled = e.path().into_os_string();
                disabled.push(".disabled");
                let _ = fs::rename(e.path(), disabled);
            }
        }
    }

    Ok(format!("✅ Сборка «{}» (MC {}) добавлена во вкладку Играть!", index.name, mc_req))
}
