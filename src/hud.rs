use eframe::egui::{self, Color32, Stroke};
use std::sync::{Arc, Mutex};
use std::{thread, time::Duration};
use sysinfo::{Components, System};

#[derive(Clone, Default)]
pub struct HardwareMetrics {
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub cpu_temp: Option<f32>,
    pub gpu_temp: Option<f32>,
}

pub fn spawn_hardware_monitor() -> Arc<Mutex<HardwareMetrics>> {
    let state = Arc::new(Mutex::new(HardwareMetrics::default()));
    let st = Arc::clone(&state);
    thread::spawn(move || {
        let mut sys = System::new();
        let mut comps = Components::new_with_refreshed_list();
        loop {
            sys.refresh_memory();
            comps.refresh(true);
            let (mut cpu_t, mut gpu_t) = (None::<f32>, None::<f32>);
            for c in &comps {
                let lbl = c.label().to_ascii_lowercase();
                if let Some(t) = c.temperature() {
                    if (lbl.contains("cpu") || lbl.contains("tctl") || lbl.contains("package")) && cpu_t.map(|x| t > x).unwrap_or(true) {
                        cpu_t = Some(t);
                    } else if (lbl.contains("gpu") || lbl.contains("edge") || lbl.contains("nvidia") || lbl.contains("amdgpu")) && gpu_t.map(|x| t > x).unwrap_or(true) {
                        gpu_t = Some(t);
                    }
                }
            }
            if let Ok(mut g) = st.lock() {
                g.ram_used_gb = sys.used_memory() as f32 / 1_073_741_824.0;
                g.ram_total_gb = sys.total_memory() as f32 / 1_073_741_824.0;
                g.cpu_temp = cpu_t;
                g.gpu_temp = gpu_t;
            }
            thread::sleep(Duration::from_millis(1500));
        }
    });
    state
}

pub fn render_hud_overlay(ctx: &egui::Context, metrics: &Arc<Mutex<HardwareMetrics>>, visible: bool, accent: Color32, top_anchor: bool) {
    if !visible {
        return;
    }
    let m = metrics.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let cpu_hot = m.cpu_temp.map(|t| t >= 85.0).unwrap_or(false);
    let gpu_hot = m.gpu_temp.map(|t| t >= 85.0).unwrap_or(false);
    let (align, offset) = if top_anchor {
        (egui::Align2::RIGHT_TOP, egui::vec2(-14.0, 50.0))
    } else {
        (egui::Align2::RIGHT_BOTTOM, egui::vec2(-14.0, -44.0))
    };
    egui::Area::new(egui::Id::unique("aaa_hw_hud"))
        .anchor(align, offset)
        .interactable(false)
        .show(ctx, |ui| {
            let stroke = if cpu_hot || gpu_hot {
                Stroke::new(1.5, Color32::from_rgb(255, 65, 65))
            } else {
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 100))
            };
            egui::Frame::NONE
                .fill(Color32::from_rgba_unmultiplied(15, 18, 25, 220))
                .stroke(stroke)
                .corner_radius(8.0)
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("RAM {:.1}/{:.0}G", m.ram_used_gb, m.ram_total_gb)).monospace().size(11.5).color(Color32::from_rgb(180, 225, 255)));
                        if let Some(ct) = m.cpu_temp {
                            ui.separator();
                            ui.label(egui::RichText::new(format!("CPU {:.0}°C", ct)).monospace().size(11.5).color(if cpu_hot { Color32::from_rgb(255, 75, 75) } else { accent }));
                        }
                        if let Some(gt) = m.gpu_temp {
                            ui.separator();
                            ui.label(egui::RichText::new(format!("GPU {:.0}°C", gt)).monospace().size(11.5).color(if gpu_hot { Color32::from_rgb(255, 75, 75) } else { accent }));
                        }
                    });
                });
        });
}
