use crate::audio::{AudioEngine, SfxEvent};
use eframe::egui::{self, Color32, Stroke};

pub fn render_side_player(ctx: &egui::Context, audio: &AudioEngine, open: &mut bool, ac: Color32) {
    let anim = ctx.animate_bool_with_time(egui::Id::unique("sp_anim"), *open, 0.22);
    let (playing, muted, mut vm, tracks, idx) = {
        let s = audio.state.lock().unwrap_or_else(|e| e.into_inner());
        (s.is_playing, s.muted, s.volume, s.playlist.clone(), s.current_idx)
    };
    if playing { ctx.request_repaint(); }
    let title = tracks.get(idx).map(|t| t.title.clone()).unwrap_or_else(|| "Папка music/ пуста".into());

    if anim > 0.02 {
        let w = 250.0 * anim;
        egui::Area::new(egui::Id::unique("sp_panel"))
            .anchor(egui::Align2::RIGHT_CENTER, egui::vec2(-58.0, 0.0))
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(Color32::from_rgba_unmultiplied(15, 19, 28, (245.0 * anim) as u8))
                    .stroke(Stroke::new(1.3, ac))
                    .corner_radius(12.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_min_size(egui::vec2(w, 125.0));
                        ui.set_max_size(egui::vec2(w, 160.0));
                        ui.horizontal(|ui| {
                            ui.strong(egui::RichText::new("🎛 Плеер и микшер").color(ac));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("📂").on_hover_text("Открыть music/").clicked() {
                                    let d = crate::api::base_dir().join("music");
                                    let _ = std::fs::create_dir_all(&d);
                                    let _ = open::that(d);
                                }
                            });
                        });
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new(&title).small().strong());
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.button("⏮").clicked() { audio.prev_track(); }
                            if ui.add(egui::Button::new(if playing { "⏸ Пауза" } else { "▶ Играть" }).fill(ac)).clicked() { audio.toggle_play_pause(); }
                            if ui.button("⏭").clicked() { audio.next_track(); }
                            if ui.button(if muted { "🔇" } else { "🔊" }).clicked() { audio.toggle_mute(); }
                        });
                        ui.add_space(4.0);
                        if ui.add(egui::Slider::new(&mut vm, 0.0..=1.0).text("🎵 Звук")).changed() { audio.set_volume(vm); }
                    });
            });
    }

    egui::Area::new(egui::Id::unique("sp_btn"))
        .anchor(egui::Align2::RIGHT_CENTER, egui::vec2(-10.0, 0.0))
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(42.0, 42.0), egui::Sense::click());
            if resp.clicked() { *open = !*open; audio.play(SfxEvent::Click); }
            ui.painter().rect_filled(rect, 11.0, Color32::from_rgb(16, 21, 32));
            ui.painter().rect_stroke(rect, 11.0, Stroke::new(1.5, ac), egui::StrokeKind::Inside);
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, if playing { "🎶" } else { "🎵" }, egui::FontId::proportional(19.0), ac);
            resp.on_hover_text("Плеер и микшер");
        });
}
