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
 if let Some((pt, list, total)) = st.search_out.take() {
 self.cat_total.insert(pt.clone(), total);
 match pt.as_str() {
 "mod"=> self.mod_results = list,
 "resourcepack"=> self.rp_results = list,
 "shader"=> self.shader_results = list,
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
 "resourcepack"=> "resourcepacks",
 "shader"=> "shaderpacks",
 _ => "mods",
 };
 let no_loader_filter = ptype == "resourcepack"|| ptype == "shader";
 let (cat_title, cat_desc) = match ptype {
     "modpack" => ("Каталог модпаков Modrinth", "Готовые сборки — устанавливаются как отдельный профиль в 1 клик"),
     "resourcepack" => ("Ресурспаки Modrinth", "Текстуры и модели для активной сборки"),
     "shader" => ("Шейдеры Modrinth", "Освещение и графика (Iris / OptiFine) для активной сборки"),
     _ => ("Каталог модов Modrinth", "Поиск совместимых модов с автоустановкой зависимостей"),
 };
 let ac_cat = self.vfx.accent();

        egui::Frame::NONE
            .fill(egui::Color32::from_rgba_unmultiplied(255, 255, 255, 15))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 30)))
            .corner_radius(egui::CornerRadius::same(255))
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let tabs = [
                        (crate::Tab::Mods, "Моды"),
                        (crate::Tab::Modpacks, "Модпаки"),
                        (crate::Tab::ResourcePacks, "Ресурспаки"),
                        (crate::Tab::Shaders, "Шейдеры"),
                    ];
                    for (t_item, lbl) in tabs {
                        let is_sel = self.tab == t_item;
                        let (r, resp) = ui.allocate_exact_size(egui::vec2(104.0, 28.0), egui::Sense::click());
                        if is_sel {
                            crate::ui_style::paint_true_ios_glass(ui.painter(), r, 255, 0.75);
                        } else if resp.hovered() {
                            ui.painter().rect_filled(r, egui::CornerRadius::same(255), egui::Color32::from_rgba_unmultiplied(255, 255, 255, 16));
                        }
                        let col = if is_sel { egui::Color32::WHITE } else { egui::Color32::from_rgba_unmultiplied(255, 255, 255, 145) };
                        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, lbl, egui::FontId::proportional(12.5), col);
                        if resp.clicked() { self.tab = t_item; }
                    }
                });
            });
        ui.add_space(8.0);

 crate::ui_style::card(ui, ac_cat, |ui| {
         ui.horizontal(|ui| {
             ui.vertical(|ui| {
                 ui.heading(cat_title);
                 ui.label(egui::RichText::new(cat_desc).small().weak());
             });
             
         });
     });
 ui.add_space(6.0);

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

 let ac = self.vfx.accent();
 crate::ui_style::card(ui, ac, |ui| {
         ui.horizontal_wrapped(|ui| {
             if ptype != "modpack" {
                 ui.colored_label(ac, egui::RichText::new(format!("◆ Modrinth • {}", target_label)).strong());
                 ui.separator();
             }
             crate::ios_toggle(ui, &mut self.filter_by_selected, format!("Совместимость: {} ({})", target_gv.as_deref().unwrap_or("-"), target_ld.label()))
                 .on_hover_text("Показывать только моды/паки, совместимые с версией Minecraft и загрузчиком активной сборки.");
         });
     });
 ui.add_space(4.0);

 let mut trigger_search: Option<usize> = None;
 ui.horizontal(|ui| {
 let query = match ptype {
 "mod"=> &mut self.search_query,
 "resourcepack"=> &mut self.rp_query,
 "shader"=> &mut self.shader_query,
 _ => &mut self.pack_query,
 };
 let inp = ui.add(egui::TextEdit::singleline(query).desired_width(280.0).hint_text("🔍 Поиск модов, сборок, шейдеров..."));
 let sort_label = match self.cat_sort.as_str() {
 "relevance" => "По релевантности",
 "updated" => "Недавно обновлённые",
 "newest" => "Новые",
 _ => "По популярности",
 };
 let prev_sort = self.cat_sort.clone();
 egui::ComboBox::from_id_salt(("sort_combo", ptype)).selected_text(sort_label).width(155.0).show_ui(ui, |ui| {
 ui.selectable_value(&mut self.cat_sort, "downloads".to_owned(), "По популярности");
 ui.selectable_value(&mut self.cat_sort, "relevance".to_owned(), "По релевантности");
 ui.selectable_value(&mut self.cat_sort, "updated".to_owned(), "Недавно обновлённые");
 ui.selectable_value(&mut self.cat_sort, "newest".to_owned(), "Новые");
 });
 if prev_sort != self.cat_sort && !is_cat_busy {
 trigger_search = Some(0);
 }
 if ui.add_enabled(!is_cat_busy, egui::Button::new("Найти")).clicked() || (!is_cat_busy && inp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
 trigger_search = Some(0);
 }
 if is_cat_busy { ui.spinner(); }
 });
 ui.separator();

 let mut items = match ptype {
 "mod"=> self.mod_results.clone(),
 "resourcepack"=> self.rp_results.clone(),
 "shader"=> self.shader_results.clone(),
 _ => self.pack_results.clone(),
 };
 let q_now = match ptype { "mod" => &self.search_query, "resourcepack" => &self.rp_query, "shader" => &self.shader_query, _ => &self.pack_query };
 if !q_now.trim().is_empty() {
     items.sort_by_key(|it| std::cmp::Reverse(crate::qol::fuzzy_score(q_now, &it.title).unwrap_or(-1000)));
 }
 const MODRINTH_WEB_HOST: &str = "modrinth.com";
 let web_host = MODRINTH_WEB_HOST;
 let installed_ids: std::collections::HashSet<String> = if ptype == "mod"{
 if let Some(ref inst) = active_inst {
 crate::mod_versions::load_manifest(&inst.dir()).into_values().map(|e| e.project_id).collect()
 } else {
 std::collections::HashSet::new()
 }
 } else {
 std::collections::HashSet::new()
 };

 let list_h = (ui.available_height() - 42.0).max(160.0);
 egui::ScrollArea::vertical().max_height(list_h).show(ui, |ui| {
 for item in &items {
 let dom_col = item.icon_url.as_deref().and_then(|u| self.icons.dominant_color(u));
 let mut card_frame = egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10));
 if let Some(c) = dom_col {
 card_frame = card_frame
 .stroke(egui::Stroke::new(1.5, c))
 .fill(egui::Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 14));
 }
 card_frame.show(ui, |ui| {
 ui.set_width((ui.available_width() - 6.0).max(200.0));
 ui.horizontal(|ui| {
 let icon_src = item.icon_url.as_deref().and_then(|u| self.icons.get_or_fetch(ui.ctx(), u, &self.proxy_url));
 let ch = item.title.chars().next().unwrap_or('M').to_uppercase().to_string();
 crate::vfx::glowing_icon(ui, &mut self.vfx, icon_src, &ch, 48.0, dom_col);
 let text_max_w = (ui.available_width() - 220.0).max(160.0);
 ui.allocate_ui_with_layout(egui::vec2(text_max_w, 54.0), egui::Layout::top_down(egui::Align::Min), |ui| {
 ui.set_max_width(text_max_w);
 ui.horizontal(|ui| {
 let title_btn = egui::Button::new(egui::RichText::new(&item.title).size(14.5).strong().color(egui::Color32::from_rgb(100, 220, 255))).frame(false);
 if ui.add(title_btn).clicked() {
 let _ = open::that(format!("{}://{}/{}/{}", "https", web_host, item.project_type, item.slug));
 }
 let dl_str = if item.downloads >= 1_000_000 { format!("⬇ {:.1}M", item.downloads as f64 / 1_000_000.0) }
     else if item.downloads >= 1_000 { format!("⬇ {:.1}K", item.downloads as f64 / 1_000.0) }
     else { format!("⬇ {}", item.downloads) };
 crate::ui_style::badge(ui, &dl_str, ac);
 });
 ui.add(egui::Label::new(egui::RichText::new(&item.description).small().color(egui::Color32::from_rgb(195, 202, 215))).wrap());
 });

 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 let cache_key = format!("cat:{}:{}:{}", item.project_id, gv_opt.unwrap_or("any"), ld_opt.label());
 let cached_vers = self.mod_versions_cache.get(&cache_key).cloned();
 let sel_ver_idx = *self.selected_catalog_ver.get(&cache_key).unwrap_or(&0);
 let chosen_ver = cached_vers.as_ref().and_then(|v| v.get(sel_ver_idx)).cloned();

 if ptype == "modpack"{
 let is_busy = self.progress.lock().unwrap_or_else(|e| e.into_inner()).active;
 if ui.add_enabled(!is_busy, egui::Button::new(egui::RichText::new("✨ Установить").strong().color(egui::Color32::from_rgb(12, 16, 20))).fill(ac).corner_radius(egui::CornerRadius::same(7))).clicked() {
 {
 let mut p = self.progress.lock().unwrap_or_else(|e| e.into_inner());
 p.active = true; p.done = 0; p.total = 0;
 p.message = format!("Подготовка сборки «{}»...", item.title);
 }
 mrpack::install_modpack_async(self.api_host.clone(), item.clone(), gv_opt.map(|s| s.to_owned()), ld_opt, chosen_ver.map(|v| v.id), self.proxy_url.clone(), Arc::clone(&self.progress));
 }
 } else if {
 let is_inst = installed_ids.contains(&item.project_id);
 let btn = if is_inst {
     egui::Button::new(egui::RichText::new("✓ Установлен").strong().color(ac)).fill(egui::Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 28)).stroke(egui::Stroke::new(1.0, ac)).corner_radius(egui::CornerRadius::same(7))
 } else {
     egui::Button::new(egui::RichText::new("⬇ Скачать").strong().color(egui::Color32::from_rgb(12, 16, 20))).fill(ac).corner_radius(egui::CornerRadius::same(7))
 };
 ui.add_enabled(!is_cat_busy, btn).clicked()
 } {
 catalog_async::spawn_download(Arc::clone(&self.catalog_task), self.api_host.clone(), item.clone(), chosen_ver, gv_opt.map(str::to_owned), ld_opt, self.proxy_url.clone(), target_dir.clone(), ptype == "mod");
 }

 {
 if let Some(ref ver_list) = cached_vers {
 let cur_lbl = ver_list.get(sel_ver_idx).map(|v| v.version_number.as_str()).unwrap_or("Авто");
 egui::ComboBox::from_id_salt(&cache_key).selected_text(cur_lbl).width(95.0).show_ui(ui, |ui| {
 for (i, rv) in ver_list.iter().enumerate() {
 if ui.selectable_label(i == sel_ver_idx, format!("{} ({})", rv.version_number, rv.name)).clicked() {
 self.selected_catalog_ver.insert(cache_key.clone(), i);
 }
 }
 });
 } else if ui.add_enabled(!is_cat_busy, egui::Button::new("Версии").small()).on_hover_text("Загрузить список всех доступных версий файла с Modrinth").clicked() {
 catalog_async::spawn_fetch_versions(Arc::clone(&self.catalog_task), self.api_host.clone(), cache_key, item.project_id.clone(), item.title.clone(), gv_opt.map(str::to_owned), ld_opt, self.proxy_url.clone());
 }
 }
 });
 });
 });
 ui.add_space(6.0);
 }
 });

 let cur_page = *self.cat_page.get(ptype).unwrap_or(&0);
 let total_hits = *self.cat_total.get(ptype).unwrap_or(&items.len());
 let total_pages = (total_hits.max(1) + 19) / 20;
 if !items.is_empty() || cur_page > 0 {
 ui.add_space(6.0);
 ui.horizontal(|ui| {
 if ui.add_enabled(!is_cat_busy && cur_page > 0, egui::Button::new("← Назад")).clicked() {
 trigger_search = Some(cur_page.saturating_sub(1));
 }
 ui.label(egui::RichText::new(format!("Страница {} из {}  (всего: {})", cur_page + 1, total_pages.max(cur_page + 1), total_hits)).strong());
 let has_next = (cur_page + 1) * 20 < total_hits || items.len() == 20;
 if ui.add_enabled(!is_cat_busy && has_next, egui::Button::new("Вперёд →")).clicked() {
 trigger_search = Some(cur_page + 1);
 }
 });
 }

 if let Some(next_page) = trigger_search {
 self.cat_page.insert(ptype.to_owned(), next_page);
 let q = match ptype {
 "mod"=> self.search_query.clone(),
 "resourcepack"=> self.rp_query.clone(),
 "shader"=> self.shader_query.clone(),
 _ => self.pack_query.clone(),
 };
 self.status = format!("Загрузка страницы {}...", next_page + 1);
 catalog_async::spawn_search(
 Arc::clone(&self.catalog_task),
 self.api_host.clone(),
 q,
 ptype.to_owned(),
 gv_opt.map(str::to_owned),
 ld_opt,
 next_page * 20,
 self.cat_sort.clone(),
 self.proxy_url.clone(),
 );
 }
 }
}
