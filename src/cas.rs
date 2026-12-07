use crate::api::{base_dir, client};
use sha1::{Digest, Sha1};
use sha2::Sha512;
use std::fs;
use std::path::{Path, PathBuf};

pub fn cas_root() -> PathBuf {
    base_dir().join("cache").join("mods")
}

fn objects_dir() -> PathBuf {
    cas_root().join("objects")
}

fn by_name_dir() -> PathBuf {
    cas_root().join("by-name")
}

fn blob_path_for_sha512(sha512_hex: &str) -> PathBuf {
    let clean = sha512_hex.trim().to_ascii_lowercase();
    let shard = if clean.len() >= 2 { &clean[..2] } else { "00" };
    objects_dir().join(shard).join(format!("{}.jar", clean))
}

fn compute_sha512(bytes: &[u8]) -> String {
    let mut h = Sha512::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{:02x}", b)).collect()
}

fn compute_sha1(bytes: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{:02x}", b)).collect()
}

fn verify_blob_file(path: &Path, expected_sha512: &str) -> bool {
    let Ok(bytes) = fs::read(path) else { return false; };
    compute_sha512(&bytes).eq_ignore_ascii_case(expected_sha512)
}

pub fn link_or_copy_from_cache(blob_path: &Path, target_path: &Path) -> Result<bool, String> {
    if let Some(parent) = target_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    }

    #[cfg(unix)]
    if let (Ok(m_src), Ok(m_dst)) = (fs::metadata(blob_path), fs::metadata(target_path)) {
        use std::os::unix::fs::MetadataExt;
        if m_src.dev() == m_dst.dev() && m_src.ino() == m_dst.ino() {
            return Ok(true);
        }
    }

    if target_path.exists() {
        let _ = fs::remove_file(target_path);
    }

    if fs::hard_link(blob_path, target_path).is_ok() {
        return Ok(true);
    }

    // Фоллбэк: разные диски/разделы (EXDEV) или non-NTFS на Windows
    let tmp = target_path.with_extension("jar.tmp");
    fs::copy(blob_path, &tmp)
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    fs::rename(&tmp, target_path)
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    Ok(false)
}

pub fn install_mod_via_cas(
    url: &str,
    filename: &str,
    expected_sha512: Option<&str>,
    expected_sha1: Option<&str>,
    proxy_url: &str,
    target_dir: &Path,
) -> Result<(PathBuf, bool), String> {
    fs::create_dir_all(target_dir)
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let target_path = target_dir.join(filename);

    // 1. Быстрый путь по контентному адресу SHA-512 (без сетевого запроса вообще)
    if let Some(sha512) = expected_sha512 {
        let blob = blob_path_for_sha512(sha512);
        if blob.is_file() && verify_blob_file(&blob, sha512) {
            let linked = link_or_copy_from_cache(&blob, &target_path)?;
            record_name_index(filename, &blob);
            return Ok((target_path, linked));
        }
    }

    // 2. Вторичный поиск по имени файла в CAS-индексе (если API не отдал SHA-512)
    if expected_sha512.is_none() {
        let idx_link = by_name_dir().join(filename);
        if idx_link.is_file() {
            let linked = link_or_copy_from_cache(&idx_link, &target_path)?;
            return Ok((target_path, linked));
        }
    }

    // 3. Cache miss: скачиваем байты, проверяем криптографический хэш, атомарно кладём в CAS
    let http = client(proxy_url)?;
    let bytes = http
        .get(url)
        .send()
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?
        .bytes()
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    let actual_sha512 = compute_sha512(&bytes);
    if let Some(exp512) = expected_sha512 {
        if !actual_sha512.eq_ignore_ascii_case(exp512) {
            return Err(crate::errors::LauncherError::HashMismatch.to_user_string());
        }
    } else if let Some(exp1) = expected_sha1 {
        if !compute_sha1(&bytes).eq_ignore_ascii_case(exp1) {
            return Err(crate::errors::LauncherError::HashMismatch.to_user_string());
        }
    }

    let blob = blob_path_for_sha512(&actual_sha512);
    if let Some(parent) = blob.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    }
    let tmp_blob = blob.with_extension("jar.tmp");
    fs::write(&tmp_blob, &bytes)
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    fs::rename(&tmp_blob, &blob)
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    record_name_index(filename, &blob);
    let linked = link_or_copy_from_cache(&blob, &target_path)?;
    Ok((target_path, linked))
}

fn record_name_index(filename: &str, blob_path: &Path) {
    let dir = by_name_dir();
    let _ = fs::create_dir_all(&dir);
    let idx_path = dir.join(filename);
    if idx_path.exists() {
        let _ = fs::remove_file(&idx_path);
    }
    let _ = fs::hard_link(blob_path, &idx_path);
}

pub fn gc_unreferenced_blobs() -> usize {
    let mut removed = 0usize;

    // Сначала чистим индекс по именам, если ссылка осталась только внутри cache/mods
    if let Ok(entries) = fs::read_dir(by_name_dir()) {
        for e in entries.flatten() {
            let p = e.path();
            if is_orphan_in_cas(&p, 2) {
                let _ = fs::remove_file(&p);
            }
        }
    }

    // Затем удаляем осиротевшие блобы в objects/<shard>/<sha512>.jar (nlink == 1)
    if let Ok(shards) = fs::read_dir(objects_dir()) {
        for shard in shards.flatten() {
            if let Ok(files) = fs::read_dir(shard.path()) {
                for f in files.flatten() {
                    let p = f.path();
                    if is_orphan_in_cas(&p, 1) && fs::remove_file(&p).is_ok() {
                        removed += 1;
                    }
                }
            }
        }
    }

    removed
}

fn is_orphan_in_cas(path: &Path, threshold: u64) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let Ok(meta) = fs::metadata(path) {
            return meta.nlink() <= threshold;
        }
        false
    }
    #[cfg(not(unix))]
    {
        let _ = (path, threshold);
        false
    }
}

pub fn cas_dedup_stats() -> (usize, u64) {
    let mut saved_links = 0usize;
    let mut saved_bytes = 0u64;
    if let Ok(shards) = fs::read_dir(objects_dir()) {
        for shard in shards.flatten() {
            if let Ok(files) = fs::read_dir(shard.path()) {
                for f in files.flatten() {
                    #[cfg(unix)]
                    if let Ok(meta) = f.metadata() {
                        use std::os::unix::fs::MetadataExt;
                        let links = meta.nlink();
                        if links > 1 {
                            let extra = (links - 1) as usize;
                            saved_links += extra;
                            saved_bytes += (links - 1) * meta.len();
                        }
                    }
                }
            }
        }
    }
    (saved_links, saved_bytes)
}

pub fn format_bytes_human(bytes: u64) -> String {
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    if bytes as f64 >= GB {
        format!("{:.2} ГБ", bytes as f64 / GB)
    } else {
        format!("{:.1} МБ", bytes as f64 / MB)
    }
}
