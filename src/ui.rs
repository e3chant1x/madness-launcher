use crate::api::{self, download_client_by_id, install_fabric_profile, McVersionEntry, ModLoader};

use crate::instances::{self, slugify, Instance};
use crate::{runner, MadnessLauncher, Tab};
use eframe::egui;
use std::sync::Arc;

impl MadnessLauncher {
 pub fn active_instance(&self) -> Option<Instance> {
 self.instances.get(self.selected_instance).cloned()
 }

    pub fn launch_instance(&mut self, inst: &Instance, prefix: &str) {
        self.launch_instance_to_server(inst, prefix, None);
    }

    pub fn launch_instance_to_server(&mut self, inst: &Instance, prefix: &str, server: Option<String>) {
        let ram = inst.ram_gb.unwrap_or(self.ram_gb);
        {
            let mut p = self.progress.lock().unwrap_or_else(|e| e.into_inner());
            p.active = true; p.done = 0; p.total = 0;
            p.message = match &server {
                Some(srv) => format!("{} «{}» -> {}...", prefix, inst.name, srv),
                None => format!("{} «{}»...", prefix, inst.name),
            };
        }
        runner::launch_game_async(inst.mc_version.clone(), inst.mod_loader(), inst.fabric_version.clone(), self.account.clone(), ram, inst.jvm_args.clone(), self.proxy_url.clone(), self.java_path.clone(), inst.dir(), server, Arc::clone(&self.progress), Arc::clone(&self.logs));
    }

 pub fn render_play(&mut self, ui: &mut egui::Ui) {
        let ac_fr = self.vfx.accent();
        egui::Panel::right("friends_discord_panel")
            .resizable(false)
            .default_size(242.0)
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(6, 4)))
            .show(ui, |ui| {
                self.vfx.friends.render_discord_sidebar(ui, ac_fr, &mut self.status);
            });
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

 let list_snap = std::mem::take(&mut self.instances);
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
     let ac = self.vfx.accent();
     card_frame = card_frame
         .stroke(egui::Stroke::new(2.0, ac))
         .fill(egui::Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 20));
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
 .fill(self.active_instance().and_then(|i| self.icons.local_icon_and_color(ui.ctx(), &i.icon_path())).and_then(|(_, c)| c).unwrap_or_else(|| self.vfx.accent()));

 ui.horizontal(|ui| {
 if ui.add_enabled(!is_busy, play_btn).clicked() {
 self.launch_instance(&inst, "Запуск сборки");
 }
 let quick_btn = egui::Button::new(egui::RichText::new("⚡ Быстрый старт").size(15.0).strong())
 .min_size(egui::vec2(165.0, 44.0))
 .corner_radius(egui::CornerRadius::same(10));
 if ui.add_enabled(!is_busy, quick_btn).on_hover_text("Мгновенный запуск последней активной сборки в 1 клик").clicked() {
 self.launch_instance(&inst, "⚡ Быстрый старт");
 }
 });
 }
 

    }
 pub fn render_instances(&mut self, ui: &mut egui::Ui) {
 if self.editing_instance.is_some() {
 crate::instances_grid::render_instances_grid(self, ui);
 return;
 }
 crate::instances_grid::render_instances_grid(self, ui);
 ui.add_space(crate::ui_style::SECTION_GAP);
 let ac = self.vfx.accent();
 crate::ui_style::card(ui, ac, |ui| {
 ui.horizontal(|ui| {
 crate::ui_style::card_header(ui, "✨ Создать новую сборку");
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 if crate::ios_toggle(ui, &mut self.only_releases, "Только релизы").changed() {
 self.selected_idx = 0;
 self.refresh_fabric();
 }
 });
 });
 ui.add_space(crate::ui_style::ITEM_GAP);

 let filtered: Vec<McVersionEntry> = self.mc_versions.iter().filter(|v| !self.only_releases || v.ver_type == "release").cloned().collect();
 let mc_label = filtered.get(self.selected_idx).map(|v| v.id.clone()).unwrap_or_default();

 ui.columns(2, |cols| {
 crate::ui_style::control_row(&mut cols[0], "Название сборки", None, |ui, w| {
 ui.add_sized([w + 30.0, 28.0], egui::TextEdit::singleline(&mut self.new_inst_name).hint_text("Моя сборка..."));
 });
 cols[0].add_space(crate::ui_style::ITEM_GAP);
 crate::ui_style::control_row(&mut cols[0], "Версия Minecraft", None, |ui, w| {
 let prev = self.selected_idx;
 egui::ComboBox::from_id_salt("new_inst_mc_combo").width(w + 30.0).selected_text(&mc_label).show_ui(ui, |ui| {
 for (i, v) in filtered.iter().enumerate() { ui.selectable_value(&mut self.selected_idx, i, &v.id); }
 });
 if prev != self.selected_idx { self.refresh_fabric(); }
 });

 crate::ui_style::control_row(&mut cols[1], "Загрузчик", None, |ui, _| {
 for ld in [ModLoader::Horizon, ModLoader::NeoForge, ModLoader::Fabric, ModLoader::Vanilla] {
 if crate::ui_style::subtab_btn(ui, ld.label(), self.loader == ld, ac).clicked() {
 self.loader = ld;
 self.refresh_fabric();
 }
 }
 });
 cols[1].add_space(crate::ui_style::ITEM_GAP);
 if self.loader == ModLoader::Fabric {
 crate::ui_style::control_row(&mut cols[1], "Версия Fabric", None, |ui, w| {
 let fl_label = self.fabric_loaders.get(self.fabric_idx).map(|f| f.loader.version.clone()).unwrap_or_else(|| "Нет".to_owned());
 egui::ComboBox::from_id_salt("fl_combo").width(w + 30.0).selected_text(fl_label).show_ui(ui, |ui| {
 for (i, f) in self.fabric_loaders.iter().enumerate() { ui.selectable_value(&mut self.fabric_idx, i, &f.loader.version); }
 });
 });
 } else {
 cols[1].allocate_exact_size(egui::vec2(cols[1].available_width(), crate::ui_style::ROW_HEIGHT), egui::Sense::hover());
 }
 });

 ui.add_space(crate::ui_style::SECTION_GAP);
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 if crate::ui_style::accent_btn(ui, "🚀 Создать и скачать ядро сборки", ac).clicked() {
 if let Some(mc) = self.current_mc() {
 let fver = if self.loader == ModLoader::Fabric { self.fabric_loaders.get(self.fabric_idx).map(|f| f.loader.version.clone()) } else { None };
 let inst = Instance { id: slugify(&self.new_inst_name), name: self.new_inst_name.trim().to_owned(), mc_version: mc.id.clone(), loader_name: self.loader.label().to_owned(), fabric_version: fver.clone(), ram_gb: None, jvm_args: String::new(), gc_mode: Default::default(), use_patched_core: false, enable_profiler: false };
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
 });
 });
 }

 pub fn render_instance_editor(&mut self, ui: &mut egui::Ui, idx: usize) {
 let mut inst = self.instances[idx].clone();
 let ac = self.vfx.accent();
 ui.horizontal(|ui| {
 if crate::ui_style::subtab_btn(ui, "← Назад к сборкам", false, ac).clicked() {
 self.editing_instance = None;
 return;
 }
 ui.add_space(6.0);
 ui.heading(format!("Настройка сборки: {}", inst.name));
 });
 ui.add_space(crate::ui_style::SECTION_GAP);

 crate::ui_style::card(ui, ac, |ui| {
 crate::ui_style::card_header(ui, "📦 Основные параметры и экспорт");
 crate::ui_style::control_row(ui, "Название сборки", None, |ui, w| {
 if ui.add(egui::Button::new("📂 Папка").min_size(egui::vec2(86.0, 28.0))).clicked() { let _ = open::that(inst.dir()); }
 ui.add_sized([w + 40.0, 28.0], egui::TextEdit::singleline(&mut inst.name));
 });
 ui.add_space(crate::ui_style::ITEM_GAP);

 crate::ui_style::control_row(ui, "Иконка сборки (PNG/JPG/WEBP)", None, |ui, w| {
 if inst.icon_path().is_file() && ui.add(egui::Button::new("Сбросить").min_size(egui::vec2(76.0, 28.0))).clicked() {
 let _ = std::fs::remove_file(inst.icon_path());
 self.icons.invalidate_local(ui.ctx(), &inst.icon_path());
 self.status = "Иконка сборки сброшена.".to_owned();
 }
 if ui.add(egui::Button::new("Применить").min_size(egui::vec2(86.0, 28.0))).clicked() {
 let src_p = std::path::Path::new(self.inst_icon_input.trim());
 if src_p.is_file() {
 let _ = std::fs::create_dir_all(inst.dir());
 if std::fs::copy(src_p, inst.icon_path()).is_ok() {
 self.icons.invalidate_local(ui.ctx(), &inst.icon_path());
 self.status = "Иконка сборки обновлена.".to_owned();
 }
 } else { self.status = "Ошибка: файл картинки не найден.".to_owned(); }
 }
 ui.add_sized([w + 40.0, 28.0], egui::TextEdit::singleline(&mut self.inst_icon_input).hint_text("/home/.../icon.png"));
 });
 ui.add_space(crate::ui_style::ITEM_GAP);

 crate::ui_style::control_row(ui, "Контент и экспорт .mrpack", None, |ui, _| {
 if ui.add(egui::Button::new("📤 Экспорт .mrpack").min_size(egui::vec2(140.0, 28.0))).clicked() {
 match crate::mrpack_export::export_instance_mrpack(&inst, &self.mrpack_ver_input) {
 Ok(p) => { if let Some(parent) = p.parent() { let _ = open::that(parent); } self.status = format!("Экспортировано: {}", p.display()); }
 Err(e) => self.status = format!("Ошибка экспорта: {}", e),
 }
 }
 ui.add_sized([70.0, 28.0], egui::TextEdit::singleline(&mut self.mrpack_ver_input).hint_text("1.0.0"));
 if ui.add(egui::Button::new("➕ Modrinth").min_size(egui::vec2(105.0, 28.0))).clicked() { self.tab = Tab::Mods; }
 if ui.add(egui::Button::new("🧩 Моды").min_size(egui::vec2(85.0, 28.0))).clicked() { self.tab = Tab::InstMods; }
 });
 ui.add_space(crate::ui_style::ITEM_GAP);

 let mut use_custom_ram = inst.ram_gb.is_some();
 crate::ui_style::toggle_row(ui, &mut use_custom_ram, "Индивидуальная память ОЗУ для этой сборки", None);
 if use_custom_ram != inst.ram_gb.is_some() {
 inst.ram_gb = if use_custom_ram { Some(self.ram_gb) } else { None };
 self.instances[idx] = inst.clone();
 let _ = inst.save();
 }
 if let Some(ref mut r) = inst.ram_gb {
 ui.add_space(crate::ui_style::ITEM_GAP);
 crate::ui_style::control_row(ui, "ОЗУ сборки (ГБ)", None, |ui, w| {
 if crate::ui_style::accent_slider_u32(ui, r, 2..=16, w + 40.0, ac, " ГБ") {
 self.instances[idx].ram_gb = Some(*r);
 let _ = self.instances[idx].save();
 }
 });
 }
 ui.add_space(crate::ui_style::ITEM_GAP);
 crate::ui_style::control_row(ui, "Флаги JVM", None, |ui, w| {
 ui.add_sized([w + 140.0, 28.0], egui::TextEdit::singleline(&mut inst.jvm_args).hint_text("-XX:+UseG1GC"));
 });
 });

 ui.add_space(crate::ui_style::SECTION_GAP);
 ui.columns(2, |cols| {
 crate::ui_style::card(&mut cols[0], ac, |ui| {
 crate::ui_style::card_header(ui, "⚙ Версия ядра и загрузчика");
 let filtered: Vec<McVersionEntry> = self.mc_versions.iter().filter(|v| !self.only_releases || v.ver_type == "release").cloned().collect();
 let mc_label = filtered.get(self.selected_idx).map(|v| v.id.clone()).unwrap_or_else(|| inst.mc_version.clone());
 crate::ui_style::control_row(ui, "Версия MC", None, |ui, w| {
 let prev = self.selected_idx;
 egui::ComboBox::from_id_salt("edit_mc_combo").width(w).selected_text(&mc_label).show_ui(ui, |ui| {
 for (i, v) in filtered.iter().enumerate() { ui.selectable_value(&mut self.selected_idx, i, &v.id); }
 });
 if prev != self.selected_idx { self.refresh_fabric(); }
 });
 ui.add_space(crate::ui_style::ITEM_GAP);
 crate::ui_style::control_row(ui, "Загрузчик", None, |ui, _| {
 for ld in [ModLoader::Horizon, ModLoader::NeoForge, ModLoader::Fabric, ModLoader::Vanilla] {
 if crate::ui_style::subtab_btn(ui, ld.label(), self.loader == ld, ac).clicked() { self.loader = ld; self.refresh_fabric(); }
 }
 });
 if self.loader == ModLoader::Fabric {
 ui.add_space(crate::ui_style::ITEM_GAP);
 crate::ui_style::control_row(ui, "Версия Fabric", None, |ui, w| {
 let fl_label = self.fabric_loaders.get(self.fabric_idx).map(|f| f.loader.version.clone()).unwrap_or_else(|| "Нет".to_owned());
 egui::ComboBox::from_id_salt("edit_fl_combo").width(w).selected_text(fl_label).show_ui(ui, |ui| {
 for (i, f) in self.fabric_loaders.iter().enumerate() { ui.selectable_value(&mut self.fabric_idx, i, &f.loader.version); }
 });
 });
 }
 let has_mods = std::fs::read_dir(inst.dir().join("mods")).map(|rd| rd.flatten().any(|e| e.file_name().to_string_lossy().ends_with(".jar"))).unwrap_or(false);
 let ver_changed = self.current_mc().map(|m| m.id != inst.mc_version).unwrap_or(false);
 if has_mods && ver_changed {
 ui.add_space(crate::ui_style::ITEM_GAP);
 ui.colored_label(egui::Color32::from_rgb(255, 200, 70), "Моды могут не работать, обновите их вручную во вкладке «Моды сборки».");
 }
 ui.add_space(crate::ui_style::SECTION_GAP);
 if crate::ui_style::accent_btn(ui, "💾 Сохранить настройки сборки", ac).clicked() {
 if let Some(mc) = self.current_mc() {
 inst.mc_version = mc.id.clone();
 inst.loader_name = self.loader.label().to_owned();
 inst.fabric_version = if self.loader == ModLoader::Fabric { self.fabric_loaders.get(self.fabric_idx).map(|f| f.loader.version.clone()) } else { None };
 let prog_e = Arc::clone(&self.progress);
 let px_e = self.proxy_url.clone();
 let mc_e = inst.mc_version.clone();
 let fl_e = inst.fabric_version.clone();
 { let mut p = prog_e.lock().unwrap_or_else(|e| e.into_inner()); p.active = true; p.done = 0; p.total = 0; p.message = format!("Обновление ядра MC {}...", mc_e); }
 std::thread::spawn(move || {
 let res = download_client_by_id(&mc_e, &px_e).and_then(|mut msg| {
 if let Some(ref fl) = fl_e { let fm = install_fabric_profile(&mc_e, fl, &px_e)?; msg = format!("{} + {}", msg, fm); }
 Ok(format!("Ядро обновлено: {}", msg))
 });
 if let Ok(mut p) = prog_e.lock() { p.active = false; p.message = match res { Ok(m) => m, Err(e) => format!("Ошибка ядра: {}", e) }; }
 });
 }
 if let Err(e) = inst.save() { self.status = format!("Ошибка сохранения: {}", e); }
 else { self.instances[idx] = inst; self.status = "Настройки сборки сохранены!".to_owned(); self.editing_instance = None; }
 }
 });
 crate::java_panel::render_java_sidebar(&mut cols[1], &mut self.java_path, &self.java_installer, &self.proxy_url, &mut self.status, ac);
 });
 }
 pub fn render_inst_mods(&mut self, ui: &mut egui::Ui) {
 let Some(inst) = self.active_instance() else {
 ui.label("Сначала выбери сборку во вкладке «Играть»!");
 return;
 };
 let ac = self.vfx.accent();

 let manifest = crate::mod_versions::load_manifest(&inst.dir());
 let mut files: Vec<_> = std::fs::read_dir(inst.dir().join("mods"))
 .into_iter().flatten().flatten()
 .filter(|e| {
 let n = e.file_name().to_string_lossy().into_owned();
 n.ends_with(".jar") || n.ends_with(".jar.disabled")
 })
 .collect();
 files.sort_by_key(|e| e.file_name());

 let mut state_sig = format!("{}:{}:", inst.id, files.len());
 for f in &files { state_sig.push_str(&f.file_name().to_string_lossy()); state_sig.push(';'); }
 if self.inst_conflicts_key != state_sig {
 self.inst_conflicts = crate::conflict_solver::analyze_instance_mods(&inst.dir(), &inst.mc_version);
 self.inst_conflicts_key = state_sig;
 }

 let (upd_busy, upd_list) = {
 let mut ust = self.mod_updater.lock().unwrap_or_else(|e| e.into_inner());
 if let Some(msg) = ust.status.take() { self.status = msg; self.inst_conflicts_key.clear(); }
 (ust.busy, ust.updates.clone())
 };
 if upd_busy { ui.ctx().request_repaint(); }

 crate::ui_style::card(ui, ac, |ui| {
 ui.horizontal(|ui| {
 ui.heading(format!("🧩 Моды сборки: {}", inst.name));
 crate::ui_style::badge(ui, &format!("MC {} • {}", inst.mc_version, inst.loader_name), ac);
 crate::ui_style::badge(ui, &format!("Файлов: {} (Modrinth: {})", files.len(), manifest.len()), egui::Color32::from_rgb(160, 185, 210));
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 if crate::ui_style::glass_btn(ui, "📂 Папка mods", ac, 118.0).clicked() {
 let d = inst.dir().join("mods");
 let _ = std::fs::create_dir_all(&d);
 let _ = open::that(d);
 }
 if crate::ui_style::glass_btn(ui, "🔄 Граф", ac, 82.0).clicked() {
 self.inst_conflicts_key.clear();
 }
 if ui.add_enabled_ui(!upd_busy, |ui| crate::ui_style::glass_btn(ui, "🔍 Обновления", ac, 118.0)).inner.clicked() {
 crate::mod_updater::spawn_check_updates(Arc::clone(&self.mod_updater), self.api_host.clone(), inst.clone(), self.proxy_url.clone());
 }
 if !upd_list.is_empty() && ui.add_enabled_ui(!upd_busy, |ui| crate::ui_style::accent_btn(ui, &format!("⬆ Обновить ({})", upd_list.len()), ac)).inner.clicked() {
 crate::mod_updater::spawn_apply_all_updates(Arc::clone(&self.mod_updater), inst.clone(), upd_list.clone(), self.proxy_url.clone());
 }
 if upd_busy { ui.spinner(); }
 });
 });
 ui.add_space(6.0);
 if !upd_list.is_empty() {
 let preview: Vec<String> = upd_list.iter().take(6).map(|u| format!("{} ({} -> {})", u.title, u.current_ver, u.new_version.version_number)).collect();
 ui.colored_label(egui::Color32::from_rgb(130, 255, 180), format!("Доступны обновления: {}", preview.join(", ")));
 }
 if self.inst_conflicts.is_empty() {
 ui.colored_label(ac, "✓ Граф зависимостей чист: конфликтов версий и циклов не обнаружено.");
 }
 });
 ui.add_space(10.0);

 // Компактные карточки конфликтов зависимостей
 if !self.inst_conflicts.is_empty() {
 for c in self.inst_conflicts.clone() {
 egui::Frame::NONE
 .fill(egui::Color32::from_rgba_unmultiplied(180, 42, 42, 26))
 .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(240, 85, 85, 130)))
 .corner_radius(egui::CornerRadius::same(8))
 .inner_margin(egui::Margin::symmetric(12, 7))
 .show(ui, |ui| {
 ui.set_width(ui.available_width());
 ui.horizontal(|ui| {
 ui.vertical(|ui| {
 ui.colored_label(egui::Color32::from_rgb(255, 120, 120), egui::RichText::new(&c.summary).small().strong());
 ui.label(egui::RichText::new(&c.detail).small().weak());
 });
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 if crate::ui_style::glass_btn(ui, "Удалить", egui::Color32::from_rgb(240, 85, 85), 74.0).clicked() {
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
 if crate::ui_style::glass_btn(ui, "Откл.", ac, 64.0).clicked() {
 let src_p = inst.dir().join("mods").join(&c.culprit_filename);
 let dst_p = inst.dir().join("mods").join(format!("{}.disabled", c.culprit_filename));
 if std::fs::rename(&src_p, &dst_p).is_ok() { self.inst_conflicts_key.clear(); self.status = format!("Мод «{}» отключён.", c.culprit_name); }
 }
 if crate::ui_style::glass_btn(ui, &format!("Найти {}", c.target_mod_id), ac, 95.0).clicked() {
 self.search_query = c.target_mod_id.clone();
 self.tab = Tab::Mods;
 self.status = format!("Открыт поиск «{}».", c.target_mod_id);
 }
 });
 });
 });
 ui.add_space(5.0);
 }
 ui.add_space(6.0);
 }

 egui::ScrollArea::vertical().show(ui, |ui| {
 for entry in files {
 let path = entry.path();
 let name = entry.file_name().to_string_lossy().into_owned();
 let enabled = name.ends_with(".jar");
 let clean_name = name.trim_end_matches(".disabled").to_owned();

 crate::ui_style::sub_card_themed(ui, ac, |ui| {
 ui.horizontal(|ui| {
 if let Some(meta) = manifest.get(&clean_name) {
 ui.label(if enabled { egui::RichText::new(&clean_name).strong() } else { egui::RichText::new(format!("{} (откл.)", clean_name)).weak() });
 crate::ui_style::badge(ui, &meta.version_number, if enabled { ac } else { egui::Color32::GRAY });
 } else {
 ui.label(if enabled { egui::RichText::new(&clean_name) } else { egui::RichText::new(format!("{} (откл.)", clean_name)).weak() });
 }

 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 if crate::ui_style::danger_icon_btn(ui, 27.0).on_hover_text("Удалить мод").clicked() {
 let _ = std::fs::remove_file(&path);
 let mut mf = crate::mod_versions::load_manifest(&inst.dir());
 if mf.remove(&clean_name).is_some() { let _ = crate::mod_versions::save_manifest(&inst.dir(), &mf); }
 }
 let toggle_lbl = if enabled { "Вкл" } else { "Выкл" };
 let toggle_col = if enabled { ac } else { egui::Color32::from_rgb(28, 34, 46) };
 let txt_col = if enabled { egui::Color32::from_rgb(12, 16, 20) } else { egui::Color32::from_rgb(190, 200, 215) };
 if ui.add(egui::Button::new(egui::RichText::new(toggle_lbl).strong().color(txt_col)).fill(toggle_col).corner_radius(egui::CornerRadius::same(7)).min_size(egui::vec2(64.0, 27.0))).clicked() {
 let np = if enabled { path.with_extension("jar.disabled") } else { path.with_file_name(&clean_name) };
 let _ = std::fs::rename(&path, np);
 }

 if let Some(meta) = manifest.get(&clean_name).cloned() {
 let cache_key = format!("{}:{}:{}", meta.project_id, inst.mc_version, inst.loader_name);
 if let Some(ver_list) = self.mod_versions_cache.get(&cache_key).cloned() {
 egui::ComboBox::from_id_salt(format!("ver_{}", clean_name)).selected_text(&meta.version_number).width(130.0).show_ui(ui, |ui| {
 for rv in &ver_list {
 let is_cur = rv.id == meta.version_id;
 if ui.selectable_label(is_cur, format!("{} ({})", rv.version_number, rv.name)).clicked() && !is_cur {
 self.status = match crate::mod_versions::switch_mod_version(&inst, &clean_name, &meta.project_id, &meta.title, rv, &self.proxy_url) {
 Ok(msg) => msg, Err(e) => format!("{}", e),
 };
 }
 }
 });
 } else if crate::ui_style::glass_btn(ui, "Версии", ac, 86.0).on_hover_text("Загрузить версии с Modrinth").clicked() {
 match crate::mod_versions::fetch_compatible_versions(&self.api_host, &meta.project_id, &inst.mc_version, inst.mod_loader(), &self.proxy_url) {
 Ok(list) => { self.status = format!("Загружено версий: {}", list.len()); self.mod_versions_cache.insert(cache_key, list); }
 Err(e) => self.status = format!("{}", e),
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
 pub fn render_settings(&mut self, ui: &mut egui::Ui) {
     crate::settings_ui::render_settings_panel(self, ui);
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
                    ui.allocate_ui(egui::vec2((ui.available_width() - 246.0).max(320.0), ui.available_height()), |ui| {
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
 if let Some(ref ai) = self.active_instance() { self.vfx.diary.scan_crash_for_quest(ai); } let ac_d = self.vfx.accent(); self.vfx.diary.render_quest_and_diary(ui, ac_d); ui.add_space(6.0); if ui.button("Анализировать последний краш").clicked() { run_analysis = true; }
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
 if ui.add(egui::Button::new(egui::RichText::new(lbl).strong().color(egui::Color32::from_rgb(12, 16, 20))).fill(self.vfx.accent())).clicked() {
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

 pub fn render_graph(&mut self, ui: &mut egui::Ui) {
     ui.horizontal(|ui| {
         ui.heading("Живой граф зависимостей сборки");
         if let Some(inst) = self.active_instance() {
             if self.dep_graph.instance_id != inst.id || ui.button("Обновить").clicked() {
                 let nodes = crate::conflict_solver::build_mod_graph(&inst.dir());
                 self.dep_graph.rebuild(&inst.id, &inst.dir(), nodes, ui.max_rect().center());
             }
         }
     });
     ui.add_space(6.0);
     let manifest = self.active_instance().map(|i| crate::mod_versions::load_manifest(&i.dir())).unwrap_or_default();
     let ac_g = self.vfx.accent(); self.dep_graph.render(ui, &manifest, &mut self.icons, ac_g);
 }

 pub fn render_tools(&mut self, ui: &mut egui::Ui) {
     ui.heading("Инженерный отсек: Локальный сервер & 3D Schematic");
     ui.add_space(6.0);
     let (srv_run, srv_busy, srv_status, srv_logs, mut port, mut online, mut motd) = {
         let st = self.local_srv.lock().unwrap_or_else(|e| e.into_inner());
         (st.running, st.busy, st.status.clone(), st.logs.clone(), st.port, st.online_mode, st.motd.clone())
     };
     if srv_busy || srv_run { ui.ctx().request_repaint(); }

     egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
         ui.horizontal(|ui| {
             ui.strong("Встроенный сервер Minecraft");
             ui.label(egui::RichText::new(format!("• {}", srv_status)).color(if srv_run { self.vfx.accent() } else { egui::Color32::GRAY }));
         });
         ui.horizontal(|ui| {
             ui.label("Порт:");
             ui.add(egui::DragValue::new(&mut port).range(1024..=65535));
             crate::ios_toggle(ui, &mut online, "Online-mode (лицензия)");
             ui.label("MOTD:");
             ui.add(egui::TextEdit::singleline(&mut motd).desired_width(180.0));
             if !srv_run {
                 if ui.add_enabled(!srv_busy, egui::Button::new("▶ Поднять сервер")).clicked() {
                     let mc = self.active_instance().map(|i| i.mc_version).unwrap_or_else(|| "1.21.4".to_owned());
                     crate::local_server::spawn_start_server(Arc::clone(&self.local_srv), mc, self.ram_gb, self.proxy_url.clone());
                 }
             } else if ui.button("⏹ Остановить").clicked() {
                 self.local_srv.lock().unwrap_or_else(|e| e.into_inner()).stop();
             }
         });
         {
             let mut st = self.local_srv.lock().unwrap_or_else(|e| e.into_inner());
             st.port = port; st.online_mode = online; st.motd = motd;
         }
         if !srv_logs.is_empty() {
             egui::ScrollArea::vertical().max_height(85.0).stick_to_bottom(true).show(ui, |ui| {
                 for line in srv_logs.iter().rev().take(15).rev() {
                     ui.label(egui::RichText::new(line).monospace().size(11.0));
                 }
             });
         }
     });

     ui.add_space(8.0);
     ui.horizontal(|ui| {
         ui.strong("3D NBT / Schematic Вьюер:");
         ui.add(egui::TextEdit::singleline(&mut self.schem_view.path_input).hint_text("/путь/к/постройке.schem или .schematic").desired_width(300.0));
         if ui.button("Загрузить 3D").clicked() {
             let p = std::path::Path::new(self.schem_view.path_input.trim());
             match crate::schematic_viewer::load_schematic_file(p) {
                 Ok(m) => { self.schem_view.model = Some(m); self.schem_view.error = None; }
                 Err(e) => { self.schem_view.error = Some(e); }
             }
         }
         if let Some(ref err) = self.schem_view.error {
             ui.colored_label(egui::Color32::from_rgb(255, 95, 95), err);
         }
     });
     ui.add_space(4.0);
     crate::schematic_viewer::render_3d_viewport(ui, &mut self.schem_view);
 }

 pub fn render_launch_screen(&mut self, ui: &mut egui::Ui) {
        let ac_fr = self.vfx.accent();
        egui::Panel::right("friends_discord_panel_main")
            .resizable(false)
            .default_size(242.0)
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(6, 4)))
            .show(ui, |ui| {
                self.vfx.friends.render_discord_sidebar(ui, ac_fr, &mut self.status);
            });
     let is_busy = self.progress.lock().unwrap_or_else(|e| e.into_inner()).active;
     let act = crate::panorama::render_panorama(ui, &mut self.panorama, &self.instances, self.selected_instance, is_busy, &self.icons, &mut self.vfx, &self.proxy_url);
     match act {
         crate::panorama::PanoramaAction::Launch => {
             if let Some(inst) = self.active_instance() {
                 let _ = crate::backup::create_snapshot(&inst.dir(), "pre_launch");
                 self.launch_instance(&inst, "Запуск сборки");
             }
         }
         crate::panorama::PanoramaAction::LaunchServer(srv) => {
             if let Some(inst) = self.active_instance() {
                 let _ = crate::backup::create_snapshot(&inst.dir(), "pre_launch");
                 self.launch_instance_to_server(&inst, "Подключение", Some(srv));
             }
         }
         crate::panorama::PanoramaAction::PrevInstance if !self.instances.is_empty() => {
             self.selected_instance = if self.selected_instance == 0 { self.instances.len() - 1 } else { self.selected_instance - 1 };
         }
         crate::panorama::PanoramaAction::NextInstance if !self.instances.is_empty() => {
             self.selected_instance = (self.selected_instance + 1) % self.instances.len();
         }
         crate::panorama::PanoramaAction::OpenEditor => {
             self.editing_instance = Some(self.selected_instance);
             self.tab = Tab::Instances;
         }
         crate::panorama::PanoramaAction::CreateNew => {
             self.tab = Tab::Instances;
         }
         crate::panorama::PanoramaAction::ToggleCorePatch => {
             if let Some(inst) = self.instances.get_mut(self.selected_instance) {
                 inst.use_patched_core = !inst.use_patched_core;
                 let _ = inst.save();
                 self.status = if inst.use_patched_core { "⚡ Патч ядра ВКЛЮЧЕН".to_owned() } else { "📦 Патч ядра ВЫКЛЮЧЕН (Vanilla)".to_owned() };
             }
         }
         crate::panorama::PanoramaAction::ToggleProfiler => {
             if let Some(inst) = self.instances.get_mut(self.selected_instance) {
                 inst.enable_profiler = !inst.enable_profiler;
                 let _ = inst.save();
                 self.status = if inst.enable_profiler { "🔬 JFR + GC профилирование ВКЛЮЧЕНО".to_owned() } else { "🔬 JFR профилирование ВЫКЛЮЧЕНО".to_owned() };
             }
         }
         _ => {}
     }
 }
}
