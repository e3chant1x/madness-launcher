use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

fn collect_override_files(root: &Path, cur: &Path, out: &mut HashMap<String, PathBuf>) {
    let Ok(rd) = fs::read_dir(cur) else { return; };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_override_files(root, &p, out);
        } else if p.is_file() {
            if let Ok(rel) = p.strip_prefix(root) {
                out.insert(rel.to_string_lossy().replace('\\', "/"), p);
            }
        }
    }
}

fn newest_mtime(paths: &[PathBuf]) -> Option<SystemTime> {
    paths.iter().filter_map(|p| fs::metadata(p).ok()?.modified().ok()).max()
}

pub fn resolve_core_jar(vanilla_jar: &Path, inst_dir: &Path, enabled: bool) -> Result<(PathBuf, usize), String> {
    if !enabled {
        return Ok((vanilla_jar.to_path_buf(), 0));
    }
    let patch_dir = inst_dir.join("core_patch");
    let classes_dir = patch_dir.join("classes");
    let custom_jar = patch_dir.join("custom_client.jar");
    let _ = fs::create_dir_all(&classes_dir);

    if custom_jar.is_file() {
        return Ok((custom_jar, 1));
    }
    let mut overrides = HashMap::new();
    collect_override_files(&classes_dir, &classes_dir, &mut overrides);
    if overrides.is_empty() {
        return Ok((vanilla_jar.to_path_buf(), 0));
    }

    let out_jar = patch_dir.join("patched_client.jar");
    let mut check_paths: Vec<PathBuf> = overrides.values().cloned().collect();
    check_paths.push(vanilla_jar.to_path_buf());
    if let (Ok(out_meta), Some(src_time)) = (fs::metadata(&out_jar), newest_mtime(&check_paths)) {
        if out_meta.modified().map(|t| t >= src_time).unwrap_or(false) {
            return Ok((out_jar, overrides.len()));
        }
    }

    let raw = fs::read(vanilla_jar).map_err(|e| format!("Не прочитан vanilla.jar: {}", e))?;
    let mut archive = ZipArchive::new(Cursor::new(raw)).map_err(|e| format!("ZIP ошибка: {}", e))?;
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let mut applied = 0usize;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().map_err(|e| e.to_string())?.into_owned();
        if name.ends_with('/') { continue; }
        let up = name.to_ascii_uppercase();
        if up.starts_with("META-INF/") && (up.ends_with(".SF") || up.ends_with(".RSA") || up.ends_with(".DSA") || up.ends_with(".EC")) {
            continue;
        }
        writer.start_file(&name, opts).map_err(|e| e.to_string())?;
        if let Some(ov_path) = overrides.remove(&name) {
            writer.write_all(&fs::read(&ov_path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            applied += 1;
        } else {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
            writer.write_all(&buf).map_err(|e| e.to_string())?;
        }
    }
    for (name, ov_path) in overrides {
        writer.start_file(&name, opts).map_err(|e| e.to_string())?;
        writer.write_all(&fs::read(&ov_path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        applied += 1;
    }

    let finished = writer.finish().map_err(|e| e.to_string())?.into_inner();
    File::create(&out_jar).map_err(|e| e.to_string())?.write_all(&finished).map_err(|e| e.to_string())?;
    Ok((out_jar, applied))
}
