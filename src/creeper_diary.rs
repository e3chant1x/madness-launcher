use crate::instances::Instance;
use eframe::egui::{self, Color32, CornerRadius, Stroke};

#[derive(Default)]
pub struct CreeperDiary {
    pub entries: Vec<String>,
    pub achievements: Vec<String>,
    pub suspect_mod: Option<(String, std::path::PathBuf)>,
    pub quest_dismissed: bool,
}

impl CreeperDiary {
    pub fn log(&mut self, msg: impl Into<String>) {
        let text = msg.into();
        if self.entries.last().map(|s| s == &text).unwrap_or(false) { return; }
        self.entries.push(text);
        if self.entries.len() > 45 { self.entries.remove(0); }
    }

    pub fn unlock_achievement(&mut self, title: &str) {
        if !self.achievements.iter().any(|a| a == title) {
            self.achievements.push(title.to_owned());
            self.log(format!("🏆 Получена ачивка: «{}»!", title));
        }
    }

    pub fn scan_crash_for_quest(&mut self, inst: &Instance) {
        if self.quest_dismissed || self.suspect_mod.is_some() { return; }
        let log_p = inst.dir().join("logs").join("latest.log");
        let Ok(txt) = std::fs::read_to_string(&log_p) else { return; };
        if !txt.contains("Exception") && !txt.contains("Crash") && !txt.contains("MixinApplyError") { return; }

        if let Ok(rd) = std::fs::read_dir(inst.dir().join("mods")) {
            for e in rd.flatten() {
                let fname = e.file_name().to_string_lossy().into_owned();
                if !fname.ends_with(".jar") { continue; }
                let stem = fname.trim_end_matches(".jar").split('-').next().unwrap_or("").to_ascii_lowercase();
                if stem.len() >= 4 && txt.to_ascii_lowercase().contains(&stem) {
                    self.log(format!("🔍 Я порылся в краш-логе и нашёл виновника вылета: {}!", fname));
                    self.suspect_mod = Some((fname, e.path()));
                    break;
                }
            }
        }
    }

    pub fn render_quest_and_diary(&mut self, ui: &mut egui::Ui, ac: Color32) {
        if self.entries.is_empty() {
            self.log("День 1: Поселился в Madness Launcher. Жду, когда хозяин запустит катку!");
        }

        // 1. Краш-Квест (если найден подозреваемый мод)
        if let Some((mod_name, path)) = self.suspect_mod.clone() {
            egui::Frame::NONE
                .fill(Color32::from_rgba_unmultiplied(45, 18, 24, 235))
                .stroke(Stroke::new(1.5, Color32::from_rgb(255, 85, 95)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading(egui::RichText::new("🛠 Краш-Квест: Детектив Крипер").color(Color32::from_rgb(255, 120, 120)));
                    });
                    ui.label(format!("Ой! Игра упала из-за конфликта. Твой Крипер нашёл подозреваемого: «{}». Удалить его?", mod_name));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new(egui::RichText::new("✅ Да, удалить и починить").strong().color(Color32::from_rgb(12, 16, 20))).fill(ac)).clicked() {
                            let _ = std::fs::remove_file(&path);
                            self.suspect_mod = None;
                            self.unlock_achievement("Сапёр-Крипер: Починил сборку!");
                        }
                        if ui.button("💀 Нет, я хочу страдать").clicked() {
                            self.suspect_mod = None;
                            self.quest_dismissed = true;
                            self.unlock_achievement("Безумный хардкорщик");
                        }
                    });
                });
            ui.add_space(8.0);
        }

        // 2. Ачивки игрока
        if !self.achievements.is_empty() {
            ui.horizontal_wrapped(|ui| {
                for a in &self.achievements {
                    crate::ui_style::badge(ui, &format!("🏆 {}", a), Color32::from_rgb(255, 215, 70));
                }
            });
            ui.add_space(6.0);
        }

        // 3. Дневник приключений от лица Крипера
        egui::Frame::group(ui.style()).corner_radius(CornerRadius::same(10)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(egui::RichText::new("📔 Дневник приключений Крипера").color(ac));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("Записей: {}", self.entries.len())).small().weak());
                });
            });
            ui.separator();
            egui::ScrollArea::vertical().max_height(145.0).stick_to_bottom(true).show(ui, |ui| {
                for line in &self.entries {
                    ui.label(egui::RichText::new(format!("• {}", line)).small().color(Color32::from_rgb(205, 225, 210)));
                }
            });
        });
    }
}
