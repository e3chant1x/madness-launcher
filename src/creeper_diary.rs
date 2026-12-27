use crate::instances::Instance;
use eframe::egui::{self, Color32};
#[derive(Default)]
pub struct CreeperDiary;
impl CreeperDiary {
    pub fn log(&mut self, _: impl Into<String>) {}
    pub fn unlock_achievement(&mut self, _: &str) {}
    pub fn scan_crash_for_quest(&mut self, _: &Instance) {}
    pub fn render_quest_and_diary(&mut self, _: &mut egui::Ui, _: Color32) {}
}
