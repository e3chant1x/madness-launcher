use eframe::egui::{self, Color32, Rect};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WeatherType { #[default] None, Snow, Rain, CherryPetals, Fireflies, MeteorShower, NetherPortal, SoulFlames }
impl WeatherType {
    pub const ALL: [Self; 1] = [Self::None];
    pub fn label(self) -> &'static str { "Выкл" }
    pub fn from_idx(_: usize) -> Self { Self::None }
    pub fn to_idx(self) -> usize { 0 }
}
#[derive(Default)]
pub struct WeatherEngine { pub target: WeatherType }
impl WeatherEngine {
    pub fn set_weather(&mut self, _: WeatherType) { self.target = WeatherType::None; }
    pub fn update_and_paint(&mut self, _: &egui::Context, _: Rect, _: Color32) {}
    pub fn render_selector_grid(&mut self, ui: &mut egui::Ui, _: Color32) { ui.label("Погода отключена (режим производительности)"); }
}
