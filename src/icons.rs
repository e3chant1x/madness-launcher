use crate::api::{base_dir, client};
use eframe::egui;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::sync::{Arc, Mutex};
use std::thread;

const MAX_ICONS_IN_RAM: usize = 120;

#[derive(Default)]
struct BoundedIconMap {
    map: HashMap<String, Arc<[u8]>>,
    order: VecDeque<String>,
}

impl BoundedIconMap {
    fn get(&mut self, url: &str) -> Option<Arc<[u8]>> {
        let bytes = self.map.get(url)?.clone();
        if let Some(pos) = self.order.iter().position(|u| u == url) {
            self.order.remove(pos);
            self.order.push_back(url.to_owned());
        }
        Some(bytes)
    }

    fn insert(&mut self, url: String, bytes: Arc<[u8]>, ctx: &egui::Context) {
        if self.map.contains_key(&url) {
            if let Some(pos) = self.order.iter().position(|u| u == &url) {
                self.order.remove(pos);
            }
        } else if self.map.len() >= MAX_ICONS_IN_RAM {
            if let Some(oldest) = self.order.pop_front() {
                self.map.remove(&oldest);
                let old_uri = format!("bytes://{}", IconCache::hash_name(&oldest));
                ctx.forget_image(&old_uri);
            }
        }
        self.order.push_back(url.clone());
        self.map.insert(url, bytes);
    }
}

#[derive(Default, Clone)]
pub struct IconCache {
    loaded: Arc<Mutex<BoundedIconMap>>,
    pending: Arc<Mutex<HashSet<String>>>,
}

impl IconCache {
    pub fn get_or_fetch(&self, ctx: &egui::Context, url: &str, proxy_url: &str) -> Option<egui::ImageSource<'static>> {
        if let Some(bytes) = self.loaded.lock().unwrap_or_else(|e| e.into_inner()).get(url) {
            let uri = format!("bytes://{}", Self::hash_name(url));
            return Some(egui::ImageSource::Bytes {
                uri: uri.into(),
                bytes: bytes.into(),
            });
        }

        let mut pend = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        if pend.contains(url) {
            return None;
        }
        pend.insert(url.to_owned());
        drop(pend);

        let url_owned = url.to_owned();
        let proxy_owned = proxy_url.to_owned();
        let loaded_ref = Arc::clone(&self.loaded);
        let pending_ref = Arc::clone(&self.pending);
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let cache_dir = base_dir().join("cache/icons");
            let _ = fs::create_dir_all(&cache_dir);
            let file_path = cache_dir.join(Self::hash_name(&url_owned));

            let data = if file_path.exists() {
                fs::read(&file_path).ok()
            } else {
                client(&proxy_owned)
                    .ok()
                    .and_then(|c| c.get(&url_owned).send().ok())
                    .and_then(|resp| resp.bytes().ok())
                    .map(|b| {
                        let vec = b.to_vec();
                        let _ = fs::write(&file_path, &vec);
                        vec
                    })
            };

            if let Some(bytes) = data {
                loaded_ref
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(url_owned.clone(), Arc::from(bytes), &ctx_clone);
                ctx_clone.request_repaint();
            }
            pending_ref.lock().unwrap_or_else(|e| e.into_inner()).remove(&url_owned);
        });

        None
    }

    pub(crate) fn hash_name(url: &str) -> String {
        let ext = if url.ends_with(".png") {
            "png"
        } else if url.ends_with(".jpg") || url.ends_with(".jpeg") {
            "jpg"
        } else {
            "webp"
        };
        let mut h: u64 = 14695981039346656037;
        for b in url.as_bytes() {
            h ^= *b as u64;
            h = h.wrapping_mul(1099511628211);
        }
        format!("{:x}.{}", h, ext)
    }
}
