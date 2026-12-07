use crate::api::{self, ModLoader, ModProject};
use crate::mod_versions::{self, RemoteModVersion};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Default)]
pub struct CatalogTaskState {
    pub busy: bool,
    pub status_msg: Option<String>,
    pub search_out: Option<(String, Vec<ModProject>, usize)>,
    pub versions_out: Option<(String, Vec<RemoteModVersion>)>,
}

pub fn spawn_search(
    state: Arc<Mutex<CatalogTaskState>>,
    api_host: String,
    query: String,
    ptype: String,
    gv: Option<String>,
    ld: ModLoader,
    offset: usize,
    sort_index: String,
    proxy: String,
) {
    if let Ok(mut st) = state.lock() {
        st.busy = true;
    }
    thread::spawn(move || {
        let res = api::search_projects(&api_host, &query, &ptype, gv.as_deref(), ld, offset, &sort_index, &proxy);
        if let Ok(mut st) = state.lock() {
            st.busy = false;
            match res {
                Ok((list, total)) => {
                    st.status_msg = Some(format!("Найдено: {} (всего {})", list.len(), total));
                    st.search_out = Some((ptype, list, total));
                }
                Err(e) => st.status_msg = Some(format!("❌ {}", e)),
            }
        }
    });
}

pub fn spawn_fetch_versions(
    state: Arc<Mutex<CatalogTaskState>>,
    api_host: String,
    cache_key: String,
    project_id: String,
    title: String,
    gv: Option<String>,
    ld: ModLoader,
    proxy: String,
) {
    if let Ok(mut st) = state.lock() {
        st.busy = true;
    }
    thread::spawn(move || {
        let base = format!("{}://{}", "https", api_host.trim().trim_start_matches("https://").trim_end_matches('/'));
        let mut params = Vec::new();
        if let Some(ref g) = gv {
            if !g.is_empty() {
                params.push(format!("game_versions=[\"{}\"]", g));
            }
        }
        if let Some(slug) = ld.slug() {
            params.push(format!("loaders=[\"{}\"]", slug));
        }
        let url = if params.is_empty() {
            format!("{}/v2/project/{}/version", base, project_id)
        } else {
            format!("{}/v2/project/{}/version?{}", base, project_id, params.join("&"))
        };
        let res = api::client(&proxy)
            .and_then(|hc| hc.get(&url).send().map_err(|e| e.to_string()))
            .and_then(|r| r.json::<Vec<RemoteModVersion>>().map_err(|e| e.to_string()));

        if let Ok(mut st) = state.lock() {
            st.busy = false;
            match res {
                Ok(list) => {
                    st.status_msg = Some(format!("Загружено версий для «{}»: {}", title, list.len()));
                    st.versions_out = Some((cache_key, list));
                }
                Err(e) => st.status_msg = Some(format!("❌ {}", e)),
            }
        }
    });
}

pub fn spawn_download(
    state: Arc<Mutex<CatalogTaskState>>,
    api_host: String,
    item: ModProject,
    chosen_ver: Option<RemoteModVersion>,
    gv: Option<String>,
    ld: ModLoader,
    proxy: String,
    target_dir: PathBuf,
    is_mod: bool,
) {
    if let Ok(mut st) = state.lock() {
        st.busy = true;
        st.status_msg = Some(format!("⏳ Скачивание «{}»...", item.title));
    }
    thread::spawn(move || {
        let res = if let Some(ref rv) = chosen_ver {
            mod_versions::install_specific_version(&target_dir, &item.project_id, &item.title, rv, &proxy, is_mod)
        } else {
            api::install_mod(&api_host, &item, gv.as_deref(), ld, &proxy, target_dir)
        };
        if let Ok(mut st) = state.lock() {
            st.busy = false;
            st.status_msg = Some(match res {
                Ok(msg) => msg,
                Err(e) => format!("❌ {}", e),
            });
        }
    });
}
