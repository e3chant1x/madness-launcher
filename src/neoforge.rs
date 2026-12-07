use crate::api::{base_dir, client};
use serde::Deserialize;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Deserialize)]
struct MavenVersionsResp {
    versions: Vec<String>,
}

pub struct NeoForgeProfile {
    pub version_id: String,
    pub main_class: String,
    pub extra_jvm_args: Vec<String>,
    pub extra_game_args: Vec<String>,
    pub lib_jars: Vec<PathBuf>,
}

pub fn latest_neoforge_for_mc(mc_ver: &str, proxy_url: &str) -> Result<String, String> {
    let prefix = mc_ver
        .strip_prefix("1.")
        .map(|s| format!("{}.", s))
        .ok_or_else(|| format!("NeoForge не поддерживает версию MC {}", mc_ver))?;

    let host = "maven".to_owned() + ".neoforged" + ".net";
    let url = format!("https://{}/api/maven/versions/releases/net/neoforged/neoforge", host);
    let http = client(proxy_url)?;
    let resp: MavenVersionsResp = http
        .get(&url)
        .send()
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?
        .json()
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    resp.versions
        .into_iter()
        .rev()
        .find(|v| v.starts_with(&prefix) && !v.contains("beta"))
        .or_else(|| None)
        .ok_or_else(|| format!("Не найдена стабильная версия NeoForge для MC {}", mc_ver))
}

pub fn ensure_neoforge_profile(mc_ver: &str, java_bin: &str, proxy_url: &str) -> Result<NeoForgeProfile, String> {
    let root = base_dir();
    let nf_ver = latest_neoforge_for_mc(mc_ver, proxy_url)?;
    let version_id = format!("neoforge-{}", nf_ver);
    let ver_json = root.join("versions").join(&version_id).join(format!("{}.json", version_id));

    if !ver_json.is_file() {
        let lp = root.join("launcher_profiles.json");
        if !lp.is_file() {
            let _ = fs::write(&lp, r#"{"profiles":{}}"#);
        }
        let cache_dir = root.join("cache").join("neoforge");
        fs::create_dir_all(&cache_dir).map_err(|e| e.to_string())?;
        let installer_jar = cache_dir.join(format!("neoforge-{}-installer.jar", nf_ver));

        if !installer_jar.is_file() {
            let host = "maven".to_owned() + ".neoforged" + ".net";
            let url = format!(
                "https://{}/releases/net/neoforged/neoforge/{}/neoforge-{}-installer.jar",
                host, nf_ver, nf_ver
            );
            let http = client(proxy_url)?;
            let bytes = http
                .get(&url)
                .send()
                .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?
                .bytes()
                .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
            fs::write(&installer_jar, &bytes).map_err(|e| e.to_string())?;
        }

        let out = Command::new(java_bin)
            .arg("-jar")
            .arg(&installer_jar)
            .arg("--installClient")
            .arg(&root)
            .output()
            .map_err(|e| format!("Не удалось запустить установщик NeoForge: {}", e))?;
        if !out.status.success() || !ver_json.is_file() {
            let err_txt = String::from_utf8_lossy(&out.stderr);
            return Err(format!("Ошибка установки NeoForge {}: {}", nf_ver, err_txt.chars().take(200).collect::<String>()));
        }
    }

    parse_neoforge_json(&ver_json, &root.join("libraries"), &version_id)
}

fn parse_neoforge_json(ver_json: &Path, libs_dir: &Path, version_id: &str) -> Result<NeoForgeProfile, String> {
    let raw = fs::read_to_string(ver_json).map_err(|e| e.to_string())?;
    let val: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let main_class = val["mainClass"].as_str().unwrap_or("cpw.mods.bootstraplauncher.BootstrapLauncher").to_owned();

    let cp_sep = if cfg!(windows) { ";" } else { ":" };
    let libs_str = libs_dir.to_string_lossy();
    let subst = |s: &str| -> String {
        s.replace("${library_directory}", &libs_str)
            .replace("${classpath_separator}", cp_sep)
            .replace("${version_name}", version_id)
    };

    let mut extra_jvm_args = Vec::new();
    if let Some(arr) = val["arguments"]["jvm"].as_array() {
        for item in arr {
            if let Some(s) = item.as_str() {
                extra_jvm_args.push(subst(s));
            }
        }
    }

    let mut extra_game_args = Vec::new();
    if let Some(arr) = val["arguments"]["game"].as_array() {
        for item in arr {
            if let Some(s) = item.as_str() {
                extra_game_args.push(subst(s));
            }
        }
    }

    let mut lib_jars = Vec::new();
    if let Some(libs) = val["libraries"].as_array() {
        for lib in libs {
            if let Some(rel) = lib["downloads"]["artifact"]["path"].as_str() {
                let p = libs_dir.join(rel);
                if p.is_file() {
                    lib_jars.push(p);
                }
            }
        }
    }

    Ok(NeoForgeProfile {
        version_id: version_id.to_owned(),
        main_class,
        extra_jvm_args,
        extra_game_args,
        lib_jars,
    })
}
