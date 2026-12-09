use crate::audio::{AudioEngine, SfxEvent};
use crate::vfx::Particle;
use eframe::egui::{self, Color32, Pos2, Rect, Vec2};

pub struct Icicle { pub x: f32, pub max_len: f32, pub cur_len: f32, pub regrow: f32 }
pub struct Shard { pub x: f32, pub y: f32, pub len: f32, pub vy: f32, pub vx: f32 }
#[derive(Default)]
pub struct IcicleEngine { pub items: Vec<Icicle>, pub falling: Vec<Shard> }

fn draw_pixel_dripstone(p: &egui::Painter, cx: f32, top_y: f32, len: f32, ac: Color32) {
    if len < 4.0 { return; }
    let steps = (len / 4.0).ceil() as usize;
    let body = Color32::from_rgba_unmultiplied(150, 215, 245, 195);
    let highlight = Color32::from_rgba_unmultiplied(225, 248, 255, 220);
    let edge = Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 140);
    for s in 0..steps {
        let t = s as f32 / steps as f32;
        let w = (12.0 * (1.0 - t * 0.85)).max(3.0);
        let y0 = top_y + s as f32 * 4.0;
        let h = (len - s as f32 * 4.0).min(4.0);
        let r = Rect::from_min_size(Pos2::new(cx - w * 0.5, y0), Vec2::new(w, h));
        p.rect_filled(r, 0.0, body);
        p.rect_filled(Rect::from_min_size(r.min, Vec2::new((w * 0.32).max(1.5), h)), 0.0, highlight);
        if s == steps - 1 { p.rect_filled(r, 0.0, edge); }
    }
}

impl IcicleEngine {
    pub fn update_and_paint(&mut self, ctx: &egui::Context, ac: Color32, parts: &mut Vec<Particle>, audio: &AudioEngine) {
        let (dt, scr) = (ctx.input(|i| i.stable_dt).clamp(0.001, 0.05), ctx.input(|i| i.viewport_rect()));
        if self.items.is_empty() && scr.width() > 240.0 {
            let (mut x, mut i) = (205.0, 0usize);
            while x < scr.width() - 45.0 {
                let len = 20.0 + ((i * 17) % 28) as f32;
                self.items.push(Icicle { x, max_len: len, cur_len: len, regrow: 0.0 });
                x += 48.0 + ((i * 29) % 44) as f32; i += 1;
            }
        }
        let click = ctx.input(|i| if i.pointer.primary_clicked() { i.pointer.interact_pos() } else { None });
        let (top_y, floor_y) = (32.0, scr.max.y - 30.0);
        for (i, ic) in self.items.iter_mut().enumerate() {
            if ic.cur_len < ic.max_len {
                if ic.regrow > 0.0 { ic.regrow -= dt; } else { ic.cur_len = (ic.cur_len + dt * 5.0).min(ic.max_len); }
            }
            if ic.cur_len >= 10.0 && click.map(|p| Rect::from_min_max(Pos2::new(ic.x - 9.0, top_y), Pos2::new(ic.x + 9.0, top_y + ic.cur_len + 6.0)).contains(p)).unwrap_or(false) {
                let piece = (i % 2 == 1) && ic.cur_len > 22.0;
                let dlen = if piece { ic.cur_len * 0.5 } else { ic.cur_len };
                let dy = if piece { top_y + (ic.cur_len - dlen) } else { top_y };
                ic.cur_len = if piece { ic.cur_len - dlen } else { 0.0 }; ic.regrow = 5.0;
                self.falling.push(Shard { x: ic.x, y: dy, len: dlen, vy: 50.0, vx: if i % 2 == 0 { 8.0 } else { -8.0 } });
                audio.play(SfxEvent::IceCrack);
            }
        }
        let mut splashes = Vec::new();
        self.falling.retain_mut(|f| { f.vy += 920.0 * dt; f.y += f.vy * dt; f.x += f.vx * dt; if f.y + f.len >= floor_y { splashes.push(Pos2::new(f.x, floor_y)); false } else { true } });
        for sp in splashes {
            audio.play(SfxEvent::IceShatter);
            for k in 0..14 {
                let ang = -std::f32::consts::PI * (0.1 + 0.8 * (k as f32 / 13.0));
                parts.push(Particle { pos: sp, vel: Vec2::new(ang.cos() * 135.0, ang.sin() * 135.0), color: Color32::from_rgba_unmultiplied(185, 240, 255, 240), size: 2.8, life: 0.45, max_life: 0.65 });
            }
        }
        if !self.falling.is_empty() || self.items.iter().any(|ic| ic.cur_len < ic.max_len) { ctx.request_repaint(); }
        let fg = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("dripstone")));
        for ic in &self.items { draw_pixel_dripstone(&fg, ic.x, top_y, ic.cur_len, ac); }
        for f in &self.falling { draw_pixel_dripstone(&fg, f.x, f.y, f.len, ac); }
    }
}
