use crate::api::client;
use crate::instances::Instance;
use crate::mod_versions::{load_manifest, save_manifest, InstalledModMeta, RemoteModVersion};
use serde::Serialize;
use sha2::{Digest, Sha512};
use std::collections::HashMap;
use std::fs;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone, Debug)]
pub struct ModUpdateItem {
    pub old_filename: String,
    pub project_id: String,
    pub title: String,
    pub current_ver: String,
    pub new_version: RemoteModVersion,
}

#[derive(Default)]
pub struct ModUpdaterState {
    pub busy: bool,
    pub status: Option<String>,
    pub updates: Vec<ModUpdateItem>,
}

#[derive(Serialize)]
struct BatchUpdateReq<'a> {
    hashes: Vec<String>,
    algorithm: &'a str,
    loaders: Vec<&'a str>,
    game_versions: Vec<&'a str>,
}

pub fn spawn_check_updates(
    state: Arc<Mutex<ModUpdaterState>>,
    api_host: String,
    inst: Instance,
    proxy_url: String,
) {
    if let Ok(mut st) = state.lock() {
        st.busy = true;
        st.updates.clear();
        st.status = Some("Проверка обновлений через Modrinth Batch API...".to_owned());
    }
    thread::spawn(move || {
        let res = check_updates_blocking(&api_host, &inst, &proxy_url);
        if let Ok(mut st) = state.lock() {
            st.busy = false;
            match res {
                Ok(list) => {
                    st.status = Some(if list.is_empty() {
                        "Все моды сборки обновлены до последних версий.".to_owned()
                    } else {
                        format!("Доступно обновлений: {}", list.len())
                    });
                    st.updates = list;
                }
                Err(e) => st.status = Some(format!("Ошибка проверки обновлений: {}", e)),
            }
        }
    });
}

fn check_updates_blocking(api_host: &str, inst: &Instance, proxy_url: &str) -> Result<Vec<ModUpdateItem>, String> {
    let manifest = load_manifest(&inst.dir());
    let mods_dir = inst.dir().join("mods");
    let mut hash_to_meta: HashMap<String, (String, InstalledModMeta)> = HashMap::new();

    if let Ok(entries) = fs::read_dir(&mods_dir) {
        for e in entries.flatten() {
            let fname = e.file_name().to_string_lossy().into_owned();
            if !fname.ends_with(".jar") { continue; }
            if let Ok(bytes) = fs::read(e.path()) {
                let mut h = Sha512::new();
                h.update(&bytes);
                let hex: String = h.finalize().iter().map(|b| format!("{:02x}", b)).collect();
                let meta = manifest.get(&fname).cloned().unwrap_or(InstalledModMeta {
                    project_id: String::new(),
                    title: fname.trim_end_matches(".jar").to_owned(),
                    version_id: String::new(),
                    version_number: "local".to_owned(),
                    filename: fname.clone(),
                });
                hash_to_meta.insert(hex, (fname, meta));
            }
        }
    }

    if hash_to_meta.is_empty() {
        return Ok(Vec::new());
    }

    let base = format!("{}://{}", "https", api_host.trim().trim_start_matches("https://").trim_end_matches('/'));
    let loaders_vec: Vec<&str> = inst.mod_loader().slug().into_iter().collect();
    let req_body = BatchUpdateReq {
        hashes: hash_to_meta.keys().cloned().collect(),
        algorithm: "sha512",
        loaders: loaders_vec,
        game_versions: vec![inst.mc_version.as_str()],
    };

    let http = client(proxy_url)?;
    let resp_map: HashMap<String, RemoteModVersion> = http
        .post(format!("{}/v2/version_files/update", base))
        .json(&req_body)
        .send()
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?
        .json()
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    let mut out = Vec::new();
    for (old_hash, new_ver) in resp_map {
        if let Some((old_fname, meta)) = hash_to_meta.get(&old_hash) {
            let new_primary_hash = new_ver.files.iter().find(|f| f.primary).or(new_ver.files.first()).and_then(|f| f.hashes.get("sha512"));
            if new_primary_hash.map(|h| !h.eq_ignore_ascii_case(&old_hash)).unwrap_or(false) {
                out.push(ModUpdateItem {
                    old_filename: old_fname.clone(),
                    project_id: meta.project_id.clone(),
                    title: meta.title.clone(),
                    current_ver: meta.version_number.clone(),
                    new_version: new_ver,
                });
            }
        }
    }
    out.sort_by(|a, b| a.title.cmp(&b.title));
    Ok(out)
}

pub fn spawn_apply_all_updates(
    state: Arc<Mutex<ModUpdaterState>>,
    inst: Instance,
    items: Vec<ModUpdateItem>,
    proxy_url: String,
) {
    if let Ok(mut st) = state.lock() {
        st.busy = true;
        st.status = Some(format!("Обновление {} модов через CAS...", items.len()));
    }
    thread::spawn(move || {
        let mods_dir = inst.dir().join("mods");
        let mut manifest = load_manifest(&inst.dir());
        let mut updated = 0usize;

        for item in &items {
            let Some(file) = item.new_version.files.iter().find(|f| f.primary).or(item.new_version.files.first()) else { continue; };
            let exp512 = file.hashes.get("sha512").map(String::as_str);
            let exp1 = file.hashes.get("sha1").map(String::as_str);
            if crate::cas::install_mod_via_cas(&file.url, &file.filename, exp512, exp1, &proxy_url, &mods_dir).is_ok() {
                if item.old_filename != file.filename {
                    let _ = fs::remove_file(mods_dir.join(&item.old_filename));
                    let _ = fs::remove_file(mods_dir.join(format!("{}.disabled", item.old_filename)));
                }
                manifest.remove(&item.old_filename);
                manifest.insert(
                    file.filename.clone(),
                    InstalledModMeta {
                        project_id: item.project_id.clone(),
                        title: item.title.clone(),
                        version_id: item.new_version.id.clone(),
                        version_number: item.new_version.version_number.clone(),
                        filename: file.filename.clone(),
                    },
                );
                updated += 1;
            }
        }

        let _ = save_manifest(&inst.dir(), &manifest);
        let _ = crate::cas::gc_unreferenced_blobs();

        if let Ok(mut st) = state.lock() {
            st.busy = false;
            st.updates.clear();
            st.status = Some(format!("Обновлено модов: {} из {} (CAS hard-link).", updated, items.len()));
        }
    });
}
