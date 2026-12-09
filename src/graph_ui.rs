use crate::conflict_solver::JarModNode;
use crate::icons::IconCache;
use crate::mod_versions::InstalledModMeta;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, TextureHandle, Vec2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct GraphNodeState {
    pub info: JarModNode,
    pub pos: Pos2,
    pub vel: Vec2,
    pub mass: f32,
    pub radius: f32,
    pub size_mb: f32,
    pub jar_path: PathBuf,
    pub tex: Option<TextureHandle>,
    pub tex_checked: bool,
}

#[derive(Default)]
pub struct DependencyGraphState {
    pub instance_id: String,
    pub nodes: Vec<GraphNodeState>,
    pub edges: Vec<(usize, usize, bool)>,
    pub selected_idx: Option<usize>,
    pub dragged_idx: Option<usize>,
    pub energy: f32,
}

impl DependencyGraphState {
    pub fn rebuild(&mut self, inst_id: &str, inst_dir: &Path, raw_nodes: Vec<JarModNode>, center: Pos2) {
        self.instance_id = inst_id.to_owned();
        self.selected_idx = None;
        self.energy = 1.6;
        let count = raw_nodes.len().max(1);
        self.nodes = raw_nodes.into_iter().enumerate().map(|(i, info)| {
            let angle = (i as f32 / count as f32) * std::f32::consts::TAU;
            let jar_path = inst_dir.join("mods").join(&info.filename);
            let bytes = std::fs::metadata(&jar_path).map(|m| m.len()).unwrap_or(120_000);
            let mb = bytes as f32 / 1_048_576.0;
            let w = (mb.max(0.03).ln() + 3.6).clamp(0.4, 5.5);
            let radius = (15.0 + w * 4.2).clamp(15.0, 36.0);
            let mass = (0.7 + w * 0.65).clamp(0.8, 4.5);
            GraphNodeState { info, pos: center + Vec2::new(angle.cos() * 145.0, angle.sin() * 145.0), vel: Vec2::ZERO, mass, radius, size_mb: mb, jar_path, tex: None, tex_checked: false }
        }).collect();

        let mut id_to_idx = HashMap::new();
        for (i, n) in self.nodes.iter().enumerate() {
            id_to_idx.insert(n.info.mod_id.clone(), i);
            for prov in &n.info.provides { id_to_idx.insert(prov.clone(), i); }
        }
        self.edges.clear();
        for (u, n) in self.nodes.iter().enumerate() {
            for dep in n.info.depends.keys() { if let Some(&v) = id_to_idx.get(dep) { if u != v { self.edges.push((u, v, false)); } } }
            for conf in n.info.conflicts.keys() { if let Some(&v) = id_to_idx.get(conf) { if u != v { self.edges.push((u, v, true)); } } }
        }
    }

    pub fn render(&mut self, ui: &mut egui::Ui, manifest: &HashMap<String, InstalledModMeta>, _icons: &mut IconCache, ac: Color32) {
        let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 12.0, Color32::from_rgba_unmultiplied(12, 15, 22, 220));
        if self.nodes.is_empty() {
            painter.text(rect.center(), egui::Align2::CENTER_CENTER, "В активной сборке нет модов для графа", egui::FontId::proportional(16.0), Color32::GRAY);
            return;
        }

        // Загружаем по 2 иконки за кадр в GPU-текстуру без фризов UI
        let mut loaded_this_frame = 0;
        for n in &mut self.nodes {
            if !n.tex_checked && loaded_this_frame < 2 {
                n.tex_checked = true;
                n.tex = crate::jar_icon::load_jar_texture(ui.ctx(), &n.jar_path, &n.info.mod_id);
                loaded_this_frame += 1;
                ui.ctx().request_repaint();
            }
        }

        let len = self.nodes.len();
        if self.energy > 0.03 || self.dragged_idx.is_some() {
            let mut forces = vec![Vec2::ZERO; len];
            for i in 0..len {
                forces[i] += (rect.center() - self.nodes[i].pos) * 0.045 * self.nodes[i].mass;
                for j in (i + 1)..len {
                    let diff = self.nodes[i].pos - self.nodes[j].pos;
                    let min_d = self.nodes[i].radius + self.nodes[j].radius + 26.0;
                    let dist = diff.length().max(8.0);
                    let rep = if dist < min_d { (min_d - dist) * 0.45 + 2200.0 / (dist * dist) } else if dist < 260.0 { 2600.0 / (dist * dist) } else { 0.0 };
                    let f = (diff / dist) * rep;
                    forces[i] += f; forces[j] -= f;
                }
            }
            for &(u, v, _) in &self.edges {
                let diff = self.nodes[v].pos - self.nodes[u].pos;
                let dist = diff.length().max(1.0);
                let target_d = self.nodes[u].radius + self.nodes[v].radius + 78.0;
                let spring = (diff / dist) * ((dist - target_d) * 0.032);
                forces[u] += spring; forces[v] -= spring;
            }
            let mut max_v = 0.0_f32;
            for i in 0..len {
                if self.dragged_idx == Some(i) { continue; }
                let acc = forces[i] / self.nodes[i].mass;
                self.nodes[i].vel = (self.nodes[i].vel + acc) * 0.85;
                max_v = max_v.max(self.nodes[i].vel.length());
                let v = self.nodes[i].vel; self.nodes[i].pos += v;
                let r = self.nodes[i].radius + 12.0;
                self.nodes[i].pos.x = self.nodes[i].pos.x.clamp(rect.left() + r, rect.right() - r);
                self.nodes[i].pos.y = self.nodes[i].pos.y.clamp(rect.top() + r, rect.bottom() - r - 14.0);
            }
            self.energy = max_v;
        }

        let pointer = ui.input(|i| i.pointer.hover_pos());
        let hovered_idx = pointer.and_then(|mp| self.nodes.iter().position(|n| n.pos.distance(mp) <= n.radius + 4.0));
        for &(u, v, is_conflict) in &self.edges {
            let (p1, p2) = (self.nodes[u].pos, self.nodes[v].pos);
            let active = hovered_idx.map(|h| h == u || h == v).unwrap_or(true);
            let alpha = if active { 210 } else { 30 };
            let col = if is_conflict { Color32::from_rgba_unmultiplied(255, 70, 70, alpha) } else { Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), alpha) };
            painter.add(egui::epaint::CubicBezierShape::from_points_stroke([p1, p1 + Vec2::new((p2.x - p1.x) * 0.3, -22.0), p2 - Vec2::new((p2.x - p1.x) * 0.3, 22.0), p2], false, Color32::TRANSPARENT, Stroke::new(if active { 2.0 } else { 1.0 }, col)));
        }

        for i in 0..len {
            let (pos, base_r) = (self.nodes[i].pos, self.nodes[i].radius);
            let resp = ui.interact(Rect::from_center_size(pos, Vec2::splat(base_r * 2.1)), ui.scope_id().with(("gn", i)), Sense::click_and_drag());
            if resp.dragged() { self.dragged_idx = Some(i); self.nodes[i].pos += resp.drag_delta(); self.nodes[i].vel = resp.drag_delta() * 0.7; self.energy = 2.0; }
            else if self.dragged_idx == Some(i) { self.dragged_idx = None; }
            if resp.clicked() { self.selected_idx = Some(i); }
            let (is_hov, is_sel) = (hovered_idx == Some(i), self.selected_idx == Some(i));
            let r = if is_hov || is_sel { base_r + 3.0 } else { base_r };
            painter.circle_filled(pos, r + 5.0, Color32::from_rgba_unmultiplied(ac.r(), ac.g(), ac.b(), if is_hov { 60 } else { 18 }));
            painter.circle_filled(pos, r, Color32::from_rgb(24, 30, 42));

            if let Some(ref tex) = self.nodes[i].tex {
                let ir = r * 0.74;
                painter.image(tex.id(), Rect::from_center_size(pos, Vec2::splat(ir * 2.0)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            } else {
                let ch = self.nodes[i].info.name.chars().next().unwrap_or('M').to_uppercase().to_string();
                painter.text(pos, egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional((r * 0.75).max(12.0)), Color32::from_rgb(200, 215, 235));
            }
            painter.circle_stroke(pos, r, Stroke::new(if is_sel { 2.6 } else { 1.6 }, if is_sel { ac } else { Color32::from_rgb(110, 140, 175) }));
            let lbl = if is_hov { format!("{} ({:.2} MB)", self.nodes[i].info.name, self.nodes[i].size_mb) } else { self.nodes[i].info.name.clone() };
            painter.text(pos + Vec2::new(0.0, r + 6.0), egui::Align2::CENTER_TOP, lbl, egui::FontId::proportional(11.5), Color32::WHITE);
        }

        if let Some(sel) = self.selected_idx {
            if let Some(node) = self.nodes.get(sel) {
                let meta = manifest.get(&node.info.filename).cloned();
                let mut close = false;
                egui::Window::new(format!("Мод: {}", node.info.name)).collapsible(false).resizable(false).anchor(egui::Align2::LEFT_BOTTOM, Vec2::new(16.0, -48.0)).show(ui.ctx(), |ui| {
                    ui.label(format!("ID: {} • Вес: {:.2} МБ", node.info.mod_id, node.size_mb));
                    ui.label(format!("Версия: {}", node.info.version));
                    ui.horizontal(|ui| {
                        let url = meta.as_ref().filter(|m| !m.project_id.is_empty()).map(|m| format!("https://modrinth.com{}", m.project_id)).unwrap_or_else(|| format!("https://modrinth.com{}", node.info.mod_id));
                        if ui.button("Открыть на Modrinth").clicked() { let _ = open::that(url); }
                        if ui.button("Закрыть").clicked() { close = true; }
                    });
                });
                if close { self.selected_idx = None; }
            }
        }
        if self.energy > 0.03 || self.dragged_idx.is_some() { ui.ctx().request_repaint(); }
    }
}
