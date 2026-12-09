use crate::audio::{AudioEngine, SfxEvent};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

pub struct VinylPlayerState {
    pub angle: f32,
    pub scratch_vel: f32,
    pub is_scratching: bool,
    pub arm_pos: f32,
}

impl Default for VinylPlayerState {
    fn default() -> Self { Self { angle: 0.0, scratch_vel: 0.0, is_scratching: false, arm_pos: 0.0 } }
}

fn track_seed(title: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in title.bytes() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
    h
}

impl VinylPlayerState {
    pub fn render(&mut self, ui: &mut egui::Ui, audio: &AudioEngine, ac: Color32) {
        let dt = ui.ctx().input(|i| i.stable_dt).clamp(0.001, 0.05);
        let (playing, muted, mut vm, mut vb, mut vs, tracks, idx) = {
            let s = audio.state.lock().unwrap_or_else(|e| e.into_inner());
            (s.is_playing, s.muted, s.volume, s.bass_boost, s.sfx_volume, s.playlist.clone(), s.current_idx)
        };
        let title = tracks.get(idx).map(|t| t.title.clone()).unwrap_or_else(|| "Нет треков".into());
        let seed = track_seed(&title);

        // Процедурные параметры пластинки под конкретный трек
        let hue_shift = ((seed & 0xFF) as f32 / 255.0) * 0.45;
        let label_col = Color32::from_rgb(
            ((ac.r() as f32 * (1.0 - hue_shift) + ((seed >> 8) & 0xFF) as f32 * hue_shift).clamp(40.0, 255.0)) as u8,
            ((ac.g() as f32 * (1.0 - hue_shift) + ((seed >> 16) & 0xFF) as f32 * hue_shift).clamp(40.0, 255.0)) as u8,
            ((ac.b() as f32 * (1.0 - hue_shift) + ((seed >> 24) & 0xFF) as f32 * hue_shift).clamp(40.0, 255.0)) as u8,
        );
        let vinyl_tint = if (seed >> 32) & 3 == 0 {
            Color32::from_rgb(16 + (label_col.r() / 16), 18 + (label_col.g() / 16), 24 + (label_col.b() / 16))
        } else {
            Color32::from_rgb(15, 17, 23)
        };

        let target_arm = if playing { 1.0 } else { 0.0 };
        self.arm_pos += (target_arm - self.arm_pos) * (dt * 8.5).min(1.0);
        if self.is_scratching {
            self.angle += self.scratch_vel;
            self.scratch_vel *= 0.85;
            ui.ctx().request_repaint();
        } else if playing {
            self.angle = (self.angle + dt * 2.4) % std::f32::consts::TAU;
            ui.ctx().request_repaint();
        }

        let (rect, resp) = ui.allocate_exact_size(egui::vec2(236.0, 148.0), Sense::click_and_drag());
        let p = ui.painter_at(rect);
        let center = Pos2::new(rect.left() + 86.0, rect.center().y + 2.0);
        let r = 64.0;

        if resp.dragged() {
            let dx = resp.drag_delta().x + resp.drag_delta().y * 0.5;
            self.is_scratching = true;
            self.scratch_vel = dx * 0.045;
            if playing { audio.set_speed((1.0 + dx * 0.06).clamp(0.25, 2.2)); }
        } else if self.is_scratching {
            self.is_scratching = false;
            if playing { audio.set_speed(1.0); }
        }

        // Тень, основа пластинки и внешний кант
        p.circle_filled(center + Vec2::new(2.0, 4.0), r + 2.0, Color32::from_black_alpha(125));
        p.circle_filled(center, r, vinyl_tint);
        p.circle_stroke(center, r, Stroke::new(1.5, Color32::from_rgb(48, 56, 72)));

        // Процедурные дорожки и глянцевые разделители треков
        let groove_count = 6 + ((seed >> 40) % 4) as usize;
        for g in 0..groove_count {
            let t_g = (g as f32 + 0.5) / groove_count as f32;
            let gr = 26.0 + t_g * 35.0;
            let is_gap = ((seed >> (g * 3)) & 3) == 0;
            let alpha = if is_gap { 42 } else { 16 };
            let width = if is_gap { 1.4 } else { 0.7 };
            p.circle_stroke(center, gr, Stroke::new(width, Color32::from_rgba_unmultiplied(255, 255, 255, alpha)));
        }

        // Вращающийся двойной блик
        let phase = ((seed >> 48) & 0xFF) as f32 * 0.02;
        let (s1, c1) = (self.angle + phase).sin_cos();
        let (s2, c2) = (self.angle + phase + 0.45).sin_cos();
        p.line_segment([center + Vec2::new(c1 * 25.0, s1 * 25.0), center + Vec2::new(c1 * 61.0, s1 * 61.0)], Stroke::new(3.2, Color32::from_rgba_unmultiplied(255, 255, 255, 26)));
        p.line_segment([center - Vec2::new(c2 * 25.0, s2 * 25.0), center - Vec2::new(c2 * 61.0, s2 * 61.0)], Stroke::new(2.2, Color32::from_rgba_unmultiplied(label_col.r(), label_col.g(), label_col.b(), 40)));

        // Уникальное центральное яблоко (этикетка трека)
        p.circle_filled(center, 22.0, label_col);
        p.circle_stroke(center, 18.0, Stroke::new(1.0, Color32::from_rgba_unmultiplied(12, 16, 20, 90)));
        let ch = title.chars().next().unwrap_or('M').to_uppercase().to_string();
        let rot_pos = center + Vec2::new(c1 * 4.0, s1 * 4.0);
        p.text(rot_pos, egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional(15.0), Color32::from_rgb(12, 16, 20));
        p.circle_filled(center, 3.8, Color32::from_rgb(15, 17, 23));

        // Тонарм (палочка) — точка крепления у края диска, игла точно ложится на дорожку!
        let pivot = Pos2::new(rect.right() - 48.0, rect.top() + 18.0);
        let arm_rect = Rect::from_min_max(Pos2::new(rect.right() - 82.0, rect.top()), rect.max);
        let arm_resp = ui.interact(arm_rect, ui.scope_id().with("vinyl_arm"), Sense::click());
        if arm_resp.clicked() { audio.toggle_play_pause(); audio.play(SfxEvent::Click); }

        let rest_pos = Pos2::new(center.x + r + 10.0, center.y + 34.0);
        let play_pos = Pos2::new(center.x + r - 14.0, center.y + 18.0);
        let tip = rest_pos.lerp(play_pos, self.arm_pos);
        let elbow = pivot.lerp(tip, 0.72) + Vec2::new(5.0, 2.0);

        p.circle_filled(pivot, 9.0, Color32::from_rgb(36, 43, 56));
        p.circle_stroke(pivot, 9.0, Stroke::new(1.5, label_col));
        p.line_segment([pivot, elbow], Stroke::new(3.0, Color32::from_rgb(205, 215, 230)));
        p.line_segment([elbow, tip], Stroke::new(2.4, Color32::from_rgb(230, 238, 250)));
        p.circle_filled(tip, 3.8, if playing { label_col } else { Color32::GRAY });
        arm_resp.on_hover_text("Тонарм: нажмите для Play / Pause");
        resp.on_hover_text("Винил: потяните мышкой для скрэтча!");

        ui.add_space(4.0);
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new(&title).size(13.5).strong().color(Color32::WHITE));
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(28.0);
            if ui.add(egui::Button::new(egui::RichText::new("⏮").size(16.0)).frame(false)).clicked() { audio.prev_track(); }
            ui.add_space(10.0);
            let (play_r, play_resp) = ui.allocate_exact_size(egui::vec2(42.0, 42.0), Sense::click());
            if play_resp.clicked() { audio.toggle_play_pause(); audio.play(SfxEvent::Click); }
            let btn_col = if play_resp.hovered() { Color32::from_rgb(255, 225, 65) } else { label_col };
            ui.painter().circle_filled(play_r.center(), 21.0, btn_col);
            ui.painter().text(play_r.center(), egui::Align2::CENTER_CENTER, if playing { "⏸" } else { "▶" }, egui::FontId::proportional(17.0), Color32::from_rgb(12, 16, 20));
            ui.add_space(10.0);
            if ui.add(egui::Button::new(egui::RichText::new("⏭").size(16.0)).frame(false)).clicked() { audio.next_track(); }
            ui.add_space(8.0);
            if ui.add(egui::Button::new(egui::RichText::new(if muted { "🔇" } else { "🔊" }).size(14.0)).frame(false)).clicked() { audio.toggle_mute(); }
        });
        ui.separator();
        if ui.add(egui::Slider::new(&mut vm, 0.0..=1.0).text("🎵 Master")).changed() { audio.set_volume(vm); }
        if ui.add(egui::Slider::new(&mut vb, 0.0..=1.0).text("🔊 Bass")).changed() { audio.set_bass(vb); }
        if ui.add(egui::Slider::new(&mut vs, 0.0..=1.0).text("🖱 SFX")).changed() { if let Ok(mut s) = audio.state.lock() { s.sfx_volume = vs; } }
    }
}
