use crate::api::{base_dir, client};
use std::fs::{self, File};
use std::io::{Cursor, Read};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use zip::ZipArchive;

#[derive(Default)]
pub struct JavaInstallState {
    pub busy: bool,
    pub status: Option<String>,
    pub installed_path: Option<String>,
}

pub fn find_portable_java(major: u32) -> Option<PathBuf> {
    let dir = base_dir().join("jvm").join(format!("temurin-{}", major));
    let bin_name = if cfg!(windows) { "java.exe" } else { "java" };
    let direct = dir.join("bin").join(bin_name);
    if direct.is_file() {
        return Some(direct);
    }
    if let Ok(entries) = fs::read_dir(&dir) {
        for e in entries.flatten() {
            let sub = e.path().join("bin").join(bin_name);
            if sub.is_file() {
                return Some(sub);
            }
        }
    }
    None
}

pub fn spawn_install_temurin(state: Arc<Mutex<JavaInstallState>>, major: u32, proxy_url: String) {
    if let Ok(mut st) = state.lock() {
        st.busy = true;
        st.status = Some(format!("Скачивание Adoptium Temurin Java {}...", major));
    }
    thread::spawn(move || {
        let res = install_temurin_blocking(major, &proxy_url);
        if let Ok(mut st) = state.lock() {
            st.busy = false;
            match res {
                Ok(p) => {
                    let s = p.to_string_lossy().into_owned();
                    st.installed_path = Some(s.clone());
                    st.status = Some(format!("Java {} установлена: {}", major, s));
                }
                Err(e) => st.status = Some(format!("Ошибка установки Java {}: {}", major, e)),
            }
        }
    });
}

fn install_temurin_blocking(major: u32, proxy_url: &str) -> Result<PathBuf, String> {
    if let Some(existing) = find_portable_java(major) {
        return Ok(existing);
    }
    let os = if cfg!(target_os = "windows") { "windows" } else if cfg!(target_os = "macos") { "mac" } else { "linux" };
    let arch = if cfg!(target_arch = "aarch64") { "aarch64" } else { "x64" };
    let api_host = "api".to_owned() + ".adoptium" + ".net";
    let url = format!(
        "https://{}/v3/binary/latest/{}/ga/{}/{}/jdk/hotspot/normal/eclipse?project=jdk",
        api_host, major, os, arch
    );

    let http = client(proxy_url)?;
    let resp = http.get(&url).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    if !resp.status().is_success() {
        return Err(format!("Adoptium API вернул HTTP {}", resp.status()));
    }
    let bytes = resp.bytes().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    let target_root = base_dir().join("jvm").join(format!("temurin-{}", major));
    let _ = fs::remove_dir_all(&target_root);
    fs::create_dir_all(&target_root).map_err(|e| e.to_string())?;

    if cfg!(target_os = "windows") {
        let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
        for i in 0..archive.len() {
            let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
            let Some(rel) = file.enclosed_name() else { continue; };
            let out_p = target_root.join(rel);
            if file.is_dir() {
                let _ = fs::create_dir_all(&out_p);
            } else {
                if let Some(p) = out_p.parent() { let _ = fs::create_dir_all(p); }
                let mut out_f = File::create(&out_p).map_err(|e| e.to_string())?;
                let mut buf = Vec::new();
                file.read_to_end(&mut buf).map_err(|e| e.to_string())?;
                std::io::Write::write_all(&mut out_f, &buf).map_err(|e| e.to_string())?;
            }
        }
    } else {
        let tgz = target_root.join("jdk.tar.gz");
        fs::write(&tgz, &bytes).map_err(|e| e.to_string())?;
        let st = Command::new("tar")
            .args(["-xzf", tgz.to_str().unwrap_or("jdk.tar.gz"), "-C", target_root.to_str().unwrap_or(".")])
            .status()
            .map_err(|e| format!("Не удалось запустить tar: {}", e))?;
        let _ = fs::remove_file(&tgz);
        if !st.success() {
            return Err("Ошибка распаковки архива Temurin JDK".to_owned());
        }
    }

    find_portable_java(major).ok_or_else(|| "Не найден исполняемый файл java после распаковки".to_owned())
}
