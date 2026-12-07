use crate::api::{self, ModLoader};
use crate::catalog_async;
use crate::{mrpack, MadnessLauncher};
use eframe::egui;
use std::sync::Arc;

impl MadnessLauncher {
    pub fn render_catalog(&mut self, ui: &mut egui::Ui, ptype: &str) {
        let is_cat_busy = {
            let mut st = self.catalog_task.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(msg) = st.status_msg.take() { self.status = msg; }
            if let Some((pt, list)) = st.search_out.take() {
                match pt.as_str() {
                    "mod" => self.mod_results = list,
                    "resourcepack" => self.rp_results = list,
                    "shader" => self.shader_results = list,
                    _ => self.pack_results = list,
                }
            }
            if let Some((ck, vlist)) = st.versions_out.take() {
                self.mod_versions_cache.insert(ck, vlist);
            }
            st.busy
        };
        if is_cat_busy {
            ui.ctx().request_repaint();
        }
        let active_inst = self.active_instance();
        let sub_folder = match ptype {
            "resourcepack" => "resourcepacks",
            "shader" => "shaderpacks",
            _ => "mods",
        };
        let no_loader_filter = ptype == "resourcepack" || ptype == "shader";

        let (target_gv, target_ld, target_dir, target_label) = if let Some(ref inst) = active_inst {
            let ld = if no_loader_filter { ModLoader::Vanilla } else { inst.mod_loader() };
            (Some(inst.mc_version.clone()), ld, inst.dir().join(sub_folder), format!("{} ({})", inst.name, inst.mc_version))
        } else {
            let mc = self.current_mc();
            let ld = if no_loader_filter { ModLoader::Vanilla } else { self.loader };
            (mc.as_ref().map(|m| m.id.clone()), ld, api::base_dir().join(sub_folder), "Общая папка".to_owned())
        };
        let gv_opt = if self.filter_by_selected { target_gv.as_deref() } else { None };
        let ld_opt = if self.filter_by_selected { target_ld } else { ModLoader::Vanilla };

        if ptype != "modpack" {
            ui.label(egui::RichText::new(format!("🟢 Modrinth • Сборка: {}", target_label)).strong());
        }
        crate::ios_toggle(ui, &mut self.filter_by_selected, format!("Фильтр под {} ({})", target_gv.as_deref().unwrap_or("-"), target_ld.label())).on_hover_text("Показывать только моды/паки, совместимые с версией Minecraft и загрузчиком активной сборки.");

        ui.horizontal(|ui| {
            let query = match ptype {
                "mod" => &mut self.search_query,
                "resourcepack" => &mut self.rp_query,
                "shader" => &mut self.shader_query,
                _ => &mut self.pack_query,
            };
            let inp = ui.add(egui::TextEdit::singleline(query).desired_width(320.0));
            if ui.add_enabled(!is_cat_busy, egui::Button::new("🔍 Найти")).clicked() || (!is_cat_busy && inp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                let q = match ptype {
                    "mod" => self.search_query.clone(),
                    "resourcepack" => self.rp_query.clone(),
                    "shader" => self.shader_query.clone(),
                    _ => self.pack_query.clone(),
                };
                self.status = "🔍 Поиск на Modrinth...".to_owned();
                catalog_async::spawn_search(Arc::clone(&self.catalog_task), self.api_host.clone(), q, ptype.to_owned(), gv_opt.map(str::to_owned), ld_opt, self.proxy_url.clone());
            }
            if is_cat_busy { ui.spinner(); }
        });
        ui.separator();

        let items = match ptype {
            "mod" => self.mod_results.clone(),
            "resourcepack" => self.rp_results.clone(),
            "shader" => self.shader_results.clone(),
            _ => self.pack_results.clone(),
        };
        const MODRINTH_WEB_HOST: &str = "modrinth.com";
        let web_host = MODRINTH_WEB_HOST;
        let installed_ids: std::collections::HashSet<String> = if ptype == "mod" {
            if let Some(ref inst) = active_inst {
                crate::mod_versions::load_manifest(&inst.dir()).into_values().map(|e| e.project_id).collect()
            } else {
                std::collections::HashSet::new()
            }
        } else {
            std::collections::HashSet::new()
        };

        egui::ScrollArea::vertical().show(ui, |ui| {
            for item in &items {
                egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut drew_icon = false;
                        if let Some(icon) = &item.icon_url {
                            if let Some(src) = self.icons.get_or_fetch(ui.ctx(), icon, &self.proxy_url) {
                                ui.add(egui::Image::new(src).max_size(egui::vec2(48.0, 48.0)).corner_radius(8.0));
                                drew_icon = true;
                            }
                        }
                        if !drew_icon {
                            let (ph_rect, _) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::hover());
                            ui.painter().rect_filled(ph_rect, 8.0, egui::Color32::from_rgb(38, 44, 56));
                            let ch = item.title.chars().next().unwrap_or('M').to_uppercase().to_string();
                            ui.painter().text(ph_rect.center(), egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional(20.0), egui::Color32::from_rgb(160, 175, 195));
                        }
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                let title_btn = egui::Button::new(egui::RichText::new(&item.title).size(15.0).strong().color(egui::Color32::from_rgb(100, 220, 255))).frame(false);
                                if ui.add(title_btn).clicked() {
                                    let _ = open::that(format!("{}://{}/{}/{}", "https", web_host, item.project_type, item.slug));
                                }
                                ui.label(format!("• ⬇ {}", item.downloads));
                            });
                            ui.label(&item.description);
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let cache_key = format!("cat:{}:{}:{}", item.project_id, gv_opt.unwrap_or("any"), ld_opt.label());
                            let cached_vers = self.mod_versions_cache.get(&cache_key).cloned();
                            let sel_ver_idx = *self.selected_catalog_ver.get(&cache_key).unwrap_or(&0);
                            let chosen_ver = cached_vers.as_ref().and_then(|v| v.get(sel_ver_idx)).cloned();

                            if ptype == "modpack" {
                                let is_busy = self.progress.lock().unwrap_or_else(|e| e.into_inner()).active;
                                if ui.add_enabled(!is_busy, egui::Button::new("📦 Установить сборку")).clicked() {
                                    {
                                        let mut p = self.progress.lock().unwrap_or_else(|e| e.into_inner());
                                        p.active = true; p.done = 0; p.total = 0;
                                        p.message = format!("Подготовка сборки «{}»...", item.title);
                                    }
                                    mrpack::install_modpack_async(self.api_host.clone(), item.clone(), gv_opt.map(|s| s.to_owned()), ld_opt, chosen_ver.map(|v| v.id), self.proxy_url.clone(), Arc::clone(&self.progress));
                                }
                            } else if {
                                let is_inst = installed_ids.contains(&item.project_id);
                                let btn_lbl = if is_inst { "✅ Установлен" } else { "➕ Скачать" };
                                ui.add_enabled(!is_cat_busy, egui::Button::new(btn_lbl)).clicked()
                            } {
                                catalog_async::spawn_download(Arc::clone(&self.catalog_task), self.api_host.clone(), item.clone(), chosen_ver, gv_opt.map(str::to_owned), ld_opt, self.proxy_url.clone(), target_dir.clone(), ptype == "mod");
                            }

                            {
                                if let Some(ref ver_list) = cached_vers {
                                    let cur_lbl = ver_list.get(sel_ver_idx).map(|v| v.version_number.as_str()).unwrap_or("Авто");
                                    egui::ComboBox::from_id_salt(&cache_key).selected_text(cur_lbl).width(115.0).show_ui(ui, |ui| {
                                        for (i, rv) in ver_list.iter().enumerate() {
                                            if ui.selectable_label(i == sel_ver_idx, format!("{} ({})", rv.version_number, rv.name)).clicked() {
                                                self.selected_catalog_ver.insert(cache_key.clone(), i);
                                            }
                                        }
                                    });
                                } else if ui.add_enabled(!is_cat_busy, egui::Button::new("📋 Версии").small()).on_hover_text("Загрузить список всех доступных версий файла с Modrinth").clicked() {
                                    catalog_async::spawn_fetch_versions(Arc::clone(&self.catalog_task), self.api_host.clone(), cache_key, item.project_id.clone(), item.title.clone(), gv_opt.map(str::to_owned), ld_opt, self.proxy_url.clone());
                                }
                            }
                        });
                    });
                });
                ui.add_space(6.0);
            }
        });
    }
}
