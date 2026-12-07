mod ui_catalog;
mod config;
mod curseforge;
mod mod_versions;
mod instances;
mod mrpack;
mod auth;
mod icons;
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
    Play,
    Mods,
    Modpacks,
    ResourcePacks,
    Shaders,
    InstMods,
    Settings,
}

pub struct MadnessLauncher {
    pub tab: Tab,
    pub menu_open: bool,
    pub account: Account,
    pub offline_input: String,
    pub auth_flow: Arc<Mutex<AuthFlowState>>,
    pub ram_gb: u32,
    pub java_path: String,
    pub api_host: String,
    pub cf_api_key: String,
    pub use_curseforge: bool,
    pub proxy_url: String,
    pub status: String,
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
    pub instances: Vec<Instance>,
    pub selected_instance: usize,
    pub editing_instance: Option<usize>,
    pub mod_versions_cache: HashMap<String, Vec<RemoteModVersion>>,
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

        let mut app = Self {
            tab: Tab::Play,
            menu_open: true,
            account: Account::load_or_offline("Madness"),
            offline_input: Account::load_or_offline("Madness").username,
            auth_flow: Arc::new(Mutex::new(AuthFlowState::default())),
            ram_gb: cfg.ram_gb,
            java_path: cfg.java_path,
            api_host: ["api", "modrinth", "com"].join("."),
            cf_api_key: cfg.cf_api_key,
            use_curseforge: false,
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
            instances: instances::list_instances(),
            selected_instance: 0,
            editing_instance: None,
            mod_versions_cache: HashMap::new(),
            new_inst_name: "My Fabric Pack".to_owned(),
            icons: IconCache::default(),
        };
        if let Ok(v) = api::fetch_versions(&app.proxy_url) {
            app.status = format!("Загружено версий Minecraft: {}", v.len());
            app.mc_versions = v;
        }
        app.refresh_fabric();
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

impl eframe::App for MadnessLauncher {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut flow_snap = self.auth_flow.lock().unwrap().clone();
        if flow_snap.active {
            ui.ctx().request_repaint();
            self.status = flow_snap.status.clone();
        }
        if let Some(new_acc) = flow_snap.result_account.take() {
            self.account = new_acc;
            self.status = format!("✅ Аккаунт активирован: {} ({})", self.account.username, if self.account.is_microsoft { "Лицензия MS" } else { "Оффлайн" });
            self.auth_flow.lock().unwrap().result_account = None;
        }
        egui::Panel::top("top").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(egui::RichText::new("☰").size(18.0))).clicked() {
                    self.menu_open = !self.menu_open;
                }
                ui.heading(egui::RichText::new("⚡ MADNESS LAUNCHER").color(egui::Color32::from_rgb(27, 217, 106)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let badge = if self.account.is_microsoft {
                        egui::RichText::new("🟢 MS Лицензия").color(egui::Color32::from_rgb(27, 217, 106)).strong()
                    } else {
                        egui::RichText::new("🟡 Оффлайн").color(egui::Color32::from_rgb(255, 200, 70)).strong()
                    };
                    ui.label(badge);
                    ui.separator();
                    ui.label(egui::RichText::new(format!("👤 {}", self.account.username)).strong());
                });
            });
            ui.add_space(6.0);
        });

        if self.menu_open {
            egui::Panel::left("burger_menu").resizable(false).default_size(175.0).show(ui, |ui| {
                ui.add_space(10.0);
                let items = [
                    (Tab::Play, "🚀  Играть"),
                    (Tab::Mods, "📦  Моды"),
                    (Tab::Modpacks, "📚  Модпаки"),
                    (Tab::ResourcePacks, "🎨  Ресурспаки"),
                    (Tab::Shaders, "✨  Шейдеры"),
                    (Tab::InstMods, "🧩  Моды сборки"),
                    (Tab::Settings, "⚙  Настройки"),
                ];
                for (t, label) in items {
                    let btn = egui::Button::new(egui::RichText::new(label).size(15.0))
                        .min_size(egui::vec2(155.0, 38.0))
                        .selected(self.tab == t);
                    if ui.add(btn).clicked() {
                        self.tab = t;
                    }
                    ui.add_space(4.0);
                }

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
                                    self.status = format!("✅ Возвращён лицензионный профиль {}", self.account.username);
                                }
                            } else if ui.small_button("Войти в MS →").clicked() {
                                self.tab = Tab::Settings;
                            }
                        }
                    });
                });
            });
        }

        let prog_snap = self.progress.lock().unwrap().clone();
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

        egui::Panel::bottom("bottom").show(ui, |ui| {
            ui.add_space(4.0);
            ui.label(&self.status);
            if prog_snap.active && prog_snap.total > 0 {
                let ratio = prog_snap.done as f32 / prog_snap.total as f32;
                ui.add(egui::ProgressBar::new(ratio).text(format!("{} / {} ({:.0}%)", prog_snap.done, prog_snap.total, ratio * 100.0)));
            }
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().show(ui, |ui| match self.tab {
            Tab::Play => self.render_play(ui),
            Tab::Mods => self.render_catalog(ui, "mod"),
            Tab::Modpacks => self.render_catalog(ui, "modpack"),
            Tab::ResourcePacks => self.render_catalog(ui, "resourcepack"),
            Tab::Shaders => self.render_catalog(ui, "shader"),
            Tab::InstMods => self.render_inst_mods(ui),
            Tab::Settings => self.render_settings(ui),
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 620.0]),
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
