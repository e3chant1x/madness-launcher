use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

/// Патчит UTF-8 константы внутри .class файлов (JVM Constant Pool tag = 1) с сохранением точной длины байтов
pub fn patch_class_constants(class_bytes: &mut [u8], rules: &[(&str, &str)]) -> usize {
    if class_bytes.len() < 10 || &class_bytes[0..4] != b"\xCA\xFE\xBA\xBE" { return 0; }
    let cp_count = u16::from_be_bytes([class_bytes[8], class_bytes[9]]) as usize;
    let (mut pos, mut idx, mut patched) = (10usize, 1usize, 0usize);

    while idx < cp_count && pos < class_bytes.len() {
        let tag = class_bytes[pos];
        pos += 1;
        match tag {
            1 => { // CONSTANT_Utf8
                if pos + 2 > class_bytes.len() { break; }
                let len = u16::from_be_bytes([class_bytes[pos], class_bytes[pos + 1]]) as usize;
                pos += 2;
                if pos + len > class_bytes.len() { break; }
                if let Ok(s) = std::str::from_utf8(&class_bytes[pos..pos + len]) {
                    for (from, to) in rules {
                        if s == *from || s.starts_with(from) {
                            let mut bytes = s.replace(from, to).into_bytes();
                            bytes.resize(len, b' ');
                            class_bytes[pos..pos + len].copy_from_slice(&bytes);
                            patched += 1;
                            break;
                        }
                    }
                }
                pos += len;
            }
            7 | 8 | 16 | 19 | 20 => pos += 2,
            3 | 4 | 9 | 10 | 11 | 12 | 17 | 18 => pos += 4,
            5 | 6 => { pos += 8; idx += 1; }
            15 => pos += 3,
            _ => break,
        }
        idx += 1;
    }
    patched
}


pub fn patch_jar_file(jar_path: &Path) -> Result<usize, String> {
    let raw = fs::read(jar_path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(Cursor::new(raw)).map_err(|e| e.to_string())?;
    let out_buf = Vec::new();
    let mut writer = ZipWriter::new(Cursor::new(out_buf));
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    // ВРЕМЕННО: патчим ТОЛЬКО authlib. Потом поменяй на false.
    const DEBUG_AUTHLIB_ONLY: bool = true;

    let rules = [
        ("https://mojang.com",           "https://127.0.0.1:0/noauth"),
        ("https://minecraftservices.com","https://127.0.0.1:0/noauth"),
        ("sentry.io",                    "localhost"),
    ];
    let mut total_patches = 0usize;

    fn is_allowed(name: &str) -> bool {
        if DEBUG_AUTHLIB_ONLY { return name.contains("authlib"); }
        const BLOCKED: &[&str] = &["Chunk","Level","Server","Network","Protocol","Packet","PlayerList","Spawn"];
        if BLOCKED.iter().any(|b| name.contains(b)) { return false; }
        const HARD: &[&str] = &["ClientboundGameEventPacket","ServerGamePacketListenerImpl"];
        !HARD.iter().any(|b| name.contains(b))
    }

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().map_err(|e| e.to_string())?.into_owned();
        if name.ends_with('/') { continue; }
        let mut data = Vec::new();
        entry.read_to_end(&mut data).map_err(|e| e.to_string())?;
        if name.ends_with(".class") && is_allowed(&name) {
            total_patches += patch_class_constants(&mut data, &rules);
        }
        writer.start_file(&name, opts).map_err(|e| e.to_string())?;
        writer.write_all(&data).map_err(|e| e.to_string())?;
    }
    let finished = writer.finish().map_err(|e| e.to_string())?.into_inner();
    let backup = jar_path.with_extension("jar.bak");
    if !backup.exists() { let _ = fs::copy(jar_path, &backup); }
    File::create(jar_path).map_err(|e| e.to_string())?.write_all(&finished).map_err(|e| e.to_string())?;
    Ok(total_patches)
}
