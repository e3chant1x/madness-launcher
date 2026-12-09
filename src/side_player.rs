use crate::audio::{AudioEngine, SfxEvent};
use crate::vinyl_player::VinylPlayerState;
use eframe::egui::{self, Color32, Stroke};

pub fn render_side_player(ctx: &egui::Context, audio: &AudioEngine, open: &mut bool, vinyl: &mut VinylPlayerState, ac: Color32) {
    let anim = ctx.animate_bool_with_time(egui::Id::unique("sp_anim"), *open, 0.22);
    let playing = audio.state.lock().unwrap_or_else(|e| e.into_inner()).is_playing;
    if playing { ctx.request_repaint(); }

    if anim > 0.02 {
        let w = 262.0 * anim;
        egui::Area::new(egui::Id::unique("sp_panel"))
            .anchor(egui::Align2::RIGHT_CENTER, egui::vec2(-58.0, 0.0))
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(Color32::from_rgba_unmultiplied(15, 19, 28, (246.0 * anim) as u8))
                    .stroke(Stroke::new(1.3, ac))
                    .corner_radius(14.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_min_size(egui::vec2(w, 305.0));
                        ui.set_max_size(egui::vec2(w, 340.0));
                        vinyl.render(ui, audio, ac);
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
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, if playing { "💿" } else { "🎵" }, egui::FontId::proportional(19.0), ac);
            resp.on_hover_text("Виниловый плеер");
        });
}
