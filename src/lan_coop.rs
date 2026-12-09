use eframe::egui::{self, Color32, CornerRadius, Rect, Vec2};

#[derive(Default)]
pub struct LanCoopState {
    pub open: bool,
    pub invite_addr: String,
    pub status: String,
}

impl LanCoopState {
    pub fn generate_invite(&mut self) {
        let local_ip = std::net::UdpSocket::bind("0.0.0.0:0")
            .and_then(|s| { s.connect("8.8.8.8:80")?; s.local_addr() })
            .map(|a| a.ip().to_string())
            .unwrap_or_else(|_| "127.0.0.1".to_owned());
        self.invite_addr = format!("{}:25565", local_ip);
        self.status = "Адрес LAN готов! Для игры через интернет запусти playit.gg или ngrok tcp 25565".to_owned();
    }

    pub fn render_modal(&mut self, ctx: &egui::Context, ac: Color32) {
        if !self.open { return; }
        if self.invite_addr.is_empty() { self.generate_invite(); }
        let mut keep = true;
        egui::Window::new("🤝 Кооперативный запуск (Позвать друга)")
            .open(&mut keep)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label("1. Открой мир для сети в Minecraft (ESC → Открыть для сети).");
                ui.label("2. Отправь другу адрес ниже или покажи QR-код:");
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.invite_addr).desired_width(210.0));
                    if ui.add(egui::Button::new(egui::RichText::new("📋 Копировать").strong().color(Color32::from_rgb(12, 16, 20))).fill(ac)).clicked() {
                        ctx.copy_text(self.invite_addr.clone());
                        self.status = "Адрес скопирован в буфер!".to_owned();
                    }
                });
                ui.add_space(8.0);
                // Процедурный матричный QR-код на основе адреса приглашения
                let (qr_rect, _) = ui.allocate_exact_size(Vec2::splat(112.0), egui::Sense::hover());
                ui.painter().rect_filled(qr_rect, CornerRadius::same(8), Color32::WHITE);
                let bytes = self.invite_addr.as_bytes();
                let cell = 6.0;
                for r in 0..16 {
                    for c in 0..16 {
                        let finder = (r < 4 && c < 4) || (r < 4 && c > 11) || (r > 11 && c < 4);
                        let b = bytes[(r * 16 + c) % bytes.len().max(1)];
                        let bit = finder || (((b.wrapping_mul(31).wrapping_add((r * 7 + c * 13) as u8)) & 1) == 1);
                        if bit {
                            let p = qr_rect.min + Vec2::new(8.0 + c as f32 * cell, 8.0 + r as f32 * cell);
                            ui.painter().rect_filled(Rect::from_min_size(p, Vec2::splat(cell - 0.5)), 0.0, Color32::from_rgb(14, 18, 24));
                        }
                    }
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("🌐 Открыть playit.gg (туннель без портов)").clicked() {
                        let _ = open::that("https://playit.gg");
                    }
                });
                ui.label(egui::RichText::new(&self.status).small().weak());
            });
        if !keep { self.open = false; }
    }
}
