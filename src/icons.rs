use crate::api::{base_dir, client};
use eframe::egui;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::sync::{Arc, Mutex};
use std::thread;

const MAX_ICONS_IN_RAM: usize = 48;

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

    /// Возвращает чёткую 64x64 голову скина (Nearest-Neighbor без мыла + 2-й слой шлема)
    pub fn get_or_fetch_crisp_head(
        &self,
        ctx: &egui::Context,
        username: &str,
        skin_url: Option<&str>,
        proxy_url: &str,
    ) -> Option<egui::ImageSource<'static>> {
        let key = format!("head_crisp://{}|{}", username, skin_url.unwrap_or("offline"));
        if let Some((bytes, _)) = self.loaded.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
            let uri = format!("bytes://{}", Self::hash_name(&key));
            return Some(egui::ImageSource::Bytes { uri: uri.into(), bytes: bytes.into() });
        }
        let mut pend = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        if pend.contains(&key) { return None; }
        pend.insert(key.clone());
        drop(pend);

        let skin_owned = skin_url.map(|s| s.to_owned());
        let user_owned = username.to_owned();
        let proxy_owned = proxy_url.to_owned();
        let loaded_ref = Arc::clone(&self.loaded);
        let pending_ref = Arc::clone(&self.pending);
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let fetch_url = skin_owned.unwrap_or_else(|| format!("https://minotar.net{}", user_owned));
            let raw_skin = client(&proxy_owned)
                .ok()
                .and_then(|c| c.get(&fetch_url).send().ok())
                .and_then(|r| r.bytes().ok())
                .map(|b| b.to_vec());

            let png_bytes = raw_skin.and_then(|b| {
                let img = image::load_from_memory(&b).ok()?.to_rgba8();
                if img.width() < 64 || img.height() < 32 { return None; }
                let mut out = image::RgbaImage::new(64, 64);
                for y in 0..8u32 {
                    for x in 0..8u32 {
                        let mut px = *img.get_pixel(8 + x, 8 + y);
                        // Накладываем второй слой (шлем/волосы) с координат (40+x, 8+y)
                        let hat = *img.get_pixel(40 + x, 8 + y);
                        if hat.0[3] > 20 {
                            let a = hat.0[3] as f32 / 255.0;
                            for c in 0..3 {
                                px.0[c] = (px.0[c] as f32 * (1.0 - a) + hat.0[c] as f32 * a).round() as u8;
                            }
                            px.0[3] = 255;
                        }
                        for dy in 0..8u32 {
                            for dx in 0..8u32 {
                                out.put_pixel(x * 8 + dx, y * 8 + dy, px);
                            }
                        }
                    }
                }
                let mut buf = std::io::Cursor::new(Vec::new());
                image::DynamicImage::ImageRgba8(out).write_to(&mut buf, image::ImageFormat::Png).ok()?;
                Some(buf.into_inner())
            });

            if let Some(bytes) = png_bytes {
                loaded_ref.lock().unwrap_or_else(|e| e.into_inner()).insert(key.clone(), Arc::from(bytes), None, &ctx_clone);
                ctx_clone.request_repaint();
            }
            pending_ref.lock().unwrap_or_else(|e| e.into_inner()).remove(&key);
        });
        None
    }

    pub fn compute_server_accent_color(rgba: &[u8], fallback: egui::Color32) -> egui::Color32 {
        let (mut sr, mut sg, mut sb, mut total_w) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        for px in rgba.chunks_exact(4) {
            let a = px[3] as f64 / 255.0;
            if a < 0.4 { continue; }
            let (r, g, b) = (px[0] as f64 / 255.0, px[1] as f64 / 255.0, px[2] as f64 / 255.0);
            let max_c = r.max(g).max(b);
            let min_c = r.min(g).min(b);
            let delta = max_c - min_c;
            if max_c < 0.14 || (max_c > 0.94 && delta < 0.08) { continue; }
            let sat = if max_c > 0.0 { delta / max_c } else { 0.0 };
            let w = a * (0.15 + sat.powi(2) * 4.5) * (0.4 + 0.6 * max_c);
            sr += px[0] as f64 * w; sg += px[1] as f64 * w; sb += px[2] as f64 * w;
            total_w += w;
        }
        if total_w <= 0.001 { return fallback; }
        let (mut r, mut g, mut b) = ((sr / total_w) as u8, (sg / total_w) as u8, (sb / total_w) as u8);
        let lum = 0.2126 * (r as f32) + 0.7152 * (g as f32) + 0.0722 * (b as f32);
        if lum < 75.0 && lum > 1.0 {
            let boost = (75.0 / lum).min(2.2);
            r = ((r as f32) * boost).min(255.0) as u8;
            g = ((g as f32) * boost).min(255.0) as u8;
            b = ((b as f32) * boost).min(255.0) as u8;
        }
        egui::Color32::from_rgb(r, g, b)
    }

    pub fn paint_server_card_bg(p: &egui::Painter, rect: egui::Rect, server_accent: egui::Color32, hovered: bool, selected: bool) {
        let fill_alpha = if selected { 36 } else if hovered { 24 } else { 14 };
        let stroke_alpha = if selected { 235 } else if hovered { 175 } else { 95 };
        p.rect_filled(rect, 10.0, egui::Color32::from_rgb(17, 22, 32));
        p.rect_filled(rect, 10.0, egui::Color32::from_rgba_unmultiplied(server_accent.r(), server_accent.g(), server_accent.b(), fill_alpha));
        p.rect_stroke(rect, 10.0, egui::Stroke::new(if selected { 1.6 } else { 1.1 }, egui::Color32::from_rgba_unmultiplied(server_accent.r(), server_accent.g(), server_accent.b(), stroke_alpha)), egui::StrokeKind::Inside);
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


pub fn draw_nav_icon(painter: &egui::Painter, tab: crate::Tab, c: egui::Pos2, col: egui::Color32) {
    let st = egui::Stroke::new(1.5, col);
    let fill = egui::Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 28);
    match tab {
        crate::Tab::QuickLaunch | crate::Tab::Play => {
            painter.add(egui::Shape::convex_polygon(
                vec![c + egui::vec2(-3.5, -5.0), c + egui::vec2(5.0, 0.0), c + egui::vec2(-3.5, 5.0)],
                fill, st,
            ));
        }
        crate::Tab::Instances => {
            painter.rect(egui::Rect::from_center_size(c, egui::vec2(10.0, 10.0)), 2.0, fill, st, egui::StrokeKind::Middle);
            painter.line_segment([c + egui::vec2(-5.0, -1.5), c + egui::vec2(5.0, -1.5)], st);
        }
        crate::Tab::Mods | crate::Tab::InstMods => {
            painter.rect(egui::Rect::from_center_size(c, egui::vec2(9.0, 9.0)), 2.0, fill, st, egui::StrokeKind::Middle);
            painter.circle_stroke(c + egui::vec2(0.0, -4.5), 2.0, st);
        }
        crate::Tab::Modpacks | crate::Tab::ResourcePacks => {
            painter.rect(egui::Rect::from_center_size(c + egui::vec2(-1.5, 1.5), egui::vec2(8.0, 8.0)), 1.5, fill, st, egui::StrokeKind::Middle);
            painter.line_segment([c + egui::vec2(-2.0, -4.5), c + egui::vec2(4.5, -4.5)], st);
            painter.line_segment([c + egui::vec2(4.5, -4.5), c + egui::vec2(4.5, 2.0)], st);
        }
        crate::Tab::Shaders => {
            for d in [egui::vec2(0.0, -5.5), egui::vec2(0.0, 5.5), egui::vec2(-5.5, 0.0), egui::vec2(5.5, 0.0)] {
                painter.line_segment([c, c + d], st);
            }
        }
        crate::Tab::Graph => {
            let pts = [c + egui::vec2(-4.0, -3.5), c + egui::vec2(4.0, -2.5), c + egui::vec2(0.0, 4.5)];
            for p in pts { painter.circle_filled(p, 2.0, col); }
            painter.line_segment([pts[0], pts[1]], st); painter.line_segment([pts[1], pts[2]], st);
        }

        crate::Tab::Logs => {
            painter.rect(egui::Rect::from_center_size(c, egui::vec2(9.0, 11.0)), 1.5, fill, st, egui::StrokeKind::Middle);
            for y in [-2.5, 0.0, 2.5] { painter.line_segment([c + egui::vec2(-2.5, y), c + egui::vec2(2.5, y)], st); }
        }
        crate::Tab::Settings => {
            painter.circle(c, 3.2, fill, st);
            for i in 0..6 {
                let a = (i as f32) * std::f32::consts::TAU / 6.0;
                painter.line_segment([c + egui::vec2(a.cos()*3.5, a.sin()*3.5), c + egui::vec2(a.cos()*5.5, a.sin()*5.5)], st);
            }
        }
    }
}


pub fn draw_burger_icon(painter: &egui::Painter, c: egui::Pos2, col: egui::Color32, open_t: f32) {
    let st = egui::Stroke::new(1.6, col);
    let w = 6.5 - open_t * 1.5;
    for (i, dy) in [-4.0, 0.0, 4.0].iter().enumerate() {
        let shift = if i == 1 { -open_t * 2.0 } else { 0.0 };
        painter.line_segment([c + egui::vec2(-w + shift, *dy), c + egui::vec2(w + shift, *dy)], st);
    }
}
