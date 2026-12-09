use eframe::egui::{self, Color32, Pos2, Sense, Stroke, Vec2};
use flate2::read::GzDecoder;
use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;

pub struct VoxelModel {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub length: i32,
    pub blocks: Vec<(i32, i32, i32, Color32)>,
}

pub struct SchematicViewerState {
    pub path_input: String,
    pub model: Option<VoxelModel>,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub error: Option<String>,
}

impl Default for SchematicViewerState {
    fn default() -> Self {
        Self { path_input: String::new(), model: None, yaw: 0.75, pitch: 0.48, zoom: 12.0, error: None }
    }
}

struct NbtCursor<'a> { buf: &'a [u8], pos: usize }

impl<'a> NbtCursor<'a> {
    fn u8(&mut self) -> Option<u8> { let v = *self.buf.get(self.pos)?; self.pos += 1; Some(v) }
    fn i16(&mut self) -> Option<i16> { let b = self.buf.get(self.pos..self.pos + 2)?; self.pos += 2; Some(i16::from_be_bytes([b[0], b[1]])) }
    fn i32(&mut self) -> Option<i32> { let b = self.buf.get(self.pos..self.pos + 4)?; self.pos += 4; Some(i32::from_be_bytes([b[0], b[1], b[2], b[3]])) }
    fn str(&mut self) -> Option<String> {
        let len = u16::from_be_bytes([self.u8()?, self.u8()?]) as usize;
        let s = std::str::from_utf8(self.buf.get(self.pos..self.pos + len)?).ok()?.to_owned();
        self.pos += len;
        Some(s)
    }
    fn skip(&mut self, tag: u8) -> Option<()> {
        match tag {
            1 => { self.pos += 1; } 2 => { self.pos += 2; } 3 | 5 => { self.pos += 4; } 4 | 6 => { self.pos += 8; }
            7 => { let n = self.i32()? as usize; self.pos += n; }
            8 => { let _ = self.str()?; }
            9 => { let sub = self.u8()?; let n = self.i32()?; for _ in 0..n { self.skip(sub)?; } }
            10 => loop { let t = self.u8()?; if t == 0 { break; } let _ = self.str()?; self.skip(t)?; },
            11 => { let n = self.i32()? as usize; self.pos += n * 4; }
            12 => { let n = self.i32()? as usize; self.pos += n * 8; }
            _ => return None,
        }
        Some(())
    }
}

fn color_for_block(id: u32, name: &str) -> Color32 {
    if name.contains("grass") || name.contains("leaves") { return Color32::from_rgb(76, 175, 80); }
    if name.contains("water") { return Color32::from_rgba_unmultiplied(45, 135, 255, 190); }
    if name.contains("lava") || name.contains("redstone") { return Color32::from_rgb(235, 75, 55); }
    if name.contains("wood") || name.contains("oak") || name.contains("planks") { return Color32::from_rgb(168, 125, 72); }
    if name.contains("glass") { return Color32::from_rgba_unmultiplied(195, 235, 255, 140); }
    let h = id.wrapping_mul(2654435761);
    Color32::from_rgb(95 + ((h >> 16) as u8 % 120), 105 + ((h >> 8) as u8 % 120), 115 + (h as u8 % 120))
}

pub fn load_schematic_file(path: &Path) -> Result<VoxelModel, String> {
    let raw = fs::read(path).map_err(|e| e.to_string())?;
    let mut data = Vec::new();
    if raw.starts_with(&[0x1F, 0x8B]) {
        GzDecoder::new(Cursor::new(&raw)).read_to_end(&mut data).map_err(|e| format!("Gzip: {}", e))?;
    } else {
        data = raw;
    }

    let mut cur = NbtCursor { buf: &data, pos: 0 };
    if cur.u8() != Some(10) { return Err("Корневой NBT тег не Compound".to_owned()); }
    let _ = cur.str();

    let (mut w, mut h, mut l) = (0i32, 0i32, 0i32);
    let mut legacy_blocks: Vec<u8> = Vec::new();
    let mut varint_data: Vec<u8> = Vec::new();
    let mut palette: HashMap<i32, String> = HashMap::new();

    while let Some(tag) = cur.u8() {
        if tag == 0 { break; }
        let name = cur.str().unwrap_or_default();
        match (tag, name.as_str()) {
            (2, "Width") => w = cur.i16().unwrap_or(0) as i32,
            (2, "Height") => h = cur.i16().unwrap_or(0) as i32,
            (2, "Length") => l = cur.i16().unwrap_or(0) as i32,
            (7, "Blocks") => { let n = cur.i32().unwrap_or(0) as usize; if let Some(s) = cur.buf.get(cur.pos..cur.pos + n) { legacy_blocks = s.to_vec(); cur.pos += n; } }
            (7, "BlockData") => { let n = cur.i32().unwrap_or(0) as usize; if let Some(s) = cur.buf.get(cur.pos..cur.pos + n) { varint_data = s.to_vec(); cur.pos += n; } }
            (10, "Palette") => {
                while let Some(pt) = cur.u8() {
                    if pt == 0 { break; }
                    let bname = cur.str().unwrap_or_default();
                    if pt == 3 { if let Some(idx) = cur.i32() { palette.insert(idx, bname); } } else { let _ = cur.skip(pt); }
                }
            }
            _ => { let _ = cur.skip(tag); }
        }
    }

    if w <= 0 || h <= 0 || l <= 0 { return Err("Некорректные габариты схематики".to_owned()); }
    let mut blocks = Vec::new();

    if !legacy_blocks.is_empty() {
        for (i, &bid) in legacy_blocks.iter().enumerate() {
            if bid == 0 { continue; }
            let y = (i as i32) / (w * l);
            let rem = (i as i32) % (w * l);
            let z = rem / w;
            let x = rem % w;
            blocks.push((x - w / 2, y - h / 2, z - l / 2, color_for_block(bid as u32, "")));
        }
    } else if !varint_data.is_empty() {
        let (mut p, mut idx) = (0usize, 0i32);
        while p < varint_data.len() && idx < w * h * l {
            let (mut val, mut shift) = (0i32, 0);
            loop {
                let b = *varint_data.get(p).unwrap_or(&0);
                p += 1;
                val |= ((b & 0x7F) as i32) << shift;
                if (b & 0x80) == 0 { break; }
                shift += 7;
            }
            let bname = palette.get(&val).map(String::as_str).unwrap_or("");
            if !bname.contains("air") && !bname.is_empty() {
                let y = idx / (w * l);
                let rem = idx % (w * l);
                let z = rem / w;
                let x = rem % w;
                blocks.push((x - w / 2, y - h / 2, z - l / 2, color_for_block(val as u32, bname)));
            }
            idx += 1;
        }
    }

    Ok(VoxelModel { name: path.file_name().unwrap_or_default().to_string_lossy().into_owned(), width: w, height: h, length: l, blocks })
}

pub fn render_3d_viewport(ui: &mut egui::Ui, state: &mut SchematicViewerState) {
    let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 10.0, Color32::from_rgb(12, 14, 20));

    if resp.dragged() {
        let d = resp.drag_delta();
        state.yaw += d.x * 0.012;
        state.pitch = (state.pitch + d.y * 0.012).clamp(-1.4, 1.4);
    }
    let scroll = ui.input(|i| i.smooth_scroll_delta.y);
    if resp.hovered() && scroll.abs() > 0.1 {
        state.zoom = (state.zoom + scroll * 0.04).clamp(2.0, 42.0);
    }

    let Some(ref model) = state.model else {
        painter.text(rect.center(), egui::Align2::CENTER_CENTER, "Укажите путь к .schem или .schematic файлу выше для 3D-рендера", egui::FontId::proportional(15.0), Color32::GRAY);
        return;
    };

    let (cy, sy) = (state.yaw.cos(), state.yaw.sin());
    let (cp, sp) = (state.pitch.cos(), state.pitch.sin());
    let mut projected: Vec<(f32, Pos2, Color32)> = model.blocks.iter().take(12_000).map(|&(bx, by, bz, col)| {
        let (x, y, z) = (bx as f32, by as f32, bz as f32);
        let rx = x * cy - z * sy;
        let rz = x * sy + z * cy;
        let ry = y * cp - rz * sp;
        let depth = y * sp + rz * cp;
        let scr = rect.center() + Vec2::new(rx * state.zoom, -ry * state.zoom);
        (depth, scr, col)
    }).collect();

    projected.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let sz = (state.zoom * 0.85).max(2.0);
    for (_, pos, col) in projected {
        let vrect = egui::Rect::from_center_size(pos, Vec2::splat(sz));
        painter.rect_filled(vrect, 1.0, col);
        if sz > 5.0 { painter.rect_stroke(vrect, 1.0, Stroke::new(0.6, Color32::from_black_alpha(90)), egui::StrokeKind::Inside); }
    }
    painter.text(rect.left_top() + Vec2::splat(12.0), egui::Align2::LEFT_TOP, format!("{} ({}x{}x{}) • Блоков: {}", model.name, model.width, model.height, model.length, model.blocks.len()), egui::FontId::monospace(12.0), Color32::from_rgb(130, 255, 180));
}
