use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
pub struct BackupSnapshot {
    pub id: String,
    pub path: PathBuf,
    pub label: String,
    pub mods_count: usize,
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    if !src.exists() {
        return Ok(());
    }
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)?.flatten() {
        let p = entry.path();
        let target = dst.join(entry.file_name());
        if p.is_dir() {
            copy_dir_recursive(&p, &target)?;
        } else {
            fs::copy(&p, &target)?;
        }
    }
    Ok(())
}

pub fn create_snapshot(inst_dir: &Path, reason: &str) -> Result<String, String> {
    let backups_root = inst_dir.join(".backups");
    fs::create_dir_all(&backups_root).map_err(|e| e.to_string())?;
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let clean_reason: String = reason
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .take(20)
        .collect();
    let snap_name = format!("snap_{}_{}", ts, clean_reason);
    let snap_dir = backups_root.join(&snap_name);
    fs::create_dir_all(&snap_dir).map_err(|e| e.to_string())?;

    copy_dir_recursive(&inst_dir.join("mods"), &snap_dir.join("mods")).map_err(|e| e.to_string())?;
    copy_dir_recursive(&inst_dir.join("config"), &snap_dir.join("config")).map_err(|e| e.to_string())?;

    // Храним только последние 3 бэкапа
    let mut snaps = list_snapshots(inst_dir);
    if snaps.len() > 3 {
        snaps.sort_by(|a, b| b.id.cmp(&a.id));
        for old in snaps.into_iter().skip(3) {
            let _ = fs::remove_dir_all(&old.path);
        }
    }
    Ok(snap_name)
}

pub fn list_snapshots(inst_dir: &Path) -> Vec<BackupSnapshot> {
    let backups_root = inst_dir.join(".backups");
    let Ok(entries) = fs::read_dir(&backups_root) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        let id = entry.file_name().to_string_lossy().to_string();
        if !id.starts_with("snap_") {
            continue;
        }
        let mods_count = fs::read_dir(p.join("mods"))
            .map(|rd| rd.flatten().filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("jar")).count())
            .unwrap_or(0);
        let parts: Vec<&str> = id.splitn(3, '_').collect();
        let reason_txt = parts.get(2).copied().unwrap_or("auto").replace('_', " ");
        out.push(BackupSnapshot {
            id: id.clone(),
            path: p,
            label: format!("Снимок ({}) • {} модов", reason_txt, mods_count),
            mods_count,
        });
    }
    out.sort_by(|a, b| b.id.cmp(&a.id));
    out
}

pub fn restore_snapshot(inst_dir: &Path, snap_path: &Path) -> Result<(), String> {
    if !snap_path.is_dir() {
        return Err("Точка восстановления не найдена".to_owned());
    }
    let _ = fs::remove_dir_all(inst_dir.join("mods"));
    let _ = fs::remove_dir_all(inst_dir.join("config"));
    copy_dir_recursive(&snap_path.join("mods"), &inst_dir.join("mods")).map_err(|e| e.to_string())?;
    copy_dir_recursive(&snap_path.join("config"), &inst_dir.join("config")).map_err(|e| e.to_string())?;
    Ok(())
}
