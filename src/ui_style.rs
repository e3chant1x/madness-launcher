use eframe::egui::{self, Color32, CornerRadius, Stroke};

pub fn card(ui: &mut egui::Ui, ac: Color32, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(18, 23, 33, 225))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 65)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
        .show(ui, add_contents);
}

pub fn accent_btn(ui: &mut egui::Ui, text: &str, ac: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(text).strong().color(Color32::from_rgb(12, 16, 20)))
            .fill(ac)
            .corner_radius(CornerRadius::same(8))
            .min_size(egui::vec2(0.0, 32.0)),
    )
}
