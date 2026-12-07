use std::fs;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FixAction {
    IncreaseRam,
    SearchMissingMod(String),
    OpenInstanceMods,
    ResetJavaAuto,
    ToggleNvidiaOffload,
}

#[derive(Clone, Debug)]
pub struct CrashDiagnosis {
    pub source_label: String,
    pub title: String,
    pub explanation: String,
    pub suspect: Option<String>,
    pub fix_label: Option<String>,
    pub fix_action: Option<FixAction>,
}

pub fn analyze_latest(instance_dir: Option<&Path>, live_lines: &[String]) -> Option<CrashDiagnosis> {
    if let Some(dir) = instance_dir {
        if let Ok(entries) = fs::read_dir(dir.join("crash-reports")) {
            let mut newest: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
            for e in entries.flatten() {
                if let Ok(m) = e.metadata() {
                    if let Ok(t) = m.modified() {
                        if newest.as_ref().map(|(nt, _)| t > *nt).unwrap_or(true) {
                            newest = Some((t, e.path()));
                        }
                    }
                }
            }
            if let Some((_, p)) = newest {
                if let Ok(txt) = fs::read_to_string(&p) {
                    let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("crash-report.txt");
                    return Some(analyze_text(&txt, &format!("Отчёт: {}", name)));
                }
            }
        }
    }
    if !live_lines.is_empty() {
        let start = live_lines.len().saturating_sub(500);
        let joined = live_lines[start..].join("\n");
        let low = joined.to_ascii_lowercase();
        if ["exception", "error", "crash", "mixin", "outofmemory", "вышла с кодом"].iter().any(|k| low.contains(k)) {
            return Some(analyze_text(&joined, "Живой лог текущей сессии"));
        }
    }
    None
}

pub fn analyze_text(text: &str, source_label: &str) -> CrashDiagnosis {
    let low = text.to_ascii_lowercase();
    if low.contains("outofmemoryerror") || low.contains("gc overhead limit exceeded") || low.contains("java heap space") {
        return CrashDiagnosis {
            source_label: source_label.to_owned(),
            title: "Не хватило оперативной памяти (OutOfMemoryError)".to_owned(),
            explanation: "Игре или модам не хватило выделенного объёма ОЗУ. Увеличьте лимит памяти на 2 ГБ.".to_owned(),
            suspect: None,
            fix_label: Some("Увеличить ОЗУ на +2 ГБ".to_owned()),
            fix_action: Some(FixAction::IncreaseRam),
        };
    }
    if low.contains("unsupportedclassversionerror") || low.contains("compiled by a more recent version") {
        return CrashDiagnosis {
            source_label: source_label.to_owned(),
            title: "Несовместимая версия Java".to_owned(),
            explanation: "Выбрана неподходящая версия Java. Сбросьте путь Java на автовыбор (Java 21 / Java 27).".to_owned(),
            suspect: None,
            fix_label: Some("Сбросить путь Java на Авто".to_owned()),
            fix_action: Some(FixAction::ResetJavaAuto),
        };
    }
    if low.contains("modresolutionexception") || low.contains("could not find required mod") || low.contains("requires version") {
        let missing = extract_quoted(text);
        let lbl = missing.as_ref().map(|m| format!("Найти «{}» в модах", m)).unwrap_or_else(|| "Открыть каталог модов".to_owned());
        return CrashDiagnosis {
            source_label: source_label.to_owned(),
            title: "Не хватает обязательной библиотеки для мода".to_owned(),
            explanation: "Одному из модов не хватает вспомогательной библиотеки (например, Fabric API, Cloth Config или GeckoLib).".to_owned(),
            suspect: missing.clone(),
            fix_label: Some(lbl),
            fix_action: Some(FixAction::SearchMissingMod(missing.unwrap_or_default())),
        };
    }
    if low.contains("mixin apply failed") || low.contains("mixintransformererror") || low.contains("injectionerror") {
        let suspect = extract_mixin(text);
        return CrashDiagnosis {
            source_label: source_label.to_owned(),
            title: "Конфликт модов (Ошибка Mixin)".to_owned(),
            explanation: "Произошёл конфликт патчей модов (Mixin). Попробуйте отключить или обновить подозреваемый мод.".to_owned(),
            suspect,
            fix_label: Some("Открыть моды сборки".to_owned()),
            fix_action: Some(FixAction::OpenInstanceMods),
        };
    }
    if low.contains("nosuchmethoderror") || low.contains("nosuchfielderror") || low.contains("classnotfoundexception") {
        return CrashDiagnosis {
            source_label: source_label.to_owned(),
            title: "Несовместимая версия мода".to_owned(),
            explanation: "Установленный мод собран под другую версию Minecraft или библиотеки. Обновите или отключите его.".to_owned(),
            suspect: text.lines().find(|l| l.trim().starts_with("at ")).map(|s| s.trim().chars().take(70).collect()),
            fix_label: Some("Открыть моды сборки".to_owned()),
            fix_action: Some(FixAction::OpenInstanceMods),
        };
    }
    if low.contains("glfw error") || low.contains("glxbadfbconfig") || low.contains("pixel format not accelerated") {
        return CrashDiagnosis {
            source_label: source_label.to_owned(),
            title: "Ошибка видеодрайвера / OpenGL".to_owned(),
            explanation: "Не удалось инициализировать OpenGL. Попробуйте переключить режим NVIDIA PRIME в Настройках.".to_owned(),
            suspect: None,
            fix_label: Some("Переключить NVIDIA PRIME".to_owned()),
            fix_action: Some(FixAction::ToggleNvidiaOffload),
        };
    }
    CrashDiagnosis {
        source_label: source_label.to_owned(),
        title: "Обнаружен сбой выполнения".to_owned(),
        explanation: "Проверьте строку исключения ниже или отправьте лог разработчику.".to_owned(),
        suspect: text.lines().find(|l| l.contains("Exception:") || l.starts_with("Caused by:")).map(|s| s.trim().chars().take(120).collect()),
        fix_label: Some("Открыть моды сборки".to_owned()),
        fix_action: Some(FixAction::OpenInstanceMods),
    }
}

fn extract_mixin(text: &str) -> Option<String> {
    for line in text.lines() {
        if let Some(idx) = line.to_ascii_lowercase().find(".mixins.json") {
            let m = line[..idx].rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-').next().unwrap_or("");
            if !m.is_empty() && m != "mixins" { return Some(m.to_owned()); }
        }
    }
    None
}

fn extract_quoted(text: &str) -> Option<String> {
    for line in text.lines() {
        let low = line.to_ascii_lowercase();
        if low.contains("requires") || low.contains("could not find required mod") {
            for q in ['\'', '"'] {
                let mut it = line.split(q);
                let _ = it.next();
                if let Some(val) = it.next() {
                    let v = val.trim();
                    if v.len() >= 2 && v.len() <= 40 && v != "minecraft" && v != "java" && v != "fabricloader" {
                        return Some(v.to_owned());
                    }
                }
            }
        }
    }
    None
}
