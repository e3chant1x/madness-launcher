use crate::api::{base_dir, client, ModLoader};
use crate::auth::Account;
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone, Default)]
pub struct LaunchProgress {
    pub active: bool,
    pub message: String,
    pub done: usize,
    pub total: usize,
}

#[derive(Deserialize, Debug)]
struct RuleOs {
    name: Option<String>,
}

#[derive(Deserialize, Debug)]
struct Rule {
    action: String,
    os: Option<RuleOs>,
}

#[derive(Deserialize, Debug)]
struct LibArtifact {
    path: String,
    url: String,
}

#[derive(Deserialize, Debug)]
struct LibDownloads {
    artifact: Option<LibArtifact>,
}

#[derive(Deserialize, Debug)]
struct Library {
    name: String,
    url: Option<String>,
    downloads: Option<LibDownloads>,
    rules: Option<Vec<Rule>>,
}

#[derive(Deserialize, Debug)]
struct AssetIndexInfo {
    id: String,
    url: String,
}

#[derive(Deserialize, Debug)]
struct VersionProfile {
    #[serde(rename = "mainClass")]
    main_class: String,
    libraries: Vec<Library>,
    #[serde(rename = "assetIndex")]
    asset_index: Option<AssetIndexInfo>,
}

fn is_allowed_on_linux(rules: &Option<Vec<Rule>>) -> bool {
    let Some(rules) = rules else { return true };
    let mut allowed = false;
    for r in rules {
        let ok = match &r.os {
            None => true,
            Some(os) => os.name.as_deref() == Some("linux"),
        };
        if ok {
            allowed = r.action == "allow";
        }
    }
    allowed
}

fn maven_to_path_and_url(coord: &str, base_url: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = coord.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let group_path = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    let classifier = if parts.len() >= 4 { format!("-{}", parts[3]) } else { String::new() };
    let rel = format!("{}/{}/{}/{}-{}{}.jar", group_path, artifact, version, artifact, version, classifier);
    let url = format!("{}/{}", base_url.trim_end_matches('/'), rel);
    Some((rel, url))
}

fn verify_file_sha1(path: &Path, expected_sha1: &str) -> bool {
    use sha1::{Digest, Sha1};
    let Ok(bytes) = fs::read(path) else { return false; };
    let mut h = Sha1::new();
    h.update(&bytes);
    let actual: String = h.finalize().iter().map(|b| format!("{:02x}", b)).collect();
    actual.eq_ignore_ascii_case(expected_sha1)
}

fn ensure_file_sha1(http: &reqwest::blocking::Client, url: &str, dest: &Path, expected_sha1: Option<&str>) -> Result<(), String> {
    if dest.is_file() {
        if let Some(exp) = expected_sha1 {
            if verify_file_sha1(dest, exp) {
                return Ok(());
            }
            let _ = fs::remove_file(dest);
        } else {
            return Ok(());
        }
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    }
    let bytes = http
        .get(url)
        .send()
        .map_err(|e| format!("Ошибка сети ({}): {}", url, e))?
        .bytes()
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    if let Some(exp) = expected_sha1 {
        use sha1::{Digest, Sha1};
        let mut h = Sha1::new();
        h.update(&bytes);
        let actual: String = h.finalize().iter().map(|b| format!("{:02x}", b)).collect();
        if !actual.eq_ignore_ascii_case(exp) {
            return Err(format!("Хэш SHA-1 не совпал для {}", dest.display()));
        }
    }
    let tmp = dest.with_extension("part.tmp");
    fs::write(&tmp, &bytes).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    fs::rename(&tmp, dest).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())
}

fn ensure_file(http: &reqwest::blocking::Client, url: &str, dest: &Path) -> Result<(), String> {
    ensure_file_sha1(http, url, dest, None)
}

fn extract_java_major(path: &Path) -> u32 {
    if let Some(root) = path.parent().and_then(|p| p.parent()) {
        if let Ok(rel) = fs::read_to_string(root.join("release")) {
            for line in rel.lines() {
                if let Some(v) = line.strip_prefix("JAVA_VERSION=") {
                    let clean = v.trim_matches('"');
                    let parts: Vec<u32> = clean.split('.').filter_map(|s| s.parse().ok()).collect();
                    if parts.first() == Some(&1) {
                        return parts.get(1).copied().unwrap_or(8);
                    }
                    if let Some(&m) = parts.first() {
                        return m;
                    }
                }
            }
        }
        if let Some(name) = root.file_name().and_then(|n| n.to_str()) {
            for num in name.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse::<u32>().ok()) {
                if num >= 8 && num <= 99 {
                    return num;
                }
            }
        }
    }
    0
}

fn resolve_java_bin(custom: &str, mc_ver: &str) -> Result<String, String> {
    let trimmed = custom.trim().trim_matches('"').trim();
    if !trimmed.is_empty() {
        let pb = Path::new(trimmed);
        if pb.is_file() {
            return Ok(trimmed.to_owned());
        }
        let bin_name = if cfg!(windows) { "javaw.exe" } else { "java" };
        let sub = pb.join("bin").join(bin_name);
        if sub.is_file() {
            return Ok(sub.to_string_lossy().into_owned());
        }
        return Err(format!("Указанный путь к Java не найден: {}", trimmed));
    }

    let parts: Vec<u32> = mc_ver.split('.').filter_map(|s| s.parse().ok()).collect();
    let (maj, min, patch) = (
        parts.first().copied().unwrap_or(1),
        parts.get(1).copied().unwrap_or(0),
        parts.get(2).copied().unwrap_or(0),
    );
    let req_java: u32 = if maj >= 26 {
        25
    } else if maj >= 2 || (maj == 1 && (min >= 21 || (min == 20 && patch >= 5))) {
        21
    } else if maj == 1 && min >= 17 {
        17
    } else {
        8
    };

    for tag in ["java_27", "java_25", "java_21", "java_17", "java_other"] {
        let min_v = match tag { "java_27" => 27, "java_25" => 25, "java_21" => 21, "java_17" => 17, _ => 8 };
        if min_v < req_java { continue; }
        if let Some(cached_java) = crate::pheromone_search::fast_resolve(tag) {
            crate::pheromone_search::reinforce_path(&cached_java, tag);
            crate::pheromone_search::spawn_background_scouts();
            return Ok(cached_java.to_string_lossy().into_owned());
        }
    }

    for target_j in [req_java, 25, 21, 17, 8] {
        if target_j < req_java { continue; }
        if let Some(p) = crate::java_installer::find_portable_java(target_j) {
            return Ok(p.to_string_lossy().into_owned());
        }
    }

    let mut search_roots: Vec<PathBuf> = Vec::new();
    #[cfg(target_os = "windows")]
    {
        search_roots.extend([
            PathBuf::from(r"C:\Program Files\Eclipse Adoptium"),
            PathBuf::from(r"C:\Program Files\Microsoft"),
            PathBuf::from(r"C:\Program Files\Java"),
            PathBuf::from(r"C:\"),
        ]);
        if let Ok(appdata) = std::env::var("APPDATA") {
            search_roots.push(Path::new(&appdata).join("ModrinthApp").join("meta").join("java_versions"));
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        search_roots.push(crate::config::LauncherConfig::load().jvm_dir.into());
        if let Ok(home) = std::env::var("HOME") {
            search_roots.push(Path::new(&home).join(".local/share/ModrinthApp/meta/java_versions"));
        }
        search_roots.push(PathBuf::from("/usr/lib/jvm"));
    }

    let bin_name = if cfg!(windows) { "javaw.exe" } else { "java" };
    let mut found: Vec<(u32, PathBuf)> = Vec::new();

    for root in search_roots {
        if let Ok(entries) = fs::read_dir(&root) {
            for e in entries.flatten() {
                let p = e.path();
                let direct = p.join("bin").join(bin_name);
                if direct.is_file() {
                    found.push((extract_java_major(&direct), direct));
                } else if let Ok(sub_entries) = fs::read_dir(&p) {
                    for se in sub_entries.flatten() {
                        let sub_bin = se.path().join("bin").join(bin_name);
                        if sub_bin.is_file() {
                            found.push((extract_java_major(&sub_bin), sub_bin));
                        }
                    }
                }
            }
        }
    }

    found.sort_by_key(|(ver, _)| *ver);

    if let Some((_, exact)) = found.iter().find(|(v, _)| *v == req_java) {
        return Ok(exact.to_string_lossy().into_owned());
    }
    if let Some((_, compat)) = found.iter().find(|(v, _)| *v >= req_java) {
        return Ok(compat.to_string_lossy().into_owned());
    }

    #[cfg(target_os = "windows")]
    {
        if std::process::Command::new("javaw.exe").arg("-version").output().is_ok() {
            return Ok("javaw.exe".to_owned());
        }
        return Err(crate::errors::LauncherError::JavaNotFound.to_user_string());
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some((_, best)) = found.last() {
            return Ok(best.to_string_lossy().into_owned());
        }
        Ok("java".to_owned())
    }
}

fn lib_key(coord: &str) -> String {
    let parts: Vec<&str> = coord.split(':').collect();
    if parts.len() >= 4 {
        format!("{}:{}:{}", parts[0], parts[1], parts[3])
    } else if parts.len() >= 2 {
        format!("{}:{}", parts[0], parts[1])
    } else {
        coord.to_owned()
    }
}

fn collect_libs(
    libs: &[Library],
    http: &reqwest::blocking::Client,
    libs_dir: &Path,
    cp: &mut Vec<PathBuf>,
    seen: &mut std::collections::HashSet<String>,
) -> Result<(), String> {
    let default_maven = format!("{}://{}", "https", ["maven", "fabricmc", "net"].join("."));
    for lib in libs {
        if !is_allowed_on_linux(&lib.rules) {
            continue;
        }
        let key = lib_key(&lib.name);
        if !seen.insert(key) {
            continue;
        }
        if let Some(dl) = &lib.downloads {
            if let Some(art) = &dl.artifact {
                let dest = libs_dir.join(&art.path);
                ensure_file(http, &art.url, &dest)?;
                cp.push(dest);
                continue;
            }
        }
        let repo = lib.url.as_deref().unwrap_or(&default_maven);
        if let Some((rel, url)) = maven_to_path_and_url(&lib.name, repo) {
            let dest = libs_dir.join(&rel);
            ensure_file(http, &url, &dest)?;
            cp.push(dest);
        }
    }
    Ok(())
}

fn download_assets_parallel(
    idx_path: &Path,
    objects_dir: &Path,
    proxy_url: &str,
    prog: &Arc<Mutex<LaunchProgress>>,
) -> Result<(), String> {
    let raw = fs::read_to_string(idx_path).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let val: serde_json::Value = serde_json::from_str(&raw).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let Some(objs) = val.get("objects").and_then(|o| o.as_object()) else {
        return Ok(());
    };

    let host = ["resources", "download", "minecraft", "net"].join(".");
    let mut missing: Vec<(String, PathBuf)> = Vec::new();

    for (_name, item) in objs {
        if let Some(hash) = item.get("hash").and_then(|h| h.as_str()) {
            if hash.len() < 2 {
                continue;
            }
            let prefix = &hash[0..2];
            let dest = objects_dir.join(prefix).join(hash);
            if !dest.is_file() || !verify_file_sha1(&dest, hash) {
                let url = format!("{}://{}/{}/{}", "https", host, prefix, hash);
                missing.push((url, dest));
            }
        }
    }

    let total = missing.len();
    if total == 0 {
        return Ok(());
    }

    if let Ok(mut p) = prog.lock() {
        p.total = total;
        p.done = 0;
        p.message = format!("Скачивание ассетов: 0 / {}", total);
    }

    let queue = Arc::new(Mutex::new(missing));
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();

    for _ in 0..12 {
        let q = Arc::clone(&queue);
        let cnt = Arc::clone(&counter);
        let pr = Arc::clone(prog);
        let proxy = proxy_url.to_owned();

        handles.push(thread::spawn(move || {
            let Ok(http) = client(&proxy) else { return };
            loop {
                let task = {
                    let mut guard = q.lock().unwrap_or_else(|e| e.into_inner());
                    guard.pop()
                };
                let Some((url, dest)) = task else { break };
                let sha1_opt = dest.file_name().and_then(|s| s.to_str()).map(str::to_owned);
                let _ = ensure_file_sha1(&http, &url, &dest, sha1_opt.as_deref());
                let finished = cnt.fetch_add(1, Ordering::Relaxed) + 1;
                if let Ok(mut p) = pr.lock() {
                    p.done = finished;
                    p.message = format!("Скачивание ассетов: {} / {}", finished, total);
                }
            }
        }));
    }

    for h in handles {
        let _ = h.join();
    }
    Ok(())
}

pub fn launch_game_async(
    mc_ver: String,
    loader: ModLoader,
    fabric_ver: Option<String>,
    account: Account,
    ram_gb: u32,
    jvm_args: String,
    proxy_url: String,
    java_custom: String,
    game_dir: PathBuf,
    auto_server: Option<String>,
    prog: Arc<Mutex<LaunchProgress>>,
    logs: crate::logs::SharedLogs,
    running_clients: crate::multi_launch::SharedClients,
    afk_cfg: crate::afk_timer::AfkConfig,
) {
    thread::spawn(move || {
        let mut acc = account;
        let cid = crate::config::LauncherConfig::load().ms_client_id;
        if let Ok(true) = acc.refresh_if_needed(&cid, &proxy_url) {
            if let Ok(mut lg) = logs.lock() {
                lg.push_line("Сессия Microsoft автоматически обновлена через refresh_token.".to_owned(), false);
            }
        }
        let res = run_pipeline(&mc_ver, loader, fabric_ver.as_deref(), &acc, ram_gb, &jvm_args, &proxy_url, &java_custom, &game_dir, auto_server.as_deref(), &prog, &logs, &running_clients, &afk_cfg);
        if let Ok(mut p) = prog.lock() {
            p.active = false;
            p.message = match res {
                Ok(msg) => msg,
                Err(e) => format!("Ошибка запуска: {}", e),
            };
        }
    });
}

fn extract_legacy_natives(raw_json: &str, libs_dir: &Path, natives_dir: &Path, proxy_url: &str) {
    let Ok(ver_val) = serde_json::from_str::<serde_json::Value>(raw_json) else { return };
    let Some(libs) = ver_val.get("libraries").and_then(|v| v.as_array()) else { return };
    let Ok(hc) = crate::api::client(proxy_url) else { return };
    for lib in libs {
        let Some(nat_key) = lib.get("natives").and_then(|n| n.get("linux")).and_then(|v| v.as_str()) else { continue };
        let Some(cls) = lib.get("downloads").and_then(|d| d.get("classifiers")).and_then(|c| c.get(nat_key)) else { continue };
        let (Some(path_rel), Some(url)) = (cls.get("path").and_then(|v| v.as_str()), cls.get("url").and_then(|v| v.as_str())) else { continue };
        let jar_dest = libs_dir.join(path_rel);
        if !jar_dest.exists() {
            if let Some(p) = jar_dest.parent() { let _ = fs::create_dir_all(p); }
            if let Ok(resp) = hc.get(url).send() {
                if let Ok(b) = resp.bytes() { let _ = fs::write(&jar_dest, &b); }
            }
        }
        if let Ok(file) = fs::File::open(&jar_dest) {
            if let Ok(mut zip) = zip::ZipArchive::new(file) {
                for i in 0..zip.len() {
                    if let Ok(mut entry) = zip.by_index(i) {
                        let Ok(ename_cow) = entry.name() else { continue };
                        let ename = ename_cow.as_ref();
                        if ename.ends_with(".so") {
                            if let Some(fname) = Path::new(ename).file_name() {
                                let out_so = natives_dir.join(fname);
                                if !out_so.exists() {
                                    let mut buf = Vec::new();
                                    if std::io::Read::read_to_end(&mut entry, &mut buf).is_ok() {
                                        let _ = fs::write(out_so, buf);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn run_pipeline(
    mc_ver: &str,
    loader: ModLoader,
    fabric_ver: Option<&str>,
    account: &Account,
    ram_gb: u32,
    jvm_args: &str,
    proxy_url: &str,
    java_custom: &str,
    game_dir: &Path,
    auto_server: Option<&str>,
    prog: &Arc<Mutex<LaunchProgress>>,
    logs: &crate::logs::SharedLogs,
    running_clients: &crate::multi_launch::SharedClients,
    afk_cfg: &crate::afk_timer::AfkConfig,
) -> Result<String, String> {
    let java_bin = resolve_java_bin(java_custom, mc_ver)?;
    crate::pheromone_search::reinforce_path(Path::new(&java_bin), if mc_ver.starts_with("26") { "java_25" } else { "java_21" });
    crate::pheromone_search::reinforce_path(&game_dir.join("mods"), "mods");
    crate::pheromone_search::reinforce_path(&game_dir.join("saves"), "saves");
    crate::pheromone_search::spawn_background_scouts();
    let root = base_dir();
    let http = client(proxy_url)?;
    let libs_dir = root.join("libraries");
    let assets_dir = root.join("assets");
    fs::create_dir_all(assets_dir.join("indexes")).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    fs::create_dir_all(assets_dir.join("objects")).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    let vanilla_json = root.join("versions").join(mc_ver).join(format!("{}.json", mc_ver));
    let vanilla_jar = root.join("versions").join(mc_ver).join(format!("{}.jar", mc_ver));
    if !vanilla_jar.exists() {
        return Err("Сначала нажми «⬇ Скачать клиент и профиль»!".to_owned());
    }

    if let Ok(mut p) = prog.lock() {
        p.message = "Проверка библиотек Java...".to_owned();
    }

    let raw_v = fs::read_to_string(&vanilla_json).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let vanilla: VersionProfile = serde_json::from_str(&raw_v).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let mut cp: Vec<PathBuf> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut main_class = vanilla.main_class.clone();
    let mut loader_jvm_args: Vec<String> = Vec::new();
    let mut loader_game_args: Vec<String> = Vec::new();

    if loader == ModLoader::Horizon {
        if let Ok(mut lg) = logs.lock() {
            lg.clear();
            lg.push_line("=== Запуск нативного движка HORIZON (Rust + Vulkan + JVM Port) ===".into(), false);
        }
        crate::horizon_patcher::ensure_horizon_jvm_patch(logs)?;
        let staged_cnt = crate::horizon_patcher::stage_java_mods_for_horizon(game_dir, logs);
        if let Ok(mut lg) = logs.lock() {
            lg.push_line(format!("[Horizon-Port] Подготовлено Java .jar модов: {}", staged_cnt), false);
        }
        let bin = crate::horizon_patcher::ensure_horizon_binary(prog, logs)?;
        let res_dir = crate::horizon_patcher::ensure_horizon_resources(prog, logs)?;
        if let Ok(mut p) = prog.lock() { p.active = false; }
        let mut hcmd = Command::new(&bin);
        hcmd.current_dir(game_dir)
            .arg("--resources").arg(&res_dir)
            .arg("--game-dir").arg(game_dir)
            .arg("--name").arg(&account.username);
        let mut child = hcmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
            .map_err(|e| format!("Ошибка запуска Horizon ({}): {}", bin.display(), e))?;
        if let Some(out) = child.stdout.take() {
            let lg_out = Arc::clone(logs);
            thread::spawn(move || {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    if let Ok(mut lg) = lg_out.lock() { lg.push_line(line, false); }
                }
            });
        }
        if let Some(err) = child.stderr.take() {
            let lg_err = Arc::clone(logs);
            thread::spawn(move || {
                for line in BufReader::new(err).lines().map_while(Result::ok) {
                    if let Ok(mut lg) = lg_err.lock() { lg.push_line(line, true); }
                }
            });
        }
        let lg_wait = Arc::clone(logs);
        thread::spawn(move || {
            let msg = match child.wait() {
                Ok(st) => format!("=== Horizon завершён (код: {}) ===", st),
                Err(e) => format!("=== Ошибка ожидания Horizon: {} ===", e),
            };
            if let Ok(mut lg) = lg_wait.lock() { lg.push_line(msg, false); }
        });
        return Ok(format!("🚀 Horizon (Rust + JVM Port) запущен для {}! Модов в порту: {}", &account.username, staged_cnt));
    }

    if loader == ModLoader::NeoForge {
        if let Ok(mut p) = prog.lock() {
            p.message = format!("Установка и подготовка NeoForge для MC {}...", mc_ver);
        }
        let nf = crate::neoforge::ensure_neoforge_profile(mc_ver, &java_bin, proxy_url)?;
        main_class = nf.main_class;
        loader_jvm_args = nf.extra_jvm_args;
        loader_game_args = nf.extra_game_args;
        for jar in nf.lib_jars {
            let key = jar.to_string_lossy().into_owned();
            if seen.insert(key) {
                cp.push(jar);
            }
        }
    } else if loader != ModLoader::Vanilla {
        let fver = fabric_ver.ok_or("Не выбрана версия Fabric Loader")?;
        let pid = format!("fabric-loader-{}-{}", fver, mc_ver);
        let fjson = root.join("versions").join(&pid).join(format!("{}.json", pid));
        if !fjson.exists() {
            return Err("Профиль Fabric не скачан — нажми «⬇ Скачать клиент и профиль»!".to_owned());
        }
        let raw_f = fs::read_to_string(&fjson).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
        let fab: VersionProfile = serde_json::from_str(&raw_f).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
        main_class = fab.main_class;
        collect_libs(&fab.libraries, &http, &libs_dir, &mut cp, &mut seen)?;
    }

    collect_libs(&vanilla.libraries, &http, &libs_dir, &mut cp, &mut seen)?;
    let inst_meta: Option<crate::instances::Instance> = fs::read_to_string(game_dir.join("instance.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let use_patch = inst_meta.as_ref().map(|i| i.use_patched_core).unwrap_or(false);
    let gc_mode = inst_meta.as_ref().map(|i| i.gc_mode).unwrap_or_default();
    let prof_on = inst_meta.as_ref().map(|i| i.enable_profiler).unwrap_or(false);
    let (active_jar, applied_classes) = crate::core_patcher::resolve_core_jar(&vanilla_jar, game_dir, use_patch)?;
    if applied_classes > 0 {
        if let Ok(mut lg) = logs.lock() {
            lg.push_line(format!("[CORE PATCH] Применено классов ядра: {} -> {}", applied_classes, active_jar.display()), false);
        }
    }
    cp.push(active_jar);

    let asset_id = if let Some(ai) = &vanilla.asset_index {
        let idx_path = assets_dir.join("indexes").join(format!("{}.json", ai.id));
        ensure_file(&http, &ai.url, &idx_path)?;
        download_assets_parallel(&idx_path, &assets_dir.join("objects"), proxy_url, prog)?;
        ai.id.clone()
    } else {
        "legacy".to_owned()
    };

    let cp_str = cp.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join(if cfg!(windows) { ";" } else { ":" });
    let natives_dir = root.join("natives").join(mc_ver);
    fs::create_dir_all(&natives_dir).map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    extract_legacy_natives(&raw_v, &libs_dir, &natives_dir, proxy_url);

    let use_nv = crate::config::LauncherConfig::load().nvidia_offload;
    let mut cmd = Command::new(&java_bin);
    cmd.current_dir(game_dir)
        .arg(format!("-Xmx{}G", ram_gb));
    #[cfg(target_os = "linux")]
    if use_nv {
        cmd.env("WAYLAND_DISPLAY", "")
            .env("GDK_BACKEND", "x11")
            .env("__NV_PRIME_RENDER_OFFLOAD", "1")
            .env("__GLX_VENDOR_LIBRARY_NAME", "nvidia")
            .env("__VK_LAYER_NV_optimus", "NVIDIA_only")
            .arg("-Dorg.lwjgl.opengl.libname=libGLX_nvidia.so.0");
    }
        let log_xml = game_dir.join("madness-log4j2.xml");
    let _ = fs::write(&log_xml, r#"<?xml version="1.0" encoding="UTF-8"?>
<Configuration status="OFF">
  <Appenders>
    <Console name="SysOut" target="SYSTEM_OUT"><PatternLayout pattern="[%d{HH:mm:ss}] [%t/%level]: %msg%n"/></Console>
  </Appenders>
  <Loggers>
    <Root level="error"><AppenderRef ref="SysOut"/></Root>
  </Loggers>
</Configuration>"#);

    cmd.arg("-Dterminal.jline=false")
        .arg("-Dterminal.ansi=false")
        .arg(format!("-Dlog4j.configurationFile={}", log_xml.display()))
        .arg("--enable-native-access=ALL-UNNAMED").arg("-XX:+UnlockDiagnosticVMOptions")
        .arg("-XX:-BytecodeVerificationLocal")
        .arg("-XX:-BytecodeVerificationRemote")
        .arg("-XX:+ParallelRefProcEnabled");

    if !account.is_microsoft {
        cmd.arg("-Dminecraft.api.auth.host=http://127.0.0.1:0")
            .arg("-Dminecraft.api.account.host=http://127.0.0.1:0")
            .arg("-Dminecraft.api.session.host=http://127.0.0.1:0")
            .arg("-Dminecraft.api.services.host=http://127.0.0.1:0");
    }

    for flag in gc_mode.jvm_flags() {
        cmd.arg(flag);
    }
    let prof_session = if prof_on {
        let lbl = format!("MC {} {}", mc_ver, if applied_classes > 0 { "PATCH" } else { "VANILLA" });
        let (sess, pflags) = crate::profiler::prepare_profile_session(game_dir, &lbl, applied_classes > 0, applied_classes, gc_mode);
        for pf in pflags {
            cmd.arg(pf);
        }
        Some(sess)
    } else {
        None
    };
    for arg in &loader_jvm_args {
        cmd.arg(arg);
    }
    for extra in jvm_args.split_whitespace() {
        cmd.arg(extra);
    }
    cmd
        .arg(format!("-Djava.library.path={}", natives_dir.display()))
        .arg(format!("-Dmadness.pack={}", game_dir.file_name().and_then(|s| s.to_str()).unwrap_or("Madness Pack")))
        .arg("-cp")
        .arg(&cp_str)
        .arg(&main_class)
        .arg("--username").arg(&account.username)
        .arg("--version").arg(mc_ver)
        .arg("--gameDir").arg(game_dir)
        .arg("--assetsDir").arg(&assets_dir)
        .arg("--assetIndex").arg(&asset_id)
        .arg("--uuid").arg(&account.uuid)
        .arg("--accessToken").arg(&account.access_token)
        .arg("--userType").arg(if account.is_microsoft { "msa" } else { "legacy" })
        .args(&loader_game_args);
    if let Some(target) = auto_server.map(str::trim).filter(|v| !v.is_empty()) {
        if let Some(world_dir) = target.strip_prefix("world:") {
            cmd.arg("--quickPlaySingleplayer").arg(world_dir);
        } else {
            let minor = mc_ver.split('.').nth(1).and_then(|v| v.parse::<u32>().ok()).unwrap_or(20);
            if minor >= 20 {
                cmd.arg("--quickPlayMultiplayer").arg(target);
            } else {
                let mut parts = target.splitn(2, ':');
                let host = parts.next().unwrap_or(target);
                let port = parts.next().unwrap_or("25565");
                cmd.arg("--server").arg(host).arg("--port").arg(port);
            }
        }
    }
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Ошибка запуска ({}): {}", java_bin, e))?;
    let child_pid = child.id();
    let afk_stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let inst_id_str = game_dir.file_name().and_then(|s| s.to_str()).unwrap_or("instance").to_owned();
    crate::multi_launch::register_client(running_clients, crate::multi_launch::RunningClient {
        pid: child_pid,
        instance_id: inst_id_str.clone(),
        instance_name: inst_id_str,
        profile_nick: account.username.clone(),
        started_at: std::time::Instant::now(),
        afk_stop: Arc::clone(&afk_stop),
    });
    crate::afk_timer::spawn_for_pid(child_pid, afk_cfg.clone(), Arc::clone(&afk_stop), Arc::clone(logs));

    if let Ok(mut lg) = logs.lock() {
        lg.clear();
        lg.push_line(format!("=== Запуск Minecraft {} ({}) | Java: {} ===", mc_ver, loader.label(), java_bin), false);
    }

    if let Some(out) = child.stdout.take() {
        let lg_out = Arc::clone(logs);
        thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if let Ok(mut lg) = lg_out.lock() {
                    lg.push_line(line, false);
                }
            }
        });
    }
    if let Some(err) = child.stderr.take() {
        let lg_err = Arc::clone(logs);
        thread::spawn(move || {
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                if let Ok(mut lg) = lg_err.lock() {
                    lg.push_line(line, true);
                }
            }
        });
    }
    let lg_wait = Arc::clone(logs);
    let gdir_wait = game_dir.to_path_buf();
    let rc_wait = Arc::clone(running_clients);
    let stop_wait = Arc::clone(&afk_stop);
    thread::spawn(move || {
        let (code_msg, crashed) = match child.wait() {
            Ok(st) => (format!("=== Процесс игры завершён (код: {}) ===", st), !st.success()),
            Err(e) => (format!("=== Ошибка ожидания процесса игры: {} ===", e), true),
        };
        stop_wait.store(true, Ordering::Relaxed);
        crate::multi_launch::unregister_pid(&rc_wait, child_pid);
        let prof_summary = prof_session.as_ref().and_then(|s| crate::profiler::finalize_profile_session(&gdir_wait, s));
        if let Ok(mut lg) = lg_wait.lock() {
            if let Some(rec) = prof_summary {
                lg.push_line(format!("=== [PROFILER] GC: {} | Avg: {:.2}ms | P99: {:.2}ms | Max: {:.2}ms ===", rec.gc_count, rec.avg_pause_ms, rec.p99_pause_ms, rec.max_pause_ms), false);
            }
            lg.push_line(code_msg, crashed);
            if crashed {
                lg.pending_crash_dir = Some(gdir_wait);
            }
            lg.flush();
        }
    });

    Ok(format!("🚀 Minecraft {} ({}) запущен для {}!", mc_ver, loader.label(), &account.username))
}
