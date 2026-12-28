use crate::icons::IconCache;
use crate::instances::Instance;
use crate::vfx::VfxEngine;
use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedServer {
    pub name: String,
    pub ip: String,
}

#[derive(Clone, Debug)]
pub struct SavedWorld {
    pub folder_name: String,
    pub icon_path: PathBuf,
}

#[derive(Deserialize)]
struct MojangNewsFeed {
    entries: Vec<MojangNewsEntry>,
}

#[derive(Deserialize, Clone)]
struct MojangNewsEntry {
    #[serde(rename = "playPageImage")]
    play_page_image: Option<MojangNewsImage>,
    #[serde(rename = "newsPageImage")]
    news_page_image: Option<MojangNewsImage>,
}

#[derive(Deserialize, Clone)]
struct MojangNewsImage {
    url: String,
}

pub struct PanoramaState {
    pub cached_inst_id: String,
    pub screenshots: Vec<PathBuf>,
    pub mojang_banners: Arc<Mutex<HashMap<String, PathBuf>>>,
    pub banners_started: bool,
    pub servers: Vec<SavedServer>,
    pub worlds: Vec<SavedWorld>,
    pub pings: Arc<Mutex<HashMap<String, Result<u128, ()>>>>,
    pub last_ping_at: Option<Instant>,
    pub adding_server: bool,
    pub new_srv_name: String,
    pub new_srv_ip: String,
    pub carousel_offset: f32,
    pub launch_fade: f32,
    pub last_idx: usize,
    pub promo_cards: Arc<Mutex<Vec<PathBuf>>>,
    pub promo_started: bool,
}

impl Default for PanoramaState {
    fn default() -> Self {
        Self {
            cached_inst_id: String::new(),
            screenshots: Vec::new(),
            mojang_banners: Arc::new(Mutex::new(HashMap::new())),
            banners_started: false,
            servers: Vec::new(),
            worlds: Vec::new(),
            pings: Arc::new(Mutex::new(HashMap::new())),
            last_ping_at: None,
            adding_server: false,
            new_srv_name: String::new(),
            new_srv_ip: String::new(),
            carousel_offset: 0.0,
            launch_fade: 0.0,
            last_idx: usize::MAX,
            promo_cards: Arc::new(Mutex::new(Vec::new())),
            promo_started: false,
        }
    }
}
fn wiki_slug_for_version(ver: &str) -> &'static str {
    let v = ver.trim();
    if v.starts_with("26.4") { "Deep_Freeze" }
    else if v.starts_with("26.3") { "Wilderness_Bound" }
    else if v.starts_with("26.2") { "Chaos_Cubed" }
    else if v.starts_with("26.1") { "Tiny_Takeover" }
    else if v.starts_with("1.21.11") { "Mounts_of_Mayhem" }
    else if v.starts_with("1.21.9") || v.starts_with("1.21.10") { "The_Copper_Age" }
    else if v.starts_with("1.21.6") || v.starts_with("1.21.7") || v.starts_with("1.21.8") { "Chase_the_Skies" }
    else if v.starts_with("1.21.5") { "Spring_to_Life" }
    else if v.starts_with("1.21.4") { "The_Garden_Awakens" }
    else if v.starts_with("1.21.2") || v.starts_with("1.21.3") { "Bundles_of_Bravery" }
    else if v.starts_with("1.21") { "Tricky_Trials" }
    else if v.starts_with("1.20") { "Trails_&_Tales" }
    else if v.starts_with("1.19") { "The_Wild_Update" }
    else if v.starts_with("1.18") { "Caves_&_Cliffs:_Part_II" }
    else if v.starts_with("1.17") { "Caves_&_Cliffs:_Part_I" }
    else if v.starts_with("1.16") { "Nether_Update" }
    else { "Deep_Freeze" }
}

fn spawn_fetch_mojang_banners(out: Arc<Mutex<HashMap<String, PathBuf>>>, target_ver: String, proxy_url: String) {
    static IN_FLIGHT: std::sync::OnceLock<Mutex<std::collections::HashSet<String>>> = std::sync::OnceLock::new();
    let slug = wiki_slug_for_version(&target_ver).to_owned();

    let lock = IN_FLIGHT.get_or_init(|| Mutex::new(std::collections::HashSet::new()));
    if let Ok(mut set) = lock.lock() {
        if !set.insert(slug.clone()) { return; }
    }

    std::thread::spawn(move || {
        let _guard = scopeguard_cleanup(&slug, lock);
        let cache_dir = crate::api::base_dir().join("cache").join("wiki_update_banners");
        let _ = std::fs::create_dir_all(&cache_dir);

        if let Ok(entries) = std::fs::read_dir(&cache_dir) {
            let mut map = HashMap::new();
            for e in entries.flatten() {
                let p = e.path();
                if p.is_file() {
                    if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                        map.insert(stem.to_owned(), p);
                    }
                }
            }
            if !map.is_empty() {
                if let Ok(mut g) = out.lock() { g.extend(map); }
            }
        }

        let safe_stem = slug.replace(':', "_");
        if out.lock().map(|g| g.contains_key(&safe_stem)).unwrap_or(false) {
            return;
        }

        let Ok(client) = crate::api::client(&proxy_url) else { return };
        let enc_title = slug.replace('&', "%26").replace(':', "%3A");
        let req_url = format!(
            concat!("https://", "minecraft", ".wiki/api.php?action=query&titles={}&prop=pageimages&piprop=original&format=json"),
            enc_title
        );
        let Ok(resp) = client.get(&req_url)
            .header("User-Agent", "MadnessLauncher/2.2 (contact: local)")
            .send()
        else { return };
        let Ok(val) = resp.json::<serde_json::Value>() else { return };

        let img_url = val["query"]["pages"]
            .as_object()
            .and_then(|pages| pages.values().next())
            .and_then(|page| page["original"]["source"].as_str())
            .map(str::to_owned);

        if let Some(url) = img_url {
            let ext = url.split('?').next().unwrap_or(&url).rsplit('.').next().filter(|e| e.len() <= 4).unwrap_or("jpg");
            let dest = cache_dir.join(format!("{}.{}", safe_stem, ext));
            if let Ok(img_resp) = client.get(&url).header("User-Agent", "MadnessLauncher/2.2 (contact: local)").send() {
                if let Ok(bytes) = img_resp.bytes() {
                    if std::fs::write(&dest, &bytes).is_ok() {
                        if let Ok(mut g) = out.lock() { g.insert(safe_stem, dest); }
                    }
                }
            }
        }
    });
}

struct FlightGuard<'a>(&'a Mutex<std::collections::HashSet<String>>, String);
impl Drop for FlightGuard<'_> {
    fn drop(&mut self) {
        if let Ok(mut set) = self.0.lock() { set.remove(&self.1); }
    }
}
fn scopeguard_cleanup<'a>(slug: &str, lock: &'a Mutex<std::collections::HashSet<String>>) -> FlightGuard<'a> {
    FlightGuard(lock, slug.to_owned())
}

fn parse_nbt_servers(data: &[u8]) -> Vec<SavedServer> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 6 < data.len() {
        if data[i] == 0x08 && i + 3 < data.len() {
            let nlen = u16::from_be_bytes([data[i + 1], data[i + 2]]) as usize;
            if i + 3 + nlen + 2 <= data.len() {
                let key = &data[i + 3..i + 3 + nlen];
                let vlen = u16::from_be_bytes([data[i + 3 + nlen], data[i + 4 + nlen]]) as usize;
                let vstart = i + 5 + nlen;
                if vstart + vlen <= data.len() {
                    let val = String::from_utf8_lossy(&data[vstart..vstart + vlen]).into_owned();
                    if key == b"ip" {
                        out.push(SavedServer { name: val.clone(), ip: val });
                    } else if key == b"name" {
                        if let Some(last) = out.last_mut() {
                            if last.name == last.ip { last.name = val; }
                        }
                    }
                    i = vstart + vlen;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

impl PanoramaState {
    pub fn ensure_data(&mut self, inst: &Instance, proxy_url: &str) {
        if !self.promo_started {
            self.promo_started = true;
            spawn_fetch_wiki_promo_cards(Arc::clone(&self.promo_cards), proxy_url.to_owned());
        }
        if !self.banners_started || self.cached_inst_id != inst.id {
            self.banners_started = true;
            spawn_fetch_mojang_banners(Arc::clone(&self.mojang_banners), inst.mc_version.clone(), proxy_url.to_owned());
        }
        if self.cached_inst_id != inst.id {
            self.cached_inst_id = inst.id.clone();
            self.screenshots.clear();
            self.servers.clear();
            self.worlds.clear();
            self.last_ping_at = None;

            if let Ok(entries) = std::fs::read_dir(inst.dir().join("screenshots")) {
                let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| {
                    p.extension().and_then(|s| s.to_str())
                        .map(|ext| matches!(ext.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg"))
                        .unwrap_or(false)
                }).collect();
                files.sort();
                self.screenshots = files.into_iter().rev().take(3).collect();
            }

            if let Ok(bytes) = std::fs::read(inst.dir().join("servers.dat")) {
                self.servers.extend(parse_nbt_servers(&bytes));
            }
            if let Ok(raw) = std::fs::read_to_string(inst.dir().join("madness_servers.json")) {
                if let Ok(list) = serde_json::from_str::<Vec<SavedServer>>(&raw) {
                    for s in list {
                        if !self.servers.iter().any(|x| x.ip == s.ip) { self.servers.push(s); }
                    }
                }
            }

            if let Ok(entries) = std::fs::read_dir(inst.dir().join("saves")) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_dir() && p.join("level.dat").is_file() {
                        let folder_name = e.file_name().to_string_lossy().into_owned();
                        self.worlds.push(SavedWorld { icon_path: p.join("icon.png"), folder_name });
                    }
                }
            }
        }

        let need_ping = self.last_ping_at.map(|t| t.elapsed() > Duration::from_secs(12)).unwrap_or(true);
        if need_ping && !self.servers.is_empty() {
            self.last_ping_at = Some(Instant::now());
            let ips: Vec<String> = self.servers.iter().map(|s| s.ip.clone()).collect();
            let pings_arc = Arc::clone(&self.pings);
            std::thread::spawn(move || {
                for ip in ips {
                    let addr_str = if ip.contains(':') { ip.clone() } else { format!("{}:25565", ip) };
                    let res = if let Ok(mut addrs) = addr_str.to_socket_addrs() {
                        if let Some(sa) = addrs.next() {
                            let t0 = Instant::now();
                            match TcpStream::connect_timeout(&sa, Duration::from_millis(1200)) {
                                Ok(_) => Ok(t0.elapsed().as_millis().max(1)),
                                Err(_) => Err(()),
                            }
                        } else { Err(()) }
                    } else { Err(()) };
                    if let Ok(mut map) = pings_arc.lock() { map.insert(ip, res); }
                }
            });
        }
    }

    pub fn save_custom_servers(&self, inst_dir: &Path) {
        let _ = std::fs::create_dir_all(inst_dir);
        if let Ok(json) = serde_json::to_string_pretty(&self.servers) {
            let _ = std::fs::write(inst_dir.join("madness_servers.json"), json);
        }
    }
}

pub enum PanoramaAction {
    None,
    Launch,
    LaunchServer(String),
    PrevInstance,
    NextInstance,
    OpenEditor,
    CreateNew,
    ToggleCorePatch,
    ToggleProfiler,
}

/// Глобальный фикс затемнения: цвет зависит от текущей темы (не жесткий BLACK), без треугольников, с идеальным Rounding
fn get_themed_panorama_tex(ctx: &egui::Context, path: &Path, accent: Color32) -> Option<egui::TextureHandle> {
    let key = format!("themed_pano:{}:{:02x}{:02x}{:02x}", path.display(), accent.r(), accent.g(), accent.b());
    let id = egui::Id::unique(&key);
    if let Some(tex) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(tex);
    }
    let img = image::open(path).ok()?.to_rgba8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let max_c = accent.r().max(accent.g()).max(accent.b()) as f32;
    let min_c = accent.r().min(accent.g()).min(accent.b()) as f32;
    let sat = if max_c > 1.0 { (max_c - min_c) / max_c } else { 0.0 };
    let tint_mix = (sat * 0.65).clamp(0.0, 0.60);
    let (ar, ag, ab) = (accent.r() as f32 / 255.0, accent.g() as f32 / 255.0, accent.b() as f32 / 255.0);

    let mut rgba = Vec::with_capacity(w * h * 4);
    for px in img.pixels() {
        let l = (0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32) / 255.0;
        let c_l = (l * l * (3.0 - 2.0 * l)).clamp(0.0, 1.0);
        rgba.push(((c_l * (1.0 - tint_mix) + c_l * (0.18 + 0.82 * ar) * tint_mix) * 255.0) as u8);
        rgba.push(((c_l * (1.0 - tint_mix) + c_l * (0.18 + 0.82 * ag) * tint_mix) * 255.0) as u8);
        rgba.push(((c_l * (1.0 - tint_mix) + c_l * (0.18 + 0.82 * ab) * tint_mix) * 255.0) as u8);
        rgba.push(px[3]);
    }
    let color_img = egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba);
    let tex = ctx.load_texture(key, color_img, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
}

fn draw_themed_banner_dim(ui: &mut egui::Ui, area: Rect, banner_path: Option<&Path>, _icons: &IconCache, accent: Color32) {
    let theme_bg = ui.visuals().panel_fill;
    let is_light = (theme_bg.r() as u16 + theme_bg.g() as u16 + theme_bg.b() as u16) > 380;
    let dim_base = if is_light {
        Color32::from_rgb(235, 239, 246)
    } else {
        Color32::from_rgb(theme_bg.r().max(13), theme_bg.g().max(16), theme_bg.b().max(24))
    };

    let banner_rect = area.shrink(6.0);
    let radius = CornerRadius::same(18);

    if let Some(path) = banner_path {
        if let Some(tex) = get_themed_panorama_tex(ui.ctx(), path, accent) {
            let ts = tex.resolution_vec2();
            let img_aspect = ts.x / ts.y.max(1.0);
            let box_aspect = banner_rect.width() / banner_rect.height().max(1.0);
            let uv = if img_aspect > box_aspect {
                let w = box_aspect / img_aspect;
                let pad = (1.0 - w) * 0.5;
                Rect::from_min_max(Pos2::new(pad, 0.0), Pos2::new(1.0 - pad, 1.0))
            } else {
                let h = img_aspect / box_aspect;
                let pad = (1.0 - h) * 0.5;
                Rect::from_min_max(Pos2::new(0.0, pad), Pos2::new(1.0, 1.0 - pad))
            };
            egui::Image::new(&tex)
                .uv(uv)
                .corner_radius(radius)
                .tint(Color32::from_rgba_unmultiplied(255, 255, 255, if is_light { 195 } else { 235 }))
                .paint_at(ui, banner_rect);
        }
    } else {
        ui.painter().rect_filled(banner_rect, radius, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 20));
    }

    let p = ui.painter();
    let base_alpha = if is_light { 45.0 } else { 52.0 };
    let max_alpha = 255.0_f32;

    let top_h = (banner_rect.height() * 0.14).clamp(36.0, 80.0);
    let bot_h = (banner_rect.height() * 0.85).clamp(340.0, 620.0);
    let side_w = (banner_rect.width() * 0.12).clamp(48.0, 120.0);

    // Непересекающиеся 2px-полосы без наложения на стыках -> абсолютно гладкий переход без полос
    let step_px = 2.0_f32;
    let rows = (banner_rect.height() / step_px).ceil() as usize;
    for r_idx in 0..rows {
        let y0 = banner_rect.top() + (r_idx as f32) * step_px;
        let y1 = (y0 + step_px).min(banner_rect.bottom());
        if y1 <= y0 { break; }
        let yc = (y0 + y1) * 0.5;

        let d_top = yc - banner_rect.top();
        let d_bot = banner_rect.bottom() - yc;

        let a_top = if d_top < top_h { (1.0 - d_top / top_h).powf(1.8) } else { 0.0 };
        let a_bot = if d_bot < bot_h { (1.0 - d_bot / bot_h).powf(1.65) } else { 0.0 };
        let v_factor = a_top.max(a_bot);
        let alpha = (base_alpha + (max_alpha - base_alpha) * v_factor).round() as u8;

        let strip = Rect::from_min_max(Pos2::new(banner_rect.left(), y0), Pos2::new(banner_rect.right(), y1));
        p.rect_filled(strip, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(dim_base.r(), dim_base.g(), dim_base.b(), alpha));
    }

    // Плавные 2px-полосы по левому и правому краям
    let side_cols = (side_w / step_px).ceil() as usize;
    for c_idx in 0..side_cols {
        let x_off = (c_idx as f32) * step_px;
        let t = 1.0 - ((x_off + step_px * 0.5) / side_w).clamp(0.0, 1.0);
        let alpha = (235.0 * t.powf(1.8)).round() as u8;
        if alpha == 0 { continue; }
        let col = Color32::from_rgba_unmultiplied(dim_base.r(), dim_base.g(), dim_base.b(), alpha);
        let left_s = Rect::from_min_max(Pos2::new(banner_rect.left() + x_off, banner_rect.top()), Pos2::new((banner_rect.left() + x_off + step_px).min(banner_rect.right()), banner_rect.bottom()));
        let right_s = Rect::from_min_max(Pos2::new((banner_rect.right() - x_off - step_px).max(banner_rect.left()), banner_rect.top()), Pos2::new(banner_rect.right() - x_off, banner_rect.bottom()));
        p.rect_filled(left_s, CornerRadius::ZERO, col);
        p.rect_filled(right_s, CornerRadius::ZERO, col);
    }

    // Аккуратное скругление внешнего контура под цвет фона (убирает острые углы стрипов)
    p.rect_stroke(
        banner_rect.expand(4.0),
        CornerRadius::same(22),
        Stroke::new(10.0, dim_base),
        StrokeKind::Inside,
    );
}

fn ios_glass_panel(ui: &mut egui::Ui, ac: Color32, add_contents: impl FnOnce(&mut egui::Ui)) {
    let skin = crate::ui_skins::UiSkin::from_ctx(ui.ctx());
    let (fill, stroke) = skin.card_fill_and_stroke(ac, false);
    let cr = CornerRadius::same(skin.card_radius());
    egui::Frame::NONE
        .fill(fill)
        .stroke(stroke)
        .corner_radius(cr)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let r = ui.max_rect().expand(14.0);
            skin.decorate_card(ui, r, ac);
            add_contents(ui);
        });
}

fn draw_quick_card_bg(ui: &mut egui::Ui, rect: Rect, hov_t: f32, ac: Color32) {
    let bg = if hov_t > 0.01 {
        crate::ui_style::themed_glass_fill(ac, 142, 0.11 + 0.07 * hov_t)
    } else {
        crate::ui_style::themed_glass_fill(ac, 102, 0.10)
    };
    let stroke_col = if hov_t > 0.05 {
        Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 190)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 30)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(13), bg);
    ui.painter().rect_stroke(rect, CornerRadius::same(13), Stroke::new(if hov_t > 0.2 { 1.4 } else { 1.0 }, stroke_col), StrokeKind::Inside);
}


fn spawn_fetch_wiki_promo_cards(out: Arc<Mutex<Vec<PathBuf>>>, proxy_url: String) {
    std::thread::spawn(move || {
        let cache_dir = crate::api::base_dir().join("cache").join("wiki_promo_cards");
        let _ = std::fs::create_dir_all(&cache_dir);
        let mut cached: Vec<PathBuf> = std::fs::read_dir(&cache_dir).into_iter().flatten().flatten()
            .map(|e| e.path()).filter(|p| p.is_file()).collect();
        cached.sort();
        if !cached.is_empty() {
            if let Ok(mut g) = out.lock() { *g = cached; }
        }

        let Ok(client) = crate::api::client(&proxy_url) else { return };
        let req_url = concat!(
            "https://", "minecraft", ".wiki/api.php",
            "?action=query&generator=categorymembers&gcmtitle=Category:World_promo_art",
            "&gcmtype=file&gcmlimit=18&prop=imageinfo&iiprop=url&format=json"
        );
        let Ok(resp) = client.get(req_url).header("User-Agent", "MadnessLauncher/2.2 (contact: local)").send() else { return };
        let Ok(val) = resp.json::<serde_json::Value>() else { return };

        let mut urls: Vec<String> = Vec::new();
        if let Some(pages) = val["query"]["pages"].as_object() {
            for page in pages.values() {
                if let Some(u) = page["imageinfo"][0]["url"].as_str() {
                    let low = u.to_lowercase();
                    if low.ends_with(".jpg") || low.ends_with(".jpeg") || low.ends_with(".png") {
                        urls.push(u.to_owned());
                    }
                }
            }
        }
        urls.sort();

        let mut fresh = Vec::new();
        for (idx, url) in urls.into_iter().take(9).enumerate() {
            let ext = url.split('?').next().unwrap_or(&url).rsplit('.').next().filter(|e| e.len() <= 4).unwrap_or("jpg");
            let dest = cache_dir.join(format!("promo_{:02}.{}", idx, ext));
            if !dest.exists() {
                if let Ok(r) = client.get(&url).header("User-Agent", "MadnessLauncher/2.2 (contact: local)").send() {
                    if let Ok(bytes) = r.bytes() {
                        if bytes.len() > 4096 { let _ = std::fs::write(&dest, &bytes); }
                    }
                }
            }
            if dest.is_file() { fresh.push(dest); }
        }
        if !fresh.is_empty() {
            if let Ok(mut g) = out.lock() { *g = fresh; }
        }
    });
}

pub fn render_panorama(
    ui: &mut egui::Ui,
    state: &mut PanoramaState,
    instances: &[Instance],
    selected_idx: usize,
    is_busy: bool,
    icons: &IconCache,
    vfx: &mut VfxEngine,
    proxy_url: &str,
) -> PanoramaAction {
    let mut action = PanoramaAction::None;
    let accent = vfx.accent();
    let green_play = accent;
    let dt = ui.input(|i| i.stable_dt).clamp(0.001, 0.05);
    let time = ui.input(|i| i.time) as f32;

    if instances.is_empty() {
        ui.centered_and_justified(|ui| {
            crate::ui_style::card(ui, accent, |ui| {
                ui.add_space(16.0);
                ui.heading("Добро пожаловать в Madness Launcher");
                ui.add_space(6.0);
                ui.label("Создайте свою первую сборку, чтобы открыть интерактивную панораму.");
                ui.add_space(12.0);
                if crate::ui_style::accent_btn(ui, "+ Создать сборку", accent).clicked() { action = PanoramaAction::CreateNew; }
                ui.add_space(16.0);
            });
        });
        return action;
    }

    let idx = selected_idx.min(instances.len() - 1);
    if state.last_idx != idx {
        if state.last_idx != usize::MAX { state.carousel_offset = if idx > state.last_idx { 120.0 } else { -120.0 }; }
        state.last_idx = idx;
    }
    state.carousel_offset *= (1.0 - dt * 11.0).max(0.0);
    let target_fade = if is_busy { 1.0 } else { 0.0 };
    state.launch_fade += (target_fade - state.launch_fade) * (dt * 7.0).min(1.0);
    if state.carousel_offset.abs() > 0.4 || (state.launch_fade - target_fade).abs() > 0.01 || is_busy { ui.ctx().request_repaint(); }

    let inst = &instances[idx];
    state.ensure_data(inst, proxy_url);
    let area = ui.available_rect_before_wrap();

    let want_slug = wiki_slug_for_version(&inst.mc_version).replace(':', "_");
    let banner_pick = state.mojang_banners.lock().ok().and_then(|g| g.get(&want_slug).cloned());
    if banner_pick.is_none() { ui.ctx().request_repaint_after(Duration::from_millis(250)); }
    draw_themed_banner_dim(ui, area, banner_pick.as_deref(), icons, accent);

    let float_w = (area.width() - 48.0).clamp(480.0, 740.0);
    let float_h = 104.0;
    let float_rect = Rect::from_center_size(Pos2::new(area.center().x + state.carousel_offset * 0.45, area.bottom() - float_h * 0.5 - 18.0), Vec2::new(float_w, float_h));
    let card_alpha = ((1.0 - state.launch_fade * 0.85) * 255.0) as u8;
    let card_w = (float_w * 0.33).clamp(150.0, 220.0);
    let card_h = (card_w * 0.56).clamp(84.0, 122.0);
    let fan_top_y = float_rect.top() - card_h - 26.0;

    for i in 0..3usize {
        let rel = i as f32 - 1.0;
        let arch_y = if i == 1 { -12.0 } else { 6.0 };
        let base_center = Pos2::new(float_rect.center().x + rel * (card_w * 0.86) + state.carousel_offset, float_rect.top() - card_h * 0.5 - 12.0 + arch_y);
        let hit_rect = Rect::from_center_size(base_center, Vec2::new(card_w, card_h));
        let resp = ui.interact(hit_rect, ui.scope_id().with(("pano_card", i)), Sense::click());
        let hov_t = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.14);
        let draw_rect = Rect::from_center_size(base_center + Vec2::new(0.0, -8.0 * hov_t), Vec2::new(card_w, card_h) * (1.0 + 0.06 * hov_t));
        vfx.snow.add_ledge(draw_rect);
        let p = ui.painter();
        let glass_a = ((card_alpha as f32) * 0.44) as u8;
        p.rect_filled(draw_rect, 13.0, crate::ui_style::themed_glass_fill(accent, glass_a, 0.10));
        if let Some(shot_path) = state.screenshots.get(i) {
            if let Some((src, _)) = icons.local_icon_and_color(ui.ctx(), shot_path) {
                egui::Image::new(src).corner_radius(11.0).tint(Color32::from_white_alpha(card_alpha)).paint_at(ui, draw_rect.shrink(2.0));
            }
        } else if let Some(promo_path) = state.promo_cards.lock().ok().and_then(|g| if g.is_empty() { None } else { Some(g[(i + state.last_idx.wrapping_add(0)) % g.len()].clone()) }) {
            if let Some((src, _)) = icons.local_icon_and_color(ui.ctx(), &promo_path) {
                egui::Image::new(src).corner_radius(11.0).tint(Color32::from_white_alpha(card_alpha)).paint_at(ui, draw_rect.shrink(2.0));
            }
            if resp.clicked() {
                if let Ok(mut g) = state.promo_cards.lock() { if g.len() > 1 { g.rotate_left(1); } }
            }
        } else {
            let titles = ["МИР СБОРКИ", "Шейдеры & VFX", "Скриншоты (F2)"];
            p.text(draw_rect.center() - Vec2::new(0.0, 8.0), egui::Align2::CENTER_CENTER, titles[i], FontId::proportional(12.0), Color32::from_rgba_unmultiplied(215, 225, 240, card_alpha));
            p.text(draw_rect.center() + Vec2::new(0.0, 10.0), egui::Align2::CENTER_CENTER, format!("MC {} • {}", inst.mc_version, inst.loader_name), FontId::monospace(10.0), Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), card_alpha));
        }
        let st_col = if hov_t > 0.05 { Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), card_alpha) } else { Color32::from_rgba_unmultiplied(255, 255, 255, ((card_alpha as f32) * 0.16) as u8) };
        p.rect_stroke(draw_rect, 13.0, Stroke::new(1.1 + hov_t * 0.6, st_col), StrokeKind::Inside);
    }
    let split_w = (area.width() - 48.0).clamp(520.0, 960.0);
    let split_h = (fan_top_y - area.top() - 24.0).clamp(130.0, 290.0);
    let split_rect = Rect::from_min_size(Pos2::new(area.center().x - split_w * 0.5, area.top() + 14.0), Vec2::new(split_w, split_h));
    let pings_snap = state.pings.lock().map(|g| g.clone()).unwrap_or_default();

    ui.scope_builder(egui::UiBuilder::new().max_rect(split_rect), |ui| {
        ui.columns(2, |cols| {
            ios_glass_panel(&mut cols[0], accent, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("🌐 Сервера").size(15.0).strong());
                    crate::ui_style::badge(ui, &format!("{}", state.servers.len()), accent);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::ui_style::glass_btn(ui, if state.adding_server { "✖" } else { "+ IP" }, accent, 54.0).clicked() { state.adding_server = !state.adding_server; }
                    });
                });
                if state.adding_server {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.add_sized([110.0, 26.0], egui::TextEdit::singleline(&mut state.new_srv_name).hint_text("Имя"));
                        ui.add_sized([145.0, 26.0], egui::TextEdit::singleline(&mut state.new_srv_ip).hint_text("ip:25565"));
                        if crate::ui_style::accent_btn(ui, "OK", accent).clicked() && !state.new_srv_ip.trim().is_empty() {
                            let ip = state.new_srv_ip.trim().to_owned();
                            let name = if state.new_srv_name.trim().is_empty() { ip.clone() } else { state.new_srv_name.trim().to_owned() };
                            state.servers.push(SavedServer { name, ip }); state.save_custom_servers(&inst.dir());
                            state.new_srv_name.clear(); state.new_srv_ip.clear(); state.adding_server = false;
                        }
                    });
                }
                ui.add_space(8.0);
                egui::ScrollArea::vertical().id_salt("play_servers_scroll").max_height((split_h - 62.0).max(60.0)).show(ui, |ui| {
                    if state.servers.is_empty() { ui.label(egui::RichText::new("Нет сохранённых серверов").small().weak()); }
                    for (si, srv) in state.servers.iter().enumerate() {
                        let (card_r, card_resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::hover());
                        let hov_t = ui.ctx().animate_bool_with_time(ui.scope_id().with(("srv_c", si)), card_resp.hovered(), 0.14);
                        draw_quick_card_bg(ui, card_r, hov_t, accent);
                        ui.scope_builder(egui::UiBuilder::new().max_rect(card_r.shrink2(Vec2::new(10.0, 7.0))), |ui| {
                            ui.horizontal_centered(|ui| {
                                let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
                                ui.painter().rect_filled(ic_r, 9.0, Color32::from_rgb(28, 35, 48));
                                let ch = srv.name.chars().next().unwrap_or('S').to_uppercase().to_string();
                                ui.painter().text(ic_r.center(), egui::Align2::CENTER_CENTER, ch, FontId::proportional(18.0), accent);
                                ui.add_space(8.0);
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(&srv.name).strong().size(13.5).color(Color32::WHITE));
                                    match pings_snap.get(&srv.ip) {
                                        Some(Ok(ms)) => ui.colored_label(green_play, egui::RichText::new(format!("Пинг: {}ms", ms)).small()),
                                        Some(Err(_)) => ui.colored_label(Color32::from_rgb(245, 95, 95), egui::RichText::new("Ошибка подключения").small()),
                                        None => ui.label(egui::RichText::new("Проверка пинга...").small().weak()),
                                    };
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.add_enabled_ui(!is_busy, |ui| crate::ui_style::accent_pill_btn(ui, "Играть", accent, Vec2::new(86.0, 30.0))).inner.clicked() { action = PanoramaAction::LaunchServer(srv.ip.clone()); }
                                });
                            });
                        });
                        ui.add_space(6.0);
                    }
                });
            });
            ios_glass_panel(&mut cols[1], accent, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Одиночные миры").size(15.0).strong());
                    crate::ui_style::badge(ui, &format!("{}", state.worlds.len()), accent);
                });
                ui.add_space(8.0);
                egui::ScrollArea::vertical().id_salt("play_worlds_scroll").max_height((split_h - 62.0).max(60.0)).show(ui, |ui| {
                    if state.worlds.is_empty() { ui.label(egui::RichText::new("В этой сборке пока нет миров (saves/)").small().weak()); }
                    for (wi, w) in state.worlds.iter().enumerate() {
                        let (card_r, card_resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::hover());
                        let hov_t = ui.ctx().animate_bool_with_time(ui.scope_id().with(("wld_c", wi)), card_resp.hovered(), 0.14);
                        draw_quick_card_bg(ui, card_r, hov_t, accent);
                        ui.scope_builder(egui::UiBuilder::new().max_rect(card_r.shrink2(Vec2::new(10.0, 7.0))), |ui| {
                            ui.horizontal_centered(|ui| {
                                let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
                                if let Some((src, _)) = icons.local_icon_and_color(ui.ctx(), &w.icon_path) {
                                    egui::Image::new(src).corner_radius(9.0).paint_at(ui, ic_r);
                                } else {
                                    ui.painter().rect_filled(ic_r, 9.0, Color32::from_rgb(28, 35, 48));
                                    let ch = w.folder_name.chars().next().unwrap_or('W').to_uppercase().to_string();
                                    ui.painter().text(ic_r.center(), egui::Align2::CENTER_CENTER, ch, FontId::proportional(18.0), accent);
                                }
                                ui.add_space(8.0);
                                ui.label(egui::RichText::new(&w.folder_name).strong().size(13.5).color(Color32::WHITE));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.add_enabled_ui(!is_busy, |ui| crate::ui_style::accent_pill_btn(ui, "Играть", accent, Vec2::new(86.0, 30.0))).inner.clicked() { action = PanoramaAction::LaunchServer(format!("world:{}", w.folder_name)); }
                                });
                            });
                        });
                        ui.add_space(6.0);
                    }
                });
            });
        });
    });
    vfx.snow.add_ledge(float_rect);
    let pulse = if is_busy { 0.5 + 0.5 * (time * 5.0).sin() } else { 0.0 };
    let p = ui.painter();
    if is_busy {
        p.rect_filled(float_rect.expand(4.0 + pulse * 4.0), 24.0, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), (26.0 + pulse * 42.0) as u8));
    }
    p.rect_filled(float_rect, 22.0, crate::ui_style::themed_glass_fill(accent, 146, 0.11));
    p.rect_stroke(float_rect, 22.0, Stroke::new(1.2, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 85)), StrokeKind::Inside);
    p.line_segment(
        [Pos2::new(float_rect.left() + 20.0, float_rect.top() + 1.0), Pos2::new(float_rect.right() - 20.0, float_rect.top() + 1.0)],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 58)),
    );

    let inner = float_rect.shrink2(Vec2::new(16.0, 12.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.horizontal_centered(|ui| {
            let icon_info = icons.local_icon_and_color(ui.ctx(), &inst.icon_path());
            let dom_col = icon_info.as_ref().and_then(|(_, c)| *c).or(Some(accent));
            let ch = inst.name.chars().next().unwrap_or('M').to_uppercase().to_string();
            crate::vfx::glowing_icon(ui, vfx, icon_info.map(|(s, _)| s), &ch, 58.0, dom_col);
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if instances.len() > 1 {
                        if crate::ui_style::glass_btn(ui, "◀", accent, 26.0).clicked() { action = PanoramaAction::PrevInstance; }
                        if crate::ui_style::glass_btn(ui, "▶", accent, 26.0).clicked() { action = PanoramaAction::NextInstance; }
                    }
                    ui.label(egui::RichText::new(&inst.name).size(17.5).strong().color(Color32::WHITE));
                });
                let mods_cnt = crate::mod_versions::load_manifest(&inst.dir()).len();
                ui.label(egui::RichText::new(format!("Minecraft {} • {} • Модов: {}", inst.mc_version, inst.loader_name, mods_cnt)).size(12.0).color(Color32::from_rgb(165, 180, 205)));
                ui.horizontal(|ui| {
                    if crate::ui_style::glass_btn(ui, "⚙ Настроить", accent, 94.0).clicked() { action = PanoramaAction::OpenEditor; }
                    if crate::ui_style::glass_btn(ui, "+ Новая", accent, 76.0).clicked() { action = PanoramaAction::CreateNew; }
                    let p_lbl = if inst.use_patched_core { "⚡ Патч: ВКЛ" } else { "📦 Патч: ВЫКЛ" };
                    if crate::ui_style::glass_btn(ui, p_lbl, accent, 108.0).clicked() { action = PanoramaAction::ToggleCorePatch; }
                    let j_lbl = if inst.enable_profiler { "🔬 JFR: ВКЛ" } else { "🔬 JFR: ВЫКЛ" };
                    if crate::ui_style::glass_btn(ui, j_lbl, accent, 96.0).clicked() { action = PanoramaAction::ToggleProfiler; }
                });
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let play_btn = egui::Button::new(egui::RichText::new(if is_busy { "ЗАПУСК..." } else { "▶  ИГРАТЬ" }).size(15.5).strong().color(Color32::from_rgb(10, 14, 20)))
                    .min_size(Vec2::new(146.0, 48.0)).corner_radius(CornerRadius::same(16)).fill(accent);
                if ui.add_enabled(!is_busy, play_btn).clicked() { action = PanoramaAction::Launch; }
            });
        });
    });

    action
}
