use crate::instances::Instance;
use crate::MadnessLauncher;
use eframe::egui::{self, Color32, CornerRadius, Stroke};

pub fn render_modrinth_instance_view(app: &mut MadnessLauncher, ui: &mut egui::Ui, inst: &Instance) {
    let ac = app.vfx.accent();
    let is_busy = app.progress.lock().unwrap_or_else(|e| e.into_inner()).active;

    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(18, 22, 31, 235))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 65)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some((src, _)) = app.icons.local_icon_and_color(ui.ctx(), &inst.icon_path()) {
                    ui.add(egui::Image::new(src).fit_to_exact_size(egui::vec2(52.0, 52.0)).corner_radius(10.0));
                } else {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(52.0, 52.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 10.0, Color32::from_rgb(34, 41, 54));
                    let ch = inst.name.chars().next().unwrap_or('M').to_uppercase().to_string();
                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional(22.0), ac);
                }
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.heading(egui::RichText::new(&inst.name).size(20.0).strong().color(Color32::WHITE));
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        crate::ui_style::badge(ui, &format!("◆ {} {}", inst.loader_name, inst.mc_version), ac);
                        if let Some(ref fv) = inst.fabric_version {
                            ui.label(egui::RichText::new(format!("• Loader {}", fv)).small().weak());
                        }
                    });
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let gear = egui::Button::new(egui::RichText::new("⚙").size(16.0)).min_size(egui::vec2(38.0, 38.0)).corner_radius(CornerRadius::same(10));
                    if ui.add(gear).on_hover_text("Настройки ядра, ОЗУ и Java").clicked() {
                        app.vfx.settings_subtab = if app.vfx.settings_subtab == 99 { 0 } else { 99 };
                    }
                    ui.add_space(4.0);
                    let play_btn = egui::Button::new(egui::RichText::new("▶  Играть").size(15.0).strong().color(Color32::from_rgb(12, 16, 20)))
                        .min_size(egui::vec2(124.0, 38.0)).corner_radius(CornerRadius::same(10)).fill(ac);
                    if ui.add_enabled(!is_busy, play_btn).clicked() { app.launch_instance(inst, "Запуск сборки"); }
                });
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                for (id, label) in [(0, "🧩 Контент"), (1, "📂 Файлы"), (2, "📜 Журнал"), (3, "☕ Java и настройки")] {
                    let active = (id == 0 && app.vfx.settings_subtab != 99) || (id == 3 && app.vfx.settings_subtab == 99);
                    let btn = egui::Button::new(egui::RichText::new(label).strong().color(if active { Color32::from_rgb(12, 16, 20) } else { Color32::from_rgb(200, 210, 225) }))
                        .fill(if active { ac } else { Color32::from_rgb(26, 32, 44) }).corner_radius(CornerRadius::same(16));
                    if ui.add(btn).clicked() {
                        match id {
                            1 => { let _ = open::that(inst.dir()); }
                            2 => { app.tab = crate::Tab::Logs; }
                            3 => { app.vfx.settings_subtab = 99; }
                            _ => { app.vfx.settings_subtab = 0; }
                        }
                    }
                }
            });
        });
    ui.add_space(8.0);
}

pub fn render_inline_instance_settings(app: &mut MadnessLauncher, ui: &mut egui::Ui) {
    if app.vfx.settings_subtab == 99 {
        let idx = app.selected_instance;
        if idx < app.instances.len() {
            egui::Frame::group(ui.style()).corner_radius(CornerRadius::same(10)).show(ui, |ui| { app.render_instance_editor(ui, idx); });
            ui.add_space(8.0);
        }
    }
}
