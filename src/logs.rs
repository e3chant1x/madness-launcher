use eframe::egui;
use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::sync::{Arc, Mutex};

const MAX_LOG_LINES: usize = 5000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogLevel {
 Info,
 Warn,
 Error,
}

#[derive(Clone, Debug)]
pub struct LogEntry {
 pub level: LogLevel,
 pub text: String,
}

pub struct LogStore {
 pub entries: VecDeque<LogEntry>,
 pub show_info: bool,
 pub show_warn: bool,
 pub show_error: bool,
 pub auto_scroll: bool,
 pub filter_text: String,
 pub pending_crash_dir: Option<std::path::PathBuf>,
 writer: Option<BufWriter<File>>,
}

impl Default for LogStore {
 fn default() -> Self {
 let log_dir = crate::api::base_dir().join("logs");
 let _ = fs::create_dir_all(&log_dir);
 let writer = File::create(log_dir.join("latest.log")).ok().map(BufWriter::new);
 Self {
 entries: VecDeque::with_capacity(512),
 show_info: true,
 show_warn: true,
 show_error: true,
 auto_scroll: true,
 filter_text: String::new(),
 pending_crash_dir: None,
 writer,
 }
 }
}

pub fn classify_line(line: &str) -> LogLevel {
 let up = line.to_ascii_uppercase();
 if up.contains("/ERROR")
 || up.contains("[ERROR]")
 || up.contains("EXCEPTION")
 || up.contains("FATAL")
 || up.contains("CRASH")
 || up.trim_start().starts_with("AT ")
 || up.starts_with("CAUSED BY:")
 {
 LogLevel::Error
 } else if up.contains("/WARN") || up.contains("[WARN]") || up.contains("WARNING") {
 LogLevel::Warn
 } else {
 LogLevel::Info
 }
}

impl LogStore {
 pub fn push_line(&mut self, raw: String, force_error: bool) {
 let level = if force_error {
 let detected = classify_line(&raw);
 if detected == LogLevel::Info { LogLevel::Warn } else { detected }
 } else {
 classify_line(&raw)
 };
 if let Some(ref mut w) = self.writer {
 let _ = writeln!(w, "{}", raw);
 if level == LogLevel::Error {
 let _ = w.flush();
 }
 }
 if self.entries.len() >= MAX_LOG_LINES {
 self.entries.pop_front();
 }
 self.entries.push_back(LogEntry { level, text: raw });
 }

 pub fn clear(&mut self) {
 self.entries.clear();
 let log_dir = crate::api::base_dir().join("logs");
 let _ = fs::create_dir_all(&log_dir);
 self.writer = File::create(log_dir.join("latest.log")).ok().map(BufWriter::new);
 }

 pub fn flush(&mut self) {
 if let Some(ref mut w) = self.writer {
 let _ = w.flush();
 }
 }
}

pub type SharedLogs = Arc<Mutex<LogStore>>;

pub fn render_logs_tab(ui: &mut egui::Ui, logs: &SharedLogs, status: &mut String) {
    let (mut show_info, mut show_warn, mut show_error, mut auto_scroll, mut filter_text, c_info, c_warn, c_err, visible) = {
        let store = logs.lock().unwrap_or_else(|e| e.into_inner());
        let needle = store.filter_text.to_ascii_lowercase();
        let (mut ci, mut cw, mut ce) = (0usize, 0usize, 0usize);
        let mut vis = Vec::with_capacity(store.entries.len());
        for (i, e) in store.entries.iter().enumerate() {
            match e.level {
                LogLevel::Info => ci += 1,
                LogLevel::Warn => cw += 1,
                LogLevel::Error => ce += 1,
            }
            let ok = match e.level {
                LogLevel::Info => store.show_info,
                LogLevel::Warn => store.show_warn,
                LogLevel::Error => store.show_error,
            };
            if ok && (needle.is_empty() || e.text.to_ascii_lowercase().contains(&needle)) {
                vis.push((i + 1, e.clone()));
            }
        }
        (store.show_info, store.show_warn, store.show_error, store.auto_scroll, store.filter_text.clone(), ci, cw, ce, vis)
    };

    let mut do_copy = false;
    let mut do_clear = false;

    egui::Frame::group(ui.style())
        .fill(egui::Color32::from_rgb(18, 22, 30))
        .corner_radius(egui::CornerRadius::same(10))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let pill = |ui: &mut egui::Ui, on: &mut bool, label: String, col: egui::Color32| {
                    let bg = if *on { col.linear_multiply(0.24) } else { egui::Color32::from_rgb(24, 28, 38) };
                    let fg = if *on { col } else { egui::Color32::from_rgb(130, 138, 152) };
                    let btn = egui::Button::new(egui::RichText::new(label).strong().small().color(fg))
                        .fill(bg)
                        .stroke(egui::Stroke::new(1.0, if *on { col } else { egui::Color32::from_rgb(45, 52, 66) }))
                        .corner_radius(egui::CornerRadius::same(14));
                    if ui.add(btn).clicked() { *on = !*on; }
                };
                pill(ui, &mut show_info, format!("Info · {}", c_info), egui::Color32::from_rgb(120, 195, 255));
                pill(ui, &mut show_warn, format!("Warn · {}", c_warn), egui::Color32::from_rgb(255, 196, 64));
                pill(ui, &mut show_error, format!("Error · {}", c_err), egui::Color32::from_rgb(255, 88, 96));

                ui.separator();
                ui.add(egui::TextEdit::singleline(&mut filter_text).hint_text("Фильтр по тексту...").desired_width(190.0));
                if !filter_text.is_empty() && ui.small_button("✕").clicked() { filter_text.clear(); }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Очистить").clicked() { do_clear = true; }
                    if ui.small_button("Копировать").clicked() { do_copy = true; }
                    if ui.small_button("Папка").clicked() { let _ = open::that(crate::api::base_dir().join("logs")); }
                    crate::ios_toggle(ui, &mut auto_scroll, "Автоскролл");
                });
            });
        });

    ui.add_space(6.0);

    {
        let mut store = logs.lock().unwrap_or_else(|e| e.into_inner());
        store.show_info = show_info;
        store.show_warn = show_warn;
        store.show_error = show_error;
        store.auto_scroll = auto_scroll;
        store.filter_text = filter_text;
        if do_copy {
            let full: String = store.entries.iter().map(|e| e.text.as_str()).collect::<Vec<_>>().join("
");
            ui.ctx().copy_text(full);
            *status = "Логи скопированы в буфер обмена.".to_owned();
        }
        if do_clear {
            store.clear();
            *status = "Консоль логов очищена.".to_owned();
        }
    }

    egui::Frame::group(ui.style())
        .fill(egui::Color32::from_rgb(11, 13, 18))
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(34, 40, 52)))
        .corner_radius(egui::CornerRadius::same(10))
        .show(ui, |ui| {
            if visible.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label(egui::RichText::new("Логов пока нет. Запусти игру — они появятся здесь").weak());
                });
                return;
            }
            egui::ScrollArea::both()
                .auto_shrink([false, false])
                .stick_to_bottom(auto_scroll)
                .show_rows(ui, 18.0, visible.len(), |ui, row_range| {
                    for idx in row_range {
                        let (line_no, entry) = &visible[idx];
                        let (badge, color) = match entry.level {
                            LogLevel::Info => ("INF", egui::Color32::from_rgb(212, 218, 228)),
                            LogLevel::Warn => ("WRN", egui::Color32::from_rgb(255, 200, 74)),
                            LogLevel::Error => ("ERR", egui::Color32::from_rgb(255, 92, 98)),
                        };
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(egui::RichText::new(format!("{:>4}", line_no)).monospace().size(11.0).color(egui::Color32::from_rgb(82, 90, 106)));
                            ui.label(egui::RichText::new(badge).monospace().strong().size(11.0).color(color));
                            ui.add(egui::Label::new(egui::RichText::new(&entry.text).monospace().size(12.0).color(color)).wrap_mode(egui::TextWrapMode::Extend));
                        });
                    }
                });
        });
}
