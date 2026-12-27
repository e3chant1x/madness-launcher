use std::sync::{Arc, Mutex};
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum AmbientMode { #[default] Off, Rain, Wind, Portal, Birds }
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SfxEvent { Click, Notify, Launch, Error, Meow, Hiss, CreeperHiss }
#[derive(Default)]
pub struct AudioState { pub volume: f32, pub muted: bool, pub playing: bool, pub play_in_game_bg: bool, pub ambient: AmbientMode, pub tracks: Vec<String>, pub track_idx: usize }
#[derive(Clone, Default)]
pub struct AudioEngine { pub state: Arc<Mutex<AudioState>> }
impl AudioEngine {
    pub fn play(&self, _: SfxEvent) {}
    pub fn set_volume(&self, v: f32) { if let Ok(mut s) = self.state.lock() { s.volume = v; } }
    pub fn set_ambient(&self, _: AmbientMode) {}
}
