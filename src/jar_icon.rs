use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use zip::ZipArchive;

pub fn load_jar_texture(ctx: &egui::Context, jar_path: &Path, mod_id: &str) -> Option<TextureHandle> {
    let mut zip = ZipArchive::new(File::open(jar_path).ok()?).ok()?;
    let mut target = None::<String>;

    if let Ok(mut f) = zip.by_name("fabric.mod.json") {
        let mut raw = String::new();
        if f.read_to_string(&mut raw).is_ok() {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(p) = v.get("icon").and_then(|x| x.as_str()) {
                    target = Some(p.trim_start_matches('/').to_owned());
                }
            }
        }
    }

    if target.is_none() {
        for i in 0..zip.len() {
            if let Ok(entry) = zip.by_index(i) {
                if let Ok(raw_name) = entry.name() {
                    let low = raw_name.to_ascii_lowercase();
                    if low.ends_with(".png") && (low == "icon.png" || low == "logo.png" || low.ends_with("/icon.png") || low.ends_with("/logo.png")) {
                        target = Some(raw_name.into_owned());
                        break;
                    }
                }
            }
        }
    }

    let mut entry = zip.by_name(&target?).ok()?;
    if entry.size() > 512 * 1024 { return None; }
    let mut buf = Vec::with_capacity(entry.size() as usize);
    entry.read_to_end(&mut buf).ok()?;
    let decoded = image::load_from_memory(&buf).ok()?;
    drop(buf);
    let thumb = decoded.resize_exact(36, 36, image::imageops::FilterType::Triangle).to_rgba8();
    let cimg = ColorImage::from_rgba_unmultiplied([36, 36], thumb.as_raw());
    Some(ctx.load_texture(format!("jar_icon_{}", mod_id), cimg, TextureOptions::LINEAR))
}
