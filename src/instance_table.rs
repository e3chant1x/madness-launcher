use crate::instances::Instance;
use crate::MadnessLauncher;
use eframe::egui::{self, Color32, CornerRadius, Stroke};
use std::sync::Arc;

pub fn render_content_table(app: &mut MadnessLauncher, ui: &mut egui::Ui, inst: &Instance) {
    let ac = app.vfx.accent();
    let manifest = crate::mod_versions::load_manifest(&inst.dir());
    let mut files: Vec<_> = std::fs::read_dir(inst.dir().join("mods")).into_iter().flatten().flatten()
        .filter(|e| { let n = e.file_name().to_string_lossy().into_owned(); n.ends_with(".jar") || n.ends_with(".jar.disabled") }).collect();
    files.sort_by_key(|e| e.file_name());

    let (upd_busy, upd_list) = {
        let mut ust = app.mod_updater.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(msg) = ust.status.take() { app.status = msg; }
        (ust.busy, ust.updates.clone())
    };
    if upd_busy { ui.ctx().request_repaint(); }

    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut app.port_query).hint_text(format!("🔍 Поиск среди {} проектов...", files.len())).desired_width(270.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if crate::ui_style::accent_btn(ui, "➕ Найти проекты", ac).clicked() { app.tab = crate::Tab::Mods; }
            if ui.add(egui::Button::new("📂 Добавить файлы").min_size(egui::vec2(0.0, 32.0)).corner_radius(CornerRadius::same(8))).clicked() {
                let d = inst.dir().join("mods"); let _ = std::fs::create_dir_all(&d); let _ = open::that(d);
            }
        });
    });
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        crate::ui_style::badge(ui, &format!("Всё ({})", files.len()), ac);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if !upd_list.is_empty() {
                if ui.add_enabled(!upd_busy, egui::Button::new(egui::RichText::new(format!("⬇ Обновить всё ({})", upd_list.len())).color(ac)).small()).clicked() {
                    crate::mod_updater::spawn_apply_all_updates(Arc::clone(&app.mod_updater), inst.clone(), upd_list.clone(), app.proxy_url.clone());
                }
            } else if ui.add_enabled(!upd_busy, egui::Button::new("⬇ Проверить обновления").small()).clicked() {
                crate::mod_updater::spawn_check_updates(Arc::clone(&app.mod_updater), app.api_host.clone(), inst.clone(), app.proxy_url.clone());
            }
        });
    });
    ui.add_space(6.0);

    let q_low = app.port_query.trim().to_ascii_lowercase();
    egui::ScrollArea::vertical().show(ui, |ui| {
        for entry in files {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let mut enabled = name.ends_with(".jar");
            let clean_name = name.trim_end_matches(".disabled").to_owned();
            let meta = manifest.get(&clean_name).cloned();
            let title = meta.as_ref().map(|m| m.title.clone()).unwrap_or_else(|| clean_name.trim_end_matches(".jar").to_owned());
            if !q_low.is_empty() && !title.to_ascii_lowercase().contains(&q_low) && !clean_name.to_ascii_lowercase().contains(&q_low) { continue; }

            egui::Frame::NONE.fill(Color32::from_rgba_unmultiplied(17, 21, 30, 225)).stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14))).corner_radius(CornerRadius::same(9)).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.allocate_ui(egui::vec2(290.0, 36.0), |ui| {
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::hover());
                            ui.painter().rect_filled(ir, 7.0, Color32::from_rgb(30, 37, 50));
                            let ch = title.chars().next().unwrap_or('M').to_uppercase().to_string();
                            ui.painter().text(ir.center(), egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional(14.0), if enabled { ac } else { Color32::GRAY });
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(&title).strong().color(if enabled { Color32::WHITE } else { Color32::GRAY }));
                                ui.label(egui::RichText::new(meta.as_ref().map(|m| m.project_id.as_str()).unwrap_or("Локальный JAR")).small().weak());
                            });
                        });
                    });
                    ui.allocate_ui(egui::vec2(210.0, 36.0), |ui| {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(meta.as_ref().map(|m| m.version_number.as_str()).unwrap_or("—")).strong().small());
                            let short_f: String = clean_name.chars().take(26).collect();
                            ui.label(egui::RichText::new(short_f).small().weak().monospace());
                        });
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("🗑").clicked() { let _ = std::fs::remove_file(&path); }
                        ui.add_space(6.0);
                        if crate::ios_toggle(ui, &mut enabled, "").changed() {
                            let np = if enabled { path.with_file_name(&clean_name) } else { path.with_extension("jar.disabled") };
                            let _ = std::fs::rename(&path, np);
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
    });
}
