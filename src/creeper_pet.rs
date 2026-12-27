use crate::audio::{AudioEngine, SfxEvent};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CreeperMood { Normal, Happy, Sad, Angry, Surprised, Sleepy }

pub struct MascotPet {
    pub pos: Pos2, pub vel: Vec2, pub dir: f32, pub walk_phase: f32,
    pub mood: CreeperMood, pub mood_timer: f32, pub idle_timer: f32,
    pub dragging: bool, pub hiss_timer: f32, pub fuse_flash: f32, pub ai_timer: f32, pub ai_state: u8, pub hurt_timer: f32, pub dust: Vec<(Pos2, Vec2, f32, f32)>,
    pub initialized: bool, pub last_status: String, pub skin_kind: u8,
}

impl Default for MascotPet {
    fn default() -> Self {
        Self { pos: Pos2::new(300.0, 500.0), vel: Vec2::ZERO, dir: 1.0, walk_phase: 0.0, mood: CreeperMood::Normal, mood_timer: 0.0, idle_timer: 0.0, dragging: false, hiss_timer: 0.0, fuse_flash: 0.0, ai_timer: 1.5, ai_state: 1, hurt_timer: 0.0, dust: Vec::new(), initialized: false, last_status: String::new(), skin_kind: 0 }
    }
}

fn rot3d(x: f32, y: f32, z: f32, dir: f32, pitch: f32) -> (f32, f32, f32) {
    // Чистая ортографическая 3D-проекция без искажения ширины
    let yaw = 0.52 * dir;
    let (sy, cy) = yaw.sin_cos();
    let x1 = x * cy + z * sy;
    let z1 = -x * sy + z * cy;
    let (sp, cp) = pitch.sin_cos();
    let y2 = y * cp - z1 * sp;
    let z2 = y * sp + z1 * cp;
    (x1, y2, z2)
}

fn iso_pt(origin: Pos2, x: f32, y: f32, z: f32, dir: f32, pitch: f32) -> Pos2 {
    let (rx, ry, _) = rot3d(x, y, z, dir, pitch);
    origin + Vec2::new(rx, -ry)
}

fn draw_iso_box(fg: &egui::Painter, o: Pos2, x0: f32, y0: f32, z0: f32, dx: f32, dy: f32, dz: f32, dir: f32, pitch: f32, c_top: Color32, c_left: Color32, c_right: Color32, black_sole: bool) {
    let v = [
        rot3d(x0,      y0,      z0,      dir, pitch),
        rot3d(x0 + dx, y0,      z0,      dir, pitch),
        rot3d(x0 + dx, y0,      z0 + dz, dir, pitch),
        rot3d(x0,      y0,      z0 + dz, dir, pitch),
        rot3d(x0,      y0 + dy, z0,      dir, pitch),
        rot3d(x0 + dx, y0 + dy, z0,      dir, pitch),
        rot3d(x0 + dx, y0 + dy, z0 + dz, dir, pitch),
        rot3d(x0,      y0 + dy, z0 + dz, dir, pitch),
    ];
    let pt = |i: usize| o + Vec2::new(v[i].0, -v[i].1);

    // Сортируем все 6 граней по глубине центра Z и рисуем 3 ближайшие к камере (гарантированно без дыр!)
    let mut all_faces = [
        (0.0_f32, [4, 5, 6, 7], c_top),                     // Верх (+Y)
        (0.0_f32, [0, 1, 2, 3], Color32::from_rgb(22, 66, 14)), // Низ (-Y)
        (0.0_f32, [3, 2, 6, 7], c_left),                    // Лицо (+Z)
        (0.0_f32, [0, 1, 5, 4], c_right),                   // Спина (-Z)
        (0.0_f32, [1, 2, 6, 5], c_right),                   // Бок (+X)
        (0.0_f32, [0, 3, 7, 4], c_right),                   // Бок (-X)
    ];
    for f in &mut all_faces {
        f.0 = (v[f.1[0]].2 + v[f.1[1]].2 + v[f.1[2]].2 + v[f.1[3]].2) * 0.25;
    }
    all_faces.sort_by(|a, b| a.0.total_cmp(&b.0));

    let strk = Stroke::new(1.1, Color32::from_rgb(16, 30, 14));
    for (_, idx, col) in &all_faces[3..6] {
        fg.add(egui::Shape::convex_polygon(vec![pt(idx[0]), pt(idx[1]), pt(idx[2]), pt(idx[3])], *col, strk));
    }

    if black_sole {
        let sh = dy * 0.28;
        let sv = [
            rot3d(x0,      y0 + sh, z0,      dir, pitch),
            rot3d(x0 + dx, y0 + sh, z0,      dir, pitch),
            rot3d(x0 + dx, y0 + sh, z0 + dz, dir, pitch),
            rot3d(x0,      y0 + sh, z0 + dz, dir, pitch),
        ];
        let spt = |i: usize| o + Vec2::new(sv[i].0, -sv[i].1);
        let mut soles = [
            ((v[3].2 + v[2].2) * 0.5, [3, 2], Color32::from_rgb(16, 20, 18)),
            ((v[1].2 + v[2].2) * 0.5, [1, 2], Color32::from_rgb(10, 14, 12)),
            ((v[0].2 + v[3].2) * 0.5, [0, 3], Color32::from_rgb(10, 14, 12)),
            ((v[0].2 + v[1].2) * 0.5, [0, 1], Color32::from_rgb(10, 14, 12)),
        ];
        soles.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, ei, scol) in &soles[2..4] {
            fg.add(egui::Shape::convex_polygon(vec![pt(ei[0]), pt(ei[1]), spt(ei[1]), spt(ei[0])], *scol, Stroke::NONE));
        }
    }
}

impl MascotPet {
    pub fn react_to_status(&mut self, status: &str, diary: &mut crate::creeper_diary::CreeperDiary) {
        if status.is_empty() || status == self.last_status { return; }
        self.last_status = status.to_owned();
        self.idle_timer = 0.0;
        let low = status.to_ascii_lowercase();
        if low.contains("ошибк") || low.contains("краш") || low.contains("вылет") || low.contains("не найден") {
            self.mood = CreeperMood::Sad; self.mood_timer = 15.0; diary.log("Игра упала или выдала ошибку... Мне грустно, пустил слезу.");
        } else if low.contains("запуск") || low.contains("готова") || low.contains("установлен") || low.contains("сохранен") {
            self.mood = CreeperMood::Happy; self.mood_timer = 9.0; self.vel.y = -320.0; diary.log("Ура! Хозяин запустил игру или обновил сборку — прыгаю от радости!");
        }
    }

    pub fn render(&mut self, ctx: &egui::Context, audio: &AudioEngine, ledges: &[Rect], season: crate::seasonal::SeasonEvent, diary: &mut crate::creeper_diary::CreeperDiary) {
        let (dt, scr, time) = (ctx.input(|i| i.stable_dt).clamp(0.001, 0.05), ctx.input(|i| i.viewport_rect()), ctx.input(|i| i.time) as f32);
        let floor_y = scr.max.y - 32.0;
        if !self.initialized && scr.width() > 300.0 { self.pos = Pos2::new(300.0, floor_y); self.initialized = true; }
        if self.mood_timer > 0.0 { self.mood_timer -= dt; if self.mood_timer <= 0.0 && !self.dragging { self.mood = CreeperMood::Normal; } }
        else if !self.dragging { self.idle_timer += dt; if self.idle_timer > 22.0 && self.mood != CreeperMood::Sleepy { self.mood = CreeperMood::Sleepy; diary.log("Хозяин давно не играет... Пойду посплю, сложив лапки."); } }

        let hit = Rect::from_center_size(self.pos - Vec2::new(0.0, 44.0), Vec2::new(78.0, 94.0));
        let resp = egui::Area::new(egui::Id::unique("iso_chibi_creeper")).fixed_pos(hit.min).show(ctx, |ui| ui.allocate_exact_size(hit.size(), Sense::click_and_drag())).inner.1;

        if resp.dragged() {
            self.dragging = true; self.idle_timer = 0.0; self.mood = CreeperMood::Angry;
            self.pos += resp.drag_delta(); self.vel = resp.drag_delta() * 12.0;
            self.fuse_flash = (time * 16.0).sin().abs(); self.hiss_timer -= dt;
            if self.hiss_timer <= 0.0 { audio.play(SfxEvent::CreeperHiss); self.hiss_timer = 0.24 + ((time * 130.0) as u32 % 18) as f32 * 0.01; }
            ctx.request_repaint();
        } else {
            if self.dragging { self.dragging = false; self.fuse_flash = 0.0; self.mood = CreeperMood::Normal; }
            if resp.double_clicked() {
                self.skin_kind = (self.skin_kind + 1) % 3;
                self.vel.y = -340.0;
                diary.log(["Крипер", "Снеговик с тыквой", "Скрипящий"][self.skin_kind as usize]);
                audio.play(SfxEvent::Notify);
            } else if resp.clicked() { self.idle_timer = 0.0; self.mood = if self.mood == CreeperMood::Sleepy { CreeperMood::Surprised } else { CreeperMood::Happy }; self.mood_timer = 5.0; self.vel.y = -310.0; audio.play(SfxEvent::CreeperHiss); }
            let prev_y = self.pos.y; self.vel.y += 820.0 * dt; self.pos += self.vel * dt;
            if self.pos.x < 215.0 { self.pos.x = 215.0; self.dir = 1.0; }
            if self.pos.x > scr.max.x - 85.0 { self.pos.x = scr.max.x - 85.0; self.dir = -1.0; }

            if self.hurt_timer > 0.0 { self.hurt_timer = (self.hurt_timer - dt).max(0.0); }
            let impact_vy = self.vel.y;
            let mut on_ground = false;
            if self.vel.y >= 0.0 {
                for l in ledges {
                    if l.width() >= 36.0 && self.pos.x >= l.left() + 6.0 && self.pos.x <= l.right() - 6.0 && prev_y <= l.top() + 8.0 && self.pos.y >= l.top() {
                        self.pos.y = l.top(); on_ground = true; break;
                    }
                }
            }
            if !on_ground && self.pos.y >= floor_y { self.pos.y = floor_y; on_ground = true; }

            if on_ground {
                if impact_vy > 160.0 {
                    // Облачка пыли под лапами при приземлении!
                    let count = if impact_vy > 480.0 { 14 } else { 6 };
                    for k in 0..count {
                        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                        let vx = side * (22.0 + ((k * 19) % 45) as f32);
                        let vy = -12.0 - ((k * 13) % 28) as f32;
                        let px = self.pos.x + side * (6.0 + (k % 4) as f32 * 4.0);
                        self.dust.push((Pos2::new(px, self.pos.y - 2.0), Vec2::new(vx, vy), 0.42, 3.0 + (k % 3) as f32));
                    }
                }
                if impact_vy > 520.0 {
                    diary.log("Ай! Хозяин уронил меня с высоты. Было больно, я покраснел!");
                    // Классический урон от падения как в Minecraft: красный флеш + отскок!
                    self.hurt_timer = 0.36;
                    self.mood = CreeperMood::Surprised;
                    self.mood_timer = 1.6;
                    self.vel.y = -135.0;
                    audio.play(SfxEvent::Click);
                    on_ground = false;
                } else {
                    self.vel.y = 0.0;
                }
            }
            if on_ground && self.mood != CreeperMood::Sleepy {
                self.ai_timer -= dt;
                let rnd = ((time * 97.3 + self.pos.x * 0.13).sin().abs() * 100.0) as u32;
                if self.ai_timer <= 0.0 {
                    match rnd % 4 {
                        0 => { self.ai_state = 0; self.ai_timer = 1.2 + (rnd % 20) as f32 * 0.1; } // Стоит и осматривается
                        1 => { self.ai_state = 1; self.dir = if rnd % 2 == 0 { 1.0 } else { -1.0 }; self.ai_timer = 1.4 + (rnd % 18) as f32 * 0.1; } // Идёт
                        2 => {
                            // Прыжок на ближайшую кнопку или просто вверх!
                            self.ai_state = 2;
                            self.dir = if rnd % 2 == 0 { 1.0 } else { -1.0 };
                            self.vel.y = if self.mood == CreeperMood::Happy { -360.0 } else { -310.0 };
                            self.vel.x = self.dir * 68.0;
                            self.ai_timer = 0.8 + (rnd % 12) as f32 * 0.1;
                        }
                        _ => {
                            // Двойной прыжок-радость
                            self.ai_state = 2;
                            self.vel.y = -290.0;
                            self.vel.x = self.dir * 52.0;
                            self.ai_timer = 0.55;
                        }
                    }
                }
                match self.ai_state {
                    0 => {
                        // Стоит на месте, иногда поворачивает голову
                        if (time * 1.6).sin() > 0.985 { self.dir = -self.dir; }
                        self.walk_phase = 0.0;
                    }
                    1 => {
                        let spd = match self.mood { CreeperMood::Happy | CreeperMood::Surprised => 44.0, CreeperMood::Sad => 14.0, _ => 30.0 };
                        self.pos.x += self.dir * spd * dt;
                        self.walk_phase += dt * spd * 0.28;
                        // Если рядом сверху есть кнопка — запрыгивает на неё!
                        let near_ledge = ledges.iter().any(|l| l.width() >= 40.0 && (l.center().x - self.pos.x).abs() < 85.0 && l.top() < self.pos.y - 12.0 && l.top() > self.pos.y - 110.0);
                        if near_ledge && (rnd % 5 == 0) {
                            self.vel.y = -345.0;
                            self.vel.x = self.dir * 55.0;
                        }
                    }
                    _ => {}
                }
            } else if !on_ground {
                // В воздухе сохраняем горизонтальный импульс прыжка и плавно гасим его при приземлении
                self.vel.x *= 0.985;
            }
            if on_ground { self.vel.x *= 0.75; }
            ctx.request_repaint();
        }

        let fg = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("iso_creeper_3d")));
        let shake = if self.dragging { (time * 58.0).sin() * 2.4 } else { 0.0 };
        let o = Pos2::new(self.pos.x + shake, self.pos.y - 10.0); let raw_p = if season == crate::seasonal::SeasonEvent::AprilFools { 0.39 } else { ((o.y - scr.center().y) / (scr.height() * 0.5).max(1.0) * 0.36).clamp(-0.34, 0.38) };
        let pitch = if raw_p >= 0.0 { raw_p.max(0.22) } else { raw_p.min(-0.22) };
        let d = self.dir;
        let flash = if self.dragging { self.fuse_flash * 0.78 } else { 0.0 };
        let hurt = (self.hurt_timer / 0.36).clamp(0.0, 1.0);
        let mix = |r: u8, g: u8, b: u8| {
            let wr = r as f32 + (255.0 - r as f32) * flash;
            let wg = g as f32 + (255.0 - g as f32) * flash;
            let wb = b as f32 + (255.0 - b as f32) * flash;
            Color32::from_rgb(
                (wr + (255.0 - wr) * hurt * 0.72) as u8,
                (wg * (1.0 - hurt * 0.62)) as u8,
                (wb * (1.0 - hurt * 0.62)) as u8,
            )
        };

        // Точная палитра как на фото: лаймовый верх, сочный зелёный фронт, глубокий зелёный бок
        let (c_top, c_left, c_right, c_pix) = if season == crate::seasonal::SeasonEvent::Halloween {
            (mix(225, 225, 230), mix(185, 185, 192), mix(135, 135, 142), mix(95, 95, 102))
        } else {
            (mix(104, 214, 44), mix(68, 174, 34), mix(36, 114, 22), mix(46, 136, 26))
        };
        let sw = if self.mood == CreeperMood::Sleepy { 0.0 } else { self.walk_phase.sin() * 4.5 };

        // Пиксельная пыль при приземлении под лапами
        self.dust.retain_mut(|(dp, dv, life, sz)| {
            *life -= dt;
            *dp += *dv * dt;
            *dv *= 0.90;
            if *life > 0.0 {
                let a = ((*life / 0.42) * 190.0) as u8;
                fg.rect_filled(Rect::from_center_size(*dp, Vec2::splat(*sz)), 0.5, Color32::from_rgba_unmultiplied(175, 168, 155, a));
                true
            } else { false }
        });

        let drop = match self.mood { CreeperMood::Sad => -4.0, CreeperMood::Sleepy => -6.0, _ => 0.0 };
        let hy = 31.0 + drop;
        if self.skin_kind == 1 {
            let (s_top, s_left, s_right) = (mix(248, 252, 255), mix(222, 232, 245), mix(186, 200, 220));
            let (p_top, p_left, p_right) = (mix(238, 138, 36), mix(208, 108, 24), mix(164, 82, 18));
            let stick = Color32::from_rgb(98, 64, 34);
            draw_iso_box(&fg, o, -13.0, -2.0, -13.0, 26.0, 20.0, 26.0, d, pitch, s_top, s_left, s_right, false);
            draw_iso_box(&fg, o, -10.5, 17.0, -10.5, 21.0, 17.0, 21.0, d, pitch, s_top, s_left, s_right, false);
            draw_iso_box(&fg, o, -22.0, 26.0 + sw * 0.4, -2.0, 12.0, 3.0, 3.0, d, pitch, stick, stick, stick, false);
            draw_iso_box(&fg, o, 10.0, 26.0 - sw * 0.4, -2.0, 12.0, 3.0, 3.0, d, pitch, stick, stick, stick, false);
            let tilt = Pos2::new(o.x + 3.0 * d, o.y - 2.0);
            draw_iso_box(&fg, tilt, -16.0, hy + 1.0, -16.0, 32.0, 32.0, 32.0, d, pitch + 0.08, p_top, p_left, p_right, false);
            draw_iso_box(&fg, tilt, -3.0, hy + 33.0, -3.0, 6.0, 6.0, 6.0, d, pitch + 0.08, Color32::from_rgb(76, 118, 42), Color32::from_rgb(62, 98, 34), Color32::from_rgb(48, 78, 26), false);
            let fpt = |u: f32, v: f32| iso_pt(tilt, -16.0 + u * 32.0, hy + 1.0 + (1.0 - v) * 32.0, 16.0, d, pitch + 0.08);
            let fquad = |u0: f32, v0: f32, u1: f32, v1: f32, col: Color32| { fg.add(egui::Shape::convex_polygon(vec![fpt(u0, v0), fpt(u1, v0), fpt(u1, v1), fpt(u0, v1)], col, Stroke::NONE)); };
            let carve = Color32::from_rgb(42, 22, 10);
            fquad(0.18, 0.30, 0.38, 0.48, carve); fquad(0.62, 0.30, 0.82, 0.48, carve);
            fquad(0.22, 0.64, 0.78, 0.78, carve); fquad(0.34, 0.64, 0.44, 0.70, p_left); fquad(0.58, 0.64, 0.68, 0.70, p_left);
        } else if self.skin_kind == 2 {
            let (b_top, b_left, b_right) = (mix(88, 86, 92), mix(62, 60, 66), mix(42, 40, 46));
            draw_iso_box(&fg, o, -11.0, -4.0 + (-sw).max(0.0), -5.0, 8.0, 22.0, 8.0, d, pitch, b_top, b_left, b_right, false);
            draw_iso_box(&fg, o, 3.0, -4.0 + sw.max(0.0), -5.0, 8.0, 22.0, 8.0, d, pitch, b_top, b_left, b_right, false);
            draw_iso_box(&fg, o, -10.0, 16.0, -7.0, 20.0, 24.0, 14.0, d, pitch, b_top, b_left, b_right, false);
            draw_iso_box(&fg, o, -17.0, 10.0 + sw * 0.5, -4.0, 6.0, 28.0, 6.0, d, pitch, b_top, b_left, b_right, false);
            draw_iso_box(&fg, o, 11.0, 12.0 - sw * 0.5, -4.0, 6.0, 26.0, 6.0, d, pitch, b_top, b_left, b_right, false);
            draw_iso_box(&fg, o, -13.0, hy + 6.0, -11.0, 26.0, 32.0, 22.0, d, pitch, b_top, b_left, b_right, false);
            let fpt = |u: f32, v: f32| iso_pt(o, -13.0 + u * 26.0, hy + 6.0 + (1.0 - v) * 32.0, 11.0, d, pitch);
            let fquad = |u0: f32, v0: f32, u1: f32, v1: f32, col: Color32| { fg.add(egui::Shape::convex_polygon(vec![fpt(u0, v0), fpt(u1, v0), fpt(u1, v1), fpt(u0, v1)], col, Stroke::NONE)); };
            let glow_eye = Color32::from_rgb(255, 145, 25);
            fquad(0.18, 0.34, 0.42, 0.46, glow_eye); fquad(0.58, 0.22, 0.82, 0.34, glow_eye); fquad(0.56, 0.52, 0.80, 0.64, glow_eye);
        } else {
        // 4 расставленные изометрические чиби-лапки с чёрными когтями (задние -> передние)
        draw_iso_box(&fg, o, -18.0, -4.0 + (-sw).max(0.0), -18.0, 14.0, 15.0, 14.0, d, pitch, c_top, c_left, c_right, true);
        draw_iso_box(&fg, o, 6.0, -4.0 + sw.max(0.0), -18.0, 14.0, 15.0, 14.0, d, pitch, c_top, c_left, c_right, true);
        draw_iso_box(&fg, o, -18.0, -4.0 + sw.max(0.0), 6.0, 14.0, 15.0, 14.0, d, pitch, c_top, c_left, c_right, true);
        draw_iso_box(&fg, o, 6.0, -4.0 + (-sw).max(0.0), 6.0, 14.0, 15.0, 14.0, d, pitch, c_top, c_left, c_right, true);

        // Узкое туловище между лапами
        draw_iso_box(&fg, o, -9.0, 8.0, -9.0, 18.0, 26.0, 18.0, d, pitch, c_top, c_left, c_right, false);


        draw_iso_box(&fg, o, -18.0, hy, -18.0, 36.0, 36.0, 36.0, d, pitch, c_top, c_left, c_right, false);

        // Пиксельная мозаика и классическое изометрическое лицо на левой грани (z = 18.0)
        let face_pt = |u: f32, v: f32| iso_pt(o, -18.0 + u * 36.0, hy + (1.0 - v) * 36.0, 18.0, d, pitch);
        let draw_face_quad = |u0: f32, v0: f32, u1: f32, v1: f32, col: Color32| {
            fg.add(egui::Shape::convex_polygon(vec![face_pt(u0, v0), face_pt(u1, v0), face_pt(u1, v1), face_pt(u0, v1)], col, Stroke::NONE));
        };

        // Пиксельные пятна по краям головы (как на референсе)
        draw_face_quad(0.0, 0.0, 0.14, 0.25, c_pix);
        draw_face_quad(0.86, 0.12, 1.0, 0.38, c_pix);
        draw_face_quad(0.0, 0.75, 0.25, 1.0, c_pix);
        draw_face_quad(0.75, 0.85, 1.0, 1.0, c_pix);

        let black = Color32::from_rgb(14, 18, 14);
        match self.mood {
            CreeperMood::Angry => {
                let ec = Color32::from_rgb(240, 40, 40);
                draw_face_quad(0.14, 0.30, 0.40, 0.50, ec);
                draw_face_quad(0.60, 0.30, 0.86, 0.50, ec);
                let sp = (time * 38.0) % 14.0;
                fg.circle_filled(iso_pt(o, 0.0, hy + 38.0 + sp, 0.0, d, pitch), 2.5, Color32::from_rgb(255, 195, 50));
            }
            CreeperMood::Sad => {
                draw_face_quad(0.14, 0.36, 0.40, 0.50, black);
                draw_face_quad(0.60, 0.36, 0.86, 0.50, black);
                let ty = (time * 1.4) % 0.45;
                draw_face_quad(0.16, 0.50 + ty, 0.24, 0.60 + ty, Color32::from_rgb(80, 195, 255));
                draw_face_quad(0.76, 0.50 + ((ty + 0.22) % 0.45), 0.84, 0.60 + ((ty + 0.22) % 0.45), Color32::from_rgb(80, 195, 255));
            }
            CreeperMood::Happy => {
                let b = (time * 13.0).sin().abs() * -0.05;
                draw_face_quad(0.14, 0.26 + b, 0.40, 0.50 + b, black);
                draw_face_quad(0.60, 0.26 + b, 0.86, 0.50 + b, black);
                draw_face_quad(0.18, 0.30 + b, 0.28, 0.40 + b, Color32::from_rgb(185, 255, 130));
                draw_face_quad(0.64, 0.30 + b, 0.74, 0.40 + b, Color32::from_rgb(185, 255, 130));
            }
            CreeperMood::Surprised => {
                draw_face_quad(0.12, 0.22, 0.42, 0.52, Color32::WHITE);
                draw_face_quad(0.58, 0.22, 0.88, 0.52, Color32::WHITE);
                draw_face_quad(0.20, 0.30, 0.34, 0.44, black);
                draw_face_quad(0.66, 0.30, 0.80, 0.44, black);
            }
            CreeperMood::Sleepy => {
                draw_face_quad(0.14, 0.42, 0.40, 0.49, black);
                draw_face_quad(0.60, 0.42, 0.86, 0.49, black);
            }
            CreeperMood::Normal => {
                let eh = if (time * 0.45).sin() > 0.992 { 0.44 } else { 0.26 };
                draw_face_quad(0.14, eh, 0.40, 0.50, black);
                draw_face_quad(0.60, eh, 0.86, 0.50, black);
            }
        }

        // Классический рот Крипера в перспективе грани
        draw_face_quad(0.36, 0.50, 0.64, 0.72, black);
        draw_face_quad(0.25, 0.62, 0.38, 0.88, black);
        draw_face_quad(0.62, 0.62, 0.75, 0.88, black);
        }
        if season == crate::seasonal::SeasonEvent::NewYear {
            let hat_base = iso_pt(o, 0.0, hy + 37.0, 0.0, d, pitch);
            let hat_tip = hat_base + Vec2::new(-14.0 * d, -22.0);
            fg.add(egui::Shape::convex_polygon(vec![hat_base + Vec2::new(-22.0, 2.0), hat_base + Vec2::new(22.0, 2.0), hat_tip], Color32::from_rgb(220, 35, 45), Stroke::new(1.0, Color32::WHITE)));
            fg.rect_filled(Rect::from_center_size(hat_base, Vec2::new(46.0, 7.0)), 3.0, Color32::WHITE);
            fg.circle_filled(hat_tip, 5.0, Color32::WHITE);
        }
    }
}
