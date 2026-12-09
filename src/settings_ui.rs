use crate::auth::{self, Account};
use crate::MadnessLauncher;
use eframe::egui;
use std::sync::Arc;

fn settings_snapshot(app: &MadnessLauncher) -> String {
    let vol = (app.audio.state.lock().map(|s| s.volume).unwrap_or(0.45) * 100.0) as i32;
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{}|{}|{}|{}|{}|{}|{}|{:?}|{}|{}|{}|{}|{}|{}|{}",
        app.ram_gb, app.nvidia_offload, app.allow_unofficial_ports,
        app.java_path, app.proxy_url, app.ms_client_id, app.offline_input,
        app.vfx.theme_id, app.vfx.multi_palette_idx, app.vfx.weather.target,
        app.vfx.ui_skin, app.vfx.season, app.vfx.wallpaper_path,
        app.vfx.show_orbs, app.vfx.show_grid, app.vfx.show_particles,
        app.vfx.weather_sync, app.vfx.snow.active, app.vfx.snow.intensity,
        app.vfx.custom_cursor, app.vfx.cursor_style, app.vfx.sfx_enabled,
        app.vfx.sunset.enabled, app.vfx.show_hw_hud, app.vfx.hw_hud_top,
        app.vfx.auto_backup_on_launch, (app.vfx.orb_speed * 100.0) as i32, vol
    )
}

pub fn render_settings_panel(app: &mut MadnessLauncher, ui: &mut egui::Ui) {
    let flow_snap = app.auth_flow.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let ac = app.vfx.accent();

    // Снимок значений до рендера виджетов для авто-детекта изменений
    let snap_before = settings_snapshot(app);

    ui.horizontal(|ui| {
        ui.heading("Центр управления Madness Launcher");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let tabs = ["🎨 Внешний вид", "⚡️ Железо и HUD", "👤 Аккаунт и сеть", "⏰ Автоматизация"];
            for (i, title) in tabs.iter().enumerate().rev() {
                let sel = app.vfx.settings_subtab == i;
                let btn = egui::Button::new(egui::RichText::new(*title).strong().color(if sel { egui::Color32::from_rgb(12, 16, 20) } else { egui::Color32::WHITE }))
                    .fill(if sel { ac } else { egui::Color32::from_rgb(26, 32, 44) });
                if ui.add(btn).clicked() { app.vfx.settings_subtab = i; }
            }
        });
    });
    ui.add_space(8.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        match app.vfx.settings_subtab {
            0 => {
                // 1. Атмосфера, эффекты и звук (3 столбца в строку)
                egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                    ui.heading("🌌 Атмосфера, эффекты и звук");
                    ui.add_space(6.0);
                    ui.columns(3, |cols| {
                        cols[0].strong("Фон и мир");
                        cols[0].add_space(4.0);
                        crate::ios_toggle(&mut cols[0], &mut app.vfx.show_orbs, "Неоновые сферы");
                        crate::ios_toggle(&mut cols[0], &mut app.vfx.show_grid, "Карбоновая сетка");
                        crate::ios_toggle(&mut cols[0], &mut app.vfx.show_particles, "Фоновые частицы");
                        crate::ios_toggle(&mut cols[0], &mut app.vfx.sunset.enabled, "🌅 Пиксельный закат");
                        crate::ios_toggle(&mut cols[0], &mut app.vfx.weather_sync, "Погода по времени суток");

                        cols[1].strong("Интерактив и SFX");
                        cols[1].add_space(4.0);
                        crate::ios_toggle(&mut cols[1], &mut app.vfx.snow.active, "❄️ Снег на кнопках");
                        crate::ios_toggle(&mut cols[1], &mut app.vfx.sfx_enabled, "Звуки кликов (SFX)");
                        crate::ios_toggle(&mut cols[1], &mut app.vfx.custom_cursor, "Кастомный курсор");
                        if app.vfx.custom_cursor {
                            cols[1].horizontal_wrapped(|ui| {
                                for st in crate::cursor_fx::CursorStyle::ALL {
                                    if ui.selectable_label(app.vfx.cursor_style == st, st.label()).clicked() {
                                        app.vfx.cursor_style = st;
                                    }
                                }
                            });
                        }

                        cols[2].strong("Интенсивность и громкость");
                        cols[2].add_space(4.0);
                        cols[2].add(egui::Slider::new(&mut app.vfx.snow.intensity, 20..=300).text("Снежинки"));
                        cols[2].add(egui::Slider::new(&mut app.vfx.orb_speed, 0.2..=2.5).text("Скорость сфер"));
                        let mut vol = app.audio.state.lock().unwrap_or_else(|e| e.into_inner()).volume;
                        if cols[2].add(egui::Slider::new(&mut vol, 0.0..=1.0).text("Музыка")).changed() {
                            app.audio.set_volume(vol);
                        }
                    });
                });
                ui.add_space(8.0);

                // 2. Монохромные и Многоцветные темы рядом на одном уровне (2 карточки в ряд, внутри каждой 3 столбца)
                ui.columns(2, |tcols| {
                    egui::Frame::group(tcols[0].style()).corner_radius(egui::CornerRadius::same(10)).show(&mut tcols[0], |ui| {
                        crate::theme_palettes::render_mono_block(ui, &mut app.vfx);
                    });
                    egui::Frame::group(tcols[1].style()).corner_radius(egui::CornerRadius::same(10)).show(&mut tcols[1], |ui| {
                        crate::theme_palettes::render_multi_block(ui, &mut app.vfx);
                    });
                });
                ui.add_space(8.0);

                // 3. Частицы (Погодные эффекты)
                egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                    ui.heading("🌦 Частицы и погодные эффекты");
                    ui.label(egui::RichText::new("Наведите на карточку для предпросмотра физики частиц").small().weak());
                    ui.add_space(6.0);
                    app.vfx.weather.render_selector_grid(ui, ac);
                });
                ui.add_space(8.0);

                // 4. Скин интерфейса и обои
                egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                    ui.heading("🎭 Скин интерфейса и обои");
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for sk in crate::ui_skins::UiSkin::ALL {
                            if ui.selectable_label(app.vfx.ui_skin == sk, sk.label()).clicked() {
                                app.vfx.ui_skin = sk;
                                sk.apply(ui.ctx(), ac);
                                if sk == crate::ui_skins::UiSkin::Minimalism {
                                    app.vfx.show_orbs = false;
                                    app.vfx.weather.set_weather(crate::weather::WeatherType::None);
                                }
                            }
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("🖼 Обои (3D-параллакс):");
                        ui.add(egui::TextEdit::singleline(&mut app.vfx.wallpaper_path).hint_text("/путь/к/картинке.png").desired_width(240.0));
                        if !app.vfx.wallpaper_path.is_empty() && ui.small_button("✖️").clicked() { app.vfx.wallpaper_path.clear(); }
                    });
                });
                ui.add_space(8.0);

                // 5. Сезонный ивент (в самом низу)
                egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                    ui.heading("🎁 Сезонный ивент (праздники)");
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for sv in crate::seasonal::SeasonEvent::ALL {
                            if ui.selectable_label(app.vfx.season == sv, sv.label()).clicked() {
                                app.vfx.season = sv;
                                if sv.resolve() == crate::seasonal::SeasonEvent::NewYear { app.vfx.weather.set_weather(crate::weather::WeatherType::Snow); }
                                else if sv.resolve() == crate::seasonal::SeasonEvent::Halloween { app.vfx.weather.set_weather(crate::weather::WeatherType::NetherPortal); }
                            }
                        }
                    });
                });
            }
            1 => {
                egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                    ui.heading("Мониторинг железа (RAM / CPU / GPU HUD)");
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        crate::ios_toggle(ui, &mut app.vfx.show_hw_hud, "Показывать оверлей RAM / CPU / GPU");
                        ui.add_space(12.0);
                        crate::ios_toggle(ui, &mut app.vfx.hw_hud_top, "Закрепить HUD сверху справа");
                    });
                });
                ui.add_space(8.0);
                egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                    ui.heading("Память JVM, видеокарта и Java");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.add(egui::Slider::new(&mut app.ram_gb, 2..=32).text("ОЗУ (ГБ)"));
                        if ui.button("🚀 Турбо").clicked() { let inst = app.instances.get_mut(app.selected_instance); app.status = crate::qol::apply_turbo_preset(&mut app.ram_gb, inst); }
                        if ui.button("🍃 Эконом").clicked() { let inst = app.instances.get_mut(app.selected_instance); app.status = crate::qol::apply_eco_preset(&mut app.ram_gb, inst); }
                    });
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        crate::ios_toggle(ui, &mut app.nvidia_offload, "Дискретная NVIDIA (PRIME)");
                        crate::ios_toggle(ui, &mut app.allow_unofficial_ports, "Неофициальные порты");
                    });
                    ui.add_space(6.0);
                    let (j_busy, j_done) = {
                        let mut jst = app.java_installer.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(msg) = jst.status.take() { app.status = msg; }
                        (jst.busy, jst.installed_path.take())
                    };
                    if j_busy { ui.ctx().request_repaint(); }
                    if let Some(jp) = j_done { app.java_path = jp; }
                    ui.horizontal(|ui| {
                        ui.label("Java:");
                        ui.add(egui::TextEdit::singleline(&mut app.java_path).hint_text("авто (Temurin 21 / 17)").desired_width(220.0));
                        if ui.add_enabled(!j_busy, egui::Button::new("Java 21").small()).clicked() { crate::java_installer::spawn_install_temurin(Arc::clone(&app.java_installer), 21, app.proxy_url.clone()); }
                        if ui.add_enabled(!j_busy, egui::Button::new("Java 17").small()).clicked() { crate::java_installer::spawn_install_temurin(Arc::clone(&app.java_installer), 17, app.proxy_url.clone()); }
                    });
                });
            }
            2 => {
                ui.columns(2, |cols| {
                    egui::Frame::group(cols[0].style()).corner_radius(egui::CornerRadius::same(10)).show(&mut cols[0], |ui| {
                        ui.heading("Лицензия");
                        if app.account.is_microsoft { ui.colored_label(ac, format!("Активен: {}", app.account.username)); }
                        else if let Some(saved_ms) = Account::load_saved_ms() {
                            if ui.button(format!("Активировать {}", saved_ms.username)).clicked() { app.account = saved_ms; app.account.save(); }
                        }
                        if !flow_snap.active {
                            if ui.button("🔑 Войти через код Microsoft").clicked() { { let mut st = app.auth_flow.lock().unwrap_or_else(|e| e.into_inner()); st.active = true; st.user_code.clear(); st.status = "Запрос кода...".to_owned(); } auth::start_microsoft_login(app.ms_client_id.clone(), app.proxy_url.clone(), Arc::clone(&app.auth_flow)); }
                        } else {
                            ui.ctx().request_repaint(); ui.horizontal(|ui| { ui.spinner(); ui.label(&flow_snap.status); });
                            if !flow_snap.user_code.is_empty() {
                                let url = format!("{}://{}/{}", "https", ["www", "microsoft", "com"].join("."), "link");
                                ui.horizontal(|ui| { ui.label("Код:"); ui.label(egui::RichText::new(&flow_snap.user_code).monospace().size(17.0).strong().color(ac)); if ui.button("📋 Копировать").clicked() { ui.ctx().copy_text(flow_snap.user_code.clone()); } });
                                ui.horizontal(|ui| { if ui.add(egui::Button::new("🌐 Открыть сайт").fill(ac)).clicked() { ui.ctx().copy_text(flow_snap.user_code.clone()); let _ = open::that(&url); } if ui.small_button("Отмена").clicked() { if let Ok(mut s) = app.auth_flow.lock() { s.active = false; } } });
                            } else if ui.small_button("Отмена").clicked() { if let Ok(mut s) = app.auth_flow.lock() { s.active = false; } }
                        }
                    });
                    egui::Frame::group(cols[1].style()).corner_radius(egui::CornerRadius::same(10)).show(&mut cols[1], |ui| {
                        ui.heading("Оффлайн-профиль");
                        ui.horizontal(|ui| { ui.label("Ник:"); ui.add(egui::TextEdit::singleline(&mut app.offline_input).desired_width(150.0)); });
                        if ui.button("Применить оффлайн-ник").clicked() { app.account = Account::offline(&app.offline_input); app.account.save(); app.status = format!("Активирован профиль {}", app.account.username); }
                    });
                });
                ui.add_space(8.0);
                egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                    ui.heading("Сеть, прокси и кэш");
                    ui.horizontal(|ui| {
                        ui.label("Прокси:");
                        ui.add(egui::TextEdit::singleline(&mut app.proxy_url).hint_text("socks5h://127.0.0.1:10808").desired_width(220.0));
                        if ui.button("Папка данных").clicked() { let _ = open::that(crate::api::base_dir()); }
                        if ui.button("Очистить кэш").clicked() { let cdir = crate::api::base_dir().join("cache"); let _ = std::fs::remove_dir_all(&cdir); let _ = std::fs::create_dir_all(&cdir); app.status = "Кэш очищен.".to_owned(); }
                    });
                });
            }
            _ => {
                egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading("⏰ Планировщик запуска и фон");
                        if app.scheduler.enabled { ui.colored_label(ac, format!("• Запуск через {}", app.scheduler.countdown_text())); }
                    });
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        crate::ios_toggle(ui, &mut app.scheduler.enabled, "Автозапуск по расписанию");
                        ui.label("Час:"); ui.add(egui::DragValue::new(&mut app.scheduler.target_hour).range(0..=23));
                        ui.label("Мин:"); ui.add(egui::DragValue::new(&mut app.scheduler.target_min).range(0..=59));
                        let mut bg_music = app.audio.state.lock().unwrap_or_else(|e| e.into_inner()).play_in_game_bg;
                        if crate::ios_toggle(ui, &mut bg_music, "🎵 Музыка в фоне при запуске игры").changed() {
                            app.audio.state.lock().unwrap_or_else(|e| e.into_inner()).play_in_game_bg = bg_music;
                        }
                    });
                });
                ui.add_space(8.0);
                egui::Frame::group(ui.style()).corner_radius(egui::CornerRadius::same(10)).show(ui, |ui| {
                    ui.heading("💾 Умные бэкапы сборки (последние 3 снимка)");
                    ui.add_space(6.0);
                    crate::ios_toggle(ui, &mut app.vfx.auto_backup_on_launch, "Авто-бэкап mods + config перед запуском");
                    if let Some(inst) = app.active_instance() {
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Создать снимок сейчас").clicked() {
                                app.status = match crate::backup::create_snapshot(&inst.dir(), "manual") { Ok(id) => format!("Создан снимок: {}", id), Err(e) => format!("Ошибка: {}", e) };
                            }
                            for s in crate::backup::list_snapshots(&inst.dir()) {
                                if ui.small_button(format!("↩️ Откатить: {}", s.label)).clicked() {
                                    app.status = match crate::backup::restore_snapshot(&inst.dir(), &s.path) { Ok(_) => format!("Восстановлено из {}", s.id), Err(e) => format!("Ошибка: {}", e) };
                                }
                            }
                        });
                    }
                });
            }
        }
        ui.add_space(48.0);
    });

    let snap_after = settings_snapshot(app);
    if snap_after != snap_before { app.vfx.settings_dirty = true; }

    if app.vfx.settings_dirty {
        egui::Area::new(egui::Id::unique("floating_save_settings_btn"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-18.0, -42.0))
            .show(ui.ctx(), |ui| {
                let btn = egui::Button::new(egui::RichText::new("💾 Сохранить настройки").size(14.0).strong().color(egui::Color32::from_rgb(12, 16, 20)))
                    .min_size(egui::vec2(205.0, 36.0)).corner_radius(egui::CornerRadius::same(10)).fill(ac).stroke(egui::Stroke::new(1.5, egui::Color32::WHITE));
                if ui.add(btn).clicked() {
                    app.status = match app.save_all_settings() { Ok(_) => { app.vfx.settings_dirty = false; "Настройки сохранены.".to_owned() } Err(e) => format!("Ошибка: {}", e) };
                }
            });
    }
}
