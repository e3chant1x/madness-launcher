use crate::api::{self, ModLoader};
use crate::instances::{slugify, Instance};
use crate::LaunchProgress;
use std::sync::{Arc, Mutex};

pub fn spawn_dna_random_pack(api_host: String, proxy: String, hardcore_beta: bool, prog: Arc<Mutex<LaunchProgress>>) {
    std::thread::spawn(move || {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(42);
        let exp_num = (nanos % 99) + 1;
        let mc_ver = if (nanos / 7) % 2 == 0 { "1.21.1" } else { "1.20.1" };
        let name = if hardcore_beta { format!("💀 Мутант-Бета №{}", exp_num) } else { format!("🧬 Эксперимент №{}", exp_num) };

        if let Ok(mut p) = prog.lock() {
            p.active = true; p.done = 1; p.total = 13;
            p.message = format!("🧬 ДНК-синтез «{}» (MC {} Fabric)...", name, mc_ver);
        }

        let loader_ver = api::fetch_fabric_loaders(mc_ver, &proxy).ok().and_then(|v| v.first().map(|x| x.loader.version.clone())).unwrap_or_else(|| "0.16.10".to_owned());
        let inst = Instance {
            id: slugify(&name),
            name: name.clone(),
            mc_version: mc_ver.to_owned(),
            loader_name: "Fabric".to_owned(),
            fabric_version: Some(loader_ver),
            ram_gb: Some(4),
            jvm_args: String::new(),
            gc_mode: Default::default(),
            use_patched_core: false,
            enable_profiler: false,
        };
        if let Err(e) = inst.save() {
            if let Ok(mut p) = prog.lock() { p.active = false; p.message = format!("Ошибка ДНК: {}", e); }
            return;
        }

        let queries = ["sodium", "lithium", "iris", "create", "jade", "jei", "appleskin", "journeymap", "waystones", "farmers delight", "artifacts", "sophisticated backpacks", "sound physics"];
        let mut installed = 0usize;
        for (i, q) in queries.iter().enumerate() {
            if installed >= 10 { break; }
            if ((nanos.wrapping_add(i as u32 * 17)) % 3) == 0 && i > 2 { continue; }
            let sort = if hardcore_beta && i % 2 == 1 { "newest" } else { "relevance" };
            if let Ok(res) = api::search_projects(&api_host, q, "mod", Some(mc_ver), ModLoader::Fabric, 0, sort, &proxy) {
                if let Some(hit) = res.0.first() {
                    if api::install_mod(&api_host, hit, Some(mc_ver), ModLoader::Fabric, &proxy, inst.dir().join("mods")).is_ok() {
                        installed += 1;
                        if let Ok(mut p) = prog.lock() {
                            p.done = (installed + 2).min(13);
                            p.message = format!("🧬 Вживление гена: {} ({}/10)...", hit.title, installed);
                        }
                    }
                }
            }
        }

        if let Ok(mut p) = prog.lock() {
            p.active = false; p.done = 13;
            p.message = format!("🧬 Сборка «{}» готова ({} модов)! Нажми «Обновить»", name, installed);
        }
    });
}
