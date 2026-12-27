use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Theme, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum UiSkin {
    #[default]
    Modern,
    MythicCards,
    LushCave,
    PixelPaintings,
    Celestials,
    MangaAction,
    Retro,
    Glassmorphism,
    Minimalism,
}

impl UiSkin {
    pub const ALL: [Self; 9] = [
        Self::Modern, Self::MythicCards, Self::LushCave, Self::PixelPaintings, Self::Celestials,
        Self::MangaAction, Self::Retro, Self::Glassmorphism, Self::Minimalism,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Modern => "✨ Модерн",
            Self::MythicCards => "🃏 Мифические карты",
            Self::LushCave => "🌿 Картина грота",
            Self::PixelPaintings => "🌻 Картины Minecraft",
            Self::Celestials => "🌌 Celestials",
            Self::MangaAction => "⚡ Манга Экшен",
            Self::Retro => "👾 Ретро Пиксель",
            Self::Glassmorphism => "🪟 Глассморфизм",
            Self::Minimalism => "◻ Минимализм",
        }
    }

    pub fn card_radius(self) -> u8 {
        match self {
            Self::Modern => 12, Self::MythicCards => 14, Self::LushCave => 4, Self::PixelPaintings => 3, Self::Celestials => 18,
            Self::MangaAction => 2, Self::Retro => 0, Self::Glassmorphism => 18, Self::Minimalism => 4,
        }
    }

    pub fn btn_radius(self) -> u8 {
        match self {
            Self::Modern => 8, Self::MythicCards => 9, Self::LushCave => 3, Self::PixelPaintings => 2, Self::Celestials => 14,
            Self::MangaAction => 2, Self::Retro => 0, Self::Glassmorphism => 14, Self::Minimalism => 4,
        }
    }

    pub fn card_fill_and_stroke(self, ac: Color32, is_sub: bool) -> (Color32, Stroke) {
        match self {
            Self::Modern => (
                crate::ui_style::themed_glass_fill(ac, if is_sub { 108 } else { 138 }, if is_sub { 0.10 } else { 0.08 }),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), if is_sub { 55 } else { 80 })),
            ),
            Self::MythicCards => (
                crate::ui_style::themed_glass_fill(ac, if is_sub { 165 } else { 195 }, 0.14),
                Stroke::new(2.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 220)),
            ),
            Self::LushCave => {
                let fill = Color32::from_rgba_unmultiplied((20.0 + ac.r() as f32 * 0.05) as u8, (34.0 + ac.g() as f32 * 0.07) as u8, (22.0 + ac.b() as f32 * 0.05) as u8, if is_sub { 150 } else { 182 });
                let wood = if is_sub { Color32::from_rgb(92, 62, 34) } else { Color32::from_rgb(112, 74, 40) };
                (fill, Stroke::new(if is_sub { 2.0 } else { 3.5 }, wood))
            }
            Self::PixelPaintings => {
                let fill = Color32::from_rgba_unmultiplied((34.0 + ac.r() as f32 * 0.07) as u8, (28.0 + ac.g() as f32 * 0.06) as u8, (20.0 + ac.b() as f32 * 0.04) as u8, if is_sub { 155 } else { 185 });
                let oak = if is_sub { Color32::from_rgb(122, 84, 44) } else { Color32::from_rgb(154, 108, 56) };
                (fill, Stroke::new(if is_sub { 2.2 } else { 3.8 }, oak))
            }
            Self::Celestials => (
                Color32::from_rgba_unmultiplied((26.0 + ac.r() as f32 * 0.10) as u8, (24.0 + ac.g() as f32 * 0.08) as u8, (58.0 + ac.b() as f32 * 0.14) as u8, if is_sub { 118 } else { 148 }),
                Stroke::new(1.4, Color32::from_rgba_unmultiplied(195, 175, 255, 145)),
            ),
            Self::MangaAction => (crate::ui_style::themed_glass_fill(ac, if is_sub { 165 } else { 195 }, 0.09), Stroke::new(2.2, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 230))),
            Self::Retro => (crate::ui_style::themed_glass_fill(ac, if is_sub { 185 } else { 215 }, 0.07), Stroke::new(2.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 190))),
            Self::Glassmorphism => (crate::ui_style::themed_glass_fill(ac, if is_sub { 68 } else { 90 }, 0.12), Stroke::new(1.2, Color32::from_rgba_unmultiplied(255, 255, 255, 72))),
            Self::Minimalism => (crate::ui_style::themed_glass_fill(ac, if is_sub { 110 } else { 140 }, 0.05), Stroke::NONE),
        }
    }

    pub fn paint_atmosphere(self, painter: &egui::Painter, rect: Rect, time: f32, ac: Color32) {
        match self {
            Self::Modern | Self::Minimalism => {}
            Self::PixelPaintings => {
                painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(45, 36, 18, 32));
                painter.rect_stroke(rect, 0.0, Stroke::new(7.0, Color32::from_rgb(108, 72, 36)), egui::StrokeKind::Inside);
                let gold = Color32::from_rgba_unmultiplied(248, 202, 48, 175);
                let leaf = Color32::from_rgba_unmultiplied(78, 146, 54, 155);
                for i in 0..18 {
                    let fi = i as f32;
                    let x = (fi * 167.0 + time * 10.0) % rect.width().max(1.0);
                    let y = (fi * 93.0 + (time * 1.6 + fi).sin() * 18.0) % rect.height().max(1.0);
                    painter.rect_filled(Rect::from_min_size(Pos2::new(x, y), Vec2::splat(6.0)), 0.0, if i % 3 == 0 { leaf } else { gold });
                }
            }
            Self::MythicCards => {
                painter.rect_stroke(rect.shrink(4.0), 12.0, Stroke::new(2.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 110)), egui::StrokeKind::Inside);
                for i in 0..14 {
                    let fi = i as f32;
                    let cx = (fi * 193.0) % rect.width().max(1.0);
                    let cy = (fi * 127.0 + time * 14.0) % rect.height().max(1.0);
                    let r = 8.0 + (i % 3) as f32 * 4.0;
                    let col = Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 36);
                    let pts = vec![Pos2::new(cx, cy - r), Pos2::new(cx + r * 0.7, cy), Pos2::new(cx, cy + r), Pos2::new(cx - r * 0.7, cy)];
                    painter.add(egui::Shape::convex_polygon(pts, Color32::TRANSPARENT, Stroke::new(1.2, col)));
                }
            }
            Self::LushCave => {
                painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(18, 44, 24, 42));
                painter.rect_stroke(rect, 0.0, Stroke::new(6.0, Color32::from_rgb(76, 48, 24)), egui::StrokeKind::Inside);
                let moss = Color32::from_rgba_unmultiplied(88, 156, 70, 165);
                let blossom = Color32::from_rgba_unmultiplied(245, 152, 186, 215);
                let cols = (rect.width() / 42.0) as usize;
                for i in 0..=cols {
                    let x = (i as f32) * 42.0 + 10.0;
                    let len = 18.0 + ((i * 31) % 30) as f32 + (time * 1.3 + i as f32).sin() * 3.0;
                    painter.rect_filled(Rect::from_min_size(Pos2::new(x, 6.0), Vec2::new(5.0, len)), 0.0, moss);
                    if i % 2 == 0 { painter.rect_filled(Rect::from_min_size(Pos2::new(x - 3.0, 6.0 + len), Vec2::splat(7.0)), 1.0, blossom); }
                }
            }
            Self::Celestials => {
                painter.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width(), rect.height() * 0.35)), 0.0, Color32::from_rgba_unmultiplied(255, 155, 195, 22));
                for i in 0..34 {
                    let fi = i as f32;
                    let sx = (fi * 211.7) % rect.width().max(1.0);
                    let sy = (fi * 137.3) % rect.height().max(1.0);
                    let pulse = 0.35 + 0.65 * (time * (1.4 + (i % 4) as f32 * 0.5) + fi).sin().abs();
                    let a = (205.0 * pulse) as u8;
                    let col = if i % 3 == 0 { Color32::from_rgba_unmultiplied(255, 210, 150, a) } else { Color32::from_rgba_unmultiplied(220, 205, 255, a) };
                    let sz = if i % 4 == 0 { 7.0 } else { 4.0 };
                    let c = Pos2::new(sx, sy);
                    painter.line_segment([c - Vec2::new(sz, 0.0), c + Vec2::new(sz, 0.0)], Stroke::new(1.3, col));
                    painter.line_segment([c - Vec2::new(0.0, sz), c + Vec2::new(0.0, sz)], Stroke::new(1.3, col));
                }
            }
            Self::MangaAction => {
                let line_col = Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 52);
                for i in 0..18 {
                    let fi = i as f32;
                    let x0 = rect.right() - fi * 34.0;
                    painter.line_segment([Pos2::new(x0, 0.0), Pos2::new(x0 + 160.0, 160.0)], Stroke::new(1.8, line_col));
                    let x1 = fi * 34.0;
                    painter.line_segment([Pos2::new(x1, rect.bottom()), Pos2::new(x1 - 160.0, rect.bottom() - 160.0)], Stroke::new(1.8, line_col));
                }
                painter.rect_stroke(rect.shrink(2.0), 0.0, Stroke::new(2.5, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 145)), egui::StrokeKind::Inside);
            }
            Self::Retro => {
                let g = Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 16);
                let mut x = 0.0; while x < rect.width() { painter.line_segment([Pos2::new(x, 0.0), Pos2::new(x, rect.height())], Stroke::new(1.0, g)); x += 16.0; }
                let mut y = 0.0; while y < rect.height() { painter.line_segment([Pos2::new(0.0, y), Pos2::new(rect.width(), y)], Stroke::new(1.0, g)); y += 16.0; }
                painter.rect_stroke(rect.shrink(3.0), 0.0, Stroke::new(2.5, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 120)), egui::StrokeKind::Inside);
            }
            Self::Glassmorphism => {
                painter.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width(), 110.0)), 0.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 22));
            }
        }
    }

    pub fn decorate_card(self, ui: &mut egui::Ui, rect: Rect, ac: Color32) {
        let p = ui.painter();
        match self {
            Self::Modern | Self::Glassmorphism => {
                let pad = self.card_radius() as f32;
                p.line_segment([Pos2::new(rect.left() + pad, rect.top() + 1.0), Pos2::new(rect.right() - pad, rect.top() + 1.0)], Stroke::new(1.1, Color32::from_rgba_unmultiplied(255, 255, 255, if self == Self::Glassmorphism { 75 } else { 36 })));
            }
            Self::MythicCards => {
                let claw = Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 235);
                p.rect_stroke(rect.shrink(3.0), 11.0, Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 90)), egui::StrokeKind::Inside);
                for (pt, sx, sy) in [(rect.left_top(), 1.0, 1.0), (rect.right_top(), -1.0, 1.0), (rect.left_bottom(), 1.0, -1.0), (rect.right_bottom(), -1.0, -1.0)] {
                    p.add(egui::Shape::convex_polygon(vec![pt, pt + Vec2::new(16.0 * sx, 0.0), pt + Vec2::new(6.0 * sx, 6.0 * sy), pt + Vec2::new(0.0, 16.0 * sy)], claw, Stroke::NONE));
                }
                if rect.width() > 140.0 {
                    let c = Pos2::new(rect.center().x, rect.top() + 2.0);
                    p.add(egui::Shape::convex_polygon(vec![c - Vec2::new(0.0, 4.0), c + Vec2::new(6.0, 0.0), c + Vec2::new(0.0, 4.0), c - Vec2::new(6.0, 0.0)], claw, Stroke::new(1.0, Color32::WHITE)));
                }
            }
            Self::LushCave => {
                p.rect_stroke(rect.shrink(3.5), 2.0, Stroke::new(1.0, Color32::from_rgb(148, 104, 58)), egui::StrokeKind::Inside);
                let (moss, blossom) = (Color32::from_rgb(94, 162, 74), Color32::from_rgb(246, 152, 186));
                p.rect_filled(Rect::from_min_size(rect.min + Vec2::new(4.0, 4.0), Vec2::new(14.0, 5.0)), 0.0, moss);
                p.rect_filled(Rect::from_min_size(rect.min + Vec2::new(4.0, 4.0), Vec2::new(5.0, 14.0)), 0.0, moss);
                p.rect_filled(Rect::from_min_size(rect.min + Vec2::new(7.0, 7.0), Vec2::splat(5.0)), 0.0, blossom);
                p.rect_filled(Rect::from_min_size(Pos2::new(rect.right() - 18.0, rect.bottom() - 9.0), Vec2::new(14.0, 5.0)), 0.0, moss);
                p.rect_filled(Rect::from_min_size(Pos2::new(rect.right() - 12.0, rect.bottom() - 12.0), Vec2::splat(5.0)), 0.0, blossom);
            }
            Self::Celestials => {
                p.rect_stroke(rect.shrink(2.0), 16.0, Stroke::new(1.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 95)), egui::StrokeKind::Inside);
                let star = Color32::from_rgba_unmultiplied(245, 225, 255, 220);
                let c1 = Pos2::new(rect.right() - 15.0, rect.top() + 13.0);
                p.line_segment([c1 - Vec2::new(6.0, 0.0), c1 + Vec2::new(6.0, 0.0)], Stroke::new(1.3, star));
                p.line_segment([c1 - Vec2::new(0.0, 6.0), c1 + Vec2::new(0.0, 6.0)], Stroke::new(1.3, star));
                p.circle_filled(Pos2::new(rect.right() - 25.0, rect.top() + 18.0), 1.5, ac);
            }
            Self::MangaAction => {
                let slash = Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 175);
                for k in 0..4 { let off = (k as f32) * 6.0; p.line_segment([Pos2::new(rect.right() - 22.0 - off, rect.top() + 2.0), Pos2::new(rect.right() - 8.0 - off, rect.top() + 16.0)], Stroke::new(1.5, slash)); }
            }
            Self::Retro => {
                let c = Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 220);
                for pt in [rect.min, Pos2::new(rect.right() - 5.0, rect.top()), Pos2::new(rect.left(), rect.bottom() - 5.0), Pos2::new(rect.right() - 5.0, rect.bottom() - 5.0)] {
                    p.rect_filled(Rect::from_min_size(pt, Vec2::splat(5.0)), 0.0, c);
                }
            }
            Self::Minimalism => {}
            Self::PixelPaintings => {
                p.rect_stroke(rect.shrink(3.5), 1.0, Stroke::new(1.2, Color32::from_rgb(205, 155, 82)), egui::StrokeKind::Inside);
                let gold = Color32::from_rgb(248, 204, 46);
                let brown = Color32::from_rgb(112, 68, 28);
                p.rect_filled(Rect::from_min_size(rect.min + Vec2::splat(4.0), Vec2::splat(8.0)), 0.0, gold);
                p.rect_filled(Rect::from_min_size(rect.min + Vec2::splat(6.0), Vec2::splat(4.0)), 0.0, brown);
            }
        }
    }

    pub fn store_in_ctx(self, ctx: &egui::Context) { ctx.data_mut(|d| d.insert_temp(egui::Id::unique("madness_active_ui_skin"), self)); }
    pub fn from_ctx(ctx: &egui::Context) -> Self { ctx.data(|d| d.get_temp::<Self>(egui::Id::unique("madness_active_ui_skin"))).unwrap_or_default() }

    pub fn apply(self, ctx: &egui::Context, ac: Color32) {
        self.store_in_ctx(ctx);
        let mut style = (*ctx.style_of(Theme::Dark)).clone();
        let br = CornerRadius::same(self.btn_radius());
        style.visuals.widgets.inactive.corner_radius = br;
        style.visuals.widgets.hovered.corner_radius = br;
        style.visuals.widgets.active.corner_radius = br;
        style.visuals.window_corner_radius = CornerRadius::same(self.card_radius());
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.4, ac);
        style.visuals.selection.bg_fill = ac;
        style.visuals.selection.stroke.color = Color32::from_rgb(12, 16, 20);
        let (panel_fill, stroke) = self.card_fill_and_stroke(ac, false);
        style.visuals.panel_fill = Color32::from_rgba_unmultiplied(panel_fill.r(), panel_fill.g(), panel_fill.b(), 234);
        style.visuals.window_fill = Color32::from_rgba_unmultiplied(panel_fill.r(), panel_fill.g(), panel_fill.b(), 242);
        style.visuals.widgets.inactive.bg_fill = crate::ui_style::themed_glass_fill(ac, 168, 0.12);
        style.visuals.widgets.hovered.bg_fill = crate::ui_style::themed_glass_fill(ac, 208, 0.17);
        style.visuals.widgets.inactive.bg_stroke = stroke;
        ctx.set_style_of(Theme::Dark, style);
    }
}
