use eframe::egui::{self, Color32, Pos2, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CursorStyle { #[default] NeonArrow, DiamondSword, Crosshair, EnderOrb, CometTrail, Pickaxe }

impl CursorStyle {
    pub const ALL: [Self; 6] = [Self::NeonArrow, Self::DiamondSword, Self::Crosshair, Self::EnderOrb, Self::CometTrail, Self::Pickaxe];
    pub fn label(self) -> &'static str {
        match self {
            Self::NeonArrow => "⚡ Стрелка", Self::DiamondSword => "🗡 Меч", Self::Crosshair => "🎯 Прицел",
            Self::EnderOrb => "🔮 Сфера", Self::CometTrail => "☄️ Комета", Self::Pickaxe => "⛏ Кирка",
        }
    }
}

pub fn paint_cursor(ctx: &egui::Context, style: CursorStyle, ac: Color32, trail: &mut Vec<Pos2>) {
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else { return; };
    let down = ctx.input(|i| i.pointer.primary_down());
    let t = ctx.input(|i| i.time) as f32;
    ctx.set_cursor_icon(egui::CursorIcon::None);
    if style == CursorStyle::CometTrail {
        trail.push(pos); if trail.len() > 14 { trail.remove(0); } ctx.request_repaint();
    } else if !trail.is_empty() { trail.clear(); }

    let fg = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("m_cur")));
    match style {
        CursorStyle::NeonArrow => {
            let pts = vec![pos, pos + Vec2::new(0.0, 16.0), pos + Vec2::new(4.2, 12.2), pos + Vec2::new(7.4, 18.5), pos + Vec2::new(9.8, 17.3), pos + Vec2::new(6.6, 11.0), pos + Vec2::new(12.0, 11.0)];
            fg.add(egui::Shape::convex_polygon(pts, Color32::from_rgb(12, 16, 22), Stroke::new(1.5, ac)));
        }
        CursorStyle::DiamondSword => {
            let tilt: f32 = if down { -0.45 } else { 0.0 };
            let r = |x: f32, y: f32| { let (s, c) = tilt.sin_cos(); pos + Vec2::new(x * c - y * s, x * s + y * c) };
            fg.line_segment([r(0.0, 0.0), r(13.0, 13.0)], Stroke::new(3.2, ac));
            fg.line_segment([r(8.0, 14.0), r(14.0, 8.0)], Stroke::new(2.2, Color32::WHITE));
            fg.line_segment([r(12.0, 12.0), r(17.0, 17.0)], Stroke::new(2.5, Color32::from_rgb(160, 110, 60)));
        }
        CursorStyle::Crosshair => {
            let gap = if down { 3.0 } else { 6.0 };
            fg.circle_stroke(pos, gap + 4.0, Stroke::new(1.2, ac));
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                fg.line_segment([pos + Vec2::new(dx * gap, dy * gap), pos + Vec2::new(dx * (gap + 6.0), dy * (gap + 6.0))], Stroke::new(1.6, ac));
            }
        }
        CursorStyle::EnderOrb => {
            fg.circle_filled(pos, if down { 5.0 } else { 6.5 }, ac);
            let a = t * 4.0;
            fg.circle_filled(pos + Vec2::new(a.cos() * 11.0, a.sin() * 11.0), 2.2, Color32::WHITE);
        }
        CursorStyle::CometTrail => {
            for (idx, p) in trail.iter().enumerate() {
                let k = (idx + 1) as f32 / trail.len() as f32;
                fg.circle_filled(*p, 5.5 * k, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), (180.0 * k) as u8));
            }
            fg.circle_filled(pos, 5.0, Color32::WHITE);
        }
        CursorStyle::Pickaxe => {
            let swing: f32 = if down { -0.65 } else { 0.0 };
            let r = |x: f32, y: f32| { let (s, c) = swing.sin_cos(); pos + Vec2::new(x * c - y * s, x * s + y * c) };
            fg.line_segment([r(2.0, 2.0), r(16.0, 16.0)], Stroke::new(2.2, Color32::from_rgb(165, 115, 65)));
            fg.add(egui::Shape::line(vec![r(0.0, 10.0), r(2.0, 2.0), r(10.0, 0.0)], Stroke::new(3.0, ac)));
        }
    }
}
