use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use crate::logs::LogStore;
use crate::runner::LaunchProgress;

const JVM_CARGO_TOML: &str = r#"[package]
name = "horizon-mod-jvm"
version = "0.1.0"
edition.workspace = true
license.workspace = true
rust-version.workspace = true
description = "Java .jar mod runtime and Fabric/NeoForge FFI port bridge for Horizon"

[dependencies]
mod_api = { package = "horizon-mod-api", path = "../horizon-mod-api" }
horizon-port-pack = { path = "../horizon-port-pack" }
libloading = "0.8"

[lints]
workspace = true
"#;

const JVM_MOD_TOML: &str = r#"id = "horizon_jvm"
name = "Horizon Java Mod Port"
version = "0.1.0"
description = "Runs Fabric and NeoForge .jar mods via embedded OpenJDK and FFI port."
authors = ["Madness"]
api = "0.2"
side = "both"
builtin = true
default_enabled = true
capabilities = ["registries"]
"#;

pub fn horizon_repo_dir() -> PathBuf {
    PathBuf::from("/home/madness/Projects/horizon")
}

/// Проверяет и при первом запуске накатывает патч `horizon-mod-jvm` в исходники Horizon
pub fn ensure_horizon_jvm_patch(logs: &Arc<Mutex<LogStore>>) -> Result<(), String> {
    let repo = horizon_repo_dir();
    if !repo.join("Cargo.toml").exists() {
        return Err(format!("Репозиторий Horizon не найден по пути {}", repo.display()));
    }
    let jvm_crate = repo.join("crates/horizon-mod-jvm");
    if !jvm_crate.join("src/lib.rs").exists() {
        if let Ok(mut lg) = logs.lock() {
            lg.push_line("=== [HORIZON-PATCH] Первый запуск: разворачиваем horizon-mod-jvm порт... ===".into(), false);
        }
        fs::create_dir_all(jvm_crate.join("src")).map_err(|e| e.to_string())?;
        fs::write(jvm_crate.join("Cargo.toml"), JVM_CARGO_TOML).map_err(|e| e.to_string())?;
        fs::write(jvm_crate.join("horizon-mod.toml"), JVM_MOD_TOML).map_err(|e| e.to_string())?;
    }

    // Гарантируем регистрацию крейта в Cargo.toml и horizon-mod-host
    let root_toml = repo.join("Cargo.toml");
    if let Ok(rt) = fs::read_to_string(&root_toml) {
        if !rt.contains("\"crates/horizon-mod-jvm\"") {
            let patched = rt.replace("\"crates/horizon-mod-host\",", "\"crates/horizon-mod-host\",\n    \"crates/horizon-mod-jvm\",");
            let _ = fs::write(&root_toml, patched);
        }
    }
    let host_toml = repo.join("crates/horizon-mod-host/Cargo.toml");
    if let Ok(ht) = fs::read_to_string(&host_toml) {
        if !ht.contains("horizon-mod-jvm") {
            let patched = ht.replace("[dependencies]\n", "[dependencies]\nhorizon-mod-jvm = { path = \"../horizon-mod-jvm\" }\n");
            let _ = fs::write(&host_toml, patched);
        }
    }
    Ok(())
}

/// Подготавливает папку `mods/java` для инстанса Horizon, отсеивая несовместимые OpenGL-рендер моды
pub fn stage_java_mods_for_horizon(inst_dir: &Path, logs: &Arc<Mutex<LogStore>>) -> usize {
    let mods_root = inst_dir.join("mods");
    let java_mods = mods_root.join("java");
    let _ = fs::create_dir_all(&java_mods);

    let incompatible = ["sodium", "iris", "indium", "immediatelyfast", "nvidium", "vulkanmod"];
    let mut staged = 0usize;

    if let Ok(entries) = fs::read_dir(&mods_root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() { continue; }
            let Some(fname) = path.file_name().and_then(|n| n.to_str()) else { continue };
            if !fname.ends_with(".jar") { continue; }
            let low = fname.to_ascii_lowercase();
            if incompatible.iter().any(|bad| low.contains(bad)) {
                if let Ok(mut lg) = logs.lock() {
                    lg.push_line(format!("[Horizon-Port] Пропущен рендер-мод (заменён нативным Vulkan): {}", fname), false);
                }
                continue;
            }
            let dest = java_mods.join(fname);
            if !dest.exists() {
                if fs::copy(&path, &dest).is_ok() {
                    staged += 1;
                }
            } else {
                staged += 1;
            }
        }
    }
    staged
}

/// Находит или компилирует нативный `horizon-game` из shared-target
pub fn ensure_horizon_binary(progress: &Arc<Mutex<LaunchProgress>>, logs: &Arc<Mutex<LogStore>>) -> Result<PathBuf, String> {
    let shared_rel = PathBuf::from("/home/madness/.cargo/shared-target/release/horizon-client");
    if shared_rel.exists() {
        return Ok(shared_rel);
    }
    let shared_dbg = PathBuf::from("/home/madness/.cargo/shared-target/debug/horizon-client");
    if shared_dbg.exists() {
        return Ok(shared_dbg);
    }

    if let Ok(mut p) = progress.lock() {
        p.message = "Первая компиляция Horizon (Rust + Vulkan + JVM Port)...".into();
    }
    if let Ok(mut lg) = logs.lock() {
        lg.push_line("=== Сборка horizon-game (cargo build -p horizon-game) ===".into(), false);
    }

    let status = Command::new("cargo")
        .current_dir(horizon_repo_dir())
        .args(["build", "-p", "horizon-game"])
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("Ошибка запуска cargo: {e}"))?;

    if !status.success() {
        return Err("Сборка horizon-game завершилась с ошибкой".into());
    }
    if shared_dbg.exists() {
        Ok(shared_dbg)
    } else {
        Err("Бинарник horizon-game не найден после сборки".into())
    }
}

fn auto_download_26_4_1(base: &Path, progress: &Arc<Mutex<LaunchProgress>>, logs: &Arc<Mutex<LogStore>>) -> Result<(), String> {
    let vdir = base.join("versions").join("26.4.1");
    let vjson = vdir.join("26.4.1.json");
    let vjar = vdir.join("26.4.1.jar");
    if vjson.exists() && vjar.exists() {
        return Ok(());
    }
    fs::create_dir_all(&vdir).map_err(|e| e.to_string())?;
    if let Ok(mut p) = progress.lock() {
        p.message = "Скачивание базового клиента Minecraft 26.4.1 для Horizon...".into();
    }
    if let Ok(mut lg) = logs.lock() {
        lg.push_line("[Horizon-Prepare] Загрузка манифеста Mojang для 26.4.1...".into(), false);
    }
    let http = crate::api::client("")?;
    let manifest: serde_json::Value = http
        .get(&format!("https://{}/mc/game/version_manifest_v2.json", crate::api::MOJANG_META_HOST))
        .send().map_err(|e| e.to_string())?
        .json().map_err(|e| e.to_string())?;
    let ver_url = manifest["versions"].as_array()
        .and_then(|arr| arr.iter().find(|v| v["id"].as_str() == Some("26.4.1")))
        .and_then(|v| v["url"].as_str())
        .ok_or_else(|| "Версия 26.4.1 не найдена в манифесте Mojang".to_string())?;

    let ver_meta_bytes = http.get(ver_url).send().map_err(|e| e.to_string())?.bytes().map_err(|e| e.to_string())?;
    fs::write(&vjson, &ver_meta_bytes).map_err(|e| e.to_string())?;
    let ver_meta: serde_json::Value = serde_json::from_slice(&ver_meta_bytes).map_err(|e| e.to_string())?;
    let jar_url = ver_meta["downloads"]["client"]["url"].as_str()
        .ok_or_else(|| "URL client.jar для 26.4.1 не найден".to_string())?;

    if let Ok(mut lg) = logs.lock() {
        lg.push_line("[Horizon-Prepare] Скачивание 26.4.1.jar...".into(), false);
    }
    let jar_bytes = http.get(jar_url).send().map_err(|e| e.to_string())?.bytes().map_err(|e| e.to_string())?;
    fs::write(&vjar, &jar_bytes).map_err(|e| e.to_string())?;
    Ok(())
}

/// Подготавливает игровые ассеты из локального кэша madness-launcher через horizon-prepare
pub fn ensure_horizon_resources(progress: &Arc<Mutex<LaunchProgress>>, logs: &Arc<Mutex<LogStore>>) -> Result<PathBuf, String> {
    let base = crate::api::base_dir();
    let out_dir = base.join("horizon_resources");
    if out_dir.exists() && fs::read_dir(&out_dir).map(|mut d| d.next().is_some()).unwrap_or(false) {
        return Ok(out_dir);
    }
    auto_download_26_4_1(&base, progress, logs)?;
    if let Ok(mut p) = progress.lock() {
        p.message = "Экспорт текстур и моделей Minecraft 26.4.1 в формат Horizon...".into();
    }
    if let Ok(mut lg) = logs.lock() {
        lg.push_line("=== Запуск horizon-prepare (экспорт ресурсов в Vulkan/Horizon) ===".into(), false);
    }
    let prep_bin = PathBuf::from("/home/madness/.cargo/shared-target/debug/horizon-prepare");
    let mut cmd = if prep_bin.exists() {
        Command::new(prep_bin)
    } else {
        let mut c = Command::new("cargo");
        c.current_dir(horizon_repo_dir()).args(["run", "-p", "horizon-prepare", "--"]);
        c
    };
    let output = cmd
        .arg("--prepare")
        .arg("--minecraft-dir").arg(&base)
        .arg("--root").arg(horizon_repo_dir())
        .arg("--output").arg(&out_dir)
        .arg("--java-home").arg("/usr/lib/jvm/java-27-openjdk")
        .output()
        .map_err(|e| format!("Ошибка запуска horizon-prepare: {e}"))?;
    if !output.status.success() {
        let err_tail = String::from_utf8_lossy(&output.stderr);
        let msg = err_tail.lines().rev().take(6).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" | ");
        return Err(format!("horizon-prepare ошибка: {}", msg));
    }
    Ok(out_dir)
}
