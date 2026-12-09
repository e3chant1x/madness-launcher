use crate::icons::IconCache;
use crate::instances::Instance;
use crate::vfx::VfxEngine;
use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::path::PathBuf;

pub struct PanoramaState {
    pub cached_inst_id: String,
    pub screenshots: Vec<PathBuf>,
    pub carousel_offset: f32,
    pub launch_fade: f32,
    pub last_idx: usize,
}

impl Default for PanoramaState {
    fn default() -> Self {
        Self {
            cached_inst_id: String::new(),
            screenshots: Vec::new(),
            carousel_offset: 0.0,
            launch_fade: 0.0,
            last_idx: usize::MAX,
        }
    }
}

impl PanoramaState {
    pub fn refresh_screenshots(&mut self, inst: &Instance) {
        if self.cached_inst_id == inst.id {
            return;
        }
        self.cached_inst_id = inst.id.clone();
        self.screenshots.clear();
        let dir = inst.dir().join("screenshots");
        if let Ok(entries) = std::fs::read_dir(&dir) {
            let mut files: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.extension()
                        .and_then(|s| s.to_str())
                        .map(|ext| matches!(ext.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg"))
                        .unwrap_or(false)
                })
                .collect();
            files.sort();
            // Берём до 3 последних скриншотов
            for p in files.into_iter().rev().take(3) {
                self.screenshots.push(p);
            }
        }
    }
}

pub enum PanoramaAction {
    None,
    Launch,
    QuickLaunch,
    PrevInstance,
    NextInstance,
    OpenEditor,
    CreateNew,
}

pub fn render_panorama(
    ui: &mut egui::Ui,
    state: &mut PanoramaState,
    instances: &[Instance],
    selected_idx: usize,
    is_busy: bool,
    icons: &IconCache,
    vfx: &mut VfxEngine,
) -> PanoramaAction {
    let mut action = PanoramaAction::None;
    let accent = vfx.accent();
    let dt = ui.input(|i| i.stable_dt).clamp(0.001, 0.05);
    let time = ui.input(|i| i.time) as f32;

    if instances.is_empty() {
        ui.centered_and_justified(|ui| {
            egui::Frame::group(ui.style()).corner_radius(CornerRadius::same(16)).show(ui, |ui| {
                ui.add_space(16.0);
                ui.heading("Добро пожаловать в Madness Launcher");
                ui.add_space(6.0);
                ui.label("Создайте свою первую сборку, чтобы открыть интерактивную панораму.");
                ui.add_space(12.0);
                if ui.add(egui::Button::new(egui::RichText::new("+ Создать сборку").strong().color(Color32::from_rgb(12, 16, 20))).fill(accent).min_size(Vec2::new(190.0, 38.0))).clicked() {
                    action = PanoramaAction::CreateNew;
                }
                ui.add_space(16.0);
            });
        });
        return action;
    }

    let idx = selected_idx.min(instances.len() - 1);
    if state.last_idx != idx {
        if state.last_idx != usize::MAX {
            state.carousel_offset = if idx > state.last_idx { 120.0 } else { -120.0 };
        }
        state.last_idx = idx;
    }
    state.carousel_offset *= (1.0 - dt * 11.0).max(0.0);
    let target_fade = if is_busy { 1.0 } else { 0.0 };
    state.launch_fade += (target_fade - state.launch_fade) * (dt * 7.0).min(1.0);
    if state.carousel_offset.abs() > 0.4 || (state.launch_fade - target_fade).abs() > 0.01 || is_busy {
        ui.ctx().request_repaint();
    }

    let inst = &instances[idx];
    state.refresh_screenshots(inst);

    let area = ui.available_rect_before_wrap();
    let float_w = (area.width() - 48.0).clamp(440.0, 680.0);
    let float_h = 104.0;
    let float_rect = Rect::from_center_size(
        Pos2::new(area.center().x + state.carousel_offset * 0.45, area.bottom() - float_h * 0.5 - 22.0),
        Vec2::new(float_w, float_h),
    );

    // 1. Веер из 3 верхних карточек-скриншотов, выходящих из поплавка
    let card_alpha = ((1.0 - state.launch_fade * 0.85) * 255.0) as u8;
    let card_w = (float_w * 0.34).clamp(155.0, 225.0);
    let card_h = (card_w * 0.60).clamp(92.0, 134.0);
    for i in 0..3usize {
        let rel = i as f32 - 1.0; // -1, 0, +1
        let arch_y = if i == 1 { -18.0 } else { 6.0 };
        let base_center = Pos2::new(
            float_rect.center().x + rel * (card_w * 0.86) + state.carousel_offset,
            float_rect.top() - card_h * 0.5 - 16.0 + arch_y,
        );
        let hit_rect = Rect::from_center_size(base_center, Vec2::new(card_w, card_h));
        let resp = ui.interact(hit_rect, ui.scope_id().with(("pano_card", i)), Sense::hover());
        let hov_t = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.14);
        let draw_rect = Rect::from_center_size(
            base_center + Vec2::new(0.0, -10.0 * hov_t),
            Vec2::new(card_w, card_h) * (1.0 + 0.08 * hov_t),
        );
        vfx.snow.add_ledge(draw_rect);
        let p = ui.painter();
        p.rect_filled(draw_rect.translate(Vec2::new(0.0, 6.0)), 12.0, Color32::from_rgba_unmultiplied(0, 0, 0, (120.0 * (card_alpha as f32 / 255.0)) as u8));
        p.rect_filled(draw_rect, 12.0, Color32::from_rgba_unmultiplied(18, 23, 34, card_alpha));

        if let Some(shot_path) = state.screenshots.get(i) {
            if let Some((src, _)) = icons.local_icon_and_color(ui.ctx(), shot_path) {
                egui::Image::new(src).corner_radius(11.0).tint(Color32::from_white_alpha(card_alpha)).paint_at(ui, draw_rect.shrink(2.0));
            }
        } else {
            let titles = ["МИР СБОРКИ", "Шейдеры & VFX", "Скриншоты (F2)"];
            p.text(draw_rect.center() - Vec2::new(0.0, 8.0), egui::Align2::CENTER_CENTER, titles[i], FontId::proportional(12.5), Color32::from_rgba_unmultiplied(215, 225, 240, card_alpha));
            p.text(draw_rect.center() + Vec2::new(0.0, 10.0), egui::Align2::CENTER_CENTER, format!("MC {} • {}", inst.mc_version, inst.loader_name), FontId::monospace(10.0), Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), card_alpha));
        }
        let stroke_a = if hov_t > 0.05 { card_alpha } else { (card_alpha as f32 * 0.45) as u8 };
        p.rect_stroke(draw_rect, 12.0, Stroke::new(1.2 + hov_t, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), stroke_a)), egui::StrokeKind::Inside);
    }

    // 2. Главный нижний блок-поплавок (пилюля) с пульсацией при запуске
    vfx.snow.add_ledge(float_rect);
    let pulse = if is_busy { 0.5 + 0.5 * (time * 5.0).sin() } else { 0.0 };
    let p = ui.painter();
    p.rect_filled(float_rect.expand(4.0 + pulse * 4.0), 24.0, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), (22.0 + pulse * 42.0) as u8));
    p.rect_filled(float_rect, 22.0, Color32::from_rgba_unmultiplied(16, 20, 30, 245));
    p.rect_stroke(float_rect, 22.0, Stroke::new(1.8 + pulse * 0.8, accent), egui::StrokeKind::Inside);

    let inner = float_rect.shrink2(Vec2::new(16.0, 12.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.horizontal_centered(|ui| {
            let icon_info = icons.local_icon_and_color(ui.ctx(), &inst.icon_path());
            let dom_col = icon_info.as_ref().and_then(|(_, c)| *c).or(Some(accent));
            let ch = inst.name.chars().next().unwrap_or('M').to_uppercase().to_string();
            crate::vfx::glowing_icon(ui, vfx, icon_info.map(|(s, _)| s), &ch, 58.0, dom_col);
            ui.add_space(10.0);

            ui.vertical(|ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if instances.len() > 1 {
                        if ui.small_button("◀").on_hover_text("Предыдущая сборка").clicked() { action = PanoramaAction::PrevInstance; }
                        if ui.small_button("▶").on_hover_text("Следующая сборка").clicked() { action = PanoramaAction::NextInstance; }
                    }
                    ui.label(egui::RichText::new(&inst.name).size(17.5).strong().color(Color32::WHITE));
                });
                let mods_cnt = crate::mod_versions::load_manifest(&inst.dir()).len();
                ui.label(
                    egui::RichText::new(format!("Minecraft {} • {} • Модов: {}", inst.mc_version, inst.loader_name, mods_cnt))
                        .size(12.0)
                        .color(Color32::from_rgb(165, 180, 205)),
                );
                ui.horizontal(|ui| {
                    if ui.small_button("⚙ Настроить").clicked() { action = PanoramaAction::OpenEditor; }
                    if ui.small_button("+ Новая").clicked() { action = PanoramaAction::CreateNew; }
                });
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let play_btn = egui::Button::new(
                    egui::RichText::new(if is_busy { "ЗАПУСК..." } else { "▶  ИГРАТЬ" })
                        .size(15.5)
                        .strong()
                        .color(Color32::from_rgb(10, 14, 20)),
                )
                .min_size(Vec2::new(146.0, 48.0))
                .corner_radius(CornerRadius::same(16))
                .fill(accent);
                if ui.add_enabled(!is_busy, play_btn).clicked() {
                    action = PanoramaAction::Launch;
                }
            });
        });
    });

    action
}
