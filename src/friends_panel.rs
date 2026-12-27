use crate::api::base_dir;
use eframe::egui::{self, Color32, CornerRadius, Pos2, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::net::{TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FriendEntry {
    pub nick: String,
    pub server_addr: String,
    #[serde(skip)] pub online: bool,
    #[serde(skip)] pub status_text: String,
    #[serde(skip)] pub is_lan: bool,
}

#[derive(Default)]
pub struct FriendsState {
    pub list: Vec<FriendEntry>,
    pub new_nick: String,
    pub new_addr: String,
    pub add_open: bool,
    pub initialized: bool,
    pub shared_updates: Arc<Mutex<Vec<(String, bool, String, bool)>>>,
}

impl FriendsState {
    pub fn load(&mut self) {
        if self.initialized { return; }
        self.initialized = true;
        if let Ok(raw) = std::fs::read_to_string(base_dir().join("friends.json")) {
            if let Ok(v) = serde_json::from_str::<Vec<FriendEntry>>(&raw) { self.list = v; }
        }
        for f in &mut self.list { if f.status_text.is_empty() { f.status_text = "Проверка...".to_owned(); } }
        self.spawn_monitor();
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all(base_dir());
        if let Ok(json) = serde_json::to_string_pretty(&self.list) { let _ = std::fs::write(base_dir().join("friends.json"), json); }
    }

    pub fn spawn_monitor(&self) {
        let targets: Vec<(String, String)> = self.list.iter().map(|f| (f.nick.clone(), f.server_addr.clone())).collect();
        let out = Arc::clone(&self.shared_updates);
        std::thread::spawn(move || {
            let mut results = Vec::new();
            if let Ok(sock) = UdpSocket::bind("0.0.0.0:4445") {
                let _ = sock.set_read_timeout(Some(Duration::from_millis(300)));
                let mut buf = [0u8; 512];
                if let Ok((n, src)) = sock.recv_from(&mut buf) {
                    let msg = String::from_utf8_lossy(&buf[..n]);
                    let motd = msg.split("[MOTD]").nth(1).and_then(|s| s.split("[/MOTD]").next()).unwrap_or("LAN Мир");
                    let port = msg.split("[AD]").nth(1).and_then(|s| s.split("[/AD]").next()).unwrap_or("25565");
                    results.push((format!("LAN: {}", motd.chars().take(13).collect::<String>()), true, format!("🟢 {}:{}", src.ip(), port), true));
                }
            }
            for (nick, addr) in targets {
                let clean = addr.trim();
                if clean.is_empty() { results.push((nick, false, "⚫ Не в сети".to_owned(), false)); continue; }
                let hp = if clean.contains(':') { clean.to_owned() } else { format!("{}:25565", clean) };
                let t0 = Instant::now();
                let ok = hp.to_socket_addrs().ok().and_then(|mut it| it.next()).map(|sa| TcpStream::connect_timeout(&sa, Duration::from_millis(850)).is_ok()).unwrap_or(false);
                if ok { results.push((nick, true, format!("🟢 {} ({}ms)", clean, t0.elapsed().as_millis()), false)); }
                else { results.push((nick, false, "⚫ Не в сети".to_owned(), false)); }
            }
            if let Ok(mut st) = out.lock() { *st = results; }
        });
    }

    pub fn render_discord_sidebar(&mut self, ui: &mut egui::Ui, ac: Color32, status_out: &mut String) {
        self.load();
        if let Ok(mut upd) = self.shared_updates.try_lock() {
            if !upd.is_empty() {
                self.list.retain(|f| !f.is_lan);
                for (nick, on, st_txt, is_lan) in upd.drain(..) {
                    if is_lan { self.list.insert(0, FriendEntry { nick, server_addr: st_txt.clone(), online: true, status_text: st_txt, is_lan: true }); }
                    else if let Some(f) = self.list.iter_mut().find(|x| x.nick == nick) { f.online = on; f.status_text = st_txt; }
                }
            }
        }
        let online_cnt = self.list.iter().filter(|f| f.online).count();
        egui::Frame::NONE.fill(crate::ui_style::themed_glass_fill(ac, 128, 0.09)).stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), 55))).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.set_min_width(224.0); ui.set_max_width(224.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("👥 КЕНТЫ — {}", online_cnt)).small().strong().color(ac));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("➕").on_hover_text("Добавить друга").clicked() { self.add_open = !self.add_open; }
                    if ui.small_button("🔄").on_hover_text("Обновить").clicked() { self.spawn_monitor(); }
                });
            });
            if self.add_open {
                ui.add_space(4.0);
                ui.add(egui::TextEdit::singleline(&mut self.new_nick).hint_text("Ник друга").desired_width(202.0));
                ui.add(egui::TextEdit::singleline(&mut self.new_addr).hint_text("IP сервера (необяз.)").desired_width(202.0));
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(egui::RichText::new("Добавить").small().color(Color32::from_rgb(12, 16, 20))).fill(ac)).clicked() && !self.new_nick.trim().is_empty() {
                        self.list.push(FriendEntry { nick: self.new_nick.trim().to_owned(), server_addr: self.new_addr.trim().to_owned(), online: false, status_text: "Проверка...".to_owned(), is_lan: false });
                        self.new_nick.clear(); self.new_addr.clear(); self.add_open = false; self.save(); self.spawn_monitor();
                    }
                    if ui.small_button("Отмена").clicked() { self.add_open = false; }
                });
            }
            ui.separator();
            if self.list.is_empty() { ui.label(egui::RichText::new("Список пуст.\nНажми ➕ чтобы добавить друга или включи LAN/Radmin.").small().weak()); }
            else {
                egui::ScrollArea::vertical().max_height(310.0).show(ui, |ui| {
                    let mut del_idx = None;
                    for (i, f) in self.list.iter().enumerate() {
                        egui::Frame::NONE.fill(crate::ui_style::themed_glass_fill(ac, 96, 0.11)).corner_radius(CornerRadius::same(8)).inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (av_r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                                ui.painter().rect_filled(av_r, 7.0, if f.online { ac } else { Color32::from_rgb(42, 49, 64) });
                                let ch = f.nick.chars().next().unwrap_or('F').to_uppercase().to_string();
                                ui.painter().text(av_r.center(), egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional(14.0), if f.online { Color32::from_rgb(12, 16, 20) } else { Color32::WHITE });
                                ui.painter().circle_filled(Pos2::new(av_r.right() - 2.0, av_r.bottom() - 2.0), 4.5, if f.online { Color32::from_rgb(55, 225, 115) } else { Color32::from_rgb(115, 125, 140) });
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(f.nick.chars().take(14).collect::<String>()).strong().small().color(if f.online { Color32::WHITE } else { Color32::GRAY }));
                                        if !f.is_lan && ui.small_button("✖").clicked() { del_idx = Some(i); }
                                    });
                                    ui.label(egui::RichText::new(f.status_text.chars().take(24).collect::<String>()).small().color(if f.online { Color32::from_rgb(130, 240, 165) } else { Color32::GRAY }));
                                    if f.online && !f.server_addr.is_empty() && ui.small_button("📋 Скопировать IP").clicked() {
                                        ui.ctx().copy_text(f.server_addr.clone()); *status_out = format!("IP друга {} скопирован!", f.nick);
                                    }
                                });
                            });
                        });
                        ui.add_space(4.0);
                    }
                    if let Some(di) = del_idx { self.list.remove(di); self.save(); }
                });
            }
        });
    }
}
