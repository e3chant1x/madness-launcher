use eframe::egui::{self, Color32, Rect};
#[derive(Default)]
pub struct SnowEngine { pub ledges: Vec<Rect>, pub active: bool, pub intensity: usize }
impl SnowEngine {
    pub fn add_ledge(&mut self, _: Rect) {}
    pub fn update_and_paint(&mut self, _: &egui::Context, _: Rect, _: Color32) {}
}
