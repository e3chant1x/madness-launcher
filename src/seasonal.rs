use eframe::egui::{self, Color32, Pos2, Vec2};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SeasonEvent { #[default] Auto, None, NewYear, Halloween, AprilFools }

impl SeasonEvent {
    pub const ALL: [Self; 5] = [Self::Auto, Self::None, Self::NewYear, Self::Halloween, Self::AprilFools];
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "📅 Авто (по дате)",
            Self::None => "Обычный день",
            Self::NewYear => "🎄 Новый год",
            Self::Halloween => "🎃 Хэллоуин",
            Self::AprilFools => "🤡 1 апреля",
        }
    }

    pub fn resolve(self) -> Self {
        if self != Self::Auto { return self; }
        let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let days = (secs / 86400) as i64;
        // Приближённый день года (1..=365)
        let doy = ((days - 18262).rem_euclid(365)) + 1;
        if doy >= 354 || doy <= 10 { Self::NewYear }
        else if (298..=307).contains(&doy) { Self::Halloween }
        else if doy == 91 { Self::AprilFools }
        else { Self::None }
    }
}

pub fn paint_seasonal_garland(ctx: &egui::Context, ev: SeasonEvent) {
    if ev != SeasonEvent::NewYear { return; }
    let scr = ctx.input(|i| i.viewport_rect());
    let t = ctx.input(|i| i.time) as f32;
    let fg = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("ny_garland")));
    let cols = [
        Color32::from_rgb(255, 65, 65),
        Color32::from_rgb(65, 235, 110),
        Color32::from_rgb(75, 165, 255),
        Color32::from_rgb(255, 215, 55),
    ];
    let mut x = 205.0;
    let mut idx = 0usize;
    while x < scr.width() - 30.0 {
        let sag = ((x * 0.04).sin().abs()) * 6.0;
        let p = Pos2::new(x, 34.0 + sag);
        let c = cols[idx % cols.len()];
        let blink = ((t * 3.0 + idx as f32 * 0.9).sin() * 0.5 + 0.5).powf(1.5);
        fg.circle_filled(p, 7.5, Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (75.0 * blink) as u8));
        fg.circle_filled(p, 3.2, Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (130.0 + 125.0 * blink) as u8));
        fg.line_segment([Pos2::new(x, 31.0), p - Vec2::new(0.0, 3.0)], egui::Stroke::new(1.0, Color32::from_rgb(35, 55, 40)));
        x += 34.0;
        idx += 1;
    }
}
