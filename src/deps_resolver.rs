use crate::api::{client, ModLoader};
use crate::mod_versions::{load_manifest, record_installed_mod, InstalledModMeta};
use serde::Deserialize;
use std::collections::{HashSet, VecDeque};
use std::path::Path;

const MAX_DEP_DEPTH: usize = 3;
const MAX_TOTAL_DEPS: usize = 24;

#[derive(Deserialize, Clone, Debug)]
struct DepItem {
    project_id: Option<String>,
    dependency_type: String,
}

#[derive(Deserialize, Clone, Debug)]
struct DepFileHashes {
    sha512: Option<String>,
}

#[derive(Deserialize, Clone, Debug)]
struct DepFile {
    url: String,
    filename: String,
    primary: bool,
    #[serde(default)]
    hashes: Option<DepFileHashes>,
}

#[derive(Deserialize, Clone, Debug)]
struct DepVersion {
    id: String,
    project_id: String,
    version_number: String,
    files: Vec<DepFile>,
    #[serde(default)]
    dependencies: Vec<DepItem>,
}

#[derive(Deserialize, Clone, Debug)]
struct ProjectTitle {
    title: String,
}

fn collect_existing_constraints(mods_dir: &Path) -> std::collections::HashMap<String, Vec<String>> {
    let mut map: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    let Ok(entries) = std::fs::read_dir(mods_dir) else { return map; };
    for e in entries.flatten() {
        let p = e.path();
        if !p.is_file() || !e.file_name().to_string_lossy().ends_with(".jar") { continue; }
        let Ok(f) = std::fs::File::open(&p) else { continue; };
        let Ok(mut zip) = zip::ZipArchive::new(f) else { continue; };
        let Ok(mut entry) = zip.by_name("fabric.mod.json") else { continue; };
        let mut raw = String::new();
        if std::io::Read::read_to_string(&mut entry, &mut raw).is_ok() {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(deps) = val.get("depends").and_then(|v| v.as_object()) {
                    for (k, v) in deps {
                        let req = match v {
                            serde_json::Value::String(s) => s.clone(),
                            serde_json::Value::Array(arr) => arr.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" || "),
                            _ => "*".to_owned(),
                        };
                        map.entry(k.clone()).or_default().push(req);
                    }
                }
            }
        }
    }
    map
}

pub fn resolve_and_install_required_deps(
    api_host: &str,
    root_project_id: &str,
    root_version_id: &str,
    game_ver: Option<&str>,
    loader: ModLoader,
    proxy_url: &str,
    mods_dir: &Path,
) -> Vec<String> {
    let mut installed_names = Vec::new();
    let base = format!("{}://{}", "https", api_host.trim().trim_start_matches("https://").trim_end_matches('/'));
    let Ok(http) = client(proxy_url) else { return installed_names; };

    let mut visited: HashSet<String> = HashSet::new();
    visited.insert(root_project_id.to_owned());

    if let Some(inst_dir) = mods_dir.parent() {
        for entry in load_manifest(inst_dir).into_values() {
            visited.insert(entry.project_id);
        }
    }

    let mut queue: VecDeque<(String, usize)> = VecDeque::new();
    if let Ok(resp) = http.get(format!("{}/v2/version/{}", base, root_version_id)).send() {
        if let Ok(ver) = resp.json::<DepVersion>() {
            for d in ver.dependencies {
                if d.dependency_type == "required" {
                    if let Some(pid) = d.project_id {
                        if visited.insert(pid.clone()) {
                            queue.push_back((pid, 1));
                        }
                    }
                }
            }
        }
    }

    let mut params = Vec::new();
    if let Some(gv) = game_ver {
        if !gv.is_empty() {
            params.push(format!("game_versions=[\"{}\"]", gv));
        }
    }
    if let Some(slug) = loader.slug() {
        params.push(format!("loaders=[\"{}\"]", slug));
    }
    let query_suffix = if params.is_empty() { String::new() } else { format!("?{}", params.join("&")) };

    while let Some((dep_pid, depth)) = queue.pop_front() {
        if installed_names.len() >= MAX_TOTAL_DEPS {
            break;
        }
        let ver_url = format!("{}/v2/project/{}/version{}", base, dep_pid, query_suffix);
        let Ok(resp) = http.get(&ver_url).send() else { continue; };
        let Ok(versions) = resp.json::<Vec<DepVersion>>() else { continue; };
        let constraints = collect_existing_constraints(mods_dir);
        let target = versions.iter().find(|v| {
            constraints.get(&dep_pid).map(|reqs| {
                reqs.iter().all(|r| crate::conflict_solver::matches_range(&v.version_number, r))
            }).unwrap_or(true)
        }).or_else(|| versions.first());
        let Some(target) = target else { continue; };
        let Some(file) = target.files.iter().find(|f| f.primary).or(target.files.first()) else { continue; };

        let exp512 = file.hashes.as_ref().and_then(|h| h.sha512.as_deref());
        if crate::cas::install_mod_via_cas(&file.url, &file.filename, exp512, None, proxy_url, mods_dir).is_ok() {
            let title = http
                .get(format!("{}/v2/project/{}", base, dep_pid))
                .send()
                .ok()
                .and_then(|r| r.json::<ProjectTitle>().ok())
                .map(|p| p.title)
                .unwrap_or_else(|| dep_pid.clone());

            if let Some(inst_dir) = mods_dir.parent() {
                record_installed_mod(
                    inst_dir,
                    InstalledModMeta {
                        project_id: target.project_id.clone(),
                        title: title.clone(),
                        version_id: target.id.clone(),
                        version_number: target.version_number.clone(),
                        filename: file.filename.clone(),
                    },
                );
            }
            installed_names.push(title);

            if depth < MAX_DEP_DEPTH {
                for sub in &target.dependencies {
                    if sub.dependency_type == "required" {
                        if let Some(ref sub_pid) = sub.project_id {
                            if visited.insert(sub_pid.clone()) {
                                queue.push_back((sub_pid.clone(), depth + 1));
                            }
                        }
                    }
                }
            }
        }
    }

    installed_names
}
