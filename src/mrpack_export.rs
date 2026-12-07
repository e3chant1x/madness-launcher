use crate::api::base_dir;
use crate::instances::Instance;
use crate::mod_versions::load_manifest;
use serde::Serialize;
use sha1::{Digest, Sha1};
use sha2::Sha512;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Serialize)]
struct MrpackHashes {
    sha1: String,
    sha512: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MrpackIndexFile {
    path: String,
    hashes: MrpackHashes,
    downloads: Vec<String>,
    file_size: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MrpackIndex {
    format_version: u32,
    game: &'static str,
    version_id: String,
    name: String,
    summary: String,
    files: Vec<MrpackIndexFile>,
    dependencies: HashMap<String, String>,
}

pub fn export_instance_mrpack(inst: &Instance, pack_ver: &str) -> Result<PathBuf, String> {
    let out_dir = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).map(|h| PathBuf::from(h).join("Downloads")).ok().filter(|d| d.is_dir()).unwrap_or_else(|| base_dir().join("exports"));
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let clean_ver = if pack_ver.trim().is_empty() { "1.0.0" } else { pack_ver.trim() };
    let out_path = out_dir.join(format!("{}-{}.mrpack", inst.id, clean_ver));

    let file = File::create(&out_path).map_err(|e| e.to_string())?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let manifest = load_manifest(&inst.dir());
    let mods_dir = inst.dir().join("mods");
    let mut index_files = Vec::new();

    if let Ok(entries) = fs::read_dir(&mods_dir) {
        for e in entries.flatten() {
            let p = e.path();
            let fname = e.file_name().to_string_lossy().into_owned();
            if !p.is_file() || !fname.ends_with(".jar") { continue; }
            let Ok(bytes) = fs::read(&p) else { continue; };

            if let Some(meta) = manifest.get(&fname).filter(|m| !m.project_id.is_empty() && !m.version_id.is_empty()) {
                let mut h1 = Sha1::new();
                h1.update(&bytes);
                let sha1: String = h1.finalize().iter().map(|b| format!("{:02x}", b)).collect();

                let mut h512 = Sha512::new();
                h512.update(&bytes);
                let sha512: String = h512.finalize().iter().map(|b| format!("{:02x}", b)).collect();

                let dl_url = format!("https://cdn.modrinth.com/data/{}/versions/{}/{}", meta.project_id, meta.version_id, fname);
                index_files.push(MrpackIndexFile {
                    path: format!("mods/{}", fname),
                    hashes: MrpackHashes { sha1, sha512 },
                    downloads: vec![dl_url],
                    file_size: bytes.len() as u64,
                });
            } else {
                zip.start_file(format!("overrides/mods/{}", fname), opts).map_err(|e| e.to_string())?;
                zip.write_all(&bytes).map_err(|e| e.to_string())?;
            }
        }
    }

    for extra in ["options.txt", "icon.png"] {
        let ep = inst.dir().join(extra);
        if ep.is_file() {
            if let Ok(b) = fs::read(&ep) {
                zip.start_file(format!("overrides/{}", extra), opts).map_err(|e| e.to_string())?;
                zip.write_all(&b).map_err(|e| e.to_string())?;
            }
        }
    }
    let cfg_dir = inst.dir().join("config");
    if cfg_dir.is_dir() {
        add_dir_to_zip(&mut zip, &cfg_dir, "overrides/config", opts)?;
    }

    let mut deps = HashMap::new();
    deps.insert("minecraft".to_owned(), inst.mc_version.clone());
    if let Some(ref fl) = inst.fabric_version {
        deps.insert("fabric-loader".to_owned(), fl.clone());
    }

    let index = MrpackIndex {
        format_version: 1,
        game: "minecraft",
        version_id: clean_ver.to_owned(),
        name: inst.name.clone(),
        summary: format!("Exported from Madness Launcher (MC {})", inst.mc_version),
        files: index_files,
        dependencies: deps,
    };

    let json = serde_json::to_string_pretty(&index).map_err(|e| e.to_string())?;
    zip.start_file("modrinth.index.json", opts).map_err(|e| e.to_string())?;
    zip.write_all(json.as_bytes()).map_err(|e| e.to_string())?;
    zip.finish().map_err(|e| e.to_string())?;
    Ok(out_path)
}

fn add_dir_to_zip(zip: &mut ZipWriter<File>, dir: &Path, prefix: &str, opts: SimpleFileOptions) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(dir) else { return Ok(()); };
    for e in entries.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        let rel = format!("{}/{}", prefix, name);
        if p.is_dir() {
            add_dir_to_zip(zip, &p, &rel, opts)?;
        } else if p.is_file() {
            if let Ok(b) = fs::read(&p) {
                zip.start_file(&rel, opts).map_err(|e| e.to_string())?;
                zip.write_all(&b).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}
