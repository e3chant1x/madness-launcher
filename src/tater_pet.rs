use crate::audio::AudioEngine;
use eframe::egui::{self, Pos2, Rect};
#[derive(Default)]
pub struct TaterPet { pub pos: Pos2 }
impl TaterPet {
    pub fn on_status(&mut self, _: &str) {}
    pub fn render(&mut self, _: &egui::Context, _: &AudioEngine, _: &[Rect], _: Pos2) {}
}
