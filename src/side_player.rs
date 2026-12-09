#![allow(deprecated)]
use crate::audio::{AudioEngine, SfxEvent};
use crate::vinyl_player::VinylPlayerState;
use eframe::egui::{self, Color32, ColorImage, CornerRadius, Pos2, Rect, Shape, Stroke, TextureHandle, TextureOptions, Vec2};
use std::sync::Mutex;

static PLAYER_BG_TEX: Mutex<Option<Option<TextureHandle>>> = Mutex::new(None);

fn get_player_bg(ctx: &egui::Context) -> Option<TextureHandle> {
    let mut guard = PLAYER_BG_TEX.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(ref cached) = *guard { return cached.clone(); }
    let bytes = include_bytes!("../assets/player_bg.jpg");
    if let Ok(img) = image::load_from_memory(bytes) {
        let rgba = img.to_rgba8();
        let cimg = ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
        let tex = ctx.load_texture("vinyl_player_art_bg", cimg, TextureOptions::LINEAR);
        *guard = Some(Some(tex.clone()));
        return Some(tex);
    }
    *guard = Some(None);
    None
}

pub fn render_side_player(ctx: &egui::Context, audio: &AudioEngine, open: &mut bool, vinyl: &mut VinylPlayerState, ac: Color32) {
    let anim = ctx.animate_bool_with_time(egui::Id::new("sp_anim"), *open, 0.22);
    let playing = audio.state.lock().unwrap_or_else(|e| e.into_inner()).is_playing;
    let t = ctx.input(|i| i.time) as f32;
    if playing || anim > 0.02 { ctx.request_repaint(); }

    if anim > 0.02 {
        let w = 262.0 * anim;
        egui::Area::new(egui::Id::new("sp_panel"))
            .anchor(egui::Align2::RIGHT_CENTER, egui::vec2(-58.0, 0.0))
            .show(ctx, |ui| {
                // Резервируем 3 слота в painter ДО отрисовки интерфейса плеера (строго на заднем плане)
                let bg_slot = ui.painter().add(Shape::Noop);
                let art_slot = ui.painter().add(Shape::Noop);
                let dim_slot = ui.painter().add(Shape::Noop);

                let resp = egui::Frame::NONE
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_width(w);
                        ui.set_min_height(320.0);
                        vinyl.render(ui, audio, ac);
                    })
                    .response;

                let panel_rect = resp.rect;
                let inner_rect = panel_rect.shrink(1.5);

                // Заполняем зарезервированные слои под интерфейсом по точному размеру panel_rect
                ui.painter().set(bg_slot, Shape::rect_filled(panel_rect, CornerRadius::same(14), Color32::from_rgb(13, 17, 26)));

                if let Some(tex) = get_player_bg(ctx) {
                    let spd = if playing { 2.1 } else { 0.95 };
                    let float_y = ((t * spd).sin() + 0.3 * (t * spd * 2.0 - 0.5).sin()) * 0.015;
                    let float_x = (t * spd * 0.65).cos() * 0.010;
                    let beat_zoom = if playing { 0.025 + ((t * 4.2).sin().abs()) * 0.015 } else { 0.02 };

                    let tex_sz = tex.size_vec2();
                    let img_aspect = (tex_sz.x / tex_sz.y.max(1.0)).max(0.1);
                    let box_aspect = (inner_rect.width() / inner_rect.height().max(1.0)).max(0.1);
                    let (mut span_u, mut span_v) = if img_aspect > box_aspect {
                        (box_aspect / img_aspect, 1.0)
                    } else {
                        (1.0, img_aspect / box_aspect)
                    };
                    span_u *= 1.0 - beat_zoom * 2.0;
                    span_v *= 1.0 - beat_zoom * 2.0;

                    let cu = (0.52 + float_x).clamp(span_u * 0.5, 1.0 - span_u * 0.5);
                    let cv = (0.48 + float_y).clamp(span_v * 0.5, 1.0 - span_v * 0.5);
                    let uv = Rect::from_min_max(Pos2::new(cu - span_u * 0.5, cv - span_v * 0.5), Pos2::new(cu + span_u * 0.5, cv + span_v * 0.5));
                    let pulse = if playing { 0.88 + (t * 4.2).sin().abs() * 0.12 } else { 0.84 };
                    let mix = 0.36; // 36% окрашивания в акцент текущей темы
                    let tr = ((255.0 * (1.0 - mix) + ac.r() as f32 * mix) * pulse) as u8;
                    let tg = ((255.0 * (1.0 - mix) + ac.g() as f32 * mix) * pulse) as u8;
                    let tb = ((255.0 * (1.0 - mix) + ac.b() as f32 * mix) * pulse) as u8;
                    let tint = Color32::from_rgb(tr, tg, tb);

                    let mut mesh = egui::Mesh::with_texture(tex.id());
                    mesh.add_rect_with_uv(inner_rect, uv, tint);
                    ui.painter().set(art_slot, Shape::mesh(mesh));
                    ui.painter().set(dim_slot, Shape::rect_filled(inner_rect, CornerRadius::same(12), Color32::from_rgba_unmultiplied(10 + ac.r() / 16, 14 + ac.g() / 16, 24 + ac.b() / 16, 108)));
                }

                // Неоновая рамка поверх краёв
                ui.painter().rect_stroke(panel_rect, CornerRadius::same(14), Stroke::new(1.5, ac), egui::StrokeKind::Inside);
            });
    }

    egui::Area::new(egui::Id::new("sp_btn"))
        .anchor(egui::Align2::RIGHT_CENTER, egui::vec2(-10.0, 0.0))
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(42.0, 42.0), egui::Sense::click());
            if resp.clicked() { *open = !*open; audio.play(SfxEvent::Click); }
            ui.painter().rect_filled(rect, CornerRadius::same(11), Color32::from_rgb(16, 21, 32));
            ui.painter().rect_stroke(rect, CornerRadius::same(11), Stroke::new(1.5, ac), egui::StrokeKind::Inside);
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, if playing { "💿" } else { "🎵" }, egui::FontId::proportional(19.0), ac);
            resp.on_hover_text("Виниловый плеер");
        });
}
