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
    let (mut show_info, mut show_warn, mut show_error, mut auto_scroll, mut filter_text, total_len, visible) = {
        let store = logs.lock().unwrap_or_else(|e| e.into_inner());
        let needle = store.filter_text.to_ascii_lowercase();
        let vis: Vec<LogEntry> = store
            .entries
            .iter()
            .filter(|e| {
                let lvl_ok = match e.level {
                    LogLevel::Info => store.show_info,
                    LogLevel::Warn => store.show_warn,
                    LogLevel::Error => store.show_error,
                };
                lvl_ok && (needle.is_empty() || e.text.to_ascii_lowercase().contains(&needle))
            })
            .cloned()
            .collect();
        (
            store.show_info,
            store.show_warn,
            store.show_error,
            store.auto_scroll,
            store.filter_text.clone(),
            store.entries.len(),
            vis,
        )
    };

    let mut do_copy = false;
    let mut do_clear = false;

    ui.horizontal(|ui| {
        ui.heading("Логи игры и лаунчера");
        ui.separator();
        ui.toggle_value(&mut show_info, egui::RichText::new("ℹ Info").color(egui::Color32::from_rgb(210, 215, 225)));
        ui.toggle_value(&mut show_warn, egui::RichText::new("Warn").color(egui::Color32::from_rgb(255, 200, 70)));
        ui.toggle_value(&mut show_error, egui::RichText::new("Error").color(egui::Color32::from_rgb(255, 95, 95)));
        ui.separator();
        crate::ios_toggle(ui, &mut auto_scroll, "Автоскролл");
    });

    ui.horizontal(|ui| {
        ui.label("Поиск:");
        ui.add(egui::TextEdit::singleline(&mut filter_text).desired_width(220.0));
        if ui.button("Копировать всё").clicked() {
            do_copy = true;
        }
        if ui.button("Очистить").clicked() {
            do_clear = true;
        }
        ui.label(egui::RichText::new(format!("Строк: {} / {}", total_len, MAX_LOG_LINES)).weak().small());
    });
    ui.separator();

    {
        let mut store = logs.lock().unwrap_or_else(|e| e.into_inner());
        store.show_info = show_info;
        store.show_warn = show_warn;
        store.show_error = show_error;
        store.auto_scroll = auto_scroll;
        store.filter_text = filter_text;
        if do_copy {
            let full: String = store.entries.iter().map(|e| e.text.as_str()).collect::<Vec<_>>().join("\n");
            ui.ctx().copy_text(full);
            *status = "Логи скопированы в буфер обмена".to_owned();
        }
        if do_clear {
            store.clear();
            *status = "Логи очищены".to_owned();
        }
    }

    let row_height = 17.0;
    egui::Frame::group(ui.style())
        .fill(egui::Color32::from_rgb(14, 16, 21))
        .corner_radius(egui::CornerRadius::same(8))
        .show(ui, |ui| {
            egui::ScrollArea::both()
                .auto_shrink([false, false])
                .stick_to_bottom(auto_scroll)
                .show_rows(ui, row_height, visible.len(), |ui, row_range| {
                    for idx in row_range {
                        let entry = &visible[idx];
                        let color = match entry.level {
                            LogLevel::Info => egui::Color32::from_rgb(220, 224, 232),
                            LogLevel::Warn => egui::Color32::from_rgb(255, 204, 80),
                            LogLevel::Error => egui::Color32::from_rgb(255, 92, 92),
                        };
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&entry.text)
                                    .monospace()
                                    .size(12.0)
                                    .color(color),
                            )
                            .wrap_mode(egui::TextWrapMode::Extend),
                        );
                    }
                });
        });
}
