#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cas;
mod conflict_solver;
mod mod_updater;
mod crash_analyzer;
mod deps_resolver;
mod errors;
mod logs;
mod catalog_async;
mod ui_catalog;
mod config;
mod mod_versions;
mod instances;
mod mrpack;
mod mrpack_export;
mod neoforge;
mod auth;
mod icons;
mod java_installer;
mod api;
mod runner;
mod ui;

use api::{FabricLoaderEntry, McVersionEntry, ModLoader, ModProject};
use eframe::egui;
use auth::{Account, AuthFlowState};
use icons::IconCache;
use instances::Instance;
use runner::LaunchProgress;
use mod_versions::RemoteModVersion;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(PartialEq, Clone, Copy)]
pub enum Tab {
 UnofficialPorts,
    Instances,
 Play,
 Mods,
 Modpacks,
 ResourcePacks,
 Shaders,
 InstMods,
 Logs,
 Settings,
}

#[derive(Default)]
pub struct AsyncBootState {
    pub versions: Option<Vec<McVersionEntry>>,
    pub fabric: Option<Vec<FabricLoaderEntry>>,
    pub instances: Option<Vec<Instance>>,
    pub status: Option<String>,
}

pub struct MadnessLauncher {
 pub tab: Tab,
 pub menu_open: bool,
 pub nav_pill_y: f32,
 pub account: Account,
 pub offline_input: String,
 pub auth_flow: Arc<Mutex<AuthFlowState>>,
 pub ram_gb: u32,
 pub nvidia_offload: bool,
 pub allow_unofficial_ports: bool,
 pub port_query: String,
 pub inst_icon_input: String,
 pub mrpack_ver_input: String,
 pub cat_page: HashMap<String, usize>,
 pub cat_total: HashMap<String, usize>,
 pub cat_sort: String,
 pub crash_diagnosis: Option<crash_analyzer::CrashDiagnosis>,
 pub inst_conflicts: Vec<conflict_solver::ModConflict>,
 pub inst_conflicts_key: String,
 pub mod_updater: Arc<Mutex<mod_updater::ModUpdaterState>>,
 pub java_installer: Arc<Mutex<java_installer::JavaInstallState>>,
 pub boot_state: Arc<Mutex<AsyncBootState>>,
 pub cas_saved_label: String,
 pub java_path: String,
 pub api_host: String,
 pub ms_client_id: String,
 pub jvm_dir: String,
 pub proxy_url: String,
 pub status: String,
 pub error_modal: Option<String>,
 pub last_err_shown: String,
 pub mc_versions: Vec<McVersionEntry>,
 pub selected_idx: usize,
 pub only_releases: bool,
 pub loader: ModLoader,
 pub fabric_loaders: Vec<FabricLoaderEntry>,
 pub fabric_idx: usize,
 pub search_query: String,
 pub pack_query: String,
 pub rp_query: String,
 pub shader_query: String,
 pub filter_by_selected: bool,
 pub mod_results: Vec<ModProject>,
 pub pack_results: Vec<ModProject>,
 pub rp_results: Vec<ModProject>,
 pub shader_results: Vec<ModProject>,
 pub selected_catalog_ver: HashMap<String, usize>,
 pub progress: Arc<Mutex<LaunchProgress>>,
 pub logs: logs::SharedLogs,
 pub instances: Vec<Instance>,
 pub selected_instance: usize,
 pub editing_instance: Option<usize>,
 pub mod_versions_cache: HashMap<String, Vec<RemoteModVersion>>,
 pub catalog_task: Arc<Mutex<catalog_async::CatalogTaskState>>,
 pub new_inst_name: String,
 pub icons: IconCache,
}

fn apply_madness_theme(ctx: &egui::Context) {
 ctx.set_theme(egui::Theme::Dark);
 let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
 style.spacing.button_padding = egui::vec2(14.0, 8.0);
 style.spacing.item_spacing = egui::vec2(10.0, 8.0);
 style.visuals.dark_mode = true;
 style.visuals.panel_fill = egui::Color32::from_rgb(18, 20, 26);
 style.visuals.window_fill = egui::Color32::from_rgb(24, 27, 35);
 style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(10);
 style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(10);
 style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(10);
 style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(34, 39, 50);
 style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(45, 54, 70);
 style.visuals.selection.bg_fill = egui::Color32::from_rgb(27, 217, 106);
 style.visuals.selection.stroke.color = egui::Color32::from_rgb(15, 25, 20);
 ctx.set_style_of(egui::Theme::Dark, style);
}

impl Default for MadnessLauncher {
 fn default() -> Self {
 let cfg = config::LauncherConfig::load();

 let app = Self {
 allow_unofficial_ports: cfg.allow_unofficial_ports,
 port_query: String::new(),
 inst_icon_input: String::new(),
 mrpack_ver_input: "1.0.0".to_owned(),
 cat_page: HashMap::new(),
 cat_total: HashMap::new(),
 cat_sort: "downloads".to_owned(),
 crash_diagnosis: None,
 inst_conflicts: Vec::new(),
 inst_conflicts_key: String::new(),
 mod_updater: Arc::new(Mutex::new(mod_updater::ModUpdaterState::default())),
 java_installer: Arc::new(Mutex::new(java_installer::JavaInstallState::default())),
 error_modal: None,
 nav_pill_y: 0.0,
 last_err_shown: String::new(),
 catalog_task: Arc::new(Mutex::new(catalog_async::CatalogTaskState::default())),
 tab: Tab::Play,
 menu_open: true,
 account: Account::load_or_offline("Madness"),
 offline_input: Account::load_or_offline("Madness").username,
 auth_flow: Arc::new(Mutex::new(AuthFlowState::default())),
 ram_gb: cfg.ram_gb,
 nvidia_offload: cfg.nvidia_offload,
 java_path: cfg.java_path,
 api_host: cfg.api_host,
 ms_client_id: cfg.ms_client_id,
 jvm_dir: cfg.jvm_dir,
 proxy_url: cfg.proxy_url,
 status: "Готов к работе!".to_owned(),
 mc_versions: Vec::new(),
 selected_idx: 0,
 only_releases: true,
 loader: ModLoader::Fabric,
 fabric_loaders: Vec::new(),
 fabric_idx: 0,
 search_query: "sodium".to_owned(),
 pack_query: "fabulously optimized".to_owned(),
 rp_query: "faithful".to_owned(),
 shader_query: "complementary".to_owned(),
 filter_by_selected: true,
 mod_results: Vec::new(),
 pack_results: Vec::new(),
 rp_results: Vec::new(),
 shader_results: Vec::new(),
 selected_catalog_ver: HashMap::new(),
 progress: Arc::new(Mutex::new(LaunchProgress::default())),
 logs: Arc::new(Mutex::new(logs::LogStore::default())),
 instances: Vec::new(),
 selected_instance: 0,
 editing_instance: None,
 mod_versions_cache: HashMap::new(),
 new_inst_name: "My Fabric Pack".to_owned(),
 icons: IconCache::default(),
 boot_state: Arc::new(Mutex::new(AsyncBootState::default())),
 cas_saved_label: {
     let (cnt, b) = cas::cas_dedup_stats();
     format!("CAS: сэкономлено {} ({} дубл.)", cas::format_bytes_human(b), cnt)
 },
 };
 let boot_ref = Arc::clone(&app.boot_state);
 let proxy_bg = app.proxy_url.clone();
 std::thread::spawn(move || {
     let insts = instances::list_instances();
     if let Ok(mut st) = boot_ref.lock() {
         st.instances = Some(insts);
     }
     let vers = api::fetch_versions(&proxy_bg).unwrap_or_else(|_| vec![
         McVersionEntry { id: "1.21.4".to_owned(), ver_type: "release".to_owned(), url: String::new() },
         McVersionEntry { id: "1.21.1".to_owned(), ver_type: "release".to_owned(), url: String::new() },
         McVersionEntry { id: "1.20.4".to_owned(), ver_type: "release".to_owned(), url: String::new() },
         McVersionEntry { id: "1.20.1".to_owned(), ver_type: "release".to_owned(), url: String::new() },
     ]);
     let first_rel = vers.iter().find(|v| v.ver_type == "release").map(|v| v.id.clone()).unwrap_or_else(|| "1.21.4".to_owned());
     let fab = api::fetch_fabric_loaders(&first_rel, &proxy_bg).unwrap_or_default();
     if let Ok(mut st) = boot_ref.lock() {
         st.status = Some(format!("Готово • версий MC: {}", vers.len()));
         st.versions = Some(vers);
         st.fabric = Some(fab);
     }
 });
 app
 }
}

impl MadnessLauncher {
 pub fn current_mc(&self) -> Option<McVersionEntry> {
 self.mc_versions
 .iter()
 .filter(|v| !self.only_releases || v.ver_type == "release")
 .nth(self.selected_idx)
 .cloned()
 }

 pub fn refresh_fabric(&mut self) {
 if self.loader != ModLoader::Fabric {
 return;
 }
 if let Some(mc) = self.current_mc() {
 if let Ok(list) = api::fetch_fabric_loaders(&mc.id, &self.proxy_url) {
 self.fabric_loaders = list;
 self.fabric_idx = 0;
 }
 }
 }
}

impl MadnessLauncher {
 pub fn help_hint(&self) -> Option<&'static str> {
 if self.instances.is_empty() {
 Some("Подсказка: создайте первую сборку во вкладке «Играть» или установите модпак во вкладке «Сборки».")
 } else if self.active_instance().is_none() {
 Some("Подсказка: кликните по сборке в списке, чтобы сделать её активной и управлять модами.")
 } else if !self.account.is_microsoft && self.account.username == "Player"{
 Some("Подсказка: укажите свой никнейм или подключите лицензию Microsoft во вкладке «Настройки».")
 } else {
 None
 }
 }
}

impl MadnessLauncher {
    fn poll_boot_state(&mut self, ctx: &egui::Context) {
        let mut boot = self.boot_state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(insts) = boot.instances.take() { self.instances = insts; }
        if let Some(vers) = boot.versions.take() {
            self.selected_idx = if self.only_releases {
                0
            } else {
                vers.iter().position(|v| v.ver_type == "release").unwrap_or(0)
            };
            self.mc_versions = vers;
        }
        if let Some(fab) = boot.fabric.take() { self.fabric_loaders = fab; self.fabric_idx = 0; }
        if let Some(msg) = boot.status.take() { self.status = msg; }
        let pending = boot.instances.is_some() || boot.versions.is_some();
        drop(boot);
        if pending { ctx.request_repaint(); }
    }
}

impl eframe::App for MadnessLauncher {
 fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
 self.poll_boot_state(ui.ctx());
 let mut flow_snap = self.auth_flow.lock().unwrap_or_else(|e| e.into_inner()).clone();
 if flow_snap.active {
 ui.ctx().request_repaint();
 self.status = flow_snap.status.clone();
 }
 if let Some(new_acc) = flow_snap.result_account.take() {
 self.account = new_acc;
 self.status = format!("Аккаунт активирован: {} ({})", self.account.username, if self.account.is_microsoft { "Лицензия MS"} else { "Оффлайн"});
 self.auth_flow.lock().unwrap_or_else(|e| e.into_inner()).result_account = None;
 }
 egui::Panel::top("top").show(ui, |ui| {
 ui.add_space(6.0);
 ui.horizontal(|ui| {
 if ui.add(egui::Button::new(egui::RichText::new("").size(18.0))).clicked() {
 self.menu_open = !self.menu_open;
 }
 ui.heading(egui::RichText::new("MADNESS LAUNCHER").color(egui::Color32::from_rgb(27, 217, 106)));
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
 let badge = if self.account.is_microsoft {
 egui::RichText::new("MS Лицензия").color(egui::Color32::from_rgb(27, 217, 106)).strong()
 } else {
 egui::RichText::new("Оффлайн").color(egui::Color32::from_rgb(255, 200, 70)).strong()
 };
 ui.label(badge);
 ui.separator();
 ui.label(egui::RichText::new(format!("{}", self.account.username)).strong());
 });
 });
 ui.add_space(6.0);
 });

 if self.menu_open {
 egui::Panel::left("burger_menu").resizable(false).default_size(175.0).show(ui, |ui| {
 ui.add_space(10.0);
 let nav_max_h = (ui.available_height() - 115.0).max(120.0);
 egui::ScrollArea::vertical()
 .id_salt("side_nav_scroll")
 .max_height(nav_max_h)
 .auto_shrink([false, false])
 .show(ui, |ui| {
 let mut items = vec![
                    (Tab::Play, "Главная"),
                    (Tab::Instances, "Сборки"),
                    (Tab::Mods, "Моды"),
                    (Tab::Modpacks, "Модпаки"),
                    (Tab::ResourcePacks, "Ресурспаки"),
                    (Tab::Shaders, "Шейдеры"),
                    (Tab::InstMods, "Моды сборки"),
                ];
                if self.allow_unofficial_ports {
                    items.push((Tab::UnofficialPorts, "Порты (Риск)"));
                }
                items.push((Tab::Logs, "Логи"));
                items.push((Tab::Settings, "Настройки"));
 let mut item_rects = Vec::with_capacity(items.len());
 let mut target_y = None;
 for (t, label) in items {
 let selected = self.tab == t;
 let (rect, resp) = ui.allocate_exact_size(egui::vec2(155.0, 38.0), egui::Sense::click());
 if selected {
 target_y = Some(rect.min.y);
 }
 if resp.hovered() && !selected {
 ui.painter().rect_filled(rect, 9.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 14));
 }
 item_rects.push((rect, label, selected));
 if resp.clicked() {
 self.tab = t;
 }
 ui.add_space(4.0);
 }
 if let Some(ty) = target_y {
 if self.nav_pill_y <= 1.0 {
 self.nav_pill_y = ty;
 } else if (ty - self.nav_pill_y).abs() > 0.5 {
 self.nav_pill_y += (ty - self.nav_pill_y) * 0.25;
 ui.ctx().request_repaint();
 } else {
 self.nav_pill_y = ty;
 }
 if let Some((first_rect, _, _)) = item_rects.first() {
 let pill_rect = egui::Rect::from_min_size(egui::pos2(first_rect.min.x, self.nav_pill_y), egui::vec2(155.0, 38.0));
 ui.painter().rect_filled(pill_rect, 9.0, egui::Color32::from_rgba_unmultiplied(27, 217, 106, 38));
 ui.painter().rect_stroke(pill_rect, 9.0, egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(27, 217, 106, 130)), egui::StrokeKind::Inside);
 }
 }
 for (rect, label, selected) in item_rects {
 let txt_color = if selected { egui::Color32::from_rgb(130, 255, 180) } else { egui::Color32::from_rgb(215, 220, 230) };
 ui.painter().text(
 egui::pos2(rect.min.x + 12.0, rect.center().y),
 egui::Align2::LEFT_CENTER,
 label,
 egui::FontId::proportional(15.0),
 txt_color,
 );
 }

  });

 ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
 ui.add_space(8.0);
 egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
 ui.set_width(145.0);
 ui.horizontal(|ui| {
 if let Some(surl) = &self.account.skin_url {
 if let Some(src) = self.icons.get_or_fetch(ui.ctx(), surl, &self.proxy_url) {
 let head_uv = egui::Rect::from_min_max(egui::pos2(8.0 / 64.0, 8.0 / 64.0), egui::pos2(16.0 / 64.0, 16.0 / 64.0));
 ui.add(egui::Image::new(src).uv(head_uv).fit_to_exact_size(egui::vec2(28.0, 28.0)).corner_radius(4.0));
 }
 }
 ui.strong(&self.account.username);
 });
 if self.account.is_microsoft {
 ui.colored_label(egui::Color32::from_rgb(27, 217, 106), "● Онлайн (Microsoft)");
 if ui.small_button("Переключить на оффлайн").clicked() {
 self.account = Account::offline(&self.offline_input);
 self.account.save();
 }
 } else {
 ui.colored_label(egui::Color32::from_rgb(255, 200, 70), "● Оффлайн (UUID v3)");
 if let Some(ms_acc) = Account::load_saved_ms() {
 if ui.small_button(format!("Вернуть MS ({})", ms_acc.username)).clicked() {
 self.account = ms_acc;
 self.account.save();
 self.status = format!("Возвращён лицензионный профиль {}", self.account.username);
 }
 } else if ui.small_button("Войти в MS →").clicked() {
 self.tab = Tab::Settings;
 }
 }
 });
 });
 });
 }

 let prog_snap = self.progress.lock().unwrap_or_else(|e| e.into_inner()).clone();
 if prog_snap.active {
 ui.ctx().request_repaint();
 self.status = prog_snap.message.clone();
 } else if !prog_snap.message.is_empty() {
 self.status = prog_snap.message.clone();
 self.instances = instances::list_instances();
 if let Ok(mut p) = self.progress.lock() {
 p.message.clear();
 }
 }

 if self.status.starts_with("Ошибка:") && self.status != self.last_err_shown {
 self.last_err_shown = self.status.clone();
 let nice = crate::errors::humanize_error_text(&self.status);
 self.status = nice.clone();
 self.error_modal = Some(nice);
 }

 if let Some(err_text) = self.error_modal.clone() {
 let mut open = true;
 egui::Window::new("Ошибка выполнения")
 .open(&mut open)
 .collapsible(false)
 .resizable(false)
 .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
 .show(ui.ctx(), |ui| {
 ui.set_max_width(440.0);
 ui.colored_label(egui::Color32::from_rgb(255, 105, 105), &err_text);
 ui.add_space(10.0);
 ui.horizontal(|ui| {
 if ui.button("Скопировать").clicked() {
 ui.ctx().copy_text(err_text.clone());
 }
 if ui.button("Открыть логи").clicked() {
 self.tab = Tab::Logs;
 self.error_modal = None;
 }
 if ui.button("Понятно").clicked() {
 self.error_modal = None;
 }
 });
 });
 if !open {
 self.error_modal = None;
 }
 }

 egui::Panel::bottom("bottom").show(ui, |ui| {
 ui.add_space(4.0);
 ui.horizontal(|ui| {
 ui.label(&self.status);
 if !prog_snap.active {
 if let Some(hint) = self.help_hint() {
 ui.separator();
 ui.label(egui::RichText::new(hint).weak().small());
 }
 }
 });
 if prog_snap.active && prog_snap.total > 0 {
 let ratio = prog_snap.done as f32 / prog_snap.total as f32;
 ui.add(egui::ProgressBar::new(ratio).text(format!("{} / {} ({:.0}%)", prog_snap.done, prog_snap.total, ratio * 100.0)));
 }
 ui.add_space(4.0);
 });

 egui::CentralPanel::default().show(ui, |ui| match self.tab {
 Tab::Play => self.render_play(ui),
            Tab::Instances => self.render_instances(ui),
 Tab::Mods => self.render_catalog(ui, "mod"),
 Tab::Modpacks => self.render_catalog(ui, "modpack"),
 Tab::ResourcePacks => self.render_catalog(ui, "resourcepack"),
 Tab::Shaders => self.render_catalog(ui, "shader"),
 Tab::InstMods => self.render_inst_mods(ui),
 Tab::Logs => self.render_logs_screen(ui),
 Tab::UnofficialPorts => self.render_unofficial_ports(ui),
 Tab::Settings => self.render_settings(ui),
 });
 }
}

pub fn build_lightning_icon() -> egui::IconData {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0f32; 4];
            for sy in 0..4 {
                for sx in 0..4 {
                    let fx = x as f32 + (sx as f32 + 0.5) * 0.25;
                    let fy = y as f32 + (sy as f32 + 0.5) * 0.25;
                    let dx = fx - 16.0;
                    let dy = fy - 16.0;
                    if dx * dx + dy * dy <= 15.0 * 15.0 {
                        let in_bolt = (fy >= 6.0 && fy <= 17.5 && fx >= 16.5 - (fy - 6.0) * 0.55 && fx <= 20.5 - (fy - 6.0) * 0.35)
                            || (fy >= 14.5 && fy <= 26.0 && fx >= 12.0 + (26.0 - fy) * 0.35 && fx <= 16.0 + (26.0 - fy) * 0.55);
                        if in_bolt {
                            acc[0] += 27.0; acc[1] += 217.0; acc[2] += 106.0; acc[3] += 255.0;
                        } else {
                            acc[0] += 24.0; acc[1] += 28.0; acc[2] += 36.0; acc[3] += 255.0;
                        }
                    }
                }
            }
            let idx = (y * size + x) * 4;
            for c in 0..4 { rgba[idx + c] = (acc[c] / 16.0).round() as u8; }
        }
    }
    egui::IconData { rgba, width: size as u32, height: size as u32 }
}

pub fn ios_toggle(ui: &mut egui::Ui, on: &mut bool, label: impl Into<egui::WidgetText>) -> egui::Response {
 ui.horizontal(|ui| {
 let desired_size = egui::vec2(38.0, 20.0);
 let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
 if response.clicked() {
 *on = !*on;
 response.mark_changed();
 }
 let how_on = ui.ctx().animate_bool_with_time(response.id, *on, 0.08);
 let bg = egui::lerp(
 egui::Rgba::from_rgb(0.24, 0.26, 0.30)..=egui::Rgba::from_rgb(0.11, 0.85, 0.42),
 how_on,
 );
 let radius = rect.height() * 0.5;
 ui.painter().rect_filled(rect, radius, bg);
 let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
 ui.painter().circle_filled(egui::pos2(circle_x, rect.center().y), radius - 2.5, egui::Color32::WHITE);
 ui.label(label);
 response
 }).inner
}

fn main() -> eframe::Result<()> {
 let options = eframe::NativeOptions {
 viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 620.0]).with_icon(std::sync::Arc::new(build_lightning_icon())),
 ..Default::default()
 };
 eframe::run_native(
 "Madness Launcher v2.0",
 options,
 Box::new(|cc| {
 egui_extras::install_image_loaders(&cc.egui_ctx);
 apply_madness_theme(&cc.egui_ctx);
 Ok(Box::new(MadnessLauncher::default()))
 }),
 )
}
