use crate::api::{base_dir, ModLoader};
use crate::instances::Instance;
use eframe::egui;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

pub fn fuzzy_score(query: &str, target: &str) -> Option<i32> {
    let q: Vec<char> = query.trim().to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
    if q.is_empty() { return Some(0); }
    let t: Vec<char> = target.to_lowercase().chars().collect();
    let (mut qi, mut score, mut streak) = (0, 0i32, 0i32);

    for (ti, &tc) in t.iter().enumerate() {
        if qi < q.len() && tc == q[qi] {
            qi += 1;
            streak += 1;
            score += 10 + streak * 5;
            if ti == 0 || !t[ti - 1].is_alphanumeric() { score += 15; }
        } else {
            streak = 0;
        }
    }
    if qi == q.len() { Some(score - (t.len() as i32)) } else { None }
}

pub fn handle_dropped_jars(ctx: &egui::Context, inst: Option<&Instance>, api_host: &str, proxy: &str) -> Option<String> {
    let dropped = ctx.input(|i| i.raw.dropped_files.clone());
    if dropped.is_empty() { return None; }
    let Some(inst) = inst else { return Some("Сначала выберите сборку, чтобы перетащить в неё моды!".to_owned()); };

    let mods_dir = inst.dir().join("mods");
    let _ = fs::create_dir_all(&mods_dir);
    let mut added = Vec::new();

    for file in dropped {
        let path = file.path();
        if path.extension().and_then(|s| s.to_str()) != Some("jar") { continue; }
        let fname = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if fs::copy(&path, mods_dir.join(&fname)).is_ok() { added.push(fname); }
    }
    if added.is_empty() { return None; }

    let conflicts = crate::conflict_solver::analyze_instance_mods(&inst.dir(), &inst.mc_version);
    let missing_ids: Vec<String> = conflicts.into_iter()
        .filter(|c| c.kind == crate::conflict_solver::ConflictKind::MissingDependency)
        .map(|c| c.target_mod_id)
        .collect();

    if !missing_ids.is_empty() && inst.mod_loader() != ModLoader::Vanilla {
        let (host, px, gv, ld, dir) = (api_host.to_owned(), proxy.to_owned(), inst.mc_version.clone(), inst.mod_loader(), mods_dir);
        std::thread::spawn(move || {
            for dep_slug in missing_ids {
                if let Ok((hits, _)) = crate::api::search_projects(&host, &dep_slug, "mod", Some(&gv), ld, 0, "downloads", &px) {
                    if let Some(proj) = hits.into_iter().next() {
                        let _ = crate::api::install_mod(&host, &proj, Some(&gv), ld, &px, dir.clone());
                    }
                }
            }
        });
    }
    Some(format!("Установлено через Drag & Drop: {} (проверка зависимостей запущена)", added.join(", ")))
}

pub fn export_crash_bundle(inst: Option<&Instance>, ram_gb: u32, java_path: &str) -> Result<PathBuf, String> {
    let out_dir = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).map(|h| PathBuf::from(h).join("Downloads")).ok().filter(|d| d.is_dir()).unwrap_or_else(|| base_dir().join("exports"));
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let zip_path = out_dir.join(format!("madness-crash-{}.zip", ts));

    let mut zip = ZipWriter::new(File::create(&zip_path).map_err(|e| e.to_string())?);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    if let Ok(b) = fs::read(base_dir().join("logs").join("latest.log")) {
        let _ = zip.start_file("latest.log", opts);
        let _ = zip.write_all(&b);
    }
    if let Some(inst) = inst {
        if let Ok(entries) = fs::read_dir(inst.dir().join("crash-reports")) {
            if let Some(newest) = entries.flatten().max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok()) {
                if let Ok(b) = fs::read(newest.path()) {
                    let _ = zip.start_file(newest.file_name().to_string_lossy(), opts);
                    let _ = zip.write_all(&b);
                }
            }
        }
        if let Ok(b) = fs::read(inst.dir().join("mods_manifest.json")) {
            let _ = zip.start_file("mods_manifest.json", opts);
            let _ = zip.write_all(&b);
        }
    }

    let mut sys = sysinfo::System::new();
    sys.refresh_memory();
    let sys_txt = format!(
        "OS: {}\nRAM Total: {:.1} GB | Allocated: {} GB\nJava: {}\nInstance: {}\n",
        std::env::consts::OS,
        sys.total_memory() as f64 / 1_073_741_824.0,
        ram_gb,
        if java_path.is_empty() { "Auto" } else { java_path },
        inst.map(|i| format!("{} ({} {})", i.name, i.mc_version, i.loader_name)).unwrap_or_else(|| "None".into())
    );
    let _ = zip.start_file("system_info.txt", opts);
    let _ = zip.write_all(sys_txt.as_bytes());
    zip.finish().map_err(|e| e.to_string())?;
    Ok(zip_path)
}

pub fn apply_turbo_preset(ram_gb: &mut u32, inst: Option<&mut Instance>) -> String {
    let mut sys = sysinfo::System::new();
    sys.refresh_memory();
    let optimal = (((sys.total_memory() / 1_073_741_824) as u32 * 3) / 4).clamp(4, 16);
    *ram_gb = optimal;
    if let Some(i) = inst {
        i.ram_gb = Some(optimal);
        i.jvm_args = "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=35 -XX:+AlwaysPreTouch".to_owned();
        let _ = i.save();
    }
    format!("Турбо-режим: выделено {} ГБ ОЗУ + агрессивные флаги G1GC.", optimal)
}

pub fn apply_eco_preset(ram_gb: &mut u32, inst: Option<&mut Instance>) -> String {
    *ram_gb = 3;
    if let Some(i) = inst {
        i.ram_gb = Some(3);
        i.jvm_args = "-XX:+UseSerialGC -XX:MinHeapFreeRatio=10 -XX:MaxHeapFreeRatio=20".to_owned();
        let _ = i.save();
    }
    "Эконом-режим: 3 ГБ ОЗУ и минимальное потребление фона.".to_owned()
}
