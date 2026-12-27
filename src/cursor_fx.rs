use eframe::egui::{self, Color32, Pos2};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CursorStyle { #[default] NeonArrow }
impl CursorStyle {
    pub const ALL: [Self; 1] = [Self::NeonArrow];
    pub fn label(self) -> &'static str { "Системный" }
}
pub fn paint_cursor(_: &egui::Context, _: CursorStyle, _: Color32, _: &mut Vec<Pos2>) {}
