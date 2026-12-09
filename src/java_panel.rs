use crate::java_installer::{find_portable_java, spawn_install_temurin, JavaInstallState};
use eframe::egui::{self, Color32};
use std::sync::{Arc, Mutex};

pub fn render_java_sidebar(ui: &mut egui::Ui, java_path: &mut String, inst: &Arc<Mutex<JavaInstallState>>, proxy: &str, status: &mut String, ac: Color32) {
    let (busy, done) = { let mut s = inst.lock().unwrap_or_else(|e| e.into_inner()); if let Some(m) = s.status.take() { *status = m; } (s.busy, s.installed_path.take()) };
    if busy { ui.ctx().request_repaint(); }
    if let Some(p) = done { *java_path = p; }
    egui::Frame::group(ui.style()).corner_radius(10.0).show(ui, |ui| {
        ui.heading("☕ Среда Java (JDK)");
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(java_path).hint_text("Авто (под MC)").desired_width(155.0));
            if !java_path.is_empty() && ui.small_button("Авто").clicked() { java_path.clear(); }
        });
        for (v, d) in [(25, "MC 26+"), (21, "MC 1.21"), (17, "MC 1.17-20"), (8, "MC <=1.16")] {
            ui.horizontal(|ui| {
                ui.strong(format!("Java {}", v)); ui.label(egui::RichText::new(d).small().weak());
                if let Some(p) = find_portable_java(v) {
                    let act = *java_path == p.to_string_lossy();
                    if ui.add(egui::Button::new(if act { "✓ Активна" } else { "Выбрать" }).small().fill(if act { ac } else { Color32::from_rgb(32, 38, 50) })).clicked() { *java_path = p.to_string_lossy().into_owned(); }
                } else if ui.add_enabled(!busy, egui::Button::new("⬇ Скачать").small()).clicked() { spawn_install_temurin(Arc::clone(inst), v, proxy.to_owned()); }
            });
        }
    });
}
