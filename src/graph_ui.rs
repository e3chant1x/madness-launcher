use crate::conflict_solver::JarModNode;
use crate::mod_versions::InstalledModMeta;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use std::collections::HashMap;

pub struct GraphNodeState { pub info: JarModNode, pub pos: Pos2, pub vel: Vec2 }

#[derive(Default)]
pub struct DependencyGraphState {
    pub instance_id: String,
    pub nodes: Vec<GraphNodeState>,
    pub selected_idx: Option<usize>,
    pub dragged_idx: Option<usize>,
    pub energy: f32,
}

impl DependencyGraphState {
    pub fn rebuild(&mut self, inst_id: &str, raw_nodes: Vec<JarModNode>, center: Pos2) {
        self.instance_id = inst_id.to_owned();
        self.selected_idx = None;
        self.energy = 1.0;
        let count = raw_nodes.len().max(1);
        self.nodes = raw_nodes.into_iter().enumerate().map(|(i, info)| {
            let angle = (i as f32 / count as f32) * std::f32::consts::TAU;
            GraphNodeState { info, pos: center + Vec2::new(angle.cos() * 135.0, angle.sin() * 135.0), vel: Vec2::ZERO }
        }).collect();
    }

    pub fn render(&mut self, ui: &mut egui::Ui, manifest: &HashMap<String, InstalledModMeta>) {
        let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 10.0, Color32::from_rgba_unmultiplied(12, 14, 20, 200));

        if self.nodes.is_empty() {
            painter.text(rect.center(), egui::Align2::CENTER_CENTER, "В активной сборке нет модов для построения графа", egui::FontId::proportional(16.0), Color32::GRAY);
            return;
        }

        let mut id_to_idx = HashMap::new();
        for (i, n) in self.nodes.iter().enumerate() {
            id_to_idx.insert(n.info.mod_id.clone(), i);
            for prov in &n.info.provides { id_to_idx.insert(prov.clone(), i); }
        }

        let mut edges = Vec::new();
        for (u, n) in self.nodes.iter().enumerate() {
            for dep_id in n.info.depends.keys() {
                if let Some(&v) = id_to_idx.get(dep_id) { if u != v { edges.push((u, v, false)); } }
            }
            for conf_id in n.info.conflicts.keys() {
                if let Some(&v) = id_to_idx.get(conf_id) { if u != v { edges.push((u, v, true)); } }
            }
        }

        let len = self.nodes.len();
        if self.energy > 0.04 || self.dragged_idx.is_some() {
        let mut max_v = 0.0_f32;
        for i in 0..len {
            if self.dragged_idx == Some(i) { continue; }
            let mut force = (rect.center() - self.nodes[i].pos) * 0.04;
            for j in 0..len {
                if i == j { continue; }
                let diff = self.nodes[i].pos - self.nodes[j].pos;
                let dist = diff.length().max(18.0);
                if dist < 220.0 { force += (diff / dist) * (3600.0 / (dist * dist)); }
            }
            self.nodes[i].vel = (self.nodes[i].vel + force) * 0.82;
            max_v = max_v.max(self.nodes[i].vel.length());
            let v = self.nodes[i].vel; self.nodes[i].pos += v;
            self.nodes[i].pos.x = self.nodes[i].pos.x.clamp(rect.left() + 50.0, rect.right() - 50.0);
            self.nodes[i].pos.y = self.nodes[i].pos.y.clamp(rect.top() + 35.0, rect.bottom() - 35.0);
        }
        for &(u, v, _) in &edges {
            let diff = self.nodes[v].pos - self.nodes[u].pos;
            let dist = diff.length().max(1.0);
            let spring = (diff / dist) * ((dist - 125.0) * 0.015);
            if self.dragged_idx != Some(u) { self.nodes[u].pos += spring; }
            if self.dragged_idx != Some(v) { self.nodes[v].pos -= spring; }
        }
        self.energy = max_v;
        }

        let pointer = ui.input(|i| i.pointer.hover_pos());
        let hovered_idx = pointer.and_then(|mp| self.nodes.iter().position(|n| n.pos.distance(mp) <= 24.0));

        for &(u, v, is_conflict) in &edges {
            let (p1, p2) = (self.nodes[u].pos, self.nodes[v].pos);
            let active = hovered_idx.map(|h| h == u || h == v).unwrap_or(true);
            let alpha = if active { 215 } else { 35 };
            let col = if is_conflict { Color32::from_rgba_unmultiplied(255, 70, 70, alpha) } else { Color32::from_rgba_unmultiplied(27, 217, 106, alpha) };
            let ctrl1 = p1 + Vec2::new((p2.x - p1.x) * 0.3, -25.0);
            let ctrl2 = p2 - Vec2::new((p2.x - p1.x) * 0.3, 25.0);
            painter.add(egui::epaint::CubicBezierShape::from_points_stroke([p1, ctrl1, ctrl2, p2], false, Color32::TRANSPARENT, Stroke::new(if active { 2.0 } else { 1.0 }, col)));
        }

        for i in 0..len {
            let pos = self.nodes[i].pos;
            let resp = ui.interact(Rect::from_center_size(pos, Vec2::splat(44.0)), ui.scope_id().with(("graph_node", i)), Sense::click_and_drag());
            if resp.dragged() { self.dragged_idx = Some(i); self.nodes[i].pos += resp.drag_delta(); }
            else if self.dragged_idx == Some(i) { self.dragged_idx = None; }
            if resp.clicked() { self.selected_idx = Some(i); }

            let (is_hov, is_sel) = (hovered_idx == Some(i), self.selected_idx == Some(i));
            let radius = if is_hov || is_sel { 22.0 } else { 18.0 };
            painter.circle_filled(pos, radius + 4.0, Color32::from_rgba_unmultiplied(27, 217, 106, if is_hov { 55 } else { 18 }));
            painter.circle_filled(pos, radius, Color32::from_rgb(28, 34, 46));
            painter.circle_stroke(pos, radius, Stroke::new(if is_sel { 2.5 } else { 1.5 }, if is_sel { Color32::from_rgb(27, 217, 106) } else { Color32::from_rgb(110, 140, 175) }));
            painter.text(pos + Vec2::new(0.0, radius + 10.0), egui::Align2::CENTER_TOP, &self.nodes[i].info.name, egui::FontId::proportional(11.5), Color32::WHITE);
        }

        if let Some(sel) = self.selected_idx {
            if let Some(node) = self.nodes.get(sel) {
                let meta = manifest.get(&node.info.filename).cloned();
                let mut close_card = false;
                egui::Window::new(format!("Мод: {}", node.info.name)).collapsible(false).resizable(false).anchor(egui::Align2::LEFT_BOTTOM, Vec2::new(16.0, -48.0)).show(ui.ctx(), |ui| {
                    ui.label(format!("ID: {}", node.info.mod_id));
                    ui.label(format!("Версия: {}", node.info.version));
                    ui.label(format!("Файл: {}", node.info.filename));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let url = meta.as_ref().filter(|m| !m.project_id.is_empty()).map(|m| format!("https://modrinth.com{}", m.project_id)).unwrap_or_else(|| format!("https://modrinth.com{}", node.info.mod_id));
                        if ui.button("Открыть на Modrinth").clicked() { let _ = open::that(url); }
                        if ui.button("Закрыть").clicked() { close_card = true; }
                    });
                });
                if close_card { self.selected_idx = None; }
            }
        }
        if self.energy > 0.04 || self.dragged_idx.is_some() { ui.ctx().request_repaint(); }
    }
}
