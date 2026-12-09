use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, TextureHandle, TextureOptions, Vec2};

#[derive(Default)]
pub struct PixelSunsetBg {
    pub enabled: bool,
    tex: Option<TextureHandle>,
    pixels: Vec<Color32>,
}

impl PixelSunsetBg {
    pub fn update_and_paint(&mut self, ctx: &egui::Context, mouse_offset: Vec2) {
        if !self.enabled { return; }
        let (w, h) = (240usize, 135usize);
        if self.pixels.len() != w * h { self.pixels = vec![Color32::BLACK; w * h]; }

        let t = ctx.input(|i| i.time) as f32;
        let mx = (mouse_offset.x * 0.45).clamp(-14.0, 14.0);
        let my = (mouse_offset.y * 0.35).clamp(-10.0, 10.0);

        let sun_cx = 152.0 + mx * 0.4 + (t * 0.25).sin() * 2.5;
        let sun_cy = 58.0 + my * 0.3 + (t * 0.2).cos() * 2.0;
        let (sa, ca) = (0.31_f32 + (t * 0.12).sin() * 0.03).sin_cos();

        let c_sky = Color32::from_rgb(214, 88, 36);
        let c_beam = Color32::from_rgb(232, 112, 46);
        let c_sun_core = Color32::from_rgb(255, 226, 118);
        let c_sun_rim = Color32::from_rgb(252, 174, 58);
        let c_sun_halo = Color32::from_rgb(242, 136, 52);

        // 1. Небо, диагональный луч света и трехслойное квадратное солнце
        for y in 0..h {
            for x in 0..w {
                let (dx, dy) = (x as f32 - sun_cx, y as f32 - sun_cy);
                let rx = (dx * ca + dy * sa).abs();
                let ry = (-dx * sa + dy * ca).abs();
                let box_d = rx.max(ry);

                // Косой луч света от верхнего края к солнцу
                let u_beam = dx * ca + dy * sa;
                let v_beam = -dx * sa + dy * ca;
                let in_beam = u_beam.abs() < 42.0 && v_beam < 26.0;
                let beam_edge = (u_beam.abs() - 42.0).abs() < 1.2 && v_beam < 26.0;

                let col = if box_d < 18.0 {
                    c_sun_core
                } else if box_d < 25.5 {
                    c_sun_rim
                } else if (box_d - 32.0).abs() < 1.0 && dy < 15.0 {
                    c_sun_halo
                } else if beam_edge {
                    c_sun_halo
                } else if in_beam {
                    c_beam
                } else {
                    c_sky
                };
                self.pixels[y * w + x] = col;
            }
        }

        // 2. Ступенчатые пиксельные облака с темной обводкой (1px outline) и оранжевым светом сверху
        let c_out = Color32::from_rgb(54, 24, 56);
        let c_hi = Color32::from_rgb(244, 132, 54);
        let c_mid = Color32::from_rgb(168, 66, 74);
        let c_low = Color32::from_rgb(98, 42, 86);
        let c_deep = Color32::from_rgb(48, 22, 84);
        let c_abyss = Color32::from_rgb(24, 14, 54);

        // Вспомогательная отрисовка пиксельного облачного блока с 1px темным контуром
        let mut draw_cloud_puff = |x0: i32, y0: i32, bw: i32, bh: i32, tier: usize, lit_top: bool| {
            for py in y0..(y0 + bh) {
                if py < 0 || py >= h as i32 { continue; }
                for px in x0..(x0 + bw) {
                    if px < 0 || px >= w as i32 { continue; }
                    let is_border = py == y0 || px == x0 || px == x0 + bw - 1;
                    let col = if is_border {
                        c_out
                    } else if lit_top && py <= y0 + 2 {
                        c_hi
                    } else {
                        match tier {
                            0 => c_mid,
                            1 => if py <= y0 + 4 { c_mid } else { c_low },
                            2 => if py <= y0 + 3 { c_low } else { c_deep },
                            _ => if py <= y0 + 2 { c_deep } else { c_abyss },
                        }
                    };
                    self.pixels[py as usize * w + px as usize] = col;
                }
            }
        };

        // Верхние плоские полосы облаков на оранжевом небе
        for k in 0..14 {
            let kf = k as f32;
            let spd = 1.6 + (k % 3) as f32 * 0.7;
            let bx = (((kf * 47.0 + t * spd + mx * 0.35).rem_euclid(w as f32 + 60.0)) - 30.0) as i32;
            let by = (10 + (k * 13) % 34) + (my * 0.25) as i32;
            let bw = 24 + (k * 19) % 32;
            draw_cloud_puff(bx, by, bw, 5, 0, false);
            draw_cloud_puff(bx + 6, by - 3, bw / 2, 4, 0, false);
        }

        // 5 плотных каскадных гряд облаков снизу (от светлых терракотовых до глубоких фиолетовых)
        for tier in 0..5 {
            let base_y = 66 + tier as i32 * 15 + (my * (0.3 + tier as f32 * 0.15)) as i32;
            let spd = 2.2 + tier as f32 * 1.3;
            let shift = (t * spd + mx * (0.4 + tier as f32 * 0.22)).rem_euclid(280.0);
            for i in 0..16 {
                let fi = i as f32;
                let px = (((fi * 19.0 + (tier as f32 * 11.0) + shift).rem_euclid(280.0)) - 25.0) as i32;
                let h_var = ((fi * 1.7 + tier as f32).sin() * 6.0) as i32;
                let bw = 22 + ((i * 7 + tier * 5) % 18);
                let bh = 28 + (tier as i32 * 4);
                draw_cloud_puff(px, base_y + h_var, bw, bh, tier as usize, tier <= 2);
            }
        }

        let mut rgba = Vec::with_capacity(w * h * 4);
        for c in &self.pixels { rgba.extend_from_slice(&[c.r(), c.g(), c.b(), c.a()]); }
        let cimg = ColorImage::from_rgba_unmultiplied([w, h], &rgba);
        match &mut self.tex {
            Some(tex) => tex.set(cimg, TextureOptions::NEAREST),
            None => self.tex = Some(ctx.load_texture("pixel_sunset_bg", cimg, TextureOptions::NEAREST)),
        }

        if let Some(ref tex) = self.tex {
            let scr = ctx.input(|i| i.viewport_rect());
            ctx.layer_painter(egui::LayerId::background())
                .image(tex.id(), scr, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }
        ctx.request_repaint();
    }
}
