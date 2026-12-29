use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

pub const CARD_RADIUS: u8 = 12;
pub const SUB_CARD_RADIUS: u8 = 9;
pub const BTN_RADIUS: u8 = 8;

pub const CARD_PADDING: i8 = 16;
pub const SUB_CARD_PADDING: Vec2 = egui::vec2(12.0, 10.0);

pub const SECTION_GAP: f32 = 14.0;
pub const ITEM_GAP: f32 = 8.0;
pub const ROW_HEIGHT: f32 = 30.0;
pub const CONTROL_WIDTH: f32 = 185.0;

pub fn themed_glass_fill(ac: Color32, alpha: u8, boost: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        (14.0 + ac.r() as f32 * boost).min(255.0) as u8,
        (17.0 + ac.g() as f32 * boost).min(255.0) as u8,
        (25.0 + ac.b() as f32 * boost).min(255.0) as u8,
        alpha,
    )
}

pub fn card(ui: &mut egui::Ui, ac: Color32, add_contents: impl FnOnce(&mut egui::Ui)) {
    let skin = crate::ui_skins::UiSkin::from_ctx(ui.ctx());
    let (fill, stroke) = skin.card_fill_and_stroke(ac, false);
    let cr = CornerRadius::same(skin.card_radius());
    egui::Frame::NONE
        .fill(fill)
        .stroke(stroke)
        .corner_radius(cr)
        .inner_margin(egui::Margin::same(CARD_PADDING))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let r = ui.max_rect().expand(CARD_PADDING as f32);
            skin.decorate_card(ui, r, ac);
            add_contents(ui);
        });
}

pub fn sub_card(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    let ac = ui.visuals().selection.bg_fill;
    sub_card_themed(ui, ac, add_contents);
}

pub fn sub_card_themed(ui: &mut egui::Ui, ac: Color32, add_contents: impl FnOnce(&mut egui::Ui)) {
    let skin = crate::ui_skins::UiSkin::from_ctx(ui.ctx());
    let (fill, stroke) = skin.card_fill_and_stroke(ac, true);
    let cr = CornerRadius::same(skin.btn_radius());
    egui::Frame::NONE
        .fill(fill)
        .stroke(stroke)
        .corner_radius(cr)
        .inner_margin(egui::Margin::symmetric(SUB_CARD_PADDING.x as i8, SUB_CARD_PADDING.y as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

pub fn card_header(ui: &mut egui::Ui, title: &str) {
    ui.label(egui::RichText::new(title).size(15.5).strong());
    ui.add_space(6.0);
}

pub fn toggle_row(ui: &mut egui::Ui, val: &mut bool, label: &str, hint: Option<&str>) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), ROW_HEIGHT),
        egui::Layout::left_to_right(egui::Align::Center),

        |ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(label).size(13.5));
                if let Some(h) = hint { ui.label(egui::RichText::new(h).small().weak()); }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                crate::ios_toggle(ui, val, "");
            });
        },
    );
}

pub fn control_row(ui: &mut egui::Ui, label: &str, hint: Option<&str>, add_control: impl FnOnce(&mut egui::Ui, f32)) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), ROW_HEIGHT),
        egui::Layout::left_to_right(egui::Align::Center),

        |ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(label).size(13.5));
                if let Some(h) = hint { ui.label(egui::RichText::new(h).small().weak()); }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                add_control(ui, CONTROL_WIDTH);
            });
        },
    );
}
/// Кастомный акцентный слайдер в стиле карточек палитр (без серых элементов egui)
pub fn accent_slider_f32(ui: &mut egui::Ui, val: &mut f32, range: std::ops::RangeInclusive<f32>, width: f32, ac: Color32, fmt: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::click_and_drag());
    let min = *range.start();
    let max = *range.end();
    let mut changed = false;

    if resp.is_pointer_button_down_on() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let track_left = rect.left() + 6.0;
            let track_right = rect.right() - 56.0;
            let t = ((pos.x - track_left) / (track_right - track_left).max(1.0)).clamp(0.0, 1.0);
            *val = min + t * (max - min);
            changed = true;
        }
    }

    let p = ui.painter();
    let (r, g, b) = (ac.r(), ac.g(), ac.b());
    p.rect_filled(rect, CornerRadius::same(6), Color32::from_rgba_unmultiplied(r, g, b, if resp.hovered() { 32 } else { 18 }));
    p.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, Color32::from_rgba_unmultiplied(r, g, b, 130)), StrokeKind::Inside);

    // Моноширинный бейдж значения справа
    let val_r = Rect::from_min_max(Pos2::new(rect.right() - 50.0, rect.top() + 3.0), Pos2::new(rect.right() - 3.0, rect.bottom() - 3.0));
    p.rect_filled(val_r, CornerRadius::same(4), Color32::from_rgb(14, 18, 26));
    p.rect_stroke(val_r, CornerRadius::same(4), Stroke::new(1.0, Color32::from_rgba_unmultiplied(r, g, b, 160)), StrokeKind::Inside);
    let txt = fmt.replace("{}", &format!("{:.1}", val));
    p.text(val_r.center(), egui::Align2::CENTER_CENTER, txt, egui::FontId::monospace(10.0), Color32::WHITE);

    // Полоса прогресса
    let track = Rect::from_min_max(Pos2::new(rect.left() + 7.0, rect.top() + 9.0), Pos2::new(val_r.left() - 6.0, rect.bottom() - 9.0));
    p.rect_filled(track, CornerRadius::same(3), Color32::from_rgb(14, 18, 26));
    let frac = ((*val - min) / (max - min).max(0.0001)).clamp(0.0, 1.0);
    let fill = Rect::from_min_max(track.min, Pos2::new(track.left() + track.width() * frac, track.bottom()));
    p.rect_filled(fill, CornerRadius::same(3), ac);
    changed
}

pub fn accent_slider_u32(ui: &mut egui::Ui, val: &mut u32, range: std::ops::RangeInclusive<u32>, width: f32, ac: Color32, suffix: &str) -> bool {
    
    let min = *range.start() as f32;
    let max = *range.end() as f32;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::click_and_drag());
    let mut changed = false;
    if resp.is_pointer_button_down_on() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let track_left = rect.left() + 6.0;
            let track_right = rect.right() - 56.0;
            let t = ((pos.x - track_left) / (track_right - track_left).max(1.0)).clamp(0.0, 1.0);
            let nv = (min + t * (max - min)).round() as u32;
            if nv != *val { *val = nv; changed = true; }
        }
    }
    let p = ui.painter();
    let (r, g, b) = (ac.r(), ac.g(), ac.b());
    p.rect_filled(rect, CornerRadius::same(6), Color32::from_rgba_unmultiplied(r, g, b, if resp.hovered() { 32 } else { 18 }));
    p.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, Color32::from_rgba_unmultiplied(r, g, b, 130)), StrokeKind::Inside);
    let val_r = Rect::from_min_max(Pos2::new(rect.right() - 50.0, rect.top() + 3.0), Pos2::new(rect.right() - 3.0, rect.bottom() - 3.0));
    p.rect_filled(val_r, CornerRadius::same(4), Color32::from_rgb(14, 18, 26));
    p.rect_stroke(val_r, CornerRadius::same(4), Stroke::new(1.0, Color32::from_rgba_unmultiplied(r, g, b, 160)), StrokeKind::Inside);
    p.text(val_r.center(), egui::Align2::CENTER_CENTER, format!("{}{}", *val, suffix), egui::FontId::monospace(10.0), Color32::WHITE);
    let track = Rect::from_min_max(Pos2::new(rect.left() + 7.0, rect.top() + 9.0), Pos2::new(val_r.left() - 6.0, rect.bottom() - 9.0));
    p.rect_filled(track, CornerRadius::same(3), Color32::from_rgb(14, 18, 26));
    let frac = ((*val as f32 - min) / (max - min).max(1.0)).clamp(0.0, 1.0);
    let fill = Rect::from_min_max(track.min, Pos2::new(track.left() + track.width() * frac, track.bottom()));
    p.rect_filled(fill, CornerRadius::same(3), ac);
    changed
}

/// Кастомный счетчик (− [ 12 ] +) взамен серых DragValue

pub fn accent_slider_usize(ui: &mut egui::Ui, val: &mut usize, range: std::ops::RangeInclusive<usize>, width: f32, ac: Color32, suffix: &str) -> bool {
    let mut v = *val as u32;
    let changed = accent_slider_u32(ui, &mut v, (*range.start() as u32)..=(*range.end() as u32), width, ac, suffix);
    if changed { *val = v as usize; }
    changed
}

pub fn accent_stepper(ui: &mut egui::Ui, val: &mut u32, range: std::ops::RangeInclusive<u32>, label: &str, ac: Color32) {
    let (r, g, b) = (ac.r(), ac.g(), ac.b());
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(r, g, b, 18))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(r, g, b, 120)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(egui::RichText::new(label).small().weak());
                if ui.small_button("−").clicked() && *val > *range.start() { *val -= 1; }
                ui.label(egui::RichText::new(format!("{:02}", *val)).monospace().strong().color(Color32::WHITE));
                if ui.small_button("+").clicked() && *val < *range.end() { *val += 1; }
            });
        });
}

pub fn subtab_btn(ui: &mut egui::Ui, title: &str, selected: bool, ac: Color32) -> egui::Response {
    let text_col = if selected { Color32::from_rgb(12, 16, 20) } else { Color32::WHITE };
    let fill_col = if selected { ac } else { Color32::from_rgb(26, 32, 44) };
    ui.add(egui::Button::new(egui::RichText::new(title).strong().color(text_col)).fill(fill_col).corner_radius(CornerRadius::same(BTN_RADIUS)).min_size(egui::vec2(0.0, 30.0)))
}

pub fn badge(ui: &mut egui::Ui, text: &str, col: Color32) {
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 28))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 95)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| { ui.label(egui::RichText::new(text).small().strong().color(col)); });
}

pub fn accent_btn(ui: &mut egui::Ui, text: &str, ac: Color32) -> egui::Response {
    ui.add(egui::Button::new(egui::RichText::new(text).strong().color(Color32::from_rgb(12, 16, 20))).fill(ac).corner_radius(CornerRadius::same(BTN_RADIUS)).min_size(egui::vec2(0.0, 32.0)))
}

/// Стильная тёмная кнопка с акцентной подсветкой при наведении (замена серым egui::Button)
pub fn glass_btn(ui: &mut egui::Ui, text: &str, ac: Color32, min_w: f32) -> egui::Response {
    let _hovered_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 140));
    ui.add(
        egui::Button::new(egui::RichText::new(text).size(12.5).color(Color32::from_rgb(225, 232, 242)))
            .fill(themed_glass_fill(ac, 150, 0.12))
            .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24)))
            .corner_radius(CornerRadius::same(255))
            .min_size(egui::vec2(min_w, 27.0)),
    ).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Векторная кнопка удаления (корзина/крест на painter, без кривых эмодзи)
pub fn danger_icon_btn(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let hov = resp.hovered();
    let p = ui.painter();
    let bg = if hov { Color32::from_rgba_unmultiplied(235, 68, 68, 45) } else { Color32::from_rgb(28, 32, 44) };
    let fg = if hov { Color32::from_rgb(255, 110, 110) } else { Color32::from_rgb(155, 165, 180) };
    p.rect_filled(rect, CornerRadius::same(7), bg);
    p.rect_stroke(rect, CornerRadius::same(7), Stroke::new(1.0, if hov { fg } else { Color32::from_rgba_unmultiplied(255, 255, 255, 22) }), StrokeKind::Inside);

    // Рисуем аккуратную векторную корзину
    let c = rect.center();
    let st = Stroke::new(1.4, fg);
    // Крышка
    p.line_segment([Pos2::new(c.x - 5.5, c.y - 4.0), Pos2::new(c.x + 5.5, c.y - 4.0)], st);
    p.line_segment([Pos2::new(c.x - 2.0, c.y - 6.0), Pos2::new(c.x + 2.0, c.y - 6.0)], st);
    // Ведро
    let body = Rect::from_min_max(Pos2::new(c.x - 4.0, c.y - 2.0), Pos2::new(c.x + 4.0, c.y + 5.5));
    p.rect_stroke(body, CornerRadius::same(1), st, StrokeKind::Inside);
    p.line_segment([Pos2::new(c.x - 1.5, c.y - 0.5), Pos2::new(c.x - 1.5, c.y + 3.8)], Stroke::new(1.1, fg));
    p.line_segment([Pos2::new(c.x + 1.5, c.y - 0.5), Pos2::new(c.x + 1.5, c.y + 3.8)], Stroke::new(1.1, fg));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}


pub fn prefers_reduced_motion() -> bool {
    std::env::var("REDUCED_MOTION").map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(false)
}

pub fn anim_t(ctx: &egui::Context, id: egui::Id, active: bool) -> f32 {
    if prefers_reduced_motion() {
        return if active { 1.0 } else { 0.0 };
    }
    ctx.animate_bool_with_time(id, active, 0.16)
}


pub fn pill_btn(ui: &mut egui::Ui, text: &str, ac: Color32, primary: bool) -> egui::Response {
    let fill = if primary {
        Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 36)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 11)
    };
    let stroke = if primary {
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 120))
    } else {
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24))
    };
    let txt_col = if primary { Color32::WHITE } else { Color32::from_rgb(195, 205, 220) };
    ui.add(
        egui::Button::new(egui::RichText::new(text).size(12.0).color(txt_col))
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(255))
            .min_size(egui::vec2(0.0, 26.0)),
    ).on_hover_cursor(egui::CursorIcon::PointingHand)
}


// --- ЕДИНЫЕ ТОКЕНЫ ТЕМЫ (П. 1 БРИФА) ---
pub struct ThemeTokens {
    pub accent: Color32,
    pub bg_panel: Color32,
    pub bg_card: Color32,
    pub stroke: Color32,
    pub stroke_strong: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub dim: Color32,
}

impl ThemeTokens {
    pub fn from_accent(accent: Color32) -> Self {
        Self {
            accent,
            bg_panel: Color32::from_rgba_unmultiplied(10, 12, 16, 210),
            bg_card: Color32::from_rgba_unmultiplied(255, 255, 255, 11),
            stroke: Color32::from_rgba_unmultiplied(255, 255, 255, 23),
            stroke_strong: Color32::from_rgba_unmultiplied(255, 255, 255, 46),
            text: Color32::from_rgb(230, 233, 239),
            muted: Color32::from_rgb(139, 147, 161),
            dim: Color32::from_rgb(92, 100, 112),
        }
    }
}

pub fn accent_pill_btn(ui: &mut egui::Ui, text: &str, ac: Color32, min_size: Vec2) -> egui::Response {
    let lum = 0.299 * ac.r() as f32 + 0.587 * ac.g() as f32 + 0.114 * ac.b() as f32;
    let fg = if lum > 150.0 { Color32::from_rgb(12, 15, 20) } else { Color32::WHITE };
    ui.add(
        egui::Button::new(egui::RichText::new(text).strong().size(12.5).color(fg))
            .fill(ac)
            .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 45)))
            .corner_radius(CornerRadius::same(255))
            .min_size(min_size),
    ).on_hover_cursor(egui::CursorIcon::PointingHand)
}

// --- TRUE iOS GLASS REFERENCE COMPONENTS ---
pub fn paint_true_ios_glass(p: &egui::Painter, rect: Rect, radius: u8, boost: f32) {
    let r = CornerRadius::same(radius);
    p.rect_filled(rect.translate(Vec2::new(0.0, 6.0)).expand(3.0), CornerRadius::same(radius.saturating_add(3)), Color32::from_rgba_unmultiplied(0, 0, 0, 88));
    p.rect_filled(rect, r, Color32::from_rgba_unmultiplied(14, 18, 26, 145));
    let glass_a = (20.0 + boost * 24.0).min(75.0) as u8;
    p.rect_filled(rect, r, Color32::from_rgba_unmultiplied(255, 255, 255, glass_a));
    let border_a = (46.0 + boost * 40.0).min(130.0) as u8;
    p.rect_stroke(rect, r, Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, border_a)), StrokeKind::Inside);
    let pad = (radius as f32 * 0.65).max(8.0);
    if rect.width() > pad * 2.2 {
        p.line_segment(
            [Pos2::new(rect.left() + pad, rect.top() + 1.0), Pos2::new(rect.right() - pad, rect.top() + 1.0)],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 68)),
        );
    }
}

pub fn ios_glass_pill(ui: &mut egui::Ui, text: &str, min_size: Vec2) -> egui::Response {
    let desired = Vec2::new(min_size.x.max(text.chars().count() as f32 * 7.8 + 32.0), min_size.y.max(32.0));
    let (slot, resp) = ui.allocate_exact_size(desired, Sense::click());
    let hov_t = anim_t(ui.ctx(), resp.id.with("ios_hov"), resp.hovered());
    let down = resp.is_pointer_button_down_on();
    let rect = if down { Rect::from_center_size(slot.center(), slot.size() * 0.97) } else { slot };
    paint_true_ios_glass(ui.painter(), rect, 255, hov_t * 0.8 + if down { 0.3 } else { 0.0 });
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(13.0), Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
