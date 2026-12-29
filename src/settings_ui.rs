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
                        ui_style::toggle_row(ui, &mut app.vfx.sunset.enabled, "🌅 Пиксельный закат", None);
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
                    ui_style::card_header(ui, "Скин интерфейса и обои");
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
                    ui.add_space(ITEM_GAP);
                    ui_style::control_row(ui, "Сезонный ивент", None, |ui, _| {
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
                        ui_style::card_header(ui, "Мульти-профили (оффлайн-аккаунты)");
                        if app.profile_store.profiles.is_empty() {
                            ui.label(egui::RichText::new("Сохранённых оффлайн-профилей пока нет").small().weak());
                        }
                        let mut del_id: Option<String> = None;
                        let prof_list = app.profile_store.profiles.clone();
                        for pr in &prof_list {
                            let is_act = app.active_profile_id.as_deref() == Some(pr.id.as_str());
                            ui_style::sub_card_themed(ui, ac, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(&pr.nick).strong().color(if is_act { ac } else { egui::Color32::WHITE }));
                                    if let Some(ref srv) = pr.favorite_server { ui_style::badge(ui, srv, ac); }
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui_style::danger_icon_btn(ui, 26.0).on_hover_text("Удалить профиль").clicked() { del_id = Some(pr.id.clone()); }
                                        if ui_style::glass_btn(ui, "Ред.", ac, 46.0).clicked() {
                                            app.prof_edit_id = Some(pr.id.clone());
                                            app.prof_nick_in = pr.nick.clone();
                                            app.prof_pass_in.clear();
                                            app.prof_srv_in = pr.favorite_server.clone().unwrap_or_default();
                                            app.prof_note_in = pr.note.clone();
                                        }
                                        if !pr.password_enc.is_empty() && ui_style::glass_btn(ui, "Пароль", ac, 62.0).on_hover_text("Скопировать пароль в буфер").clicked() {
                                            ui.ctx().copy_text(crate::profiles::decode_secret(&pr.password_enc));
                                            app.status = format!("Пароль профиля {} скопирован в буфер", pr.nick);
                                        }
                                        let sel_lbl = if is_act { "Активен" } else { "Выбрать" };
                                        if ui_style::pill_btn(ui, sel_lbl, ac, is_act).clicked() {
                                            app.active_profile_id = Some(pr.id.clone());
                                            app.account = crate::auth::Account::offline(&pr.nick);
                                            app.account.save();
                                            app.vfx.settings_dirty = true;
                                            app.status = format!("Выбран профиль: {}", pr.nick);
                                        }
                                    });
                                });
                                if !pr.note.is_empty() || !pr.created_at.is_empty() {
                                    ui.label(egui::RichText::new(format!("{} • {}", pr.created_at, pr.note)).small().weak());
                                }
                            });
                            ui.add_space(4.0);
                        }
                        if let Some(did) = del_id {
                            app.profile_store.remove(&did);
                            let _ = app.profile_store.save();
                            if app.active_profile_id.as_deref() == Some(did.as_str()) { app.active_profile_id = None; app.vfx.settings_dirty = true; }
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add_sized([115.0, 26.0], egui::TextEdit::singleline(&mut app.prof_nick_in).hint_text("Ник"));
                            ui.add_sized([115.0, 26.0], egui::TextEdit::singleline(&mut app.prof_pass_in).password(true).hint_text("Пароль"));
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add_sized([115.0, 26.0], egui::TextEdit::singleline(&mut app.prof_srv_in).hint_text("Сервер (опц.)"));
                            ui.add_sized([115.0, 26.0], egui::TextEdit::singleline(&mut app.prof_note_in).hint_text("Заметка"));
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let btn_txt = if app.prof_edit_id.is_some() { "Сохранить профиль" } else { "+ Добавить профиль" };
                            if ui_style::accent_pill_btn(ui, btn_txt, ac, egui::vec2(150.0, 28.0)).clicked() && !app.prof_nick_in.trim().is_empty() {
                                let new_id = app.profile_store.add_or_update(app.prof_edit_id.as_deref(), &app.prof_nick_in, &app.prof_pass_in, &app.prof_srv_in, &app.prof_note_in);
                                let _ = app.profile_store.save();
                                if app.active_profile_id.is_none() { app.active_profile_id = Some(new_id); app.vfx.settings_dirty = true; }
                                app.prof_edit_id = None; app.prof_nick_in.clear(); app.prof_pass_in.clear(); app.prof_srv_in.clear(); app.prof_note_in.clear();
                            }
                            if app.prof_edit_id.is_some() && ui.button("Отмена").clicked() {
                                app.prof_edit_id = None; app.prof_nick_in.clear(); app.prof_pass_in.clear(); app.prof_srv_in.clear(); app.prof_note_in.clear();
                            }
                        });
                    });
                });
                ui.add_space(SECTION_GAP);
                ui.columns(2, |cols| {
                    ui_style::card(&mut cols[0], ac, |ui| {
                        ui_style::card_header(ui, "Внешний AFK-таймер (без мода)");
                        ui_style::toggle_row(ui, &mut app.afk_cfg.enabled, "Включить AFK-таймер при запуске игры", None);
                        ui.add_space(ITEM_GAP);
                        ui_style::control_row(ui, "Интервал (сек)", None, |ui, _| {
                            let mut iv = app.afk_cfg.interval_sec as u32;
                            ui_style::accent_stepper(ui, &mut iv, 3..=300, "сек", ac);
                            app.afk_cfg.interval_sec = iv as u64;
                        });
                        ui.add_space(ITEM_GAP);
                        ui_style::control_row(ui, "Таймаут проверки (сек)", None, |ui, _| {
                            let mut tv = app.afk_cfg.verify_timeout_sec as u32;
                            ui_style::accent_stepper(ui, &mut tv, 1..=15, "сек", ac);
                            app.afk_cfg.verify_timeout_sec = tv as u64;
                        });
                        ui.add_space(ITEM_GAP);
                        ui_style::control_row(ui, "Тип действия", None, |ui, _| {
                            for act in crate::afk_timer::AfkAction::ALL {
                                if ui_style::subtab_btn(ui, act.label(), app.afk_cfg.action == act, ac).clicked() {
                                    app.afk_cfg.action = act;
                                }
                            }
                        });
                        ui.add_space(ITEM_GAP);
                        ui_style::toggle_row(ui, &mut app.afk_cfg.randomize, "Рандомизация интервала", None);
                    });
                    ui_style::card(&mut cols[1], ac, |ui| {
                        ui_style::card_header(ui, "Мульти-запуск клиентов");
                        ui_style::control_row(ui, "Максимум клиентов (1..6)", None, |ui, _| {
                            let mut mc = app.max_concurrent_clients as u32;
                            ui_style::accent_stepper(ui, &mut mc, 1..=6, "шт", ac);
                            app.max_concurrent_clients = mc as usize;
                        });
                        if app.max_concurrent_clients >= 3 {
                            ui.colored_label(egui::Color32::from_rgb(255, 195, 75), "Внимание: запуск 3+ клиентов сильно нагружает RAM и GPU.");
                        }
                        ui.add_space(ITEM_GAP);
                        crate::multi_launch::cleanup_dead(&app.running_clients);
                        let active_list = app.running_clients.lock().map(|l| l.clone()).unwrap_or_default();
                        ui.label(egui::RichText::new(format!("Запущено сейчас: {} / {}", active_list.len(), app.max_concurrent_clients)).small().strong());
                        for rc in active_list {
                            ui.label(egui::RichText::new(format!("• PID {} | {} [{}] ({}с)", rc.pid, rc.instance_name, rc.profile_nick, rc.started_at.elapsed().as_secs())).small().weak());
                        }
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
