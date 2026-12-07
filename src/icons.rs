use crate::api::{base_dir, client};
use eframe::egui;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::sync::{Arc, Mutex};
use std::thread;

const MAX_ICONS_IN_RAM: usize = 120;

#[derive(Default)]
struct BoundedIconMap {
    map: HashMap<String, (Arc<[u8]>, Option<egui::Color32>)>,
    order: VecDeque<String>,
}

impl BoundedIconMap {
    fn get(&mut self, url: &str) -> Option<(Arc<[u8]>, Option<egui::Color32>)> {
        let entry = self.map.get(url)?.clone();
        if let Some(pos) = self.order.iter().position(|u| u == url) {
            self.order.remove(pos);
            self.order.push_back(url.to_owned());
        }
        Some(entry)
    }

    fn insert(&mut self, url: String, bytes: Arc<[u8]>, color: Option<egui::Color32>, ctx: &egui::Context) {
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
        self.map.insert(url, (bytes, color));
    }
}

#[derive(Default, Clone)]
pub struct IconCache {
    loaded: Arc<Mutex<BoundedIconMap>>,
    pending: Arc<Mutex<HashSet<String>>>,
}

impl IconCache {
    pub fn invalidate_local(&self, ctx: &egui::Context, path: &std::path::Path) {
        let key = format!("file://{}", path.display());
        let mut guard = self.loaded.lock().unwrap_or_else(|e| e.into_inner());
        guard.map.remove(&key);
        if let Some(pos) = guard.order.iter().position(|u| u == &key) {
            guard.order.remove(pos);
        }
        let uri = format!("bytes://{}", Self::hash_name(&key));
        ctx.forget_image(&uri);
        let _ = fs::remove_file(path.with_extension("png.color.json"));
    }

    pub fn local_icon_and_color(&self, ctx: &egui::Context, path: &std::path::Path) -> Option<(egui::ImageSource<'static>, Option<egui::Color32>)> {
        if !path.is_file() {
            return None;
        }
        let key = format!("file://{}", path.display());
        if let Some((bytes, col)) = self.loaded.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
            let uri = format!("bytes://{}", Self::hash_name(&key));
            return Some((egui::ImageSource::Bytes { uri: uri.into(), bytes: bytes.into() }, col));
        }
        let raw = fs::read(path).ok()?;
        let color_path = path.with_extension("png.color.json");
        let col = Self::load_or_compute_color(&raw, &color_path);
        let arc_bytes: Arc<[u8]> = Arc::from(raw);
        let uri = format!("bytes://{}", Self::hash_name(&key));
        self.loaded.lock().unwrap_or_else(|e| e.into_inner()).insert(key, Arc::clone(&arc_bytes), col, ctx);
        Some((egui::ImageSource::Bytes { uri: uri.into(), bytes: arc_bytes.into() }, col))
    }

    pub fn dominant_color(&self, url: &str) -> Option<egui::Color32> {
        self.loaded
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .map
            .get(url)
            .and_then(|(_, c)| *c)
    }

    pub fn get_or_fetch(&self, ctx: &egui::Context, url: &str, proxy_url: &str) -> Option<egui::ImageSource<'static>> {
        if let Some((bytes, _)) = self.loaded.lock().unwrap_or_else(|e| e.into_inner()).get(url) {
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
            let fname = Self::hash_name(&url_owned);
            let file_path = cache_dir.join(&fname);
            let color_path = cache_dir.join(format!("{}.color.json", fname));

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
                let dom_color = Self::load_or_compute_color(&bytes, &color_path);
                loaded_ref
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(url_owned.clone(), Arc::from(bytes), dom_color, &ctx_clone);
                ctx_clone.request_repaint();
            }
            pending_ref.lock().unwrap_or_else(|e| e.into_inner()).remove(&url_owned);
        });

        None
    }

    fn load_or_compute_color(bytes: &[u8], color_path: &std::path::Path) -> Option<egui::Color32> {
        if let Ok(raw) = fs::read_to_string(color_path) {
            if let Ok([r, g, b]) = serde_json::from_str::<[u8; 3]>(&raw) {
                return Some(egui::Color32::from_rgb(r, g, b));
            }
        }
        let img = image::load_from_memory(bytes).ok()?.to_rgba8();
        let (mut sr, mut sg, mut sb, mut count) = (0u64, 0u64, 0u64, 0u64);
        for px in img.pixels() {
            let [r, g, b, a] = px.0;
            if a < 140 {
                continue;
            }
            let max_c = r.max(g).max(b);
            let min_c = r.min(g).min(b);
            if max_c < 35 || min_c > 235 {
                continue;
            }
            let weight = (max_c - min_c) as u64 + 16;
            sr += r as u64 * weight;
            sg += g as u64 * weight;
            sb += b as u64 * weight;
            count += weight;
        }
        let rgb = if count > 0 {
            [(sr / count) as u8, (sg / count) as u8, (sb / count) as u8]
        } else {
            return None;
        };
        if let Ok(json) = serde_json::to_string(&rgb) {
            let _ = fs::write(color_path, json);
        }
        Some(egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]))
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
