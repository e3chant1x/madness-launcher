use eframe::egui::{self, Color32, CornerRadius};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GcMode {
    #[default]
    G1GC,
    ZGC,
    Shenandoah,
}

impl GcMode {
    pub const ALL: [Self; 3] = [Self::G1GC, Self::ZGC, Self::Shenandoah];
    pub fn label(self) -> &'static str {
        match self {
            Self::G1GC => "G1GC (Standard)",
            Self::ZGC => "ZGC (Low Latency)",
            Self::Shenandoah => "Shenandoah GC",
        }
    }

    pub fn jvm_flags(self) -> &'static [&'static str] {
        match self {
            Self::G1GC => &[
                "-XX:+UseG1GC",
                "-XX:+UnlockExperimentalVMOptions",
                "-XX:G1NewSizePercent=20",
                "-XX:G1ReservePercent=20",
                "-XX:MaxGCPauseMillis=50",
                "-XX:G1HeapRegionSize=32M",
            ],
            Self::ZGC => &["-XX:+UseZGC", "-XX:+AlwaysPreTouch"],
            Self::Shenandoah => &["-XX:+UseShenandoahGC", "-XX:+AlwaysPreTouch"],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BenchmarkRecord {
    pub id: String,
    pub timestamp: u64,
    pub label: String,
    pub patched: bool,
    pub patched_classes: usize,
    pub gc_mode: String,
    pub gc_count: usize,
    pub avg_pause_ms: f64,
    pub p99_pause_ms: f64,
    pub max_pause_ms: f64,
    pub total_pause_ms: f64,
    pub jfr_file: Option<String>,
}

pub fn load_benchmarks(inst_dir: &Path) -> Vec<BenchmarkRecord> {
    fs::read_to_string(inst_dir.join("benchmarks.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_benchmarks(inst_dir: &Path, list: &[BenchmarkRecord]) {
    if let Ok(json) = serde_json::to_string_pretty(list) {
        let _ = fs::write(inst_dir.join("benchmarks.json"), json);
    }
}

pub struct ActiveProfileSession {
    pub run_id: String,
    pub label: String,
    pub patched: bool,
    pub patched_classes: usize,
    pub gc_mode: String,
    pub gc_log_path: PathBuf,
    pub jfr_path: PathBuf,
}

pub fn prepare_profile_session(
    inst_dir: &Path,
    label: &str,
    patched: bool,
    patched_classes: usize,
    gc_mode: GcMode,
) -> (ActiveProfileSession, Vec<String>) {
    let prof_dir = inst_dir.join("profiles");
    let _ = fs::create_dir_all(&prof_dir);
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let run_id = format!("run_{}", ts);
    let gc_log_path = prof_dir.join(format!("{}_gc.log", run_id));
    let jfr_path = prof_dir.join(format!("{}.jfr", run_id));
    let flags = vec![
        format!("-Xlog:gc*:file={}:time,uptime,level,tags", gc_log_path.display()),
        format!("-XX:StartFlightRecording=filename={},settings=profile,dumponexit=true", jfr_path.display()),
    ];
    (ActiveProfileSession { run_id, label: label.to_owned(), patched, patched_classes, gc_mode: gc_mode.label().to_owned(), gc_log_path, jfr_path }, flags)
}

pub fn parse_gc_pauses_ms(gc_log_text: &str) -> Vec<f64> {
    let mut pauses = Vec::new();
    for line in gc_log_text.lines() {
        if !line.contains("Pause") && !line.contains("pause") { continue; }
        if let Some(last_tok) = line.split_whitespace().last() {
            if let Some(num_str) = last_tok.strip_suffix("ms") {
                if let Ok(val) = num_str.replace(',', ".").parse::<f64>() {
                    if (0.0..60_000.0).contains(&val) {
                        pauses.push(val);
                    }
                }
            }
        }
    }
    pauses
}

pub fn finalize_profile_session(inst_dir: &Path, session: &ActiveProfileSession) -> Option<BenchmarkRecord> {
    let raw_gc = fs::read_to_string(&session.gc_log_path).ok()?;
    let mut pauses = parse_gc_pauses_ms(&raw_gc);
    pauses.sort_by(|a, b| a.total_cmp(b));

    let count = pauses.len();
    let total: f64 = pauses.iter().sum();
    let avg = if count > 0 { total / count as f64 } else { 0.0 };
    let max = pauses.last().copied().unwrap_or(0.0);
    let p99 = if count > 0 {
        let idx = (((count as f64) * 0.99).ceil() as usize).saturating_sub(1).min(count - 1);
        pauses[idx]
    } else {
        0.0
    };

    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let rec = BenchmarkRecord {
        id: session.run_id.clone(),
        timestamp: ts,
        label: session.label.clone(),
        patched: session.patched,
        patched_classes: session.patched_classes,
        gc_mode: session.gc_mode.clone(),
        gc_count: count,
        avg_pause_ms: avg,
        p99_pause_ms: p99,
        max_pause_ms: max,
        total_pause_ms: total,
        jfr_file: session.jfr_path.is_file().then(|| session.jfr_path.to_string_lossy().into_owned()),
    };

    let mut all = load_benchmarks(inst_dir);
    all.insert(0, rec.clone());
    all.truncate(30);
    save_benchmarks(inst_dir, &all);
    Some(rec)
}

pub fn render_benchmark_panel(ui: &mut egui::Ui, inst_dir: Option<&Path>, ac: Color32, status_out: &mut String) {
    egui::Frame::group(ui.style()).corner_radius(CornerRadius::same(10)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.strong(egui::RichText::new("🔬 A/B Бенчмарк ядра и GC (JFR + -Xlog:gc*)").color(ac));
            if let Some(dir) = inst_dir {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("📂 core_patch/classes").clicked() {
                        let d = dir.join("core_patch").join("classes");
                        let _ = fs::create_dir_all(&d);
                        let _ = open::that(d);
                    }
                    if ui.small_button("🗑 Сброс").clicked() {
                        let _ = fs::remove_file(dir.join("benchmarks.json"));
                        *status_out = "История замеров очищена.".to_owned();
                    }
                });
            }
        });

        let Some(dir) = inst_dir else {
            ui.label(egui::RichText::new("Выберите активную сборку во вкладке «Играть».").weak());
            return;
        };
        let records = load_benchmarks(dir);
        if records.is_empty() {
            ui.label(egui::RichText::new("Замеров нет. Включите «JFR + GC профилирование» в настройках сборки и запустите игру.").small().weak());
            return;
        }
        ui.add_space(4.0);
        egui::ScrollArea::vertical().max_height(155.0).show(ui, |ui| {
            for r in &records {
                egui::Frame::NONE.fill(Color32::from_rgba_unmultiplied(20, 25, 36, 220)).corner_radius(CornerRadius::same(7)).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let tag = if r.patched {
                            egui::RichText::new(format!("⚡ PATCH ({} cl)", r.patched_classes)).strong().color(ac)
                        } else {
                            egui::RichText::new("📦 VANILLA").strong().color(Color32::from_rgb(175, 190, 210))
                        };
                        ui.label(tag);
                        ui.separator();
                        ui.label(egui::RichText::new(&r.gc_mode).monospace().small());
                        ui.separator();
                        ui.label(egui::RichText::new(format!("GC: {} | Avg: {:.2}ms | P99: {:.2}ms | Max: {:.2}ms", r.gc_count, r.avg_pause_ms, r.p99_pause_ms, r.max_pause_ms)).monospace().small().color(if r.max_pause_ms > 25.0 { Color32::from_rgb(255, 110, 110) } else { Color32::from_rgb(130, 245, 175) }));
                        if let Some(ref jfr) = r.jfr_file {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("📊 JFR Summary").clicked() {
                                    if let Ok(out) = Command::new("jfr").args(["summary", jfr]).output() {
                                        let summary_path = Path::new(jfr).with_extension("summary.txt");
                                        let _ = fs::write(&summary_path, &out.stdout);
                                        let _ = open::that(&summary_path);
                                        *status_out = format!("Сводка JFR: {}", summary_path.display());
                                    } else {
                                        *status_out = "Утилита jfr не найдена в PATH".to_owned();
                                    }
                                }
                            });
                        }
                    });
                });
                ui.add_space(3.0);
            }
        });
    });
}
