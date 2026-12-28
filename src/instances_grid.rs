use crate::instances;
use crate::MadnessLauncher;
use eframe::egui::{self, Color32, CornerRadius, Sense, Stroke};

pub fn render_instances_grid(app: &mut MadnessLauncher, ui: &mut egui::Ui) {
    let ac = app.vfx.accent();

    // Если выбрана карточка для просмотра — показываем детальный экран сборки в стиле Modrinth App
    if let Some(view_idx) = app.editing_instance {
        if let Some(inst) = app.instances.get(view_idx).cloned() {
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new("← Все сборки").corner_radius(CornerRadius::same(8))).clicked() {
                    app.editing_instance = None;
                    return;
                }
                ui.label(egui::RichText::new(format!("Сборки / {}", inst.name)).small().weak());
            });
            ui.add_space(6.0);
            crate::instance_view::render_modrinth_instance_view(app, ui, &inst);
            crate::instance_table::render_content_table(app, ui, &inst);
            return;
        }
        app.editing_instance = None;
    }

    ui.horizontal(|ui| {
        ui.heading("Мои сборки");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if crate::ui_style::pill_btn(ui, "Обновить", ac, true).clicked() { app.instances = instances::list_instances(); }
            if crate::ui_style::pill_btn(ui, "Мне повезёт", ac, false).clicked() {
                crate::dna_generator::spawn_dna_random_pack(app.api_host.clone(), app.proxy_url.clone(), app.vfx.dna_hardcore, std::sync::Arc::clone(&app.progress));
            }
            crate::ios_toggle(ui, &mut app.vfx.dna_hardcore, "Бета");
            if crate::ui_style::pill_btn(ui, "Папка сборок", ac, false).clicked() { let _ = open::that(crate::api::base_dir().join("instances")); }
        });
    });
    ui.add_space(8.0);

    let list = app.instances.clone();
    let base_size = 164.0_f32;
    let gap = 14.0_f32;
    let cols = ((ui.available_width() + gap) / (base_size + gap)).floor().max(2.0) as usize;

    if list.is_empty() {
        crate::ui_style::sub_card_themed(ui, ac, |ui| {
            ui.centered_and_justified(|ui| {
                ui.label(egui::RichText::new("Пока нет сборок — создай первую в форме ниже").weak());
            });
        });
        return;
    }
    egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
        ui.add_space(6.0);
        for row in list.chunks(cols) {
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                for (c_i, inst) in row.iter().enumerate() {
                    let idx = list.iter().position(|x| x.id == inst.id).unwrap_or(c_i);
                    let is_sel = idx == app.selected_instance;
                    let icon_info = app.icons.local_icon_and_color(ui.ctx(), &inst.icon_path());

                    let (slot_rect, resp) = ui.allocate_exact_size(egui::vec2(base_size, base_size), Sense::click());
                    let hov_t = crate::ui_style::anim_t(ui.ctx(), ui.scope_id().with(("inst_hov", idx)), resp.hovered());

                    // Плавное увеличение до 1.05x при наведении
                    let scale = 1.0 + 0.05 * hov_t;
                    let rect = egui::Rect::from_center_size(slot_rect.center(), slot_rect.size() * scale);

                    let bg = if hov_t > 0.01 || is_sel {
                        crate::ui_style::themed_glass_fill(ac, 162, 0.11 + 0.06 * hov_t)
                    } else {
                        crate::ui_style::themed_glass_fill(ac, 124, 0.09)
                    };
                    let stroke_col = if hov_t > 0.05 || is_sel {
                        ac
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 22)
                    };

                    if hov_t > 0.05 {
                        ui.painter().rect_filled(rect.expand(3.0), CornerRadius::same(16), Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), (32.0 * hov_t) as u8));
                    }
                    ui.painter().rect_filled(rect, CornerRadius::same(14), bg);
                    ui.painter().rect_stroke(rect, CornerRadius::same(14), Stroke::new(if is_sel || hov_t > 0.2 { 1.8 } else { 1.1 }, stroke_col), egui::StrokeKind::Inside);

                    // Квадратная иконка сборки по центру
                    let icon_sz = 76.0 * scale;
                    let icon_rect = egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + 56.0 * scale), egui::vec2(icon_sz, icon_sz));
                    if let Some((src, _)) = icon_info {
                        egui::Image::new(src).corner_radius(12.0).paint_at(ui, icon_rect);
                    } else {
                        ui.painter().rect_filled(icon_rect, 12.0, Color32::from_rgb(28, 35, 48));
                        let ch = inst.name.chars().next().unwrap_or('M').to_uppercase().to_string();
                        ui.painter().text(icon_rect.center(), egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional(34.0 * scale), ac);
                    }

                    // Название сборки и версия под иконкой
                    let short_name: String = inst.name.chars().take(16).collect();
                    ui.painter().text(egui::pos2(rect.center().x, rect.bottom() - 46.0 * scale), egui::Align2::CENTER_TOP, short_name, egui::FontId::proportional(14.0 * scale), Color32::WHITE);
                    ui.painter().text(egui::pos2(rect.center().x, rect.bottom() - 25.0 * scale), egui::Align2::CENTER_TOP, format!("{} • {}", inst.loader_name, inst.mc_version), egui::FontId::proportional(11.0 * scale), if hov_t > 0.2 { ac } else { Color32::from_rgb(150, 165, 185) });

                    if resp.clicked() {
                        app.selected_instance = idx;
                        app.editing_instance = Some(idx);
                    }
                    ui.add_space(gap);
                }
            });
            ui.add_space(gap);
        }
    });
}
