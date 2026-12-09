use eframe::egui::{self, Color32, CornerRadius, Stroke, Theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum UiSkin { #[default] Modern, Retro, Glassmorphism, Minimalism }

impl UiSkin {
    pub const ALL: [Self; 4] = [Self::Modern, Self::Retro, Self::Glassmorphism, Self::Minimalism];
    pub fn label(self) -> &'static str {
        match self { Self::Modern => "✨ Модерн", Self::Retro => "👾 Ретро (Пиксель)", Self::Glassmorphism => "🪟 Глассморфизм", Self::Minimalism => "◻ Минимализм" }
    }
    pub fn apply(self, ctx: &egui::Context, ac: Color32) {
        let mut style = (*ctx.style_of(Theme::Dark)).clone();
        match self {
            Self::Modern => {
                style.visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
                style.visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
                style.visuals.panel_fill = Color32::from_rgb(15, 19, 28);
            }
            Self::Retro => {
                style.visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;
                style.visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;
                style.visuals.widgets.active.corner_radius = CornerRadius::ZERO;
                style.visuals.window_corner_radius = CornerRadius::ZERO;
                style.visuals.panel_fill = Color32::from_rgb(18, 18, 22);
                style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.5, ac);
            }
            Self::Glassmorphism => {
                style.visuals.widgets.inactive.corner_radius = CornerRadius::same(14);
                style.visuals.widgets.hovered.corner_radius = CornerRadius::same(14);
                style.visuals.panel_fill = Color32::from_rgba_unmultiplied(16, 22, 34, 175);
                style.visuals.window_fill = Color32::from_rgba_unmultiplied(18, 24, 38, 195);
            }
            Self::Minimalism => {
                style.visuals.widgets.inactive.corner_radius = CornerRadius::same(4);
                style.visuals.panel_fill = Color32::from_rgb(14, 15, 18);
                style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
            }
        }
        ctx.set_style_of(Theme::Dark, style);
    }
}
