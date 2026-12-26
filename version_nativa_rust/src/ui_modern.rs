use super::*;

pub(super) fn tint(c: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha)
}

pub(super) fn studio_card() -> Frame {
    Frame::none()
        .fill(pal().card_bg)
        .stroke(Stroke::new(1.0_f32, pal().border))
        .rounding(Rounding::same(12.0))
        .inner_margin(Margin::same(13.0))
}

pub(super) fn studio_card_accent(accent: Color32) -> Frame {
    Frame::none()
        .fill(pal().card_bg)
        .stroke(Stroke::new(
            1.0_f32,
            tint(accent, if pal().is_light { 130 } else { 115 }),
        ))
        .rounding(Rounding::same(12.0))
        .inner_margin(Margin::same(13.0))
}

pub(super) fn studio_subcard() -> Frame {
    Frame::none()
        .fill(pal().card_alt)
        .stroke(Stroke::new(1.0_f32, pal().border))
        .rounding(Rounding::same(10.0))
        .inner_margin(Margin::symmetric(11.0, 9.0))
}

pub(super) fn studio_btn(text: &str, fill: Color32) -> egui::Button<'_> {
    let p = pal();
    let is_neutral = fill == p.neutral_btn_bg || fill == p.card_alt || fill == p.card_bg;
    let fg = if is_neutral {
        p.neutral_btn_fg
    } else {
        Color32::WHITE
    };
    let stroke_col = if is_neutral {
        p.border_hi
    } else {
        tint(Color32::WHITE, if p.is_light { 45 } else { 70 })
    };
    egui::Button::new(RichText::new(text).size(12.0).strong().color(fg))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, stroke_col))
        .rounding(Rounding::same(8.0))
        .min_size(Vec2::new(0.0, 28.0))
}

pub(super) fn studio_pill_toggle(text: &str, active: bool, accent: Color32) -> egui::Button<'_> {
    let p = pal();
    let (fill, fg, border) = if active {
        (
            tint(accent, if p.is_light { 36 } else { 56 }),
            if p.is_light { accent } else { Color32::WHITE },
            accent,
        )
    } else {
        (p.card_alt, p.muted, p.border)
    };
    egui::Button::new(RichText::new(text).size(11.6).strong().color(fg))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .rounding(Rounding::same(99.0))
        .min_size(Vec2::new(0.0, 26.0))
}

pub(super) fn studio_chip(ui: &mut egui::Ui, text: &str, accent: Color32) {
    let p = pal();
    let bg = tint(accent, if p.is_light { 26 } else { 40 });
    let brd = tint(accent, if p.is_light { 120 } else { 110 });
    Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, brd))
        .rounding(Rounding::same(99.0))
        .inner_margin(Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.8).strong().color(accent));
        });
}

pub(super) fn paint_smooth_bar(ui: &mut egui::Ui, height: f32, pct: f32, accent: Color32) {
    let w = ui.available_width().max(24.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, height), Sense::hover());
    let r = height * 0.5;
    ui.painter().rect_filled(rect, r, pal().card_alt);
    ui.painter()
        .rect_stroke(rect, r, Stroke::new(1.0_f32, pal().border));
    let fw = (rect.width() * (pct.clamp(0.0, 100.0) / 100.0)).max(0.0);
    if fw > 1.5 {
        let frect = Rect::from_min_size(rect.min, Vec2::new(fw, rect.height()));
        ui.painter().rect_filled(frect, r, accent);
    }
}

pub(super) fn studio_section_title(
    ui: &mut egui::Ui,
    icon_title: &str,
    subtitle: &str,
    accent: Color32,
) {
    ui.horizontal(|ui| {
        let (dot_r, _) = ui.allocate_exact_size(Vec2::new(8.0, 18.0), Sense::hover());
        ui.painter().rect_filled(
            Rect::from_center_size(dot_r.center(), Vec2::new(4.0, 15.0)),
            2.0,
            accent,
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.add(
                egui::Label::new(
                    RichText::new(icon_title)
                        .size(13.0)
                        .strong()
                        .color(pal().text),
                )
                .wrap(),
            );
            if !subtitle.is_empty() {
                ui.add(
                    egui::Label::new(RichText::new(subtitle).size(11.0).color(pal().muted)).wrap(),
                );
            }
        });
    });
}

pub(super) fn short_feature_name(raw: &str) -> String {
    let mut result = raw.to_string();
    for prefix in ["android.hardware.", "android.software.", "com.google."] {
        if let Some(rest) = result.strip_prefix(prefix) {
            result = rest.to_string();
            break;
        }
    }
    result = result.replace(['.', '_'], " ");
    if result.chars().count() > 26 {
        result = result.chars().take(25).collect::<String>() + "…";
    }
    result
}

impl MonitorApp {
    pub(super) fn switch_main_tab(&mut self, ctx: &egui::Context, tab: AppTab) {
        self.active_tab = tab;
        self.engine.set_processes_active(tab == AppTab::Processes);
        if tab == AppTab::Tools
            && self.tools_subtab == ToolsSubTab::Files
            && !self.files_loaded_once
        {
            self.load_remote_dir(ctx.clone(), self.remote_path.clone());
        } else if tab == AppTab::Tools
            && self.tools_subtab == ToolsSubTab::Apps
            && !self.apps_loaded_once
        {
            self.load_installed_apps(ctx.clone());
        } else if tab == AppTab::Tools
            && self.tools_subtab == ToolsSubTab::Logcat
            && !self.logcat_loaded_once
        {
            self.load_logcat_snapshot(ctx.clone());
        } else if tab == AppTab::DeviceInfo && self.device_specs.loaded_for_serial.is_empty() {
            self.request_device_specs(ctx.clone());
        }
    }

    pub(super) fn switch_tools_subtab(&mut self, ctx: &egui::Context, sub: ToolsSubTab) {
        self.active_tab = AppTab::Tools;
        self.tools_subtab = sub;
        self.engine.set_processes_active(false);
        match sub {
            ToolsSubTab::Transfer => {
                self.lan.send_discovery_burst();
                self.lan.refresh_phone_shared_files();
            }
            ToolsSubTab::Files if !self.files_loaded_once => {
                self.load_remote_dir(ctx.clone(), self.remote_path.clone());
            }
            ToolsSubTab::Apps if !self.apps_loaded_once => {
                self.load_installed_apps(ctx.clone());
            }
            ToolsSubTab::Logcat if !self.logcat_loaded_once => {
                self.load_logcat_snapshot(ctx.clone());
            }
            ToolsSubTab::Optimize if !self.standby_loaded_once && !self.standby_busy => {
                self.load_standby_apps(ctx.clone());
            }
            _ => {}
        }
    }

    // ==================== SHELL PRINCIPAL STUDIO ====================
    pub(super) fn render_modern_shell(&mut self, ctx: &egui::Context, stats: &PhoneStats) {
        // 1. Barra de título y comando unificada (frameless)
        egui::TopBottomPanel::top("studio_top_bar")
            .frame(
                Frame::none()
                    .fill(pal().surface)
                    .stroke(Stroke::new(1.0_f32, pal().border))
                    .inner_margin(Margin::symmetric(14.0, 7.0)),
            )
            .show(ctx, |ui| {
                self.render_modern_topbar(ui, ctx, stats);
            });

        // 2. Barra inferior compacta con conexión rápida IP y estado en vivo
        egui::TopBottomPanel::bottom("studio_status_dock")
            .frame(
                Frame::none()
                    .fill(pal().surface)
                    .stroke(Stroke::new(1.0_f32, pal().border))
                    .inner_margin(Margin::symmetric(14.0, 5.0)),
            )
            .show(ctx, |ui| {
                self.render_modern_bottom_bar(ui, ctx, stats);
            });

        // 3. Riel lateral izquierdo de navegación + salud + acciones rápidas
        egui::SidePanel::left("studio_left_rail")
            .resizable(false)
            .exact_width(214.0)
            .frame(
                Frame::none()
                    .fill(pal().surface)
                    .stroke(Stroke::new(1.0_f32, pal().border))
                    .inner_margin(Margin::symmetric(11.0, 11.0)),
            )
            .show(ctx, |ui| {
                self.render_modern_sidebar(ui, ctx, stats);
            });

        // 4. Lienzo central moderno
        egui::CentralPanel::default()
            .frame(
                Frame::central_panel(&ctx.style())
                    .fill(pal().bg)
                    .inner_margin(Margin::same(14.0)),
            )
            .show(ctx, |ui| {
                self.render_alert_banner_if_any(ui);
                match self.active_tab {
                    AppTab::Processes => self.render_modern_processes_tab(ui, ctx, stats),
                    AppTab::Performance => self.render_modern_performance_tab(ui, ctx, stats),
                    AppTab::DeviceInfo => self.render_modern_device_tab(ui, ctx, stats),
                    AppTab::Tools => self.render_modern_tools_tab(ui, ctx, stats),
                }
            });
    }

    fn render_modern_topbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, stats: &PhoneStats) {
        let mut controls_left_x = ui.max_rect().right();
        let row = ui.horizontal(|ui| {
            if let Some(icon_tex) = &self.app_icon_texture {
                ui.add(egui::Image::new((icon_tex.id(), Vec2::new(22.0, 22.0))).rounding(5.0));
            }
            ui.label(
                RichText::new("Phone Task Manager")
                    .size(15.0)
                    .strong()
                    .color(pal().text),
            );
            Frame::none()
                .fill(Color32::from_rgb(0xF9, 0x73, 0x16))
                .rounding(Rounding::same(99.0))
                .inner_margin(Margin::symmetric(9.0, 3.0))
                .show(ui, |ui| {
                    ui.label(RichText::new("Beta 0.7.1").size(10.8).strong().color(Color32::WHITE));
                });

            let top_total_w = ui.available_width();
            if top_total_w > 1120.0 {
                if stats.connected {
                    let conn_elapsed = if stats.serial.starts_with("lan:") {
                        self.lan.get_connected_duration_str()
                    } else {
                        self.engine.get_connected_duration_str()
                    };
                    let chip_txt = if top_total_w >= 1380.0 {
                        format!("● {} · {} ({conn_elapsed})", stats.model, stats.transport)
                    } else {
                        format!("● {} ({conn_elapsed})", stats.transport)
                    };
                    studio_chip(ui, &chip_txt, pal().win_green);
                } else {
                    studio_chip(ui, tr("◌ No device", "◌ Sin dispositivo"), pal().win_red);
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                self.render_window_caption_buttons(ui, ctx);
                ui.separator();

                let alert_on = self.alert_temp_enabled || self.alert_bat_enabled;
                let alert_col = if self.active_alert_banner.is_some() {
                    pal().win_red
                } else if alert_on {
                    pal().win_teal
                } else {
                    pal().neutral_btn_bg
                };
                if ui
                    .add(studio_btn("🔔", alert_col))
                    .on_hover_text(tr(
                        "Smart temperature & charging alerts",
                        "Alertas inteligentes de temperatura y carga",
                    ))
                    .clicked()
                {
                    self.show_alerts_window = !self.show_alerts_window;
                }

                // Selector rápido de idioma (English / Español)
                let cur_lang = current_lang();
                if ui
                    .add(studio_btn(cur_lang.short_label(), pal().neutral_btn_bg))
                    .on_hover_text(tr(
                        "Switch language: English / Español",
                        "Cambiar idioma: English / Español",
                    ))
                    .clicked()
                {
                    let next = cur_lang.toggle();
                    set_current_lang(next);
                    save_lang_pref(next);
                }

                if ui
                    .add(studio_btn(
                        tr("❓ Guide", "❓ Guía"),
                        if self.show_guide_window {
                            pal().win_blue
                        } else {
                            pal().neutral_btn_bg
                        },
                    ))
                    .on_hover_text(tr(
                        "Quick start guide & interactive manual",
                        "Guía paso a paso y manual interactivo",
                    ))
                    .clicked()
                {
                    self.show_guide_window = !self.show_guide_window;
                }

                // Selector de Tema (incluye regreso instantáneo a UI Clásica)
                let cur_theme = self.theme;
                let mut picked_theme = cur_theme;
                egui::ComboBox::from_id_salt("modern_theme_combo")
                    .width(142.0)
                    .selected_text(cur_theme.label())
                    .show_ui(ui, |ui| {
                        for t in AppTheme::ALL {
                            ui.selectable_value(&mut picked_theme, t, t.label());
                        }
                    });
                if picked_theme != cur_theme {
                    self.set_theme(ctx, picked_theme);
                }

                ui.separator();

                // Cápsulas rápidas de conexión inalámbrica
                let lan_snap = self.lan.get_snapshot();
                let simple_lbl = if lan_snap.peer.is_some() {
                    tr("⚡ Direct Wi-Fi ✓", "⚡ Wi-Fi Directo ✓").to_string()
                } else if !lan_snap.discovered.is_empty() {
                    format!(
                        "{} ({})",
                        tr("⚡ Connect", "⚡ Conectar"),
                        lan_snap.discovered.len()
                    )
                } else {
                    tr("⚡ Easy Wi-Fi", "⚡ Sin Dev / Wi-Fi").to_string()
                };
                if ui
                    .add(studio_btn(
                        &simple_lbl,
                        if self.show_simple_connect_window {
                            pal().win_blue
                        } else {
                            pal().win_green
                        },
                    ))
                    .on_hover_text(tr(
                        "Simple Connection without Developer Options + Direct Wi-Fi Transfer",
                        "Conexión Simple sin Opciones de Desarrollador + Transferencia Wi-Fi Directo",
                    ))
                    .clicked()
                {
                    if self.show_simple_connect_window {
                        self.show_simple_connect_window = false;
                    } else {
                        self.open_simple_connect_modal();
                    }
                }

                if ui
                    .add(studio_btn(
                        "🔐 11+",
                        if self.show_pair_window {
                            pal().win_blue
                        } else {
                            pal().neutral_btn_bg
                        },
                    ))
                    .on_hover_text(tr(
                        "Android 11+ wireless pairing by code (adb pair)",
                        "Vinculación inalámbrica Android 11+ por código (adb pair)",
                    ))
                    .clicked()
                {
                    self.show_pair_window = !self.show_pair_window;
                }

                if ui
                    .add(studio_btn(
                        "📷 QR",
                        if self.show_qr_window {
                            pal().win_blue
                        } else {
                            pal().win_teal
                        },
                    ))
                    .on_hover_text(tr(
                        "Connect by scanning a QR code from Wireless Debugging",
                        "Conectar escaneando código QR desde Depuración inalámbrica",
                    ))
                    .clicked()
                {
                    if self.show_qr_window {
                        self.show_qr_window = false;
                        self.qr_session_gen.fetch_add(1, Ordering::Relaxed);
                    } else {
                        self.open_qr_quick_connect(ctx.clone());
                    }
                }

                if ui
                    .add_enabled(!self.busy_action, studio_btn("📶 USB➔Wi-Fi", pal().neutral_btn_bg))
                    .on_hover_text(tr(
                        "Enable ADB port 5555 from USB cable",
                        "Activar puerto ADB 5555 desde cable USB",
                    ))
                    .clicked()
                {
                    self.action_enable_wifi_from_usb(ctx);
                }

                if ui
                    .add(studio_btn("↻", pal().neutral_btn_bg))
                    .on_hover_text(tr(
                        "Refresh device list",
                        "Refrescar lista de dispositivos",
                    ))
                    .clicked()
                {
                    self.refresh_devices(ctx.clone());
                }

                let short_dev = |s: &str| -> String {
                    let base = s.split(" (adb-").next().unwrap_or(s);
                    if base.chars().count() > 26 {
                        base.chars().take(25).collect::<String>() + "…"
                    } else {
                        base.to_string()
                    }
                };
                let sel_label = self
                    .devices
                    .get(self.selected_device_idx)
                    .map(|d| short_dev(&d.label))
                    .unwrap_or_else(|| tr("No devices", "Sin dispositivos").to_string());
                let combo_w = if top_total_w >= 1380.0 { 170.0 } else { 132.0 };
                let combo_resp = egui::ComboBox::from_id_salt("modern_device_combo")
                    .width(combo_w)
                    .truncate()
                    .selected_text(sel_label)
                    .show_ui(ui, |ui| {
                        for (i, d) in self.devices.iter().enumerate() {
                            if ui
                                .selectable_value(&mut self.selected_device_idx, i, short_dev(&d.label))
                                .on_hover_text(&d.label)
                                .clicked()
                                && d.state == "device"
                            {
                                self.engine.set_serial(Some(d.serial.clone()));
                                self.engine.restart_stream();
                            }
                        }
                    });
                controls_left_x = combo_resp.response.rect.left();
            });
        });

        let r = row.response.rect;
        let drag_right = (controls_left_x - 8.0).max(r.left() + 40.0);
        let drag_rect = Rect::from_min_max(
            Pos2::new(r.left() - 10.0, r.top() - 7.0),
            Pos2::new(drag_right, r.bottom() + 5.0),
        );
        let drag_resp = ui.interact(
            drag_rect,
            egui::Id::new("studio_titlebar_drag"),
            Sense::click_and_drag(),
        );
        if drag_resp.double_clicked() {
            let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
        } else if drag_resp.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
    }

    fn render_modern_bottom_bar(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        stats: &PhoneStats,
    ) {
        ui.horizontal(|ui| {
            let dot_col = if self.busy_action {
                pal().win_amber
            } else if stats.connected {
                pal().win_green
            } else {
                pal().muted
            };
            ui.label(RichText::new("●").size(11.0).color(dot_col));
            let toast_fg = if self.toast_until.is_some() || self.busy_action {
                self.toast_color
            } else {
                pal().muted
            };
            ui.add(
                egui::Label::new(RichText::new(&self.toast_text).size(11.3).color(toast_fg))
                    .truncate(),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new("Phone Task Manager · Beta 0.7.1 · Frost_343")
                        .size(10.8)
                        .strong()
                        .color(pal().muted),
                );
                ui.separator();

                let err_cnt = self.engine.error_log_count();
                let err_lbl = if err_cnt > 0 {
                    format!("⚠ {} ({err_cnt})", tr("Errors", "Errores"))
                } else {
                    "⚠ Log".to_string()
                };
                let err_fill = if self.show_error_log_window {
                    pal().win_blue
                } else if err_cnt > 0 {
                    pal().win_amber
                } else {
                    pal().neutral_btn_bg
                };
                if ui
                    .add(studio_btn(&err_lbl, err_fill).min_size(Vec2::new(0.0, 23.0)))
                    .on_hover_text(tr(
                        "Open error log and ADB/action diagnostics",
                        "Abrir registro de errores y diagnóstico ADB/acciones",
                    ))
                    .clicked()
                {
                    self.show_error_log_window = !self.show_error_log_window;
                }
                ui.separator();

                if ui
                    .add_enabled(
                        !self.busy_action,
                        studio_btn(tr("🔗 Connect IP", "🔗 Conectar IP"), pal().neutral_btn_bg)
                            .min_size(Vec2::new(0.0, 23.0)),
                    )
                    .clicked()
                {
                    let target = self.wifi_input.clone();
                    self.action_connect_wireless(ctx, target);
                }
                ui.add(
                    egui::TextEdit::singleline(&mut self.wifi_input)
                        .desired_width(136.0)
                        .hint_text("192.168.1.50:5555"),
                );
                ui.label(
                    RichText::new(tr("ADB IP:", "IP ADB:"))
                        .size(10.8)
                        .color(pal().muted),
                );
            });
        });
    }

    fn render_modern_sidebar(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        stats: &PhoneStats,
    ) {
        // 1. Tarjeta de Estado Vital y Salud del Dispositivo
        let h_col = if stats.connected {
            health_accent_color(stats.health_score)
        } else {
            pal().muted
        };
        studio_card_accent(h_col).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let name_w = (ui.available_width() - 50.0).max(60.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(name_w, 34.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_max_width(name_w);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        let title = if stats.connected && !stats.model.is_empty() {
                            stats.model.as_str()
                        } else {
                            tr("Waiting for phone", "Esperando móvil")
                        };
                        ui.add(
                            egui::Label::new(
                                RichText::new(title).size(12.8).strong().color(pal().text),
                            )
                            .truncate(),
                        );
                        let sub = if stats.connected {
                            format!(
                                "Android {} · {} {}",
                                stats.android_version,
                                tr("Uptime", "Activo"),
                                stats.uptime
                            )
                        } else {
                            "USB / Wi-Fi / QR".to_string()
                        };
                        ui.add(
                            egui::Label::new(RichText::new(sub).size(10.5).color(pal().muted))
                                .truncate(),
                        );
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let sc = if stats.connected {
                        format!("{}", stats.health_score)
                    } else {
                        "--".to_string()
                    };
                    studio_chip(ui, &sc, h_col);
                });
            });

            ui.add_space(6.0);
            paint_smooth_bar(
                ui,
                6.0,
                if stats.connected {
                    stats.health_score as f32
                } else {
                    0.0
                },
                h_col,
            );
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                let bat_str = stats
                    .battery_level
                    .map(|b| format!("🔋 {b}%"))
                    .unwrap_or_else(|| "🔋 --%".to_string());
                let tmp_str = stats
                    .temp_c
                    .map(|t| format!("🌡 {t:.1}°C"))
                    .unwrap_or_else(|| "🌡 --°C".to_string());
                let w_str = match stats.charge_watts {
                    Some(w) if w > 0.05 => format!("⚡ {w:.1}W"),
                    _ => String::new(),
                };
                ui.label(
                    RichText::new(bat_str)
                        .size(10.8)
                        .strong()
                        .color(pal().win_green),
                );
                ui.label(
                    RichText::new(tmp_str)
                        .size(10.8)
                        .color(thermal_accent_color(stats.temp_c.unwrap_or(28.0))),
                );
                if !w_str.is_empty() {
                    ui.label(
                        RichText::new(w_str)
                            .size(10.8)
                            .strong()
                            .color(pal().win_amber),
                    );
                }
            });

            ui.add_space(7.0);
            if ui
                .add_enabled(
                    stats.connected && !self.busy_action,
                    studio_btn(
                        tr("🚀 Turbo Optimize", "🚀 Turbo Optimizar"),
                        pal().win_blue,
                    )
                    .min_size(Vec2::new(ui.available_width(), 28.0)),
                )
                .on_hover_text(tr(
                    "Free background processes and temp caches in 1 click",
                    "Libera procesos en segundo plano y cachés regenerables en 1 clic",
                ))
                .clicked()
            {
                self.action_quick_optimize(ctx);
            }
        });

        ui.add_space(10.0);
        ui.label(
            RichText::new(tr("NAVIGATION", "NAVEGACIÓN"))
                .size(10.2)
                .strong()
                .color(pal().muted),
        );
        ui.add_space(3.0);

        let apps_cnt = stats.processes.iter().filter(|p| p.stoppable).count();
        let proc_sub = if stats.connected {
            format!("{apps_cnt} apps · {} total", stats.processes.len())
        } else {
            tr("Live monitor", "Monitor en vivo").to_string()
        };
        let perf_sub = if stats.connected {
            let fps_part = stats
                .display_fps
                .map(|f| format!(" · {f:.0} FPS"))
                .unwrap_or_default();
            format!(
                "CPU {:.0}% · RAM {}%{fps_part}",
                stats.cpu_total_pct, stats.ram_used_pct
            )
        } else {
            tr("CPU, GPU, RAM, Network", "CPU, GPU, RAM, Red").to_string()
        };
        let dev_sub =
            if !self.device_specs.soc_name.is_empty() && self.device_specs.soc_name != "--" {
                self.device_specs.soc_name.clone()
            } else {
                tr("Hardware & SoC specs", "Ficha técnica SoC").to_string()
            };

        for (tab, icon_lbl, sub, accent) in [
            (
                AppTab::Processes,
                tr("⚡  Processes", "⚡  Procesos"),
                proc_sub.as_str(),
                pal().win_blue,
            ),
            (
                AppTab::Performance,
                tr("📊  Performance", "📊  Rendimiento"),
                perf_sub.as_str(),
                pal().win_teal,
            ),
            (
                AppTab::DeviceInfo,
                tr("📱  Device", "📱  Dispositivo"),
                dev_sub.as_str(),
                pal().win_purple,
            ),
            (
                AppTab::Tools,
                tr("🧰  Android Suite", "🧰  Suite Android"),
                tr("6 active modules", "6 módulos activos"),
                pal().win_green,
            ),
        ] {
            if self.sidebar_nav_item(ui, self.active_tab == tab, icon_lbl, sub, accent) {
                self.switch_main_tab(ctx, tab);
            }
            ui.add_space(3.0);
        }

        // Acceso directo de 1 clic a los 5 módulos de Suite Android desde el riel lateral
        ui.add_space(6.0);
        ui.label(
            RichText::new(tr("SUITE MODULES", "MÓDULOS DE SUITE"))
                .size(10.2)
                .strong()
                .color(pal().muted),
        );
        ui.add_space(3.0);

        let crash_badge = if self.logcat_crash_count > 0 {
            if is_en() {
                format!("📜 Logcat ({} 💥)", self.logcat_crash_count)
            } else {
                format!("📜  Logcat ({} 💥)", self.logcat_crash_count)
            }
        } else {
            tr("📜  Logcat Console", "📜  Consola Logcat").to_string()
        };
        for (sub, lbl) in [
            (
                ToolsSubTab::Transfer,
                tr("⇄  Transfer (Wi-Fi)", "⇄  Transferir (Wi-Fi)"),
            ),
            (
                ToolsSubTab::Screen,
                tr("🖥  Screen & Bridge", "🖥  Pantalla & Puente"),
            ),
            (
                ToolsSubTab::Files,
                tr("📁  Files & APK", "📁  Archivos & APK"),
            ),
            (ToolsSubTab::Apps, tr("📦  Apps", "📦  Aplicaciones")),
            (ToolsSubTab::Logcat, crash_badge.as_str()),
            (
                ToolsSubTab::Optimize,
                tr("🚀  Optimization", "🚀  Optimización"),
            ),
        ] {
            let sel = self.active_tab == AppTab::Tools && self.tools_subtab == sub;
            let accent = if sub == ToolsSubTab::Transfer {
                pal().win_green
            } else {
                pal().win_blue
            };
            let btn = studio_pill_toggle(lbl, sel, accent)
                .min_size(Vec2::new(ui.available_width(), 25.0));
            if ui.add(btn).clicked() {
                self.switch_tools_subtab(ctx, sub);
            }
        }

        // Pie del riel lateral: Red en vivo + Cadencia de muestreo
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            studio_subcard().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("⏱ SAMPLING", "⏱ MUESTREO"))
                            .size(10.2)
                            .strong()
                            .color(pal().muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                tr("every", "cada"),
                                self.refresh_interval.label()
                            ))
                            .size(10.2)
                            .color(pal().win_blue),
                        );
                    });
                });
                ui.add_space(5.0);
                let opts = [
                    RefreshInterval::Sec1,
                    RefreshInterval::Sec2_5,
                    RefreshInterval::Sec3,
                ];
                let seg_w = ui.available_width();
                let (seg_rect, _) = ui.allocate_exact_size(Vec2::new(seg_w, 30.0), Sense::hover());
                ui.painter().rect_filled(seg_rect, 9.0, pal().bg);
                ui.painter()
                    .rect_stroke(seg_rect, 9.0, Stroke::new(1.0_f32, pal().border));
                let cell_w = (seg_w - 6.0) / 3.0;
                let mut picked: Option<RefreshInterval> = None;
                for (i, opt) in opts.iter().enumerate() {
                    let cell = Rect::from_min_size(
                        Pos2::new(
                            seg_rect.left() + 3.0 + i as f32 * cell_w,
                            seg_rect.top() + 3.0,
                        ),
                        Vec2::new(cell_w, 24.0),
                    );
                    let resp = ui.interact(cell, egui::Id::new(("sample_seg", i)), Sense::click());
                    let active = self.refresh_interval == *opt;
                    if active {
                        ui.painter().rect_filled(cell, 7.0, pal().win_blue);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(cell, 7.0, pal().hovered_widget_bg);
                    }
                    ui.painter().text(
                        cell.center(),
                        egui::Align2::CENTER_CENTER,
                        opt.label(),
                        FontId::proportional(11.5),
                        if active { Color32::WHITE } else { pal().muted },
                    );
                    if resp.clicked() {
                        picked = Some(*opt);
                    }
                }
                if let Some(o) = picked {
                    self.set_refresh_rate(o);
                }
                ui.add_space(6.0);
                let (rx, tx) = if stats.connected {
                    (stats.net_rx_str.clone(), stats.net_tx_str.clone())
                } else {
                    ("0.0 KB/s".to_string(), "0.0 KB/s".to_string())
                };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    studio_chip(ui, &format!("↓ {rx}"), pal().win_teal);
                    studio_chip(ui, &format!("↑ {tx}"), pal().win_amber);
                });
            });
        });
    }

    fn sidebar_nav_item(
        &self,
        ui: &mut egui::Ui,
        selected: bool,
        title: &str,
        subtitle: &str,
        accent: Color32,
    ) -> bool {
        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 44.0), Sense::click());
        let p = pal();
        let fill = if selected {
            p.selected_tile_bg
        } else if resp.hovered() {
            p.hovered_widget_bg
        } else {
            p.card_alt
        };
        let border = if selected {
            accent
        } else if resp.hovered() {
            p.border_hi
        } else {
            p.border
        };
        let painter = ui.painter();
        painter.rect_filled(rect, 10.0, fill);
        painter.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, border));
        if selected {
            let bar = Rect::from_min_size(
                Pos2::new(rect.left() + 3.0, rect.top() + 9.0),
                Vec2::new(3.5, rect.height() - 18.0),
            );
            painter.rect_filled(bar, 2.0, accent);
        }
        painter.text(
            Pos2::new(rect.left() + 13.0, rect.top() + 8.0),
            egui::Align2::LEFT_TOP,
            title,
            FontId::proportional(12.5),
            if selected { p.text } else { p.neutral_btn_fg },
        );
        let clipped_sub = clip_text_to_px(painter, subtitle, 10.3, w - 24.0);
        painter.text(
            Pos2::new(rect.left() + 14.0, rect.bottom() - 7.0),
            egui::Align2::LEFT_BOTTOM,
            clipped_sub,
            FontId::proportional(10.3),
            if selected { accent } else { p.muted },
        );
        resp.clicked()
    }

    // ==================== PESTAÑA 1 STUDIO: PROCESOS ====================
    fn render_modern_processes_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        stats: &PhoneStats,
    ) {
        let total_apps = stats.processes.iter().filter(|p| p.stoppable).count();
        let total_sys = stats.processes.len().saturating_sub(total_apps);

        // 1. Cinta superior de 4 KPIs de actividad en tiempo real
        ui.columns(4, |cols| {
            studio_card_accent(pal().win_blue).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("🧠 Total CPU", "🧠 CPU Total"))
                            .size(11.2)
                            .strong()
                            .color(pal().muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(g) = stats.cpu_cur_ghz {
                            studio_chip(ui, &format!("{g:.2} GHz"), pal().win_blue);
                        }
                    });
                });
                ui.label(
                    RichText::new(format!("{:.1}%", stats.cpu_total_pct))
                        .size(21.0)
                        .strong()
                        .color(pal().text),
                );
                paint_smooth_bar(ui, 5.0, stats.cpu_total_pct as f32, pal().win_blue);
                ui.label(
                    RichText::new(format!(
                        "Usr {:.0}% · Ker {:.0}%",
                        stats.cpu_user_pct, stats.cpu_sys_pct
                    ))
                    .size(10.5)
                    .color(pal().muted),
                );
            });

            studio_card_accent(pal().win_purple).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("💾 RAM Memory", "💾 Memoria RAM"))
                            .size(11.2)
                            .strong()
                            .color(pal().muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        studio_chip(
                            ui,
                            &format!("{} MB {}", stats.ram_free_mb, tr("free", "libres")),
                            pal().win_purple,
                        );
                    });
                });
                ui.label(
                    RichText::new(format!("{}%", stats.ram_used_pct))
                        .size(21.0)
                        .strong()
                        .color(pal().text),
                );
                paint_smooth_bar(ui, 5.0, stats.ram_used_pct as f32, pal().win_purple);
                ui.label(
                    RichText::new(format!(
                        "{} {} / {} MB",
                        tr("In use", "En uso"),
                        stats.ram_in_use_mb,
                        stats.ram_total_mb
                    ))
                    .size(10.5)
                    .color(pal().muted),
                );
            });

            studio_card_accent(pal().win_green).show(&mut cols[2], |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("🟢 User Apps", "🟢 Apps Usuario"))
                            .size(11.2)
                            .strong()
                            .color(pal().muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                stats.connected && !self.busy_action,
                                studio_btn(tr("⚡ Free RAM", "⚡ Liberar RAM"), pal().win_blue)
                                    .min_size(Vec2::new(0.0, 22.0)),
                            )
                            .clicked()
                        {
                            self.action_free_ram(ctx);
                        }
                    });
                });
                ui.label(
                    RichText::new(format!("{total_apps}"))
                        .size(21.0)
                        .strong()
                        .color(pal().win_green),
                );
                ui.label(
                    RichText::new(tr("100% safe to stop", "Detenibles de forma 100% segura"))
                        .size(10.5)
                        .color(pal().muted),
                );
            });

            studio_card().show(&mut cols[3], |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("⚙ System Services", "⚙ Servicios Sistema"))
                            .size(11.2)
                            .strong()
                            .color(pal().muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        studio_chip(ui, tr("Protected", "Protegidos"), pal().muted);
                    });
                });
                ui.label(
                    RichText::new(format!("{total_sys}"))
                        .size(21.0)
                        .strong()
                        .color(pal().text),
                );
                ui.label(
                    RichText::new(tr(
                        "Shielded kernel, radio & OEM daemons",
                        "Kernel, radio y demonios OEM blindados",
                    ))
                    .size(10.5)
                    .color(pal().muted),
                );
            });
        });

        ui.add_space(8.0);

        // Filtrado y ordenamiento
        let q = self.proc_filter.trim().to_ascii_lowercase();
        let mut filtered: Vec<ProcessItem> = stats
            .processes
            .iter()
            .filter(|p| match self.proc_type_filter {
                1 => p.stoppable,
                2 => !p.stoppable,
                _ => true,
            })
            .filter(|p| {
                if q.is_empty() {
                    true
                } else {
                    let (_, friendly) = friendly_process_display(&p.name, p.stoppable);
                    p.name.to_ascii_lowercase().contains(&q)
                        || p.package.to_ascii_lowercase().contains(&q)
                        || friendly.to_ascii_lowercase().contains(&q)
                        || p.pid.to_string().contains(&q)
                }
            })
            .cloned()
            .collect();

        filtered.sort_by(|a, b| {
            let ord = match self.proc_sort_col {
                ProcSortCol::Pid => a.pid.cmp(&b.pid),
                ProcSortCol::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                ProcSortCol::Kind => a.stoppable.cmp(&b.stoppable),
                ProcSortCol::Cpu => a
                    .cpu_pct
                    .partial_cmp(&b.cpu_pct)
                    .unwrap_or(std::cmp::Ordering::Equal),
                ProcSortCol::Mem => a
                    .mem_pct
                    .partial_cmp(&b.mem_pct)
                    .unwrap_or(std::cmp::Ordering::Equal),
            };
            if self.proc_sort_desc {
                ord.reverse()
            } else {
                ord
            }
        });

        let active_checked_pkgs: Vec<String> = self
            .checked_proc_packages
            .iter()
            .filter(|pkg| {
                stats
                    .processes
                    .iter()
                    .any(|p| p.stoppable && &p.package == *pkg)
            })
            .cloned()
            .collect();

        // 2. Barra flotante de filtros y acciones por lotes
        studio_subcard().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.proc_filter)
                        .desired_width(230.0)
                        .hint_text(tr(
                            "🔍 Search app, package or PID...",
                            "🔍 Buscar app, paquete o PID...",
                        )),
                );
                if !self.proc_filter.is_empty()
                    && ui.add(studio_btn("✕", pal().neutral_btn_bg)).clicked()
                {
                    self.proc_filter.clear();
                }

                for (code, lbl, acc) in [
                    (
                        0u8,
                        format!("{} ({})", tr("All", "Todos"), stats.processes.len()),
                        pal().win_blue,
                    ),
                    (
                        1u8,
                        format!("🟢 {} ({total_apps})", tr("Apps Only", "Solo Apps")),
                        pal().win_green,
                    ),
                    (
                        2u8,
                        format!("⚙ {} ({total_sys})", tr("System", "Sistema")),
                        pal().win_purple,
                    ),
                ] {
                    if ui
                        .add(studio_pill_toggle(&lbl, self.proc_type_filter == code, acc))
                        .clicked()
                    {
                        self.proc_type_filter = code;
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !active_checked_pkgs.is_empty() {
                        let pkgs_stop = active_checked_pkgs.clone();
                        if ui
                            .add_enabled(
                                !self.busy_action,
                                studio_btn(
                                    &format!("⏹ {} ({})", tr("Stop", "Detener"), pkgs_stop.len()),
                                    pal().danger_btn,
                                ),
                            )
                            .clicked()
                        {
                            self.busy_action = true;
                            let stop_msg = if current_lang() == AppLang::En {
                                format!("Stopping {} app(s)...", pkgs_stop.len())
                            } else {
                                if is_en() {
                                    format!("Finalizing {} application(s)...", pkgs_stop.len())
                                } else {
                                    format!("Finalizando {} aplicación(es)...", pkgs_stop.len())
                                }
                            };
                            self.show_toast(stop_msg, pal().win_amber, 0);
                            let eng = Arc::clone(&self.engine);
                            let tx = self.tx.clone();
                            let ctx2 = ctx.clone();
                            thread::spawn(move || {
                                let (res, stopped) = eng.stop_apps_batch(&pkgs_stop);
                                let _ = tx.send(UiEvent::BatchStopped(res, stopped));
                                ctx2.request_repaint();
                            });
                        }

                        let pkgs_hib = active_checked_pkgs.clone();
                        if ui
                            .add_enabled(
                                !self.busy_action,
                                studio_btn(
                                    tr("🧊 Hibernate batch", "🧊 Hibernar lote"),
                                    pal().win_purple,
                                ),
                            )
                            .clicked()
                        {
                            self.spawn_action(
                                ctx.clone(),
                                tr(
                                    "🧊 Applying Deep Standby to batch...",
                                    "🧊 Aplicando Reposo Profundo al lote...",
                                ),
                                move |e| e.set_apps_standby_mode(&pkgs_hib, true),
                            );
                        }

                        if ui
                            .add(studio_btn(tr("Clear ☑", "Limpiar ☑"), pal().neutral_btn_bg))
                            .clicked()
                        {
                            self.checked_proc_packages.clear();
                        }
                    } else {
                        studio_chip(
                            ui,
                            &format!("{} {}", filtered.len(), tr("visible", "visibles")),
                            pal().muted,
                        );
                    }
                });
            });
        });

        ui.add_space(8.0);

        // 3. Vista dividida Master-Detail: Tabla moderna a la izquierda + Inspector / Top consumidores a la derecha
        let avail_h = ui.available_height().max(240.0);
        let total_w = ui.available_width();
        let inspector_w = 265.0_f32.min(total_w * 0.30);
        let table_w = (total_w - inspector_w - 10.0).max(360.0);

        let selected_proc = self
            .selected_proc_pid
            .and_then(|pid| stats.processes.iter().find(|p| p.pid == pid).cloned());

        ui.horizontal_top(|ui| {
            // Panel izquierdo: Tabla Studio
            ui.allocate_ui_with_layout(
                Vec2::new(table_w, avail_h),
                Layout::top_down(Align::Min),
                |ui| {
                    studio_card().show(ui, |ui| {
                        ui.set_width((table_w - 28.0).max(300.0));
                        ui.set_min_height((avail_h - 28.0).max(180.0));

                        // Cabecera de ordenamiento limpia
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr("Sort by:", "Ordenar por:"))
                                    .size(11.0)
                                    .color(pal().muted),
                            );
                            for (col, lbl) in [
                                (ProcSortCol::Cpu, "CPU %"),
                                (ProcSortCol::Mem, "RAM %"),
                                (ProcSortCol::Name, tr("Name", "Nombre")),
                                (ProcSortCol::Kind, tr("Type", "Tipo")),
                                (ProcSortCol::Pid, "PID"),
                            ] {
                                let active = self.proc_sort_col == col;
                                let arrow = if active {
                                    if self.proc_sort_desc { " ↓" } else { " ↑" }
                                } else {
                                    ""
                                };
                                if ui
                                    .add(
                                        studio_pill_toggle(
                                            &format!("{lbl}{arrow}"),
                                            active,
                                            pal().win_blue,
                                        )
                                        .min_size(Vec2::new(0.0, 22.0)),
                                    )
                                    .clicked()
                                {
                                    if active {
                                        self.proc_sort_desc = !self.proc_sort_desc;
                                    } else {
                                        self.proc_sort_col = col;
                                        self.proc_sort_desc =
                                            matches!(col, ProcSortCol::Cpu | ProcSortCol::Mem);
                                    }
                                }
                            }
                        });
                        ui.add_space(6.0);

                        let body_h = (avail_h - 74.0).max(140.0);
                        TableBuilder::new(ui)
                            .id_salt("modern_proc_table")
                            .striped(true)
                            .cell_layout(Layout::left_to_right(Align::Center))
                            .min_scrolled_height(body_h)
                            .max_scroll_height(body_h)
                            .column(Column::exact(28.0))
                            .column(Column::remainder().at_least(170.0))
                            .column(Column::exact(84.0))
                            .column(Column::exact(56.0))
                            .column(Column::exact(92.0))
                            .column(Column::exact(92.0))
                            .header(24.0, |mut header| {
                                for h in [
                                    "✓",
                                    tr("Application / Process", "Aplicación / Proceso"),
                                    tr("Type", "Tipo"),
                                    "PID",
                                    "CPU",
                                    tr("Memory", "Memoria"),
                                ] {
                                    header.col(|ui| {
                                        ui.label(RichText::new(h).size(11.0).strong().color(pal().muted));
                                    });
                                }
                            })
                            .body(|body| {
                                body.rows(30.0, filtered.len(), |mut row| {
                                    let p = &filtered[row.index()];
                                    let is_sel = self.selected_proc_pid == Some(p.pid);
                                    row.set_selected(is_sel);

                                    row.col(|ui| {
                                        if p.stoppable && !p.package.is_empty() {
                                            let mut ck = self.checked_proc_packages.contains(&p.package);
                                            if ui.checkbox(&mut ck, "").changed() {
                                                if ck {
                                                    self.checked_proc_packages.insert(p.package.clone());
                                                } else {
                                                    self.checked_proc_packages.remove(&p.package);
                                                }
                                            }
                                        } else {
                                            ui.label(RichText::new("🔒").size(10.5).color(pal().muted));
                                        }
                                    });

                                    row.col(|ui| {
                                        let (ico, title) = friendly_process_display(&p.name, p.stoppable);
                                        let lbl = format!("{ico} {title}");
                                        let resp = ui.add(
                                            egui::Label::new(
                                                RichText::new(lbl)
                                                    .size(12.0)
                                                    .strong()
                                                    .color(if is_sel { pal().win_blue } else { pal().text }),
                                            )
                                            .truncate()
                                            .sense(Sense::click()),
                                        );
                                        if resp.clicked() {
                                            self.selected_proc_pid = Some(p.pid);
                                        }
                                    });

                                    row.col(|ui| {
                                        if p.stoppable {
                                            studio_chip(ui, tr("User", "Usuario"), pal().win_green);
                                        } else {
                                            studio_chip(ui, tr("System", "Sistema"), pal().muted);
                                        }
                                    });

                                    row.col(|ui| {
                                        if ui
                                            .add(
                                                egui::Label::new(
                                                    RichText::new(format!("{}", p.pid))
                                                        .size(11.2)
                                                        .color(pal().muted),
                                                )
                                                .sense(Sense::click()),
                                            )
                                            .clicked()
                                        {
                                            self.selected_proc_pid = Some(p.pid);
                                        }
                                    });

                                    row.col(|ui| {
                                        paint_metric_bar_cell(
                                            ui,
                                            p.cpu_pct,
                                            pal().win_blue,
                                            format!("{:.1}%", p.cpu_pct),
                                        );
                                    });

                                    row.col(|ui| {
                                        paint_metric_bar_cell(
                                            ui,
                                            p.mem_pct * 2.4,
                                            pal().win_purple,
                                            format!("{:.1}%", p.mem_pct),
                                        );
                                    });
                                });
                            });
                    });
                },
            );

            // Panel derecho: Inspector de Proceso o Spotlight Top Consumidores
            ui.allocate_ui_with_layout(
                Vec2::new(inspector_w, avail_h),
                Layout::top_down(Align::Min),
                |ui| {
                    studio_card().show(ui, |ui| {
                        ui.set_width((inspector_w - 28.0).max(190.0));
                        ui.set_min_height((avail_h - 28.0).max(180.0));

                        if let Some(sel) = selected_proc {
                            let (ico, friendly) = friendly_process_display(&sel.name, sel.stoppable);
                            studio_section_title(
                                ui,
                                tr("🎯 Process Inspector", "🎯 Inspector de Proceso"),
                                tr("Direct actions on this task", "Acciones directas sobre la tarea"),
                                pal().win_blue,
                            );
                            ui.add_space(10.0);

                            studio_subcard().show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(format!("{ico}  {friendly}"))
                                        .size(14.0)
                                        .strong()
                                        .color(pal().text),
                                );
                                ui.add_space(2.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&sel.name).size(11.0).monospace().color(pal().muted),
                                    )
                                    .wrap(),
                                );
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    studio_chip(ui, &format!("PID {}", sel.pid), pal().win_teal);
                                    if sel.stoppable {
                                        studio_chip(ui, tr("Stoppable", "Detenible"), pal().win_green);
                                    } else {
                                        studio_chip(ui, tr("🔒 Protected", "🔒 Protegido"), pal().win_amber);
                                    }
                                });
                            });

                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(format!("{}: {:.1}%", tr("CPU usage", "Uso de CPU"), sel.cpu_pct))
                                    .size(11.5)
                                    .strong()
                                    .color(pal().text),
                            );
                            paint_smooth_bar(ui, 7.0, sel.cpu_pct as f32, pal().win_blue);
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(format!("{}: {:.1}%", tr("RAM footprint", "Huella RAM"), sel.mem_pct))
                                    .size(11.5)
                                    .strong()
                                    .color(pal().text),
                            );
                            paint_smooth_bar(ui, 7.0, (sel.mem_pct * 2.4) as f32, pal().win_purple);

                            ui.add_space(14.0);
                            let full_btn_w = ui.available_width();
                            if sel.stoppable && !sel.package.is_empty() {
                                if ui
                                    .add_enabled(
                                        !self.busy_action,
                                        studio_btn(tr("⏹ Stop app", "⏹ Finalizar aplicación"), pal().danger_btn)
                                            .min_size(Vec2::new(full_btn_w, 30.0)),
                                    )
                                    .clicked()
                                {
                                    let pkg = sel.package.clone();
                                    let msg = if current_lang() == AppLang::En {
                                        format!("Stopping '{pkg}'...")
                                    } else {
                                        if is_en() { format!("Terminating '{pkg}'...") } else { format!("Finalizando '{pkg}'...") }
                                    };
                                    self.spawn_action(
                                        ctx.clone(),
                                        &msg,
                                        move |e| e.stop_app_safe(&pkg),
                                    );
                                }
                                ui.add_space(5.0);
                                if ui
                                    .add_enabled(
                                        !self.busy_action,
                                        studio_btn(tr("🧊 Send to Deep Standby", "🧊 Enviar a Reposo Profundo"), pal().win_purple)
                                            .min_size(Vec2::new(full_btn_w, 29.0)),
                                    )
                                    .clicked()
                                {
                                    let targets = vec![sel.package.clone()];
                                    self.spawn_action(
                                        ctx.clone(),
                                        tr(
                                            "🧊 Applying Deep Standby...",
                                            "🧊 Aplicando Reposo Profundo...",
                                        ),
                                        move |e| e.set_apps_standby_mode(&targets, true),
                                    );
                                }
                                ui.add_space(5.0);
                                if ui
                                    .add_enabled(
                                        !self.busy_action,
                                        studio_btn(tr("🚀 Turbo ART Compile", "🚀 Compilar ART Turbo"), pal().win_blue)
                                            .min_size(Vec2::new(full_btn_w, 29.0)),
                                    )
                                    .clicked()
                                {
                                    let pkg = sel.package.clone();
                                    let msg = if current_lang() == AppLang::En {
                                        format!("🚀 Compiling '{pkg}' (speed-profile)...")
                                    } else {
                                        if is_en() { format!("🚀 Compiling '{pkg}' (speed-profile)...") } else { format!("🚀 Compilando '{pkg}' (speed-profile)...") }
                                    };
                                    self.spawn_action(
                                        ctx.clone(),
                                        &msg,
                                        move |e| e.compile_package_speed(&pkg),
                                    );
                                }
                            } else {
                                studio_subcard().show(ui, |ui| {
                                    ui.label(
                                        RichText::new(tr(
                                            "🔒 This process belongs to Android/Kernel and is shielded to prevent reboots or network loss.",
                                            tr("🔒 This process belongs to Android/Kernel and is protected to prevent reboots or loss of network.", "🔒 Este proceso pertenece a Android/Kernel y está blindado para evitar reinicios o pérdida de red."),
                                        ))
                                        .size(11.0)
                                        .color(pal().muted),
                                    );
                                });
                            }

                            ui.add_space(8.0);
                            if ui
                                .add(
                                    studio_btn(tr("Deselect", "Deseleccionar"), pal().neutral_btn_bg)
                                        .min_size(Vec2::new(full_btn_w, 26.0)),
                                )
                                .clicked()
                            {
                                self.selected_proc_pid = None;
                            }
                        } else {
                            studio_section_title(
                                ui,
                                tr("🔥 Top Consumers", "🔥 Top Consumidores"),
                                tr("Click a row to inspect it", "Haz clic en una fila para inspeccionarla"),
                                pal().rust_orange,
                            );
                            ui.add_space(8.0);

                            let mut top_list = stats.processes.clone();
                            top_list.sort_by(|a, b| {
                                (b.cpu_pct + b.mem_pct)
                                    .partial_cmp(&(a.cpu_pct + a.mem_pct))
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            });

                            for item in top_list.iter().take(5) {
                                let (ico, friendly) =
                                    friendly_process_display(&item.name, item.stoppable);
                                studio_subcard().show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add(
                                                egui::Label::new(
                                                    RichText::new(format!("{ico} {friendly}"))
                                                        .size(11.5)
                                                        .strong()
                                                        .color(pal().text),
                                                )
                                                .truncate()
                                                .sense(Sense::click()),
                                            )
                                            .clicked()
                                        {
                                            self.selected_proc_pid = Some(item.pid);
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "CPU {:.1}% · RAM {:.1}%",
                                                item.cpu_pct, item.mem_pct
                                            ))
                                            .size(10.5)
                                            .color(pal().muted),
                                        );
                                        if item.stoppable && !item.package.is_empty() {
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if ui
                                                        .add_enabled(
                                                            !self.busy_action,
                                                            studio_btn("⏹", pal().danger_btn)
                                                                .min_size(Vec2::new(24.0, 20.0)),
                                                        )
                                                        .on_hover_text(tr("Stop this app", "Detener esta app"))
                                                        .clicked()
                                                    {
                                                        let pkg = item.package.clone();
                                                        let msg = if current_lang() == AppLang::En {
                                                            format!("Stopping '{pkg}'...")
                                                        } else {
                                                            if is_en() { format!("Terminating '{pkg}'...") } else { format!("Finalizando '{pkg}'...") }
                                                        };
                                                        self.spawn_action(
                                                            ctx.clone(),
                                                            &msg,
                                                            move |e| e.stop_app_safe(&pkg),
                                                        );
                                                    }
                                                },
                                            );
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                            }
                        }
                    });
                },
            );
        });
    }

    // ==================== PESTAÑA 2 STUDIO: RENDIMIENTO (COCKPIT TELEMÉTRICO) ====================
    fn render_modern_performance_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        stats: &PhoneStats,
    ) {
        let (samples, summary) = self.engine.get_history_snapshot(self.hist_window_secs);

        // 1. Barra superior horizontal de subsistemas + controles de ventana histórica
        studio_subcard().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (m, lbl, acc) in [
                    (PerfMetric::Overview, "🌐 Bento", pal().win_blue),
                    (
                        PerfMetric::Cpu,
                        &format!("🧠 CPU {:.0}%", stats.cpu_total_pct),
                        pal().win_blue,
                    ),
                    (
                        PerfMetric::Gpu,
                        &match (stats.gpu_load_pct, stats.display_fps) {
                            (Some(g), _) => format!("🎮 GPU {g:.0}%"),
                            (None, Some(f)) => format!("🎮 {f:.0} FPS"),
                            _ => "🎮 GPU/FPS".to_string(),
                        },
                        pal().rust_orange,
                    ),
                    (
                        PerfMetric::Memory,
                        &format!("💾 RAM {}%", stats.ram_used_pct),
                        pal().win_purple,
                    ),
                    (
                        PerfMetric::Battery,
                        &format!("🔋 {}%", stats.battery_level.unwrap_or(0)),
                        pal().win_green,
                    ),
                    (
                        PerfMetric::Storage,
                        &format!("💿 {}%", stats.storage_pct),
                        pal().win_teal,
                    ),
                    (
                        PerfMetric::Network,
                        tr("📡 Network", "📡 Red"),
                        pal().win_amber,
                    ),
                    (PerfMetric::Combined, "📈 Multi", pal().win_blue),
                ] {
                    if ui
                        .add(studio_pill_toggle(lbl, self.perf_metric == m, acc))
                        .clicked()
                    {
                        self.perf_metric = m;
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            studio_btn("📥 CSV", pal().neutral_btn_bg)
                                .min_size(Vec2::new(0.0, 24.0)),
                        )
                        .on_hover_text(tr(
                            "Export telemetry history to CSV",
                            "Exportar historial de telemetría a CSV",
                        ))
                        .clicked()
                    {
                        let csv = self.engine.build_history_csv();
                        if csv.lines().count() <= 1 {
                            self.show_toast(
                                tr(
                                    "No samples to export yet.",
                                    "Aún no hay muestras para exportar.",
                                ),
                                pal().win_amber,
                                3500,
                            );
                        } else if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("telemetria_android.csv")
                            .add_filter("CSV", &["csv"])
                            .save_file()
                        {
                            match std::fs::write(&path, csv) {
                                Ok(_) => self.show_toast(
                                    format!(
                                        "{} {}",
                                        tr("CSV saved to", "CSV guardado en"),
                                        path.display()
                                    ),
                                    pal().win_green,
                                    4500,
                                ),
                                Err(e) => self.show_toast(
                                    format!("{} {e}", tr("CSV error:", "Error CSV:")),
                                    pal().win_red,
                                    4500,
                                ),
                            }
                        }
                    }

                    if ui
                        .add(studio_btn("🧹", pal().neutral_btn_bg).min_size(Vec2::new(0.0, 24.0)))
                        .on_hover_text(tr(
                            "Clear history samples",
                            "Limpiar muestras del historial",
                        ))
                        .clicked()
                    {
                        let r = self.engine.clear_history();
                        self.show_toast(r.message, pal().win_teal, 3000);
                    }

                    let paused = self.engine.is_history_paused();
                    if ui
                        .add(
                            studio_btn(
                                if paused { "▶" } else { "⏸" },
                                if paused {
                                    pal().win_amber
                                } else {
                                    pal().neutral_btn_bg
                                },
                            )
                            .min_size(Vec2::new(0.0, 24.0)),
                        )
                        .on_hover_text(tr(
                            "Pause / Resume chart recording",
                            "Pausar / Reanudar grabación de gráficas",
                        ))
                        .clicked()
                    {
                        let r = self.engine.toggle_history_pause();
                        self.show_toast(r.message, pal().win_blue, 2500);
                    }

                    for (secs, lbl) in [(3600, "60m"), (900, "15m"), (300, "5m"), (60, "1m")] {
                        if ui
                            .add(
                                studio_pill_toggle(
                                    lbl,
                                    self.hist_window_secs == secs,
                                    pal().win_teal,
                                )
                                .min_size(Vec2::new(34.0, 22.0)),
                            )
                            .clicked()
                        {
                            self.hist_window_secs = secs;
                        }
                    }
                });
            });
        });

        ui.add_space(8.0);

        if self.perf_metric == PerfMetric::Overview {
            self.render_modern_perf_bento(ui, ctx, stats, &samples, &summary);
        } else {
            self.render_modern_perf_focused(ui, ctx, stats, &samples, &summary);
        }
    }

    fn render_modern_perf_bento(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        stats: &PhoneStats,
        samples: &[HistorySample],
        summary: &HistorySummary,
    ) {
        let _ = samples;
        let avail_h = ui.available_height().max(380.0);
        let row_h = ((avail_h - 12.0) * 0.5).max(175.0);

        // Fila 1 Bento (3 tarjetas: CPU + Núcleos, GPU + FPS, Memoria + ZRAM)
        ui.columns(3, |cols| {
            // 1. CPU
            studio_card_accent(pal().win_blue).show(&mut cols[0], |ui| {
                ui.set_min_height(row_h - 28.0);
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("🧠 Processor (SoC)", "🧠 Procesador (SoC)"))
                            .size(12.2)
                            .strong()
                            .color(pal().text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(studio_pill_toggle(
                                tr("Details ➔", "Detalle ➔"),
                                false,
                                pal().win_blue,
                            ))
                            .clicked()
                        {
                            self.perf_metric = PerfMetric::Cpu;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{:.1}%", stats.cpu_total_pct))
                            .size(24.0)
                            .strong()
                            .color(pal().win_blue),
                    );
                    if let Some(ghz) = stats.cpu_cur_ghz {
                        studio_chip(ui, &format!("{ghz:.2} GHz"), pal().win_blue);
                    }
                    studio_chip(
                        ui,
                        &format!("{} {:.0}%", tr("Peak", "Pico"), summary.cpu_max),
                        pal().muted,
                    );
                });
                let (sr, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), (row_h - 150.0).max(60.0)),
                    Sense::click(),
                );
                paint_spark_auto(
                    &ui.painter_at(sr),
                    sr,
                    &self.cpu_spark,
                    pal().win_blue,
                    30.0,
                );
                ui.add_space(4.0);
                render_cpu_cores_mini_strip(ui, stats, 26.0);
            });

            // 2. GPU / FPS
            studio_card_accent(pal().rust_orange).show(&mut cols[1], |ui| {
                ui.set_min_height(row_h - 28.0);
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("🎮 GPU Graphics & FPS", "🎮 Gráficos GPU & FPS"))
                            .size(12.2)
                            .strong()
                            .color(pal().text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(studio_pill_toggle(
                                tr("Details ➔", "Detalle ➔"),
                                false,
                                pal().rust_orange,
                            ))
                            .clicked()
                        {
                            self.perf_metric = PerfMetric::Gpu;
                        }
                    });
                });
                let hero = match (stats.gpu_load_pct, stats.display_fps) {
                    (Some(g), Some(f)) => format!("{g:.0}% · {f:.0} FPS"),
                    (Some(g), None) => format!("{g:.1}% GPU"),
                    (None, Some(f)) => format!("{f:.0} FPS"),
                    _ => "--".to_string(),
                };
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(hero)
                            .size(23.0)
                            .strong()
                            .color(pal().rust_orange),
                    );
                    if let Some(mhz) = stats.gpu_freq_mhz {
                        studio_chip(ui, &format!("{mhz} MHz"), pal().rust_orange);
                    }
                });
                let (sr, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), (row_h - 110.0).max(64.0)),
                    Sense::click(),
                );
                paint_spark_auto(
                    &ui.painter_at(sr),
                    sr,
                    &self.gpu_spark,
                    pal().rust_orange,
                    30.0,
                );
                let gpu_name = if !stats.gpu_model_live.is_empty() {
                    stats.gpu_model_live.as_str()
                } else if !self.device_specs.gpu_renderer.is_empty() {
                    self.device_specs.gpu_renderer.as_str()
                } else {
                    tr(
                        "SurfaceFlinger / KGSL / Mali telemetry",
                        "Telemetría SurfaceFlinger / KGSL / Mali",
                    )
                };
                ui.add(
                    egui::Label::new(RichText::new(gpu_name).size(10.8).color(pal().muted))
                        .truncate(),
                );
            });

            // 3. Memoria RAM + ZRAM
            studio_card_accent(pal().win_purple).show(&mut cols[2], |ui| {
                ui.set_min_height(row_h - 28.0);
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("💾 RAM & ZRAM Memory", "💾 Memoria RAM & ZRAM"))
                            .size(12.2)
                            .strong()
                            .color(pal().text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(studio_pill_toggle(
                                tr("Details ➔", "Detalle ➔"),
                                false,
                                pal().win_purple,
                            ))
                            .clicked()
                        {
                            self.perf_metric = PerfMetric::Memory;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{}%", stats.ram_used_pct))
                            .size(24.0)
                            .strong()
                            .color(pal().win_purple),
                    );
                    studio_chip(
                        ui,
                        &format!(
                            "{:.1} / {:.1} GB",
                            stats.ram_in_use_mb as f64 / 1024.0,
                            stats.ram_total_mb as f64 / 1024.0
                        ),
                        pal().win_purple,
                    );
                });
                render_memory_composition_bar(ui, stats, 42.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "ZRAM: {} / {} MB",
                            stats.swap_used_mb, stats.swap_total_mb
                        ))
                        .size(10.8)
                        .color(pal().muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                stats.connected && !self.busy_action,
                                studio_btn(tr("⚡ Free", "⚡ Liberar"), pal().win_purple)
                                    .min_size(Vec2::new(0.0, 22.0)),
                            )
                            .clicked()
                        {
                            self.action_free_ram(ctx);
                        }
                    });
                });
            });
        });

        ui.add_space(10.0);

        // Fila 2 Bento (3 tarjetas: Batería & Carga, Almacenamiento, Red & Salud)
        ui.columns(3, |cols| {
            // 4. Batería & Térmica
            studio_card_accent(pal().win_green).show(&mut cols[0], |ui| {
                ui.set_min_height(row_h - 28.0);
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(
                            "🔋 Power, Charging & Thermal",
                            "🔋 Energía, Carga y Térmica",
                        ))
                        .size(12.2)
                        .strong()
                        .color(pal().text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(studio_pill_toggle(
                                tr("Details ➔", "Detalle ➔"),
                                false,
                                pal().win_green,
                            ))
                            .clicked()
                        {
                            self.perf_metric = PerfMetric::Battery;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(
                            stats
                                .battery_level
                                .map(|b| format!("{b}%"))
                                .unwrap_or_else(|| "--%".to_string()),
                        )
                        .size(24.0)
                        .strong()
                        .color(pal().win_green),
                    );
                    if let Some(t) = stats.temp_c {
                        studio_chip(ui, &format!("🌡 {t:.1}°C"), thermal_accent_color(t));
                    }
                    if let Some(w) = stats.charge_watts.filter(|w| *w > 0.05) {
                        let pfx = if stats.charge_watts_is_max { "~" } else { "" };
                        studio_chip(ui, &format!("⚡ {pfx}{w:.1}W"), pal().win_amber);
                    }
                });
                let (sr, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), (row_h - 120.0).max(60.0)),
                    Sense::click(),
                );
                paint_spark_auto(
                    &ui.painter_at(sr),
                    sr,
                    &self.temp_spark,
                    pal().win_green,
                    12.0,
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "{} · {} {} · {} {}",
                            stats.battery_status,
                            tr("Source", "Fuente"),
                            stats.power_source,
                            tr("Health", "Salud"),
                            stats.battery_health
                        ))
                        .size(10.8)
                        .color(pal().muted),
                    )
                    .truncate(),
                );
            });

            // 5. Almacenamiento
            studio_card_accent(pal().win_teal).show(&mut cols[1], |ui| {
                ui.set_min_height(row_h - 28.0);
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("💿 Internal Storage", "💿 Almacenamiento Interno"))
                            .size(12.2)
                            .strong()
                            .color(pal().text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(studio_pill_toggle("Inspector ➔", false, pal().win_teal))
                            .clicked()
                        {
                            self.perf_metric = PerfMetric::Storage;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{}%", stats.storage_pct))
                            .size(24.0)
                            .strong()
                            .color(pal().win_teal),
                    );
                    studio_chip(
                        ui,
                        &format!("{}: {}", tr("Free", "Libre"), stats.storage_avail),
                        pal().win_teal,
                    );
                });
                ui.add_space(6.0);
                paint_smooth_bar(ui, 10.0, stats.storage_pct as f32, pal().win_teal);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "{} {} {} {}",
                                tr("Used", "Usado"),
                                stats.storage_used,
                                tr("of", "de"),
                                stats.storage_size
                            ))
                            .size(11.0)
                            .color(pal().muted),
                        )
                        .truncate(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                stats.connected && !self.busy_action,
                                studio_btn(
                                    tr("🧹 Clear cache", "🧹 Limpiar caché"),
                                    pal().win_teal,
                                )
                                .min_size(Vec2::new(0.0, 23.0)),
                            )
                            .clicked()
                        {
                            self.action_free_storage_safe(ctx);
                        }
                    });
                });
            });

            // 6. Red + Diagnóstico de Salud
            studio_card_accent(pal().win_amber).show(&mut cols[2], |ui| {
                ui.set_min_height(row_h - 28.0);
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("📡 Network & Diagnostics", "📡 Red & Diagnóstico"))
                            .size(12.2)
                            .strong()
                            .color(pal().text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(studio_pill_toggle(
                                tr("Traffic ➔", "Tráfico ➔"),
                                false,
                                pal().win_amber,
                            ))
                            .clicked()
                        {
                            self.perf_metric = PerfMetric::Network;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    studio_chip(ui, &format!("↓ {}", stats.net_rx_str), pal().win_teal);
                    studio_chip(ui, &format!("↑ {}", stats.net_tx_str), pal().win_amber);
                });
                let (sr, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), (row_h - 120.0).max(60.0)),
                    Sense::click(),
                );
                paint_spark_auto(
                    &ui.painter_at(sr),
                    sr,
                    &self.net_spark,
                    pal().win_amber,
                    10.0,
                );
                let tip = stats.health_tips.first().cloned().unwrap_or_else(|| {
                    format!(
                        "{}: {}",
                        tr("Overall status", "Estado general"),
                        stats.health_label
                    )
                });
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("💡 {tip}"))
                            .size(10.8)
                            .color(pal().muted),
                    )
                    .truncate(),
                );
            });
        });
    }

    fn render_modern_perf_focused(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        stats: &PhoneStats,
        samples: &[HistorySample],
        summary: &HistorySummary,
    ) {
        let avail_h = ui.available_height().max(320.0);
        let chart_h = (avail_h - 145.0).max(175.0);

        studio_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            match self.perf_metric {
                PerfMetric::Cpu => {
                    ui.horizontal(|ui| {
                        studio_section_title(
                            ui,
                            &format!("🧠 {} · {}", tr("Processor", "Procesador"), stats.cpu_name),
                            &format!(
                                "{} {:.1}% · {} {:.1}% · {} {:.1}%",
                                tr("Current", "Uso actual"),
                                stats.cpu_total_pct,
                                tr("Avg", "Promedio"),
                                summary.cpu_avg,
                                tr("Peak", "Pico"),
                                summary.cpu_max
                            ),
                            pal().win_blue,
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.checkbox(
                                &mut self.perf_cpu_show_kernel,
                                tr("Show Kernel", "Mostrar Kernel"),
                            );
                            if ui
                                .add(studio_pill_toggle(
                                    tr("Per Core", "Por Núcleo"),
                                    self.perf_cpu_mode == CpuViewMode::PerCore,
                                    pal().win_blue,
                                ))
                                .clicked()
                            {
                                self.perf_cpu_mode = CpuViewMode::PerCore;
                            }
                            if ui
                                .add(studio_pill_toggle(
                                    tr("Overall", "Global"),
                                    self.perf_cpu_mode == CpuViewMode::Overall,
                                    pal().win_blue,
                                ))
                                .clicked()
                            {
                                self.perf_cpu_mode = CpuViewMode::Overall;
                            }
                        });
                    });
                    ui.add_space(6.0);
                    if self.perf_cpu_mode == CpuViewMode::PerCore {
                        self.render_cpu_cores_grid(ui, stats, chart_h);
                    } else {
                        let total_v: Vec<f64> = samples.iter().map(|s| s.cpu_pct).collect();
                        let sys_v: Vec<f64> = samples.iter().map(|s| s.cpu_sys_pct).collect();
                        let mut ser = vec![PerfChartSeries {
                            label: tr("Total CPU", "CPU Total"),
                            color: pal().win_blue,
                            values: &total_v,
                            fill_alpha: 42,
                            unit_suffix: "%",
                            decimals: 1,
                        }];
                        if self.perf_cpu_show_kernel {
                            ser.push(PerfChartSeries {
                                label: "Kernel",
                                color: pal().rust_orange,
                                values: &sys_v,
                                fill_alpha: 24,
                                unit_suffix: "%",
                                decimals: 1,
                            });
                        }
                        draw_interactive_perf_chart(
                            ui,
                            chart_h,
                            samples,
                            0.0,
                            100.0,
                            pal().win_blue,
                            &|v| format!("{v:.0}%"),
                            &ser,
                            &[],
                            None,
                        );
                    }
                }
                PerfMetric::Gpu => {
                    studio_section_title(
                        ui,
                        tr(
                            "🎮 GPU Graphics & Frame Rate (FPS)",
                            "🎮 Gráficos GPU & Tasa de Cuadros (FPS)",
                        ),
                        &format!(
                            "{}: {}",
                            tr("Renderer", "Renderizador"),
                            if !stats.gpu_model_live.is_empty() {
                                &stats.gpu_model_live
                            } else {
                                tr("Auto-detected", "Auto-detectado")
                            }
                        ),
                        pal().rust_orange,
                    );
                    ui.add_space(6.0);
                    let gpu_v: Vec<f64> =
                        samples.iter().map(|s| s.gpu_pct.unwrap_or(0.0)).collect();
                    let fps_v: Vec<f64> = samples
                        .iter()
                        .map(|s| s.display_fps.unwrap_or(0.0).clamp(0.0, 144.0))
                        .collect();
                    let ser = [
                        PerfChartSeries {
                            label: tr("GPU Load", "Carga GPU"),
                            color: pal().rust_orange,
                            values: &gpu_v,
                            fill_alpha: 40,
                            unit_suffix: "%",
                            decimals: 1,
                        },
                        PerfChartSeries {
                            label: tr("Frame Rate", "Fluidez"),
                            color: pal().win_green,
                            values: &fps_v,
                            fill_alpha: 22,
                            unit_suffix: " FPS",
                            decimals: 0,
                        },
                    ];
                    draw_interactive_perf_chart(
                        ui,
                        chart_h,
                        samples,
                        0.0,
                        144.0,
                        pal().rust_orange,
                        &|v| format!("{v:.0}"),
                        &ser,
                        &[],
                        None,
                    );
                }
                PerfMetric::Memory => {
                    studio_section_title(
                        ui,
                        tr(
                            "💾 Physical RAM & ZRAM Swap",
                            "💾 Memoria RAM Física y ZRAM Swap",
                        ),
                        &format!(
                            "{} {}% ({} MB {} {} MB)",
                            tr("Used", "Usada"),
                            stats.ram_used_pct,
                            stats.ram_free_mb,
                            tr("free of", "libres de"),
                            stats.ram_total_mb
                        ),
                        pal().win_purple,
                    );
                    ui.add_space(6.0);
                    let ram_v: Vec<f64> = samples.iter().map(|s| s.ram_used_pct).collect();
                    let ser = [PerfChartSeries {
                        label: tr("Used RAM", "RAM Usada"),
                        color: pal().win_purple,
                        values: &ram_v,
                        fill_alpha: 42,
                        unit_suffix: "%",
                        decimals: 1,
                    }];
                    draw_interactive_perf_chart(
                        ui,
                        chart_h - 46.0,
                        samples,
                        0.0,
                        100.0,
                        pal().win_purple,
                        &|v| format!("{v:.0}%"),
                        &ser,
                        &[],
                        None,
                    );
                    ui.add_space(4.0);
                    render_memory_composition_bar(ui, stats, 38.0);
                }
                PerfMetric::Battery => {
                    ui.horizontal(|ui| {
                        studio_section_title(
                            ui,
                            tr(
                                "🔋 Battery, Temperature & Charging Power",
                                "🔋 Batería, Temperatura y Potencia de Carga",
                            ),
                            &format!(
                                "{}: {} · {}: {:.2} V",
                                tr("Status", "Estado"),
                                stats.battery_status,
                                tr("Voltage", "Voltaje"),
                                stats.voltage_v.unwrap_or(0.0)
                            ),
                            pal().win_green,
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            for (m, lbl) in [
                                (BatteryChartMode::Watts, "⚡ Watts"),
                                (BatteryChartMode::TempC, "🌡 Temp °C"),
                                (BatteryChartMode::LevelPct, tr("🔋 Level %", "🔋 Nivel %")),
                            ] {
                                if ui
                                    .add(studio_pill_toggle(
                                        lbl,
                                        self.perf_bat_mode == m,
                                        pal().win_green,
                                    ))
                                    .clicked()
                                {
                                    self.perf_bat_mode = m;
                                }
                            }
                        });
                    });
                    ui.add_space(6.0);
                    match self.perf_bat_mode {
                        BatteryChartMode::LevelPct => {
                            let v: Vec<f64> = samples
                                .iter()
                                .map(|s| s.battery_pct.unwrap_or(0) as f64)
                                .collect();
                            let ser = [PerfChartSeries {
                                label: tr("Level", "Nivel"),
                                color: pal().win_green,
                                values: &v,
                                fill_alpha: 40,
                                unit_suffix: "%",
                                decimals: 0,
                            }];
                            draw_interactive_perf_chart(
                                ui,
                                chart_h,
                                samples,
                                0.0,
                                100.0,
                                pal().win_green,
                                &|y| format!("{y:.0}%"),
                                &ser,
                                &[],
                                None,
                            );
                        }
                        BatteryChartMode::TempC => {
                            let v: Vec<f64> =
                                samples.iter().map(|s| s.temp_c.unwrap_or(0.0)).collect();
                            let ser = [PerfChartSeries {
                                label: tr("Temperature", "Temperatura"),
                                color: pal().win_amber,
                                values: &v,
                                fill_alpha: 38,
                                unit_suffix: " °C",
                                decimals: 1,
                            }];
                            draw_interactive_perf_chart(
                                ui,
                                chart_h,
                                samples,
                                15.0,
                                55.0,
                                pal().win_amber,
                                &|y| format!("{y:.0}°C"),
                                &ser,
                                &[],
                                None,
                            );
                        }
                        BatteryChartMode::Watts => {
                            let v: Vec<f64> = samples
                                .iter()
                                .map(|s| s.charge_watts.unwrap_or(0.0))
                                .collect();
                            let ceil = nice_watts_ceiling(summary.watts_max.unwrap_or(15.0));
                            let ser = [PerfChartSeries {
                                label: tr("Power", "Potencia"),
                                color: pal().win_teal,
                                values: &v,
                                fill_alpha: 38,
                                unit_suffix: " W",
                                decimals: 1,
                            }];
                            draw_interactive_perf_chart(
                                ui,
                                chart_h,
                                samples,
                                0.0,
                                ceil,
                                pal().win_teal,
                                &|y| format!("{y:.0}W"),
                                &ser,
                                &[],
                                None,
                            );
                        }
                    }
                }
                PerfMetric::Storage => {
                    studio_section_title(
                        ui,
                        tr(
                            "💿 Internal Storage Inspector (/data & /sdcard)",
                            "💿 Inspector de Almacenamiento Interno (/data & /sdcard)",
                        ),
                        &format!(
                            "{} {}% · {} {} {} {} ({} {})",
                            tr("Occupied", "Ocupado"),
                            stats.storage_pct,
                            tr("Used", "Usado"),
                            stats.storage_used,
                            tr("of", "de"),
                            stats.storage_size,
                            tr("Available", "Disponible"),
                            stats.storage_avail
                        ),
                        pal().win_teal,
                    );
                    ui.add_space(6.0);
                    self.render_storage_inspector(ui, ctx, stats, chart_h);
                }
                PerfMetric::Network => {
                    let ceil =
                        nice_rate_ceiling_kbps(summary.rx_peak_kbps.max(summary.tx_peak_kbps));
                    studio_section_title(
                        ui,
                        tr(
                            "📡 Real-Time Network Traffic",
                            "📡 Tráfico de Red en Tiempo Real",
                        ),
                        &format!(
                            "{} {} (Total {:.2} MB) · {} {} (Total {:.2} MB)",
                            tr("Download", "Descarga"),
                            stats.net_rx_str,
                            summary.rx_total_mb,
                            tr("Upload", "Subida"),
                            stats.net_tx_str,
                            summary.tx_total_mb
                        ),
                        pal().win_amber,
                    );
                    ui.add_space(6.0);
                    let rx_v: Vec<f64> = samples.iter().map(|s| s.rx_kbps).collect();
                    let tx_v: Vec<f64> = samples.iter().map(|s| s.tx_kbps).collect();
                    let ser = [
                        PerfChartSeries {
                            label: tr("Download ↓", "Descarga ↓"),
                            color: pal().win_teal,
                            values: &rx_v,
                            fill_alpha: 38,
                            unit_suffix: " KB/s",
                            decimals: 1,
                        },
                        PerfChartSeries {
                            label: tr("Upload ↑", "Subida ↑"),
                            color: pal().win_amber,
                            values: &tx_v,
                            fill_alpha: 26,
                            unit_suffix: " KB/s",
                            decimals: 1,
                        },
                    ];
                    draw_interactive_perf_chart(
                        ui,
                        chart_h,
                        samples,
                        0.0,
                        ceil,
                        pal().win_amber,
                        &|y| format_rate_kbps(y),
                        &ser,
                        &[],
                        None,
                    );
                }
                PerfMetric::Combined | PerfMetric::Overview => {
                    ui.horizontal(|ui| {
                        studio_section_title(
                            ui,
                            tr(
                                "📈 Multi-Series Overlay Monitor",
                                "📈 Monitor Multi-Serie Superpuesto",
                            ),
                            tr(
                                "Simultaneous subsystem correlation (0-100%)",
                                "Correlación simultánea de subsistemas (0-100%)",
                            ),
                            pal().win_blue,
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.checkbox(&mut self.hist_show_net, tr("Net", "Red"));
                            ui.checkbox(&mut self.hist_show_temp, "Temp");
                            ui.checkbox(&mut self.hist_show_bat, tr("Battery", "Batería"));
                            ui.checkbox(&mut self.hist_show_ram, "RAM");
                            ui.checkbox(&mut self.hist_show_cpu, "CPU");
                        });
                    });
                    ui.add_space(6.0);
                    let cpu_v: Vec<f64> = samples.iter().map(|s| s.cpu_pct).collect();
                    let ram_v: Vec<f64> = samples.iter().map(|s| s.ram_used_pct).collect();
                    let bat_v: Vec<f64> = samples
                        .iter()
                        .map(|s| s.battery_pct.unwrap_or(0) as f64)
                        .collect();
                    let tmp_v: Vec<f64> = samples
                        .iter()
                        .map(|s| s.temp_c.unwrap_or(0.0).clamp(0.0, 100.0))
                        .collect();
                    let net_v: Vec<f64> = samples
                        .iter()
                        .map(|s| ((s.rx_kbps + s.tx_kbps) / 20.48).clamp(0.0, 100.0))
                        .collect();
                    let mut ser = Vec::new();
                    if self.hist_show_cpu {
                        ser.push(PerfChartSeries {
                            label: "CPU",
                            color: pal().win_blue,
                            values: &cpu_v,
                            fill_alpha: 20,
                            unit_suffix: "%",
                            decimals: 1,
                        });
                    }
                    if self.hist_show_ram {
                        ser.push(PerfChartSeries {
                            label: "RAM",
                            color: pal().win_purple,
                            values: &ram_v,
                            fill_alpha: 18,
                            unit_suffix: "%",
                            decimals: 1,
                        });
                    }
                    if self.hist_show_bat {
                        ser.push(PerfChartSeries {
                            label: tr("Battery", "Batería"),
                            color: pal().win_green,
                            values: &bat_v,
                            fill_alpha: 12,
                            unit_suffix: "%",
                            decimals: 0,
                        });
                    }
                    if self.hist_show_temp {
                        ser.push(PerfChartSeries {
                            label: "Temp",
                            color: pal().win_amber,
                            values: &tmp_v,
                            fill_alpha: 14,
                            unit_suffix: "°C",
                            decimals: 1,
                        });
                    }
                    if self.hist_show_net {
                        ser.push(PerfChartSeries {
                            label: tr("Net norm.", "Red norm."),
                            color: pal().win_teal,
                            values: &net_v,
                            fill_alpha: 14,
                            unit_suffix: "%",
                            decimals: 0,
                        });
                    }
                    draw_interactive_perf_chart(
                        ui,
                        chart_h,
                        samples,
                        0.0,
                        100.0,
                        pal().win_blue,
                        &|y| format!("{y:.0}%"),
                        &ser,
                        &[],
                        None,
                    );
                }
            }
        });

        ui.add_space(8.0);
        // Franja inferior rápida con regreso a Bento + métricas clave de la sesión
        studio_subcard().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add(studio_btn(
                        tr("⬅ Back to Bento Panel", "⬅ Volver al Panel Bento"),
                        pal().neutral_btn_bg,
                    ))
                    .clicked()
                {
                    self.perf_metric = PerfMetric::Overview;
                }
                studio_chip(
                    ui,
                    &format!(
                        "{}: {} ({})",
                        tr("Samples", "Muestras"),
                        summary.count,
                        summary.duration_str
                    ),
                    pal().win_blue,
                );
                studio_chip(
                    ui,
                    &format!(
                        "CPU {} {:.1}% / {} {:.1}%",
                        tr("avg", "prom"),
                        summary.cpu_avg,
                        tr("max", "máx"),
                        summary.cpu_max
                    ),
                    pal().win_teal,
                );
                studio_chip(
                    ui,
                    &format!(
                        "RAM {} {:.0}% / {} {} MB",
                        tr("avg", "prom"),
                        summary.ram_avg,
                        tr("min free", "mín libre"),
                        summary.ram_min_free_mb
                    ),
                    pal().win_purple,
                );
                if let Some(tmax) = summary.temp_max {
                    studio_chip(
                        ui,
                        &format!("{} {tmax:.1}°C", tr("Max temp", "Temp máx")),
                        pal().win_amber,
                    );
                }
            });
        });
    }

    // ==================== PESTAÑA 3 STUDIO: PASAPORTE DE DISPOSITIVO ====================
    fn render_modern_device_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        stats: &PhoneStats,
    ) {
        let sp = self.device_specs.clone();
        let (real_mah, design_mah) = self.real_battery_mah(stats);

        // 1. Cabecera Hero "Pasaporte de Hardware"
        studio_card_accent(pal().win_purple).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let hero_name = if !sp.market_name.is_empty() && sp.market_name != "--" {
                    &sp.market_name
                } else if !stats.model.is_empty() {
                    &stats.model
                } else {
                    tr("Android Device", "Dispositivo Android")
                };
                ui.label(
                    RichText::new(format!("📱 {hero_name}"))
                        .size(18.5)
                        .strong()
                        .color(pal().text),
                );
                if !sp.custom_ui.is_empty() && sp.custom_ui != "--" {
                    studio_chip(ui, &sp.custom_ui, pal().win_purple);
                }
                if !sp.android_release.is_empty() && sp.android_release != "--" {
                    let android_label = if sp.android_release.starts_with("Android ") {
                        sp.android_release.clone()
                    } else {
                        format!("Android {}", sp.android_release)
                    };
                    studio_chip(ui, &android_label, pal().win_green);
                }
                if !sp.soc_name.is_empty() && sp.soc_name != "--" {
                    studio_chip(ui, &sp.soc_name, pal().win_blue);
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(studio_btn(
                            tr("💾 Export .TXT", "💾 Exportar .TXT"),
                            pal().win_teal,
                        ))
                        .clicked()
                    {
                        let report = self.device_specs.to_report_text(stats);
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("ficha_dispositivo_android.txt")
                            .add_filter("TXT", &["txt"])
                            .save_file()
                        {
                            match std::fs::write(&path, report) {
                                Ok(_) => self.show_toast(
                                    format!(
                                        "{} {}",
                                        tr("Spec sheet saved to", "Ficha guardada en"),
                                        path.display()
                                    ),
                                    pal().win_green,
                                    4000,
                                ),
                                Err(e) => {
                                    self.show_toast(format!("Error: {e}"), pal().win_red, 4000)
                                }
                            }
                        }
                    }
                    if ui
                        .add(studio_btn(
                            tr("📋 Copy specs", "📋 Copiar ficha"),
                            pal().neutral_btn_bg,
                        ))
                        .clicked()
                    {
                        ctx.copy_text(self.device_specs.to_report_text(stats));
                        self.show_toast(
                            tr(
                                "Technical specs copied to clipboard.",
                                "Ficha técnica copiada al portapapeles.",
                            ),
                            pal().win_green,
                            3000,
                        );
                    }
                    let scan_lbl = if self.device_specs_loading {
                        tr("⏳ Reading...", "⏳ Leyendo...")
                    } else {
                        tr("↻ Re-scan", "↻ Re-escanear")
                    };
                    if ui
                        .add_enabled(
                            !self.device_specs_loading && stats.connected,
                            studio_btn(scan_lbl, pal().win_blue),
                        )
                        .clicked()
                    {
                        self.request_device_specs(ctx.clone());
                    }
                });
            });

            ui.add_space(8.0);
            // 4 Tiles resumen de hardware
            ui.columns(4, |cols| {
                studio_subcard().show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(tr("🧠 SoC Platform", "🧠 Plataforma SoC"))
                            .size(10.5)
                            .color(pal().muted),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(&sp.soc_name)
                                .size(12.2)
                                .strong()
                                .color(pal().text),
                        )
                        .truncate(),
                    );
                    ui.label(
                        RichText::new(&sp.cores_count)
                            .size(10.5)
                            .color(pal().win_blue),
                    );
                });
                studio_subcard().show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(tr("🖥 Display & Refresh", "🖥 Panel & Refresco"))
                            .size(10.5)
                            .color(pal().muted),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(&sp.screen_resolution)
                                .size(12.2)
                                .strong()
                                .color(pal().text),
                        )
                        .truncate(),
                    );
                    ui.label(
                        RichText::new(&sp.refresh_rate)
                            .size(10.5)
                            .color(pal().win_teal),
                    );
                });
                studio_subcard().show(&mut cols[2], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(tr("💾 Memory & Data", "💾 Memoria & Datos"))
                            .size(10.5)
                            .color(pal().muted),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(&sp.ram_total)
                                .size(12.2)
                                .strong()
                                .color(pal().text),
                        )
                        .truncate(),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(&sp.storage_data)
                                .size(10.5)
                                .color(pal().win_purple),
                        )
                        .truncate(),
                    );
                });
                studio_subcard().show(&mut cols[3], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(tr("🔋 Physical Capacity", "🔋 Capacidad Física"))
                            .size(10.5)
                            .color(pal().muted),
                    );
                    let bat_hero = match (real_mah, design_mah) {
                        (Some(r), Some(d)) if d > 0 => {
                            let pct = ((r as f64 / d as f64) * 100.0).clamp(10.0, 115.0);
                            format!("{r} / {d} mAh ({pct:.0}%)")
                        }
                        _ => sp.battery_design_mah.clone(),
                    };
                    ui.add(
                        egui::Label::new(
                            RichText::new(bat_hero)
                                .size(12.2)
                                .strong()
                                .color(pal().text),
                        )
                        .truncate(),
                    );
                    ui.label(
                        RichText::new(format!("{}: {}", tr("Cycles", "Ciclos"), sp.battery_cycles))
                            .size(10.5)
                            .color(pal().win_green),
                    );
                });
            });
        });

        ui.add_space(8.0);

        // Buscador instantáneo de especificaciones
        studio_subcard().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.device_specs_filter)
                        .desired_width(340.0)
                        .hint_text(tr(
                            "🔍 Filter property, sensor, kernel, IP, codec, Vulkan...",
                            "🔍 Filtrar propiedad, sensor, kernel, IP, códec, Vulkan...",
                        )),
                );
                if !self.device_specs_filter.is_empty()
                    && ui
                        .add(studio_btn(tr("✕ Clear", "✕ Limpiar"), pal().neutral_btn_bg))
                        .clicked()
                {
                    self.device_specs_filter.clear();
                }
                if !sp.fetched_at.is_empty() {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}: {}",
                                tr("Read at", "Lectura"),
                                sp.fetched_at
                            ))
                            .size(10.8)
                            .color(pal().muted),
                        );
                    });
                }
            });
        });

        ui.add_space(8.0);

        let q = self.device_specs_filter.trim().to_ascii_lowercase();
        let sp_clone = self.device_specs.clone();

        ScrollArea::vertical()
            .id_salt("modern_device_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let left_groups: [(&str, Color32, Vec<(&str, &str)>); 4] = [
                    (
                        tr("🪪 Device Identity", "🪪 Identidad del Dispositivo"),
                        pal().win_blue,
                        vec![
                            (
                                tr("Commercial name", "Nombre comercial"),
                                &sp_clone.market_name,
                            ),
                            (
                                tr("Manufacturer / Brand", "Fabricante / Marca"),
                                &sp_clone.manufacturer,
                            ),
                            (tr("Technical model", "Modelo técnico"), &sp_clone.model),
                            (
                                tr("Codename / Board", "Codename / Placa"),
                                &sp_clone.codename,
                            ),
                            (
                                tr("Base platform", "Plataforma base"),
                                &sp_clone.board_platform,
                            ),
                            (
                                tr("Serial number", "N.º de serie"),
                                &sp_clone.hardware_serial,
                            ),
                            (
                                tr("ADB endpoint", "Endpoint ADB"),
                                &sp_clone.connection_endpoint,
                            ),
                        ],
                    ),
                    (
                        tr(
                            "🧠 Processor (SoC) & GPU Graphics",
                            "🧠 Procesador (SoC) y Gráficos GPU",
                        ),
                        pal().rust_orange,
                        vec![
                            (tr("Commercial SoC", "SoC comercial"), &sp_clone.soc_name),
                            (tr("Architecture", "Arquitectura"), &sp_clone.cpu_arch),
                            (
                                tr("Supported ABIs", "ABIs soportadas"),
                                &sp_clone.supported_abis,
                            ),
                            (tr("Cores", "Núcleos"), &sp_clone.cores_count),
                            (
                                tr("Cluster topology", "Topología clústeres"),
                                &sp_clone.cpu_clusters,
                            ),
                            (tr("CPU governor", "Gobernador CPU"), &sp_clone.cpu_governor),
                            ("GPU Renderer", &sp_clone.gpu_renderer),
                            ("OpenGL ES", &sp_clone.opengl_version),
                            (
                                tr("Vulkan support", "Soporte Vulkan"),
                                &sp_clone.vulkan_support,
                            ),
                        ],
                    ),
                    (
                        tr(
                            "🖥 Display & HDR Capabilities",
                            "🖥 Pantalla y Capacidades HDR",
                        ),
                        pal().win_teal,
                        vec![
                            (tr("Resolution", "Resolución"), &sp_clone.screen_resolution),
                            (tr("DPI density", "Densidad DPI"), &sp_clone.screen_density),
                            (
                                tr("Estimated diagonal", "Diagonal estimada"),
                                &sp_clone.screen_size_inches,
                            ),
                            (
                                tr("Refresh rates", "Tasas de refresco"),
                                &sp_clone.refresh_rate,
                            ),
                            (
                                tr("HDR formats", "Formatos HDR"),
                                &sp_clone.hdr_capabilities,
                            ),
                        ],
                    ),
                    (
                        tr("🔋 Physical Battery", "🔋 Batería Física"),
                        pal().win_green,
                        vec![
                            (
                                tr("Design capacity", "Capacidad diseño"),
                                &sp_clone.battery_design_mah,
                            ),
                            (
                                tr("Current full charge", "Carga completa actual"),
                                &sp_clone.battery_current_full_mah,
                            ),
                            (tr("Technology", "Tecnología"), &sp_clone.battery_technology),
                            (
                                tr("Charge cycles", "Ciclos de carga"),
                                &sp_clone.battery_cycles,
                            ),
                        ],
                    ),
                ];

                let right_groups: [(&str, Color32, Vec<(&str, &str)>); 3] = [
                    (
                        tr("💾 Memory & Partitions", "💾 Memoria y Particiones"),
                        pal().win_purple,
                        vec![
                            (tr("Physical RAM", "RAM Física"), &sp_clone.ram_total),
                            ("ZRAM / Swap", &sp_clone.zram_swap),
                            ("Dalvik Heap", &sp_clone.dalvik_heap),
                            (
                                tr("/data partition", "Partición /data"),
                                &sp_clone.storage_data,
                            ),
                            (
                                tr("/system partition", "Partición /system"),
                                &sp_clone.storage_system,
                            ),
                            (
                                tr("Installed packages", "Paquetes instalados"),
                                &sp_clone.installed_apps,
                            ),
                        ],
                    ),
                    (
                        tr(
                            "🛡 Operating System, Kernel & Security",
                            "🛡 Sistema Operativo, Kernel y Seguridad",
                        ),
                        pal().win_blue,
                        vec![
                            (
                                tr("Android version", "Versión Android"),
                                &sp_clone.android_release,
                            ),
                            (tr("OEM layer", "Capa OEM"), &sp_clone.custom_ui),
                            (
                                tr("Security patch", "Parche seguridad"),
                                &sp_clone.security_patch,
                            ),
                            (
                                tr("Build compilation", "Compilación Build"),
                                &sp_clone.build_id,
                            ),
                            ("Linux Kernel", &sp_clone.kernel_version),
                            ("Bootloader", &sp_clone.bootloader_state),
                            (
                                tr("SELinux / Encryption", "SELinux / Cifrado"),
                                &sp_clone.encryption_selinux,
                            ),
                            (
                                tr("Locale / Timezone", "Idioma / Zona"),
                                &sp_clone.locale_timezone,
                            ),
                            ("Fingerprint", &sp_clone.fingerprint),
                        ],
                    ),
                    (
                        tr(
                            "📡 Connectivity, Radio & Network",
                            "📡 Conectividad, Radio y Red",
                        ),
                        pal().win_amber,
                        vec![
                            (tr("SIM carrier", "Operador SIM"), &sp_clone.sim_operator),
                            (
                                tr("Mobile network type", "Tipo red móvil"),
                                &sp_clone.mobile_network_type,
                            ),
                            (
                                tr("Baseband / Modem", "Baseband / Módem"),
                                &sp_clone.baseband,
                            ),
                            (tr("Local Wi-Fi IP", "IP Wi-Fi local"), &sp_clone.wifi_ip),
                            (tr("Wi-Fi MAC Address", "MAC Wi-Fi"), &sp_clone.wifi_mac),
                        ],
                    ),
                ];

                ui.columns(2, |cols| {
                    for (title, acc, rows) in left_groups {
                        Self::render_modern_spec_group(&mut cols[0], ctx, title, acc, &rows, &q);
                    }
                    for (title, acc, rows) in right_groups {
                        Self::render_modern_spec_group(&mut cols[1], ctx, title, acc, &rows, &q);
                    }

                    // Matriz visual de sensores y capacidades de hardware en chips
                    if !sp_clone.hardware_features.is_empty() {
                        let feat_filtered: Vec<&(String, bool)> = sp_clone
                            .hardware_features
                            .iter()
                            .filter(|(k, _)| q.is_empty() || k.to_ascii_lowercase().contains(&q))
                            .collect();
                        if !feat_filtered.is_empty() {
                            studio_card_accent(pal().win_green).show(&mut cols[1], |ui| {
                                ui.set_width(ui.available_width());
                                studio_section_title(
                                    ui,
                                    tr(
                                        "🧩 Sensors & Physical Modules Matrix",
                                        "🧩 Matriz de Sensores y Módulos Físicos",
                                    ),
                                    tr(
                                        "Direct detection from device PackageManager",
                                        "Detección directa desde PackageManager del dispositivo",
                                    ),
                                    pal().win_green,
                                );
                                ui.add_space(8.0);
                                let cell_w = 150.0_f32;
                                let n_cols = ((ui.available_width() / (cell_w + 6.0)).floor()
                                    as usize)
                                    .max(1);
                                egui::Grid::new("sensor_matrix_grid")
                                    .spacing(Vec2::new(6.0, 6.0))
                                    .show(ui, |ui| {
                                        for (i, (name, ok)) in feat_filtered.into_iter().enumerate()
                                        {
                                            let chip_lbl = format!(
                                                "{} {}",
                                                if *ok { "✓" } else { "✕" },
                                                short_feature_name(name)
                                            );
                                            let accent =
                                                if *ok { pal().win_green } else { pal().muted };
                                            ui.allocate_ui(Vec2::new(cell_w, 24.0), |ui| {
                                                ui.set_max_width(cell_w);
                                                Frame::none()
                                                    .fill(tint(
                                                        accent,
                                                        if pal().is_light { 26 } else { 40 },
                                                    ))
                                                    .stroke(Stroke::new(1.0_f32, tint(accent, 110)))
                                                    .rounding(Rounding::same(99.0))
                                                    .inner_margin(Margin::symmetric(8.0, 3.0))
                                                    .show(ui, |ui| {
                                                        ui.set_width(cell_w - 18.0);
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new(chip_lbl)
                                                                    .size(10.6)
                                                                    .strong()
                                                                    .color(accent),
                                                            )
                                                            .truncate(),
                                                        )
                                                        .on_hover_text(name);
                                                    });
                                            });
                                            if (i + 1) % n_cols == 0 {
                                                ui.end_row();
                                            }
                                        }
                                    });
                            });
                        }
                    }
                });
            });
    }

    fn render_modern_spec_group(
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        title: &str,
        accent: Color32,
        rows: &[(&str, &str)],
        q: &str,
    ) {
        let matched: Vec<(&str, &str)> = rows
            .iter()
            .copied()
            .filter(|(k, v)| {
                q.is_empty()
                    || k.to_ascii_lowercase().contains(q)
                    || v.to_ascii_lowercase().contains(q)
            })
            .collect();
        if matched.is_empty() {
            return;
        }
        studio_card_accent(accent).show(ui, |ui| {
            ui.set_width(ui.available_width());
            studio_section_title(ui, title, "", accent);
            ui.add_space(6.0);
            for (k, v) in matched {
                studio_subcard().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Label::new(RichText::new(k).size(11.2).color(pal().muted))
                                .truncate(),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let val_txt = if v.is_empty() { "--" } else { v };
                            let resp = ui.add(
                                egui::Label::new(
                                    RichText::new(val_txt).size(11.6).strong().color(pal().text),
                                )
                                .truncate()
                                .sense(Sense::click()),
                            );
                            if resp
                                .on_hover_text(if is_en() {
                                    format!("{val_txt}\n\nClick to copy value")
                                } else {
                                    format!("{val_txt}\n\nClic para copiar valor")
                                })
                                .clicked()
                            {
                                ctx.copy_text(val_txt.to_string());
                            }
                        });
                    });
                });
                ui.add_space(3.0);
            }
        });
        ui.add_space(8.0);
    }

    pub(super) fn trigger_folder_analysis(&mut self, ctx: egui::Context) {
        if self.folders_busy {
            return;
        }
        self.folders_busy = true;
        self.show_toast(
            tr(
                "🔍 Inspecting /sdcard folders in read-only mode...",
                "🔍 Inspeccionando carpetas de /sdcard en modo solo lectura...",
            ),
            pal().win_amber,
            0,
        );
        let eng = Arc::clone(&self.engine);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let (ok, list, msg) = eng.analyze_folders_readonly();
            let _ = tx.send(UiEvent::FoldersAnalyzed(ok, list, msg));
            ctx.request_repaint();
        });
    }

    pub(super) fn render_cpu_cores_grid(&self, ui: &mut egui::Ui, stats: &PhoneStats, height: f32) {
        let full_w = ui.available_width().max(200.0);
        Frame::none()
            .fill(pal().card_alt)
            .stroke(Stroke::new(1.0_f32, pal().border))
            .rounding(Rounding::same(8.0))
            .inner_margin(Margin::same(8.0))
            .show(ui, |ui| {
                let in_w = (full_w - 18.0).max(180.0);
                let in_h = (height - 18.0).max(80.0);
                ui.set_min_width(in_w);
                ui.set_max_width(in_w);
                ui.set_min_height(in_h);
                ui.set_max_height(in_h);

                if stats.cpu_cores_live.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            RichText::new(tr(
                                "Connecting logical core telemetry...",
                                "Conectando telemetría de núcleos lógicos...",
                            ))
                            .size(13.0)
                            .color(pal().muted),
                        );
                    });
                    return;
                }

                let n = stats.cpu_cores_live.len();
                let cols_count = if n >= 8 {
                    4
                } else if n >= 5 {
                    3
                } else {
                    2
                };
                let rows_count = n.div_ceil(cols_count).max(1);
                let max_cluster_mhz = stats
                    .cpu_cores_live
                    .iter()
                    .map(|c| c.max_mhz)
                    .max()
                    .unwrap_or(0);
                let min_cluster_mhz = stats
                    .cpu_cores_live
                    .iter()
                    .map(|c| c.max_mhz)
                    .filter(|&m| m > 0)
                    .min()
                    .unwrap_or(0);

                ScrollArea::vertical()
                    .id_salt("cpu_cores_grid_scroll")
                    .auto_shrink([false, false])
                    .max_height(in_h)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        let gap = 7.0;
                        let card_w = ((ui.available_width() - gap * (cols_count as f32 - 1.0))
                            / cols_count as f32)
                            .floor()
                            .max(96.0);
                        let card_h = ((in_h - gap * (rows_count as f32 - 1.0)) / rows_count as f32)
                            .floor()
                            .max(82.0);

                        for (r_idx, row_chunks) in
                            stats.cpu_cores_live.chunks(cols_count).enumerate()
                        {
                            if r_idx > 0 {
                                ui.add_space(gap);
                            }
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                for core in row_chunks {
                                    let pct = core.effective_pct() as f32;
                                    let tier_col = if max_cluster_mhz > min_cluster_mhz + 250 {
                                        if core.max_mhz >= max_cluster_mhz.saturating_sub(80) {
                                            pal().rust_orange
                                        } else if core.max_mhz > min_cluster_mhz + 150 {
                                            pal().win_purple
                                        } else {
                                            pal().win_blue
                                        }
                                    } else {
                                        pal().win_blue
                                    };
                                    let tier_lbl = if max_cluster_mhz > min_cluster_mhz + 250 {
                                        if core.max_mhz >= max_cluster_mhz.saturating_sub(80) {
                                            "Prime"
                                        } else if core.max_mhz > min_cluster_mhz + 150 {
                                            "Perf"
                                        } else {
                                            tr("Effic", "Efic")
                                        }
                                    } else {
                                        "Core"
                                    };

                                    let (c_rect, _) = ui.allocate_exact_size(
                                        Vec2::new(card_w, card_h),
                                        Sense::hover(),
                                    );
                                    let p = ui.painter_at(c_rect);
                                    p.rect_filled(c_rect, 6.0, pal().card_bg);
                                    p.rect_stroke(
                                        c_rect,
                                        6.0,
                                        Stroke::new(1.0_f32, tier_col.gamma_multiply(0.55)),
                                    );

                                    p.text(
                                        Pos2::new(c_rect.left() + 8.0, c_rect.top() + 6.0),
                                        egui::Align2::LEFT_TOP,
                                        format!("CPU {} · {tier_lbl}", core.index),
                                        FontId::proportional(11.0),
                                        pal().text,
                                    );
                                    p.text(
                                        Pos2::new(c_rect.right() - 8.0, c_rect.top() + 6.0),
                                        egui::Align2::RIGHT_TOP,
                                        format!("{pct:.0}%"),
                                        FontId::proportional(11.5),
                                        tier_col,
                                    );

                                    let freq_str = if core.cur_mhz > 0 && core.max_mhz > 0 {
                                        format!(
                                            "{:.2} / {:.2} GHz",
                                            core.cur_mhz as f64 / 1000.0,
                                            core.max_mhz as f64 / 1000.0
                                        )
                                    } else if core.cur_mhz > 0 {
                                        format!("{} MHz", core.cur_mhz)
                                    } else {
                                        tr("Rest / DVFS", "Reposo / DVFS").to_string()
                                    };
                                    p.text(
                                        Pos2::new(c_rect.left() + 8.0, c_rect.bottom() - 5.0),
                                        egui::Align2::LEFT_BOTTOM,
                                        freq_str,
                                        FontId::proportional(9.8),
                                        pal().muted,
                                    );

                                    let g_rect = Rect::from_min_max(
                                        Pos2::new(c_rect.left() + 6.0, c_rect.top() + 23.0),
                                        Pos2::new(c_rect.right() - 6.0, c_rect.bottom() - 19.0),
                                    );
                                    if g_rect.height() >= 16.0 && g_rect.width() >= 30.0 {
                                        p.rect_filled(g_rect, 3.0, pal().chart_bg);
                                        let mid_y = g_rect.center().y;
                                        p.line_segment(
                                            [
                                                Pos2::new(g_rect.left(), mid_y),
                                                Pos2::new(g_rect.right(), mid_y),
                                            ],
                                            Stroke::new(1.0_f32, pal().chart_grid),
                                        );
                                        if let Some(sp) = self.core_sparks.get(core.index) {
                                            paint_spark_area(&p, g_rect, sp, tier_col, 42);
                                        }
                                    }
                                }
                            });
                        }
                    });
            });
    }

    pub(super) fn render_storage_inspector(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        stats: &PhoneStats,
        height: f32,
    ) {
        let full_w = ui.available_width().max(220.0);
        Frame::none()
            .fill(pal().card_alt)
            .stroke(Stroke::new(1.0_f32, pal().border))
            .rounding(Rounding::same(8.0))
            .inner_margin(Margin::same(10.0))
            .show(ui, |ui| {
                let in_w = (full_w - 22.0).max(200.0);
                let in_h = (height - 22.0).max(90.0);
                ui.set_min_width(in_w);
                ui.set_max_width(in_w);
                ui.set_min_height(in_h);
                ui.set_max_height(in_h);
                ui.spacing_mut().item_spacing.y = 4.0;

                let pct = stats.storage_pct.clamp(0, 100);
                let sto_col = if pct >= 90 {
                    pal().win_red
                } else if pct >= 78 {
                    pal().win_amber
                } else {
                    pal().win_teal
                };
                let status_txt = if !stats.connected {
                    tr(
                        "Connect the device to read the /data partition",
                        "Conecta el dispositivo para leer la partición /data",
                    )
                } else if pct >= 90 {
                    tr(
                        "⚠ Critical space (<10% free): may reduce UFS/eMMC write speeds",
                        "⚠ Espacio crítico (<10% libre): puede reducir la velocidad de escritura UFS/eMMC",
                    )
                } else if pct >= 78 {
                    tr(
                        "Moderate space: periodically clearing temporary caches is recommended",
                        "Espacio moderado: se recomienda limpiar cachés temporales periódicamente",
                    )
                } else {
                    tr(
                        "✓ Optimal storage health: plenty of headroom for TRIM and system cache",
                        "✓ Salud de almacenamiento óptima: holgura suficiente para TRIM y caché del sistema",
                    )
                };

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{}: {} {} {} ({pct}% · {} {})",
                            tr("/data partition", "Partición /data"),
                            stats.storage_used,
                            tr("used of", "ocupados de"),
                            stats.storage_size,
                            stats.storage_avail,
                            tr("free", "libres")
                        ))
                        .size(13.0)
                        .strong()
                        .color(pal().text),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if ui
                            .add_enabled(
                                stats.connected && !self.busy_action,
                                studio_btn(tr("🧹 Safe cache clean", "🧹 Limpiar caché segura"), pal().win_teal),
                            )
                            .clicked()
                        {
                            self.spawn_action(
                                ctx.clone(),
                                tr(
                                    "🧹 Safely clearing temporary caches...",
                                    "🧹 Limpiando cachés temporales de forma segura...",
                                ),
                                |e| e.free_storage_safe(),
                            );
                        }
                        if ui
                            .add_enabled(
                                stats.connected && !self.folders_busy,
                                studio_btn(
                                    if self.folders_busy {
                                        tr("⏳ Scanning...", "⏳ Escaneando...")
                                    } else {
                                        tr("🔍 Analyze /sdcard", "🔍 Analizar /sdcard")
                                    },
                                    pal().win_blue,
                                ),
                            )
                            .on_hover_text(tr(
                                "Scan folder sizes on /sdcard in read-only mode",
                                "Escanear peso de carpetas en /sdcard en modo solo lectura",
                            ))
                            .clicked()
                        {
                            self.trigger_folder_analysis(ctx.clone());
                        }
                    });
                });
                ui.add(
                    egui::Label::new(RichText::new(status_txt).size(10.8).color(pal().muted))
                        .truncate(),
                );

                let bar_w = ui.available_width().max(120.0);
                let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(bar_w, 20.0), Sense::hover());
                let bp = ui.painter_at(bar_rect);
                bp.rect_filled(bar_rect, 4.0, pal().chart_bg);
                let fill_w = (bar_rect.width() * (pct as f32 / 100.0)).clamp(0.0, bar_rect.width());
                if fill_w > 1.0 {
                    let used_r =
                        Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, bar_rect.height()));
                    bp.rect_filled(used_r, 4.0, sto_col);
                }
                bp.rect_stroke(bar_rect, 4.0, Stroke::new(1.0_f32, pal().border_hi));
                bp.text(
                    bar_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!(
                        "{}: {} ({pct}%)   ·   {}: {}",
                        tr("Used", "Ocupado"),
                        stats.storage_used,
                        tr("Free", "Libre"),
                        stats.storage_avail
                    ),
                    FontId::proportional(10.8),
                    if pct > 48 && !pal().is_light {
                        Color32::WHITE
                    } else {
                        pal().text
                    },
                );

                ui.separator();

                if self.folders.is_empty() {
                    let rem_empty = ui.available_height().max(24.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(ui.available_width(), rem_empty),
                        Layout::centered_and_justified(egui::Direction::TopDown),
                        |ui| {
                            let hint = if self.folders_busy {
                                tr(
                                    "🔍 Analyzing /sdcard directories in safe read-only mode...",
                                    "🔍 Analizando directorios de /sdcard en modo seguro de solo lectura...",
                                )
                            } else if !self.folders_msg.is_empty() {
                                &self.folders_msg
                            } else {
                                tr(
                                    "Click \"🔍 Analyze /sdcard\" to see which folders (DCIM, Download, Android, WhatsApp, Movies...) take the most space.",
                                    tr("Press «🔍 Analyze /sdcard» to see which folders (DCIM, Download, Android, WhatsApp, Movies...) occupy more space.", "Pulsa «🔍 Analizar /sdcard» para ver qué carpetas (DCIM, Download, Android, WhatsApp, Movies...) ocupan más espacio."),
                                )
                            };
                            ui.label(RichText::new(hint).size(11.5).color(pal().muted));
                        },
                    );
                } else {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(tr(
                                "Folder breakdown on /sdcard (read-only)",
                                "Distribución por carpetas en /sdcard (solo lectura)",
                            ))
                                .size(11.5)
                                .strong()
                                .color(pal().text),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(&self.folders_msg).size(10.5).color(pal().muted));
                        });
                    });

                    let max_kb = self
                        .folders
                        .iter()
                        .map(|f| f.size_kb)
                        .max()
                        .unwrap_or(1)
                        .max(1) as f32;
                    let total_scan_kb: i64 =
                        self.folders.iter().map(|f| f.size_kb).sum::<i64>().max(1);
                    let scroll_rem_h = ui.available_height().max(40.0);

                    ScrollArea::vertical()
                        .id_salt("perf_storage_folders_scroll")
                        .auto_shrink([false, false])
                        .max_height(scroll_rem_h)
                        .show(ui, |ui| {
                            for (idx, f) in self.folders.iter().enumerate() {
                                let share_pct = (f.size_kb as f64 / total_scan_kb as f64) * 100.0;
                                let bar_col = match idx {
                                    0 => pal().rust_orange,
                                    1 => pal().win_amber,
                                    2 => pal().win_purple,
                                    _ => pal().win_blue,
                                };
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("📁 {}", f.label))
                                            .size(11.2)
                                            .strong()
                                            .color(pal().text),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} ({share_pct:.1}%)",
                                                f.size_display
                                            ))
                                            .size(11.2)
                                            .strong()
                                            .color(bar_col),
                                        );
                                    });
                                });
                                let frac = (f.size_kb as f32 / max_kb).clamp(0.02, 1.0);
                                ui.add(
                                    egui::ProgressBar::new(frac)
                                        .desired_height(6.0)
                                        .fill(bar_col),
                                );
                                ui.add_space(3.0);
                            }
                        });
                }
            });
    }
}
