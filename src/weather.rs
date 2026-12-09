use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WeatherType {
    None, #[default] Snow, Ash, Spores, Starfield, BasaltDust, CrimsonSpores, WarpedSpores,
    Rain, Fireflies, CherryPetals, NetherPortal, MeteorShower, SoulFlames, Rainbow,
}

impl WeatherType {
    pub const ALL: [Self; 15] = [
        Self::None, Self::Snow, Self::Rain, Self::Ash, Self::Spores, Self::Fireflies, Self::CherryPetals,
        Self::Starfield, Self::MeteorShower, Self::BasaltDust, Self::CrimsonSpores, Self::WarpedSpores,
        Self::NetherPortal, Self::SoulFlames, Self::Rainbow,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Выкл", Self::Snow => "Снег", Self::Rain => "Ливень", Self::Ash => "Пепел",
            Self::Spores => "Споры", Self::Fireflies => "Светлячки", Self::CherryPetals => "Сакура",
            Self::Starfield => "Звёзды", Self::MeteorShower => "Метеоры", Self::BasaltDust => "Базальт",
            Self::CrimsonSpores => "Багрянец", Self::WarpedSpores => "Искажение",
            Self::NetherPortal => "Портал", Self::SoulFlames => "Огонь душ", Self::Rainbow => "🌈 Радуга",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            Self::None => Color32::from_rgb(130, 140, 160), Self::Snow => Color32::from_rgb(230, 245, 255),
            Self::Rain => Color32::from_rgb(95, 175, 255), Self::Ash => Color32::from_rgb(175, 180, 190),
            Self::Spores => Color32::from_rgb(130, 245, 110), Self::Fireflies => Color32::from_rgb(215, 255, 85),
            Self::CherryPetals => Color32::from_rgb(255, 165, 205), Self::Starfield => Color32::from_rgb(255, 245, 200),
            Self::MeteorShower => Color32::from_rgb(255, 215, 130), Self::BasaltDust => Color32::from_rgb(145, 140, 155),
            Self::CrimsonSpores => Color32::from_rgb(255, 75, 105), Self::WarpedSpores => Color32::from_rgb(55, 235, 225),
            Self::NetherPortal => Color32::from_rgb(190, 95, 255), Self::SoulFlames => Color32::from_rgb(50, 230, 245), Self::Rainbow => Color32::from_rgb(255, 120, 240),
        }
    }

    pub fn from_idx(idx: usize) -> Self { Self::ALL.get(idx).copied().unwrap_or(Self::Snow) }
    pub fn to_idx(self) -> usize { Self::ALL.iter().position(|&x| x == self).unwrap_or(1) }
}

struct WDrop { x: f32, y: f32, phase: f32, speed: f32, size: f32 }
pub struct WeatherEngine { pub active: WeatherType, pub target: WeatherType, pub alpha: f32, drops: Vec<WDrop> }

impl Default for WeatherEngine {
    fn default() -> Self {
        let drops = (0..115).map(|i| WDrop {
            x: ((i * 73) % 1000) as f32 / 1000.0, y: ((i * 137) % 1000) as f32 / 1000.0,
            phase: i as f32 * 0.71, speed: 0.65 + ((i * 29) % 70) as f32 / 100.0, size: 1.8 + (i % 3) as f32 * 0.85,
        }).collect();
        Self { active: WeatherType::Snow, target: WeatherType::Snow, alpha: 1.0, drops }
    }
}

impl WeatherEngine {
    pub fn set_weather(&mut self, next: WeatherType) { if self.target != next { self.target = next; } }

    pub fn update_and_paint(&mut self, ctx: &egui::Context) {
        let (dt, t, scr) = (ctx.input(|i| i.stable_dt).clamp(0.001, 0.05), ctx.input(|i| i.time) as f32, ctx.input(|i| i.viewport_rect()));
        if self.active != self.target {
            self.alpha = (self.alpha - dt * 3.2).max(0.0);
            if self.alpha <= 0.01 { self.active = self.target; }
            ctx.request_repaint();
        } else if self.active != WeatherType::None && self.alpha < 1.0 {
            self.alpha = (self.alpha + dt * 2.5).min(1.0);
            ctx.request_repaint();
        }
        if self.active == WeatherType::None || self.alpha <= 0.01 { return; }
        ctx.request_repaint();

        let base_col = self.active.color();
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let clicked = ctx.input(|i| if i.pointer.primary_clicked() { i.pointer.interact_pos() } else { None });
        let fg = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("weather_layer")));
        for (idx, d) in self.drops.iter_mut().enumerate() {
            match self.active {
                WeatherType::None => {}
                WeatherType::Snow => { d.y = (d.y + dt * 0.08 * d.speed).rem_euclid(1.0); d.x = (d.x + (t * 1.4 + d.phase).sin() * dt * 0.025).rem_euclid(1.0); }
                WeatherType::Rain => { d.y = (d.y + dt * 0.85 * d.speed).rem_euclid(1.0); d.x = (d.x + dt * 0.16 * d.speed).rem_euclid(1.0); }
                WeatherType::Ash => { d.y = (d.y + dt * 0.045 * d.speed).rem_euclid(1.0); d.x = (d.x + (t * 0.9 + d.phase).cos() * dt * 0.04).rem_euclid(1.0); }
                WeatherType::CherryPetals => { d.y = (d.y + dt * 0.065 * d.speed).rem_euclid(1.0); d.x = (d.x + (t * 1.8 + d.phase).sin() * dt * 0.07).rem_euclid(1.0); }
                WeatherType::Spores | WeatherType::CrimsonSpores => { d.y = (d.y - dt * 0.055 * d.speed).rem_euclid(1.0); d.x = (d.x + (t * 1.2 + d.phase).sin() * dt * 0.03).rem_euclid(1.0); }
                WeatherType::WarpedSpores => { d.y = (d.y - dt * 0.065 * d.speed).rem_euclid(1.0); d.x = (d.x + (t * 2.1 + d.phase).sin() * dt * 0.045).rem_euclid(1.0); }
                WeatherType::Fireflies => { d.x = (d.x + (t * 1.1 + d.phase).sin() * dt * 0.04).rem_euclid(1.0); d.y = (d.y + (t * 1.3 + d.phase * 1.3).cos() * dt * 0.035).rem_euclid(1.0); }
                WeatherType::BasaltDust => { let gust = 1.0 + (t * 1.7 + d.phase * 0.3).sin().max(0.0) * 1.8; d.x = (d.x + dt * 0.22 * d.speed * gust).rem_euclid(1.0); }
                WeatherType::MeteorShower => { if idx % 5 == 0 { d.x = (d.x + dt * 0.45 * d.speed).rem_euclid(1.0); d.y = (d.y + dt * 0.32 * d.speed).rem_euclid(1.0); } }
                WeatherType::NetherPortal => {
                    let (dx, dy) = (0.5 - d.x, 0.5 - d.y); let dist = (dx * dx + dy * dy).sqrt().max(0.02);
                    if dist < 0.05 { d.x = ((idx * 53) % 100) as f32 / 100.0; d.y = if idx % 2 == 0 { 0.02 } else { 0.98 }; }
                    else { d.x += (dx / dist * 0.14 - dy / dist * 0.18) * dt; d.y += (dy / dist * 0.14 + dx / dist * 0.18) * dt; }
                }
                WeatherType::SoulFlames => { d.y = (d.y - dt * 0.16 * d.speed).rem_euclid(1.0); d.x = (d.x + (t * 3.2 + d.phase).sin() * dt * 0.02).rem_euclid(1.0); }
                WeatherType::Starfield | WeatherType::Rainbow => {}
            }
            let mut pos = Pos2::new(scr.left() + d.x * scr.width(), scr.top() + d.y * scr.height());
            // Интерактивная реакция на мышь!
            if let Some(mp) = pointer {
                let delta = pos - mp;
                let dist = delta.length();
                if dist < 95.0 && dist > 1.0 {
                    match self.active {
                        WeatherType::Spores | WeatherType::CrimsonSpores | WeatherType::WarpedSpores | WeatherType::CherryPetals => {
                            let push = (delta / dist) * ((95.0 - dist) * 0.004);
                            d.x = (d.x + push.x).rem_euclid(1.0);
                            d.y = (d.y + push.y).rem_euclid(1.0);
                        }
                        WeatherType::Fireflies => {
                            let pull = (delta / dist) * (dt * 0.18);
                            d.x = (d.x - pull.x).rem_euclid(1.0);
                            d.y = (d.y - pull.y).rem_euclid(1.0);
                        }
                        _ => {}
                    }
                }
            }
            if let Some(cp) = clicked {
                if pos.distance(cp) < 22.0 {
                    d.y = 0.01;
                    d.x = ((idx as f32 * 0.37).fract()).abs();
                    fg.circle_stroke(cp, 14.0, Stroke::new(1.5, base_col));
                }
            }
            pos = Pos2::new(scr.left() + d.x * scr.width(), scr.top() + d.y * scr.height());
            if self.active == WeatherType::Rainbow {
                d.y = (d.y + dt * 0.16 * d.speed).rem_euclid(1.0);
                let r = ((t * 3.0 + d.phase).sin() * 127.0 + 128.0) as u8;
                let g = ((t * 3.0 + d.phase + 2.0).sin() * 127.0 + 128.0) as u8;
                let b = ((t * 3.0 + d.phase + 4.0).sin() * 127.0 + 128.0) as u8;
                fg.circle_filled(pos, d.size * 1.2, Color32::from_rgba_unmultiplied(r, g, b, (220.0 * self.alpha) as u8));
                continue;
            }
            match self.active {
                WeatherType::Rain => { fg.line_segment([pos, pos + Vec2::new(3.0, 14.0)], Stroke::new(1.3, Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), (155.0 * self.alpha) as u8))); },
                WeatherType::MeteorShower if idx % 5 == 0 => { fg.line_segment([pos - Vec2::new(38.0, 26.0), pos], Stroke::new(2.0, Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), (90.0 * self.alpha) as u8))); fg.circle_filled(pos, 2.8, Color32::from_rgba_unmultiplied(255, 245, 210, (235.0 * self.alpha) as u8)); }
                WeatherType::CherryPetals => { let (s, c) = (t * 2.5 + d.phase).sin_cos(); fg.line_segment([pos - Vec2::new(c * 4.5, s * 4.5), pos + Vec2::new(c * 4.5, s * 4.5)], Stroke::new(3.2, Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), (205.0 * self.alpha) as u8))); }
                WeatherType::Fireflies => { let pulse = 0.2 + 0.8 * ((t * 3.0 + d.phase * 1.5).sin() * 0.5 + 0.5); fg.circle_filled(pos, d.size * 2.5, Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), (45.0 * self.alpha * pulse) as u8)); fg.circle_filled(pos, d.size * 0.9, Color32::from_rgba_unmultiplied(255, 255, 210, (235.0 * self.alpha * pulse) as u8)); }
                WeatherType::SoulFlames => { let fade = d.y.clamp(0.0, 1.0); fg.circle_filled(pos, d.size * (0.5 + fade), Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), (210.0 * self.alpha * fade) as u8)); }
                _ if self.active != WeatherType::MeteorShower => { let tw = if self.active == WeatherType::Starfield { 0.25 + 0.75 * ((t * 2.4 + d.phase * 2.0).sin() * 0.5 + 0.5) } else { 0.78 }; fg.circle_filled(pos, d.size, Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), (210.0 * self.alpha * tw) as u8)); }
                _ => {}
            }
        }
    }

    pub fn render_selector_grid(&mut self, ui: &mut egui::Ui, ac: Color32) -> bool {
        let (mut changed, t) = (false, ui.input(|i| i.time) as f32);
        ui.horizontal_wrapped(|ui| {
            for &wt in &WeatherType::ALL {
                let is_sel = self.target == wt;
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(92.0, 92.0), Sense::click());
                let hov = ui.ctx().animate_bool_with_time(ui.scope_id().with(("wc", wt.to_idx())), resp.hovered(), 0.14);
                if resp.hovered() { ui.ctx().request_repaint(); }
                ui.painter().rect_filled(rect, CornerRadius::same(12), if is_sel { Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 26) } else { Color32::from_rgba_unmultiplied(20, 25, 36, 230) });
                ui.painter().rect_stroke(rect, CornerRadius::same(12), Stroke::new(if is_sel { 2.0 } else { 1.0 }, if is_sel || hov > 0.1 { ac } else { Color32::from_rgba_unmultiplied(255, 255, 255, 24) }), egui::StrokeKind::Inside);
                let (p_col, at, box_r) = (wt.color(), if hov > 0.05 || is_sel { t } else { 0.0 }, Rect::from_min_max(rect.min + Vec2::new(12.0, 10.0), rect.max - Vec2::new(12.0, 26.0)));
                if wt == WeatherType::None { ui.painter().text(box_r.center(), egui::Align2::CENTER_CENTER, "🚫", egui::FontId::proportional(20.0), p_col); }
                else {
                    for k in 0..8 {
                        let kf = k as f32; let (mut nx, mut ny) = (((k * 37) % 100) as f32 / 100.0, ((k * 61) % 100) as f32 / 100.0);
                        match wt {
                            WeatherType::Rain => { ny = (ny + at * 0.9).rem_euclid(1.0); nx = (nx + at * 0.2).rem_euclid(1.0); }
                            WeatherType::Snow | WeatherType::Ash | WeatherType::CherryPetals => { ny = (ny + at * 0.25).rem_euclid(1.0); nx = (nx + (at * 2.0 + kf).sin() * 0.09).rem_euclid(1.0); }
                            WeatherType::Spores | WeatherType::CrimsonSpores | WeatherType::WarpedSpores | WeatherType::SoulFlames => { ny = (ny - at * 0.3).rem_euclid(1.0); }
                            WeatherType::BasaltDust | WeatherType::MeteorShower => { nx = (nx + at * 0.65).rem_euclid(1.0); }
                            WeatherType::NetherPortal => { let a = at * 2.5 + kf * 0.8; nx = 0.5 + a.cos() * 0.32; ny = 0.5 + a.sin() * 0.32; }
                            _ => {}
                        }
                        let pt = Pos2::new(box_r.left() + nx * box_r.width(), box_r.top() + ny * box_r.height());
                        if wt == WeatherType::Rain { ui.painter().line_segment([pt, pt + Vec2::new(2.0, 8.0)], Stroke::new(1.3, p_col)); }
                        else { ui.painter().circle_filled(pt, 2.3, p_col); }
                    }
                }
                ui.painter().text(Pos2::new(rect.center().x, rect.bottom() - 13.0), egui::Align2::CENTER_CENTER, wt.label(), egui::FontId::proportional(11.0), if is_sel { ac } else { Color32::WHITE });
                if resp.clicked() { self.set_weather(wt); changed = true; }
            }
        });
        changed
    }
}
