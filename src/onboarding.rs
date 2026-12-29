use crate::Tab;
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use std::collections::HashMap;
use std::path::PathBuf;

pub struct OnboardingTour {
    pub active: bool,
    pub welcome: bool,
    pub step: usize,
    pub step_started: f64,
    pub skip_typing: bool,
    pub nav_rects: HashMap<Tab, Rect>,
    pub extra_rects: HashMap<&'static str, Rect>,
    pub anim_cut: Option<Rect>,
    pub anim_card: Option<Pos2>,
    pub pulse_t: f32,
}

impl Default for OnboardingTour {
    fn default() -> Self {
        let done = Self::marker_path().exists();
        Self {
            active: !done,
            welcome: true,
            step: 0,
            step_started: 0.0,
            skip_typing: false,
            nav_rects: HashMap::new(),
            extra_rects: HashMap::new(),
            anim_cut: None,
            anim_card: None,
            pulse_t: 0.0,
        }
    }
}

impl OnboardingTour {
    fn marker_path() -> PathBuf {
        PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".config/madness-launcher/.onboarded")
    }

    fn finish(&mut self) {
        self.active = false;
        let p = Self::marker_path();
        if let Some(par) = p.parent() { let _ = std::fs::create_dir_all(par); }
        let _ = std::fs::write(p, "1");
    }

    pub fn render(&mut self, ctx: &egui::Context, current_tab: &mut Tab, accent: Color32) {
        if !self.active { return; }
        let scr = ctx.input(|i| i.viewport_rect());
        let now = ctx.input(|i| i.time);
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
        let reduced = crate::ui_style::prefers_reduced_motion();

        if self.pulse_t > 0.001 {
            self.pulse_t = (self.pulse_t - dt * 3.2).max(0.0);
            ctx.request_repaint();
        }

        let veil = Color32::from_rgba_unmultiplied(6, 9, 14, 162);
        let title_col = Color32::from_rgb(245, 248, 255);
        let body_col = Color32::from_rgb(195, 205, 222);

        let steps: [(Tab, Option<&'static str>, &str, &str); 7] = [
            (Tab::QuickLaunch, None, "1. Главный экран «Играть»", "Здесь открывается панорама версии, быстрый вход на любимые сервера с живым пингом и запуск одиночных миров."),
            (Tab::QuickLaunch, Some("play_footer"), "2. Быстрый старт и профиль", "Внизу меню всегда под рукой кнопка «ИГРАТЬ» для активной сборки и статус вашего аккаунта."),
            (Tab::Instances, None, "3. Управление сборками", "Создавайте профили на Fabric, NeoForge, Horizon или Vanilla, настраивайте выделение RAM и импортируйте .mrpack."),
            (Tab::Mods, None, "4. Единый каталог Modrinth", "Моды, модпаки, ресурспаки и шейдеры в одном окне — с автоподбором версий под вашу сборку."),
            (Tab::InstMods, None, "5. Моды сборки и защита", "Включайте и отключайте моды в один клик, обновляйте их и решайте конфликты зависимостей."),
            (Tab::Graph, None, "6. Граф зависимостей", "Интерактивная карта связей между модами с поиском циклов и несовместимых библиотек."),
            (Tab::Settings, None, "7. Настройки, профили и AFK", "Темы оформления, мульти-профили с шифрованием паролей, внешний AFK-таймер и лимит мульти-запуска."),
        ];

        egui::Area::new(egui::Id::unique("onboarding_tour_overlay"))
            .order(egui::Order::Foreground)
            .fixed_pos(scr.min)
            .show(ctx, |ui| {
                let p = ui.painter();
                if self.welcome {
                    p.rect_filled(scr, 0.0, veil);
                    let scale = 1.0 - self.pulse_t * 0.025;
                    let w_rect = Rect::from_center_size(scr.center(), Vec2::new(450.0, 205.0) * scale);
                    crate::ui_style::paint_true_ios_glass(p, w_rect, 22, self.pulse_t);

                    ui.scope_builder(egui::UiBuilder::new().max_rect(w_rect.shrink(24.0)), |ui| {
                        ui.label(egui::RichText::new("MADNESS LAUNCHER").size(10.5).monospace().strong().color(accent));
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new("Добро пожаловать").size(20.0).strong().color(title_col));
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new("Короткий путеводитель по 7 ключевым точкам: запуск, сборки, каталог Modrinth, граф модов и мульти-профили.").size(13.0).color(body_col));
                        ui.add_space(18.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if crate::ui_style::accent_pill_btn(ui, "Начать гид", accent, Vec2::new(108.0, 30.0)).clicked() {
                                self.pulse_t = 1.0; self.welcome = false; self.step = 0; self.step_started = now; self.skip_typing = false;
                                *current_tab = steps[0].0;
                            }
                            if crate::ui_style::pill_btn(ui, "Пропустить", accent, false).clicked() { self.finish(); }
                        });
                    });
                    return;
                }
                let (t_tab, extra_key, title, full_text) = steps[self.step];
                *current_tab = t_tab;
                let raw_target = extra_key
                    .and_then(|k| self.extra_rects.get(k).copied())
                    .or_else(|| self.nav_rects.get(&t_tab).copied())
                    .unwrap_or_else(|| Rect::from_min_size(Pos2::new(scr.left() + 10.0, scr.top() + 80.0), Vec2::new(176.0, 30.0)));
                let target_cut = raw_target.expand(8.0);

                let cut = match self.anim_cut {
                    Some(prev) if !reduced => {
                        let k = (dt * 13.0).min(1.0);
                        let next_r = Rect::from_min_max(prev.min.lerp(target_cut.min, k), prev.max.lerp(target_cut.max, k));
                        if (next_r.min - target_cut.min).length() > 0.4 { ctx.request_repaint(); }
                        next_r
                    }
                    _ => target_cut,
                };
                self.anim_cut = Some(cut);

                p.rect_filled(Rect::from_min_max(scr.min, Pos2::new(scr.right(), cut.top().max(scr.top()))), 0.0, veil);
                p.rect_filled(Rect::from_min_max(Pos2::new(scr.left(), cut.bottom().min(scr.bottom())), scr.max), 0.0, veil);
                p.rect_filled(Rect::from_min_max(Pos2::new(scr.left(), cut.top()), Pos2::new(cut.left().max(scr.left()), cut.bottom())), 0.0, veil);
                p.rect_filled(Rect::from_min_max(Pos2::new(cut.right().min(scr.right()), cut.top()), Pos2::new(scr.right(), cut.bottom())), 0.0, veil);

                p.rect_stroke(cut.expand(4.0 + self.pulse_t * 3.0), CornerRadius::same(16), Stroke::new(1.0, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 80)), StrokeKind::Outside);
                p.rect_stroke(cut, CornerRadius::same(12), Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 255, 255, 190)), StrokeKind::Inside);

                let target_c_pos = Pos2::new(
                    (cut.right() + 24.0).min(scr.right() - 390.0),
                    (cut.center().y - 108.0).clamp(scr.top() + 56.0, scr.bottom() - 236.0),
                );
                let c_pos = match self.anim_card {
                    Some(prev) if !reduced => {
                        let k = (dt * 11.0).min(1.0);
                        let np = prev.lerp(target_c_pos, k);
                        if (np - target_c_pos).length() > 0.4 { ctx.request_repaint(); }
                        np
                    }
                    _ => target_c_pos,
                };
                self.anim_card = Some(c_pos);

                let pulse_scale = 1.0 - self.pulse_t * 0.022;
                let base_rect = Rect::from_min_size(c_pos, Vec2::new(370.0, 218.0));
                let c_rect = Rect::from_center_size(base_rect.center(), base_rect.size() * pulse_scale);
                crate::ui_style::paint_true_ios_glass(p, c_rect, 20, self.pulse_t);

                let chars_total = full_text.chars().count();
                let typed = if self.skip_typing || reduced { chars_total } else { (((now - self.step_started).max(0.0) * 70.0) as usize).min(chars_total) };
                if typed < chars_total { ctx.request_repaint(); }
                let shown_text: String = full_text.chars().take(typed).collect();

                ui.scope_builder(egui::UiBuilder::new().max_rect(c_rect.shrink(18.0)), |ui| {
                    ui.label(egui::RichText::new(format!("ШАГ {} ИЗ {}", self.step + 1, steps.len())).size(10.0).monospace().strong().color(accent));
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(title).size(16.0).strong().color(title_col));
                    ui.add_space(8.0);
                    ui.allocate_ui(Vec2::new(ui.available_width(), 68.0), |ui| {
                        ui.label(egui::RichText::new(shown_text).size(12.5).color(body_col));
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        for i in 0..steps.len() {
                            let (dr, _) = ui.allocate_exact_size(Vec2::new(if i == self.step { 14.0 } else { 7.0 }, 8.0), Sense::hover());
                            if i == self.step {
                                ui.painter().rect_filled(Rect::from_center_size(dr.center(), Vec2::new(12.0, 5.0)), CornerRadius::same(255), accent);
                            } else {
                                ui.painter().circle_filled(dr.center(), 2.5, Color32::from_rgba_unmultiplied(255, 255, 255, 55));
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let next_lbl = if self.step + 1 == steps.len() { "Завершить" } else { "Далее" };
                            if crate::ui_style::accent_pill_btn(ui, next_lbl, accent, Vec2::new(92.0, 28.0)).clicked() {
                                self.pulse_t = 1.0;
                                if typed < chars_total { self.skip_typing = true; }
                                else if self.step + 1 < steps.len() { self.step += 1; self.step_started = now; self.skip_typing = false; }
                                else { self.finish(); }
                            }
                            if crate::ui_style::pill_btn(ui, "Пропустить", accent, false).clicked() { self.finish(); }
                            if self.step > 0 && crate::ui_style::pill_btn(ui, "Назад", accent, false).clicked() {
                                self.pulse_t = 1.0; self.step -= 1; self.step_started = now; self.skip_typing = false;
                            }
                        });
                    });
                });
            });
    }
}
