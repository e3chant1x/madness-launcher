use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};
use std::sync::LazyLock;

#[derive(Clone, Debug)]
pub struct MonoTheme {
    pub tag: &'static str,
    pub primary: (u8, u8, u8),
    pub secondary: (u8, u8, u8),
}

#[derive(Clone, Debug)]
pub struct MultiPalette {
    pub name: &'static str,
    pub colors: [Color32; 5],
}

pub const MONO_18: [MonoTheme; 18] = [
    MonoTheme { tag: "EMERALD", primary: (27, 217, 106), secondary: (16, 145, 78) },
    MonoTheme { tag: "SAPPHIRE", primary: (59, 130, 246), secondary: (37, 99, 235) },
    MonoTheme { tag: "CYAN", primary: (34, 211, 238), secondary: (14, 155, 185) },
    MonoTheme { tag: "MYTHIC", primary: (168, 85, 247), secondary: (126, 34, 206) },
    MonoTheme { tag: "LEGENDARY", primary: (244, 63, 94), secondary: (190, 18, 60) },
    MonoTheme { tag: "AMBER", primary: (245, 158, 11), secondary: (180, 83, 9) },
    MonoTheme { tag: "COSMETIC", primary: (244, 114, 182), secondary: (190, 24, 93) },
    MonoTheme { tag: "MATRIX", primary: (0, 255, 65), secondary: (0, 140, 38) },
    MonoTheme { tag: "ARCTIC", primary: (140, 225, 255), secondary: (56, 189, 248) },
    MonoTheme { tag: "ROYAL", primary: (251, 191, 36), secondary: (180, 120, 15) },
    MonoTheme { tag: "TOXIC", primary: (163, 230, 53), secondary: (77, 124, 15) },
    MonoTheme { tag: "CRIMSON", primary: (220, 38, 38), secondary: (127, 29, 29) },
    MonoTheme { tag: "INDIGO", primary: (99, 102, 241), secondary: (55, 48, 163) },
    MonoTheme { tag: "MINT", primary: (45, 212, 191), secondary: (15, 118, 110) },
    MonoTheme { tag: "CORAL", primary: (251, 113, 133), secondary: (159, 18, 57) },
    MonoTheme { tag: "SOLAR", primary: (250, 204, 21), secondary: (161, 98, 7) },
    MonoTheme { tag: "PLASMA", primary: (217, 70, 239), secondary: (134, 25, 143) },
    MonoTheme { tag: "SILVER", primary: (186, 198, 214), secondary: (100, 116, 139) },
];

pub static MULTI_18: LazyLock<Vec<MultiPalette>> = LazyLock::new(|| {
    vec![
        MultiPalette { name: "MAGMA", colors: [Color32::from_rgb(24, 10, 26), Color32::from_rgb(56, 20, 44), Color32::from_rgb(138, 42, 54), Color32::from_rgb(232, 114, 46), Color32::from_rgb(255, 218, 92)] },
        MultiPalette { name: "MUSHROOM", colors: [Color32::from_rgb(18, 16, 42), Color32::from_rgb(32, 34, 78), Color32::from_rgb(54, 72, 134), Color32::from_rgb(86, 168, 224), Color32::from_rgb(162, 236, 255)] },
        MultiPalette { name: "MOSS", colors: [Color32::from_rgb(14, 24, 34), Color32::from_rgb(22, 46, 54), Color32::from_rgb(38, 86, 72), Color32::from_rgb(76, 158, 84), Color32::from_rgb(164, 228, 96)] },
        MultiPalette { name: "MANGROVE", colors: [Color32::from_rgb(16, 14, 38), Color32::from_rgb(34, 28, 72), Color32::from_rgb(68, 56, 118), Color32::from_rgb(122, 134, 178), Color32::from_rgb(218, 228, 206)] },
        MultiPalette { name: "MOONLIGHT", colors: [Color32::from_rgb(16, 14, 30), Color32::from_rgb(34, 30, 56), Color32::from_rgb(66, 58, 94), Color32::from_rgb(146, 128, 164), Color32::from_rgb(242, 232, 212)] },
        MultiPalette { name: "DEEP SPACE", colors: [Color32::from_rgb(13, 6, 48), Color32::from_rgb(24, 49, 79), Color32::from_rgb(48, 96, 118), Color32::from_rgb(139, 190, 178), Color32::from_rgb(202, 172, 75)] },
        MultiPalette { name: "MALACHITE", colors: [Color32::from_rgb(20, 32, 32), Color32::from_rgb(53, 76, 74), Color32::from_rgb(57, 136, 127), Color32::from_rgb(79, 229, 102), Color32::from_rgb(174, 245, 229)] },
        MultiPalette { name: "HYPER VELVET", colors: [Color32::from_rgb(10, 8, 16), Color32::from_rgb(45, 22, 54), Color32::from_rgb(91, 42, 98), Color32::from_rgb(191, 64, 250), Color32::from_rgb(227, 217, 252)] },
        MultiPalette { name: "GOLDEN SAND", colors: [Color32::from_rgb(12, 18, 16), Color32::from_rgb(34, 21, 60), Color32::from_rgb(14, 80, 71), Color32::from_rgb(215, 46, 46), Color32::from_rgb(227, 212, 115)] },
        MultiPalette { name: "NETHER LAVA", colors: [Color32::from_rgb(22, 10, 28), Color32::from_rgb(64, 22, 58), Color32::from_rgb(136, 44, 92), Color32::from_rgb(235, 92, 42), Color32::from_rgb(255, 198, 68)] },
        MultiPalette { name: "SCULK DEPTH", colors: [Color32::from_rgb(8, 16, 24), Color32::from_rgb(14, 34, 48), Color32::from_rgb(18, 68, 86), Color32::from_rgb(24, 154, 172), Color32::from_rgb(112, 248, 236)] },
        MultiPalette { name: "CHERRY GROVE", colors: [Color32::from_rgb(28, 16, 26), Color32::from_rgb(56, 30, 48), Color32::from_rgb(112, 56, 86), Color32::from_rgb(218, 124, 166), Color32::from_rgb(255, 206, 228)] },
        MultiPalette { name: "END VOID", colors: [Color32::from_rgb(12, 10, 22), Color32::from_rgb(28, 22, 48), Color32::from_rgb(58, 44, 96), Color32::from_rgb(154, 118, 212), Color32::from_rgb(236, 226, 174)] },
        MultiPalette { name: "ICE SPIKES", colors: [Color32::from_rgb(10, 20, 34), Color32::from_rgb(20, 42, 68), Color32::from_rgb(42, 86, 132), Color32::from_rgb(104, 178, 232), Color32::from_rgb(210, 244, 255)] },
        MultiPalette { name: "MESA CANYON", colors: [Color32::from_rgb(26, 14, 12), Color32::from_rgb(58, 28, 22), Color32::from_rgb(128, 58, 36), Color32::from_rgb(208, 118, 58), Color32::from_rgb(248, 196, 112)] },
        MultiPalette { name: "AURORA NIGHT", colors: [Color32::from_rgb(10, 18, 26), Color32::from_rgb(18, 38, 46), Color32::from_rgb(28, 84, 78), Color32::from_rgb(52, 212, 146), Color32::from_rgb(174, 132, 255)] },
        MultiPalette { name: "CYBER GRID", colors: [Color32::from_rgb(12, 10, 24), Color32::from_rgb(26, 20, 52), Color32::from_rgb(58, 34, 108), Color32::from_rgb(255, 42, 148), Color32::from_rgb(34, 236, 255)] },
        MultiPalette { name: "SUNSET BAY", colors: [Color32::from_rgb(22, 12, 32), Color32::from_rgb(52, 24, 58), Color32::from_rgb(118, 46, 78), Color32::from_rgb(238, 108, 76), Color32::from_rgb(255, 212, 128)] },
    ]
});

fn draw_mono_card(ui: &mut egui::Ui, mt: &MonoTheme, is_sel: bool) -> bool {
    let (r, g, b) = mt.primary;
    let c_main = Color32::from_rgb(r, g, b);
    let w = (ui.available_width() - 4.0).max(120.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(6), Color32::from_rgba_unmultiplied(r, g, b, if is_sel { 52 } else { 18 }));
    p.rect_stroke(rect, CornerRadius::same(6), Stroke::new(if is_sel { 2.0 } else { 1.0 }, c_main), egui::StrokeKind::Inside);
    for cp in [rect.left_top() + Vec2::splat(3.0), rect.right_top() + Vec2::new(-3.0, 3.0), rect.left_bottom() + Vec2::new(3.0, -3.0), rect.right_bottom() - Vec2::splat(3.0)] {
        p.circle_filled(cp, 1.3, Color32::WHITE);
    }
    let tag_r = Rect::from_min_size(rect.min + Vec2::new(6.0, 7.0), Vec2::new(76.0, 20.0));
    p.rect_filled(tag_r, CornerRadius::same(4), Color32::from_rgb(14, 18, 26));
    p.rect_stroke(tag_r, CornerRadius::same(4), Stroke::new(1.0, c_main), egui::StrokeKind::Inside);
    p.text(tag_r.center(), egui::Align2::CENTER_CENTER, mt.tag, egui::FontId::monospace(8.5), Color32::WHITE);
    let bar_r = Rect::from_min_max(Pos2::new(tag_r.right() + 6.0, rect.top() + 12.0), Pos2::new(rect.right() - 8.0, rect.bottom() - 12.0));
    p.rect_filled(bar_r, CornerRadius::same(3), c_main);
    resp.clicked()
}

pub fn render_mono_block(ui: &mut egui::Ui, vfx: &mut crate::vfx::VfxEngine) {
    ui.heading("🏷 Монохромные темы (18 стилей + Свой цвет)");
    ui.add_space(6.0);
    ui.columns(3, |cols| {
        for i in 0..9 {
            let sel = vfx.theme_mode == 0 && vfx.mono_theme_idx == i;
            if draw_mono_card(&mut cols[0], &MONO_18[i], sel) { vfx.theme_mode = 0; vfx.mono_theme_idx = i; }
            cols[0].add_space(3.0);
        }
        for i in 9..18 {
            let sel = vfx.theme_mode == 0 && vfx.mono_theme_idx == i;
            if draw_mono_card(&mut cols[1], &MONO_18[i], sel) { vfx.theme_mode = 0; vfx.mono_theme_idx = i; }
            cols[1].add_space(3.0);
        }
        // 3-й столбец: Пользовательская монохромная тема с цветовым кругом-превью
        let is_custom = vfx.theme_mode == 2;
        egui::Frame::NONE.fill(crate::ui_style::themed_glass_fill(vfx.accent(), 132, 0.09))
            .stroke(Stroke::new(if is_custom { 2.0 } else { 1.0 }, if is_custom { vfx.custom_mono_color } else { Color32::from_rgb(55, 65, 85) }))
            .corner_radius(CornerRadius::same(10)).inner_margin(10).show(&mut cols[2], |ui| {
                ui.vertical_centered(|ui| {
                    ui.strong("🎯 Свой моно-цвет");
                    ui.add_space(8.0);
                    let (cr, _) = ui.allocate_exact_size(Vec2::splat(78.0), Sense::hover());
                    let c = vfx.custom_mono_color;
                    ui.painter().circle_filled(cr.center(), 36.0, Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 45));
                    ui.painter().circle_filled(cr.center(), 26.0, c);
                    ui.painter().circle_stroke(cr.center(), 28.0, Stroke::new(2.0, Color32::WHITE));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label("Цвет:");
                        if ui.color_edit_button_srgba(&mut vfx.custom_mono_color).changed() { vfx.theme_mode = 2; }
                        ui.monospace(format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b()));
                    });
                    ui.add_space(8.0);
                    if ui.add(egui::Button::new(egui::RichText::new("✨ Применить").strong().color(Color32::from_rgb(12, 16, 20))).fill(c)).clicked() {
                        vfx.theme_mode = 2;
                    }
                });
            });
    });
}

fn draw_multi_card(ui: &mut egui::Ui, idx: usize, pal: &MultiPalette, is_sel: bool) -> bool {
    let w = (ui.available_width() - 4.0).max(140.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(6), Color32::from_rgba_unmultiplied(18, 16, 30, 235));
    p.rect_stroke(rect, CornerRadius::same(6), Stroke::new(if is_sel { 2.0 } else { 1.0 }, if is_sel { pal.colors[4] } else { pal.colors[2] }), egui::StrokeKind::Inside);

    let art_r = Rect::from_min_size(rect.min + Vec2::new(5.0, 4.0), Vec2::new(44.0, 26.0));
    p.rect_filled(art_r, 2.0, pal.colors[0]);
    for ci in 0..4 {
        let hf = 0.28 + (((idx * 7 + ci * 13) % 5) as f32 * 0.11);
        let hill = Rect::from_min_max(Pos2::new(art_r.left() + ci as f32 * 11.0, art_r.bottom() - art_r.height() * hf), Pos2::new(art_r.left() + (ci + 1) as f32 * 11.0, art_r.bottom()));
        p.rect_filled(hill, 0.0, pal.colors[1 + (ci % 3)]);
    }
    p.circle_filled(Pos2::new(art_r.left() + 11.0 + (idx % 3) as f32 * 8.0, art_r.top() + 8.0), 3.0, pal.colors[4]);

    p.text(Pos2::new(art_r.right() + 6.0, rect.top() + 9.0), egui::Align2::LEFT_CENTER, pal.name, egui::FontId::monospace(8.5), pal.colors[4]);
    let bar_r = Rect::from_min_max(Pos2::new(art_r.right() + 6.0, rect.top() + 17.0), Pos2::new(rect.right() - 6.0, rect.bottom() - 4.0));
    let sw = bar_r.width() / 5.0;
    for (ci, &c) in pal.colors.iter().enumerate() {
        p.rect_filled(Rect::from_min_size(Pos2::new(bar_r.left() + ci as f32 * sw, bar_r.top()), Vec2::new(sw, bar_r.height())), 0.0, c);
    }
    p.rect_stroke(bar_r, 1.0, Stroke::new(1.0, pal.colors[4]), egui::StrokeKind::Inside);
    resp.clicked()
}

pub fn render_multi_block(ui: &mut egui::Ui, vfx: &mut crate::vfx::VfxEngine) {
    ui.heading("🌈 Многоцветные палитры (18 биомов + Своя 5-цветная)");
    ui.add_space(6.0);
    ui.columns(3, |cols| {
        for i in 0..9 {
            let sel = vfx.theme_mode == 1 && vfx.multi_palette_idx == Some(i);
            if draw_multi_card(&mut cols[0], i, &MULTI_18[i], sel) { vfx.theme_mode = 1; vfx.multi_palette_idx = Some(i); }
            cols[0].add_space(3.0);
        }
        for i in 9..18 {
            let sel = vfx.theme_mode == 1 && vfx.multi_palette_idx == Some(i);
            if draw_multi_card(&mut cols[1], i, &MULTI_18[i], sel) { vfx.theme_mode = 1; vfx.multi_palette_idx = Some(i); }
            cols[1].add_space(3.0);
        }
        // 3-й столбец: Пользовательская 5-цветная палитра с превью биома и 5 пикерами
        let is_custom = vfx.theme_mode == 3;
        let pal = vfx.custom_multi_colors;
        egui::Frame::NONE.fill(crate::ui_style::themed_glass_fill(pal[4], 132, 0.09))
            .stroke(Stroke::new(if is_custom { 2.0 } else { 1.0 }, if is_custom { pal[4] } else { Color32::from_rgb(55, 65, 85) }))
            .corner_radius(CornerRadius::same(10)).inner_margin(10).show(&mut cols[2], |ui| {
                ui.vertical_centered(|ui| {
                    ui.strong("🎨 Своя 5-цветная тема");
                    ui.add_space(6.0);
                    let (pr, _) = ui.allocate_exact_size(Vec2::new(160.0, 54.0), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(pr, 6.0, pal[0]);
                    for ci in 0..5 {
                        let hill = Rect::from_min_max(Pos2::new(pr.left() + ci as f32 * 32.0, pr.bottom() - (16.0 + (ci % 3) as f32 * 7.0)), Pos2::new(pr.left() + (ci + 1) as f32 * 32.0, pr.bottom()));
                        p.rect_filled(hill, 0.0, pal[1 + (ci % 3)]);
                    }
                    p.circle_filled(Pos2::new(pr.center().x + 24.0, pr.top() + 16.0), 8.0, pal[4]);
                    p.rect_stroke(pr, 6.0, Stroke::new(1.2, pal[3]), egui::StrokeKind::Inside);

                    ui.add_space(6.0);
                    let labels = ["Фон", "Панель", "Блок", "Втор.", "Акцент"];
                    ui.horizontal(|ui| {
                        for idx in 0..5 {
                            ui.vertical(|ui| {
                                if ui.color_edit_button_srgba(&mut vfx.custom_multi_colors[idx]).changed() { vfx.theme_mode = 3; }
                                ui.label(egui::RichText::new(labels[idx]).small());
                            });
                        }
                    });
                    ui.add_space(6.0);
                    if ui.add(egui::Button::new(egui::RichText::new("🎨 Применить палитру").strong().color(Color32::from_rgb(12, 16, 20))).fill(pal[4])).clicked() {
                        vfx.theme_mode = 3;
                    }
                });
            });
    });
}
