use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WeatherType {
    None,
    #[default]
    Snow,
    Rain,
    CherryPetals,
    Fireflies,
    MeteorShower,
    NetherPortal,
    SoulFlames,
}

impl WeatherType {
    pub const ALL: [Self; 8] = [
        Self::None,
        Self::Snow,
        Self::Rain,
        Self::CherryPetals,
        Self::Fireflies,
        Self::MeteorShower,
        Self::NetherPortal,
        Self::SoulFlames,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Выкл",
            Self::Snow => "❄ Снег",
            Self::Rain => "🌧 Ливень",
            Self::CherryPetals => "🌸 Сакура",
            Self::Fireflies => "✨ Светлячки",
            Self::MeteorShower => "☄ Метеоры",
            Self::NetherPortal => "🌀 Портал",
            Self::SoulFlames => "🔥 Огонь душ",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            Self::None => Color32::from_rgb(130, 140, 160),
            Self::Snow => Color32::from_rgb(230, 245, 255),
            Self::Rain => Color32::from_rgb(95, 175, 255),
            Self::CherryPetals => Color32::from_rgb(255, 165, 205),
            Self::Fireflies => Color32::from_rgb(215, 255, 85),
            Self::MeteorShower => Color32::from_rgb(255, 215, 130),
            Self::NetherPortal => Color32::from_rgb(190, 95, 255),
            Self::SoulFlames => Color32::from_rgb(50, 230, 245),
        }
    }

    pub fn from_idx(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(Self::Snow)
    }

    pub fn to_idx(self) -> usize {
        Self::ALL.iter().position(|&x| x == self).unwrap_or(1)
    }
}

struct WDrop {
    x: f32,
    y: f32,
    phase: f32,
    speed: f32,
    size: f32,
}

pub struct WeatherEngine {
    pub active: WeatherType,
    pub target: WeatherType,
    pub alpha: f32,
    drops: Vec<WDrop>,
}

impl Default for WeatherEngine {
    fn default() -> Self {
        let drops = (0..75)
            .map(|i| WDrop {
                x: ((i * 73) % 1000) as f32 / 1000.0,
                y: ((i * 137) % 1000) as f32 / 1000.0,
                phase: i as f32 * 0.71,
                speed: 0.65 + ((i * 29) % 70) as f32 / 100.0,
                size: 1.8 + (i % 3) as f32 * 0.85,
            })
            .collect();
        Self {
            active: WeatherType::Snow,
            target: WeatherType::Snow,
            alpha: 1.0,
            drops,
        }
    }
}

impl WeatherEngine {
    pub fn set_weather(&mut self, next: WeatherType) {
        self.target = next;
    }

    pub fn render_selector_grid(&mut self, ui: &mut egui::Ui, ac: Color32) {
        let t = ui.input(|i| i.time) as f32;
        ui.horizontal_wrapped(|ui| {
            for &wt in &WeatherType::ALL {
                let sel = self.target == wt;
                let col = wt.color();
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(112.0, 56.0), Sense::click());
                let p = ui.painter();
                p.rect_filled(
                    rect,
                    CornerRadius::same(8),
                    if sel {
                        Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 36)
                    } else {
                        Color32::from_rgb(22, 27, 38)
                    },
                );
                p.rect_stroke(
                    rect,
                    CornerRadius::same(8),
                    Stroke::new(if sel { 1.8 } else { 1.0 }, if sel { ac } else { col }),
                    egui::StrokeKind::Inside,
                );

                // Живой предпросмотр физики частиц в карточке при наведении
                if resp.hovered() && wt != WeatherType::None {
                    for k in 0..7 {
                        let fk = k as f32;
                        let px = rect.left() + 14.0 + ((fk * 17.0 + t * 22.0) % (rect.width() - 28.0));
                        let py = rect.top() + 10.0 + ((fk * 11.0 + t * 28.0) % (rect.height() - 24.0));
                        p.circle_filled(Pos2::new(px, py), 1.8, col);
                    }
                    ui.ctx().request_repaint();
                }

                p.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    wt.label(),
                    egui::FontId::proportional(12.5),
                    if sel { Color32::WHITE } else { col },
                );
                if resp.clicked() {
                    self.set_weather(wt);
                }
            }
        });
    }

    pub fn update_and_paint(&mut self, ctx: &egui::Context, scr: Rect, _ac: Color32) {
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
        let t = ctx.input(|i| i.time) as f32;
        let ptr = ctx.input(|i| i.pointer.hover_pos());

        if self.active != self.target {
            self.alpha = (self.alpha - dt * 3.5).max(0.0);
            if self.alpha <= 0.01 {
                self.active = self.target;
            }
            ctx.request_repaint();
        } else if self.active != WeatherType::None && self.alpha < 1.0 {
            self.alpha = (self.alpha + dt * 3.5).min(1.0);
            ctx.request_repaint();
        }

        if self.active == WeatherType::None || self.alpha <= 0.01 {
            return;
        }

        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("weather_particles_layer"),
        ));
        let base_c = self.active.color();
        let a = (self.alpha * 195.0) as u8;
        let col = Color32::from_rgba_unmultiplied(base_c.r(), base_c.g(), base_c.b(), a);

        for d in &mut self.drops {
            match self.active {
                WeatherType::Snow => {
                    d.y = (d.y + dt * 0.06 * d.speed).rem_euclid(1.0);
                    d.x = (d.x + (t * 0.9 + d.phase).sin() * dt * 0.025).rem_euclid(1.0);
                }
                WeatherType::Rain => {
                    d.y = (d.y + dt * 0.65 * d.speed).rem_euclid(1.0);
                    d.x = (d.x - dt * 0.14).rem_euclid(1.0);
                }
                WeatherType::CherryPetals => {
                    d.y = (d.y + dt * 0.08 * d.speed).rem_euclid(1.0);
                    d.x = (d.x + dt * 0.05 + (t * 1.6 + d.phase).sin() * dt * 0.04).rem_euclid(1.0);
                }
                WeatherType::Fireflies => {
                    d.x = (d.x + (t * 0.8 + d.phase).cos() * dt * 0.03).rem_euclid(1.0);
                    d.y = (d.y + (t * 1.1 + d.phase * 1.3).sin() * dt * 0.03).rem_euclid(1.0);
                }
                WeatherType::MeteorShower => {
                    d.y = (d.y + dt * 0.42 * d.speed).rem_euclid(1.0);
                    d.x = (d.x - dt * 0.36 * d.speed).rem_euclid(1.0);
                }
                WeatherType::NetherPortal => {
                    let dx = 0.5 - d.x;
                    let dy = 0.5 - d.y;
                    d.x += dx * dt * 0.45 * d.speed;
                    d.y += dy * dt * 0.45 * d.speed;
                    if dx.abs() < 0.04 && dy.abs() < 0.04 {
                        d.x = ((d.phase * 37.0).sin() * 0.5 + 0.5).clamp(0.02, 0.98);
                        d.y = if (d.phase as i32) % 2 == 0 { 0.02 } else { 0.98 };
                    }
                }
                WeatherType::SoulFlames => {
                    d.y = (d.y - dt * 0.14 * d.speed).rem_euclid(1.0);
                    d.x = (d.x + (t * 2.2 + d.phase).sin() * dt * 0.02).rem_euclid(1.0);
                }
                WeatherType::None => {}
            }

            let mut pos = Pos2::new(scr.left() + d.x * scr.width(), scr.top() + d.y * scr.height());
            if let Some(mp) = ptr {
                let diff = pos - mp;
                let dist = diff.length();
                if dist < 95.0 && dist > 1.0 {
                    pos += (diff / dist) * (95.0 - dist) * 0.25;
                }
            }

            match self.active {
                WeatherType::Rain => {
                    painter.line_segment([pos, pos + Vec2::new(-3.0, 12.0)], Stroke::new(1.2, col));
                }
                WeatherType::MeteorShower => {
                    painter.line_segment([pos, pos + Vec2::new(18.0, -16.0)], Stroke::new(1.8, col));
                    painter.circle_filled(pos, d.size, Color32::WHITE);
                }
                WeatherType::Fireflies => {
                    let pulse = ((t * 3.0 + d.phase).sin() * 0.5 + 0.5).powf(1.5);
                    let fc = Color32::from_rgba_unmultiplied(base_c.r(), base_c.g(), base_c.b(), (a as f32 * pulse) as u8);
                    painter.circle_filled(pos, d.size * 2.2, Color32::from_rgba_unmultiplied(base_c.r(), base_c.g(), base_c.b(), (35.0 * pulse) as u8));
                    painter.circle_filled(pos, d.size * 0.9, fc);
                }
                _ => {
                    painter.circle_filled(pos, d.size, col);
                }
            }
        }
        ctx.request_repaint();
    }
}
