use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MIN_WEIGHT: f64 = 0.15;
const INITIAL_SCOUT_WEIGHT: f64 = 1.0;
const REINFORCE_DELTA: f64 = 3.5;
const EVAPORATION_RATE_PER_DAY: f64 = 0.08;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PathEntry {
    pub path: String,
    pub resource_type: String,
    pub weight: f64,
    pub last_used_unix: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct PathsCache {
    pub entries: Vec<PathEntry>,
}

static GLOBAL_CACHE: OnceLock<Arc<Mutex<PathsCache>>> = OnceLock::new();
static SCOUT_RUNNING: AtomicBool = AtomicBool::new(false);

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn cache_file_path() -> PathBuf {
    crate::config::config_path().with_file_name("paths_cache.json")
}

pub fn shared_cache() -> Arc<Mutex<PathsCache>> {
    Arc::clone(GLOBAL_CACHE.get_or_init(|| {
        let mut loaded = PathsCache::load_from_disk();
        loaded.evaporate_and_prune();
        let _ = loaded.save_to_disk();
        Arc::new(Mutex::new(loaded))
    }))
}

impl PathsCache {
    fn load_from_disk() -> Self {
        let p = cache_file_path();
        if let Ok(raw) = fs::read_to_string(&p) {
            if let Ok(parsed) = serde_json::from_str::<PathsCache>(&raw) {
                return parsed;
            }
        }
        Self::default()
    }

    pub fn save_to_disk(&self) -> Result<(), String> {
        let p = cache_file_path();
        if let Some(par) = p.parent() {
            fs::create_dir_all(par).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = p.with_extension("json.tmp");
        fs::write(&tmp, &json).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &p).map_err(|e| e.to_string())
    }

    pub fn evaporate_and_prune(&mut self) {
        let now = now_unix();
        self.entries.retain_mut(|e| {
            if !Path::new(&e.path).exists() { return false; }
            let age_days = (now.saturating_sub(e.last_used_unix)) as f64 / 86400.0;
            if age_days > 0.01 {
                e.weight *= (1.0 - EVAPORATION_RATE_PER_DAY).powf(age_days);
            }
            e.weight >= MIN_WEIGHT
        });
    }

    pub fn query_sorted(&self, resource_type: &str) -> Vec<PathBuf> {
        let mut matched: Vec<&PathEntry> = self
            .entries
            .iter()
            .filter(|e| e.resource_type == resource_type && Path::new(&e.path).exists())
            .collect();
        matched.sort_by(|a, b| b.weight.partial_cmp(&a.weight).unwrap_or(std::cmp::Ordering::Equal));
        matched.into_iter().map(|e| PathBuf::from(&e.path)).collect()
    }

    pub fn reinforce(&mut self, path: &Path, resource_type: &str) {
        let norm = path.to_string_lossy().into_owned();
        if norm.is_empty() || !path.exists() { return; }
        let now = now_unix();
        if let Some(existing) = self.entries.iter_mut().find(|e| e.path == norm && e.resource_type == resource_type) {
            existing.weight = (existing.weight + REINFORCE_DELTA).min(100.0);
            existing.last_used_unix = now;
        } else {
            self.entries.push(PathEntry {
                path: norm,
                resource_type: resource_type.to_owned(),
                weight: INITIAL_SCOUT_WEIGHT + REINFORCE_DELTA,
                last_used_unix: now,
            });
        }
    }

    pub fn deposit_scout_trail(&mut self, path: &Path, resource_type: &str) {
        let norm = path.to_string_lossy().into_owned();
        if norm.is_empty() || !path.exists() { return; }
        if !self.entries.iter().any(|e| e.path == norm && e.resource_type == resource_type) {
            self.entries.push(PathEntry {
                path: norm,
                resource_type: resource_type.to_owned(),
                weight: INITIAL_SCOUT_WEIGHT,
                last_used_unix: now_unix(),
            });
        }
    }
}

pub fn fast_resolve(resource_type: &str) -> Option<PathBuf> {
    let store = shared_cache();
    let candidates = store.lock().ok()?.query_sorted(resource_type);
    candidates.into_iter().find(|p| p.exists())
}

pub fn reinforce_path(path: &Path, resource_type: &str) {
    let store = shared_cache();
    if let Ok(mut g) = store.lock() {
        g.reinforce(path, resource_type);
        let _ = g.save_to_disk();
    }
}

fn detect_java_tag(java_bin: &Path) -> &'static str {
    if let Ok(out) = Command::new(java_bin).arg("-version").output() {
        let text = format!("{}{}", String::from_utf8_lossy(&out.stderr), String::from_utf8_lossy(&out.stdout));
        if text.contains("\"27") || text.contains(" 27.") { return "java_27"; }
        if text.contains("\"25") || text.contains(" 25.") { return "java_25"; }
        if text.contains("\"21") || text.contains(" 21.") { return "java_21"; }
        if text.contains("\"17") || text.contains(" 17.") { return "java_17"; }
    }
    "java_other"
}

fn scout_walk_dir(root: &Path, max_depth: usize, depth: usize, found: &mut Vec<(PathBuf, String)>) {
    if depth > max_depth || !root.is_dir() { return; }
    let skip = ["proc", "sys", "dev", "run", "tmp", ".git", "node_modules", "target", "cache"];
    if let Some(name) = root.file_name().and_then(|s| s.to_str()) {
        if skip.iter().any(|s| s.eq_ignore_ascii_case(name)) { return; }
    }
    thread::sleep(Duration::from_millis(8));
    let Ok(entries) = fs::read_dir(root) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        let fname = entry.file_name().to_string_lossy().to_lowercase();
        if p.is_file() && (fname == "java" || fname == "javaw.exe" || fname == "java.exe") {
            found.push((p.clone(), detect_java_tag(&p).to_owned()));
        } else if p.is_dir() {
            if fname == "mods" || fname == "saves" || fname.contains("horizon") {
                let rtype = if fname == "mods" { "mods" } else if fname == "saves" { "saves" } else { "horizon_client" };
                found.push((p.clone(), rtype.to_owned()));
            }
            scout_walk_dir(&p, max_depth, depth + 1, found);
        }
    }
}

pub fn spawn_background_scouts() {
    if SCOUT_RUNNING.swap(true, Ordering::SeqCst) { return; }
    thread::spawn(move || {
        let mut roots: Vec<(PathBuf, usize)> = vec![(crate::api::base_dir(), 3)];
        #[cfg(unix)]
        {
            roots.push((PathBuf::from("/usr/lib/jvm"), 3));
            roots.push((PathBuf::from("/usr/lib64/jvm"), 3));
            roots.push((PathBuf::from("/opt"), 2));
            if let Ok(h) = std::env::var("HOME") {
                let hp = PathBuf::from(&h);
                roots.push((hp.join(".sdkman/candidates/java"), 3));
                roots.push((hp.join(".jdks"), 3));
                roots.push((hp.join(".minecraft"), 2));
            }
        }
        #[cfg(windows)]
        {
            for env_k in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA", "APPDATA"] {
                if let Ok(val) = std::env::var(env_k) {
                    let vp = PathBuf::from(val);
                    roots.push((vp.join("Java"), 3));
                    roots.push((vp.join("Eclipse Adoptium"), 3));
                    roots.push((vp.join("Microsoft"), 2));
                    roots.push((vp.join(".minecraft"), 2));
                }
            }
        }
        let mut discovered = Vec::new();
        for (r, d) in roots { scout_walk_dir(&r, d, 0, &mut discovered); }
        if let Ok(mut g) = shared_cache().lock() {
            g.evaporate_and_prune();
            for (path, rtype) in discovered { g.deposit_scout_trail(&path, &rtype); }
            let _ = g.save_to_disk();
        }
        SCOUT_RUNNING.store(false, Ordering::SeqCst);
    });
}
