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
 let is_busy = self.progress.lock().unwrap_or_else(|e| e.into_inner()).active;
 ui.horizontal(|ui| {
 ui.heading("Главная");
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 if ui.button("+ Новая сборка").clicked() {
 self.tab = Tab::Instances;
 }
 ui.colored_label(egui::Color32::from_rgb(130, 255, 180), egui::RichText::new(&self.cas_saved_label).small().strong())
 .on_hover_text("Жёсткие ссылки Content-Addressable Storage: общие моды хранятся на диске в одном экземпляре.");
 });
 });
 ui.add_space(10.0);

 if self.instances.is_empty() {
 egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(12)).show(ui, |ui| {
 ui.add_space(16.0);
 ui.vertical_centered(|ui| {
 ui.heading("Нет ни одной сборки");
 ui.add_space(6.0);
 ui.label("Создайте сборку с нуля или скачайте готовый модпак.");
 ui.add_space(12.0);
 ui.horizontal(|ui| {
 if ui.button("Создать сборку").clicked() { self.tab = Tab::Instances; }
 if ui.button("Каталог модпаков").clicked() { self.tab = Tab::Modpacks; }
 });
 });
 ui.add_space(16.0);
 });
 return;
 }

 let list_snap = self.instances.clone();
 egui::ScrollArea::vertical().max_height(310.0).show(ui, |ui| {
 for (idx, inst) in list_snap.iter().enumerate() {
 let is_sel = idx == self.selected_instance;
 let icon_info = self.icons.local_icon_and_color(ui.ctx(), &inst.icon_path());
 let dom_col = icon_info.as_ref().and_then(|(_, c)| *c);
 let mut card_frame = egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10));
 if let Some(c) = dom_col {
     let width = if is_sel { 2.2 } else { 1.5 };
     card_frame = card_frame
         .stroke(egui::Stroke::new(width, c))
         .fill(egui::Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), if is_sel { 24 } else { 14 }));
 } else if is_sel {
     card_frame = card_frame.stroke(egui::Stroke::new(2.0, egui::Color32::from_rgb(27, 217, 106)));
 }
 card_frame.show(ui, |ui| {
 ui.horizontal(|ui| {
 if let Some((src, _)) = icon_info {
     ui.add(egui::Image::new(src).fit_to_exact_size(egui::vec2(36.0, 36.0)).corner_radius(8.0));
 } else {
     let (ph_rect, _) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
     ui.painter().rect_filled(ph_rect, 8.0, egui::Color32::from_rgb(38, 44, 56));
     let ch = inst.name.chars().next().unwrap_or('M').to_uppercase().to_string();
     ui.painter().text(ph_rect.center(), egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional(16.0), egui::Color32::from_rgb(160, 175, 195));
 }
 ui.add_space(4.0);
 if ui.selectable_label(is_sel, egui::RichText::new(&inst.name).size(16.0).strong()).clicked() {
 self.selected_instance = idx;
 }
 ui.label(egui::RichText::new(format!("• MC {} • {}", inst.mc_version, inst.loader_name)).weak());
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 if ui.small_button("Настроить").clicked() {
 self.selected_instance = idx;
 self.editing_instance = Some(idx);
 self.tab = Tab::Instances;
 }
 });
 });
 });
 ui.add_space(6.0);
 }
 });

 ui.add_space(14.0);
 if let Some(inst) = self.active_instance() {
 let play_btn = egui::Button::new(egui::RichText::new(format!("ИГРАТЬ • {}", inst.name)).size(16.0).strong().color(egui::Color32::from_rgb(12, 16, 20)))
 .min_size(egui::vec2(260.0, 44.0))
 .corner_radius(egui::CornerRadius::same(10))
 .fill(egui::Color32::from_rgb(27, 217, 106));

 ui.horizontal(|ui| {
 if ui.add_enabled(!is_busy, play_btn).clicked() {
 let ram = inst.ram_gb.unwrap_or(self.ram_gb);
 {
 let mut p = self.progress.lock().unwrap_or_else(|e| e.into_inner());
 p.active = true; p.done = 0; p.total = 0;
 p.message = format!("Запуск сборки «{}»...", inst.name);
 }
 runner::launch_game_async(inst.mc_version.clone(), inst.mod_loader(), inst.fabric_version.clone(), self.account.clone(), ram, inst.jvm_args.clone(), self.proxy_url.clone(), self.java_path.clone(), inst.dir(), Arc::clone(&self.progress), Arc::clone(&self.logs));
 }
 let quick_btn = egui::Button::new(egui::RichText::new("⚡ Быстрый старт").size(15.0).strong())
 .min_size(egui::vec2(165.0, 44.0))
 .corner_radius(egui::CornerRadius::same(10));
 if ui.add_enabled(!is_busy, quick_btn).on_hover_text("Мгновенный запуск последней активной сборки в 1 клик").clicked() {
 let ram = inst.ram_gb.unwrap_or(self.ram_gb);
 {
 let mut p = self.progress.lock().unwrap_or_else(|e| e.into_inner());
 p.active = true; p.done = 0; p.total = 0;
 p.message = format!("⚡ Быстрый старт «{}»...", inst.name);
 }
 runner::launch_game_async(inst.mc_version.clone(), inst.mod_loader(), inst.fabric_version.clone(), self.account.clone(), ram, inst.jvm_args.clone(), self.proxy_url.clone(), self.java_path.clone(), inst.dir(), Arc::clone(&self.progress), Arc::clone(&self.logs));
 }
 });
 }
 }

 pub fn render_instances(&mut self, ui: &mut egui::Ui) {
 if let Some(edit_idx) = self.editing_instance {
 if edit_idx < self.instances.len() {
 self.render_instance_editor(ui, edit_idx);
 return;
 }
 self.editing_instance = None;
 }
 ui.horizontal(|ui| {
 ui.heading("Управление сборками");
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 if ui.button("Обновить").clicked() { self.instances = instances::list_instances(); }
 });
 });
 ui.add_space(6.0);
 let list_snap = self.instances.clone();
 egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
 for (idx, inst) in list_snap.iter().enumerate() {
 let is_sel = idx == self.selected_instance;
 let icon_info = self.icons.local_icon_and_color(ui.ctx(), &inst.icon_path());
 let dom_col = icon_info.as_ref().and_then(|(_, c)| *c);
 let mut card_frame = egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10));
 if let Some(c) = dom_col {
     card_frame = card_frame
         .stroke(egui::Stroke::new(1.5, c))
         .fill(egui::Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 14));
 }
 card_frame.show(ui, |ui| {
 ui.horizontal(|ui| {
 if let Some((src, _)) = icon_info {
     ui.add(egui::Image::new(src).fit_to_exact_size(egui::vec2(32.0, 32.0)).corner_radius(7.0));
 } else {
     let (ph_rect, _) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::hover());
     ui.painter().rect_filled(ph_rect, 7.0, egui::Color32::from_rgb(38, 44, 56));
     let ch = inst.name.chars().next().unwrap_or('M').to_uppercase().to_string();
     ui.painter().text(ph_rect.center(), egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional(14.0), egui::Color32::from_rgb(160, 175, 195));
 }
 if ui.selectable_label(is_sel, egui::RichText::new(&inst.name).size(15.0).strong()).clicked() { self.selected_instance = idx; }
 ui.label(format!("• MC {} • {}", inst.mc_version, inst.loader_name));
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 if ui.small_button("Удалить").clicked() {
 let _ = instances::delete_instance(inst);
 self.instances = instances::list_instances();
 self.selected_instance = 0;
 }
 if ui.small_button("Параметры").clicked() {
 self.selected_instance = idx;
 self.editing_instance = Some(idx);
 if let Some(pos) = self.mc_versions.iter().position(|v| v.id == inst.mc_version) {
 self.only_releases = false; self.selected_idx = pos; self.loader = inst.mod_loader(); self.refresh_fabric();
 }
 }
 });
 });
 });
 ui.add_space(4.0);
 }
 });
 ui.add_space(8.0);
 ui.separator();
 ui.heading("Создать новую сборку");
 ui.horizontal(|ui| {
 ui.label("Название:");
 ui.add(egui::TextEdit::singleline(&mut self.new_inst_name).desired_width(180.0));
 if crate::ios_toggle(ui, &mut self.only_releases, "Только релизы").changed() { self.selected_idx = 0; self.refresh_fabric(); }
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
 for ld in [ModLoader::Vanilla, ModLoader::Fabric, ModLoader::NeoForge] {
 if ui.selectable_value(&mut self.loader, ld, ld.label()).clicked() { self.refresh_fabric(); }
 }
 if self.loader == ModLoader::Fabric {
 let fl_label = self.fabric_loaders.get(self.fabric_idx).map(|f| f.loader.version.clone()).unwrap_or_else(|| "Нет".to_owned());
 egui::ComboBox::from_id_salt("fl_combo").selected_text(fl_label).show_ui(ui, |ui| {
 for (i, f) in self.fabric_loaders.iter().enumerate() { ui.selectable_value(&mut self.fabric_idx, i, &f.loader.version); }
 });
 }
 });
 if ui.button("Создать и скачать ядро сборки").clicked() {
 if let Some(mc) = self.current_mc() {
 let fver = if self.loader == ModLoader::Fabric { self.fabric_loaders.get(self.fabric_idx).map(|f| f.loader.version.clone()) } else { None };
 let inst = Instance { id: slugify(&self.new_inst_name), name: self.new_inst_name.trim().to_owned(), mc_version: mc.id.clone(), loader_name: self.loader.label().to_owned(), fabric_version: fver.clone(), ram_gb: None, jvm_args: String::new() };
 if inst.save().is_ok() {
 self.instances = instances::list_instances();
 self.tab = Tab::Play;
 let prog_c = Arc::clone(&self.progress);
 let px_c = self.proxy_url.clone();
 let name_c = inst.name.clone();
 {
 let mut p = prog_c.lock().unwrap_or_else(|e| e.into_inner());
 p.active = true; p.done = 0; p.total = 0;
 p.message = format!("Скачивание ядра для «{}»...", name_c);
 }
 std::thread::spawn(move || {
 let res = api::download_client(&mc, &px_c).and_then(|mut msg| {
 if let Some(ref fl) = fver {
 let fm = api::install_fabric_profile(&mc.id, fl, &px_c)?;
 msg = format!("{} + {}", msg, fm);
 }
 Ok(format!("Сборка «{}» готова! ({})", name_c, msg))
 });
 if let Ok(mut p) = prog_c.lock() {
 p.active = false;
 p.message = match res { Ok(m) => m, Err(e) => format!("Ошибка ядра: {}", e) };
 }
 });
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
 ui.heading(format!("Настройка сборки: {}", inst.name));
 });
 ui.add_space(8.0);

 egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
 ui.horizontal(|ui| {
 ui.label("Название:");
 ui.add(egui::TextEdit::singleline(&mut inst.name).desired_width(240.0));
 if ui.button("Открыть папку").clicked() {
 let _ = open::that(inst.dir());
 }
 });
 ui.add_space(6.0);
 ui.horizontal(|ui| {
 ui.label("Иконка сборки (путь PNG/JPG/WEBP):");
 ui.add(egui::TextEdit::singleline(&mut self.inst_icon_input).hint_text("/home/.../icon.png").desired_width(220.0));
 if ui.button("Установить").clicked() {
     let src_p = std::path::Path::new(self.inst_icon_input.trim());
     if src_p.is_file() {
         let _ = std::fs::create_dir_all(inst.dir());
         if std::fs::copy(src_p, inst.icon_path()).is_ok() {
             self.icons.invalidate_local(ui.ctx(), &inst.icon_path());
             self.status = "Иконка сборки обновлена.".to_owned();
         }
     } else {
         self.status = "Ошибка: файл картинки не найден по указанному пути.".to_owned();
     }
 }
 if inst.icon_path().is_file() && ui.button("Сбросить").clicked() {
     let _ = std::fs::remove_file(inst.icon_path());
     self.icons.invalidate_local(ui.ctx(), &inst.icon_path());
     self.status = "Иконка сборки сброшена.".to_owned();
 }
 });
 ui.add_space(6.0);
 ui.horizontal(|ui| {
 if ui.button("Моды сборки").clicked() {
 self.tab = Tab::InstMods;
 }
 if ui.button("Добавить моды из Modrinth").clicked() {
 self.tab = Tab::Mods;
 }
 if ui.button("Экспортировать .mrpack").clicked() {
 match crate::mrpack_export::export_instance_mrpack(&inst) {
 Ok(p) => {
 if let Some(parent) = p.parent() { let _ = open::that(parent); }
 self.status = format!("Сборка экспортирована: {}", p.display());
 }
 Err(e) => self.status = format!("Ошибка экспорта: {}", e),
 }
 }
 });
 ui.add_space(8.0);

 let mut use_custom_ram = inst.ram_gb.is_some();
 if crate::ios_toggle(ui, &mut use_custom_ram, "Индивидуальная память ОЗУ для этой сборки").changed() {
     inst.ram_gb = if use_custom_ram { Some(self.ram_gb) } else { None };
     self.instances[idx] = inst.clone();
     let _ = inst.save();
 }
 if let Some(ref mut r) = inst.ram_gb {
     if ui.add(egui::Slider::new(r, 2..=12).text("ОЗУ сборки (ГБ)")).changed() {
         self.instances[idx].ram_gb = Some(*r);
         let _ = self.instances[idx].save();
     }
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
 "Моды могут не работать, обновите их вручную во вкладке « Моды сборки».",
 );
 }

 ui.add_space(10.0);
 if ui.add(egui::Button::new(egui::RichText::new("Сохранить настройки сборки").strong()).fill(egui::Color32::from_rgb(27, 217, 106))).clicked() {
 if let Some(mc) = self.current_mc() {
 inst.mc_version = mc.id.clone();
 inst.loader_name = self.loader.label().to_owned();
 inst.fabric_version = if self.loader == ModLoader::Fabric {
 self.fabric_loaders.get(self.fabric_idx).map(|f| f.loader.version.clone())
 } else {
 None
 };
 let prog_e = Arc::clone(&self.progress);
 let px_e = self.proxy_url.clone();
 let mc_e = inst.mc_version.clone();
 let fl_e = inst.fabric_version.clone();
 {
 let mut p = prog_e.lock().unwrap_or_else(|e| e.into_inner());
 p.active = true; p.done = 0; p.total = 0;
 p.message = format!("Обновление ядра MC {}...", mc_e);
 }
 std::thread::spawn(move || {
 let res = download_client_by_id(&mc_e, &px_e).and_then(|mut msg| {
 if let Some(ref fl) = fl_e {
 let fm = install_fabric_profile(&mc_e, fl, &px_e)?;
 msg = format!("{} + {}", msg, fm);
 }
 Ok(format!("Ядро обновлено: {}", msg))
 });
 if let Ok(mut p) = prog_e.lock() {
 p.active = false;
 p.message = match res { Ok(m) => m, Err(e) => format!("Ошибка ядра: {}", e) };
 }
 });
 }
 if let Err(e) = inst.save() {
 self.status = format!("Ошибка сохранения: {}", e);
 } else {
 self.instances[idx] = inst;
 self.status = "Настройки сборки сохранены!".to_owned();
 self.editing_instance = None;
 }
 }
 }

 pub fn render_inst_mods(&mut self, ui: &mut egui::Ui) {
 let Some(inst) = self.active_instance() else {
 ui.label("Сначала выбери сборку во вкладке « Играть»!");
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
 let mut state_sig = format!("{}:{}:", inst.id, files.len());
 for f in &files {
     state_sig.push_str(&f.file_name().to_string_lossy());
     state_sig.push(';');
 }
 if self.inst_conflicts_key != state_sig {
     self.inst_conflicts = crate::conflict_solver::analyze_instance_mods(&inst.dir(), &inst.mc_version);
     self.inst_conflicts_key = state_sig;
 }

 let (upd_busy, upd_list) = {
     let mut ust = self.mod_updater.lock().unwrap_or_else(|e| e.into_inner());
     if let Some(msg) = ust.status.take() {
         self.status = msg;
         self.inst_conflicts_key.clear();
     }
     (ust.busy, ust.updates.clone())
 };
 if upd_busy { ui.ctx().request_repaint(); }

 ui.horizontal(|ui| {
     ui.label(format!("Всего файлов: {} (Modrinth: {})", files.len(), manifest.len()));
     if ui.small_button("Пересчитать граф").clicked() {
         self.inst_conflicts_key.clear();
     }
     if ui.add_enabled(!upd_busy, egui::Button::new("Проверить обновления").small()).clicked() {
         crate::mod_updater::spawn_check_updates(Arc::clone(&self.mod_updater), self.api_host.clone(), inst.clone(), self.proxy_url.clone());
     }
     if !upd_list.is_empty() && ui.add_enabled(!upd_busy, egui::Button::new(egui::RichText::new(format!("Обновить все ({})", upd_list.len())).strong().color(egui::Color32::from_rgb(12, 16, 20))).fill(egui::Color32::from_rgb(27, 217, 106)).small()).clicked() {
         crate::mod_updater::spawn_apply_all_updates(Arc::clone(&self.mod_updater), inst.clone(), upd_list.clone(), self.proxy_url.clone());
     }
     if upd_busy { ui.spinner(); }
 });
 if !upd_list.is_empty() {
     let preview: Vec<String> = upd_list.iter().take(6).map(|u| format!("{} ({} -> {})", u.title, u.current_ver, u.new_version.version_number)).collect();
     ui.colored_label(egui::Color32::from_rgb(130, 255, 180), format!("Доступны обновления: {}", preview.join(", ")));
 }

 if self.inst_conflicts.is_empty() {
     ui.colored_label(egui::Color32::from_rgb(27, 217, 106), "Граф зависимостей чист: конфликтов версий и циклов не обнаружено.");
 } else {
     for c in self.inst_conflicts.clone() {
         egui::Frame::group(ui.style())
             .fill(egui::Color32::from_rgba_unmultiplied(190, 45, 45, 38))
             .stroke(egui::Stroke::new(1.5, egui::Color32::from_rgb(240, 85, 85)))
             .corner_radius(egui::CornerRadius::same(9))
             .show(ui, |ui| {
                 ui.colored_label(egui::Color32::from_rgb(255, 115, 115), egui::RichText::new(&c.summary).strong());
                 ui.label(egui::RichText::new(&c.detail).small());
                 ui.add_space(4.0);
                 ui.horizontal(|ui| {
                     if ui.small_button(format!("Отключить «{}»", c.culprit_name)).clicked() {
                         let src_p = inst.dir().join("mods").join(&c.culprit_filename);
                         let dst_p = inst.dir().join("mods").join(format!("{}.disabled", c.culprit_filename));
                         if std::fs::rename(&src_p, &dst_p).is_ok() {
                             self.inst_conflicts_key.clear();
                             self.status = format!("Мод «{}» отключён (.disabled).", c.culprit_name);
                         }
                     }
                     if ui.small_button(format!("Удалить «{}»", c.culprit_name)).clicked() {
                         let src_p = inst.dir().join("mods").join(&c.culprit_filename);
                         if std::fs::remove_file(&src_p).is_ok() {
                             let _ = crate::cas::gc_unreferenced_blobs();
                             let mut m = crate::mod_versions::load_manifest(&inst.dir());
                             m.remove(&c.culprit_filename);
                             let _ = crate::mod_versions::save_manifest(&inst.dir(), &m);
                             self.inst_conflicts_key.clear();
                             self.status = format!("Мод «{}» удалён.", c.culprit_name);
                         }
                     }
                     if ui.small_button(format!("Подобрать «{}» в Modrinth", c.target_mod_id)).clicked() {
                         self.search_query = c.target_mod_id.clone();
                         self.tab = Tab::Mods;
                         self.status = format!("Открыт поиск «{}» для разрешения конфликта.", c.target_mod_id);
                     }
                 });
             });
         ui.add_space(4.0);
     }
 }
 ui.separator();

 egui::ScrollArea::vertical().show(ui, |ui| {
 for entry in files {
 let path = entry.path();
 let name = entry.file_name().to_string_lossy().into_owned();
 let enabled = name.ends_with(".jar");
 let clean_name = name.trim_end_matches(".disabled").to_owned();

 ui.horizontal(|ui| {
 let display = if let Some(meta) = manifest.get(&clean_name) {
 format!("{} [v: {}]", clean_name, meta.version_number)
 } else {
 clean_name.clone()
 };
 ui.label(if enabled {
 egui::RichText::new(&display)
 } else {
 egui::RichText::new(format!("{} (откл.)", display)).weak()
 });

 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 if ui.small_button("").on_hover_text("Удалить файл").clicked() {
 let _ = std::fs::remove_file(&path);
 let mut mf = crate::mod_versions::load_manifest(&inst.dir());
 if mf.remove(&clean_name).is_some() {
 let _ = crate::mod_versions::save_manifest(&inst.dir(), &mf);
 }
 }
 if ui.small_button(if enabled { "Выкл"} else { "Вкл"}).clicked() {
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
 .selected_text(format!("{}", meta.version_number))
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
 Err(e) => format!("{}", e),
 };
 }
 }
 });
 } else if ui.small_button("Версии").on_hover_text("Загрузить список версий с Modrinth").clicked() {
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
 Err(e) => self.status = format!("{}", e),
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
 ui.heading("Настройки лаунчера");
 ui.add_space(6.0);

 egui::ScrollArea::vertical().show(ui, |ui| {
 // Ряд 1: 2 блока (Лицензия Microsoft | Оффлайн-режим)
 ui.columns(2, |cols| {
 egui::Frame::group(cols[0].style()).corner_radius(egui::CornerRadius::same(10)).show(&mut cols[0], |ui| {
 ui.set_min_height(130.0);
 ui.heading("Лицензия Microsoft");
 ui.add_space(4.0);
 if self.account.is_microsoft {
 ui.colored_label(egui::Color32::from_rgb(27, 217, 106), format!("Активен: {}", self.account.username));
 } else if let Some(saved_ms) = Account::load_saved_ms() {
 if ui.button(format!("Активировать {}", saved_ms.username)).clicked() {
 self.account = saved_ms;
 self.account.save();
 }
 }
 if ui.add_enabled(!flow_snap.active, egui::Button::new("Войти через Microsoft (код)")).clicked() {
 {
 let mut st = self.auth_flow.lock().unwrap_or_else(|e| e.into_inner());
 st.active = true;
 st.user_code.clear();
 st.status = "Запрос кода...".to_owned();
 }
 auth::start_microsoft_login(self.ms_client_id.clone(), self.proxy_url.clone(), Arc::clone(&self.auth_flow));
 }
 if !flow_snap.user_code.is_empty() {
 ui.colored_label(egui::Color32::from_rgb(27, 217, 106), format!("Код: {}", flow_snap.user_code));
 }
 });

 egui::Frame::group(cols[1].style()).corner_radius(egui::CornerRadius::same(10)).show(&mut cols[1], |ui| {
 ui.set_min_height(130.0);
 ui.heading("Оффлайн-режим");
 ui.add_space(4.0);
 ui.horizontal(|ui| {
 ui.label("Никнейм:");
 ui.add(egui::TextEdit::singleline(&mut self.offline_input).desired_width(150.0));
 });
 ui.add_space(6.0);
 if ui.button("Включить оффлайн-профиль").clicked() {
 self.account = Account::offline(&self.offline_input);
 self.account.save();
 self.status = format!("Активирован оффлайн-профиль {}", self.account.username);
 }
 });
 });

 ui.add_space(8.0);

 // Ряд 2: 2 блока (Производительность и графика | Система, сеть и кэш)
 ui.columns(2, |cols| {
 egui::Frame::group(cols[0].style()).corner_radius(egui::CornerRadius::same(10)).show(&mut cols[0], |ui| {
 ui.set_min_height(165.0);
 ui.heading("Производительность");
 ui.add_space(6.0);
 ui.add(egui::Slider::new(&mut self.ram_gb, 2..=16).text("ОЗУ (ГБ)"));
 ui.add_space(6.0);
 crate::ios_toggle(ui, &mut self.nvidia_offload, "Дискретная NVIDIA (PRIME)")
 .on_hover_text("Включает рендер на дискретной видеокарте NVIDIA через PRIME Offload и X11. Выключите на AMD/Intel.");
 ui.add_space(6.0);
 crate::ios_toggle(ui, &mut self.allow_unofficial_ports, "Неофициальные порты")
 .on_hover_text("Показывать вкладку поиска по сторонним каталогам (на свой страх и риск).");
 });

 egui::Frame::group(cols[1].style()).corner_radius(egui::CornerRadius::same(10)).show(&mut cols[1], |ui| {
 ui.set_min_height(165.0);
 ui.heading("Сеть, Java и кэш");
 ui.add_space(6.0);
 let (j_busy, j_done) = {
 let mut jst = self.java_installer.lock().unwrap_or_else(|e| e.into_inner());
 if let Some(msg) = jst.status.take() { self.status = msg; }
 (jst.busy, jst.installed_path.take())
 };
 if j_busy { ui.ctx().request_repaint(); }
 if let Some(jp) = j_done { self.java_path = jp; }

 ui.horizontal(|ui| {
 ui.label("Java:");
 ui.add(egui::TextEdit::singleline(&mut self.java_path).hint_text("авто (Temurin 21 / 17)").desired_width(175.0));
 });
 ui.horizontal(|ui| {
 if ui.add_enabled(!j_busy, egui::Button::new("Установить Java 21").small()).clicked() {
 crate::java_installer::spawn_install_temurin(Arc::clone(&self.java_installer), 21, self.proxy_url.clone());
 }
 if ui.add_enabled(!j_busy, egui::Button::new("Установить Java 17").small()).clicked() {
 crate::java_installer::spawn_install_temurin(Arc::clone(&self.java_installer), 17, self.proxy_url.clone());
 }
 if j_busy { ui.spinner(); }
 });
 ui.add_space(4.0);
 ui.horizontal(|ui| {
 ui.label("Прокси:");
 ui.add(egui::TextEdit::singleline(&mut self.proxy_url).hint_text("socks5h://127.0.0.1:10808").desired_width(180.0));
 });
 ui.add_space(8.0);
 ui.horizontal(|ui| {
 if ui.button("Папка данных").clicked() {
 let _ = open::that(crate::api::base_dir());
 }
 if ui.button("Очистить кэш").clicked() {
 let cdir = crate::api::base_dir().join("cache");
 let _ = std::fs::remove_dir_all(&cdir);
 let _ = std::fs::create_dir_all(&cdir);
 self.status = "Кэш иконок и манифестов очищен.".to_owned();
 }
 });
 });
 });

 ui.add_space(12.0);
 ui.vertical_centered(|ui| {
 if ui.add(
 egui::Button::new(egui::RichText::new("Сохранить настройки").size(15.0).strong().color(egui::Color32::from_rgb(12, 16, 20)))
 .min_size(egui::vec2(220.0, 38.0))
 .corner_radius(egui::CornerRadius::same(9))
 .fill(egui::Color32::from_rgb(27, 217, 106)),
 ).clicked() {
 let cfg = crate::config::LauncherConfig {
 allow_unofficial_ports: self.allow_unofficial_ports,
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
 Ok(_) => "Настройки сохранены.".to_owned(),
 Err(e) => format!("Ошибка: {}", e),
 };
 }
 });
 });
 }

 pub fn render_unofficial_ports(&mut self, ui: &mut egui::Ui) {
        ui.heading("Неофициальные порты и сторонние каталоги");
        ui.add_space(8.0);
        egui::Frame::group(ui.style())
            .fill(egui::Color32::from_rgba_unmultiplied(180, 35, 35, 45))
            .stroke(egui::Stroke::new(1.5, egui::Color32::from_rgb(235, 75, 75)))
            .corner_radius(egui::CornerRadius::same(10))
            .show(ui, |ui| {
                ui.colored_label(egui::Color32::from_rgb(255, 110, 110), egui::RichText::new("ВНИМАНИЕ: Это неофициальные порты и непроверенные источники.").strong());
                ui.label("Лаунчер не скачивает файлы с этих сайтов напрямую. Авторы Madness Launcher не несут ответственности за возможный вред, вирусы или краши сборки. Скачивайте в браузере и переносите в папку mods на свой страх и риск.");
            });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.label("Название мода:");
            ui.add(egui::TextEdit::singleline(&mut self.port_query).desired_width(240.0).hint_text("Например: Create, JEI, Twilight Forest..."));
            if let Some(inst) = self.active_instance() {
                if ui.button("Открыть папку mods сборки").clicked() {
                    let mdir = inst.dir().join("mods");
                    let _ = std::fs::create_dir_all(&mdir);
                    let _ = open::that(mdir);
                }
            }
        });
        ui.add_space(12.0);
        let q_enc: String = self.port_query.trim().bytes().map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            b' ' => "+".to_owned(),
            _ => format!("%{:02X}", b),
        }).collect();
        let sites = [
            ("ru-minecraft.ru", "ru-minecraft.ru (Каталог Fabric)", "Русскоязычный архив модов. Часто выкладывает сборки с задержкой.",
             if q_enc.is_empty() { "https://ru-minecraft.ru".to_owned() } else { format!("https://ru-minecraft.ru{}", q_enc) }),
            ("minecraft-inside.ru", "minecraft-inside.ru (Каталог модов)", "Крупный каталог с фильтрами по версиям и загрузчикам (Fabric / Forge / NeoForge).",
             if q_enc.is_empty() { "https://minecraft-inside.ru".to_owned() } else { format!("https://minecraft-inside.ru{}", q_enc) }),
            ("metamods.net", "metamods.net (Агрегатор портов — повышенный риск)", "Неофициальные порты модов между загрузчиками. Тщательно проверяйте файлы перед запуском.",
             if q_enc.is_empty() { "https://metamods.net".to_owned() } else { format!("https://metamods.net{}", q_enc) }),
        ];
        for (domain, title, desc, url) in sites {
            let icon_url = format!("https://google.com{}&sz=64", domain);
            egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let mut drew_icon = false;
                    if let Some(src) = self.icons.get_or_fetch(ui.ctx(), &icon_url, &self.proxy_url) {
                        ui.add(egui::Image::new(src).fit_to_exact_size(egui::vec2(36.0, 36.0)).corner_radius(8.0));
                        drew_icon = true;
                    }
                    if !drew_icon {
                        let (ph_rect, _) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                        ui.painter().rect_filled(ph_rect, 8.0, egui::Color32::from_rgb(38, 44, 56));
                        let ch = domain.chars().next().unwrap_or('S').to_uppercase().to_string();
                        ui.painter().text(ph_rect.center(), egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional(16.0), egui::Color32::from_rgb(160, 175, 195));
                    }
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.strong(title);
                        ui.label(egui::RichText::new(desc).weak().small());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Открыть в браузере").clicked() {
                            let _ = open::that(&url);
                            self.status = format!("Открыт внешний каталог: {}", title);
                        }
                    });
                });
            });
            ui.add_space(6.0);
        }
    }

 pub fn render_logs_screen(&mut self, ui: &mut egui::Ui) {
 let mut run_analysis = false;
 ui.horizontal(|ui| {
 if ui.button("Анализировать последний краш").clicked() { run_analysis = true; }
 if self.crash_diagnosis.is_some() && ui.button("Скрыть отчёт").clicked() { self.crash_diagnosis = None; }
 });
 if run_analysis {
 let live_lines: Vec<String> = self.logs.lock().unwrap_or_else(|e| e.into_inner()).entries.iter().map(|e| e.text.clone()).collect();
 let inst_dir = self.active_instance().map(|i| i.dir());
 self.crash_diagnosis = crate::crash_analyzer::analyze_latest(inst_dir.as_deref(), &live_lines);
 if self.crash_diagnosis.is_none() { self.status = "Критических ошибок и краш-репортов не найдено.".to_owned(); }
 }
 if let Some(diag) = self.crash_diagnosis.clone() {
 ui.add_space(6.0);
 egui::Frame::group(ui.style())
 .fill(egui::Color32::from_rgba_unmultiplied(190, 50, 50, 38))
 .stroke(egui::Stroke::new(1.5, egui::Color32::from_rgb(240, 90, 90)))
 .corner_radius(egui::CornerRadius::same(10))
 .show(ui, |ui| {
 ui.horizontal(|ui| {
 ui.colored_label(egui::Color32::from_rgb(255, 115, 115), egui::RichText::new(&diag.title).strong().size(15.0));
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(egui::RichText::new(&diag.source_label).weak().small()); });
 });
 ui.label(&diag.explanation);
 if let Some(ref susp) = diag.suspect {
 ui.colored_label(egui::Color32::from_rgb(255, 205, 90), format!("Подозреваемый модуль / деталь: {}", susp));
 }
 if let (Some(lbl), Some(act)) = (&diag.fix_label, &diag.fix_action) {
 ui.add_space(4.0);
 if ui.add(egui::Button::new(egui::RichText::new(lbl).strong().color(egui::Color32::from_rgb(12, 16, 20))).fill(egui::Color32::from_rgb(27, 217, 106))).clicked() {
 match act {
 crate::crash_analyzer::FixAction::IncreaseRam => {
 if let Some(inst) = self.instances.get_mut(self.selected_instance) {
 let next = (inst.ram_gb.unwrap_or(self.ram_gb) + 2).min(16);
 inst.ram_gb = Some(next);
 let _ = inst.save();
 self.status = format!("ОЗУ сборки «{}» увеличено до {} ГБ.", inst.name, next);
 }
 }
 crate::crash_analyzer::FixAction::SearchMissingMod(m) => { if !m.is_empty() { self.search_query = m.clone(); } self.tab = Tab::Mods; }
 crate::crash_analyzer::FixAction::OpenInstanceMods => { self.tab = Tab::InstMods; }
 crate::crash_analyzer::FixAction::ResetJavaAuto => { self.java_path.clear(); self.status = "Путь Java сброшен на Авто.".to_owned(); }
 crate::crash_analyzer::FixAction::ToggleNvidiaOffload => { self.nvidia_offload = !self.nvidia_offload; }
 }
 }
 }
 });
 ui.add_space(6.0);
 }
 crate::logs::render_logs_tab(ui, &self.logs, &mut self.status);
 }
}
