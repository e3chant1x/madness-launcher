use eframe::egui::{self, Color32, CornerRadius, Stroke};

pub fn card(ui: &mut egui::Ui, ac: Color32, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(16, 20, 29, 232))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 60)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
        .show(ui, add_contents);
}

pub fn sub_card(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(23, 29, 41, 220))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18)))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, add_contents);
}

pub fn badge(ui: &mut egui::Ui, text: &str, col: Color32) {
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 28))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 95)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).small().strong().color(col));
        });
}

pub fn accent_btn(ui: &mut egui::Ui, text: &str, ac: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(text).strong().color(Color32::from_rgb(12, 16, 20)))
            .fill(ac)
            .corner_radius(CornerRadius::same(8))
            .min_size(egui::vec2(0.0, 32.0)),
    )
}
