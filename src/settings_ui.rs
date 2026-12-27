use crate::auth::{self, Account};
use crate::ui_style::{self, BTN_RADIUS, ITEM_GAP, ROW_HEIGHT, SECTION_GAP};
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
    let snap_before = settings_snapshot(app);

    ui.horizontal(|ui| {
        ui.heading("Центр управления Madness Launcher");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let tabs = ["🎨 Внешний вид", "⚡ Железо и HUD", "👤 Аккаунт и сеть", "⏰ Автоматизация"];
            for (i, title) in tabs.iter().enumerate().rev() {
                if ui_style::subtab_btn(ui, title, app.vfx.settings_subtab == i, ac).clicked() {
                    app.vfx.settings_subtab = i;
                }
            }
        });
    });
    ui.add_space(SECTION_GAP);

    egui::ScrollArea::vertical().show(ui, |ui| {
        match app.vfx.settings_subtab {
            0 => {
                ui.columns(2, |cols| {
                    ui_style::card(&mut cols[0], ac, |ui| {
                        ui_style::card_header(ui, "🌌 Фон и атмосфера");
                        ui_style::toggle_row(ui, &mut app.vfx.show_orbs, "Неоновые сферы", None);
                        ui.add_space(ITEM_GAP);
                        ui_style::toggle_row(ui, &mut app.vfx.show_grid, "Карбоновая сетка", None);
                        ui.add_space(ITEM_GAP);
                        ui_style::toggle_row(ui, &mut app.vfx.show_particles, "Фоновые частицы", None);
                        ui.add_space(ITEM_GAP);
                        ui_style::toggle_row(ui, &mut app.vfx.sunset.enabled, "🌅 Пиксельный закат", None);
                        ui.add_space(ITEM_GAP);
                        ui_style::toggle_row(ui, &mut app.vfx.weather_sync, "Погода по времени суток", None);
                    });
                    ui_style::card(&mut cols[1], ac, |ui| {
                        ui_style::card_header(ui, "✨ Интерактив и звук");
                        ui_style::toggle_row(ui, &mut app.vfx.snow.active, "❄ Снег на кнопках", None);
                        ui.add_space(ITEM_GAP);
                        ui_style::toggle_row(ui, &mut app.vfx.sfx_enabled, "Звуки кликов (SFX)", None);
                        ui.add_space(ITEM_GAP);
                        ui_style::toggle_row(ui, &mut app.vfx.custom_cursor, "Кастомный курсор", None);
                        if app.vfx.custom_cursor {
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for st in crate::cursor_fx::CursorStyle::ALL {
                                    if ui.selectable_label(app.vfx.cursor_style == st, st.label()).clicked() {
                                        app.vfx.cursor_style = st;
                                    }
                                }
                            });
                        }
                        ui.add_space(ITEM_GAP);
                        ui_style::control_row(ui, "Плотность снежинок", None, |ui, w| {
                            ui_style::accent_slider_usize(ui, &mut app.vfx.snow.intensity, 20..=300, w, ac, "");
                        });
                        ui.add_space(ITEM_GAP);
                        ui_style::control_row(ui, "Скорость сфер", None, |ui, w| {
                            ui_style::accent_slider_f32(ui, &mut app.vfx.orb_speed, 0.2..=2.5, w, ac, "{}x");
                        });
                        ui.add_space(ITEM_GAP);
                        let mut vol = app.audio.state.lock().unwrap_or_else(|e| e.into_inner()).volume;
                        ui_style::control_row(ui, "Громкость музыки", None, |ui, w| {
                            if ui_style::accent_slider_f32(ui, &mut vol, 0.0..=1.0, w, ac, "{}") {
                                app.audio.set_volume(vol);
                            }
                        });
                    });
                });
                ui.add_space(SECTION_GAP);
                ui.columns(2, |tcols| {
                    ui_style::card(&mut tcols[0], ac, |ui| { crate::theme_palettes::render_mono_block(ui, &mut app.vfx); });
                    ui_style::card(&mut tcols[1], ac, |ui| { crate::theme_palettes::render_multi_block(ui, &mut app.vfx); });
                });
                ui.add_space(SECTION_GAP);
                ui_style::card(ui, ac, |ui| {
                    ui_style::card_header(ui, "🌦 Частицы и погодные эффекты");
                    ui.label(egui::RichText::new("Наведите на карточку для предпросмотра физики частиц").small().weak());
                    ui.add_space(ITEM_GAP);
                    app.vfx.weather.render_selector_grid(ui, ac);
                });
                ui.add_space(SECTION_GAP);
                ui.columns(2, |cols| {
                    ui_style::card(&mut cols[0], ac, |ui| {
                        ui_style::card_header(ui, "🎭 Скин интерфейса и обои");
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
                        ui.add_space(ITEM_GAP);
                        ui_style::control_row(ui, "Обои (3D-параллакс)", None, |ui, w| {
                            if !app.vfx.wallpaper_path.is_empty() && ui.small_button("✖").clicked() { app.vfx.wallpaper_path.clear(); }
                            ui.add_sized([w, 26.0], egui::TextEdit::singleline(&mut app.vfx.wallpaper_path).hint_text("/путь/к/картинке.png"));
                        });
                    });
                    ui_style::card(&mut cols[1], ac, |ui| {
                        ui_style::card_header(ui, "🎁 Сезонный ивент (праздники)");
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
                });
            }
            1 => {
                ui_style::card(ui, ac, |ui| {
                    ui_style::card_header(ui, "📊 Мониторинг железа (RAM / CPU / GPU HUD)");
                    ui_style::toggle_row(ui, &mut app.vfx.show_hw_hud, "Показывать оверлей RAM / CPU / GPU", None);
                    ui.add_space(ITEM_GAP);
                    ui_style::toggle_row(ui, &mut app.vfx.hw_hud_top, "Закрепить HUD сверху справа", None);
                });
                ui.add_space(SECTION_GAP);
                ui_style::card(ui, ac, |ui| {
                    ui_style::card_header(ui, "⚙ Память JVM, видеокарта и Java");
                    ui_style::control_row(ui, "Выделенная память (ОЗУ, ГБ)", None, |ui, w| {
                        if ui.button("🍃 Эконом").clicked() {
                            let inst = app.instances.get_mut(app.selected_instance);
                            app.status = crate::qol::apply_eco_preset(&mut app.ram_gb, inst);
                        }
                        if ui.button("🚀 Турбо").clicked() {
                            let inst = app.instances.get_mut(app.selected_instance);
                            app.status = crate::qol::apply_turbo_preset(&mut app.ram_gb, inst);
                        }
                        ui_style::accent_slider_u32(ui, &mut app.ram_gb, 2..=32, w, ac, " ГБ");
                    });
                    ui.add_space(ITEM_GAP);
                    ui_style::toggle_row(ui, &mut app.nvidia_offload, "Дискретная видеокарта NVIDIA (PRIME)", None);
                    ui.add_space(ITEM_GAP);
                    ui_style::toggle_row(ui, &mut app.allow_unofficial_ports, "Разрешить неофициальные порты", None);
                    ui.add_space(ITEM_GAP);
                    let (j_busy, j_done) = {
                        let mut jst = app.java_installer.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(msg) = jst.status.take() { app.status = msg; }
                        (jst.busy, jst.installed_path.take())
                    };
                    if j_busy { ui.ctx().request_repaint(); }
                    if let Some(jp) = j_done { app.java_path = jp; }
                    ui_style::control_row(ui, "Исполняемый файл Java", None, |ui, w| {
                        if ui.add_enabled(!j_busy, egui::Button::new("Java 17").min_size(egui::vec2(64.0, 26.0))).clicked() {
                            crate::java_installer::spawn_install_temurin(Arc::clone(&app.java_installer), 17, app.proxy_url.clone());
                        }
                        if ui.add_enabled(!j_busy, egui::Button::new("Java 21").min_size(egui::vec2(64.0, 26.0))).clicked() {
                            crate::java_installer::spawn_install_temurin(Arc::clone(&app.java_installer), 21, app.proxy_url.clone());
                        }
                        ui.add_sized([w + 50.0, 26.0], egui::TextEdit::singleline(&mut app.java_path).hint_text("авто (Temurin 21 / 17)"));
                    });
                });
            }
            2 => {
                ui.columns(2, |cols| {
                    ui_style::card(&mut cols[0], ac, |ui| {
                        ui_style::card_header(ui, "🛡 Лицензия Microsoft");
                        if app.account.is_microsoft {
                            ui.colored_label(ac, egui::RichText::new(format!("Активен: {}", app.account.username)).strong());
                            ui.add_space(ITEM_GAP);
                        } else if let Some(saved_ms) = Account::load_saved_ms() {
                            if ui.add(egui::Button::new(format!("Активировать {}", saved_ms.username)).min_size(egui::vec2(0.0, ROW_HEIGHT))).clicked() {
                                app.account = saved_ms;
                                app.account.save();
                            }
                            ui.add_space(ITEM_GAP);
                        }
                        if !flow_snap.active {
                            if ui_style::accent_btn(ui, "🔑 Войти через код Microsoft", ac).clicked() {
                                let mut st = app.auth_flow.lock().unwrap_or_else(|e| e.into_inner());
                                st.active = true; st.user_code.clear(); st.status = "Запрос кода...".to_owned();
                                auth::start_microsoft_login(app.ms_client_id.clone(), app.proxy_url.clone(), Arc::clone(&app.auth_flow));
                            }
                        } else {
                            ui.ctx().request_repaint();
                            ui.horizontal(|ui| { ui.spinner(); ui.label(&flow_snap.status); });
                            if !flow_snap.user_code.is_empty() {
                                let url = format!("{}://{}/{}", "https", ["www", "microsoft", "com"].join("."), "link");
                                ui.horizontal(|ui| {
                                    ui.label("Код:");
                                    ui.label(egui::RichText::new(&flow_snap.user_code).monospace().size(17.0).strong().color(ac));
                                    if ui.button("📋 Копировать").clicked() { ui.ctx().copy_text(flow_snap.user_code.clone()); }
                                });
                                ui.horizontal(|ui| {
                                    if ui_style::accent_btn(ui, "🌐 Открыть сайт", ac).clicked() {
                                        ui.ctx().copy_text(flow_snap.user_code.clone());
                                        let _ = open::that(&url);
                                    }
                                    if ui.button("Отмена").clicked() { if let Ok(mut s) = app.auth_flow.lock() { s.active = false; } }
                                });
                            } else if ui.button("Отмена").clicked() { if let Ok(mut s) = app.auth_flow.lock() { s.active = false; } }
                        }
                    });
                    ui_style::card(&mut cols[1], ac, |ui| {
                        ui_style::card_header(ui, "👤 Оффлайн-профиль");
                        ui_style::control_row(ui, "Игровой никнейм", None, |ui, w| {
                            ui.add_sized([w, 28.0], egui::TextEdit::singleline(&mut app.offline_input));
                        });
                        ui.add_space(ITEM_GAP);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::new("Применить оффлайн-ник").min_size(egui::vec2(170.0, ROW_HEIGHT))).clicked() {
                                app.account = Account::offline(&app.offline_input);
                                app.account.save();
                                app.status = format!("Активирован профиль {}", app.account.username);
                            }
                        });
                    });
                });
                ui.add_space(SECTION_GAP);
                ui_style::card(ui, ac, |ui| {
                    ui_style::card_header(ui, "🌐 Сеть, прокси и кэш");
                    ui_style::control_row(ui, "Прокси-сервер", None, |ui, w| {
                        ui.add_sized([w + 60.0, 28.0], egui::TextEdit::singleline(&mut app.proxy_url).hint_text("socks5h://127.0.0.1:10808"));
                    });
                    ui.add_space(ITEM_GAP);
                    ui_style::control_row(ui, "Локальные файлы лаунчера", None, |ui, _| {
                        if ui.add(egui::Button::new("🗑 Очистить кэш").min_size(egui::vec2(130.0, ROW_HEIGHT))).clicked() {
                            let cdir = crate::api::base_dir().join("cache");
                            let _ = std::fs::remove_dir_all(&cdir);
                            let _ = std::fs::create_dir_all(&cdir);
                            app.status = "Кэш очищен.".to_owned();
                        }
                        if ui.add(egui::Button::new("📂 Папка данных").min_size(egui::vec2(130.0, ROW_HEIGHT))).clicked() {
                            let _ = open::that(crate::api::base_dir());
                        }
                    });
                });
            }
            _ => {
                ui_style::card(ui, ac, |ui| {
                    ui.horizontal(|ui| {
                        ui_style::card_header(ui, "⏰ Планировщик запуска и фон");
                        if app.scheduler.enabled {
                            ui.colored_label(ac, egui::RichText::new(format!("• Запуск через {}", app.scheduler.countdown_text())).strong());
                        }
                    });
                    ui_style::toggle_row(ui, &mut app.scheduler.enabled, "Автозапуск по расписанию", None);
                    ui.add_space(ITEM_GAP);
                    ui_style::control_row(ui, "Время автозапуска (ЧЧ : ММ)", None, |ui, _| {
                        ui_style::accent_stepper(ui, &mut app.scheduler.target_min, 0..=59, "Мин", ac);
                        ui_style::accent_stepper(ui, &mut app.scheduler.target_hour, 0..=23, "Час", ac);
                    });
                    ui.add_space(ITEM_GAP);
                    let mut bg_music = app.audio.state.lock().unwrap_or_else(|e| e.into_inner()).play_in_game_bg;
                    ui_style::toggle_row(ui, &mut bg_music, "🎵 Музыка в фоне при запуске игры", None);
                    app.audio.state.lock().unwrap_or_else(|e| e.into_inner()).play_in_game_bg = bg_music;
                });
                ui.add_space(SECTION_GAP);
                ui_style::card(ui, ac, |ui| {
                    ui_style::card_header(ui, "💾 Умные бэкапы сборки (последние 3 снимка)");
                    ui_style::toggle_row(ui, &mut app.vfx.auto_backup_on_launch, "Авто-бэкап mods + config перед запуском", None);
                    if let Some(inst) = app.active_instance() {
                        ui.add_space(ITEM_GAP);
                        ui.horizontal_wrapped(|ui| {
                            if ui_style::accent_btn(ui, "📸 Создать снимок сейчас", ac).clicked() {
                                app.status = match crate::backup::create_snapshot(&inst.dir(), "manual") {
                                    Ok(id) => format!("Создан снимок: {}", id),
                                    Err(e) => format!("Ошибка: {}", e),
                                };
                            }
                            for s in crate::backup::list_snapshots(&inst.dir()) {
                                if ui.add(egui::Button::new(format!("↩ Откатить: {}", s.label)).min_size(egui::vec2(0.0, 32.0))).clicked() {
                                    app.status = match crate::backup::restore_snapshot(&inst.dir(), &s.path) {
                                        Ok(_) => format!("Восстановлено из {}", s.id),
                                        Err(e) => format!("Ошибка: {}", e),
                                    };
                                }
                            }
                        });
                    }
                });
            }
        }
        ui.add_space(54.0);
    });

    if settings_snapshot(app) != snap_before { app.vfx.settings_dirty = true; }
    if app.vfx.settings_dirty {
        egui::Area::new(egui::Id::unique("floating_save_settings_btn"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-18.0, -42.0))
            .show(ui.ctx(), |ui| {
                let btn = egui::Button::new(egui::RichText::new("💾 Сохранить настройки").size(14.0).strong().color(egui::Color32::from_rgb(12, 16, 20)))
                    .min_size(egui::vec2(205.0, 36.0)).corner_radius(egui::CornerRadius::same(BTN_RADIUS)).fill(ac).stroke(egui::Stroke::new(1.5, egui::Color32::WHITE));
                if ui.add(btn).clicked() {
                    app.status = match app.save_all_settings() {
                        Ok(_) => { app.vfx.settings_dirty = false; "Настройки сохранены.".to_owned() }
                        Err(e) => format!("Ошибка: {}", e),
                    };
                }
            });
    }
}
