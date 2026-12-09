use crate::audio::{AudioEngine, SfxEvent};
use eframe::egui::{self, Color32, ColorImage, Key, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions, Vec2};
use std::path::Path;

pub struct MascotPet {
    pub pos: Pos2, pub vel: Vec2, pub dir: f32, pub walk_phase: f32,
    pub happiness: f32, pub dragging: bool, pub hiss_timer: f32,
    pub fuse_flash: f32, pub initialized: bool, pub fed_count: u32,
}

impl Default for MascotPet {
    fn default() -> Self {
        Self { pos: Pos2::new(280.0, 500.0), vel: Vec2::ZERO, dir: 1.0, walk_phase: 0.0, happiness: 0.85, dragging: false, hiss_timer: 0.0, fuse_flash: 0.0, initialized: false, fed_count: 0 }
    }
}

impl MascotPet {
    pub fn on_game_launched(&mut self) { self.happiness = (self.happiness + 0.35).min(1.0); self.vel.y = -320.0; }

    pub fn render(&mut self, ctx: &egui::Context, audio: &AudioEngine, ledges: &[Rect]) {
        let (dt, scr) = (ctx.input(|i| i.stable_dt).clamp(0.001, 0.05), ctx.input(|i| i.viewport_rect()));
        let floor_y = scr.max.y - 32.0;
        if !self.initialized && scr.width() > 300.0 { self.pos = Pos2::new(280.0, floor_y); self.initialized = true; }
        self.happiness = (self.happiness - dt * 0.0012).max(0.2);

        let hit = Rect::from_center_size(self.pos - Vec2::new(0.0, 48.0), Vec2::new(72.0, 96.0));
        let resp = egui::Area::new(egui::Id::unique("creeper_2x")).fixed_pos(hit.min).show(ctx, |ui| ui.allocate_exact_size(hit.size(), Sense::click_and_drag())).inner.1;

        if resp.dragged() {
            self.dragging = true; self.pos += resp.drag_delta(); self.vel = resp.drag_delta() * 14.0;
            self.fuse_flash = (self.fuse_flash + dt * 14.0).sin().abs(); self.hiss_timer -= dt;
            if self.hiss_timer <= 0.0 { audio.play(SfxEvent::CreeperHiss); self.hiss_timer = 0.32; }
            ctx.request_repaint();
        } else {
            if self.dragging { self.dragging = false; self.fuse_flash = 0.0; }
            if resp.clicked() { self.happiness = (self.happiness + 0.25).min(1.0); self.vel.y = -300.0; self.fed_count += 1; audio.play(SfxEvent::CreeperHiss); }
            let prev_y = self.pos.y; self.vel.y += 780.0 * dt; self.pos += self.vel * dt;
            if self.pos.x < 215.0 { self.pos.x = 215.0; self.dir = 1.0; }
            if self.pos.x > scr.max.x - 85.0 { self.pos.x = scr.max.x - 85.0; self.dir = -1.0; }

            let mut on_ground = false;
            if self.vel.y >= 0.0 {
                for l in ledges {
                    if l.width() >= 45.0 && self.pos.x >= l.left() + 8.0 && self.pos.x <= l.right() - 8.0 && prev_y <= l.top() + 6.0 && self.pos.y >= l.top() {
                        self.pos.y = l.top(); self.vel.y = 0.0; on_ground = true; break;
                    }
                }
            }
            if !on_ground && self.pos.y >= floor_y { self.pos.y = floor_y; self.vel.y = 0.0; on_ground = true; }
            if on_ground {
                let spd = if self.happiness > 0.65 { 38.0 } else { 15.0 };
                self.pos.x += self.dir * spd * dt; self.walk_phase += dt * spd * 0.25;
                if self.happiness > 0.65 && ((ctx.input(|i| i.time) * 1.3).sin() > 0.994) { self.vel.y = -290.0; }
            }
            ctx.request_repaint();
        }

        let fg = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("creeper_draw")));
        let c_main = if self.dragging { Color32::from_rgb((56.0 + 199.0 * self.fuse_flash) as u8, (181.0 + 74.0 * self.fuse_flash) as u8, (73.0 + 182.0 * self.fuse_flash) as u8) } else { Color32::from_rgb(56, 181, 73) };
        let (c_dark, c_light, outline) = (Color32::from_rgb(38, 138, 52), Color32::from_rgb(86, 212, 102), Stroke::new(1.6, Color32::from_rgb(14, 22, 16)));
        let (cx, by, swing) = (self.pos.x, self.pos.y, self.walk_phase.sin() * 7.5);

        for (lx, sw, col) in [(cx - 16.0 + swing, -swing * 0.3, c_dark), (cx + 3.0 - swing, swing * 0.3, c_dark), (cx - 12.0 - swing, swing * 0.3, c_main), (cx + 6.0 + swing, -swing * 0.3, c_main)] {
            let lr = Rect::from_min_size(Pos2::new(lx, by - 18.0 + sw.min(0.0)), Vec2::new(12.0, 18.0));
            fg.rect_filled(lr, 2.0, col); fg.rect_stroke(lr, 2.0, outline, egui::StrokeKind::Inside);
        }
        let body_r = Rect::from_min_size(Pos2::new(cx - 14.0, by - 56.0), Vec2::new(28.0, 40.0));
        fg.rect_filled(body_r, 3.0, c_main); fg.rect_filled(Rect::from_min_size(body_r.min + Vec2::new(4.0, 6.0), Vec2::new(8.0, 10.0)), 0.0, c_light); fg.rect_stroke(body_r, 3.0, outline, egui::StrokeKind::Inside);

        let head_r = Rect::from_min_size(Pos2::new(cx - 21.0 + self.dir * 4.5, by - 94.0), Vec2::new(42.0, 40.0));
        fg.rect_filled(head_r, 4.0, c_main); fg.rect_filled(Rect::from_min_size(head_r.min + Vec2::new(4.0, 4.0), Vec2::new(10.0, 8.0)), 0.0, c_light); fg.rect_stroke(head_r, 4.0, outline, egui::StrokeKind::Inside);

        let (is_sad, is_happy) = (self.happiness <= 0.45 && !self.dragging, self.happiness > 0.7 && !self.dragging);
        let eye_bounce = if is_happy { (self.walk_phase * 2.0).sin().abs() * -3.0 } else if is_sad { 3.0 } else { 0.0 };
        let (face_x, eye_y, black, eye_h) = (head_r.left() + if self.dir > 0.0 { 9.0 } else { 4.0 }, head_r.top() + 9.0 + eye_bounce, Color32::from_rgb(14, 18, 15), if self.dragging || is_sad { 6.0 } else { 9.0 });
        fg.rect_filled(Rect::from_min_size(Pos2::new(face_x, eye_y), Vec2::new(9.0, eye_h)), 0.0, black);
        fg.rect_filled(Rect::from_min_size(Pos2::new(face_x + 19.0, eye_y), Vec2::new(9.0, eye_h)), 0.0, black);
        if is_happy { fg.rect_filled(Rect::from_min_size(Pos2::new(face_x + 2.0, eye_y + 2.0), Vec2::new(3.0, 3.0)), 0.0, Color32::WHITE); fg.rect_filled(Rect::from_min_size(Pos2::new(face_x + 21.0, eye_y + 2.0), Vec2::new(3.0, 3.0)), 0.0, Color32::WHITE); }

        let mouth_y = head_r.top() + 20.0;
        fg.rect_filled(Rect::from_min_size(Pos2::new(face_x + 8.0, mouth_y), Vec2::new(12.0, 7.0)), 0.0, black);
        fg.rect_filled(Rect::from_min_size(Pos2::new(face_x + 4.0, mouth_y + 5.0), Vec2::new(5.0, 10.0)), 0.0, black);
        fg.rect_filled(Rect::from_min_size(Pos2::new(face_x + 19.0, mouth_y + 5.0), Vec2::new(5.0, 10.0)), 0.0, black);

        if self.dragging { fg.text(Pos2::new(cx, head_r.top() - 10.0), egui::Align2::CENTER_BOTTOM, "💢 С-с-с! Отпусти!", egui::FontId::proportional(13.0), Color32::from_rgb(255, 95, 95)); }
        else if is_sad { fg.text(Pos2::new(cx, head_r.top() - 8.0), egui::Align2::CENTER_BOTTOM, "😢 Хочу в катку...", egui::FontId::proportional(11.5), Color32::from_rgb(150, 210, 255)); }
        else if resp.hovered() { fg.text(Pos2::new(cx, head_r.top() - 8.0), egui::Align2::CENTER_BOTTOM, "💚 Кликни покормить!", egui::FontId::proportional(11.5), Color32::from_rgb(120, 255, 140)); }
    }
}

#[derive(Default)]
pub struct KonamiDetector { seq: Vec<Key>, pub god_mode: bool }
impl KonamiDetector {
    pub fn check(&mut self, ctx: &egui::Context) -> bool {
        let code = [Key::ArrowUp, Key::ArrowUp, Key::ArrowDown, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::ArrowLeft, Key::ArrowRight, Key::B, Key::A];
        ctx.input(|i| { for ev in &i.events { if let egui::Event::Key { key, pressed: true, .. } = ev { self.seq.push(*key); if self.seq.len() > 10 { self.seq.remove(0); } if self.seq == code { self.god_mode = !self.god_mode; self.seq.clear(); } } } });
        self.god_mode
    }
}

#[derive(Default)]
pub struct ParallaxWallpaper { pub tex: Option<TextureHandle>, pub loaded_path: String }
impl ParallaxWallpaper {
    pub fn load_if_needed(&mut self, ctx: &egui::Context, path_str: &str) {
        let t = path_str.trim().trim_matches('"');
        if t.is_empty() { self.tex = None; self.loaded_path.clear(); return; }
        if self.loaded_path == t && self.tex.is_some() { return; }
        self.loaded_path = t.to_owned();
        if let Ok(img) = image::open(Path::new(t)) {
            let r = img.resize(1920, 1080, image::imageops::FilterType::Triangle).to_rgba8();
            self.tex = Some(ctx.load_texture("custom_bg_wallpaper", ColorImage::from_rgba_unmultiplied([r.width() as usize, r.height() as usize], r.as_raw()), TextureOptions::LINEAR));
        }
    }
    pub fn paint(&self, ctx: &egui::Context, mouse_offset: Vec2) {
        let Some(ref tex) = self.tex else { return; };
        let scr = ctx.input(|i| i.viewport_rect());
        let bg = ctx.layer_painter(egui::LayerId::background());
        let shift = mouse_offset * 1.8;
        bg.image(tex.id(), Rect::from_min_max(scr.min - Vec2::splat(18.0) + shift, scr.max + Vec2::splat(18.0) + shift), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::from_rgba_unmultiplied(255, 255, 255, 115));
    }
}
