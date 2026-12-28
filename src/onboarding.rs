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
}

impl Default for OnboardingTour {
    fn default() -> Self {
        let done = Self::marker_path().exists();
        Self { active: !done, welcome: true, step: 0, step_started: 0.0, skip_typing: false, nav_rects: HashMap::new() }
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

    pub fn render(&mut self, ctx: &egui::Context, current_tab: &mut Tab) {
        if !self.active { return; }
        let scr = ctx.input(|i| i.viewport_rect());
        let now = ctx.input(|i| i.time);
        let veil = Color32::from_rgba_unmultiplied(232, 236, 244, 148);
        let card_bg = Color32::from_rgba_unmultiplied(246, 248, 252, 250);
        let dark = Color32::from_rgb(18, 21, 27);
        let body_col = Color32::from_rgb(42, 47, 58);
        let muted = Color32::from_rgb(112, 120, 136);

        let steps: [(Tab, &str, &str); 4] = [
            (Tab::QuickLaunch, "Вкладка «Играть»", "Здесь ты запускаешь игру: выбираешь мир или сервер и жмёшь «Играть». Кнопки подстраиваются под выбранную тему."),
            (Tab::Instances, "Вкладка «Сборки»", "Твои сборки. Можно создать новую, выбрать загрузчик и версию Minecraft, а потом настроить моды."),
            (Tab::Mods, "Каталог модов", "Здесь ищешь моды и ресурспаки для выбранной сборки. Совместимость по версии и загрузчику проверяется автоматически."),
            (Tab::Settings, "Настройки", "Темы, звук, граф зависимостей и прочее. Всё можно поменять под себя."),
        ];

        egui::Area::new(egui::Id::unique("onboarding_tour_overlay"))
            .order(egui::Order::Foreground)
            .fixed_pos(scr.min)
            .show(ctx, |ui| {
                let p = ui.painter();
                if self.welcome {
                    p.rect_filled(scr, 0.0, veil);
                    let w_rect = Rect::from_center_size(scr.center(), Vec2::new(430.0, 195.0));
                    p.rect(w_rect, CornerRadius::same(20), card_bg, Stroke::new(1.0, Color32::WHITE), StrokeKind::Inside);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(w_rect.shrink(24.0)), |ui| {
                        ui.label(egui::RichText::new("Добро пожаловать в Madness Launcher").size(18.0).strong().color(dark));
                        ui.add_space(10.0);
                        ui.label(egui::RichText::new("Короткий тур по основным разделам: запуск игры, сборки, каталог модов и настройки. Займёт меньше минуты.").size(13.0).color(body_col));
                        ui.add_space(18.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let start_b = egui::Button::new(egui::RichText::new("Начать").strong().size(12.0).color(Color32::WHITE))
                                .fill(dark).corner_radius(CornerRadius::same(255)).min_size(Vec2::new(92.0, 30.0));
                            if ui.add(start_b).clicked() {
                                self.welcome = false;
                                self.step = 0;
                                self.step_started = now;
                                self.skip_typing = false;
                                *current_tab = steps[0].0;
                            }
                            let skip_b = egui::Button::new(egui::RichText::new("Пропустить").size(12.0).color(muted))
                                .fill(Color32::TRANSPARENT).stroke(Stroke::NONE).min_size(Vec2::new(88.0, 30.0));
                            if ui.add(skip_b).clicked() { self.finish(); }
                        });
                    });
                    return;
                }

                let (t_tab, title, full_text) = steps[self.step];
                *current_tab = t_tab;
                let cut = self.nav_rects.get(&t_tab).copied()
                    .unwrap_or_else(|| Rect::from_min_size(Pos2::new(scr.left() + 10.0, scr.top() + 80.0), Vec2::new(176.0, 30.0)))
                    .expand(10.0);

                p.rect_filled(Rect::from_min_max(scr.min, Pos2::new(scr.right(), cut.top().max(scr.top()))), 0.0, veil);
                p.rect_filled(Rect::from_min_max(Pos2::new(scr.left(), cut.bottom().min(scr.bottom())), scr.max), 0.0, veil);
                p.rect_filled(Rect::from_min_max(Pos2::new(scr.left(), cut.top()), Pos2::new(cut.left().max(scr.left()), cut.bottom())), 0.0, veil);
                p.rect_filled(Rect::from_min_max(Pos2::new(cut.right().min(scr.right()), cut.top()), Pos2::new(scr.right(), cut.bottom())), 0.0, veil);

                p.rect_stroke(cut.expand(6.0), CornerRadius::same(24), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 80)), StrokeKind::Outside);
                p.rect_stroke(cut, CornerRadius::same(18), Stroke::new(1.5, Color32::WHITE), StrokeKind::Inside);

                let c_pos = Pos2::new((cut.right() + 20.0).min(scr.right() - 375.0), cut.top().clamp(scr.top() + 54.0, scr.bottom() - 235.0));
                let c_rect = Rect::from_min_size(c_pos, Vec2::new(355.0, 215.0));
                p.rect(c_rect, CornerRadius::same(18), card_bg, Stroke::new(1.0, Color32::WHITE), StrokeKind::Inside);

                let chars_total = full_text.chars().count();
                let typed = if self.skip_typing || crate::ui_style::prefers_reduced_motion() {
                    chars_total
                } else {
                    (((now - self.step_started).max(0.0) * 55.0) as usize).min(chars_total)
                };
                if typed < chars_total { ctx.request_repaint(); }
                let shown_text: String = full_text.chars().take(typed).collect();

                ui.scope_builder(egui::UiBuilder::new().max_rect(c_rect.shrink(18.0)), |ui| {
                    ui.label(egui::RichText::new(format!("ШАГ {} ИЗ {}", self.step + 1, steps.len())).size(10.0).monospace().color(muted));
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(title).size(16.0).strong().color(dark));
                    ui.add_space(8.0);
                    ui.allocate_ui(Vec2::new(ui.available_width(), 68.0), |ui| {
                        ui.label(egui::RichText::new(shown_text).size(12.5).color(body_col));
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        for i in 0..steps.len() {
                            let (dr, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                            let col = if i == self.step { dark } else { Color32::from_rgba_unmultiplied(18, 21, 27, 55) };
                            ui.painter().circle_filled(dr.center(), if i == self.step { 3.5 } else { 2.8 }, col);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let next_lbl = if self.step + 1 == steps.len() { "Завершить" } else { "Продолжить" };
                            let nb = egui::Button::new(egui::RichText::new(next_lbl).strong().size(11.5).color(Color32::WHITE))
                                .fill(dark).corner_radius(CornerRadius::same(255)).min_size(Vec2::new(96.0, 28.0));
                            if ui.add(nb).clicked() {
                                if typed < chars_total { self.skip_typing = true; }
                                else if self.step + 1 < steps.len() {
                                    self.step += 1; self.step_started = now; self.skip_typing = false;
                                } else { self.finish(); }
                            }
                            let sb = egui::Button::new(egui::RichText::new("Пропустить").size(11.5).color(muted))
                                .fill(Color32::TRANSPARENT).stroke(Stroke::NONE).min_size(Vec2::new(78.0, 28.0));
                            if ui.add(sb).clicked() { self.finish(); }
                            if self.step > 0 {
                                let bb = egui::Button::new(egui::RichText::new("Назад").size(11.5).color(body_col))
                                    .fill(Color32::from_rgba_unmultiplied(18, 21, 27, 14)).corner_radius(CornerRadius::same(255)).min_size(Vec2::new(62.0, 28.0));
                                if ui.add(bb).clicked() { self.step -= 1; self.step_started = now; self.skip_typing = false; }
                            }
                        });
                    });
                });
            });
    }
}
