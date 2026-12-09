use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Cursor, Read};
use std::path::Path;
use zip::ZipArchive;

#[derive(Clone, Debug)]
pub struct JarModNode {
    pub mod_id: String,
    pub name: String,
    pub version: String,
    pub filename: String,
    pub provides: HashSet<String>,
    pub depends: HashMap<String, String>,
    pub conflicts: HashMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConflictKind {
    VersionMismatch,
    IncompatibleMod,
    MissingDependency,
    CyclicDependency,
}

#[derive(Clone, Debug)]
pub struct ModConflict {
    pub kind: ConflictKind,
    pub summary: String,
    pub detail: String,
    pub culprit_filename: String,
    pub culprit_name: String,
    pub target_mod_id: String,
}

pub fn analyze_instance_mods(inst_dir: &Path, mc_version: &str) -> Vec<ModConflict> {
    let mods_dir = inst_dir.join("mods");
    let mut nodes: Vec<JarModNode> = Vec::new();
    let mut embedded_ids: HashSet<String> = HashSet::new();

    if let Ok(entries) = fs::read_dir(&mods_dir) {
        for e in entries.flatten() {
            let p = e.path();
            let fname = e.file_name().to_string_lossy().into_owned();
            if p.is_file() && fname.ends_with(".jar") {
                if let Some((node, nested)) = inspect_jar_deep(&p, &fname) {
                    embedded_ids.extend(nested);
                    nodes.push(node);
                }
            }
        }
    }

    let mut id_index: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, n) in nodes.iter().enumerate() {
        id_index.entry(n.mod_id.clone()).or_default().push(idx);
        for p_id in &n.provides {
            id_index.entry(p_id.clone()).or_default().push(idx);
        }
    }

    let builtin: HashSet<&str> = [
        "minecraft", "java", "fabricloader", "fabric-loader", "fabric",
        "forge", "neoforge", "mixinextras", "org_jetbrains_kotlin_kotlin-stdlib",
    ].into_iter().collect();

    let mut conflicts = Vec::new();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];

    for (u, m) in nodes.iter().enumerate() {
        for (bad_id, bad_range) in &m.conflicts {
            if let Some(targets) = id_index.get(bad_id) {
                for &v in targets {
                    if u != v && matches_range(&nodes[v].version, bad_range) {
                        conflicts.push(ModConflict {
                            kind: ConflictKind::IncompatibleMod,
                            summary: format!("Несовместимость: «{}» конфликтует с «{}» ({})", m.name, nodes[v].name, nodes[v].version),
                            detail: format!("Мод «{}» ({}) объявляет конфликт с {} {}.", m.name, m.filename, bad_id, bad_range),
                            culprit_filename: m.filename.clone(),
                            culprit_name: m.name.clone(),
                            target_mod_id: nodes[v].mod_id.clone(),
                        });
                    }
                }
            }
        }

        for (dep_id, req_range) in &m.depends {
            if dep_id == "minecraft" {
                if !mc_version.is_empty() && !matches_range(mc_version, req_range) {
                    conflicts.push(ModConflict {
                        kind: ConflictKind::VersionMismatch,
                        summary: format!("«{}» требует MC {}, а сборка на {}", m.name, req_range, mc_version),
                        detail: format!("Файл «{}» несовместим с версией ядра {}.", m.filename, mc_version),
                        culprit_filename: m.filename.clone(),
                        culprit_name: m.name.clone(),
                        target_mod_id: m.mod_id.clone(),
                    });
                }
                continue;
            }
            if builtin.contains(dep_id.as_str()) || embedded_ids.contains(dep_id) {
                continue;
            }
            if let Some(providers) = id_index.get(dep_id) {
                let mut satisfied = false;
                for &v in providers {
                    if u != v { adj[u].push(v); }
                    if matches_range(&nodes[v].version, req_range) { satisfied = true; }
                }
                if !satisfied {
                    let present = &nodes[providers[0]];
                    let co_users: Vec<String> = nodes.iter()
                        .filter(|o| o.mod_id != m.mod_id && o.depends.contains_key(dep_id))
                        .map(|o| format!("«{}»", o.name))
                        .collect();
                    let co_note = if co_users.is_empty() { String::new() } else { format!(" (версию {} используют: {})", present.version, co_users.join(", ")) };
                    conflicts.push(ModConflict {
                        kind: ConflictKind::VersionMismatch,
                        summary: format!("Конфликт версий: «{}» требует {} {}, но стоит {}", m.name, present.name, req_range, present.version),
                        detail: format!("Мод «{}» ({}) не подходит к версии {}{}.", m.name, m.filename, present.version, co_note),
                        culprit_filename: m.filename.clone(),
                        culprit_name: m.name.clone(),
                        target_mod_id: dep_id.clone(),
                    });
                }
            } else {
                conflicts.push(ModConflict {
                    kind: ConflictKind::MissingDependency,
                    summary: format!("Отсутствует зависимость: «{}» требует «{}» ({})", m.name, dep_id, req_range),
                    detail: format!("Без библиотеки «{}» мод «{}» ({}) вызовет краш при запуске.", dep_id, m.name, m.filename),
                    culprit_filename: m.filename.clone(),
                    culprit_name: m.name.clone(),
                    target_mod_id: dep_id.clone(),
                });
            }
        }
    }

    for scc in find_strongly_connected_components(&adj) {
        if scc.len() > 1 {
            let chain: Vec<String> = scc.iter().map(|&i| format!("«{}»", nodes[i].name)).collect();
            conflicts.push(ModConflict {
                kind: ConflictKind::CyclicDependency,
                summary: format!("Циклическая зависимость: {}", chain.join(" -> ")),
                detail: "Замкнутый цикл в графе зависимостей. Отключите один из модов.".to_owned(),
                culprit_filename: nodes[scc[0]].filename.clone(),
                culprit_name: nodes[scc[0]].name.clone(),
                target_mod_id: nodes[scc[0]].mod_id.clone(),
            });
        }
    }
    conflicts
}

fn find_strongly_connected_components(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    struct Tarjan<'a> {
        adj: &'a [Vec<usize>],
        index: usize,
        indices: Vec<Option<usize>>,
        lowlink: Vec<usize>,
        on_stack: Vec<bool>,
        stack: Vec<usize>,
        sccs: Vec<Vec<usize>>,
    }
    impl<'a> Tarjan<'a> {
        fn strongconnect(&mut self, v: usize) {
            self.indices[v] = Some(self.index);
            self.lowlink[v] = self.index;
            self.index += 1;
            self.stack.push(v);
            self.on_stack[v] = true;
            for &w in &self.adj[v] {
                if self.indices[w].is_none() {
                    self.strongconnect(w);
                    self.lowlink[v] = self.lowlink[v].min(self.lowlink[w]);
                } else if self.on_stack[w] {
                    self.lowlink[v] = self.lowlink[v].min(self.indices[w].unwrap_or(0));
                }
            }
            if self.lowlink[v] == self.indices[v].unwrap_or(0) {
                let mut comp = Vec::new();
                while let Some(w) = self.stack.pop() {
                    self.on_stack[w] = false;
                    comp.push(w);
                    if w == v { break; }
                }
                self.sccs.push(comp);
            }
        }
    }
    let n = adj.len();
    let mut t = Tarjan { adj, index: 0, indices: vec![None; n], lowlink: vec![0; n], on_stack: vec![false; n], stack: Vec::new(), sccs: Vec::new() };
    for v in 0..n {
        if t.indices[v].is_none() { t.strongconnect(v); }
    }
    t.sccs
}

fn inspect_jar_deep(path: &Path, filename: &str) -> Option<(JarModNode, HashSet<String>)> {
    let file = File::open(path).ok()?;
    let mut archive = ZipArchive::new(file).ok()?;
    let mut nested_ids = HashSet::new();

    let fabric_raw = {
        let mut raw = String::new();
        match archive.by_name("fabric.mod.json") {
            Ok(mut entry) => { entry.read_to_string(&mut raw).ok()?; Some(raw) }
            Err(_) => None,
        }
    };
    if let Some(raw) = fabric_raw {
        let val: Value = serde_json::from_str(&raw).ok()?;
        let mod_id = val.get("id")?.as_str()?.to_owned();
        let name = val.get("name").and_then(|v| v.as_str()).unwrap_or(&mod_id).to_owned();
        let version = val.get("version").and_then(|v| v.as_str()).unwrap_or("0.0.0").to_owned();

        let mut provides = HashSet::new();
        if let Some(arr) = val.get("provides").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(s) = item.as_str() { provides.insert(s.to_owned()); }
            }
        }
        let mut depends = HashMap::new();
        if let Some(obj) = val.get("depends").and_then(|v| v.as_object()) {
            for (k, v) in obj {
                let req = match v {
                    Value::String(s) => s.clone(),
                    Value::Array(arr) => arr.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" || "),
                    _ => "*".to_owned(),
                };
                depends.insert(k.clone(), req);
            }
        }
        let mut conflicts = HashMap::new();
        for key in ["breaks", "conflicts"] {
            if let Some(obj) = val.get(key).and_then(|v| v.as_object()) {
                for (k, v) in obj {
                    let req = match v {
                        Value::String(s) => s.clone(),
                        Value::Array(arr) => arr.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" || "),
                        _ => "*".to_owned(),
                    };
                    conflicts.insert(k.clone(), req);
                }
            }
        }
        let jar_paths: Vec<String> = val.get("jars").and_then(|v| v.as_array())
            .map(|arr| arr.iter().filter_map(|i| i.get("file").and_then(|f| f.as_str()).map(str::to_owned)).collect())
            .unwrap_or_default();

        for jp in jar_paths {
            if let Ok(mut je) = archive.by_name(&jp) {
                let mut buf = Vec::new();
                if je.read_to_end(&mut buf).is_ok() {
                    if let Ok(mut sub_zip) = ZipArchive::new(Cursor::new(buf)) {
                        if let Ok(mut sub_f) = sub_zip.by_name("fabric.mod.json") {
                            let mut sub_raw = String::new();
                            if sub_f.read_to_string(&mut sub_raw).is_ok() {
                                if let Ok(sv) = serde_json::from_str::<Value>(&sub_raw) {
                                    if let Some(sid) = sv.get("id").and_then(|x| x.as_str()) { nested_ids.insert(sid.to_owned()); }
                                }
                            }
                        }
                    }
                }
            }
        }
        return Some((JarModNode { mod_id, name, version, filename: filename.to_owned(), provides, depends, conflicts }, nested_ids));
    }

    for toml_path in ["META-INF/neoforge.mods.toml", "META-INF/mods.toml"] {
        if let Ok(mut entry) = archive.by_name(toml_path) {
            let mut raw = String::new();
            if entry.read_to_string(&mut raw).is_ok() {
                if let Some(node) = parse_forge_toml(&raw, filename, path) { return Some((node, nested_ids)); }
            }
        }
    }
    None
}

fn parse_forge_toml(raw: &str, filename: &str, _path: &Path) -> Option<JarModNode> {
    let doc: toml::Value = toml::from_str(raw).ok()?;
    let first_mod = doc.get("mods")?.as_array()?.first()?;
    let mod_id = first_mod.get("modId")?.as_str()?.to_owned();
    let name = first_mod
        .get("displayName")
        .and_then(|v| v.as_str())
        .unwrap_or(&mod_id)
        .to_owned();
    let version = first_mod
        .get("version")
        .and_then(|v| v.as_str())
        .filter(|s| !s.starts_with("${"))
        .unwrap_or("0.0.0")
        .to_owned();

    let mut depends = HashMap::new();
    let mut conflicts = HashMap::new();
    if let Some(deps_table) = doc.get("dependencies").and_then(|v| v.as_table()) {
        let mod_deps = deps_table
            .get(&mod_id)
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten();
        for dep in mod_deps {
            let Some(dep_id) = dep.get("modId").and_then(|v| v.as_str()) else { continue; };
            let dep_type = dep.get("type").and_then(|v| v.as_str()).unwrap_or("");
            let range = dep.get("versionRange").and_then(|v| v.as_str()).unwrap_or("*").to_owned();
            if dep_type == "incompatible" || dep_type == "discouraged" {
                conflicts.insert(dep_id.to_owned(), range);
                continue;
            }
            let is_req = dep.get("mandatory").and_then(|v| v.as_bool()).unwrap_or_else(|| {
                if dep_type.is_empty() { true } else { dep_type == "required" }
            });
            if is_req {
                depends.insert(dep_id.to_owned(), range);
            }
        }
    }

    Some(JarModNode {
        mod_id,
        name,
        version,
        filename: filename.to_owned(),
        provides: HashSet::new(),
        depends,
        conflicts,
    })
}

fn parse_ver_nums(v: &str) -> Vec<u64> {
    let clean = v.split('+').next().unwrap_or(v).split('-').next().unwrap_or(v);
    clean.split('.').filter_map(|p| {
        let d: String = p.chars().take_while(|c| c.is_ascii_digit()).collect();
        if d.is_empty() { None } else { d.parse::<u64>().ok() }
    }).collect()
}

fn cmp_ver(a: &str, b: &str) -> std::cmp::Ordering {
    let (va, vb) = (parse_ver_nums(a), parse_ver_nums(b));
    for i in 0..va.len().max(vb.len()) {
        let (x, y) = (*va.get(i).unwrap_or(&0), *vb.get(i).unwrap_or(&0));
        if x != y { return x.cmp(&y); }
    }
    let pre_a = a.split('+').next().unwrap_or(a).split_once('-').map(|(_, p)| p);
    let pre_b = b.split('+').next().unwrap_or(b).split_once('-').map(|(_, p)| p);
    match (pre_a, pre_b) {
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (Some(_), None) => std::cmp::Ordering::Less,
        (Some(pa), Some(pb)) => pa.cmp(pb),
        (None, None) => std::cmp::Ordering::Equal,
    }
}

pub fn matches_range(actual: &str, req: &str) -> bool {
    let r = req.trim();
    if r.is_empty() || r == "*" { return true; }
    if r.contains("||") { return r.split("||").any(|p| matches_range(actual, p)); }
    if (r.starts_with('[') || r.starts_with('(')) && (r.ends_with(']') || r.ends_with(')')) {
        return matches_maven_interval(actual, r);
    }
    r.split_whitespace().all(|tok| matches_single_token(actual, tok))
}

fn matches_maven_interval(actual: &str, interval: &str) -> bool {
    let (inc_l, inc_h) = (interval.starts_with('['), interval.ends_with(']'));
    let inner = &interval[1..interval.len() - 1];
    let Some((low, high)) = inner.split_once(',') else { return cmp_ver(actual, inner.trim()).is_eq(); };
    let (low, high) = (low.trim(), high.trim());
    let l_ok = low.is_empty() || if inc_l { cmp_ver(actual, low).is_ge() } else { cmp_ver(actual, low).is_gt() };
    let h_ok = high.is_empty() || if inc_h { cmp_ver(actual, high).is_le() } else { cmp_ver(actual, high).is_lt() };
    l_ok && h_ok
}

fn matches_single_token(actual: &str, token: &str) -> bool {
    let t = token.trim();
    if t.is_empty() || t == "*" { return true; }
    if let Some(r) = t.strip_prefix("!=") { return !cmp_ver(actual, r).is_eq(); }
    if let Some(r) = t.strip_prefix(">=") { return cmp_ver(actual, r).is_ge(); }
    if let Some(r) = t.strip_prefix("<=") { return cmp_ver(actual, r).is_le(); }
    if let Some(r) = t.strip_prefix('>') { return cmp_ver(actual, r).is_gt(); }
    if let Some(r) = t.strip_prefix('<') { return cmp_ver(actual, r).is_lt(); }
    if let Some(r) = t.strip_prefix('=') { return cmp_ver(actual, r).is_eq(); }
    if let Some(r) = t.strip_prefix('^') {
        if cmp_ver(actual, r).is_lt() { return false; }
        let (b, a) = (parse_ver_nums(r), parse_ver_nums(actual));
        let (b0, b1, b2) = (*b.first().unwrap_or(&0), *b.get(1).unwrap_or(&0), *b.get(2).unwrap_or(&0));
        let (a0, a1, a2) = (*a.first().unwrap_or(&0), *a.get(1).unwrap_or(&0), *a.get(2).unwrap_or(&0));
        if b0 > 0 { return a0 == b0; }
        if b1 > 0 { return a0 == 0 && a1 == b1; }
        return a0 == 0 && a1 == 0 && a2 == b2;
    }
    if let Some(r) = t.strip_prefix('~') {
        if cmp_ver(actual, r).is_lt() { return false; }
        let (b, a) = (parse_ver_nums(r), parse_ver_nums(actual));
        if b.len() < 2 {
            return a.first().unwrap_or(&0) == b.first().unwrap_or(&0);
        }
        return a.first().unwrap_or(&0) == b.first().unwrap_or(&0) && a.get(1).unwrap_or(&0) == b.get(1).unwrap_or(&0);
    }
    if t.ends_with(".x") || t.ends_with(".*") || t.ends_with(".X") {
        let prefix_str = t.trim_end_matches(".x").trim_end_matches(".*").trim_end_matches(".X");
        let req_parts = parse_ver_nums(prefix_str);
        let act_parts = parse_ver_nums(actual);
        return req_parts.iter().enumerate().all(|(i, v)| act_parts.get(i).unwrap_or(&0) == v);
    }
    cmp_ver(actual, t).is_eq()
}


#[cfg(test)]
mod tests {
    use super::{cmp_ver, matches_range};
    use crate::auth::offline_uuid;
    use crate::logs::{classify_line, LogLevel};

    #[test]
    fn test_semver_caret_zero_minor_and_patch() {
        assert!(matches_range("0.2.3", "^0.2.3"));
        assert!(matches_range("0.2.9", "^0.2.3"));
        assert!(!matches_range("0.3.0", "^0.2.3"));
        assert!(matches_range("0.0.3", "^0.0.3"));
        assert!(!matches_range("0.0.4", "^0.0.3"));
        assert!(matches_range("1.9.0", "^1.2.0"));
        assert!(!matches_range("2.0.0", "^1.2.0"));
    }

    #[test]
    fn test_semver_wildcards_and_tilde() {
        assert!(matches_range("1.2.0", "1.2.x"));
        assert!(matches_range("1.2.9", "1.2.x"));
        assert!(!matches_range("1.20.1", "1.2.x"));
        assert!(matches_range("1.5.0", "~1"));
        assert!(!matches_range("2.0.0", "~1"));
        assert!(matches_range("1.20.4", "[1.20.1,1.21)"));
        assert!(!matches_range("1.21.0", "[1.20.1,1.21)"));
        assert!(cmp_ver("1.0.0-beta", "1.0.0").is_lt());
    }

    #[test]
    fn test_offline_uuid_rfc4122_v3() {
        let u = offline_uuid("Madness");
        assert_eq!(u.len(), 36);
        assert_eq!(&u[14..15], "3");
    }

    #[test]
    fn test_log_classify_tab_stacktrace() {
        assert_eq!(classify_line("\tat java.base/java.lang.Thread.run(Thread.java:1583)"), LogLevel::Error);
        assert_eq!(classify_line("[12:00:00] [Render thread/WARN]: Low memory"), LogLevel::Warn);
        assert_eq!(classify_line("[12:00:00] [Render thread/INFO]: Loaded 42 mods"), LogLevel::Info);
    }
}

pub fn build_mod_graph(inst_dir: &Path) -> Vec<JarModNode> {
    let mut nodes = Vec::new();
    if let Ok(entries) = fs::read_dir(inst_dir.join("mods")) {
        for e in entries.flatten() {
            let p = e.path();
            let fname = e.file_name().to_string_lossy().into_owned();
            if p.is_file() && fname.ends_with(".jar") {
                if let Some((node, _)) = inspect_jar_deep(&p, &fname) { nodes.push(node); }
            }
        }
    }
    nodes
}
