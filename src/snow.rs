use eframe::egui::{self, Color32, Pos2, Rect, Vec2};

pub struct Snowflake {
    pub pos: Pos2,
    pub vel: Vec2,
    pub size: f32,
    pub alpha: u8,
    pub phase: f32,
    pub landed_ttl: f32, // > 0.0 значит снежинка лежит на верхней грани кнопки/карточки
}

pub struct SnowEngine {
    pub flakes: Vec<Snowflake>,
    pub ledges: Vec<Rect>,
    pub active: bool,
    pub intensity: usize,
    seed: u64,
}

impl Default for SnowEngine {
    fn default() -> Self {
        Self {
            flakes: Vec::with_capacity(220),
            ledges: Vec::with_capacity(64),
            active: true,
            intensity: 140,
            seed: 0x5EED_2026_1209,
        }
    }
}

impl SnowEngine {
    fn next_rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.seed >> 32) as f32) / (u32::MAX as f32)
    }

    /// Регистрирует кнопку, карточку или панель как «полку», на которую может приземлиться снег
    pub fn add_ledge(&mut self, rect: Rect) {
        if self.active && rect.width() >= 18.0 && rect.height() >= 12.0 {
            self.ledges.push(rect);
        }
    }

    pub fn update_and_paint(&mut self, ctx: &egui::Context, rect: Rect, _accent: Color32) {
        if !self.active {
            self.flakes.clear();
            self.ledges.clear();
            return;
        }
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
        let time = ctx.input(|i| i.time) as f32;
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let pointer_vel = ctx.input(|i| i.pointer.velocity());

        let target = self.intensity.clamp(10, 350);
        while self.flakes.len() < target {
            let x = rect.left() + self.next_rand() * rect.width().max(1.0);
            let y = if self.flakes.len() < target / 2 {
                rect.top() + self.next_rand() * rect.height().max(1.0)
            } else {
                rect.top() - self.next_rand() * 28.0
            };
            let depth = self.next_rand();
            let rx = self.next_rand();
            let rph = self.next_rand();
            self.flakes.push(Snowflake {
                pos: Pos2::new(x, y),
                vel: Vec2::new((rx - 0.5) * 18.0, 28.0 + depth * 52.0),
                size: 1.3 + depth * 2.2,
                alpha: (115.0 + depth * 140.0) as u8,
                phase: rph * std::f32::consts::TAU,
                landed_ttl: 0.0,
            });
        }
        if self.flakes.len() > target {
            self.flakes.truncate(target);
        }

        let w = rect.width().max(1.0);
        let mut rng_seed = self.seed;
        let mut fast_rand = || -> f32 {
            rng_seed = rng_seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((rng_seed >> 32) as f32) / (u32::MAX as f32)
        };

        let ledges = &self.ledges;
        self.flakes.retain_mut(|f| {
            // Если снежинка лежит на верхней грани кнопки/карточки
            if f.landed_ttl > 0.0 {
                f.landed_ttl -= dt;
                // Если курсор навели на кнопку — сдуваем снежинку обратно в полёт!
                if let Some(mp) = pointer {
                    let diff = f.pos - mp;
                    let dist = diff.length();
                    if dist < 55.0 && dist > 0.5 {
                        f.landed_ttl = 0.0;
                        f.vel = (diff / dist) * 95.0 + Vec2::new(0.0, -35.0);
                    }
                }
                return f.landed_ttl > 0.0;
            }

            let prev_y = f.pos.y;
            f.vel.y = (f.vel.y + 8.0 * dt).min(95.0);
            f.vel.x += ((time * 1.4 + f.phase).sin() * 14.0 - f.vel.x * 0.6) * dt;

            if let Some(mp) = pointer {
                let diff = f.pos - mp;
                let dist = diff.length();
                if dist < 90.0 && dist > 0.5 {
                    let push = (1.0 - dist / 90.0) * 250.0;
                    f.vel += (diff / dist) * push * dt + pointer_vel * 0.08 * dt;
                }
            }

            f.pos += f.vel * dt;
            if f.pos.x < rect.left() { f.pos.x += w; }
            if f.pos.x > rect.right() { f.pos.x -= w; }

            // Проверяем столкновение с верхними гранями кнопок, карточек и панелей
            for ledge in ledges {
                if prev_y <= ledge.top() + 1.5
                    && f.pos.y >= ledge.top()
                    && f.pos.x >= ledge.left() + 3.0
                    && f.pos.x <= ledge.right() - 3.0
                {
                    if fast_rand() < 0.42 {
                        f.pos.y = ledge.top() - f.size * 1.0;
                        f.vel = Vec2::ZERO;
                        f.landed_ttl = 2.8 + fast_rand() * 3.5;
                        return true;
                    }
                }
            }

            f.pos.y < rect.bottom() + 4.0
        });
        self.seed = rng_seed.wrapping_add(0x9E37_79B9_7F4A_7C15);

        let fg = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("madness_snow_layer")));
        for f in &self.flakes {
            let (sz, al) = if f.landed_ttl > 0.0 {
                let k = (f.landed_ttl / 2.5).clamp(0.2, 1.0);
                (f.size * (0.7 + 0.3 * k), (f.alpha as f32 * k) as u8)
            } else {
                (f.size, f.alpha)
            };
            fg.circle_filled(f.pos, sz, Color32::from_rgba_unmultiplied(242, 248, 255, al));
        }

        // Очищаем список полок для следующего кадра
        self.ledges.clear();
        ctx.request_repaint();
    }
}
