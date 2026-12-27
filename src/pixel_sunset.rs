use eframe::egui::{self, Vec2};
#[derive(Default)]
pub struct PixelSunsetBg { pub enabled: bool }
impl PixelSunsetBg {
    pub fn update_and_paint(&mut self, _: &egui::Context, _: Vec2) {}
}
