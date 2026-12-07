use crate::api::{self, download_client_by_id, install_fabric_profile, McVersionEntry, ModLoader};
use crate::auth::{self, Account};
use crate::instances::{self, slugify, Instance};
use crate::{runner, MadnessLauncher, Tab};
use eframe::egui;
use std::sync::Arc;

impl MadnessLauncher {
    pub fn active_instance(&self) -> Option<Instance> {
        self.instances.get(self.selected_instance).cloned()
    }

    pub fn render_play(&mut self, ui: &mut egui::Ui) {
        if let Some(edit_idx) = self.editing_instance {
            if edit_idx < self.instances.len() {
                self.render_instance_editor(ui, edit_idx);
                return;
            }
            self.editing_instance = None;
        }

        let is_busy = self.progress.lock().unwrap_or_else(|e| e.into_inner()).active;
        ui.horizontal(|ui| {
            ui.heading("Мои сборки (Инстансы)");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("🔄 Обновить").clicked() {
                    self.instances = instances::list_instances();
                }
            });
        });
        ui.add_space(6.0);

        let list_snap = self.instances.clone();
        egui::ScrollArea::vertical().max_height(230.0).show(ui, |ui| {
            for (idx, inst) in list_snap.iter().enumerate() {
                let is_sel = idx == self.selected_instance;
                let stroke = if is_sel { egui::Stroke::new(2.0, egui::Color32::from_rgb(27, 217, 106)) } else { ui.style().visuals.widgets.noninteractive.bg_stroke };
                egui::Frame::group(ui.style()).stroke(stroke).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui.selectable_label(is_sel, egui::RichText::new(&inst.name).size(16.0).strong()).clicked() {
                            self.selected_instance = idx;
                        }
                        ui.label(format!("• MC {} • {}", inst.mc_version, inst.loader_name));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("🗑").clicked() {
                                let _ = instances::delete_instance(inst);
                                self.instances = instances::list_instances();
                                self.selected_instance = 0;
                            }
                            if ui.small_button("⚙").on_hover_text("Настроить сборку").clicked() {
                                self.selected_instance = idx;
                                self.editing_instance = Some(idx);
                                if let Some(pos) = self.mc_versions.iter().position(|v| v.id == inst.mc_version) {
                                    self.only_releases = false;
                                    self.selected_idx = pos;
                                    self.loader = inst.mod_loader();
                                    self.refresh_fabric();
                                }
                            }
                            let play_btn = egui::Button::new(egui::RichText::new("▶ ИГРАТЬ").strong()).fill(egui::Color32::from_rgb(27, 217, 106));
                            if ui.add_enabled(!is_busy, play_btn).clicked() {
                                self.selected_instance = idx;
                                let ram = inst.ram_gb.unwrap_or(self.ram_gb);
                                {
                                    let mut p = self.progress.lock().unwrap_or_else(|e| e.into_inner());
                                    p.active = true;
                                    p.done = 0;
                                    p.total = 0;
                                    p.message = format!("Запуск сборки «{}»...", inst.name);
                                }
                                runner::launch_game_async(inst.mc_version.clone(), inst.mod_loader(), inst.fabric_version.clone(), self.account.clone(), ram, inst.jvm_args.clone(), self.proxy_url.clone(), self.java_path.clone(), inst.dir(), Arc::clone(&self.progress), Arc::clone(&self.logs));
                            }
                        });
                    });
                });
                ui.add_space(4.0);
            }
        });

        ui.add_space(8.0);
        ui.separator();
        ui.heading("➕ Создать новую сборку");
        ui.horizontal(|ui| {
            ui.label("Название:");
            ui.add(egui::TextEdit::singleline(&mut self.new_inst_name).desired_width(180.0));
            if crate::ios_toggle(ui, &mut self.only_releases, "Только релизы").changed() {
                self.selected_idx = 0;
                self.refresh_fabric();
            }
        });
        let filtered: Vec<McVersionEntry> = self.mc_versions.iter().filter(|v| !self.only_releases || v.ver_type == "release").cloned().collect();
        let mc_label = filtered.get(self.selected_idx).map(|v| v.id.clone()).unwrap_or_default();
        let prev = self.selected_idx;
        egui::ComboBox::from_label("Версия MC").selected_text(&mc_label).show_ui(ui, |ui| {
            for (i, v) in filtered.iter().enumerate() { ui.selectable_value(&mut self.selected_idx, i, &v.id); }
        });
        if prev != self.selected_idx { self.refresh_fabric(); }
        ui.horizontal(|ui| {
            ui.label("Загрузчик:");
            for ld in [ModLoader::Vanilla, ModLoader::Fabric] {
                if ui.selectable_value(&mut self.loader, ld, ld.label()).clicked() { self.refresh_fabric(); }
            }
            if self.loader == ModLoader::Fabric {
                let fl_label = self.fabric_loaders.get(self.fabric_idx).map(|f| f.loader.version.clone()).unwrap_or_else(|| "Нет".to_owned());
                egui::ComboBox::from_id_salt("fl_combo").selected_text(fl_label).show_ui(ui, |ui| {
                    for (i, f) in self.fabric_loaders.iter().enumerate() { ui.selectable_value(&mut self.fabric_idx, i, &f.loader.version); }
                });
            }
        });
        if ui.button("✨ Создать и скачать ядро сборки").clicked() {
            if let Some(mc) = self.current_mc() {
                let fver = if self.loader == ModLoader::Fabric { self.fabric_loaders.get(self.fabric_idx).map(|f| f.loader.version.clone()) } else { None };
                let inst = Instance { id: slugify(&self.new_inst_name), name: self.new_inst_name.trim().to_owned(), mc_version: mc.id.clone(), loader_name: self.loader.label().to_owned(), fabric_version: fver.clone(), ram_gb: None, jvm_args: String::new() };
                if inst.save().is_ok() {
                    if let Ok(mut msg) = api::download_client(&mc, &self.proxy_url) {
                        if let Some(ref fl) = fver { if let Ok(fm) = api::install_fabric_profile(&mc.id, fl, &self.proxy_url) { msg = format!("{} + {}", msg, fm); } }
                        self.instances = instances::list_instances();
                        self.status = format!("✅ Сборка «{}» готова! ({})", inst.name, msg);
                    }
                }
            }
        }
    }

    pub fn render_instance_editor(&mut self, ui: &mut egui::Ui, idx: usize) {
        let mut inst = self.instances[idx].clone();
        ui.horizontal(|ui| {
            if ui.button("← Назад к сборкам").clicked() {
                self.editing_instance = None;
                return;
            }
            ui.heading(format!("⚙ Настройка сборки: {}", inst.name));
        });
        ui.add_space(8.0);

        egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Название:");
                ui.add(egui::TextEdit::singleline(&mut inst.name).desired_width(240.0));
                if ui.button("📂 Открыть папку").clicked() {
                    let _ = open::that(inst.dir());
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("🧩 Моды сборки").clicked() {
                    self.tab = Tab::InstMods;
                }
                if ui.button("➕ Добавить моды из Modrinth").clicked() {
                    self.tab = Tab::Mods;
                }
            });
            ui.add_space(8.0);

            let mut use_custom_ram = inst.ram_gb.is_some();
            if crate::ios_toggle(ui, &mut use_custom_ram, "Индивидуальная память ОЗУ для этой сборки").changed() {
                inst.ram_gb = if use_custom_ram { Some(self.ram_gb) } else { None };
            }
            if let Some(ref mut r) = inst.ram_gb {
                ui.add(egui::Slider::new(r, 2..=12).text("ОЗУ сборки (ГБ)"));
            }

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Флаги JVM:");
                ui.add(egui::TextEdit::singleline(&mut inst.jvm_args).hint_text("-XX:+UseG1GC").desired_width(340.0));
            });
        });

        ui.add_space(8.0);
        egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
            ui.strong("Версия ядра и загрузчика");
            let filtered: Vec<McVersionEntry> = self.mc_versions.iter().filter(|v| !self.only_releases || v.ver_type == "release").cloned().collect();
            let mc_label = filtered.get(self.selected_idx).map(|v| v.id.clone()).unwrap_or_else(|| inst.mc_version.clone());
            let prev = self.selected_idx;
            egui::ComboBox::from_label("Версия MC").selected_text(&mc_label).show_ui(ui, |ui| {
                for (i, v) in filtered.iter().enumerate() {
                    ui.selectable_value(&mut self.selected_idx, i, &v.id);
                }
            });
            if prev != self.selected_idx {
                self.refresh_fabric();
            }

            ui.horizontal(|ui| {
                ui.label("Загрузчик:");
                for ld in [ModLoader::Vanilla, ModLoader::Fabric] {
                    if ui.selectable_value(&mut self.loader, ld, ld.label()).clicked() {
                        self.refresh_fabric();
                    }
                }
            });
            if self.loader == ModLoader::Fabric {
                let fl_label = self.fabric_loaders.get(self.fabric_idx).map(|f| f.loader.version.clone()).unwrap_or_else(|| "Нет".to_owned());
                egui::ComboBox::from_id_salt("edit_fl_combo").selected_text(fl_label).show_ui(ui, |ui| {
                    for (i, f) in self.fabric_loaders.iter().enumerate() {
                        ui.selectable_value(&mut self.fabric_idx, i, &f.loader.version);
                    }
                });
            }
        });

        let has_mods = std::fs::read_dir(inst.dir().join("mods"))
            .map(|rd| rd.flatten().any(|e| e.file_name().to_string_lossy().ends_with(".jar")))
            .unwrap_or(false);
        let ver_changed = self.current_mc().map(|m| m.id != inst.mc_version).unwrap_or(false);
        if has_mods && ver_changed {
            ui.add_space(6.0);
            ui.colored_label(
                egui::Color32::from_rgb(255, 200, 70),
                "⚠ Моды могут не работать, обновите их вручную во вкладке «🧩 Моды сборки».",
            );
        }

        ui.add_space(10.0);
        if ui.add(egui::Button::new(egui::RichText::new("💾 Сохранить настройки сборки").strong()).fill(egui::Color32::from_rgb(27, 217, 106))).clicked() {
            if let Some(mc) = self.current_mc() {
                inst.mc_version = mc.id.clone();
                inst.loader_name = self.loader.label().to_owned();
                inst.fabric_version = if self.loader == ModLoader::Fabric {
                    self.fabric_loaders.get(self.fabric_idx).map(|f| f.loader.version.clone())
                } else {
                    None
                };
                let _ = download_client_by_id(&inst.mc_version, &self.proxy_url);
                if let Some(ref fl) = inst.fabric_version {
                    let _ = install_fabric_profile(&inst.mc_version, fl, &self.proxy_url);
                }
            }
            if let Err(e) = inst.save() {
                self.status = format!("Ошибка сохранения: {}", e);
            } else {
                self.instances[idx] = inst;
                self.status = "✅ Настройки сборки сохранены!".to_owned();
                self.editing_instance = None;
            }
        }
    }

    pub fn render_inst_mods(&mut self, ui: &mut egui::Ui) {
        let Some(inst) = self.active_instance() else {
            ui.label("Сначала выбери сборку во вкладке «🚀 Играть»!");
            return;
        };
        ui.heading(format!("Установленные моды: {} (MC {} • {})", inst.name, inst.mc_version, inst.loader_name));
        let manifest = crate::mod_versions::load_manifest(&inst.dir());

        let mut files: Vec<_> = std::fs::read_dir(inst.dir().join("mods"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| {
                let n = e.file_name().to_string_lossy().into_owned();
                n.ends_with(".jar") || n.ends_with(".jar.disabled")
            })
            .collect();
        files.sort_by_key(|e| e.file_name());
        ui.label(format!("Всего файлов: {} (с привязкой Modrinth: {})", files.len(), manifest.len()));
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            for entry in files {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                let enabled = name.ends_with(".jar");
                let clean_name = name.trim_end_matches(".disabled").to_owned();

                ui.horizontal(|ui| {
                    let display = if let Some(meta) = manifest.get(&clean_name) {
                        format!("{}  [v: {}]", clean_name, meta.version_number)
                    } else {
                        clean_name.clone()
                    };
                    ui.label(if enabled {
                        egui::RichText::new(&display)
                    } else {
                        egui::RichText::new(format!("{} (откл.)", display)).weak()
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("🗑").on_hover_text("Удалить файл").clicked() {
                            let _ = std::fs::remove_file(&path);
                            let mut mf = crate::mod_versions::load_manifest(&inst.dir());
                            if mf.remove(&clean_name).is_some() {
                                let _ = crate::mod_versions::save_manifest(&inst.dir(), &mf);
                            }
                        }
                        if ui.small_button(if enabled { "Выкл" } else { "Вкл" }).clicked() {
                            let np = if enabled {
                                path.with_extension("jar.disabled")
                            } else {
                                path.with_file_name(&clean_name)
                            };
                            let _ = std::fs::rename(&path, np);
                        }

                        if let Some(meta) = manifest.get(&clean_name).cloned() {
                            let cache_key = format!("{}:{}:{}", meta.project_id, inst.mc_version, inst.loader_name);
                            if let Some(ver_list) = self.mod_versions_cache.get(&cache_key).cloned() {
                                let combo_id = format!("ver_{}", clean_name);
                                egui::ComboBox::from_id_salt(combo_id)
                                    .selected_text(format!("🔄 {}", meta.version_number))
                                    .width(130.0)
                                    .show_ui(ui, |ui| {
                                        for rv in &ver_list {
                                            let is_cur = rv.id == meta.version_id;
                                            let lbl = format!("{} ({})", rv.version_number, rv.name);
                                            if ui.selectable_label(is_cur, lbl).clicked() && !is_cur {
                                                self.status = match crate::mod_versions::switch_mod_version(
                                                    &inst,
                                                    &clean_name,
                                                    &meta.project_id,
                                                    &meta.title,
                                                    rv,
                                                    &self.proxy_url,
                                                ) {
                                                    Ok(msg) => msg,
                                                    Err(e) => format!("❌ {}", e),
                                                };
                                            }
                                        }
                                    });
                            } else if ui.small_button("🔄 Версии").on_hover_text("Загрузить список версий с Modrinth").clicked() {
                                match crate::mod_versions::fetch_compatible_versions(
                                    &self.api_host,
                                    &meta.project_id,
                                    &inst.mc_version,
                                    inst.mod_loader(),
                                    &self.proxy_url,
                                ) {
                                    Ok(list) => {
                                        self.status = format!("Загружено версий для «{}»: {}", meta.title, list.len());
                                        self.mod_versions_cache.insert(cache_key, list);
                                    }
                                    Err(e) => self.status = format!("❌ {}", e),
                                }
                            }
                        }
                    });
                });
                ui.add_space(4.0);
            }
        });
    }

    pub fn render_settings(&mut self, ui: &mut egui::Ui) {
        let flow_snap = self.auth_flow.lock().unwrap_or_else(|e| e.into_inner()).clone();
        ui.heading("Управление аккаунтами");
        ui.columns(2, |cols| {
            egui::Frame::group(cols[0].style()).corner_radius(egui::CornerRadius::same(10)).show(&mut cols[0], |ui| {
                ui.heading("🌐 Лицензия Microsoft");
                if self.account.is_microsoft {
                    ui.colored_label(egui::Color32::from_rgb(27, 217, 106), format!("✅ Активен: {}", self.account.username));
                } else if let Some(saved_ms) = Account::load_saved_ms() {
                    if ui.button(format!("✅ Активировать {}", saved_ms.username)).clicked() { self.account = saved_ms; self.account.save(); }
                }
                if ui.add_enabled(!flow_snap.active, egui::Button::new("Войти через Microsoft OAuth2")).clicked() {
                    { let mut st = self.auth_flow.lock().unwrap_or_else(|e| e.into_inner()); st.active = true; st.user_code.clear(); st.status = "Запрос кода...".to_owned(); }
                    auth::start_microsoft_login(self.ms_client_id.clone(), self.proxy_url.clone(), Arc::clone(&self.auth_flow));
                }
                if !flow_snap.user_code.is_empty() { ui.colored_label(egui::Color32::from_rgb(27, 217, 106), format!("Код: {}", flow_snap.user_code)); }
            });
            egui::Frame::group(cols[1].style()).corner_radius(egui::CornerRadius::same(10)).show(&mut cols[1], |ui| {
                ui.heading("🏴‍☠️ Оффлайн-режим");
                ui.horizontal(|ui| { ui.label("Ник:"); ui.add(egui::TextEdit::singleline(&mut self.offline_input).desired_width(140.0)); });
                if ui.button("💾 Включить оффлайн-профиль").clicked() { self.account = Account::offline(&self.offline_input); self.account.save(); }
            });
        });
        ui.add_space(10.0);
        ui.add(egui::Slider::new(&mut self.ram_gb, 2..=12).text("ОЗУ по умолчанию (ГБ)"));
        crate::ios_toggle(ui, &mut self.nvidia_offload, "Дискретная NVIDIA (PRIME Offload + X11 GLX)").on_hover_text("Включает рендер на дискретной видеокарте NVIDIA через PRIME Offload и XWayland/X11. Выключите на AMD/Intel.");
        ui.horizontal(|ui| { ui.label("Java:"); ui.add(egui::TextEdit::singleline(&mut self.java_path).hint_text("авто").desired_width(240.0)); });
        ui.horizontal(|ui| { ui.label("Прокси:"); ui.add(egui::TextEdit::singleline(&mut self.proxy_url).hint_text("socks5://127.0.0.1:10808").desired_width(220.0)); });

        ui.add_space(6.0);
        if ui.add(egui::Button::new(egui::RichText::new("💾 Сохранить настройки").strong()).fill(egui::Color32::from_rgb(27, 217, 106))).clicked() {
            let cfg = crate::config::LauncherConfig {
                ram_gb: self.ram_gb,
                nvidia_offload: self.nvidia_offload,
                java_path: self.java_path.clone(),
                jvm_dir: self.jvm_dir.clone(),
                proxy_url: self.proxy_url.clone(),
                ms_client_id: self.ms_client_id.clone(),
                default_offline_nick: self.offline_input.clone(),
                api_host: self.api_host.clone(),
            };
            self.status = match cfg.save() {
                Ok(_) => "✅ Настройки сохранены в ~/.config/madness-launcher/config.json".to_owned(),
                Err(e) => format!("❌ Ошибка сохранения конфига: {}", e),
            };
        }
    }
}
