#![allow(deprecated)]
use crate::audio::{AudioEngine, SfxEvent};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaterMood { Normal, Happy, Sleepy, Judgy, Hissy, Dizzy }

pub struct TaterPet {
    pub pos: Pos2, pub vel: Vec2, pub dir: f32,
    pub roll_angle: f32, pub squash: f32, pub mood: TaterMood,
    pub mood_timer: f32, pub idle_timer: f32, pub ai_timer: f32,
    pub ai_state: u8, pub dragging: bool, pub hiss_timer: f32,
    pub initialized: bool, pub last_status: String,
    pub crumbs: Vec<(Pos2, Vec2, f32)>,
}

impl Default for TaterPet {
    fn default() -> Self {
        Self {
            pos: Pos2::new(420.0, 500.0), vel: Vec2::ZERO, dir: -1.0,
            roll_angle: 0.0, squash: 0.0, mood: TaterMood::Normal,
            mood_timer: 0.0, idle_timer: 0.0, ai_timer: 1.8,
            ai_state: 0, dragging: false, hiss_timer: 0.0,
            initialized: false, last_status: String::new(), crumbs: Vec::new(),
        }
    }
}

fn tater_rot(x: f32, y: f32, z: f32, dir: f32) -> (f32, f32, f32) {
    let yaw = 0.50 * dir;
    let (sy, cy) = yaw.sin_cos();
    let x1 = x * cy + z * sy;
    let z1 = -x * sy + z * cy;
    let pitch = 0.26_f32;
    let (sp, cp) = pitch.sin_cos();
    let y2 = y * cp - z1 * sp;
    let z2 = y * sp + z1 * cp;
    (x1, y2, z2)
}

fn tater_iso(o: Pos2, x: f32, y: f32, z: f32, dir: f32) -> Pos2 {
    let (rx, ry, _) = tater_rot(x, y, z, dir);
    o + Vec2::new(rx, -ry)
}

fn draw_tater_box(fg: &egui::Painter, o: Pos2, x0: f32, y0: f32, z0: f32, dx: f32, dy: f32, dz: f32, dir: f32, c_top: Color32, c_front: Color32, c_side: Color32) {
    let v = [
        tater_rot(x0,      y0,      z0,      dir),
        tater_rot(x0 + dx, y0,      z0,      dir),
        tater_rot(x0 + dx, y0,      z0 + dz, dir),
        tater_rot(x0,      y0,      z0 + dz, dir),
        tater_rot(x0,      y0 + dy, z0,      dir),
        tater_rot(x0 + dx, y0 + dy, z0,      dir),
        tater_rot(x0 + dx, y0 + dy, z0 + dz, dir),
        tater_rot(x0,      y0 + dy, z0 + dz, dir),
    ];
    let pt = |i: usize| o + Vec2::new(v[i].0, -v[i].1);
    let mut faces = [
        (0.0_f32, [4, 5, 6, 7], c_top),
        (0.0_f32, [0, 1, 2, 3], Color32::from_rgb(95, 68, 38)),
        (0.0_f32, [3, 2, 6, 7], c_front),
        (0.0_f32, [0, 1, 5, 4], c_side),
        (0.0_f32, [1, 2, 6, 5], c_side),
        (0.0_f32, [0, 3, 7, 4], c_side),
    ];
    for f in &mut faces {
        f.0 = (v[f.1[0]].2 + v[f.1[1]].2 + v[f.1[2]].2 + v[f.1[3]].2) * 0.25;
    }
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    let strk = Stroke::new(1.1, Color32::from_rgb(58, 42, 24));
    for (_, idx, col) in &faces[3..6] {
        fg.add(egui::Shape::convex_polygon(vec![pt(idx[0]), pt(idx[1]), pt(idx[2]), pt(idx[3])], *col, strk));
    }
}

impl TaterPet {
    pub fn on_status(&mut self, status: &str) {
        if status.is_empty() || status == self.last_status { return; }
        self.last_status = status.to_owned();
        self.idle_timer = 0.0;
        let low = status.to_ascii_lowercase();
        if low.contains("ошибк") || low.contains("краш") || low.contains("вылет") {
            self.mood = TaterMood::Judgy; self.mood_timer = 11.0;
        } else if low.contains("готов") || low.contains("успешн") || low.contains("скачан") {
            self.mood = TaterMood::Happy; self.mood_timer = 7.0; self.vel.y = -260.0;
        }
    }

    pub fn render(&mut self, ctx: &egui::Context, audio: &AudioEngine, ledges: &[Rect], creeper_pos: Pos2) {
        let (dt, scr, time) = (ctx.input(|i| i.stable_dt).clamp(0.001, 0.05), ctx.input(|i| i.viewport_rect()), ctx.input(|i| i.time) as f32);
        let floor_y = scr.max.y - 32.0;
        if !self.initialized && scr.width() > 300.0 { self.pos = Pos2::new(420.0, floor_y); self.initialized = true; }
        self.squash *= 0.84;
        if self.mood_timer > 0.0 { self.mood_timer -= dt; if self.mood_timer <= 0.0 && !self.dragging { self.mood = TaterMood::Normal; } }
        else if !self.dragging { self.idle_timer += dt; if self.idle_timer > 18.0 { self.mood = TaterMood::Sleepy; } }

        let hit = Rect::from_center_size(self.pos - Vec2::new(0.0, 34.0), Vec2::new(62.0, 72.0));
        let resp = egui::Area::new(egui::Id::new("tater_3d_area")).fixed_pos(hit.min).show(ctx, |ui| ui.allocate_exact_size(hit.size(), Sense::click_and_drag())).inner.1;

        if resp.dragged() {
            self.dragging = true; self.idle_timer = 0.0; self.mood = TaterMood::Hissy;
            self.pos += resp.drag_delta(); self.vel = resp.drag_delta() * 11.0; self.hiss_timer -= dt;
            if self.hiss_timer <= 0.0 { audio.play(SfxEvent::Click); self.hiss_timer = 0.25; }
            ctx.request_repaint();
        } else {
            if self.dragging { self.dragging = false; self.mood = TaterMood::Normal; }
            if resp.clicked() { self.idle_timer = 0.0; self.mood = TaterMood::Happy; self.mood_timer = 4.5; self.vel.y = -290.0; self.squash = -0.25; audio.play(SfxEvent::Notify); }
            let (prev_y, impact_vy) = (self.pos.y, self.vel.y);
            self.vel.y += 780.0 * dt; self.pos += self.vel * dt;
            if self.pos.x < 220.0 { self.pos.x = 220.0; self.dir = 1.0; }
            if self.pos.x > scr.max.x - 85.0 { self.pos.x = scr.max.x - 85.0; self.dir = -1.0; }

            let mut on_ground = false;
            if self.vel.y >= 0.0 {
                for l in ledges {
                    if l.width() >= 45.0 && self.pos.x >= l.left() + 8.0 && self.pos.x <= l.right() - 8.0 && prev_y <= l.top() + 8.0 && self.pos.y >= l.top() { self.pos.y = l.top(); on_ground = true; break; }
                }
            }
            if !on_ground && self.pos.y >= floor_y { self.pos.y = floor_y; on_ground = true; }

            if on_ground {
                if impact_vy > 460.0 {
                    self.vel.y = -impact_vy * 0.52; self.squash = 0.35; self.mood = TaterMood::Dizzy; self.mood_timer = 3.0; audio.play(SfxEvent::Click);
                    for k in 0..8 { let vx = (if k % 2 == 0 { 1.0 } else { -1.0 }) * (18.0 + (k * 11) as f32); self.crumbs.push((Pos2::new(self.pos.x, self.pos.y - 2.0), Vec2::new(vx, -24.0), 0.4)); }
                    on_ground = false;
                } else { if impact_vy > 140.0 { self.squash = 0.22; } self.vel.y = 0.0; }
            }

            if on_ground && self.mood != TaterMood::Sleepy {
                if self.pos.distance(creeper_pos) < 68.0 {
                    self.dir = if self.pos.x >= creeper_pos.x { 1.0 } else { -1.0 }; self.vel.y = -240.0; self.vel.x = self.dir * 95.0; self.mood = TaterMood::Hissy; self.mood_timer = 1.5;
                } else {
                    self.ai_timer -= dt;
                    let rnd = ((time * 83.1 + self.pos.x * 0.19).sin().abs() * 100.0) as u32;
                    if self.ai_timer <= 0.0 { self.ai_state = (rnd % 3) as u8; self.dir = if rnd % 2 == 0 { 1.0 } else { -1.0 }; self.ai_timer = 1.4 + (rnd % 16) as f32 * 0.1; if self.ai_state == 2 { self.vel.x = self.dir * 85.0; } }
                    match self.ai_state {
                        0 => { self.roll_angle *= 0.85; }
                        1 => { self.pos.x += self.dir * 22.0 * dt; self.roll_angle = (time * 8.0).sin() * 0.15; }
                        _ => { self.pos.x += self.dir * 52.0 * dt; self.roll_angle += self.dir * dt * 6.0; if (rnd % 7) == 0 { self.crumbs.push((Pos2::new(self.pos.x, self.pos.y - 2.0), Vec2::new(-self.dir * 16.0, -14.0), 0.3)); } }
                    }
                }
            }
            self.vel.x *= 0.88; ctx.request_repaint();
        }

        let fg = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("tater_3d_mesh")));
        self.crumbs.retain_mut(|(cp, cv, life)| { *life -= dt; *cp += *cv * dt; if *life > 0.0 { fg.rect_filled(Rect::from_center_size(*cp, Vec2::splat(3.0)), 0.5, Color32::from_rgba_unmultiplied(195, 155, 95, ((*life / 0.4) * 200.0) as u8)); true } else { false } });

        let shake = if self.dragging { (time * 50.0).sin() * 2.0 } else { 0.0 };
        let (o, d) = (Pos2::new(self.pos.x + shake, self.pos.y - 6.0), self.dir);
        let (c_top, c_front, c_side, c_spot) = (Color32::from_rgb(212, 174, 118), Color32::from_rgb(178, 138, 86), Color32::from_rgb(136, 102, 58), Color32::from_rgb(122, 88, 48));
        let (sleep_h, w_scale) = (if self.mood == TaterMood::Sleepy { 0.55 } else { 1.0 - self.squash }, 1.0 + self.squash * 0.35);
        let step = if self.ai_state == 1 { (time * 9.0).sin() * 3.0 } else { 0.0 };

        if self.mood != TaterMood::Sleepy {
            draw_tater_box(&fg, o, -10.0, -4.0 + step.max(0.0), -6.0, 8.0, 9.0, 9.0, d, c_front, c_side, c_side);
            draw_tater_box(&fg, o, 3.0, -4.0 + (-step).max(0.0), 2.0, 8.0, 9.0, 9.0, d, c_front, c_side, c_side);
        }
        let (bh, bw) = (38.0 * sleep_h, 26.0 * w_scale);
        draw_tater_box(&fg, o, -bw * 0.5, 4.0, -bw * 0.5, bw, bh, bw, d, c_top, c_front, c_side);

        let top_p = tater_iso(o, 0.0, 4.0 + bh, 0.0, d);
        let stem_top = top_p + Vec2::new((time * 2.6 + self.roll_angle).sin() * 4.5, -12.0);
        let leaf_col = Color32::from_rgb(84, 195, 68);
        fg.line_segment([top_p, stem_top], Stroke::new(2.6, leaf_col));
        fg.add(egui::Shape::convex_polygon(vec![stem_top, stem_top + Vec2::new(9.0 * d, -4.0), stem_top + Vec2::new(5.0 * d, 3.0)], leaf_col, Stroke::NONE));

        let fpt = |u: f32, v: f32| tater_iso(o, -bw * 0.5 + u * bw, 4.0 + (1.0 - v) * bh, bw * 0.5, d);
        let draw_fq = |u0: f32, v0: f32, u1: f32, v1: f32, col: Color32| { fg.add(egui::Shape::convex_polygon(vec![fpt(u0, v0), fpt(u1, v0), fpt(u1, v1), fpt(u0, v1)], col, Stroke::NONE)); };
        draw_fq(0.08, 0.12, 0.22, 0.24, c_spot); draw_fq(0.76, 0.68, 0.90, 0.82, c_spot);

        let black = Color32::from_rgb(28, 22, 18);
        match self.mood {
            TaterMood::Sleepy => { draw_fq(0.18, 0.44, 0.40, 0.50, black); draw_fq(0.60, 0.44, 0.82, 0.50, black); }
            TaterMood::Hissy => { draw_fq(0.18, 0.34, 0.40, 0.50, Color32::from_rgb(235, 50, 50)); draw_fq(0.60, 0.34, 0.82, 0.50, Color32::from_rgb(235, 50, 50)); }
            TaterMood::Judgy => { draw_fq(0.18, 0.38, 0.40, 0.48, black); draw_fq(0.60, 0.32, 0.82, 0.48, black); }
            TaterMood::Dizzy => { draw_fq(0.18, 0.32, 0.40, 0.50, Color32::WHITE); draw_fq(0.60, 0.32, 0.82, 0.50, Color32::WHITE); fg.circle_filled(stem_top + Vec2::new((time * 6.0).cos() * 14.0, -6.0), 2.5, Color32::from_rgb(255, 225, 65)); }
            _ => { let b = if self.mood == TaterMood::Happy { -0.04 } else { 0.0 }; draw_fq(0.18, 0.32 + b, 0.38, 0.50 + b, black); draw_fq(0.62, 0.32 + b, 0.82, 0.50 + b, black); if self.mood == TaterMood::Happy { draw_fq(0.22, 0.35 + b, 0.30, 0.42 + b, Color32::WHITE); draw_fq(0.66, 0.35 + b, 0.74, 0.42 + b, Color32::WHITE); } }
        }
        draw_fq(0.42, 0.58, 0.58, 0.66, black);
    }
}
