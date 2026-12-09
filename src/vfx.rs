use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MadnessThemeId {
    Emerald, Sapphire, Cyan, Amethyst, Pink, Ruby, Amber,
    BloodMoon, Matrix, Cyberpunk, TokyoSunset, ArcticIce, ToxicLime, RoyalGold,
    Synthwave, DeepOcean, MintFrost, NetherLava, EnderVoid,
    CopperOxide, MidnightRose, PhantomSilver, ElectricLime, CobaltStorm,
    PeachSunset, SculkPulse, HoneyAmber, NeonGrape, CherryBlossom,
}

impl MadnessThemeId {
    pub const ALL: [Self; 29] = [
        Self::Emerald, Self::Sapphire, Self::Cyan, Self::Amethyst, Self::Pink, Self::Ruby, Self::Amber,
        Self::BloodMoon, Self::Matrix, Self::Cyberpunk, Self::TokyoSunset, Self::ArcticIce, Self::ToxicLime, Self::RoyalGold,
        Self::Synthwave, Self::DeepOcean, Self::MintFrost, Self::NetherLava, Self::EnderVoid,
        Self::CopperOxide, Self::MidnightRose, Self::PhantomSilver, Self::ElectricLime, Self::CobaltStorm,
        Self::PeachSunset, Self::SculkPulse, Self::HoneyAmber, Self::NeonGrape, Self::CherryBlossom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Emerald => "Изумруд", Self::Sapphire => "Сапфир", Self::Cyan => "Бирюза",
            Self::Amethyst => "Аметист", Self::Pink => "Розовый", Self::Ruby => "Рубин",
            Self::Amber => "Янтарь", Self::BloodMoon => "Кровавая луна", Self::Matrix => "Матрица",
            Self::Cyberpunk => "Киберпанк", Self::TokyoSunset => "Закат в Токио", Self::ArcticIce => "Арктический лёд",
            Self::ToxicLime => "Токсичный лайм", Self::RoyalGold => "Королевское золото",
            Self::Synthwave => "Синтвейв 80-х", Self::DeepOcean => "Марианская впадина", Self::MintFrost => "Мятный иней",
            Self::NetherLava => "Лава Незера", Self::EnderVoid => "Пустота Энда", Self::CopperOxide => "Окисленная медь",
            Self::MidnightRose => "Полночная роза", Self::PhantomSilver => "Фантомное серебро",
            Self::ElectricLime => "Электрик-лайм", Self::CobaltStorm => "Кобальтовый шторм",
            Self::PeachSunset => "Персиковый закат", Self::SculkPulse => "Скалковый импульс",
            Self::HoneyAmber => "Мёд и янтарь", Self::NeonGrape => "Неоновый виноград",
            Self::CherryBlossom => "Цветущая сакура",
        }
    }

    pub fn primary_rgb(self) -> (u8, u8, u8) {
        match self {
            Self::Emerald => (27, 217, 106), Self::Sapphire => (59, 130, 246), Self::Cyan => (34, 211, 238),
            Self::Amethyst => (168, 85, 247), Self::Pink => (244, 114, 182), Self::Ruby => (244, 63, 94),
            Self::Amber => (245, 158, 11), Self::BloodMoon => (185, 28, 28), Self::Matrix => (0, 255, 65),
            Self::Cyberpunk => (250, 204, 21), Self::TokyoSunset => (255, 94, 126), Self::ArcticIce => (186, 230, 253),
            Self::ToxicLime => (163, 230, 53), Self::RoyalGold => (251, 191, 36),
            Self::Synthwave => (255, 56, 184), Self::DeepOcean => (41, 121, 255), Self::MintFrost => (46, 229, 157),
            Self::NetherLava => (255, 87, 34), Self::EnderVoid => (124, 77, 255), Self::CopperOxide => (56, 178, 156),
            Self::MidnightRose => (233, 30, 99), Self::PhantomSilver => (176, 190, 197), Self::ElectricLime => (174, 234, 0),
            Self::CobaltStorm => (0, 176, 255), Self::PeachSunset => (255, 138, 101), Self::SculkPulse => (0, 172, 193),
            Self::HoneyAmber => (255, 179, 0), Self::NeonGrape => (213, 0, 249), Self::CherryBlossom => (255, 175, 204),
        }
    }

    pub fn secondary_rgb(self) -> (u8, u8, u8) {
        match self {
            Self::Emerald => (55, 140, 255), Self::Sapphire => (99, 102, 241), Self::Cyan => (16, 185, 129),
            Self::Amethyst => (236, 72, 153), Self::Pink => (168, 85, 247), Self::Ruby => (249, 115, 22),
            Self::Amber => (234, 179, 8), Self::BloodMoon => (69, 10, 10), Self::Matrix => (0, 115, 30),
            Self::Cyberpunk => (6, 182, 212), Self::TokyoSunset => (99, 102, 241), Self::ArcticIce => (56, 189, 248),
            Self::ToxicLime => (16, 185, 129), Self::RoyalGold => (147, 51, 234),
            Self::Synthwave => (0, 229, 255), Self::DeepOcean => (0, 212, 255), Self::MintFrost => (14, 165, 233),
            Self::NetherLava => (255, 193, 7), Self::EnderVoid => (224, 64, 251), Self::CopperOxide => (217, 119, 6),
            Self::MidnightRose => (136, 14, 79), Self::PhantomSilver => (84, 110, 122), Self::ElectricLime => (0, 230, 118),
            Self::CobaltStorm => (41, 98, 255), Self::PeachSunset => (240, 98, 146), Self::SculkPulse => (13, 71, 161),
            Self::HoneyAmber => (230, 81, 0), Self::NeonGrape => (101, 31, 255), Self::CherryBlossom => (205, 180, 219),
        }
    }
}

fn paint_gradient_orb(painter: &egui::Painter, center: Pos2, radius: f32, r: u8, g: u8, b: u8, center_alpha: u8) {
    let mut mesh = egui::Mesh::default();
    let segs = 36u32;
    mesh.colored_vertex(center, Color32::from_rgba_unmultiplied(r, g, b, center_alpha));
    for i in 0..=segs {
        let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
        mesh.colored_vertex(center + Vec2::new(a.cos() * radius, a.sin() * radius), Color32::TRANSPARENT);
        if i > 0 { mesh.add_triangle(0, i, i + 1); }
    }
    painter.add(egui::Shape::mesh(mesh));
}

pub struct Particle { pub pos: Pos2, pub vel: Vec2, pub color: Color32, pub size: f32, pub life: f32, pub max_life: f32 }

pub struct VfxEngine {
    pub particles: Vec<Particle>,
    pub mouse_offset: Vec2,
    pub flash_alpha: f32,
    pub shake_intensity: f32,
    pub tab_fade: f32,
    pub theme_id: MadnessThemeId,
    pub cur_p: (f32, f32, f32),
    pub cur_s: (f32, f32, f32),
    pub show_orbs: bool,
    pub show_grid: bool,
    pub show_particles: bool,
    pub orb_speed: f32,
    pub snow: crate::snow::SnowEngine,
    pub weather: crate::weather::WeatherEngine,
    pub pet: crate::creeper_pet::MascotPet,
    pub tater: crate::tater_pet::TaterPet,
    pub diary: crate::creeper_diary::CreeperDiary,
    pub season: crate::seasonal::SeasonEvent,
    pub coop: crate::lan_coop::LanCoopState,
    pub friends: crate::friends_panel::FriendsState,
    pub dna_hardcore: bool,
    pub konami: crate::pet_and_extras::KonamiDetector,
    pub wallpaper: crate::pet_and_extras::ParallaxWallpaper,
    pub wallpaper_path: String,
    pub ui_skin: crate::ui_skins::UiSkin,
    pub show_hw_hud: bool,
    pub hw_hud_top: bool,
    pub custom_cursor: bool,
    pub weather_sync: bool,
    pub auto_backup_on_launch: bool,
    pub sfx_enabled: bool,
    pub settings_subtab: usize,
    pub player_expanded: bool,
    pub vinyl: crate::vinyl_player::VinylPlayerState,
    pub cursor_style: crate::cursor_fx::CursorStyle,
    pub cursor_trail: Vec<Pos2>,
}

impl Default for VfxEngine {
    fn default() -> Self {
        let p = MadnessThemeId::Emerald.primary_rgb();
        let s = MadnessThemeId::Emerald.secondary_rgb();
        Self {
            particles: Vec::new(), mouse_offset: Vec2::ZERO, flash_alpha: 0.0, shake_intensity: 0.0, tab_fade: 1.0,
            theme_id: MadnessThemeId::Emerald, cur_p: (p.0 as f32, p.1 as f32, p.2 as f32), cur_s: (s.0 as f32, s.1 as f32, s.2 as f32),
            show_orbs: true, show_grid: true, show_particles: true, orb_speed: 1.0,
            snow: crate::snow::SnowEngine::default(),
            weather: crate::weather::WeatherEngine::default(),
            pet: crate::creeper_pet::MascotPet::default(),
            tater: crate::tater_pet::TaterPet::default(),
            diary: crate::creeper_diary::CreeperDiary::default(),
            season: crate::seasonal::SeasonEvent::default(),
            coop: crate::lan_coop::LanCoopState::default(),
            friends: crate::friends_panel::FriendsState::default(),
            dna_hardcore: false,
            konami: crate::pet_and_extras::KonamiDetector::default(),
            wallpaper: crate::pet_and_extras::ParallaxWallpaper::default(),
            wallpaper_path: String::new(),
            ui_skin: crate::ui_skins::UiSkin::default(),
            show_hw_hud: true,
            hw_hud_top: false,
            custom_cursor: true,
            weather_sync: true,
            auto_backup_on_launch: true,
            sfx_enabled: true,
            settings_subtab: 0,
            player_expanded: false,
            vinyl: crate::vinyl_player::VinylPlayerState::default(),
            cursor_style: crate::cursor_fx::CursorStyle::default(),
            cursor_trail: Vec::new(),
        }
    }
}

impl VfxEngine {
    pub fn accent(&self) -> Color32 { Color32::from_rgb(self.cur_p.0.round() as u8, self.cur_p.1.round() as u8, self.cur_p.2.round() as u8) }
    pub fn secondary(&self) -> Color32 { Color32::from_rgb(self.cur_s.0.round() as u8, self.cur_s.1.round() as u8, self.cur_s.2.round() as u8) }
    pub fn trigger_flash(&mut self, intensity: f32) { self.flash_alpha = intensity.clamp(0.0, 1.0); self.shake_intensity = 5.0 * intensity; }
    pub fn spawn_burst(&mut self, center: Pos2, base_color: Color32, count: usize) {
        for i in 0..count {
            let angle = (i as f32 / count as f32) * std::f32::consts::TAU + (i as f32 * 0.37);
            let speed = 70.0 + ((i * 29) % 115) as f32;
            self.particles.push(Particle { pos: center, vel: Vec2::new(angle.cos() * speed, angle.sin() * speed), color: base_color, size: 2.5 + (i % 3) as f32, life: 0.45 + (i % 4) as f32 * 0.08, max_life: 0.75 });
        }
    }

    pub fn update_and_paint_background(&mut self, ctx: &egui::Context, is_busy: bool) {
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
        let time = ctx.input(|i| i.time) as f32;
        let screen_rect = ctx.input(|i| i.viewport_rect());

        let lerp_t = (dt * 9.0).min(1.0);
        let (tp, ts) = (self.theme_id.primary_rgb(), self.theme_id.secondary_rgb());
        let dp = (tp.0 as f32 - self.cur_p.0, tp.1 as f32 - self.cur_p.1, tp.2 as f32 - self.cur_p.2);
        let ds = (ts.0 as f32 - self.cur_s.0, ts.1 as f32 - self.cur_s.1, ts.2 as f32 - self.cur_s.2);
        let theme_anim = dp.0.abs() > 0.35 || dp.1.abs() > 0.35 || dp.2.abs() > 0.35 || ds.0.abs() > 0.35 || ds.1.abs() > 0.35 || ds.2.abs() > 0.35;
        self.cur_p = (self.cur_p.0 + dp.0 * lerp_t, self.cur_p.1 + dp.1 * lerp_t, self.cur_p.2 + dp.2 * lerp_t);
        self.cur_s = (self.cur_s.0 + ds.0 * lerp_t, self.cur_s.1 + ds.1 * lerp_t, self.cur_s.2 + ds.2 * lerp_t);

        if let Some(pointer) = ctx.input(|i| i.pointer.hover_pos()) {
            let norm = (pointer - screen_rect.center()) / (screen_rect.size() * 0.5).max(Vec2::splat(1.0));
            let target = Vec2::new(-norm.x * 8.0, -norm.y * 8.0);
            self.mouse_offset += (target - self.mouse_offset) * (dt * 6.0).min(1.0);
        }

        self.flash_alpha = (self.flash_alpha - dt * 1.8).max(0.0);
        self.shake_intensity = (self.shake_intensity - dt * 22.0).max(0.0);
        self.tab_fade = (self.tab_fade + dt * 5.5).min(1.0);
        self.particles.retain_mut(|p| { p.life -= dt; p.pos += p.vel * dt; p.vel *= 0.92; p.life > 0.0 });

        let bg = ctx.layer_painter(egui::LayerId::background());
        let period = if self.weather_sync { DayPeriod::current() } else { DayPeriod::Day };
        bg.rect_filled(screen_rect, 0.0, period.bg_color());
        self.wallpaper.load_if_needed(ctx, &self.wallpaper_path);
        self.wallpaper.paint(ctx, self.mouse_offset);
        let (ac, sc) = (self.accent(), self.secondary());

        if self.show_orbs {
            let t = time * (if is_busy { 2.6 } else { 0.75 }) * self.orb_speed;
            let boost = (if is_busy { 1.4 } else { 1.0 }) * period.orb_alpha_mul();
            let orbs = [
                (0.20 + 0.07 * (t * 0.55).sin(), 0.25 + 0.06 * (t * 0.45).cos(), 270.0, ac, 44, 1.0),
                (0.80 + 0.08 * (t * 0.40).cos(), 0.74 + 0.07 * (t * 0.65).sin(), 300.0, sc, 40, 1.4),
                (0.54 + 0.06 * (t * 0.60).sin(), 0.18 + 0.05 * (t * 0.50).cos(), 220.0, ac, 32, 1.2),
                (0.16 + 0.05 * (t * 0.48).cos(), 0.80 + 0.06 * (t * 0.58).sin(), 240.0, sc, 30, 0.9),
            ];
            for (fx, fy, rad, col, alpha, par_mul) in orbs {
                let c = Pos2::new(screen_rect.width() * fx + self.mouse_offset.x * par_mul, screen_rect.height() * fy + self.mouse_offset.y * par_mul);
                paint_gradient_orb(&bg, c, rad, col.r(), col.g(), col.b(), ((alpha as f32 * boost).min(85.0)) as u8);
            }
        }
        if self.show_particles {
            let p_col = Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 42);
            for i in 0..22 {
                let fi = i as f32;
                let px = ((fi * 173.3 + time * (8.0 + (i % 5) as f32 * 3.0)) % screen_rect.width().max(1.0)) + self.mouse_offset.x * 1.6;
                let py = ((fi * 97.7 + (time * 0.4 + fi).sin() * 24.0) % screen_rect.height().max(1.0)) + self.mouse_offset.y * 1.6;
                bg.circle_filled(Pos2::new(px, py), 1.4 + (i % 2) as f32 * 0.7, p_col);
            }
        }
        if self.show_grid {
            let step = 42.0;
            let (ox, oy) = (self.mouse_offset.x.rem_euclid(step), self.mouse_offset.y.rem_euclid(step));
            let grid_col = Color32::from_rgba_unmultiplied(255, 255, 255, period.grid_alpha());
            let (max_x, max_y) = (screen_rect.width().min(8192.0), screen_rect.height().min(8192.0));
            let mut x = ox; while x < max_x { bg.line_segment([Pos2::new(x, 0.0), Pos2::new(x, max_y)], Stroke::new(1.0, grid_col)); x += step; }
            let mut y = oy; while y < max_y { bg.line_segment([Pos2::new(0.0, y), Pos2::new(max_x, y)], Stroke::new(1.0, grid_col)); y += step; }
        }
        if is_busy || theme_anim || self.show_orbs || self.show_particles || self.flash_alpha > 0.0 || self.tab_fade < 1.0 || !self.particles.is_empty() {
            ctx.request_repaint();
        }
    }

    pub fn paint_foreground_fx(&mut self, ctx: &egui::Context) {
        let ac = self.accent();
        self.snow.update_and_paint(ctx, ctx.input(|i| i.viewport_rect()), ac);
        let fg = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("madness_vfx_fg")));
        for p in &self.particles {
            let alpha = ((p.life / p.max_life).clamp(0.0, 1.0) * 255.0) as u8;
            fg.circle_filled(p.pos, p.size * (p.life / p.max_life).max(0.3), Color32::from_rgba_unmultiplied(p.color.r(), p.color.g(), p.color.b(), alpha));
        }
        if self.flash_alpha > 0.001 {
            let ac = self.accent();
            fg.rect_filled(ctx.input(|i| i.viewport_rect()), 0.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), (self.flash_alpha * 85.0) as u8));
        }
    }
}

pub fn sync_theme_visuals(ctx: &egui::Context, vfx: &VfxEngine) {
    let accent = vfx.accent();
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.visuals.dark_mode = true;
    style.visuals.panel_fill = Color32::from_rgba_unmultiplied(14, 17, 24, 228);
    style.visuals.window_fill = Color32::from_rgb(20, 24, 33);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(9);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(9);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(9);
    style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(26, 31, 42);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(36, 44, 58);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.1, accent);
    style.visuals.selection.bg_fill = accent;
    style.visuals.selection.stroke.color = Color32::from_rgb(12, 18, 16);
    ctx.set_style_of(egui::Theme::Dark, style);
}

pub fn glowing_icon(ui: &mut egui::Ui, vfx: &mut VfxEngine, src: Option<egui::ImageSource<'static>>, fallback: &str, size: f32, dom_color: Option<Color32>) -> egui::Response {
    let glow = dom_color.unwrap_or_else(|| vfx.accent());
    let (base_rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let hover_t = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.14);
    let rect = Rect::from_center_size(base_rect.center(), base_rect.size() * (1.0 + 0.10 * hover_t));
    let painter = ui.painter();
    painter.rect_filled(rect.expand(4.0 + 3.0 * hover_t), 11.0, Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), (22.0 + 38.0 * hover_t) as u8));
    if let Some(img_src) = src { egui::Image::new(img_src).corner_radius(8.0).paint_at(ui, rect); }
    else { painter.rect_filled(rect, 8.0, Color32::from_rgb(34, 40, 52)); painter.text(rect.center(), egui::Align2::CENTER_CENTER, fallback, egui::FontId::proportional(size * 0.44), glow); }
    painter.rect_stroke(rect, 8.0, Stroke::new(1.2 + hover_t * 0.8, Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), 180)), egui::StrokeKind::Inside);
    if resp.clicked() { vfx.spawn_burst(rect.center(), glow, 18); }
    resp
}

pub fn liquid_progress_bar(ui: &mut egui::Ui, progress: f32, done: usize, total: usize, label: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    let painter = ui.painter();
    let ratio = progress.clamp(0.0, 1.0);
    painter.rect_filled(rect, 12.0, Color32::from_rgb(20, 24, 32));
    if ratio > 0.005 {
        painter.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width() * ratio, rect.height())), 12.0, Color32::from_rgb(22, 185, 92));
    }
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, format!("{} • {}/{} ({:.0}%)", label, done, total, ratio * 100.0), egui::FontId::monospace(12.0), Color32::WHITE);
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayPeriod {
    Morning, // 06:00 - 11:59
    Day,     // 12:00 - 17:59
    Evening, // 18:00 - 22:59
    Night,   // 23:00 - 05:59
}

impl DayPeriod {
    pub fn current() -> Self {
        // Определяем локальный час через системное время + смещение часового пояса
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let tz_offset_secs = 6 * 3600; // Омск / UTC+6 (или системный)
        let hour = (((secs + tz_offset_secs).rem_euclid(86400)) / 3600) as u32;
        match hour {
            6..=11 => Self::Morning,
            12..=17 => Self::Day,
            18..=22 => Self::Evening,
            _ => Self::Night,
        }
    }

    pub fn bg_color(self) -> Color32 {
        match self {
            Self::Morning => Color32::from_rgb(20, 25, 36),
            Self::Day => Color32::from_rgb(13, 16, 23),
            Self::Evening => Color32::from_rgb(14, 15, 26),
            Self::Night => Color32::from_rgb(7, 9, 15),
        }
    }

    pub fn orb_alpha_mul(self) -> f32 {
        match self {
            Self::Morning => 1.22,
            Self::Day => 1.0,
            Self::Evening => 0.85,
            Self::Night => 1.15,
        }
    }

    pub fn grid_alpha(self) -> u8 {
        match self {
            Self::Morning => 4,
            Self::Day => 6,
            Self::Evening => 5,
            Self::Night => 7,
        }
    }
}

pub fn paint_custom_cursor(ctx: &egui::Context, accent: Color32) {
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else { return; };
    let is_down = ctx.input(|i| i.pointer.primary_down() || i.pointer.secondary_down());
    let cur_icon = ctx.output(|o| o.cursor_icon);
    let is_hand = matches!(cur_icon, egui::CursorIcon::PointingHand | egui::CursorIcon::Grab | egui::CursorIcon::Grabbing);
    ctx.set_cursor_icon(egui::CursorIcon::None);

    let fg = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("madness_neon_cursor")));
    if is_hand {
        // Неоновая «рука» / кольцо захвата при наведении на кнопку или перетаскивании графа
        let r = if is_down { 8.5 } else { 10.5 };
        fg.circle_filled(pos, r + 4.0, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 45));
        fg.circle_stroke(pos, r, Stroke::new(1.8, accent));
        fg.circle_filled(pos, 2.8, Color32::WHITE);
    } else {
        // Неоновая векторная стрелка цвета темы
        let pts = vec![
            pos,
            pos + Vec2::new(0.0, 16.0),
            pos + Vec2::new(4.2, 12.2),
            pos + Vec2::new(7.4, 18.5),
            pos + Vec2::new(9.8, 17.3),
            pos + Vec2::new(6.6, 11.0),
            pos + Vec2::new(12.0, 11.0),
        ];
        fg.add(egui::Shape::convex_polygon(pts.clone(), Color32::from_rgb(12, 16, 22), Stroke::new(1.5, accent)));
        fg.circle_filled(pos + Vec2::new(2.5, 4.5), 1.6, accent);
    }
}
