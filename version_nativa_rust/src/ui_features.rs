use super::*;
use crate::adb_features::{generate_adb_qr_session, parse_mdns_pairing_addr};
use crate::guide_data::{filter_guide_indices, guide_cards_for};
use crate::models::InstalledAppItem;

impl MonitorApp {
    pub(super) fn render_window_caption_buttons(&self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let btn_size = Vec2::new(34.0, 24.0);

        ui.spacing_mut().item_spacing.x = 2.0;

        // 1. Cerrar (✕) — extremo superior derecho
        let (close_rect, close_resp) = ui.allocate_exact_size(btn_size, Sense::click());
        let close_hov = close_resp.hovered();
        if close_hov {
            ui.painter()
                .rect_filled(close_rect, 4.0, Color32::from_rgb(0xE8, 0x11, 0x23));
        }
        let close_fg = if close_hov {
            Color32::WHITE
        } else {
            pal().text
        };
        let c = close_rect.center();
        let d = 4.5_f32;
        ui.painter().line_segment(
            [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
            Stroke::new(1.35_f32, close_fg),
        );
        ui.painter().line_segment(
            [Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)],
            Stroke::new(1.35_f32, close_fg),
        );
        if close_resp.on_hover_text(tr("Close", "Cerrar")).clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        // 2. Maximizar / Restaurar (□ / ❐)
        let (max_rect, max_resp) = ui.allocate_exact_size(btn_size, Sense::click());
        if max_resp.hovered() {
            ui.painter()
                .rect_filled(max_rect, 4.0, pal().hovered_widget_bg);
        }
        let max_fg = pal().text;
        let mc = max_rect.center();
        if is_maximized {
            let front = Rect::from_center_size(Pos2::new(mc.x - 1.0, mc.y + 1.0), Vec2::splat(7.6));
            let back = Rect::from_center_size(Pos2::new(mc.x + 1.4, mc.y - 1.4), Vec2::splat(7.6));
            ui.painter().line_segment(
                [
                    Pos2::new(back.left(), back.top()),
                    Pos2::new(back.right(), back.top()),
                ],
                Stroke::new(1.2_f32, max_fg),
            );
            ui.painter().line_segment(
                [
                    Pos2::new(back.right(), back.top()),
                    Pos2::new(back.right(), back.bottom()),
                ],
                Stroke::new(1.2_f32, max_fg),
            );
            ui.painter()
                .rect_stroke(front, 0.5, Stroke::new(1.25_f32, max_fg));
        } else {
            let box_r = Rect::from_center_size(mc, Vec2::splat(9.0));
            ui.painter()
                .rect_stroke(box_r, 0.5, Stroke::new(1.25_f32, max_fg));
        }
        if max_resp
            .on_hover_text(if is_maximized {
                tr("Restore size", "Restaurar tamaño")
            } else {
                tr("Maximize", "Maximizar")
            })
            .clicked()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
        }

        // 3. Minimizar (—)
        let (min_rect, min_resp) = ui.allocate_exact_size(btn_size, Sense::click());
        if min_resp.hovered() {
            ui.painter()
                .rect_filled(min_rect, 4.0, pal().hovered_widget_bg);
        }
        let nc = min_rect.center();
        ui.painter().line_segment(
            [Pos2::new(nc.x - 4.8, nc.y), Pos2::new(nc.x + 4.8, nc.y)],
            Stroke::new(1.35_f32, pal().text),
        );
        if min_resp
            .on_hover_text(tr("Minimize", "Minimizar"))
            .clicked()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }

        ui.spacing_mut().item_spacing.x = 6.0;
    }

    pub(super) fn handle_frameless_resize_and_border(&self, ctx: &egui::Context) {
        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        if is_maximized {
            return;
        }

        let screen = ctx.screen_rect();
        let fg_painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("frameless_outer_border"),
        ));
        fg_painter.rect_stroke(
            screen.shrink(0.5),
            0.0,
            Stroke::new(1.0_f32, pal().border_hi),
        );

        let (pos_opt, primary_pressed) =
            ctx.input(|i| (i.pointer.hover_pos(), i.pointer.primary_pressed()));
        let Some(pos) = pos_opt else {
            return;
        };

        let edge = 5.0_f32;
        let corner = 12.0_f32;
        let near_l = pos.x <= screen.left() + edge;
        let near_r = pos.x >= screen.right() - edge;
        let near_t = pos.y <= screen.top() + edge;
        let near_b = pos.y >= screen.bottom() - edge;

        if !(near_l || near_r || near_t || near_b) {
            return;
        }

        let c_l = pos.x <= screen.left() + corner;
        let c_r = pos.x >= screen.right() - corner;
        let c_t = pos.y <= screen.top() + corner;
        let c_b = pos.y >= screen.bottom() - corner;

        let dir_and_cursor = if c_l && c_t {
            Some((
                egui::ResizeDirection::NorthWest,
                egui::CursorIcon::ResizeNwSe,
            ))
        } else if c_r && c_b {
            Some((
                egui::ResizeDirection::SouthEast,
                egui::CursorIcon::ResizeNwSe,
            ))
        } else if c_r && c_t {
            Some((
                egui::ResizeDirection::NorthEast,
                egui::CursorIcon::ResizeNeSw,
            ))
        } else if c_l && c_b {
            Some((
                egui::ResizeDirection::SouthWest,
                egui::CursorIcon::ResizeNeSw,
            ))
        } else if near_l {
            Some((
                egui::ResizeDirection::West,
                egui::CursorIcon::ResizeHorizontal,
            ))
        } else if near_r {
            Some((
                egui::ResizeDirection::East,
                egui::CursorIcon::ResizeHorizontal,
            ))
        } else if near_t {
            Some((
                egui::ResizeDirection::North,
                egui::CursorIcon::ResizeVertical,
            ))
        } else if near_b {
            Some((
                egui::ResizeDirection::South,
                egui::CursorIcon::ResizeVertical,
            ))
        } else {
            None
        };

        if let Some((dir, icon)) = dir_and_cursor {
            ctx.set_cursor_icon(icon);
            if primary_pressed {
                ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
            }
        }
    }

    pub(super) fn open_qr_quick_connect(&mut self, ctx: egui::Context) {
        let next_id = self.qr_session_gen.fetch_add(1, Ordering::Relaxed) + 1;
        let Some((service_name, password, width, modules)) = generate_adb_qr_session(next_id)
        else {
            self.show_toast(
                tr(
                    "Failed to generate QR matrix.",
                    "No se pudo generar la matriz del código QR.",
                ),
                pal().win_red,
                4000,
            );
            return;
        };

        self.qr_active_id = next_id;
        self.qr_width = width;
        self.qr_modules = modules;
        self.qr_busy_pairing = false;
        self.qr_status_msg = tr(
            "⏳ Waiting for you to scan the QR from Bluetooth debugging...",
            "⏳ Esperando que escanees el QR desde Depuración inalámbrica...",
        )
        .to_string();
        self.show_qr_window = true;
        self.show_pair_window = false;

        let eng = Arc::clone(&self.engine);
        let gen_arc = Arc::clone(&self.qr_session_gen);
        let tx = self.tx.clone();
        thread::spawn(move || {
            // Arranca el daemon ADB/mDNS si aún no estaba activo
            let _ = eng.run_adb(&["mdns", "check"], None, 3500);
            let prior_serials: HashSet<String> = eng
                .list_devices()
                .into_iter()
                .filter(|d| d.state == "device")
                .map(|d| d.serial)
                .collect();

            for tick in 0..110_u32 {
                if gen_arc.load(Ordering::Relaxed) != next_id {
                    return;
                }
                let (code, mdns_out) = eng.run_adb(&["mdns", "services"], None, 3500);
                if gen_arc.load(Ordering::Relaxed) != next_id {
                    return;
                }
                if code == 0 {
                    if let Some(pair_addr) = parse_mdns_pairing_addr(&mdns_out, &service_name) {
                        let _ = tx.send(UiEvent::QrStatus(
                            next_id,
                            if is_en() {
                                format!("📡 Phone detected ({pair_addr}) · Establishing TLS...")
                            } else {
                                format!("📡 Teléfono detectado ({pair_addr}) · Vinculando TLS...")
                            },
                            true,
                        ));
                        ctx.request_repaint();

                        match eng.try_complete_qr_pair_and_connect(
                            &pair_addr,
                            &password,
                            &prior_serials,
                        ) {
                            Ok(connected_target) => {
                                eng.restart_stream();
                                let devs = eng.list_devices();
                                let _ = tx.send(UiEvent::DevicesLoaded(devs));
                                let _ = tx.send(UiEvent::QrFinished(
                                    next_id,
                                    ActionResult::ok(if is_en() {
                                        format!("✅ Connected to {connected_target} via QR code")
                                    } else {
                                        format!("✅ Conectado por código QR a {connected_target}")
                                    }),
                                ));
                                ctx.request_repaint();
                                return;
                            }
                            Err(err_msg) => {
                                let _ = tx.send(UiEvent::QrStatus(
                                    next_id,
                                    if is_en() {
                                        format!("⚠ Retrying connection: {err_msg}")
                                    } else {
                                        format!("⚠ Reintentando vinculación: {err_msg}")
                                    },
                                    false,
                                ));
                                ctx.request_repaint();
                            }
                        }
                    }
                }
                if tick == 109 {
                    let _ = tx.send(UiEvent::QrStatus(
                        next_id,
                        tr("⌛ Timeout reached. Press '↻ New QR' to try again.", "⌛ Tiempo de espera agotado. Pulsa '↻ Nuevo QR' para volver a intentar.")
                            .to_string(),
                        false,
                    ));
                    ctx.request_repaint();
                    return;
                }
                thread::sleep(Duration::from_millis(850));
            }
        });
    }

    pub(super) fn load_installed_apps(&mut self, ctx: egui::Context) {
        if self.apps_busy {
            return;
        }
        self.apps_busy = true;
        self.apps_loaded_once = true;
        let eng = Arc::clone(&self.engine);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let (ok, list, msg) = eng.list_installed_apps();
            let _ = tx.send(UiEvent::InstalledAppsLoaded(ok, list, msg));
            ctx.request_repaint();
        });
    }

    pub(super) fn load_logcat_snapshot(&mut self, ctx: egui::Context) {
        if self.logcat_busy {
            return;
        }
        self.logcat_busy = true;
        self.logcat_loaded_once = true;
        self.last_logcat_poll = Instant::now();
        let crashes_only = self.logcat_crashes_only;
        let eng = Arc::clone(&self.engine);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let (ok, entries, crashes, msg) = eng.fetch_logcat_snapshot(500, crashes_only);
            let _ = tx.send(UiEvent::LogcatLoaded(ok, entries, crashes, msg));
            ctx.request_repaint();
        });
    }

    pub(super) fn trigger_pc_clipboard_to_phone(&mut self, ctx: egui::Context, auto_paste: bool) {
        if self.busy_action {
            return;
        }
        let Some(txt) = crate::clipboard_bridge::read_windows_clipboard_text()
            .filter(|s| !s.is_empty())
            .or_else(|| {
                let fallback = self.clipboard_sync_text.clone();
                if fallback.trim().is_empty() {
                    None
                } else {
                    Some(fallback)
                }
            })
        else {
            self.show_toast(
                tr("Windows clipboard is empty (copy some text or type it in the box).", "El portapapeles de Windows está vacío (copia un texto o escríbelo en el cuadro)."),
                pal().win_amber,
                4000,
            );
            return;
        };
        self.clipboard_sync_text = txt.clone();
        let adb_connected = self.engine.get_latest().connected;
        let lan_connected = self.lan.get_snapshot().peer.is_some();
        if !adb_connected && lan_connected {
            let lan = Arc::clone(&self.lan);
            let tx = self.tx.clone();
            self.busy_action = true;
            self.show_toast(
                tr(
                    "📤 Sending clipboard via Wi-Fi Direct...",
                    "📤 Enviando portapapeles vía Wi-Fi Directo...",
                ),
                pal().win_amber,
                0,
            );
            thread::spawn(move || {
                let res = lan.send_clipboard_to_phone(&txt);
                let _ = tx.send(UiEvent::Toast(res, false));
                ctx.request_repaint();
            });
            return;
        }
        let label = if auto_paste {
            tr(
                "📲 Copying and pasting clipboard from PC to phone...",
                "📲 Copiando y pegando portapapeles de PC en el teléfono...",
            )
        } else {
            tr(
                "📤 Sending clipboard from Windows to phone...",
                "📤 Enviando portapapeles de Windows al teléfono...",
            )
        };
        self.spawn_action(ctx, label, move |e| e.set_phone_clipboard(&txt, auto_paste));
    }

    pub(super) fn trigger_phone_clipboard_to_pc(&mut self, ctx: egui::Context) {
        if self.busy_action {
            return;
        }
        self.busy_action = true;
        self.show_toast(
            tr(
                "📥 Reading clipboard from phone...",
                "📥 Leyendo portapapeles del teléfono...",
            ),
            pal().win_amber,
            0,
        );
        let adb_connected = self.engine.get_latest().connected;
        let lan_connected = self.lan.get_snapshot().peer.is_some();
        if !adb_connected && lan_connected {
            let lan = Arc::clone(&self.lan);
            let tx = self.tx.clone();
            thread::spawn(move || {
                match lan.fetch_clipboard_from_phone() {
                    Ok(txt) if !txt.is_empty() => {
                        let _ = tx.send(UiEvent::PhoneClipboardLoaded(
                            ActionResult::ok(tr(
                                "📥 Clipboard received from the phone (Wi-Fi Direct).",
                                "📥 Portapapeles recibido del móvil (Wi-Fi Directo).",
                            )),
                            Some(txt),
                        ));
                    }
                    Ok(_) => {
                        let _ = tx.send(UiEvent::PhoneClipboardLoaded(
                            ActionResult::err(tr("The phone's clipboard is empty or the app is in the background.", "El portapapeles del móvil está vacío o la app está en segundo plano.")),
                            None,
                        ));
                    }
                    Err(e) => {
                        let _ = tx.send(UiEvent::PhoneClipboardLoaded(
                            ActionResult::err(if is_en() {
                                format!("Error reading Wi-Fi Direct clipboard: {e}")
                            } else {
                                format!("Error leyendo portapapeles Wi-Fi Directo: {e}")
                            }),
                            None,
                        ));
                    }
                }
                ctx.request_repaint();
            });
            return;
        }
        let eng = Arc::clone(&self.engine);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let (res, text_opt) = eng.get_phone_clipboard();
            let _ = tx.send(UiEvent::PhoneClipboardLoaded(res, text_opt));
            ctx.request_repaint();
        });
    }

    pub(super) fn trigger_open_url_from_clipboard_or_input(
        &mut self,
        ctx: egui::Context,
        prefer_clipboard: bool,
    ) {
        if self.busy_action {
            return;
        }
        let candidate = if prefer_clipboard {
            crate::clipboard_bridge::read_windows_clipboard_text()
                .filter(|s| !s.trim().is_empty())
                .or_else(|| {
                    let typed = self.url_launch_input.trim().to_string();
                    if typed.is_empty() {
                        None
                    } else {
                        Some(typed)
                    }
                })
        } else if !self.url_launch_input.trim().is_empty() {
            Some(self.url_launch_input.trim().to_string())
        } else {
            crate::clipboard_bridge::read_windows_clipboard_text().filter(|s| !s.trim().is_empty())
        };

        let Some(raw) = candidate else {
            self.show_toast(
                tr(
                    "Write a URL or copy a link first on Windows.",
                    "Escribe una dirección URL o copia un enlace en Windows primero.",
                ),
                pal().win_amber,
                4000,
            );
            return;
        };

        match crate::clipboard_bridge::normalize_launchable_url(&raw) {
            Ok(clean_url) => {
                self.url_launch_input = clean_url.clone();
                let adb_connected = self.engine.get_latest().connected;
                let lan_connected = self.lan.get_snapshot().peer.is_some();
                if !adb_connected && lan_connected {
                    let lan = Arc::clone(&self.lan);
                    let tx = self.tx.clone();
                    self.busy_action = true;
                    self.show_toast(
                        if is_en() {
                            format!("🌐 Opening {clean_url} via Wi-Fi Direct...")
                        } else {
                            format!("🌐 Abriendo {clean_url} vía Wi-Fi Directo...")
                        },
                        pal().win_amber,
                        0,
                    );
                    thread::spawn(move || {
                        let res = lan.open_url_on_phone(&clean_url);
                        let _ = tx.send(UiEvent::Toast(res, false));
                        ctx.request_repaint();
                    });
                    return;
                }
                self.spawn_action(
                    ctx,
                    &(if is_en() {
                        format!("🌐 Opening {clean_url} on the phone...")
                    } else {
                        format!("🌐 Abriendo {clean_url} en el teléfono...")
                    }),
                    move |e| e.open_url_on_phone(&clean_url),
                );
            }
            Err(err_msg) => {
                self.show_toast(err_msg, pal().win_amber, 4500);
            }
        }
    }

    pub(super) fn evaluate_smart_alerts(&mut self, ctx: &egui::Context, stats: &PhoneStats) {
        if !stats.connected {
            self.alert_temp_latched = false;
            self.alert_bat_latched = false;
            return;
        }

        if self.alert_temp_enabled {
            if let Some(t) = stats.temp_c {
                if t >= self.alert_temp_limit_c && !self.alert_temp_latched {
                    self.alert_temp_latched = true;
                    let msg = if is_en() {
                        format!(
                            "🔥 Thermal Alert: Battery reached {t:.1} °C (threshold {:.0} °C).",
                            self.alert_temp_limit_c
                        )
                    } else {
                        format!(
                            "🔥 Alerta térmica: la batería alcanzó {t:.1} °C (umbral {:.0} °C).",
                            self.alert_temp_limit_c
                        )
                    };
                    self.active_alert_banner = Some((msg.clone(), true));
                    self.show_toast(msg, pal().win_red, 9000);
                    ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                        egui::UserAttentionType::Informational,
                    ));
                } else if t < self.alert_temp_limit_c - 1.5 {
                    self.alert_temp_latched = false;
                }
            }
        } else {
            self.alert_temp_latched = false;
        }

        let is_charging = matches!(
            stats.battery_status.as_str(),
            "Cargando" | "Completa" | "Charging" | "Full"
        );
        if self.alert_bat_enabled && is_charging {
            if let Some(lvl) = stats.battery_level {
                if lvl >= self.alert_bat_limit_pct && !self.alert_bat_latched {
                    self.alert_bat_latched = true;
                    let msg = if is_en() {
                        format!(
                        "🔋 Charge Target Reached: {lvl}% (limit {}%). You can now disconnect the charger.",
                        self.alert_bat_limit_pct
                    )
                    } else {
                        format!(
                        "🔋 Carga objetivo alcanzada: {lvl}% (límite {}%). Ya puedes desconectar el cargador.",
                        self.alert_bat_limit_pct
                    )
                    };
                    self.active_alert_banner = Some((msg.clone(), false));
                    self.show_toast(msg, pal().win_green, 9000);
                    ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                        egui::UserAttentionType::Informational,
                    ));
                } else if lvl < self.alert_bat_limit_pct - 2 {
                    self.alert_bat_latched = false;
                }
            }
        } else {
            self.alert_bat_latched = false;
        }
    }

    pub(super) fn render_alert_banner_if_any(&mut self, ui: &mut egui::Ui) {
        let Some((msg, is_thermal)) = self.active_alert_banner.clone() else {
            return;
        };
        let accent = if is_thermal {
            pal().win_red
        } else {
            pal().win_green
        };
        ui.add_space(4.0);
        Frame::none()
            .fill(pal().card_alt)
            .stroke(Stroke::new(1.5_f32, accent))
            .rounding(Rounding::same(5.0))
            .inner_margin(Margin::symmetric(10.0, 5.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&msg).size(12.0).strong().color(accent));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(win10_btn(
                                tr("✕ Understand", "✕ Entendido"),
                                pal().neutral_btn_bg,
                            ))
                            .clicked()
                        {
                            self.active_alert_banner = None;
                        }
                    });
                });
            });
    }

    pub(super) fn render_modals_and_drop_overlay(
        &mut self,
        ctx: &egui::Context,
        stats: &PhoneStats,
    ) {
        // 1. Ventana de vinculación inalámbrica Android 11+ (adb pair)
        if self.show_pair_window {
            let mut open = self.show_pair_window;
            egui::Window::new(tr("🔐 Link via Wi-Fi without Cable (Android 11+)", "🔐 Vincular por Wi-Fi sin Cable (Android 11+)"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(420.0)
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new(
                            tr("1. Open Settings → Developer Options → Wi-Fi Direct Debugging.\n\\n                             2. Tap 'Link device with link code'.\n\\n                             3. Enter the IP:Port from that pop-up window and the 6-digit code:", "1. En el teléfono abre Ajustes → Opciones de desarrollador → Depuración inalámbrica.\n\
                             2. Toca 'Vincular dispositivo con código de vinculación'.\n\
                             3. Escribe la IP:Puerto de esa ventana emergente y el código de 6 dígitos:"),
                        )
                        .size(11.5)
                        .color(pal().muted),
                    );
                    ui.add_space(8.0);

                    egui::Grid::new("adb_pair_grid")
                        .num_columns(2)
                        .spacing([10.0, 8.0])
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(tr("Pairing IP:Port:", "IP:Puerto vinculación:"))
                                    .size(12.0)
                                    .strong()
                                    .color(pal().text),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.pair_addr_input)
                                    .desired_width(220.0)
                                    .hint_text("192.168.1.50:39123"),
                            );
                            ui.end_row();

                            ui.label(
                                RichText::new(tr("Wi-Fi code (6 digits):", "Código Wi-Fi (6 dígitos):"))
                                    .size(12.0)
                                    .strong()
                                    .color(pal().text),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.pair_code_input)
                                    .desired_width(140.0)
                                    .hint_text("482910"),
                            );
                            ui.end_row();

                            ui.label(
                                RichText::new(tr("Connect IP:Port (opt.):", "IP:Puerto conexión (opc.):"))
                                    .size(12.0)
                                    .color(pal().muted),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.wifi_input)
                                    .desired_width(220.0)
                                    .hint_text(tr(
                                        "Auto-detect via mDNS (e.g. 192.168.1.50:41555)",
                                        "Auto-detectar vía mDNS (ej. 192.168.1.50:41555)",
                                    )),
                            );
                            ui.end_row();
                        });

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(
                                !self.busy_action,
                                win10_btn(tr("⚡ Pair & Connect", "⚡ Vincular y Conectar"), pal().win_blue),
                            )
                            .clicked()
                        {
                            let p_addr = self.pair_addr_input.clone();
                            let p_code = self.pair_code_input.clone();
                            let c_addr = self.wifi_input.clone();
                            let ctx2 = ctx.clone();
                            let msg = if current_lang() == AppLang::En {
                                format!("🔐 Pairing with {p_addr}...")
                            } else {
                                if is_en() { format!("🔐 Linking with {p_addr}...") } else { format!("🔐 Vinculando con {p_addr}...") }
                            };
                            self.spawn_action(
                                ctx.clone(),
                                &msg,
                                move |e| {
                                    let res =
                                        e.pair_and_connect_wireless(&p_addr, &p_code, &c_addr);
                                    if res.ok {
                                        e.restart_stream();
                                    }
                                    ctx2.request_repaint();
                                    res
                                },
                            );
                        }

                        if ui
                            .add_enabled(
                                !self.busy_action,
                                win10_btn(tr("📡 Auto-connect mDNS", "📡 Auto-conectar mDNS"), pal().win_teal),
                            )
                            .on_hover_text(tr(
                                "Find already-paired Android 11+ devices on your Wi-Fi via mDNS",
                                "Busca dispositivos Android 11+ ya vinculados en tu red Wi-Fi mediante mDNS",
                            ))
                            .clicked()
                        {
                            let hint = if !self.pair_addr_input.trim().is_empty() {
                                self.pair_addr_input.clone()
                            } else {
                                self.wifi_input.clone()
                            };
                            let ctx2 = ctx.clone();
                            let not_found_msg = tr(
                                "No phone advertising Wireless Debugging via mDNS was detected.",
                                "No se detectó ningún teléfono anunciando Depuración inalámbrica por mDNS.",
                            );
                            self.spawn_action(
                                ctx.clone(),
                                tr(
                                    "📡 Searching for _adb-tls-connect._tcp on local network...",
                                    "📡 Buscando servicio _adb-tls-connect._tcp en la red local...",
                                ),
                                move |e| {
                                    if let Some(found) = e.discover_mdns_connect_addr(&hint) {
                                        let r = e.connect_wireless(&found);
                                        if r.ok {
                                            e.restart_stream();
                                        }
                                        ctx2.request_repaint();
                                        r
                                    } else {
                                        ActionResult::err(not_found_msg)
                                    }
                                },
                            );
                        }
                        if ui
                            .add(win10_btn(tr("📷 Use QR Code", "📷 Usar Código QR"), pal().neutral_btn_bg))
                            .clicked()
                        {
                            self.open_qr_quick_connect(ctx.clone());
                        }
                    });
                });
            self.show_pair_window = open;
        }

        // 1b. Ventana de Conexión Rápida por Código QR (Android 11+ mDNS)
        if self.show_qr_window {
            let mut open = self.show_qr_window;
            let mut regenerate_clicked = false;
            let mut switch_to_manual = false;

            egui::Window::new(tr(
                "📷 Quick QR Code Connect (Wireless)",
                "📷 Conexión Rápida por Código QR (Sin Cables)",
            ))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(400.0)
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(tr(
                                "Scan this QR from your Android phone (11+)",
                                "Escanea este QR desde tu teléfono Android (11+)",
                            ))
                            .size(13.5)
                            .strong()
                            .color(pal().text),
                        );
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new(tr(
                                "Settings → Developer options → Wireless debugging\n→ Pair device with QR code",
                                "Ajustes → Opciones de desarrollador → Depuración inalámbrica\n→ Vincular dispositivo con código QR",
                            ))
                            .size(11.3)
                            .color(pal().muted),
                        );
                        ui.add_space(10.0);

                        // Lienzo vectorial nítido con zona blanca de silencio (quiet zone = 4 módulos)
                        let canvas_px = 236.0_f32;
                        let (qr_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(canvas_px), Sense::hover());
                        let p = ui.painter_at(qr_rect);
                        p.rect_filled(qr_rect, 10.0, Color32::WHITE);
                        p.rect_stroke(qr_rect, 10.0, Stroke::new(1.5_f32, pal().win_teal));

                        if self.qr_width > 0
                            && self.qr_modules.len() == self.qr_width * self.qr_width
                        {
                            let quiet = 4usize;
                            let total_mods = (self.qr_width + quiet * 2) as f32;
                            let cell = (canvas_px / total_mods).floor().max(2.0);
                            let used_px = cell * total_mods;
                            let pad = ((canvas_px - used_px) * 0.5).floor();
                            let origin_x = qr_rect.left() + pad + (quiet as f32 * cell);
                            let origin_y = qr_rect.top() + pad + (quiet as f32 * cell);
                            let dark_col = Color32::from_rgb(0x0F, 0x17, 0x2A);

                            for y in 0..self.qr_width {
                                for x in 0..self.qr_width {
                                    if self.qr_modules[y * self.qr_width + x] {
                                        let r = Rect::from_min_size(
                                            Pos2::new(
                                                origin_x + x as f32 * cell,
                                                origin_y + y as f32 * cell,
                                            ),
                                            Vec2::splat(cell),
                                        );
                                        p.rect_filled(r, 0.0, dark_col);
                                    }
                                }
                            }
                        }

                        ui.add_space(10.0);
                        Frame::none()
                            .fill(pal().card_alt)
                            .stroke(Stroke::new(1.0_f32, pal().border))
                            .rounding(Rounding::same(6.0))
                            .inner_margin(Margin::symmetric(10.0, 6.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    let st_col = if self.qr_busy_pairing {
                                        pal().win_green
                                    } else {
                                        pal().win_amber
                                    };
                                    ui.label(
                                        RichText::new(&self.qr_status_msg)
                                            .size(11.5)
                                            .strong()
                                            .color(st_col),
                                    );
                                });
                            });

                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(tr(
                                "PC and phone must be connected to the same Wi-Fi network.",
                                "PC y teléfono deben estar conectados a la misma red Wi-Fi.",
                            ))
                            .size(10.8)
                            .color(pal().muted),
                        );
                        ui.add_space(8.0);

                        ui.horizontal(|ui| {
                            if ui.add(win10_btn(tr("↻ New QR", "↻ Nuevo QR"), pal().win_blue)).clicked() {
                                regenerate_clicked = true;
                            }
                            if ui
                                .add(win10_btn(tr("🔢 6-digit code", "🔢 Código de 6 dígitos"), pal().neutral_btn_bg))
                                .on_hover_text(tr(
                                    "Use manual IP:Port and code if your router blocks mDNS",
                                    "Usar IP:Puerto y código manual si tu router bloquea mDNS",
                                ))
                                .clicked()
                            {
                                switch_to_manual = true;
                            }
                        });
                    });
                });

            if regenerate_clicked {
                self.open_qr_quick_connect(ctx.clone());
            } else if switch_to_manual {
                self.show_qr_window = false;
                self.qr_session_gen.fetch_add(1, Ordering::Relaxed);
                self.show_pair_window = true;
            } else if !open {
                self.show_qr_window = false;
                self.qr_session_gen.fetch_add(1, Ordering::Relaxed);
            }
        }

        // 2. Ventana de Alertas Inteligentes (Térmica y Carga)
        if self.show_alerts_window {
            let mut open = self.show_alerts_window;
            egui::Window::new(tr(
                "🔔 Smart Health & Battery Alerts",
                "🔔 Alertas Inteligentes de Salud y Batería",
            ))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(380.0)
            .show(ctx, |ui| {
                ui.checkbox(
                    &mut self.alert_temp_enabled,
                    RichText::new(tr(
                        "🔥 Alert when temperature exceeds safe limit",
                        "🔥 Avisar si la temperatura supera el límite seguro",
                    ))
                    .size(12.2)
                    .strong()
                    .color(pal().text),
                );
                ui.horizontal(|ui| {
                    ui.add_space(18.0);
                    ui.label(
                        RichText::new(tr("Thermal threshold:", "Umbral térmico:"))
                            .size(11.5)
                            .color(pal().muted),
                    );
                    for lim in [38.0_f64, 40.0, 42.0, 45.0] {
                        let sel = (self.alert_temp_limit_c - lim).abs() < 0.1;
                        if compact_seg_btn(
                            ui,
                            &format!("{lim:.0} °C"),
                            sel,
                            pal().rust_orange,
                            50.0,
                        ) {
                            self.alert_temp_limit_c = lim;
                            self.alert_temp_latched = false;
                        }
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                ui.checkbox(
                    &mut self.alert_bat_enabled,
                    RichText::new(tr(
                        "🔋 Alert when optimal charge level is reached",
                        "🔋 Avisar al alcanzar el nivel óptimo de carga",
                    ))
                    .size(12.2)
                    .strong()
                    .color(pal().text),
                );
                ui.horizontal(|ui| {
                    ui.add_space(18.0);
                    ui.label(
                        RichText::new(tr("Charge target:", "Meta de carga:"))
                            .size(11.5)
                            .color(pal().muted),
                    );
                    for pct in [80_i32, 85, 95, 100] {
                        let sel = self.alert_bat_limit_pct == pct;
                        if compact_seg_btn(ui, &format!("{pct}%"), sel, pal().win_green, 46.0) {
                            self.alert_bat_limit_pct = pct;
                            self.alert_bat_latched = false;
                        }
                    }
                });

                ui.add_space(8.0);
                let cur_state = if stats.connected {
                    format!(
                        "{}: {:.1} °C · {} {}% ({})",
                        tr("Current reading", "Lectura actual"),
                        stats.temp_c.unwrap_or(0.0),
                        tr("Battery", "Batería"),
                        stats.battery_level.unwrap_or(0),
                        stats.battery_status
                    )
                } else {
                    tr(
                        "Waiting for device connection...",
                        "Esperando conexión del dispositivo...",
                    )
                    .to_string()
                };
                ui.label(RichText::new(cur_state).size(11.2).color(pal().muted));
            });
            self.show_alerts_window = open;
        }

        // 2a. Selector de Idioma al iniciar (English predeterminado / Español)
        if self.show_lang_picker {
            let screen = ctx.screen_rect();
            let win_w = 430.0_f32.min((screen.width() - 32.0).max(320.0));
            let win_h = 250.0_f32;
            let mut close_picker = false;

            egui::Window::new("🌐 Select Language / Seleccionar Idioma")
                .collapsible(false)
                .resizable(false)
                .constrain_to(screen.shrink(10.0))
                .default_pos(screen.center() - egui::vec2(win_w * 0.5, win_h * 0.5))
                .fixed_size([win_w, win_h])
                .show(ctx, |ui| {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Choose your preferred language · Elige tu idioma:")
                            .size(13.0)
                            .strong()
                            .color(pal().text),
                    );
                    ui.label(
                        RichText::new(
                            "English is selected by default. You can change it anytime in the top bar (🌐 EN / ES).",
                        )
                        .size(11.2)
                        .color(pal().muted),
                    );
                    ui.add_space(12.0);

                    let cur = current_lang();
                    ui.columns(2, |cols| {
                        let en_sel = cur == AppLang::En;
                        let en_btn = egui::Button::new(
                            RichText::new("🇺🇸  English\n(Default)")
                                .size(13.5)
                                .strong()
                                .color(if en_sel { Color32::WHITE } else { pal().text }),
                        )
                        .fill(if en_sel {
                            pal().win_blue
                        } else {
                            pal().card_alt
                        })
                        .stroke(Stroke::new(
                            if en_sel { 1.5_f32 } else { 1.0_f32 },
                            if en_sel { pal().win_blue } else { pal().border },
                        ))
                        .rounding(Rounding::same(8.0))
                        .min_size(Vec2::new(cols[0].available_width(), 62.0));
                        if cols[0].add(en_btn).clicked() {
                            set_current_lang(AppLang::En);
                            save_lang_pref(AppLang::En);
                        }

                        let es_sel = cur == AppLang::Es;
                        let es_btn = egui::Button::new(
                            RichText::new(tr("🇪🇸  Spanish\n(Spanish)", "🇪🇸  Español\n(Spanish)"))
                                .size(13.5)
                                .strong()
                                .color(if es_sel { Color32::WHITE } else { pal().text }),
                        )
                        .fill(if es_sel {
                            pal().win_blue
                        } else {
                            pal().card_alt
                        })
                        .stroke(Stroke::new(
                            if es_sel { 1.5_f32 } else { 1.0_f32 },
                            if es_sel { pal().win_blue } else { pal().border },
                        ))
                        .rounding(Rounding::same(8.0))
                        .min_size(Vec2::new(cols[1].available_width(), 62.0));
                        if cols[1].add(es_btn).clicked() {
                            set_current_lang(AppLang::Es);
                            save_lang_pref(AppLang::Es);
                        }
                    });

                    ui.add_space(14.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let chk = ui.checkbox(
                            &mut self.lang_picker_dont_ask,
                            RichText::new(tr(
                                "Remember my choice (don't ask on startup)",
                                "Recordar mi elección (no preguntar al iniciar)",
                            ))
                            .size(11.3)
                            .color(pal().text),
                        );
                        if chk.changed() {
                            save_skip_lang_picker(self.lang_picker_dont_ask);
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(win10_btn(
                                    tr("✓ Continue", "✓ Continuar"),
                                    pal().win_green,
                                ))
                                .clicked()
                            {
                                save_lang_pref(current_lang());
                                save_skip_lang_picker(self.lang_picker_dont_ask);
                                close_picker = true;
                            }
                        });
                    });
                });

            if close_picker {
                self.show_lang_picker = false;
            }
        }

        // 2b. Ventana de Guía Interactiva Paso a Paso y Manual de Funciones
        if self.show_guide_window && !self.show_lang_picker {
            let mut open = self.show_guide_window;
            let mut close_clicked = false;
            let mut jump_to_qr = false;
            let mut jump_to_pair11 = false;
            let mut jump_tab: Option<(AppTab, Option<ToolsSubTab>)> = None;

            let screen = ctx.screen_rect();
            let max_w = (screen.width() - 40.0).clamp(520.0, 840.0);
            let max_h = (screen.height() - 44.0).clamp(360.0, 620.0);
            let def_w = max_w.min(760.0);
            let def_h = max_h.min(540.0);

            egui::Window::new(tr(
                "📖 Quick Start Guide · MonitorTelefono",
                "📖 Guía Rápida de Uso · MonitorTelefono",
            ))
                .id(egui::Id::new("interactive_guide_window"))
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .constrain_to(screen.shrink(10.0))
                .default_pos(screen.center() - egui::vec2(def_w * 0.5, def_h * 0.5))
                .default_size([def_w, def_h])
                .min_size([520.0, 360.0])
                .max_size([max_w, max_h])
                .show(ctx, |ui| {
                    // Banner de bienvenida + accesos en 1 clic (compacto)
                    Frame::none()
                        .fill(pal().card_alt)
                        .stroke(Stroke::new(1.0_f32, pal().border))
                        .rounding(Rounding::same(8.0))
                        .inner_margin(Margin::symmetric(10.0, 7.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(tr(
                                    "👋 First time here? Connect your phone in under 1 minute",
                                    "👋 ¿Primera vez aquí? Conecta tu teléfono en menos de 1 minuto",
                                ))
                                .size(12.6)
                                .strong()
                                .color(pal().text),
                            );
                            ui.label(
                                RichText::new(tr(
                                    "🛡 100% Safe Mode: ADB & Scrcpy are built-in and no feature deletes your photos, chats or personal files.",
                                    tr("🛡️ 100% Secure Mode: ADB and Scrcpy are already integrated, and no function deletes your photos, chats, or files.", "🛡 Modo 100% Seguro: ADB y Scrcpy ya vienen integrados y ninguna función borra tus fotos, chats ni archivos."),
                                ))
                                .size(11.0)
                                .color(pal().muted),
                            );
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .add(win10_btn(
                                        tr("⚡ Easy Wi-Fi (No cable)", "⚡ Wi-Fi Fácil (Sin cable)"),
                                        pal().win_green,
                                    ))
                                    .clicked()
                                {
                                    jump_tab = Some((AppTab::Tools, Some(ToolsSubTab::Transfer)));
                                }
                                if ui
                                    .add(win10_btn(
                                        tr("📷 Connect via QR", "📷 Conectar por QR"),
                                        pal().win_teal,
                                    ))
                                    .clicked()
                                {
                                    jump_to_qr = true;
                                }
                                if ui
                                    .add(win10_btn(
                                        tr("🔐 6-Digit Code (11+)", "🔐 Código 6 dígitos (11+)"),
                                        pal().win_blue,
                                    ))
                                    .clicked()
                                {
                                    jump_to_pair11 = true;
                                }
                            });
                        });

                    ui.add_space(6.0);

                    // Categorías claras + buscador
                    ui.horizontal_wrapped(|ui| {
                        for (cat_id, lbl, col) in [
                            (0_u8, tr("🚀 Quick Start", "🚀 Inicio Rápido"), pal().win_green),
                            (1_u8, tr("🔌 More Ways", "🔌 Más Conexiones"), pal().win_blue),
                            (2_u8, tr("✨ Features", "✨ Qué Puedes Hacer"), pal().win_teal),
                            (3_u8, tr("🛠 Fix Issues", "🛠 ¿Algo Falla?"), pal().win_amber),
                            (4_u8, tr("📋 All", "📋 Todo"), pal().win_purple),
                        ] {
                            let sel = self.guide_category == cat_id;
                            if compact_seg_btn(ui, lbl, sel, col, 84.0) {
                                self.guide_category = cat_id;
                            }
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if !self.guide_search.is_empty()
                                && ui.add(win10_btn("✕", pal().neutral_btn_bg)).clicked()
                            {
                                self.guide_search.clear();
                            }
                            ui.add(
                                egui::TextEdit::singleline(&mut self.guide_search)
                                    .desired_width(175.0)
                                    .hint_text(tr(
                                        "🔍 Search (USB, QR, Xiaomi...)",
                                        "🔍 Buscar (USB, QR, Xiaomi...)",
                                    )),
                            );
                        });
                    });

                    ui.add_space(6.0);

                    let cards = guide_cards_for(current_lang());
                    let matching =
                        filter_guide_indices(cards, self.guide_category, &self.guide_search);
                    let footer_reserve = 52.0_f32;
                    let scroll_h = (ui.available_height() - footer_reserve)
                        .min((max_h - 195.0).max(160.0))
                        .max(150.0);

                    ScrollArea::vertical()
                        .id_salt("interactive_guide_scroll")
                        .auto_shrink([false, true])
                        .max_height(scroll_h)
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 8.0;
                            if matching.is_empty() {
                                ui.label(
                                    RichText::new(tr(
                                        "No sections matched your search. Try 'USB', 'Wi-Fi', 'QR' or 'APK'.",
                                        "No se encontraron secciones con ese término. Prueba con 'USB', 'Wi-Fi', 'QR' o 'APK'.",
                                    ))
                                    .size(12.2)
                                    .color(pal().muted),
                                );
                            }

                            for idx in matching {
                                let card = &cards[idx];
                                let accent = match card.category {
                                    0 => pal().win_green,
                                    1 => pal().win_blue,
                                    2 => pal().win_teal,
                                    _ => pal().win_amber,
                                };

                                Frame::none()
                                    .fill(pal().card_alt)
                                    .stroke(Stroke::new(1.0_f32, pal().border))
                                    .rounding(Rounding::same(8.0))
                                    .inner_margin(Margin::same(11.0))
                                    .show(ui, |ui| {
                                        ui.horizontal_wrapped(|ui| {
                                            pill_badge(
                                                ui,
                                                card.badge,
                                                pal().card_bg,
                                                accent,
                                                accent,
                                            );
                                            ui.label(
                                                RichText::new(card.title)
                                                    .size(13.4)
                                                    .strong()
                                                    .color(pal().text),
                                            );

                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| match card.action_key {
                                                    "transfer" => {
                                                        if ui
                                                            .add(win10_btn(
                                                                tr(
                                                                    "➔ Go to Wi-Fi Transfer",
                                                                    tr("➔ Go to Transfer Wi-Fi", "➔ Ir a Transferir Wi-Fi"),
                                                                ),
                                                                pal().win_green,
                                                            ))
                                                            .clicked()
                                                        {
                                                            jump_tab = Some((
                                                                AppTab::Tools,
                                                                Some(ToolsSubTab::Transfer),
                                                            ));
                                                        }
                                                    }
                                                    "qr" => {
                                                        if ui
                                                            .add(win10_btn(
                                                                tr(
                                                                    "📷 Open QR now",
                                                                    "📷 Abrir QR ahora",
                                                                ),
                                                                pal().win_teal,
                                                            ))
                                                            .clicked()
                                                        {
                                                            jump_to_qr = true;
                                                        }
                                                    }
                                                    "pair11" => {
                                                        if ui
                                                            .add(win10_btn(
                                                                tr(
                                                                    "🔐 Open Pair 11+",
                                                                    "🔐 Abrir Vincular 11+",
                                                                ),
                                                                pal().win_blue,
                                                            ))
                                                            .clicked()
                                                        {
                                                            jump_to_pair11 = true;
                                                        }
                                                    }
                                                    "processes" => {
                                                        if ui
                                                            .add(win10_btn(
                                                                tr(
                                                                    "➔ Go to Processes",
                                                                    tr("➔ Go to Processes", "➔ Ir a Procesos"),
                                                                ),
                                                                pal().neutral_btn_bg,
                                                            ))
                                                            .clicked()
                                                        {
                                                            jump_tab =
                                                                Some((AppTab::Processes, None));
                                                        }
                                                    }
                                                    "performance" => {
                                                        if ui
                                                            .add(win10_btn(
                                                                tr(
                                                                    "➔ Go to Performance",
                                                                    tr("➔ Go to Performance", "➔ Ir a Rendimiento"),
                                                                ),
                                                                pal().neutral_btn_bg,
                                                            ))
                                                            .clicked()
                                                        {
                                                            jump_tab =
                                                                Some((AppTab::Performance, None));
                                                        }
                                                    }
                                                    "device" => {
                                                        if ui
                                                            .add(win10_btn(
                                                                tr(
                                                                    "➔ Go to Device",
                                                                    "➔ Ir a Dispositivo",
                                                                ),
                                                                pal().neutral_btn_bg,
                                                            ))
                                                            .clicked()
                                                        {
                                                            jump_tab =
                                                                Some((AppTab::DeviceInfo, None));
                                                        }
                                                    }
                                                    "screen" => {
                                                        if ui
                                                            .add(win10_btn(
                                                                tr(
                                                                    "➔ Go to Screen",
                                                                    "➔ Ir a Pantalla",
                                                                ),
                                                                pal().neutral_btn_bg,
                                                            ))
                                                            .clicked()
                                                        {
                                                            jump_tab = Some((
                                                                AppTab::Tools,
                                                                Some(ToolsSubTab::Screen),
                                                            ));
                                                        }
                                                    }
                                                    "files" => {
                                                        if ui
                                                            .add(win10_btn(
                                                                tr(
                                                                    "➔ Go to Files",
                                                                    "➔ Ir a Archivos",
                                                                ),
                                                                pal().neutral_btn_bg,
                                                            ))
                                                            .clicked()
                                                        {
                                                            jump_tab = Some((
                                                                AppTab::Tools,
                                                                Some(ToolsSubTab::Files),
                                                            ));
                                                        }
                                                    }
                                                    "apps" => {
                                                        if ui
                                                            .add(win10_btn(
                                                                tr(
                                                                    "➔ Go to Apps",
                                                                    "➔ Ir a Aplicaciones",
                                                                ),
                                                                pal().neutral_btn_bg,
                                                            ))
                                                            .clicked()
                                                        {
                                                            jump_tab = Some((
                                                                AppTab::Tools,
                                                                Some(ToolsSubTab::Apps),
                                                            ));
                                                        }
                                                    }
                                                    "logcat" => {
                                                        if ui
                                                            .add(win10_btn(
                                                                tr(
                                                                    "➔ Go to Logcat",
                                                                    "➔ Ir a Logcat",
                                                                ),
                                                                pal().neutral_btn_bg,
                                                            ))
                                                            .clicked()
                                                        {
                                                            jump_tab = Some((
                                                                AppTab::Tools,
                                                                Some(ToolsSubTab::Logcat),
                                                            ));
                                                        }
                                                    }
                                                    "optimize" => {
                                                        if ui
                                                            .add(win10_btn(
                                                                tr(
                                                                    "➔ Go to Optimization",
                                                                    tr("➔ Go to Optimization", "➔ Ir a Optimización"),
                                                                ),
                                                                pal().neutral_btn_bg,
                                                            ))
                                                            .clicked()
                                                        {
                                                            jump_tab = Some((
                                                                AppTab::Tools,
                                                                Some(ToolsSubTab::Optimize),
                                                            ));
                                                        }
                                                    }
                                                    _ => {}
                                                },
                                            );
                                        });

                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(card.summary)
                                                .size(11.8)
                                                .strong()
                                                .color(accent),
                                        );
                                        ui.add_space(5.0);

                                        ui.spacing_mut().item_spacing.y = 4.0;
                                        for step in card.steps {
                                            ui.label(
                                                RichText::new(*step)
                                                    .size(11.8)
                                                    .color(pal().text),
                                            );
                                        }
                                    });
                            }
                        });

                    // Pie fijo: casilla persistente "No mostrar de nuevo" + botón cerrar
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let chk = ui.checkbox(
                            &mut self.guide_dont_show_on_startup,
                            RichText::new(tr(
                                "Don't show this guide automatically on startup",
                                "No mostrar esta guía automáticamente al abrir el programa",
                            ))
                            .size(11.8)
                            .color(pal().text),
                        );
                        if chk.changed() {
                            save_show_guide_on_startup_pref(!self.guide_dont_show_on_startup);
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(win10_btn(tr("✓ Got it", "✓ Entendido"), pal().win_blue))
                                .clicked()
                            {
                                close_clicked = true;
                            }
                            ui.label(
                                RichText::new(tr(
                                    "You can reopen it anytime in '❓ Guide'",
                                    "Puedes volver a abrirla siempre en '❓ Guía'",
                                ))
                                .size(11.0)
                                .color(pal().muted),
                            );
                        });
                    });
                });

            self.show_guide_window = open && !close_clicked;
            if jump_to_qr {
                self.show_guide_window = false;
                self.open_qr_quick_connect(ctx.clone());
            } else if jump_to_pair11 {
                self.show_guide_window = false;
                self.show_pair_window = true;
            } else if let Some((tab, sub_opt)) = jump_tab {
                self.show_guide_window = false;
                self.active_tab = tab;
                self.engine.set_processes_active(tab == AppTab::Processes);
                if let Some(sub) = sub_opt {
                    self.tools_subtab = sub;
                    if sub == ToolsSubTab::Files && !self.files_loaded_once {
                        self.load_remote_dir(ctx.clone(), self.remote_path.clone());
                    } else if sub == ToolsSubTab::Apps && !self.apps_loaded_once {
                        self.load_installed_apps(ctx.clone());
                    } else if sub == ToolsSubTab::Logcat && !self.logcat_loaded_once {
                        self.load_logcat_snapshot(ctx.clone());
                    }
                } else if tab == AppTab::DeviceInfo
                    && self.device_specs.loaded_for_serial.is_empty()
                {
                    self.request_device_specs(ctx.clone());
                }
                self.show_guide_window = false;
            }
        }

        // 3. Drag & Drop directo sobre la ventana desde el Explorador de Windows
        let use_lan_drop = (self.active_tab == AppTab::Tools
            && self.tools_subtab == ToolsSubTab::Transfer
            && self.lan.get_snapshot().peer.is_some())
            || (!self.engine.get_latest().connected && self.lan.get_snapshot().peer.is_some());
        let hovered = ctx.input(|i| i.raw.hovered_files.clone());
        if !hovered.is_empty() {
            let any_pkg_file = hovered.iter().any(|f| {
                f.path
                    .as_deref()
                    .is_some_and(crate::adb_features::is_apk_or_split_package)
            });
            let any_apk = !use_lan_drop && self.smart_apk_install && any_pkg_file;
            let dest_dir =
                if self.active_tab == AppTab::Tools && self.tools_subtab == ToolsSubTab::Files {
                    self.remote_path.as_str()
                } else {
                    "/sdcard/Download"
                };
            let msg = if use_lan_drop {
                if current_lang() == AppLang::En {
                    format!(
                        "⇄ Direct Wi-Fi Transfer: drop {} file(s) to send to phone without ADB",
                        hovered.len()
                    )
                } else {
                    if is_en() {
                        format!(
                        "⇄ Direct Wi-Fi Transfer: release {} file(s) to send them to the phone without ADB",
                        hovered.len()
                    )
                    } else {
                        format!(
                        "⇄ Transferencia Wi-Fi Directo: suelta {} archivo(s) para enviarlos al móvil sin ADB",
                        hovered.len()
                    )
                    }
                }
            } else if any_apk && hovered.len() == 1 {
                tr(
                    "📦 Smart Install active: drop the package (.APK / .XAPK / .APKS / .APKM) here to install it",
                    "📦 Instalación inteligente activa: suelta el paquete (.APK / .XAPK / .APKS / .APKM) aquí para instalarlo",
                )
                .to_string()
            } else if any_apk {
                if current_lang() == AppLang::En {
                    format!("📦 Drop here: installs APK / Split APK packages and sends the rest to {dest_dir}")
                } else {
                    if is_en() {
                        format!("📦 Drop here: installs APK / Split APKs and sends the rest to {dest_dir}")
                    } else {
                        format!("📦 Suelta aquí: instalará los paquetes APK / Split APKs y enviará el resto a {dest_dir}")
                    }
                }
            } else if !self.smart_apk_install && any_pkg_file {
                if current_lang() == AppLang::En {
                    format!(
                        "📂 Smart APK Install disabled: {} file(s) will be copied to {dest_dir}",
                        hovered.len()
                    )
                } else {
                    if is_en() {
                        format!(
                        "📂 Intelligent Installation APK Disabled: copies {} file(s) to {dest_dir}",
                        hovered.len()
                    )
                    } else {
                        format!(
                        "📂 Instalación inteligente APK desactivada: se copiarán {} archivo(s) a {dest_dir}",
                        hovered.len()
                    )
                    }
                }
            } else if current_lang() == AppLang::En {
                format!(
                    "📂 Drop {} file(s) here to send via ADB Push to {dest_dir}",
                    hovered.len()
                )
            } else {
                if is_en() {
                    format!(
                        "📂 Drop {} file(s) here to send them via ADB Push to {dest_dir}",
                        hovered.len()
                    )
                } else {
                    format!(
                        "📂 Suelta {} archivo(s) aquí para enviarlos por ADB Push a {dest_dir}",
                        hovered.len()
                    )
                }
            };

            let screen = ctx.screen_rect();
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("adb_drag_drop_overlay"),
            ));
            painter.rect_filled(
                screen,
                0.0,
                Color32::from_rgba_unmultiplied(0x0B, 0x10, 0x1B, 175),
            );
            let box_r = Rect::from_center_size(
                screen.center(),
                Vec2::new((screen.width() - 120.0).min(580.0), 130.0),
            );
            painter.rect_filled(box_r, 10.0, pal().card_bg);
            painter.rect_stroke(box_r, 10.0, Stroke::new(2.2_f32, pal().win_blue));
            painter.text(
                box_r.center(),
                egui::Align2::CENTER_CENTER,
                msg,
                FontId::proportional(15.0),
                pal().text,
            );
        }

        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped.is_empty() && !self.busy_action {
            if use_lan_drop {
                let paths: Vec<PathBuf> = dropped.into_iter().filter_map(|df| df.path).collect();
                if !paths.is_empty() {
                    let n = paths.len();
                    self.lan.send_files_to_phone(paths);
                    self.show_toast(
                        if current_lang() == AppLang::En {
                            format!("⇄ Sending {n} file(s) to phone via Direct Wi-Fi...")
                        } else {
                            if is_en() { format!("⇄ Sending {n} file(s) to the phone via Direct Wi-Fi Transfer...") } else { format!("⇄ Enviando {n} archivo(s) al móvil por Wi-Fi Directo...") }
                        },
                        pal().win_green,
                        4000,
                    );
                }
                return;
            }
            let smart_apk = self.smart_apk_install;
            let mut apks: Vec<PathBuf> = Vec::new();
            let mut others: Vec<PathBuf> = Vec::new();
            for df in dropped {
                if let Some(p) = df.path {
                    if smart_apk && crate::adb_features::is_apk_or_split_package(&p) {
                        apks.push(p);
                    } else {
                        others.push(p);
                    }
                }
            }

            if !apks.is_empty() || !others.is_empty() {
                let target_dir = if self.active_tab == AppTab::Tools
                    && self.tools_subtab == ToolsSubTab::Files
                {
                    self.remote_path.clone()
                } else {
                    "/sdcard/Download".to_string()
                };
                let apk_n = apks.len();
                let oth_n = others.len();
                let status_msg = if apk_n > 0 && oth_n == 0 {
                    if is_en() {
                        format!("📦 Installing {apk_n} APK / Split by Drag & Drop...")
                    } else {
                        format!("📦 Instalando {apk_n} paquete(s) APK / Split por Drag & Drop...")
                    }
                } else if apk_n == 0 {
                    if is_en() {
                        format!("📂 Sending {oth_n} element(s) to {target_dir}...")
                    } else {
                        format!("📂 Enviando {oth_n} elemento(s) a {target_dir}...")
                    }
                } else {
                    if is_en() {
                        format!("📦 Installing {apk_n} APK/Split and sending {oth_n} file(s)...")
                    } else {
                        format!("📦 Instalando {apk_n} paquete(s) APK/Split y enviando {oth_n} archivo(s)...")
                    }
                };

                self.busy_action = true;
                self.show_toast(status_msg, pal().win_amber, 0);
                let eng = Arc::clone(&self.engine);
                let tx = self.tx.clone();
                let ctx2 = ctx.clone();
                let refresh_apps = apk_n > 0;
                thread::spawn(move || {
                    let mut ok_all = true;
                    let mut notes: Vec<String> = Vec::new();

                    if !apks.is_empty() {
                        let r = eng.install_packages_batch(&apks, smart_apk);
                        if !r.ok {
                            ok_all = false;
                        }
                        notes.push(r.message);
                    }
                    if !others.is_empty() {
                        let r = eng.push_to_phone(&others, &target_dir);
                        if !r.ok {
                            ok_all = false;
                        }
                        notes.push(r.message);
                    }
                    let summary = notes.join(" · ");
                    let res = if ok_all {
                        ActionResult::ok(summary)
                    } else {
                        ActionResult::err(summary)
                    };
                    if !others.is_empty() {
                        let _ = tx.send(UiEvent::FileOpFinished(res));
                    } else {
                        let _ = tx.send(UiEvent::Toast(res, false));
                    }
                    if refresh_apps {
                        let (a_ok, a_list, a_msg) = eng.list_installed_apps();
                        let _ = tx.send(UiEvent::InstalledAppsLoaded(a_ok, a_list, a_msg));
                    }
                    ctx2.request_repaint();
                });
            }
        }

        // 5) Modal de Registro de Errores y Diagnóstico
        if self.show_error_log_window {
            let mut open = self.show_error_log_window;
            egui::Window::new(tr(
                "⚠ Error log & diagnostics",
                "⚠ Registro de errores y diagnóstico",
            ))
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(680.0)
                .default_height(420.0)
                .show(ctx, |ui| {
                    let entries = self.engine.get_error_log();
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(if current_lang() == AppLang::En {
                                format!("{} logged event(s)", entries.len())
                            } else {
                                if is_en() { format!("{} event(s) logged", entries.len()) } else { format!("{} evento(s) registrado(s)", entries.len()) }
                            })
                                .size(11.5)
                                .strong()
                                .color(if entries.is_empty() {
                                    pal().win_green
                                } else {
                                    pal().win_amber
                                }),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.error_log_filter)
                                .desired_width(210.0)
                                .hint_text(tr(
                                    "Filter by module or error...",
                                    "Filtrar por módulo o error...",
                                )),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    !entries.is_empty(),
                                    win10_btn(tr("🧹 Clear", "🧹 Limpiar"), pal().neutral_btn_bg),
                                )
                                .clicked()
                            {
                                self.engine.clear_error_log();
                            }
                            if ui
                                .add_enabled(
                                    !entries.is_empty(),
                                    win10_btn(tr("📋 Copy all", "📋 Copiar todo"), pal().win_blue),
                                )
                                .clicked()
                            {
                                let dump: String = entries
                                    .iter()
                                    .map(|e| format!("[{}] [{}] {}", e.timestamp, e.source, e.message))
                                    .collect::<Vec<_>>()
                                    .join("\n");
                                ui.ctx().copy_text(dump);
                                self.show_toast(
                                    tr(
                                        "Error log copied to clipboard.",
                                        "Registro de errores copiado al portapapeles.",
                                    ),
                                    pal().win_green,
                                    3000,
                                );
                            }
                        });
                    });

                    ui.add_space(6.0);
                    let q = self.error_log_filter.trim().to_ascii_lowercase();
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if entries.is_empty() {
                                ui.add_space(24.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new(tr(
                                            "✅ No errors logged in this session.",
                                            "✅ Sin errores registrados en esta sesión.",
                                        ))
                                        .size(13.0)
                                        .strong()
                                        .color(pal().win_green),
                                    );
                                    ui.label(
                                        RichText::new(tr(
                                            "ADB command failures, timeouts, or incompatible OEM responses will appear here.",
                                            "Aquí aparecerán fallos de comandos ADB, timeouts o respuestas incompatibles del fabricante.",
                                        ))
                                        .size(11.2)
                                        .color(pal().muted),
                                    );
                                });
                            } else {
                                for entry in entries.iter().rev() {
                                    if !q.is_empty()
                                        && !entry.source.to_ascii_lowercase().contains(&q)
                                        && !entry.message.to_ascii_lowercase().contains(&q)
                                    {
                                        continue;
                                    }
                                    Frame::none()
                                        .fill(pal().card_alt)
                                        .stroke(Stroke::new(1.0_f32, pal().border))
                                        .rounding(Rounding::same(6.0))
                                        .inner_margin(Margin::symmetric(8.0, 5.0))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(&entry.timestamp)
                                                        .size(10.5)
                                                        .monospace()
                                                        .color(pal().muted),
                                                );
                                                pill_badge(
                                                    ui,
                                                    &entry.source,
                                                    pal().card_bg,
                                                    pal().win_amber,
                                                    pal().win_amber,
                                                );
                                            });
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(&entry.message)
                                                        .size(11.3)
                                                        .color(pal().text),
                                                )
                                                .wrap(),
                                            );
                                        });
                                    ui.add_space(4.0);
                                }
                            }
                        });
                });
            self.show_error_log_window = open;
        }
    }

    // ==================== SUB-PESTAÑA: GESTOR DE APLICACIONES (APKs) ====================
    #[allow(dead_code)]
    pub(super) fn render_apps_subtab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if !self.apps_loaded_once && !self.apps_busy {
            self.load_installed_apps(ctx.clone());
        }

        Frame::none()
            .fill(pal().card_bg)
            .stroke(Stroke::new(1.0_f32, pal().border))
            .rounding(Rounding::same(5.0))
            .inner_margin(Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("🔍 Buscar:").size(12.0).color(pal().muted));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.apps_filter)
                            .desired_width(210.0)
                            .hint_text("Nombre o paquete (ej. whatsapp, xiaomi)..."),
                    );
                    if !self.apps_filter.is_empty()
                        && ui.add(win10_btn("✕", pal().neutral_btn_bg)).clicked()
                    {
                        self.apps_filter.clear();
                    }

                    ui.add_space(6.0);
                    for (code, lbl) in [
                        (0_u8, "👤 Usuario"),
                        (1_u8, "⚙ Sistema"),
                        (2_u8, "⏸ Deshabilitadas"),
                        (3_u8, "📋 Todas"),
                    ] {
                        let sel = self.apps_scope_filter == code;
                        if compact_seg_btn(ui, lbl, sel, pal().win_blue, 74.0) {
                            self.apps_scope_filter = code;
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                !self.apps_busy,
                                win10_btn("↻ Recargar", pal().neutral_btn_bg),
                            )
                            .clicked()
                        {
                            self.load_installed_apps(ctx.clone());
                        }

                        if ui
                            .add_enabled(
                                !self.busy_action,
                                win10_btn("📥 Instalar APK / Split...", pal().win_blue),
                            )
                            .on_hover_text(
                                "Selecciona paquetes .APK, .XAPK, .APKS, .APKM o varios splits (base.apk + split_*.apk) para instalarlos",
                            )
                            .clicked()
                        {
                            if let Some(apk_files) = rfd::FileDialog::new()
                                .add_filter(
                                    "Paquetes Android (APK / Split)",
                                    &["apk", "xapk", "apks", "apkm"],
                                )
                                .pick_files()
                            {
                                let tx2 = self.tx.clone();
                                let ctx2 = ctx.clone();
                                let smart = self.smart_apk_install;
                                self.spawn_action(
                                    ctx.clone(),
                                    "📦 Instalando paquete(s) APK / Split en el dispositivo...",
                                    move |e| {
                                        let r = e.install_packages_batch(&apk_files, smart);
                                        if r.ok {
                                            let (ok, list, msg) = e.list_installed_apps();
                                            let _ = tx2.send(UiEvent::InstalledAppsLoaded(
                                                ok, list, msg,
                                            ));
                                            ctx2.request_repaint();
                                        }
                                        r
                                    },
                                );
                            }
                        }

                        if ui
                            .checkbox(
                                &mut self.smart_apk_install,
                                RichText::new("Instalación inteligente APK")
                                    .size(11.5)
                                    .strong()
                                    .color(pal().text),
                            )
                            .on_hover_text(
                                "Activada: auto-instala paquetes .APK, .XAPK, .APKS, .APKM y Split APKs al arrastrarlos a la ventana y concede permisos automáticamente (-r -d -g con fallback seguro).\n\
                                 Desactivada: al arrastrar un paquete solo se transfiere como archivo sin instalar y el instalador manual usa modo estándar (-r).",
                            )
                            .changed()
                        {
                            save_smart_apk_pref(self.smart_apk_install);
                            let msg = if self.smart_apk_install {
                                "✅ Instalación inteligente de APKs activada (preferencia guardada)."
                            } else {
                                "⏸ Instalación inteligente de APKs desactivada (preferencia guardada)."
                            };
                            self.show_toast(msg, pal().win_blue, 3500);
                        }
                    });
                });
            });

        ui.add_space(6.0);

        let q = self.apps_filter.trim().to_ascii_lowercase();
        let filtered: Vec<InstalledAppItem> = self
            .installed_apps
            .iter()
            .filter(|a| match self.apps_scope_filter {
                0 => !a.is_system,
                1 => a.is_system,
                2 => !a.enabled,
                _ => true,
            })
            .filter(|a| {
                q.is_empty()
                    || a.friendly_name.to_ascii_lowercase().contains(&q)
                    || a.package.to_ascii_lowercase().contains(&q)
            })
            .cloned()
            .collect();

        Frame::none()
            .fill(pal().card_bg)
            .stroke(Stroke::new(1.0_f32, pal().border))
            .rounding(Rounding::same(5.0))
            .inner_margin(Margin::same(10.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "Mostrando {} de {} paquetes instalados",
                            filtered.len(),
                            self.installed_apps.len()
                        ))
                        .size(11.5)
                        .strong()
                        .color(pal().muted),
                    );
                    if self.apps_busy {
                        ui.spinner();
                        ui.label(
                            RichText::new("Consultando paquetes vía ADB...")
                                .size(11.5)
                                .color(pal().win_amber),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("💡 Consejo: también puedes arrastrar cualquier .APK desde Windows sobre la app.")
                                .size(11.0)
                                .color(pal().muted),
                        );
                    });
                });
                ui.add_space(6.0);

                let avail_h = ui.available_height().max(180.0);
                let avail_w = ui.available_width().max(400.0);
                let actions_w = 320.0;
                let state_w = 135.0;
                let name_w = 175.0;
                let pkg_w = (avail_w - actions_w - state_w - name_w - 36.0).max(150.0);

                TableBuilder::new(ui)
                    .id_salt("installed_apps_table")
                    .striped(true)
                    .cell_layout(Layout::left_to_right(Align::Center))
                    .min_scrolled_height(140.0)
                    .max_scroll_height(avail_h)
                    .column(Column::exact(name_w))
                    .column(Column::exact(pkg_w))
                    .column(Column::exact(state_w))
                    .column(Column::exact(actions_w))
                    .header(26.0, |mut header| {
                        for h in ["Aplicación", "Nombre del Paquete", "Tipo / Estado", "Acciones"] {
                            header.col(|ui| {
                                ui.label(RichText::new(h).size(11.5).strong().color(pal().muted));
                            });
                        }
                    })
                    .body(|body| {
                        body.rows(30.0, filtered.len(), |mut row| {
                            let item = &filtered[row.index()];
                            row.col(|ui| {
                                let icon = if item.is_system { "⚙" } else { "📦" };
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!("{icon} {}", item.friendly_name))
                                            .size(12.0)
                                            .strong()
                                            .color(pal().text),
                                    )
                                    .truncate(),
                                );
                            });
                            row.col(|ui| {
                                if ui
                                    .add(
                                        egui::Label::new(
                                            RichText::new(&item.package)
                                                .size(11.3)
                                                .color(pal().muted),
                                        )
                                        .truncate()
                                        .sense(Sense::click()),
                                    )
                                    .on_hover_text(format!(
                                        "Ruta APK: {}\n(Clic para copiar nombre del paquete)",
                                        item.apk_path
                                    ))
                                    .clicked()
                                {
                                    ctx.copy_text(item.package.clone());
                                    self.show_toast(
                                        format!("📋 Copiado al portapapeles: {}", item.package),
                                        pal().win_blue,
                                        2500,
                                    );
                                }
                            });
                            row.col(|ui| {
                                if item.protected {
                                    pill_badge(
                                        ui,
                                        "🛡 Protegida",
                                        pal().card_alt,
                                        pal().win_amber,
                                        pal().win_amber,
                                    );
                                } else if !item.enabled {
                                    pill_badge(
                                        ui,
                                        "⏸ Inactiva",
                                        pal().card_alt,
                                        pal().border,
                                        pal().muted,
                                    );
                                } else if item.is_system {
                                    pill_badge(
                                        ui,
                                        "Sistema",
                                        pal().card_alt,
                                        pal().border,
                                        pal().muted,
                                    );
                                } else {
                                    pill_badge(
                                        ui,
                                        "Activa",
                                        pal().card_alt,
                                        pal().win_green,
                                        pal().win_green,
                                    );
                                }
                            });
                            row.col(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                if ui
                                    .add_enabled(
                                        !self.busy_action && item.enabled,
                                        win10_btn("▶ Abrir", pal().neutral_btn_bg),
                                    )
                                    .clicked()
                                {
                                    let pkg = item.package.clone();
                                    self.spawn_action(
                                        ctx.clone(),
                                        &format!("▶ Abriendo {pkg}..."),
                                        move |e| e.launch_app_package(&pkg),
                                    );
                                }

                                if ui
                                    .add_enabled(
                                        !self.busy_action,
                                        win10_btn("💾 Backup", pal().win_teal),
                                    )
                                    .on_hover_text("Respaldar app en tu PC (.APK único o paquete .APKS completo si usa Split APKs)")
                                    .clicked()
                                {
                                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                        let pkg = item.package.clone();
                                        self.spawn_action(
                                            ctx.clone(),
                                            &format!("💾 Extrayendo paquete APK / Splits de {pkg}..."),
                                            move |e| e.backup_apk_to_pc(&pkg, &folder),
                                        );
                                    }
                                }

                                let toggle_lbl = if item.enabled {
                                    "⏸ Deshab."
                                } else {
                                    "✅ Habil."
                                };
                                if ui
                                    .add_enabled(
                                        !self.busy_action && (!item.protected || !item.enabled),
                                        win10_btn(toggle_lbl, pal().neutral_btn_bg),
                                    )
                                    .on_hover_text(if item.protected {
                                        "Paquete esencial de Android protegido"
                                    } else {
                                        "Congelar / reactivar paquete sin borrar tus datos"
                                    })
                                    .clicked()
                                {
                                    let pkg = item.package.clone();
                                    let next_en = !item.enabled;
                                    let tx2 = self.tx.clone();
                                    let ctx2 = ctx.clone();
                                    self.spawn_action(
                                        ctx.clone(),
                                        &format!("Actualizando estado de {pkg}..."),
                                        move |e| {
                                            let r = e.set_package_enabled(&pkg, next_en);
                                            if r.ok {
                                                let (ok, list, msg) = e.list_installed_apps();
                                                let _ = tx2.send(UiEvent::InstalledAppsLoaded(
                                                    ok, list, msg,
                                                ));
                                                ctx2.request_repaint();
                                            }
                                            r
                                        },
                                    );
                                }

                                let is_confirming = self
                                    .apps_confirm_uninstall
                                    .as_deref()
                                    == Some(item.package.as_str());
                                let del_lbl = if is_confirming {
                                    "⚠ ¿Seguro?"
                                } else {
                                    "🗑 Quitar"
                                };
                                let del_col = if is_confirming {
                                    pal().win_red
                                } else {
                                    pal().danger_btn
                                };
                                if ui
                                    .add_enabled(
                                        !self.busy_action && !item.protected,
                                        win10_btn(del_lbl, del_col),
                                    )
                                    .on_hover_text(if is_confirming {
                                        "Haz clic de nuevo para confirmar la desinstalación"
                                    } else {
                                        "Desinstalar paquete para el usuario actual (doble clic de seguridad)"
                                    })
                                    .clicked()
                                {
                                    if is_confirming {
                                        self.apps_confirm_uninstall = None;
                                        let pkg = item.package.clone();
                                        let tx2 = self.tx.clone();
                                        let ctx2 = ctx.clone();
                                        self.spawn_action(
                                            ctx.clone(),
                                            &format!("🗑 Desinstalando {pkg}..."),
                                            move |e| {
                                                let r = e.uninstall_package_user0(&pkg);
                                                if r.ok {
                                                    let (ok, list, msg) = e.list_installed_apps();
                                                    let _ = tx2.send(
                                                        UiEvent::InstalledAppsLoaded(ok, list, msg),
                                                    );
                                                    ctx2.request_repaint();
                                                }
                                                r
                                            },
                                        );
                                    } else {
                                        self.apps_confirm_uninstall = Some(item.package.clone());
                                    }
                                }
                            });
                        });
                    });
            });
    }

    // ==================== SUB-PESTAÑA: VISOR LOGCAT / DETECTOR DE CRASHES ====================
    #[allow(dead_code)]
    pub(super) fn render_logcat_subtab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if !self.logcat_loaded_once && !self.logcat_busy {
            self.load_logcat_snapshot(ctx.clone());
        } else if self.logcat_auto_refresh
            && !self.logcat_busy
            && self.last_logcat_poll.elapsed() >= Duration::from_millis(2500)
        {
            self.load_logcat_snapshot(ctx.clone());
        }

        Frame::none()
            .fill(pal().card_bg)
            .stroke(Stroke::new(1.0_f32, pal().border))
            .rounding(Rounding::same(5.0))
            .inner_margin(Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("🔎 Filtrar:").size(12.0).color(pal().muted));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.logcat_filter)
                            .desired_width(195.0)
                            .hint_text("Tag, PID, paquete o excepción..."),
                    );

                    for (lvl_code, lbl, col) in [
                        (0_u8, "Todos", pal().win_blue),
                        (1_u8, "💥 Crashes", pal().win_red),
                        (2_u8, "E · Error", pal().rust_orange),
                        (3_u8, "W · Warn", pal().win_amber),
                    ] {
                        let sel = self.logcat_level_filter == lvl_code;
                        if compact_seg_btn(ui, lbl, sel, col, 68.0) {
                            self.logcat_level_filter = lvl_code;
                        }
                    }

                    if ui
                        .checkbox(
                            &mut self.logcat_crashes_only,
                            RichText::new("Buffer Crash/Error")
                                .size(11.5)
                                .color(pal().text),
                        )
                        .changed()
                    {
                        self.load_logcat_snapshot(ctx.clone());
                    }

                    ui.checkbox(
                        &mut self.logcat_auto_refresh,
                        RichText::new("🔄 Auto (2.5s)")
                            .size(11.5)
                            .color(pal().win_teal),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                !self.busy_action,
                                win10_btn("🧹 Limpiar", pal().neutral_btn_bg),
                            )
                            .on_hover_text(
                                "Vaciar el buffer logcat del dispositivo (adb logcat -c)",
                            )
                            .clicked()
                        {
                            let tx2 = self.tx.clone();
                            let ctx2 = ctx.clone();
                            let crashes_only = self.logcat_crashes_only;
                            self.spawn_action(
                                ctx.clone(),
                                "🧹 Limpiando buffer logcat...",
                                move |e| {
                                    let r = e.clear_logcat_buffer();
                                    let (ok, entries, cr, msg) =
                                        e.fetch_logcat_snapshot(300, crashes_only);
                                    let _ = tx2.send(UiEvent::LogcatLoaded(ok, entries, cr, msg));
                                    ctx2.request_repaint();
                                    r
                                },
                            );
                        }

                        if ui
                            .add_enabled(
                                !self.logcat_entries.is_empty(),
                                win10_btn("💾 Exportar .log", pal().win_teal),
                            )
                            .clicked()
                        {
                            if let Some(save_path) = rfd::FileDialog::new()
                                .set_file_name("logcat_diagnostico.log")
                                .add_filter("Log de texto", &["log", "txt"])
                                .save_file()
                            {
                                let mut buf = String::with_capacity(self.logcat_entries.len() * 96);
                                for e in &self.logcat_entries {
                                    buf.push_str(&format!(
                                        "{} {} [{}/{}] (PID {}): {}\n",
                                        e.timestamp,
                                        if e.is_crash { "[CRASH]" } else { "       " },
                                        e.level,
                                        e.tag,
                                        e.pid,
                                        e.message
                                    ));
                                }
                                match std::fs::write(&save_path, buf) {
                                    Ok(_) => {
                                        let p_str = save_path.to_string_lossy().to_string();
                                        let _ = open_in_explorer(&p_str);
                                        self.show_toast(
                                            format!("💾 Log exportado en {p_str}"),
                                            pal().win_green,
                                            4500,
                                        );
                                    }
                                    Err(err) => {
                                        self.show_toast(
                                            format!("Error al guardar archivo: {err}"),
                                            pal().win_red,
                                            4500,
                                        );
                                    }
                                }
                            }
                        }

                        if ui
                            .add_enabled(!self.logcat_busy, win10_btn("↻ Capturar", pal().win_blue))
                            .clicked()
                        {
                            self.load_logcat_snapshot(ctx.clone());
                        }
                    });
                });
            });

        ui.add_space(6.0);

        let q = self.logcat_filter.trim().to_ascii_lowercase();
        let row_indices: Vec<usize> = self
            .logcat_entries
            .iter()
            .enumerate()
            .filter(|(_, e)| match self.logcat_level_filter {
                1 => e.is_crash || e.level == 'F',
                2 => e.is_crash || e.level == 'E' || e.level == 'F',
                3 => e.is_crash || e.level == 'W' || e.level == 'E' || e.level == 'F',
                _ => true,
            })
            .filter(|(_, e)| {
                q.is_empty()
                    || e.tag.to_ascii_lowercase().contains(&q)
                    || e.message.to_ascii_lowercase().contains(&q)
                    || e.pid.contains(&q)
            })
            .map(|(idx, _)| idx)
            .collect();

        let mut copied_toast = false;

        Frame::none()
            .fill(pal().card_bg)
            .stroke(Stroke::new(1.0_f32, pal().border))
            .rounding(Rounding::same(5.0))
            .inner_margin(Margin::same(10.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let crash_col = if self.logcat_crash_count > 0 {
                        pal().win_red
                    } else {
                        pal().win_green
                    };
                    pill_badge(
                        ui,
                        &format!("💥 {} crashes / fatales", self.logcat_crash_count),
                        pal().card_alt,
                        crash_col,
                        crash_col,
                    );
                    ui.label(
                        RichText::new(format!(
                            "· {} líneas visibles (de {} capturadas) · Clic en cualquier fila para copiarla",
                            row_indices.len(),
                            self.logcat_entries.len()
                        ))
                        .size(11.3)
                        .color(pal().muted),
                    );
                    if self.logcat_busy {
                        ui.spinner();
                    }
                });
                ui.add_space(6.0);

                let avail_h = ui.available_height().max(180.0);
                let avail_w = ui.available_width().max(400.0);
                let ts_w = 128.0;
                let lvl_w = 42.0;
                let pid_w = 58.0;
                let tag_w = 155.0;
                let msg_w = (avail_w - ts_w - lvl_w - pid_w - tag_w - 38.0).max(200.0);

                TableBuilder::new(ui)
                    .id_salt("logcat_viewer_table")
                    .striped(true)
                    .stick_to_bottom(true)
                    .cell_layout(Layout::left_to_right(Align::Center))
                    .min_scrolled_height(140.0)
                    .max_scroll_height(avail_h)
                    .column(Column::exact(ts_w))
                    .column(Column::exact(lvl_w))
                    .column(Column::exact(pid_w))
                    .column(Column::exact(tag_w))
                    .column(Column::exact(msg_w))
                    .header(24.0, |mut header| {
                        for h in ["Marca temporal", "Niv.", "PID", "Etiqueta (Tag)", "Mensaje / Traza"] {
                            header.col(|ui| {
                                ui.label(RichText::new(h).size(11.3).strong().color(pal().muted));
                            });
                        }
                    })
                    .body(|body| {
                        body.rows(24.0, row_indices.len(), |mut row| {
                            let e = &self.logcat_entries[row_indices[row.index()]];
                            let lvl_col = if e.is_crash || e.level == 'F' {
                                pal().win_red
                            } else {
                                match e.level {
                                    'E' => pal().rust_orange,
                                    'W' => pal().win_amber,
                                    'I' => pal().win_blue,
                                    _ => pal().muted,
                                }
                            };
                            row.col(|ui| {
                                ui.label(
                                    RichText::new(&e.timestamp)
                                        .monospace()
                                        .size(10.8)
                                        .color(pal().muted),
                                );
                            });
                            row.col(|ui| {
                                let badge = if e.is_crash {
                                    "💥F".to_string()
                                } else {
                                    e.level.to_string()
                                };
                                ui.label(
                                    RichText::new(badge)
                                        .monospace()
                                        .size(11.0)
                                        .strong()
                                        .color(lvl_col),
                                );
                            });
                            row.col(|ui| {
                                ui.label(
                                    RichText::new(&e.pid)
                                        .monospace()
                                        .size(10.8)
                                        .color(pal().muted),
                                );
                            });
                            row.col(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&e.tag)
                                            .size(11.2)
                                            .strong()
                                            .color(lvl_col),
                                    )
                                    .truncate(),
                                );
                            });
                            row.col(|ui| {
                                let msg_col = if e.is_crash || e.level == 'E' || e.level == 'F' {
                                    lvl_col
                                } else {
                                    pal().text
                                };
                                if ui
                                    .add(
                                        egui::Label::new(
                                            RichText::new(&e.message)
                                                .monospace()
                                                .size(11.0)
                                                .color(msg_col),
                                        )
                                        .truncate()
                                        .sense(Sense::click()),
                                    )
                                    .on_hover_text(format!(
                                        "{}\n\n(Clic para copiar línea completa)",
                                        e.message
                                    ))
                                    .clicked()
                                {
                                    ctx.copy_text(format!(
                                        "{} {}/{}({}): {}",
                                        e.timestamp, e.level, e.tag, e.pid, e.message
                                    ));
                                    copied_toast = true;
                                }
                            });
                        });
                    });
            });

        if copied_toast {
            self.show_toast(
                "📋 Línea de Logcat copiada al portapapeles.",
                pal().win_blue,
                2500,
            );
        }
    }
}
