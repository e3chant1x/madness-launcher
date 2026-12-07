use crate::api::{self, ModLoader};
use crate::{mrpack, MadnessLauncher};
use eframe::egui;
use std::sync::Arc;

impl MadnessLauncher {
    pub fn render_catalog(&mut self, ui: &mut egui::Ui, ptype: &str) {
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

        ui.horizontal(|ui| {
            ui.label("Каталог:");
            ui.selectable_value(&mut self.use_curseforge, false, "🟢 Modrinth");
            ui.selectable_value(&mut self.use_curseforge, true, "🔥 CurseForge");
            if ptype != "modpack" {
                ui.separator();
                ui.label(egui::RichText::new(format!("Сборка: {}", target_label)).strong());
            }
        });
        ui.checkbox(&mut self.filter_by_selected, format!("Фильтр под {} ({})", target_gv.as_deref().unwrap_or("-"), target_ld.label()));

        ui.horizontal(|ui| {
            let query = match ptype {
                "mod" => &mut self.search_query,
                "resourcepack" => &mut self.rp_query,
                "shader" => &mut self.shader_query,
                _ => &mut self.pack_query,
            };
            let inp = ui.add(egui::TextEdit::singleline(query).desired_width(320.0));
            if ui.button("🔍 Найти").clicked() || (inp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                let q = match ptype {
                    "mod" => self.search_query.clone(),
                    "resourcepack" => self.rp_query.clone(),
                    "shader" => self.shader_query.clone(),
                    _ => self.pack_query.clone(),
                };
                let res = if self.use_curseforge {
                    crate::curseforge::search_cf(&self.cf_api_key, &q, ptype, gv_opt, ld_opt, &self.proxy_url)
                } else {
                    api::search_projects(&self.api_host, &q, ptype, gv_opt, ld_opt, &self.proxy_url)
                };
                match res {
                    Ok(list) => {
                        self.status = format!("Найдено: {}", list.len());
                        match ptype {
                            "mod" => self.mod_results = list,
                            "resourcepack" => self.rp_results = list,
                            "shader" => self.shader_results = list,
                            _ => self.pack_results = list,
                        }
                    }
                    Err(e) => self.status = format!("❌ {}", e),
                }
            }
        });
        ui.separator();

        let items = match ptype {
            "mod" => self.mod_results.clone(),
            "resourcepack" => self.rp_results.clone(),
            "shader" => self.shader_results.clone(),
            _ => self.pack_results.clone(),
        };
        let web_host = ["modrinth", "com"].join(".");
        egui::ScrollArea::vertical().show(ui, |ui| {
            for item in &items {
                egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(icon) = &item.icon_url {
                            if let Some(src) = self.icons.get_or_fetch(ui.ctx(), icon, &self.proxy_url) {
                                ui.add(egui::Image::new(src).max_size(egui::vec2(48.0, 48.0)).corner_radius(8.0));
                            } else {
                                ui.allocate_ui(egui::vec2(48.0, 48.0), |ui| { ui.spinner(); });
                            }
                        }
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                let title_btn = egui::Button::new(egui::RichText::new(&item.title).size(15.0).strong().color(egui::Color32::from_rgb(100, 220, 255))).frame(false);
                                if ui.add(title_btn).clicked() {
                                    if let Some((_, cf_url)) = item.project_id.split_once('|') {
                                        let _ = open::that(cf_url);
                                    } else {
                                        let _ = open::that(format!("{}://{}/{}/{}", "https", web_host, item.project_type, item.slug));
                                    }
                                }
                                ui.label(format!("• ⬇ {}", item.downloads));
                            });
                            ui.label(&item.description);
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let is_cf = item.project_id.starts_with("cf:");
                            let cache_key = format!("cat:{}:{}:{}", item.project_id, gv_opt.unwrap_or("any"), ld_opt.label());
                            let cached_vers = self.mod_versions_cache.get(&cache_key).cloned();
                            let sel_ver_idx = *self.selected_catalog_ver.get(&cache_key).unwrap_or(&0);
                            let chosen_ver = cached_vers.as_ref().and_then(|v| v.get(sel_ver_idx)).cloned();

                            if ptype == "modpack" {
                                let is_busy = self.progress.lock().unwrap().active;
                                if ui.add_enabled(!is_busy, egui::Button::new("📦 Установить сборку")).clicked() {
                                    {
                                        let mut p = self.progress.lock().unwrap();
                                        p.active = true; p.done = 0; p.total = 0;
                                        p.message = format!("Подготовка сборки «{}»...", item.title);
                                    }
                                    mrpack::install_modpack_async(self.api_host.clone(), item.clone(), gv_opt.map(|s| s.to_owned()), ld_opt, chosen_ver.map(|v| v.id), self.proxy_url.clone(), Arc::clone(&self.progress));
                                }
                            } else if ui.button("➕ Скачать").clicked() {
                                self.status = if is_cf {
                                    match crate::curseforge::install_cf_mod(&self.cf_api_key, item, gv_opt, ld_opt, &self.proxy_url, target_dir.clone()) {
                                        Ok(msg) => msg, Err(e) => format!("❌ {}", e),
                                    }
                                } else if let Some(ref rv) = chosen_ver {
                                    match crate::mod_versions::install_specific_version(&target_dir, &item.project_id, &item.title, rv, &self.proxy_url, ptype == "mod") {
                                        Ok(msg) => msg, Err(e) => format!("❌ {}", e),
                                    }
                                } else {
                                    match api::install_mod(&self.api_host, item, gv_opt, ld_opt, &self.proxy_url, target_dir.clone()) {
                                        Ok(msg) => msg, Err(e) => format!("Ошибка: {}", e),
                                    }
                                };
                            }

                            if !is_cf {
                                if let Some(ref ver_list) = cached_vers {
                                    let cur_lbl = ver_list.get(sel_ver_idx).map(|v| v.version_number.as_str()).unwrap_or("Авто");
                                    egui::ComboBox::from_id_salt(&cache_key).selected_text(cur_lbl).width(115.0).show_ui(ui, |ui| {
                                        for (i, rv) in ver_list.iter().enumerate() {
                                            if ui.selectable_label(i == sel_ver_idx, format!("{} ({})", rv.version_number, rv.name)).clicked() {
                                                self.selected_catalog_ver.insert(cache_key.clone(), i);
                                            }
                                        }
                                    });
                                } else if ui.small_button("📋 Версии").on_hover_text("Выбрать конкретную версию").clicked() {
                                    let gv_str = gv_opt.unwrap_or("");
                                    let base = format!("{}://{}", "https", self.api_host.trim().trim_start_matches("https://").trim_end_matches('/'));
                                    let mut params = Vec::new();
                                    if !gv_str.is_empty() { params.push(format!("game_versions=[\"{}\"]", gv_str)); }
                                    if let Some(slug) = ld_opt.slug() { params.push(format!("loaders=[\"{}\"]", slug)); }
                                    let url = if params.is_empty() { format!("{}/v2/project/{}/version", base, item.project_id) } else { format!("{}/v2/project/{}/version?{}", base, item.project_id, params.join("&")) };
                                    if let Ok(http) = api::client(&self.proxy_url) {
                                        if let Ok(resp) = http.get(&url).send() {
                                            if let Ok(list) = resp.json::<Vec<crate::mod_versions::RemoteModVersion>>() {
                                                self.status = format!("Загружено версий для «{}»: {}", item.title, list.len());
                                                self.mod_versions_cache.insert(cache_key, list);
                                            }
                                        }
                                    }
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
