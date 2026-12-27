use crate::audio::AudioEngine;
use crate::creeper_diary::CreeperDiary;
use eframe::egui::{self, Pos2, Rect};
#[derive(Default)]
pub struct MascotPet { pub pos: Pos2, pub skin_kind: u8 }
impl MascotPet {
    pub fn react_to_status(&mut self, _: &str, _: &mut CreeperDiary) {}
    pub fn render(&mut self, _: &egui::Context, _: &AudioEngine, _: &[Rect], _: crate::seasonal::SeasonEvent, _: &mut CreeperDiary) {}
}
