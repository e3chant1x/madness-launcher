use eframe::egui;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SeasonEvent { #[default] None, Auto, NewYear, Halloween, AprilFools }
impl SeasonEvent {
    pub const ALL: [Self; 1] = [Self::None];
    pub fn label(self) -> &'static str { "Выкл" }
    pub fn resolve(self) -> Self { Self::None }
}
pub fn paint_seasonal_garland(_: &egui::Context, _: SeasonEvent) {}
