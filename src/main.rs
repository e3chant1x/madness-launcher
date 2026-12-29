#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]
mod onboarding;
mod profiles;
mod afk_timer;
mod multi_launch;
mod pheromone_search;
mod boot_splash;

mod audio;
mod cursor_fx;
mod java_panel;
mod side_player;
mod vinyl_player;
mod bytecode_patcher;
mod core_patcher;
mod horizon_patcher;
mod profiler;
mod local_server;
mod schematic_viewer;
mod discord_rpc;
mod social_sync;
mod cas;
mod graph_ui;
mod jar_icon;
mod hud;
mod qol;
mod backup;
mod panorama;
mod scheduler;
mod settings_ui;
mod snow;
mod vfx;
mod creeper_diary;
mod creeper_pet;
mod dna_generator;
mod friends_panel;
mod lan_coop;
mod seasonal;
mod tater_pet;
mod theme_palettes;
mod pet_and_extras;
mod pixel_sunset;
mod ui_skins;
mod weather;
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
mod instance_table;
mod instance_view;
mod instances;
mod instances_grid;
mod mrpack;
mod mrpack_export;
mod neoforge;
mod auth;
mod icons;
mod java_installer;
mod api;
mod runner;
mod ui;
mod ui_style;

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
#[derive(Eq, Hash)]
pub enum Tab {
QuickLaunch,
    Instances,
    Play,
    Mods,
    Modpacks,
    ResourcePacks,
    Shaders,
    InstMods,
    Graph,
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
    pub vfx: vfx::VfxEngine,
    pub panorama: panorama::PanoramaState,
    pub scheduler: scheduler::LaunchScheduler,
    pub audio: audio::AudioEngine,
    pub discord: discord_rpc::DiscordRpc,
    pub github_token: String,
    pub share_code_input: String,
    pub hw_metrics: Arc<Mutex<hud::HardwareMetrics>>,
    pub dep_graph: graph_ui::DependencyGraphState,
    pub local_srv: Arc<Mutex<local_server::LocalServerState>>,
    pub schem_view: schematic_viewer::SchematicViewerState,
    pub saved_selected_instance_id: String,
    pub last_auto_save: Option<std::time::Instant>,
    pub onboarding: onboarding::OnboardingTour,
    pub boot_splash: boot_splash::BootSplash,
    pub profile_store: profiles::ProfileStore,
    pub active_profile_id: Option<String>,
    pub prof_edit_id: Option<String>,
    pub prof_nick_in: String,
    pub prof_pass_in: String,
    pub prof_srv_in: String,
    pub prof_note_in: String,
    pub max_concurrent_clients: usize,
    pub afk_cfg: afk_timer::AfkConfig,
    pub running_clients: multi_launch::SharedClients,
}

fn apply_madness_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("madness_jb".to_owned(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/JetBrainsMono-Regular.ttf"))));
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "madness_jb".to_owned());
    fonts.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "madness_jb".to_owned());
    ctx.set_fonts(fonts);
    vfx::sync_theme_visuals(ctx, &vfx::VfxEngine::default());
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
            tab: Tab::QuickLaunch,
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
            panorama: panorama::PanoramaState::default(),
            scheduler: scheduler::LaunchScheduler::default(),
            vfx: {
                let mut v = vfx::VfxEngine::default();
                let all = vfx::MadnessThemeId::ALL;
                v.theme_id = all[cfg.theme_idx % all.len()];
                v.theme_mode = cfg.theme_mode;
                v.mono_theme_idx = cfg.mono_theme_idx;
                let [r, g, b, a] = cfg.custom_mono_color;
                v.custom_mono_color = egui::Color32::from_rgba_unmultiplied(r, g, b, a);
                for i in 0..5 {
                    let [cr, cg, cb, ca] = cfg.custom_multi_colors[i];
                    v.custom_multi_colors[i] = egui::Color32::from_rgba_unmultiplied(cr, cg, cb, ca);
                }
                v.multi_palette_idx = cfg.multi_palette_idx;
                v.weather.target = weather::WeatherType::from_idx(cfg.weather_idx);
                let skins = ui_skins::UiSkin::ALL;
                v.ui_skin = skins[cfg.ui_skin_idx % skins.len()];
                let seasons = seasonal::SeasonEvent::ALL;
                v.season = seasons[cfg.season_idx % seasons.len()];
                v.wallpaper_path = cfg.wallpaper_path.clone();
                v.show_orbs = cfg.show_orbs;
                v.show_grid = cfg.show_grid;
                v.show_particles = cfg.show_particles;
                v.orb_speed = cfg.orb_speed.clamp(0.2, 2.5);
                v.snow.active = cfg.snow_active;
                v.snow.intensity = cfg.snow_intensity.clamp(10, 300);
                v
            },
            audio: {
                let au = audio::AudioEngine::default();
                if let Ok(mut st) = au.state.lock() { st.volume = cfg.music_vol.clamp(0.0, 1.0); }
                au
            },
            discord: discord_rpc::DiscordRpc::default(),
            github_token: cfg.github_token,
            share_code_input: String::new(),
            hw_metrics: hud::spawn_hardware_monitor(),
            dep_graph: graph_ui::DependencyGraphState::default(),
            local_srv: Arc::new(Mutex::new(local_server::LocalServerState::new())),
            schem_view: schematic_viewer::SchematicViewerState::default(),
            saved_selected_instance_id: cfg.selected_instance_id,
            last_auto_save: None,
            onboarding: onboarding::OnboardingTour::default(),
            boot_splash: boot_splash::BootSplash::default(),
            profile_store: profiles::ProfileStore::load(),
            active_profile_id: cfg.active_profile_id.clone(),
            prof_edit_id: None,
            prof_nick_in: String::new(),
            prof_pass_in: String::new(),
            prof_srv_in: String::new(),
            prof_note_in: String::new(),
            max_concurrent_clients: cfg.max_concurrent_clients.clamp(1, 6),
            afk_cfg: cfg.afk.clone(),
            running_clients: multi_launch::new_shared_clients(),
            boot_state: Arc::new(Mutex::new(AsyncBootState::default())),
            cas_saved_label: {
                let (cnt, b) = cas::cas_dedup_stats();
                format!("CAS: сэкономлено {} ({} дубл.)", cas::format_bytes_human(b), cnt)
            },
        };
        pheromone_search::spawn_background_scouts();
        let boot_ref = Arc::clone(&app.boot_state);
        let proxy_bg = app.proxy_url.clone();
        std::thread::spawn(move || {
            let insts = instances::list_instances();
            if let Ok(mut st) = boot_ref.lock() { st.instances = Some(insts); }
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
        self.mc_versions.iter().filter(|v| !self.only_releases || v.ver_type == "release").nth(self.selected_idx).cloned()
    }
    pub fn refresh_fabric(&mut self) {
        if self.loader != ModLoader::Fabric { return; }
        if let Some(mc) = self.current_mc() {
            if let Ok(list) = api::fetch_fabric_loaders(&mc.id, &self.proxy_url) {
                self.fabric_loaders = list;
                self.fabric_idx = 0;
            }
        }
    }
    pub fn help_hint(&self) -> Option<&'static str> {
        if self.instances.is_empty() {
            Some("Подсказка: создайте первую сборку во вкладке «Играть» или установите модпак во вкладке «Сборки».")
        } else if self.active_instance().is_none() {
            Some("Подсказка: кликните по сборке в списке, чтобы сделать её активной и управлять модами.")
        } else { None }
    }
    fn poll_boot_state(&mut self, ctx: &egui::Context) {
        let mut boot = self.boot_state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(insts) = boot.instances.take() {
            if !self.saved_selected_instance_id.is_empty() {
                if let Some(pos) = insts.iter().position(|x| x.id == self.saved_selected_instance_id) {
                    self.selected_instance = pos;
                }
            }
            self.instances = insts;
        }
        if let Some(vers) = boot.versions.take() { self.selected_idx = 0; self.mc_versions = vers; }
        if let Some(fab) = boot.fabric.take() { self.fabric_loaders = fab; self.fabric_idx = 0; }
        if let Some(msg) = boot.status.take() { self.status = msg; }
        let pending = boot.instances.is_some() || boot.versions.is_some();
        drop(boot);
        if pending { ctx.request_repaint(); }
    }
}

impl eframe::App for MadnessLauncher {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let is_busy_now = self.progress.lock().unwrap_or_else(|e| e.into_inner()).active;
        self.vfx.update_and_paint_background(ui.ctx(), is_busy_now);
        vfx::sync_theme_visuals(ui.ctx(), &self.vfx);
        let theme_accent = self.vfx.accent();

        if let Some(drop_msg) = qol::handle_dropped_jars(ui.ctx(), self.active_instance().as_ref(), &self.api_host, &self.proxy_url) {
            self.status = drop_msg;
            self.inst_conflicts_key.clear();
            self.vfx.trigger_flash(0.6);
            self.audio.play(audio::SfxEvent::Notify);
        }
        if self.vfx.sfx_enabled && ui.input(|i| i.pointer.any_click()) { self.audio.play(audio::SfxEvent::Click); }
        self.poll_boot_state(ui.ctx());
        if let Some(cur_id) = self.active_instance().map(|i| i.id) {
            if !cur_id.is_empty() && cur_id != self.saved_selected_instance_id {
                self.saved_selected_instance_id = cur_id;
                self.vfx.settings_dirty = true;
            }
        }
        if self.vfx.settings_dirty {
            let ready = self.last_auto_save.map(|t| t.elapsed() > std::time::Duration::from_millis(800)).unwrap_or(true);
            if ready && !ui.input(|i| i.pointer.any_down()) {
                if self.save_all_settings().is_ok() {
                    self.vfx.settings_dirty = false;
                }
                self.last_auto_save = Some(std::time::Instant::now());
            }
        }
        if self.scheduler.enabled {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
            if self.scheduler.poll_should_launch() {
                if let Some(inst) = self.active_instance() {
                    self.launch_instance(&inst, "⏰ Автозапуск по расписанию");
                }
            }
        }

        let mut flow_snap = self.auth_flow.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if flow_snap.active {
            ui.ctx().request_repaint();
            self.status = flow_snap.status.clone();
        }
        if let Some(new_acc) = flow_snap.result_account.take() {
            self.account = new_acc;
            self.status = format!("Аккаунт активирован: {} ({})", self.account.username, if self.account.is_microsoft { "Лицензия" } else { "Оффлайн" });
            self.auth_flow.lock().unwrap_or_else(|e| e.into_inner()).result_account = None;
        }

        let active_skin = self.vfx.ui_skin;
        egui::Panel::top("top").show(ui, |ui| {
            active_skin.decorate_card(ui, ui.max_rect(), theme_accent);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let (b_rect, b_resp) = ui.allocate_exact_size(egui::vec2(30.0, 28.0), egui::Sense::click());
                let open_t = crate::ui_style::anim_t(ui.ctx(), ui.make_persistent_id("burger_anim"), self.menu_open);
                if b_resp.hovered() { ui.painter().rect_filled(b_rect, 6.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 16)); }
                crate::icons::draw_burger_icon(ui.painter(), b_rect.center(), theme_accent, open_t);
                if b_resp.clicked() {
                    self.menu_open = !self.menu_open;
                }
                ui.heading(egui::RichText::new("MADNESS LAUNCHER").color(theme_accent));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let badge = if self.account.is_microsoft {
                        egui::RichText::new("Лицензия").color(theme_accent).strong()
                    } else {
                        egui::RichText::new("Оффлайн").color(egui::Color32::from_rgb(255, 200, 70)).strong()
                    };
                    ui.label(badge);
                    ui.separator();
                    ui.label(egui::RichText::new(&self.account.username).strong());
                });
            });
            ui.add_space(6.0);
        });

        {
            let nav_open_t = crate::ui_style::anim_t(ui.ctx(), ui.make_persistent_id("side_nav_w"), self.menu_open);
            let side_w = egui::lerp(54.0..=186.0, nav_open_t);
            let compact_nav = side_w < 118.0;
            let glass_panel = egui::Frame::NONE
                .fill(egui::Color32::from_rgba_unmultiplied(14, 18, 26, 132))
                .stroke(egui::Stroke::NONE)
                .inner_margin(egui::Margin::symmetric(5, 6));
            egui::Panel::left("burger_menu").resizable(false).exact_size(side_w).frame(glass_panel).show(ui, |ui| {
                active_skin.decorate_card(ui, ui.max_rect(), theme_accent);
                let sr = ui.max_rect();
                let x = sr.right() - 1.0;
                let (y0, y1, ym1, ym2) = (sr.top() + 14.0, sr.bottom() - 14.0, sr.top() + 56.0, sr.bottom() - 56.0);
                let mut div_mesh = egui::Mesh::default();
                let c_end = egui::Color32::TRANSPARENT;
                let c_mid = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 30);
                for (yy, cc) in [(y0, c_end), (ym1, c_mid), (ym2, c_mid), (y1, c_end)] {
                    div_mesh.colored_vertex(egui::pos2(x, yy), cc);
                    div_mesh.colored_vertex(egui::pos2(x + 1.0, yy), cc);
                }
                for seg in 0..3u32 {
                    let b = seg * 2;
                    div_mesh.add_triangle(b, b + 1, b + 2);
                    div_mesh.add_triangle(b + 1, b + 3, b + 2);
                }
                ui.painter().add(egui::Shape::mesh(div_mesh));
                egui::Panel::bottom("burger_profile_footer")
                    .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(4, 6)))
                    .show(ui, |ui| {
                        self.onboarding.extra_rects.insert("play_footer", ui.max_rect());
                        let bw = ui.available_width();
                        if let Some(act_inst) = self.active_instance() {
                            let is_busy_play = self.progress.lock().unwrap_or_else(|e| e.into_inner()).active;
                            let play_lbl = if compact_nav { "GO".to_owned() } else { "ИГРАТЬ".to_owned() };
                            if ui.add_enabled_ui(!is_busy_play, |ui| crate::ui_style::glass_btn(ui, &play_lbl, theme_accent, bw)).inner
                                .on_hover_text(format!("Запустить «{}» ({})", act_inst.name, act_inst.mc_version))
                                .clicked()
                            {
                                self.launch_instance(&act_inst, "Запуск сборки");
                            }
                            ui.add_space(6.0);
                        }
                        if compact_nav {
                            ui.centered_and_justified(|ui| {
                                let dot = if self.account.is_microsoft { theme_accent } else { egui::Color32::from_rgb(255, 200, 70) };
                                ui.colored_label(dot, "●").on_hover_text(format!("Профиль: {}", self.account.username));
                            });
                        } else {
                            egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(9)).show(ui, |ui| {
                                ui.set_width((bw - 8.0).max(110.0));
                                ui.horizontal(|ui| {
                                    if let Some(src) = self.icons.get_or_fetch_crisp_head(ui.ctx(), &self.account.username, self.account.skin_url.as_deref(), &self.proxy_url) {
                                        ui.add(
                                            egui::Image::new(src)
                                                .texture_options(egui::TextureOptions::NEAREST)
                                                .fit_to_exact_size(egui::vec2(28.0, 28.0))
                                                .corner_radius(4.0),
                                        );
                                    }
                                    ui.strong(&self.account.username);
                                });
                                if self.account.is_microsoft {
                                    ui.colored_label(theme_accent, "● Лицензия");
                                } else {
                                    ui.colored_label(egui::Color32::from_rgb(255, 200, 70), "● Оффлайн");
                                    if ui.small_button("Войти →").clicked() { self.tab = Tab::Settings; }
                                }
                            });
                        }
                    });
                if ui.ctx().input(|i| i.modifiers.alt && i.key_pressed(egui::Key::Num1)) { self.tab = Tab::QuickLaunch; }
        if ui.ctx().input(|i| i.modifiers.alt && i.key_pressed(egui::Key::Num2)) { self.tab = Tab::Instances; }
        if ui.ctx().input(|i| i.modifiers.alt && i.key_pressed(egui::Key::Num3)) { self.tab = Tab::Mods; }
        if ui.ctx().input(|i| i.modifiers.alt && i.key_pressed(egui::Key::Num4)) { self.tab = Tab::Logs; }
        if ui.ctx().input(|i| i.modifiers.alt && i.key_pressed(egui::Key::Num5)) { self.tab = Tab::Settings; }
        egui::CentralPanel::default()
                    .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(4, 6)))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical().id_salt("side_nav_scroll").auto_shrink([false, false]).show(ui, |ui| {
                            let game_items = [(Tab::QuickLaunch, "▶", "Играть"), (Tab::Instances, "📦", "Сборки")];
                            let content_items = [(Tab::Mods, "", "Каталог"), (Tab::InstMods, "", "Моды сборки")];
                            let mut sys_items = vec![(Tab::Graph, "🕸", "Граф")];
sys_items.push((Tab::Logs, "📜", "Логи"));
                            sys_items.push((Tab::Settings, "⚙", "Настройки"));

                            let groups: [(&str, &[(Tab, &str, &str)]); 3] = [("ИГРА", &game_items), ("КОНТЕНТ", &content_items), ("СИСТЕМА", &sys_items)];
                            let btn_w = ui.available_width();
                            let mut item_rects = Vec::new();
                            let mut target_y = None;

                            for (g_idx, (cat, list)) in groups.iter().enumerate() {
                                if g_idx > 0 { ui.add_space(6.0); }
                                if !compact_nav {
                                    ui.label(egui::RichText::new(*cat).size(9.5).monospace().color(egui::Color32::from_rgb(115, 130, 155)));
                                    ui.add_space(2.0);
                                }
                                for &(t, icon, title) in *list {
                                    let selected = self.tab == t || (t == Tab::Mods && matches!(self.tab, Tab::Modpacks | Tab::ResourcePacks | Tab::Shaders));
                                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(btn_w, 30.0), egui::Sense::click());
                                    if selected { target_y = Some(rect.min.y); }
                                    let hov_t = crate::ui_style::anim_t(ui.ctx(), resp.id.with("aglass"), resp.hovered() || selected);
                                    let g_fill = if selected {
                                        egui::Color32::from_rgba_unmultiplied(theme_accent.r(), theme_accent.g(), theme_accent.b(), 34)
                                    } else {
                                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, (10.0 + hov_t * 14.0) as u8)
                                    };
                                    let g_stroke = if selected {
                                        egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(theme_accent.r(), theme_accent.g(), theme_accent.b(), 150))
                                    } else {
                                        egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, (22.0 + hov_t * 32.0) as u8))
                                    };
                                    ui.painter().rect(rect, 8.0, g_fill, g_stroke, egui::StrokeKind::Inside);
                                    ui.painter().line_segment([rect.left_top() + egui::vec2(6.0, 1.0), rect.right_top() + egui::vec2(-6.0, 1.0)], egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, (24.0 + hov_t * 30.0) as u8)));
                                    let _ = icon; let label = title.to_owned();
                                    self.onboarding.nav_rects.insert(t, rect);
                                    item_rects.push((rect, label, selected, t));
                                    self.vfx.snow.add_ledge(rect);
                            let resp = if compact_nav { resp.on_hover_text(title) } else { resp };
                                    if resp.clicked() { self.tab = t; }
                                    ui.add_space(2.0);
                                }
                            }

                            if let Some(ty) = target_y {
                                if self.nav_pill_y <= 1.0 || crate::ui_style::prefers_reduced_motion() { self.nav_pill_y = ty; }
                                else if (ty - self.nav_pill_y).abs() > 0.5 { self.nav_pill_y += (ty - self.nav_pill_y) * 0.25; ui.ctx().request_repaint(); }
                                else { self.nav_pill_y = ty; }
                                if let Some((first_rect, _, _, _)) = item_rects.first() {
                                    let pill_rect = egui::Rect::from_min_size(egui::pos2(first_rect.min.x, self.nav_pill_y), egui::vec2(btn_w, 30.0));
                                    ui.painter().rect_filled(pill_rect, 7.0, egui::Color32::from_rgba_unmultiplied(theme_accent.r(), theme_accent.g(), theme_accent.b(), 38));
                                    ui.painter().rect_stroke(pill_rect, 7.0, egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(theme_accent.r(), theme_accent.g(), theme_accent.b(), 145)), egui::StrokeKind::Inside);
                                }
                            }

                            for (rect, label, selected, t) in item_rects {
                                let txt_color = if selected { theme_accent } else { egui::Color32::from_rgb(210, 218, 232) };
                                let align = if compact_nav { egui::Align2::CENTER_CENTER } else { egui::Align2::LEFT_CENTER };
                                let ic_pos = if compact_nav { rect.center() } else { egui::pos2(rect.min.x + 15.0, rect.center().y) };
                                crate::icons::draw_nav_icon(ui.painter(), t, ic_pos, txt_color);
                                if !compact_nav { ui.painter().text(egui::pos2(rect.min.x + 28.0, rect.center().y), align, label, egui::FontId::proportional(13.0), txt_color); }
                            }
                        });
                    });
            });
        }

        let prog_snap = self.progress.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if prog_snap.active { ui.ctx().request_repaint(); self.status = prog_snap.message.clone(); }
        else if !prog_snap.message.is_empty() {
            self.status = prog_snap.message.clone();
            self.instances = instances::list_instances();
            self.vfx.trigger_flash(0.75);
            self.audio.play(audio::SfxEvent::Notify);
            if let Ok(mut p) = self.progress.lock() { p.message.clear(); }
        }

        egui::Panel::bottom("bottom").show(ui, |ui| {
            self.vfx.snow.add_ledge(ui.max_rect());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(&self.status);
                if !prog_snap.active {
                    if let Some(hint) = self.help_hint() { ui.separator(); ui.label(egui::RichText::new(hint).weak().small()); }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(egui::RichText::new("v2.1.0").weak().small()); });
            });
            if prog_snap.active && prog_snap.total > 0 {
                let ratio = prog_snap.done as f32 / prog_snap.total as f32;
                vfx::liquid_progress_bar(ui, ratio, prog_snap.done, prog_snap.total, &prog_snap.message);
            }
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().frame(egui::Frame::NONE.inner_margin(16.0)).show(ui, |ui| match self.tab {
            Tab::QuickLaunch => self.render_launch_screen(ui),
            Tab::Play => self.render_play(ui),
            Tab::Instances => self.render_instances(ui),
            Tab::Mods => self.render_catalog(ui, "mod"),
            Tab::Modpacks => self.render_catalog(ui, "modpack"),
            Tab::ResourcePacks => self.render_catalog(ui, "resourcepack"),
            Tab::Shaders => self.render_catalog(ui, "shader"),
            Tab::InstMods => self.render_inst_mods(ui),
            Tab::Graph => self.render_graph(ui),
            Tab::Logs => self.render_logs_screen(ui),
            Tab::Settings => self.render_settings(ui),
        });
        hud::render_hud_overlay(ui.ctx(), &self.hw_metrics, self.vfx.show_hw_hud, theme_accent, self.vfx.hw_hud_top);
        let cur_season = self.vfx.season.resolve();
        seasonal::paint_seasonal_garland(ui.ctx(), cur_season);
        self.vfx.pet.react_to_status(&self.status, &mut self.vfx.diary);
        self.vfx.pet.render(ui.ctx(), &self.audio, &self.vfx.snow.ledges, cur_season, &mut self.vfx.diary);
        self.vfx.tater.on_status(&self.status);
        self.vfx.tater.render(ui.ctx(), &self.audio, &self.vfx.snow.ledges, self.vfx.pet.pos);
        self.vfx.coop.render_modal(ui.ctx(), theme_accent);
        if self.vfx.konami.check(ui.ctx()) {
            self.vfx.weather.set_weather(weather::WeatherType::MeteorShower);
            self.vfx.orb_speed = 2.4;
        }
                        self.vfx.paint_foreground_fx(ui.ctx());
        side_player::render_side_player(ui.ctx(), &self.audio, &mut self.vfx.player_expanded, &mut self.vfx.vinyl, theme_accent);
        let _ac_i = self.vfx.accent();
        self.onboarding.render(ui.ctx(), &mut self.tab, theme_accent);
        self.boot_splash.render(ui.ctx(), theme_accent, self.vfx.secondary());
        if self.vfx.custom_cursor { cursor_fx::paint_cursor(ui.ctx(), self.vfx.cursor_style, theme_accent, &mut self.vfx.cursor_trail); }
    }
}

pub fn build_lightning_icon() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    let dist_seg = |px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32| -> f32 {
        let (vx, vy, wx, wy) = (bx - ax, by - ay, px - ax, py - ay);
        let t = ((wx * vx + wy * vy) / (vx * vx + vy * vy).max(1e-4)).clamp(0.0, 1.0);
        (px - (ax + t * vx)).hypot(py - (ay + t * vy))
    };
    for y in 0..size {
        for x in 0..size {
            let (px, py) = (x as f32, y as f32);
            let dx = (px - 31.5).abs() - 20.5;
            let dy = (py - 31.5).abs() - 20.5;
            let box_d = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - 9.5;
            if box_d > 0.6 { continue; }
            let aa = (0.6 - box_d).clamp(0.0, 1.0);
            let mut lum = 20.0 + (1.0 - py / 63.0) * 24.0;
            if box_d > -1.4 { lum = 128.0 + (1.0 - py / 63.0) * 45.0; }
            let d1 = dist_seg(px, py, 19.0, 45.0, 19.0, 19.0);
            let d2 = dist_seg(px, py, 19.0, 19.0, 31.5, 33.0);
            let d3 = dist_seg(px, py, 31.5, 33.0, 44.0, 19.0);
            let d4 = dist_seg(px, py, 44.0, 19.0, 44.0, 45.0);
            let d_base = dist_seg(px, py, 19.0, 45.0, 44.0, 45.0);
            let md = d1.min(d2).min(d3).min(d4);
            if d_base < 1.3 { lum = lum.max(115.0); }
            if md < 2.1 { lum = 236.0 - (md / 2.1) * 35.0; }
            let c = lum.clamp(0.0, 255.0) as u8;
            let idx = (y * size + x) * 4;
            rgba[idx] = c; rgba[idx + 1] = c; rgba[idx + 2] = c.saturating_add(3); rgba[idx + 3] = (aa * 255.0) as u8;
        }
    }
    egui::IconData { rgba, width: size as u32, height: size as u32 }
}

pub fn ios_toggle(ui: &mut egui::Ui, on: &mut bool, label: impl Into<egui::WidgetText>) -> egui::Response {
    ui.horizontal(|ui| {
        let (rect, mut response) = ui.allocate_exact_size(egui::vec2(38.0, 20.0), egui::Sense::click());
        if response.clicked() { *on = !*on; response.mark_changed(); }
        let how_on = ui.ctx().animate_bool_with_time(response.id, *on, 0.08);
        let bg = egui::lerp(egui::Rgba::from_rgb(0.24, 0.26, 0.30)..=egui::Rgba::from_rgb(0.11, 0.85, 0.42), how_on);
        let radius = rect.height() * 0.5;
        ui.painter().rect_filled(rect, radius, bg);
        ui.painter().circle_filled(egui::pos2(egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on), rect.center().y), radius - 2.5, egui::Color32::WHITE);
        ui.label(label);
        response
    }).inner
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("madness-launcher")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1100.0, 700.0])
            .with_resizable(true)
            .with_icon(std::sync::Arc::new(build_lightning_icon())),
        persist_window: true,
        ..Default::default()
    };
    eframe::run_native("Madness Launcher v2.1", options, Box::new(|cc| {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "jetbrains_mono".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/JetBrainsMono-Regular.ttf"))),
        );
        if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            fam.insert(0, "jetbrains_mono".to_owned());
        }
        cc.egui_ctx.set_fonts(fonts);
        apply_madness_theme(&cc.egui_ctx);
        Ok(Box::new(MadnessLauncher::default()))
    }))
}

impl MadnessLauncher {
    pub fn save_all_settings(&self) -> Result<(), String> {
        let mvol = self.audio.state.lock().map(|s| s.volume).unwrap_or(0.45);
        let cm = self.vfx.custom_mono_color;
        let mut c_multi = [[0u8; 4]; 5];
        for i in 0..5 {
            let c = self.vfx.custom_multi_colors[i];
            c_multi[i] = [c.r(), c.g(), c.b(), c.a()];
        }
        let sel_id = self.active_instance().map(|i| i.id).unwrap_or_else(|| self.saved_selected_instance_id.clone());
        let cfg = config::LauncherConfig {
            allow_unofficial_ports: self.allow_unofficial_ports,
            ram_gb: self.ram_gb,
            nvidia_offload: self.nvidia_offload,
            java_path: self.java_path.clone(),
            jvm_dir: self.jvm_dir.clone(),
            proxy_url: self.proxy_url.clone(),
            ms_client_id: self.ms_client_id.clone(),
            default_offline_nick: self.offline_input.clone(),
            api_host: self.api_host.clone(),
            github_token: self.github_token.clone(),
            selected_instance_id: sel_id,
            theme_idx: vfx::MadnessThemeId::ALL.iter().position(|&x| x == self.vfx.theme_id).unwrap_or(0),
            theme_mode: self.vfx.theme_mode,
            mono_theme_idx: self.vfx.mono_theme_idx,
            custom_mono_color: [cm.r(), cm.g(), cm.b(), cm.a()],
            custom_multi_colors: c_multi,
            multi_palette_idx: self.vfx.multi_palette_idx,
            weather_idx: self.vfx.weather.target.to_idx(),
            ui_skin_idx: ui_skins::UiSkin::ALL.iter().position(|&x| x == self.vfx.ui_skin).unwrap_or(0),
            season_idx: seasonal::SeasonEvent::ALL.iter().position(|&x| x == self.vfx.season).unwrap_or(0),
            wallpaper_path: self.vfx.wallpaper_path.clone(),
            music_vol: mvol,
            show_orbs: self.vfx.show_orbs,
            show_grid: self.vfx.show_grid,
            show_particles: self.vfx.show_particles,
            orb_speed: self.vfx.orb_speed,
            snow_active: self.vfx.snow.active,
            snow_intensity: self.vfx.snow.intensity,
            active_profile_id: self.active_profile_id.clone(),
            max_concurrent_clients: self.max_concurrent_clients,
            afk: self.afk_cfg.clone(),
        };
        cfg.save()
    }
}

impl Drop for MadnessLauncher {
    fn drop(&mut self) {
        let _ = self.save_all_settings();
    }
}
