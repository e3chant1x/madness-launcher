use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use std::time::Instant;

pub struct BootSplash {
    pub started_at: Option<Instant>,
    pub frame_count: u32,
    pub done: bool,
}

impl Default for BootSplash {
    fn default() -> Self {
        Self {
            started_at: None,
            frame_count: 0,
            done: crate::ui_style::prefers_reduced_motion(),
        }
    }
}

fn paint_orb(p: &egui::Painter, center: Pos2, radius: f32, col: Color32, alpha: u8) {
    let mut mesh = egui::Mesh::default();
    let segs = 36u32;
    mesh.colored_vertex(center, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha));
    for i in 0..=segs {
        let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
        mesh.colored_vertex(center + Vec2::new(a.cos() * radius, a.sin() * radius), Color32::TRANSPARENT);
        if i > 0 { mesh.add_triangle(0, i, i + 1); }
    }
    p.add(egui::Shape::mesh(mesh));
}

fn ease_out_cubic(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

impl BootSplash {
    pub fn render(&mut self, ctx: &egui::Context, accent: Color32, secondary: Color32) {
        if self.done { return; }
        self.frame_count += 1;
        // Начинаем отсчёт со 2-го кадра, когда окно уже появилось в композиторе Wayland
        let elapsed = if self.frame_count <= 1 {
            0.0
        } else {
            let t0 = *self.started_at.get_or_insert_with(Instant::now);
            t0.elapsed().as_secs_f32()
        };

        // 2.0с основная анимация + 0.65с плавное растворение в интерфейс = 2.65с
        let fade_out = if elapsed > 2.0 {
            1.0 - ((elapsed - 2.0) / 0.65).clamp(0.0, 1.0)
        } else {
            1.0
        };

        if fade_out <= 0.001 {
            self.done = true;
            return;
        }
        ctx.request_repaint();

        let scr = ctx.input(|i| i.viewport_rect());
        let a_mul = |base_a: u8| -> u8 { (base_a as f32 * fade_out) as u8 };

        egui::Area::new(egui::Id::unique("madness_boot_splash"))
            .order(egui::Order::Tooltip)
            .fixed_pos(scr.min)
            .show(ctx, |ui| {
                let p = ui.painter();
                p.rect_filled(scr, 0.0, Color32::from_rgba_unmultiplied(5, 7, 11, a_mul(255)));

                let orbs = [
                    (0.26 + 0.09 * (elapsed * 1.3).sin(), 0.34 + 0.08 * (elapsed * 1.0).cos(), 290.0, accent, a_mul(68)),
                    (0.74 + 0.09 * (elapsed * 1.1 + 1.5).cos(), 0.66 + 0.08 * (elapsed * 1.4).sin(), 320.0, secondary, a_mul(62)),
                    (0.52 + 0.07 * (elapsed * 1.6 + 2.4).sin(), 0.24 + 0.06 * (elapsed * 1.2).cos(), 230.0, accent, a_mul(46)),
                ];
                for (fx, fy, rad, col, al) in orbs {
                    paint_orb(p, Pos2::new(scr.width() * fx, scr.height() * fy), rad, col, al);
                }

                let grid_col = Color32::from_rgba_unmultiplied(255, 255, 255, a_mul(8));
                let mut gx = scr.left();
                while gx < scr.right() {
                    p.line_segment([Pos2::new(gx, scr.top()), Pos2::new(gx, scr.bottom())], Stroke::new(1.0, grid_col));
                    gx += 44.0;
                }
                let mut gy = scr.top();
                while gy < scr.bottom() {
                    p.line_segment([Pos2::new(scr.left(), gy), Pos2::new(scr.right(), gy)], Stroke::new(1.0, grid_col));
                    gy += 44.0;
                }

                // Стеклянная карточка монограммы M (96x96)
                let mono_t = ease_out_cubic((elapsed - 0.15) / 0.75);
                let scale = 0.82 + 0.18 * mono_t;
                let center = scr.center() - Vec2::new(0.0, 26.0);
                let box_rect = Rect::from_center_size(center, Vec2::splat(96.0 * scale));
                let r = CornerRadius::same((22.0 * scale) as u8);

                paint_orb(p, center, 105.0 * scale, accent, a_mul((55.0 * mono_t) as u8));

                p.rect_filled(box_rect, r, Color32::from_rgba_unmultiplied(255, 255, 255, a_mul((22.0 * mono_t) as u8)));
                p.rect_stroke(box_rect, r, Stroke::new(1.1, Color32::from_rgba_unmultiplied(255, 255, 255, a_mul((58.0 * mono_t) as u8))), StrokeKind::Inside);
                p.line_segment(
                    [box_rect.left_top() + Vec2::new(14.0, 1.0), box_rect.right_top() + Vec2::new(-14.0, 1.0)],
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, a_mul((90.0 * mono_t) as u8))),
                );

                let m_col = Color32::from_rgba_unmultiplied(238, 245, 255, a_mul((255.0 * mono_t) as u8));
                let m_glow = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), a_mul((105.0 * mono_t) as u8));
                let s = 20.0 * scale;
                let pts = [
                    center + Vec2::new(-s, s),
                    center + Vec2::new(-s, -s),
                    center + Vec2::new(0.0, 2.0 * scale),
                    center + Vec2::new(s, -s),
                    center + Vec2::new(s, s),
                ];
                for w in 0..4 {
                    p.line_segment([pts[w], pts[w + 1]], Stroke::new(6.5 * scale, m_glow));
                    p.line_segment([pts[w], pts[w + 1]], Stroke::new(3.2 * scale, m_col));
                }

                let title_t = ease_out_cubic((elapsed - 0.50) / 0.65);
                let title_col = Color32::from_rgba_unmultiplied(235, 242, 252, a_mul((220.0 * title_t) as u8));
                p.text(
                    center + Vec2::new(0.0, 72.0),
                    egui::Align2::CENTER_CENTER,
                    "M A D N E S S   L A U N C H E R",
                    FontId::monospace(12.5),
                    title_col,
                );

                let bar_t = ease_out_cubic((elapsed - 0.65) / 0.35);
                let fill_p = ease_out_cubic((elapsed - 0.70) / 1.25);
                let bar_w = 190.0;
                let bar_rect = Rect::from_center_size(center + Vec2::new(0.0, 98.0), Vec2::new(bar_w, 3.0));
                p.rect_filled(bar_rect, CornerRadius::same(2), Color32::from_rgba_unmultiplied(255, 255, 255, a_mul((26.0 * bar_t) as u8)));
                if fill_p > 0.005 {
                    let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(bar_w * fill_p, 3.0));
                    p.rect_filled(fill_rect, CornerRadius::same(2), Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), a_mul(240)));
                }
            });
    }
}
