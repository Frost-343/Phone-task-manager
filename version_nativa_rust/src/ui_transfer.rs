use super::ui_modern::*;
use super::*;
use crate::companion_lan::{format_bytes, TransferDir, PHONE_HTTP_PORT};

impl MonitorApp {
    pub(super) fn open_simple_connect_modal(&mut self) {
        self.lan.send_discovery_burst();
        if let Some((url, width, modules)) = self.lan.generate_simple_qr_matrix() {
            self.simple_qr_url = url;
            self.simple_qr_width = width;
            self.simple_qr_modules = modules;
        }
        self.show_simple_connect_window = true;
    }

    // ==================== MODAL: CONEXIÓN SIMPLE SIN OPCIONES DE DESARROLLADOR ====================
    pub(super) fn render_simple_connect_modal(&mut self, ctx: &egui::Context) {
        if !self.show_simple_connect_window {
            return;
        }
        let snap = self.lan.get_snapshot();
        let mut open = self.show_simple_connect_window;
        egui::Window::new(tr(
            "⚡ Simple Connect (No Developer Options)",
            "⚡ Conexión Simple (Sin Opciones de Desarrollador)",
        ))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(540.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(tr(
                        "Connect your phone in seconds using Monitor Compañero v0.4.0 on the same Wi-Fi or Hotspot. No USB cable or Developer Options needed!",
                        tr("Connect your phone in seconds using the Monitor Companion v0.4.0 app on the same Wi-Fi or Hotspot. No USB cable or Developer Options needed!", "Conecta tu móvil en segundos usando la app Monitor Compañero v0.4.0 en el mismo Wi-Fi o Hotspot. ¡Sin cable USB ni Opciones de Desarrollador!"),
                    ))
                    .size(12.0)
                    .color(pal().muted),
                );
                ui.add_space(8.0);

                // Estado activo si ya está conectado
                if let Some(peer) = &snap.peer {
                    studio_card_accent(pal().win_green).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "● {} {} ({}:{})",
                                    tr("Connected to", "Conectado a"),
                                    peer.name,
                                    peer.ip,
                                    peer.port
                                ))
                                .size(13.0)
                                .strong()
                                .color(pal().win_green),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(studio_btn(tr("Disconnect", "Desconectar"), pal().win_red))
                                    .clicked()
                                {
                                    self.lan.disconnect_phone();
                                    self.show_toast(
                                        tr(
                                            "Disconnected from phone (Direct Wi-Fi).",
                                            "Desconectado del móvil (Wi-Fi Directo).",
                                        ),
                                        pal().win_amber,
                                        3000,
                                    );
                                }
                                if ui
                                    .add(studio_btn(tr("⇄ Go to Transfer", "⇄ Ir a Transferir"), pal().win_green))
                                    .clicked()
                                {
                                    self.switch_tools_subtab(ctx, ToolsSubTab::Transfer);
                                    self.show_simple_connect_window = false;
                                }
                            });
                        });
                    });
                    ui.add_space(8.0);
                }

                ui.columns(2, |cols| {
                    // Columna 1: Radar automático + IP manual
                    cols[0].vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr("📡 1. Wi-Fi Radar (1 click)", "📡 1. Radar Wi-Fi (1 clic)"))
                                    .size(12.5)
                                    .strong()
                                    .color(pal().text),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(studio_btn(tr("↻ Search", "↻ Buscar"), pal().neutral_btn_bg))
                                    .clicked()
                                {
                                    self.lan.send_discovery_burst();
                                }
                            });
                        });
                        ui.add_space(4.0);

                        studio_subcard().show(ui, |ui| {
                            ui.set_min_height(135.0);
                            if snap.discovered.is_empty() {
                                ui.label(
                                    RichText::new(tr(
                                        "Searching for phones with Monitor Compañero open on your Wi-Fi network...\n\nIf it doesn't appear in 3s, scan the QR on the right or enter the phone IP below.",
                                        tr("Searching for devices with Monitor Companion open in your Wi-Fi network...\n\nIf not found in 3 seconds, scan the QR on the right or enter the mobile's IP below.", "Buscando teléfonos con Monitor Compañero abierto en tu red Wi-Fi...\n\nSi no aparece en 3 s, escanea el QR de la derecha o escribe la IP del móvil abajo."),
                                    ))
                                    .size(11.3)
                                    .color(pal().muted),
                                );
                            } else {
                                for dev in &snap.discovered {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(format!("📱 {}", dev.brand_model))
                                                    .size(12.2)
                                                    .strong()
                                                    .color(pal().text),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · PIN {} · 🔋{}% · {:.1}°C",
                                                    dev.ip, dev.pin, dev.battery_pct, dev.temp_c
                                                ))
                                                .size(10.8)
                                                .color(pal().muted),
                                            );
                                        });
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if ui
                                                .add(studio_btn(tr("⚡ Connect", "⚡ Conectar"), pal().win_green))
                                                .clicked()
                                            {
                                                let lan = Arc::clone(&self.lan);
                                                let ip = dev.ip.clone();
                                                let port = dev.port;
                                                let pin = dev.pin.clone();
                                                let tx = self.tx.clone();
                                                let ctx2 = ctx.clone();
                                                self.busy_action = true;
                                                let msg = if current_lang() == AppLang::En {
                                                    format!("⚡ Connecting to {} ({ip})...", dev.brand_model)
                                                } else {
                                                    if is_en() { format!("⚡ Connecting to {} ({ip})...", dev.brand_model) } else { format!("⚡ Conectando a {} ({ip})...", dev.brand_model) }
                                                };
                                                self.show_toast(msg, pal().win_amber, 0);
                                                thread::spawn(move || {
                                                    let res = lan.connect_to_phone(ip, port, pin);
                                                    let _ = tx.send(UiEvent::Toast(res, false));
                                                    ctx2.request_repaint();
                                                });
                                            }
                                        });
                                    });
                                    ui.separator();
                                }
                            }
                        });

                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(tr("🔗 3. Manual connection (phone IP)", "🔗 3. Conexión manual (IP del móvil)"))
                                .size(12.0)
                                .strong()
                                .color(pal().text),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.simple_ip_input)
                                    .desired_width(135.0)
                                    .hint_text("192.168.1.45"),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.simple_pin_input)
                                    .desired_width(54.0)
                                    .hint_text("PIN"),
                            );
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn(tr("Connect", "Conectar"), pal().win_blue),
                                )
                                .clicked()
                            {
                                let raw = self.simple_ip_input.trim().to_string();
                                let (ip, port) = if let Some((h, p)) = raw.split_once(':') {
                                    (h.trim().to_string(), p.trim().parse::<u16>().unwrap_or(PHONE_HTTP_PORT))
                                } else {
                                    (raw, PHONE_HTTP_PORT)
                                };
                                let pin = self.simple_pin_input.trim().to_string();
                                let lan = Arc::clone(&self.lan);
                                let tx = self.tx.clone();
                                let ctx2 = ctx.clone();
                                self.busy_action = true;
                                let msg = if current_lang() == AppLang::En {
                                    format!("🔗 Connecting to {ip}:{port}...")
                                } else {
                                    if is_en() { format!("🔗 Connecting to {ip}:{port}...") } else { format!("🔗 Conectando a {ip}:{port}...") }
                                };
                                self.show_toast(msg, pal().win_amber, 0);
                                thread::spawn(move || {
                                    let res = lan.connect_to_phone(ip, port, pin);
                                    let _ = tx.send(UiEvent::Toast(res, false));
                                    ctx2.request_repaint();
                                });
                            }
                        });
                    });

                    // Columna 2: Código QR Directo (Cámara Normal)
                    cols[1].vertical_centered(|ui| {
                        ui.label(
                            RichText::new(tr("📷 2. Scan with your normal camera", "📷 2. Escanea con tu cámara normal"))
                                .size(12.5)
                                .strong()
                                .color(pal().text),
                        );
                        ui.label(
                            RichText::new(tr(
                                "No Developer Options · Pair the app or send directly from the browser",
                                "Sin Opciones de Desarrollador · Vincula la app o envía directo desde el navegador",
                            ))
                            .size(10.8)
                            .color(pal().muted),
                        );
                        ui.add_space(6.0);

                        if self.simple_qr_width > 0 && !self.simple_qr_modules.is_empty() {
                            let qr_px = 188.0;
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(qr_px), Sense::hover());
                            let painter = ui.painter();
                            painter.rect_filled(rect, 10.0, Color32::WHITE);
                            let quiet = 10.0;
                            let inner = rect.shrink(quiet);
                            let cell = inner.width() / self.simple_qr_width as f32;
                            for y in 0..self.simple_qr_width {
                                for x in 0..self.simple_qr_width {
                                    if self.simple_qr_modules[y * self.simple_qr_width + x] {
                                        let r = Rect::from_min_size(
                                            Pos2::new(
                                                inner.left() + x as f32 * cell,
                                                inner.top() + y as f32 * cell,
                                            ),
                                            Vec2::splat(cell + 0.3),
                                        );
                                        painter.rect_filled(r, 0.0, Color32::BLACK);
                                    }
                                }
                            }
                        }
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!(
                                "PC: {}:{}\nPIN PC: {}",
                                snap.pc_ip, snap.pc_port, snap.pc_pin
                            ))
                            .size(11.3)
                            .monospace()
                            .strong()
                            .color(pal().win_teal),
                        );
                    });
                });
            });
        self.show_simple_connect_window = open;
    }

    // ==================== SUB-PESTAÑA WI-FI DIRECTO: TRANSFERENCIA PC <-> MÓVIL (REDISEÑO) ====================
    pub(super) fn render_wifi_transfer_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let snap = self.lan.get_snapshot();
        let connected = snap.peer.is_some();

        // Auto-escaneo inteligente de la carpeta de recibidos en PC
        let need_disk_scan = self.transfer_disk_last_dir != snap.download_dir
            || self.transfer_disk_last_hist_len != snap.history.len()
            || (self.transfer_subview == TransferSubView::ReceivedDisk
                && self.transfer_disk_last_scan.elapsed() >= Duration::from_secs(4));
        if need_disk_scan {
            self.refresh_transfer_disk_files(&snap.download_dir, snap.history.len());
        }

        // Contadores de sesión
        let sent_count = snap
            .history
            .iter()
            .filter(|h| h.ok && h.direction == TransferDir::PcToPhone)
            .count();
        let recv_count = snap
            .history
            .iter()
            .filter(|h| h.ok && h.direction == TransferDir::PhoneToPc)
            .count();

        // 1. BARRA SUPERIOR COMPACTA DE CONEXIÓN Y ESTADO
        let header_accent = if connected {
            pal().win_green
        } else {
            pal().win_teal
        };
        studio_card_accent(header_accent).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                // Izquierda: Estado y telemetría de enlace
                ui.vertical(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        let (dot_txt, dot_col) = if connected {
                            (tr("● CONNECTED", "● CONECTADO"), pal().win_green)
                        } else {
                            (tr("○ WAITING", "○ EN ESPERA"), pal().win_teal)
                        };
                        studio_chip(ui, dot_txt, dot_col);
                        ui.label(
                            RichText::new(tr(
                                "Direct Wi-Fi Transfer",
                                "Transferencia Wi-Fi Directo",
                            ))
                            .size(15.0)
                            .strong()
                            .color(pal().text),
                        );
                        if sent_count > 0 {
                            studio_chip(ui, &format!("↑ {sent_count}"), pal().win_green);
                        }
                        if recv_count > 0 {
                            studio_chip(ui, &format!("↓ {recv_count}"), pal().win_purple);
                        }
                    });
                    ui.add_space(2.0);
                    if let Some(peer) = &snap.peer {
                        ui.label(
                            RichText::new(format!(
                                "{} ({}:{})  ·  {} {}  ·  {}: {}",
                                peer.name,
                                peer.ip,
                                peer.port,
                                tr("Session", "Sesión"),
                                self.lan.get_connected_duration_str(),
                                tr("Dest", "Destino"),
                                snap.download_dir.display()
                            ))
                            .size(11.3)
                            .color(pal().muted),
                        );
                    } else {
                        ui.label(
                            RichText::new(format!(
                                "{} {}:{}  ·  PIN {}  ·  {}: {}",
                                tr("PC ready at", "PC lista en"),
                                snap.pc_ip,
                                snap.pc_port,
                                snap.pc_pin,
                                tr("Dest", "Destino"),
                                snap.download_dir.display()
                            ))
                            .size(11.3)
                            .color(pal().muted),
                        );
                    }
                });

                // Derecha: Acciones de conexión y carpeta destino (sin solapar en ventanas estrechas)
                let mut render_header_actions = |ui: &mut egui::Ui| {
                    if connected {
                        if ui
                            .add(studio_btn(tr("Disconnect", "Desconectar"), pal().win_red))
                            .clicked()
                        {
                            self.lan.disconnect_phone();
                        }
                        if let Some(peer) = &snap.peer {
                            let web_url = format!("http://{}:{}", peer.ip, peer.port);
                            if ui
                                .add(studio_btn(
                                    tr("🌐 Phone Web", "🌐 Web Móvil"),
                                    pal().win_purple,
                                ))
                                .on_hover_text(format!(
                                    "{} ({web_url})",
                                    tr("Open phone web UI", "Abrir interfaz web del móvil")
                                ))
                                .clicked()
                            {
                                let _ = open_in_explorer(&web_url);
                            }
                        }
                    } else if ui
                        .add(studio_btn(
                            tr("⚡ Connect / QR", "⚡ Conectar / QR"),
                            pal().win_green,
                        ))
                        .clicked()
                    {
                        self.open_simple_connect_modal();
                    }

                    if connected
                        && ui
                            .add(studio_btn("📷 QR", pal().neutral_btn_bg))
                            .on_hover_text(tr(
                                "Show QR code / Simple Connect",
                                "Mostrar código QR / Conexión Simple",
                            ))
                            .clicked()
                    {
                        self.open_simple_connect_modal();
                    }

                    if ui
                        .add(studio_btn(
                            tr("⚙ Folder", "⚙ Destino"),
                            pal().neutral_btn_bg,
                        ))
                        .on_hover_text(tr(
                            "Change folder where received files are saved",
                            "Cambiar carpeta donde se guardan los archivos recibidos",
                        ))
                        .clicked()
                    {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            self.lan.set_download_dir(folder);
                        }
                    }

                    if ui
                        .add(studio_btn(
                            tr("📂 Open folder", "📂 Abrir carpeta"),
                            pal().neutral_btn_bg,
                        ))
                        .on_hover_text(format!(
                            "{} {}",
                            tr("Open", "Abrir"),
                            snap.download_dir.display()
                        ))
                        .clicked()
                    {
                        let _ = std::fs::create_dir_all(&snap.download_dir);
                        let _ = open_in_explorer(&snap.download_dir.to_string_lossy());
                    }
                };
                if ui.available_width() >= 470.0 {
                    ui.with_layout(Layout::right_to_left(Align::Center), render_header_actions);
                } else {
                    render_header_actions(ui);
                }
            });

            // Radar rápido en línea cuando no hay móvil conectado pero se detectaron equipos en LAN
            if !connected && !snap.discovered.is_empty() {
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(tr("📡 Found on your Wi-Fi:", "📡 Detectados en tu Wi-Fi:"))
                            .size(11.6)
                            .strong()
                            .color(pal().win_teal),
                    );
                    for dev in &snap.discovered {
                        let bat_tag = if dev.battery_pct > 0 {
                            format!(" · 🔋{}%", dev.battery_pct)
                        } else {
                            String::new()
                        };
                        let lbl = format!("⚡ {} ({}{})", dev.brand_model, dev.ip, bat_tag);
                        if ui
                            .add(studio_btn(&lbl, pal().win_green))
                            .on_hover_text(if is_en() {
                                format!(
                                    "Connect to Wi-Fi Directly to {}:{} (Android {})",
                                    dev.ip, dev.port, dev.android_ver
                                )
                            } else {
                                format!(
                                    "Conectar por Wi-Fi Directo a {}:{} (Android {})",
                                    dev.ip, dev.port, dev.android_ver
                                )
                            })
                            .clicked()
                        {
                            let lan = Arc::clone(&self.lan);
                            let ip = dev.ip.clone();
                            let port = dev.port;
                            let pin = dev.pin.clone();
                            let tx = self.tx.clone();
                            let ctx2 = ctx.clone();
                            self.busy_action = true;
                            self.show_toast(
                                if is_en() {
                                    format!("⚡ Connecting to {}...", dev.brand_model)
                                } else {
                                    format!("⚡ Conectando a {}...", dev.brand_model)
                                },
                                pal().win_amber,
                                0,
                            );
                            thread::spawn(move || {
                                let res = lan.connect_to_phone(ip, port, pin);
                                let _ = tx.send(UiEvent::Toast(res, false));
                                ctx2.request_repaint();
                            });
                        }
                    }
                });
            }
        });

        ui.add_space(8.0);

        // 2. BARRA DE TRANSFERENCIA ACTIVA EN VIVO
        if snap.active_transfer.active {
            let act = &snap.active_transfer;
            let is_tx = act.direction == Some(TransferDir::PcToPhone);
            let accent = if is_tx {
                pal().win_green
            } else {
                pal().win_purple
            };
            let pct = act.progress_frac() * 100.0;
            studio_card_accent(accent).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let dir_tag = if is_tx {
                        tr("↑ SENDING", "↑ ENVIANDO")
                    } else {
                        tr("↓ RECEIVING", "↓ RECIBIENDO")
                    };
                    studio_chip(ui, dir_tag, accent);
                    let q_lbl = if act.queue_total > 1 {
                        format!("[{}/{}] ", act.queue_index, act.queue_total)
                    } else {
                        String::new()
                    };
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("{q_lbl}{}", act.file_name))
                                .size(12.6)
                                .strong()
                                .color(pal().text),
                        )
                        .truncate(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{:.0}%  ·  {:.1} MB/s  ·  {} / {}",
                                pct,
                                act.speed_mbps,
                                format_bytes(act.bytes_done),
                                format_bytes(act.bytes_total)
                            ))
                            .size(11.8)
                            .monospace()
                            .strong()
                            .color(accent),
                        );
                    });
                });
                ui.add_space(6.0);
                paint_smooth_bar(ui, 9.0, pct, accent);
            });
            ui.add_space(8.0);
        }

        // 3. ÁREA PRINCIPAL DIVIDA: IZQUIERDA (HUB DE ENVÍO + LISTAS) | DERECHA (INSPECTOR DE VISTA PREVIA)
        let total_w = ui.available_width();
        let avail_h = (ui.available_height() - 2.0).max(260.0);
        let split_side_by_side = total_w >= 820.0;

        if split_side_by_side {
            let gap = 10.0;
            let left_w = ((total_w - gap) * 0.59).max(400.0);
            let right_w = (total_w - gap - left_w).max(290.0);

            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;

                // Panel izquierdo
                ui.allocate_ui_with_layout(
                    Vec2::new(left_w, avail_h),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.set_max_height(avail_h);
                        self.render_transfer_left_hub(ui, ctx, &snap, connected);
                    },
                );

                // Panel derecho: Inspector de Vista Previa
                ui.allocate_ui_with_layout(
                    Vec2::new(right_w, avail_h),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.set_max_height(avail_h);
                        self.render_transfer_preview_inspector(ui, ctx, connected, avail_h);
                    },
                );
            });
        } else {
            // Modo estrecho: apilado verticalmente
            self.render_transfer_left_hub(ui, ctx, &snap, connected);
            ui.add_space(8.0);
            self.render_transfer_preview_inspector(ui, ctx, connected, 340.0);
        }
    }

    fn render_transfer_left_hub(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        snap: &crate::companion_lan::LanSnapshot,
        connected: bool,
    ) {
        // A. Zona de Drop + Acciones rápidas de envío
        let is_hovering_files = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let drop_accent = if is_hovering_files {
            pal().win_green
        } else if connected {
            pal().win_blue
        } else {
            pal().border_hi
        };
        let drop_bg = if is_hovering_files {
            tint(pal().win_green, if pal().is_light { 34 } else { 42 })
        } else {
            pal().card_bg
        };

        Frame::none()
            .fill(drop_bg)
            .stroke(Stroke::new(
                if is_hovering_files { 2.0_f32 } else { 1.0_f32 },
                drop_accent,
            ))
            .rounding(Rounding::same(12.0))
            .inner_margin(Margin::symmetric(12.0, 10.0))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.vertical(|ui| {
                        let title = if is_hovering_files {
                            tr(
                                "📥 Drop files to send to phone now",
                                "📥 Suelta los archivos para enviar al móvil ahora",
                            )
                        } else if connected {
                            tr(
                                "📤 Send to phone · Drag files here or browse",
                                "📤 Enviar al móvil · Arrastra archivos aquí o selecciónalos",
                            )
                        } else {
                            tr(
                                "📤 Quick send zone (connect your phone to send)",
                                "📤 Zona de envío rápido (conecta tu móvil para enviar)",
                            )
                        };
                        ui.label(
                            RichText::new(title)
                                .size(12.6)
                                .strong()
                                .color(if is_hovering_files {
                                    pal().win_green
                                } else {
                                    pal().text
                                }),
                        );
                        ui.label(
                            RichText::new(tr(
                                "Photos, videos, documents, ZIPs or APKs with no cable or USB Debugging.",
                                "Fotos, videos, documentos, ZIPs o APKs sin cable ni Depuración USB.",
                            ))
                            .size(11.0)
                            .color(pal().muted),
                        );
                    });

                    let mut render_drop_btns = |ui: &mut egui::Ui| {
                        if ui
                            .add_enabled(
                                connected && !self.busy_action,
                                studio_btn("🌐 URL", pal().win_purple),
                            )
                            .on_hover_text(tr(
                                "Open clipboard link on phone",
                                "Abrir enlace del portapapeles en el móvil",
                            ))
                            .clicked()
                        {
                            self.trigger_open_url_from_clipboard_or_input(ctx.clone(), true);
                        }
                        if ui
                            .add_enabled(
                                connected && !self.busy_action,
                                studio_btn(tr("📋 Clipboard", "📋 Portapapeles"), pal().win_blue),
                            )
                            .on_hover_text(tr(
                                "Send PC clipboard text to phone",
                                "Enviar texto del portapapeles de PC al móvil",
                            ))
                            .clicked()
                        {
                            self.trigger_pc_clipboard_to_phone(ctx.clone(), false);
                        }
                        if ui
                            .add_enabled(
                                connected,
                                studio_btn(tr("📤 Send files", "📤 Enviar archivos"), pal().win_green)
                                    .min_size(Vec2::new(132.0, 30.0)),
                            )
                            .clicked()
                        {
                            if let Some(files) = rfd::FileDialog::new().pick_files() {
                                self.lan.send_files_to_phone(files);
                            }
                        }
                    };
                    if ui.available_width() >= 330.0 {
                        ui.with_layout(Layout::right_to_left(Align::Center), render_drop_btns);
                    } else {
                        render_drop_btns(ui);
                    }
                });
            });

        ui.add_space(6.0);

        // B. Tarjeta principal con sub-vistas (Transferidos | Recibidos en PC | Teléfono | Móvil)
        let card_outer_h = (ui.available_height() - 2.0).max(160.0);
        let card_inner_h = (card_outer_h - 28.0).max(110.0);
        studio_card().show(ui, |ui| {
            ui.set_min_height(card_inner_h);
            ui.set_max_height(card_inner_h);

            // Cabecera: Selector segmentado + Buscador + Acciones contextuales
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if ui
                    .add(studio_pill_toggle(
                        &format!(
                            "🕒 {} ({})",
                            tr("Transferred", "Transferidos"),
                            snap.history.len()
                        ),
                        self.transfer_subview == TransferSubView::History,
                        pal().win_blue,
                    ))
                    .clicked()
                {
                    self.transfer_subview = TransferSubView::History;
                }
                if ui
                    .add(studio_pill_toggle(
                        &format!(
                            "📂 {} ({})",
                            tr("Received", "Recibidos"),
                            self.transfer_disk_files.len()
                        ),
                        self.transfer_subview == TransferSubView::ReceivedDisk,
                        pal().win_purple,
                    ))
                    .clicked()
                {
                    self.transfer_subview = TransferSubView::ReceivedDisk;
                    self.refresh_transfer_disk_files(&snap.download_dir, snap.history.len());
                }
                if ui
                    .add(studio_pill_toggle(
                        tr("📁 Phone (ADB)", "📁 Teléfono"),
                        self.transfer_subview == TransferSubView::PhoneBrowser,
                        pal().win_green,
                    ))
                    .on_hover_text(tr(
                        "Browse all phone folders and preview files",
                        "Navegar por todas las carpetas del teléfono y previsualizar archivos",
                    ))
                    .clicked()
                {
                    self.transfer_subview = TransferSubView::PhoneBrowser;
                    if self.engine.get_serial().is_some()
                        && (!self.files_loaded_once || self.remote_items.is_empty())
                    {
                        self.files_loaded_once = true;
                        let p = self.remote_path.clone();
                        self.load_remote_dir(ctx.clone(), p);
                    }
                }
                if ui
                    .add(studio_pill_toggle(
                        &format!("📱 {} ({})", tr("Phone", "Móvil"), snap.shared_files.len()),
                        self.transfer_subview == TransferSubView::PhoneShared,
                        pal().win_teal,
                    ))
                    .on_hover_text(tr(
                        "Files and APKs shared via Direct Wi-Fi (no ADB)",
                        "Archivos y APKs compartidos vía Wi-Fi Directo (sin ADB)",
                    ))
                    .clicked()
                {
                    self.transfer_subview = TransferSubView::PhoneShared;
                    if connected && snap.shared_files.is_empty() && !snap.shared_loading {
                        self.lan.refresh_phone_shared_files();
                    }
                }

                let mut render_subview_search = |ui: &mut egui::Ui| {
                    match self.transfer_subview {
                        TransferSubView::History => {
                            if ui
                                .add_enabled(
                                    !snap.history.is_empty(),
                                    studio_btn("🗑", pal().neutral_btn_bg),
                                )
                                .on_hover_text(tr(
                                    "Clear session history",
                                    "Limpiar historial de sesión",
                                ))
                                .clicked()
                            {
                                self.lan.clear_history();
                            }
                        }
                        TransferSubView::ReceivedDisk => {
                            if ui
                                .add(studio_btn("↻", pal().neutral_btn_bg))
                                .on_hover_text(tr(
                                    "Reload received folder",
                                    "Recargar carpeta de recibidos",
                                ))
                                .clicked()
                            {
                                self.refresh_transfer_disk_files(
                                    &snap.download_dir,
                                    snap.history.len(),
                                );
                            }
                        }
                        TransferSubView::PhoneBrowser => {
                            let adb_ok = self.engine.get_serial().is_some();
                            if ui
                                .add_enabled(adb_ok, studio_btn("↻", pal().neutral_btn_bg))
                                .on_hover_text(tr(
                                    "Reload phone folder",
                                    "Recargar carpeta del teléfono",
                                ))
                                .clicked()
                            {
                                let p = self.remote_path.clone();
                                self.load_remote_dir(ctx.clone(), p);
                            }
                        }
                        TransferSubView::PhoneShared => {
                            if ui
                                .add_enabled(
                                    connected && !snap.shared_loading,
                                    studio_btn("↻", pal().neutral_btn_bg),
                                )
                                .on_hover_text(tr(
                                    "Refresh shared phone files and APKs",
                                    "Actualizar archivos y APKs del móvil",
                                ))
                                .clicked()
                            {
                                self.lan.refresh_phone_shared_files();
                            }
                        }
                    }

                    let search_ref = if self.transfer_subview == TransferSubView::PhoneShared {
                        &mut self.transfer_shared_filter
                    } else {
                        &mut self.transfer_search
                    };
                    ui.add(
                        egui::TextEdit::singleline(search_ref)
                            .desired_width(120.0)
                            .hint_text(tr("🔍 Filter...", "🔍 Filtrar...")),
                    );
                };
                if ui.available_width() >= 175.0 {
                    ui.with_layout(Layout::right_to_left(Align::Center), render_subview_search);
                } else {
                    render_subview_search(ui);
                }
            });

            // Filtros por tipo / dirección (para Transferidos y Recibidos)
            if matches!(
                self.transfer_subview,
                TransferSubView::History | TransferSubView::ReceivedDisk
            ) {
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let filters: Vec<(TransferFilterKind, &str, Color32)> =
                        if self.transfer_subview == TransferSubView::History {
                            vec![
                                (TransferFilterKind::All, tr("All", "Todos"), pal().win_blue),
                                (
                                    TransferFilterKind::Sent,
                                    tr("↑ Sent", "↑ Enviados"),
                                    pal().win_green,
                                ),
                                (
                                    TransferFilterKind::Received,
                                    tr("↓ Received", "↓ Recibidos"),
                                    pal().win_purple,
                                ),
                                (
                                    TransferFilterKind::Images,
                                    tr("🖼 Images", "🖼 Imágenes"),
                                    pal().win_teal,
                                ),
                                (TransferFilterKind::Media, "🎬 Media", pal().win_amber),
                                (
                                    TransferFilterKind::Docs,
                                    tr("📄 Text", "📄 Texto"),
                                    pal().win_blue,
                                ),
                                (
                                    TransferFilterKind::Packages,
                                    "📦 APKs/ZIP",
                                    pal().rust_orange,
                                ),
                            ]
                        } else {
                            vec![
                                (
                                    TransferFilterKind::All,
                                    tr("All", "Todos"),
                                    pal().win_purple,
                                ),
                                (
                                    TransferFilterKind::Images,
                                    tr("🖼 Images", "🖼 Imágenes"),
                                    pal().win_teal,
                                ),
                                (TransferFilterKind::Media, "🎬 Media", pal().win_amber),
                                (
                                    TransferFilterKind::Docs,
                                    tr("📄 Text", "📄 Texto"),
                                    pal().win_blue,
                                ),
                                (
                                    TransferFilterKind::Packages,
                                    "📦 APKs/ZIP",
                                    pal().rust_orange,
                                ),
                            ]
                        };
                    // Reset Sent/Received if switched to ReceivedDisk
                    if self.transfer_subview == TransferSubView::ReceivedDisk
                        && matches!(
                            self.transfer_filter_kind,
                            TransferFilterKind::Sent | TransferFilterKind::Received
                        )
                    {
                        self.transfer_filter_kind = TransferFilterKind::All;
                    }
                    for (kind, lbl, col) in filters {
                        let active = self.transfer_filter_kind == kind;
                        if ui.add(studio_pill_toggle(lbl, active, col)).clicked() {
                            self.transfer_filter_kind = kind;
                        }
                    }
                });
            } else if self.transfer_subview == TransferSubView::PhoneBrowser {
                // Barra rápida de rutas del teléfono
                ui.add_space(5.0);
                let adb_ok = self.engine.get_serial().is_some();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if ui
                        .add_enabled(
                            adb_ok,
                            studio_btn(tr("⬆ Up", "⬆ Subir"), pal().neutral_btn_bg),
                        )
                        .on_hover_text(tr("Go to parent folder", "Ir a la carpeta superior"))
                        .clicked()
                    {
                        let trimmed = self.remote_path.trim_end_matches('/');
                        let parent = match trimmed.rfind('/') {
                            Some(0) | None => "/sdcard".to_string(),
                            Some(idx) => trimmed[..idx].to_string(),
                        };
                        self.remote_path = parent.clone();
                        self.load_remote_dir(ctx.clone(), parent);
                    }
                    for (lbl, target) in [
                        ("🏠 /sdcard", "/sdcard"),
                        ("📷 DCIM", "/sdcard/DCIM"),
                        (tr("⬇️ Download", "⬇ Download"), "/sdcard/Download"),
                        (tr("🖼️ Pictures", "🖼 Pictures"), "/sdcard/Pictures"),
                        ("📄 Docs", "/sdcard/Documents"),
                    ] {
                        let is_here = self.remote_path.trim_end_matches('/') == target;
                        if ui
                            .add_enabled(adb_ok, studio_pill_toggle(lbl, is_here, pal().win_green))
                            .clicked()
                        {
                            self.remote_path = target.to_string();
                            self.load_remote_dir(ctx.clone(), target.to_string());
                        }
                    }
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("Path:", "Ruta:"))
                            .size(11.0)
                            .color(pal().muted),
                    );
                    let path_resp = ui.add(
                        egui::TextEdit::singleline(&mut self.remote_path)
                            .desired_width((ui.available_width() - 48.0).max(120.0)),
                    );
                    let enter =
                        path_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if (enter
                        || ui
                            .add_enabled(adb_ok, studio_btn(tr("Go", "Ir"), pal().win_green))
                            .clicked())
                        && adb_ok
                    {
                        let p = self.remote_path.clone();
                        self.load_remote_dir(ctx.clone(), p);
                    }
                });
            }

            ui.add_space(5.0);
            ui.separator();
            ui.add_space(4.0);

            let scroll_h = (ui.available_height() - 4.0).max(80.0);
            match self.transfer_subview {
                TransferSubView::History => {
                    self.render_transfer_history_list(ui, ctx, snap, scroll_h);
                }
                TransferSubView::ReceivedDisk => {
                    self.render_transfer_disk_list(ui, ctx, scroll_h);
                }
                TransferSubView::PhoneBrowser => {
                    self.render_transfer_phone_browser_list(ui, ctx, snap, scroll_h);
                }
                TransferSubView::PhoneShared => {
                    self.render_transfer_phone_shared_list(ui, ctx, snap, connected, scroll_h);
                }
            }
        });
    }

    fn render_transfer_history_list(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        snap: &crate::companion_lan::LanSnapshot,
        scroll_h: f32,
    ) {
        let q = self.transfer_search.trim().to_lowercase();
        let selected_path = self
            .transfer_preview_meta
            .as_ref()
            .map(|m| m.local_path.clone());
        let mut to_preview: Option<TransferPreviewMeta> = None;

        egui::ScrollArea::vertical()
            .id_salt("transfer_hist_v2_scroll")
            .max_height(scroll_h)
            .show(ui, |ui| {
                if snap.history.is_empty() {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("⇄").size(28.0).color(pal().muted));
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr(
                                "No transfers in this session yet",
                                "Aún no hay transferencias en esta sesión",
                            ))
                                .size(13.0)
                                .strong()
                                .color(pal().text),
                        );
                        ui.label(
                            RichText::new(tr(
                                "Send files from your PC or phone. Click any item to preview it instantly.",
                                "Envía archivos desde la PC o desde el móvil. Al hacer clic en cualquier elemento verás su vista previa al instante.",
                            ))
                            .size(11.3)
                            .color(pal().muted),
                        );
                    });
                    return;
                }

                let mut shown = 0usize;
                for item in &snap.history {
                    if !q.is_empty() && !item.file_name.to_lowercase().contains(&q) {
                        continue;
                    }
                    let (icon, badge, badge_col, cat) = classify_transfer_file(&item.file_name);
                    if !matches_transfer_filter(self.transfer_filter_kind, Some(item.direction), cat) {
                        continue;
                    }
                    shown += 1;

                    let is_selected = item
                        .local_path
                        .as_deref()
                        .zip(selected_path.as_deref())
                        .map(|(a, b)| a == b)
                        .unwrap_or(false);

                    let row_bg = if is_selected {
                        pal().selected_tile_bg
                    } else {
                        pal().card_alt
                    };
                    let row_stroke = if is_selected {
                        Stroke::new(1.5_f32, pal().win_blue)
                    } else {
                        Stroke::new(1.0_f32, pal().border)
                    };

                    let resp = Frame::none()
                        .fill(row_bg)
                        .stroke(row_stroke)
                        .rounding(Rounding::same(10.0))
                        .inner_margin(Margin::symmetric(10.0, 8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                // Badge de tipo de archivo
                                studio_chip(ui, &format!("{icon} {badge}"), badge_col);

                                // Centro: nombre + metadatos
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        let dir_lbl = if !item.ok {
                                            ("❌ Error", pal().win_red)
                                        } else if item.direction == TransferDir::PcToPhone {
                                            (tr("↑ PC➔Phone", "↑ PC➔Móvil"), pal().win_green)
                                        } else {
                                            (tr("↓ Phone➔PC", "↓ Móvil➔PC"), pal().win_purple)
                                        };
                                        ui.label(
                                            RichText::new(dir_lbl.0)
                                                .size(10.6)
                                                .strong()
                                                .color(dir_lbl.1),
                                        );
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&item.file_name)
                                                    .size(12.3)
                                                    .strong()
                                                    .color(pal().text),
                                            )
                                            .truncate(),
                                        )
                                        .on_hover_text(&item.file_name);
                                    });
                                    let meta_line = if item.ok {
                                        format!(
                                            "{}  ·  {:.1} MB/s  ·  {}",
                                            format_bytes(item.size_bytes),
                                            item.speed_mbps,
                                            item.timestamp
                                        )
                                    } else {
                                        format!("{}  ·  {}", item.note, item.timestamp)
                                    };
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(meta_line)
                                                .size(10.7)
                                                .color(if item.ok { pal().muted } else { pal().win_red }),
                                        )
                                        .truncate(),
                                    );
                                });

                                // Derecha: botones rápidos
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if let Some(p) = &item.local_path {
                                        if item.ok {
                                            if ui
                                                .add(studio_btn("📂", pal().neutral_btn_bg))
                                                .on_hover_text(tr("Show in Explorer", "Mostrar en el Explorador"))
                                                .clicked()
                                            {
                                                reveal_file_in_explorer(p);
                                            }
                                            if ui
                                                .add(studio_btn("↗", pal().neutral_btn_bg))
                                                .on_hover_text(tr("Open with default app", "Abrir con aplicación predeterminada"))
                                                .clicked()
                                            {
                                                let _ = open_in_explorer(p);
                                            }
                                            if ui
                                                .add(studio_btn(
                                                    "👁",
                                                    if is_selected {
                                                        pal().win_blue
                                                    } else {
                                                        pal().neutral_btn_bg
                                                    },
                                                ))
                                                .on_hover_text(tr("View preview", "Ver vista previa"))
                                                .clicked()
                                            {
                                                to_preview = Some(TransferPreviewMeta {
                                                    file_name: item.file_name.clone(),
                                                    local_path: p.clone(),
                                                    size_bytes: item.size_bytes,
                                                    direction: Some(item.direction),
                                                    speed_mbps: Some(item.speed_mbps),
                                                    timestamp: item.timestamp.clone(),
                                                    note: item.note.clone(),
                                                });
                                            }
                                        }
                                    }
                                });
                            });
                        })
                        .response;

                    if resp.interact(Sense::click()).clicked() {
                        if let Some(p) = &item.local_path {
                            if item.ok {
                                to_preview = Some(TransferPreviewMeta {
                                    file_name: item.file_name.clone(),
                                    local_path: p.clone(),
                                    size_bytes: item.size_bytes,
                                    direction: Some(item.direction),
                                    speed_mbps: Some(item.speed_mbps),
                                    timestamp: item.timestamp.clone(),
                                    note: item.note.clone(),
                                });
                            }
                        }
                    }
                    ui.add_space(5.0);
                }

                if shown == 0 {
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(tr("No files match the current filter.", "Ningún archivo coincide con el filtro actual."))
                            .size(11.6)
                            .color(pal().muted),
                    );
                }
            });

        if let Some(meta) = to_preview {
            self.request_transfer_preview(ctx, meta);
        }
    }

    fn render_transfer_disk_list(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, scroll_h: f32) {
        let q = self.transfer_search.trim().to_lowercase();
        let selected_path = self
            .transfer_preview_meta
            .as_ref()
            .map(|m| m.local_path.clone());
        let mut to_preview: Option<TransferPreviewMeta> = None;

        egui::ScrollArea::vertical()
            .id_salt("transfer_disk_v2_scroll")
            .max_height(scroll_h)
            .show(ui, |ui| {
                if self.transfer_disk_files.is_empty() {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("📂").size(28.0).color(pal().muted));
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr("The received files folder is empty", "La carpeta de archivos recibidos está vacía"))
                                .size(13.0)
                                .strong()
                                .color(pal().text),
                        );
                        ui.label(
                            RichText::new(
                                tr("Files sent from the mobile will appear here ready for preview.", "Los archivos que envíes desde el móvil aparecerán aquí listos para previsualizar."),
                            )
                            .size(11.3)
                            .color(pal().muted),
                        );
                    });
                    return;
                }

                let mut shown = 0usize;
                for f in &self.transfer_disk_files {
                    if !q.is_empty() && !f.name.to_lowercase().contains(&q) {
                        continue;
                    }
                    let (icon, badge, badge_col, cat) = classify_transfer_file(&f.name);
                    if !matches_transfer_filter(self.transfer_filter_kind, None, cat) {
                        continue;
                    }
                    shown += 1;

                    let is_selected = selected_path.as_deref() == Some(f.path.as_str());
                    let row_bg = if is_selected {
                        pal().selected_tile_bg
                    } else {
                        pal().card_alt
                    };
                    let row_stroke = if is_selected {
                        Stroke::new(1.5_f32, pal().win_purple)
                    } else {
                        Stroke::new(1.0_f32, pal().border)
                    };

                    let resp = Frame::none()
                        .fill(row_bg)
                        .stroke(row_stroke)
                        .rounding(Rounding::same(10.0))
                        .inner_margin(Margin::symmetric(10.0, 8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                studio_chip(ui, &format!("{icon} {badge}"), badge_col);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&f.name)
                                                .size(12.2)
                                                .strong()
                                                .color(pal().text),
                                        )
                                        .truncate(),
                                    )
                                    .on_hover_text(&f.name);
                                    ui.label(
                                        RichText::new(format!(
                                            "{}  ·  Modificado {}",
                                            format_bytes(f.size_bytes),
                                            f.modified_str
                                        ))
                                        .size(10.7)
                                        .color(pal().muted),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui
                                        .add(studio_btn("📂", pal().neutral_btn_bg))
                                        .on_hover_text(tr("Show in Explorer", "Mostrar en el Explorador"))
                                        .clicked()
                                    {
                                        reveal_file_in_explorer(&f.path);
                                    }
                                    if ui
                                        .add(studio_btn("↗", pal().neutral_btn_bg))
                                        .on_hover_text(tr("Open with default app", "Abrir con aplicación predeterminada"))
                                        .clicked()
                                    {
                                        let _ = open_in_explorer(&f.path);
                                    }
                                    if ui
                                        .add(studio_btn(
                                            "👁",
                                            if is_selected {
                                                pal().win_purple
                                            } else {
                                                pal().neutral_btn_bg
                                            },
                                        ))
                                        .on_hover_text(tr("View preview", "Ver vista previa"))
                                        .clicked()
                                    {
                                        to_preview = Some(TransferPreviewMeta {
                                            file_name: f.name.clone(),
                                            local_path: f.path.clone(),
                                            size_bytes: f.size_bytes,
                                            direction: Some(TransferDir::PhoneToPc),
                                            speed_mbps: None,
                                            timestamp: f.modified_str.clone(),
                                            note: tr("File saved in received folder", "Archivo guardado en carpeta de recibidos").to_string(),
                                        });
                                    }
                                });
                            });
                        })
                        .response;

                    if resp.interact(Sense::click()).clicked() {
                        to_preview = Some(TransferPreviewMeta {
                            file_name: f.name.clone(),
                            local_path: f.path.clone(),
                            size_bytes: f.size_bytes,
                            direction: Some(TransferDir::PhoneToPc),
                            speed_mbps: None,
                            timestamp: f.modified_str.clone(),
                            note: tr("File saved in received folder", "Archivo guardado en carpeta de recibidos").to_string(),
                        });
                    }
                    ui.add_space(5.0);
                }

                if shown == 0 {
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(tr(
                            "No received files match the current filter.",
                            "Ningún archivo recibido coincide con el filtro actual.",
                        ))
                        .size(11.6)
                        .color(pal().muted),
                    );
                }
            });

        if let Some(meta) = to_preview {
            self.request_transfer_preview(ctx, meta);
        }
    }

    fn render_transfer_phone_browser_list(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        snap: &crate::companion_lan::LanSnapshot,
        scroll_h: f32,
    ) {
        let adb_ok = self.engine.get_serial().is_some();
        let q = self.transfer_search.trim().to_lowercase();
        let selected_name = self
            .transfer_preview_meta
            .as_ref()
            .map(|m| m.file_name.clone());

        let mut nav_dir: Option<String> = None;
        let mut preview_item: Option<RemoteFileItem> = None;
        let mut download_item: Option<RemoteFileItem> = None;

        egui::ScrollArea::vertical()
            .id_salt("transfer_phone_browser_scroll")
            .max_height(scroll_h)
            .show(ui, |ui| {
                if !adb_ok {
                    ui.add_space(20.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("📁").size(28.0).color(pal().muted));
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr(
                                "Connect your phone via ADB (USB or Wi-Fi) to browse all folders",
                                "Conecta el teléfono por ADB (USB o Wi-Fi) para explorar todas sus carpetas",
                            ))
                            .size(12.5)
                            .strong()
                            .color(pal().text),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr(
                                "You can also use the '📱 Phone' sub-tab to browse and preview shared files without ADB.",
                                "También puedes usar la sub-pestaña '📱 Móvil' para explorar y previsualizar archivos compartidos sin ADB.",
                            ))
                            .size(11.2)
                            .color(pal().muted),
                        );
                        ui.add_space(8.0);
                        if ui
                            .add(studio_btn(
                                tr("Go to 📱 Phone (No ADB)", "Ir a 📱 Móvil (Sin ADB)"),
                                pal().win_teal,
                            ))
                            .clicked()
                        {
                            self.transfer_subview = TransferSubView::PhoneShared;
                        }
                    });
                    return;
                }

                if self.remote_items.is_empty() {
                    ui.add_space(18.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(tr(
                                "Empty folder or not loaded yet.",
                                "Carpeta vacía o aún no cargada.",
                            ))
                            .size(12.0)
                            .color(pal().muted),
                        );
                        ui.add_space(6.0);
                        if ui
                            .add(studio_btn(tr("↻ Load folder", "↻ Cargar carpeta"), pal().win_green))
                            .clicked()
                        {
                            nav_dir = Some(self.remote_path.clone());
                        }
                    });
                    return;
                }

                let mut shown = 0usize;
                for item in &self.remote_items {
                    if !q.is_empty() && !item.name.to_lowercase().contains(&q) {
                        continue;
                    }
                    shown += 1;

                    if item.is_dir {
                        let resp = studio_subcard()
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    studio_chip(ui, "📁 DIR", pal().win_amber);
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.0;
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&item.name)
                                                    .size(12.2)
                                                    .strong()
                                                    .color(pal().text),
                                            )
                                            .truncate(),
                                        )
                                        .on_hover_text(&item.full_path);
                                        if !item.modified_display.is_empty() {
                                            ui.label(
                                                RichText::new(&item.modified_display)
                                                    .size(10.5)
                                                    .color(pal().muted),
                                            );
                                        }
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui
                                            .add(studio_btn(tr("Open ➔", "Abrir ➔"), pal().neutral_btn_bg))
                                            .clicked()
                                        {
                                            nav_dir = Some(item.full_path.clone());
                                        }
                                    });
                                });
                            })
                            .response;
                        if resp.interact(Sense::click()).clicked() {
                            nav_dir = Some(item.full_path.clone());
                        }
                    } else {
                        let (icon, badge, badge_col, _) = classify_transfer_file(&item.name);
                        let is_selected = selected_name.as_deref() == Some(item.name.as_str());
                        let row_bg = if is_selected {
                            pal().selected_tile_bg
                        } else {
                            pal().card_alt
                        };
                        let row_stroke = if is_selected {
                            Stroke::new(1.5_f32, pal().win_green)
                        } else {
                            Stroke::new(1.0_f32, pal().border)
                        };

                        let resp = Frame::none()
                            .fill(row_bg)
                            .stroke(row_stroke)
                            .rounding(Rounding::same(10.0))
                            .inner_margin(Margin::symmetric(10.0, 7.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    studio_chip(ui, &format!("{icon} {badge}"), badge_col);
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.0;
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&item.name)
                                                    .size(12.0)
                                                    .strong()
                                                    .color(pal().text),
                                            )
                                            .truncate(),
                                        )
                                        .on_hover_text(&item.full_path);
                                        ui.label(
                                            RichText::new(format!(
                                                "{}  ·  {}",
                                                item.size_display, item.modified_display
                                            ))
                                            .size(10.5)
                                            .color(pal().muted),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui
                                            .add(studio_btn("↓", pal().win_blue))
                                            .on_hover_text(if is_en() { format!(
                                                "Save in {}",
                                                snap.download_dir.display()
                                            ) } else { format!(
                                                "Guardar en {}",
                                                snap.download_dir.display()
                                            ) })
                                            .clicked()
                                        {
                                            download_item = Some(item.clone());
                                        }
                                        if ui
                                            .add(studio_btn(
                                                "👁",
                                                if is_selected {
                                                    pal().win_green
                                                } else {
                                                    pal().neutral_btn_bg
                                                },
                                            ))
                                            .on_hover_text(tr("Direct preview from the phone", "Vista previa directa desde el teléfono"))
                                            .clicked()
                                        {
                                            preview_item = Some(item.clone());
                                        }
                                    });
                                });
                            })
                            .response;

                        if resp.interact(Sense::click()).clicked() {
                            preview_item = Some(item.clone());
                        }
                    }
                    ui.add_space(4.0);
                }

                if shown == 0 {
                    ui.add_space(14.0);
                    ui.label(
                        RichText::new(tr("No files or folders match the filter.", "Ningún archivo o carpeta coincide con el filtro."))
                            .size(11.5)
                            .color(pal().muted),
                    );
                }
            });

        if let Some(dir) = nav_dir {
            self.remote_path = dir.clone();
            self.load_remote_dir(ctx.clone(), dir);
        }
        if let Some(item) = preview_item {
            self.request_adb_remote_preview(ctx, &item);
        }
        if let Some(item) = download_item {
            let dest_dir = snap.download_dir.clone();
            let rp = item.full_path.clone();
            let fname = item.name.clone();
            let eng = Arc::clone(&self.engine);
            let tx = self.tx.clone();
            let ctx2 = ctx.clone();
            self.show_toast(
                if is_en() {
                    format!("⬇ Downloading '{}' to PC...", fname)
                } else {
                    format!("⬇ Descargando '{}' a PC...", fname)
                },
                pal().win_amber,
                0,
            );
            thread::spawn(move || {
                let res = eng.pull_from_phone(&[rp], &dest_dir);
                let _ = tx.send(UiEvent::Toast(res, false));
                ctx2.request_repaint();
            });
        }
    }

    fn render_transfer_phone_shared_list(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        snap: &crate::companion_lan::LanSnapshot,
        connected: bool,
        scroll_h: f32,
    ) {
        let mut preview_shared: Option<crate::companion_lan::PhoneSharedFile> = None;

        egui::ScrollArea::vertical()
            .id_salt("transfer_shared_v2_scroll")
            .max_height(scroll_h)
            .show(ui, |ui| {
                if !connected {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("📱").size(28.0).color(pal().muted));
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr("Connect your phone to explore its files and APKs", "Conecta tu móvil para explorar sus archivos y APKs"))
                                .size(13.0)
                                .strong()
                                .color(pal().text),
                        );
                        ui.label(
                            RichText::new(
                                tr("Press '⚡ Connect / QR' above. No cable or Developer Options needed.", "Pulsa '⚡ Conectar / QR' arriba. No necesitas cable ni Opciones de Desarrollador."),
                            )
                            .size(11.3)
                            .color(pal().muted),
                        );
                    });
                } else if snap.shared_loading {
                    ui.add_space(20.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(
                            RichText::new(tr("Loading shared files and APKs from the phone...", "Cargando archivos y APKs compartidos desde el móvil..."))
                                .size(12.0)
                                .color(pal().win_amber),
                        );
                    });
                } else if snap.shared_files.is_empty() {
                    ui.add_space(20.0);
                    ui.label(
                        RichText::new(tr("No shared files yet. Press '↻' to reload.", "No hay archivos compartidos todavía. Pulsa '↻' para recargar."))
                            .size(11.6)
                            .color(pal().muted),
                    );
                } else {
                    let q = self.transfer_shared_filter.trim().to_lowercase();
                    for f in &snap.shared_files {
                        if !q.is_empty()
                            && !f.name.to_lowercase().contains(&q)
                            && !f.category.to_lowercase().contains(&q)
                        {
                            continue;
                        }
                        let resp = studio_subcard()
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let cat_col = if f.category.contains("APK") {
                                        pal().win_purple
                                    } else {
                                        pal().win_teal
                                    };
                                    studio_chip(ui, &f.category, cat_col);
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&f.name)
                                                    .size(12.0)
                                                    .strong()
                                                    .color(pal().text),
                                            )
                                            .truncate(),
                                        )
                                        .on_hover_text(&f.name);
                                        ui.label(
                                            RichText::new(format_bytes(f.size))
                                                .size(10.7)
                                                .color(pal().muted),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui
                                            .add(studio_btn(tr("↓ Download", "↓ Bajar"), pal().win_blue))
                                            .clicked()
                                        {
                                            self.lan.download_phone_file(f.id.clone(), f.name.clone());
                                        }
                                        if ui
                                            .add(studio_btn("👁", pal().neutral_btn_bg))
                                            .on_hover_text(tr("Direct preview from the phone", "Vista previa directa desde el móvil"))
                                            .clicked()
                                        {
                                            preview_shared = Some(f.clone());
                                        }
                                    });
                                });
                            })
                            .response;
                        if resp.interact(Sense::click()).clicked() {
                            preview_shared = Some(f.clone());
                        }
                        ui.add_space(5.0);
                    }
                }
            });

        if let Some(f) = preview_shared {
            self.request_lan_shared_preview(ctx, f);
        }
    }

    // ==================== PANEL DERECHO: INSPECTOR DE VISTA PREVIA ====================
    fn render_transfer_preview_inspector(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        connected: bool,
        total_h: f32,
    ) {
        let has_selection = self.transfer_preview_meta.is_some();
        let accent = if has_selection {
            pal().win_blue
        } else {
            pal().border
        };

        let inner_h = (total_h - 28.0).max(180.0);
        studio_card_accent(accent).show(ui, |ui| {
            ui.set_min_height(inner_h);
            ui.set_max_height(inner_h);

            // Cabecera del Inspector
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr("👁 Preview", "👁 Vista Previa"))
                        .size(13.5)
                        .strong()
                        .color(pal().text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if has_selection {
                        if ui
                            .add(studio_btn("✕", pal().neutral_btn_bg))
                            .on_hover_text(tr("Close preview", "Cerrar vista previa"))
                            .clicked()
                        {
                            self.transfer_preview_meta = None;
                            self.transfer_preview_content = TransferPreviewContent::Empty;
                            self.transfer_preview_modal_open = false;
                        }
                        if ui
                            .add(studio_btn(tr("Expand", "⛶ Ampliar"), pal().win_blue))
                            .on_hover_text(tr("Open preview in expanded window", "Abrir vista previa en ventana ampliada"))
                            .clicked()
                        {
                            self.transfer_preview_modal_open = true;
                        }
                    }
                });
            });

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);

            let Some(meta) = self.transfer_preview_meta.clone() else {
                ui.add_space(48.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("🖼  📄  📦").size(28.0).color(pal().muted));
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr(
                            "Select a transferred file",
                            "Selecciona un archivo transferido",
                        ))
                        .size(13.5)
                        .strong()
                        .color(pal().text),
                    );
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(tr(
                                "Click any item in 'Transferred' or 'Received' to preview images (PNG, JPG, WebP, GIF), text/code/logs, APK/ZIP contents and metadata.",
                                tr("Click on any item in 'Transferred' or 'Received' to preview images (PNG, JPG, WebP, GIF), text/code/logs, APKs/ZIPs, and metadata.", "Haz clic en cualquier elemento de 'Transferidos' o 'Recibidos' para previsualizar imágenes (PNG, JPG, WebP, GIF), texto/código/logs, contenido de APKs/ZIPs y metadatos."),
                            ))
                            .size(11.3)
                            .color(pal().muted),
                        )
                        .wrap(),
                    );
                });
                return;
            };

            // Encabezado del archivo seleccionado
            let (icon, badge, badge_col, _) = classify_transfer_file(&meta.file_name);
            ui.horizontal(|ui| {
                studio_chip(ui, &format!("{icon} {badge}"), badge_col);
                if let Some(dir) = meta.direction {
                    let (dlbl, dcol) = match dir {
                        TransferDir::PcToPhone => (tr("↑ PC➔Phone", "↑ PC➔Móvil"), pal().win_green),
                        TransferDir::PhoneToPc => (tr("↓ Phone➔PC", "↓ Móvil➔PC"), pal().win_purple),
                    };
                    studio_chip(ui, dlbl, dcol);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(
                        egui::Label::new(
                            RichText::new(&meta.file_name)
                                .size(12.6)
                                .strong()
                                .color(pal().text),
                        )
                        .truncate(),
                    )
                    .on_hover_text(if meta.note.is_empty() {
                        meta.file_name.clone()
                    } else {
                        format!("{}\n{}", meta.file_name, meta.note)
                    });
                    let mut parts = vec![format_bytes(meta.size_bytes)];
                    if let Some(spd) = meta.speed_mbps {
                        if spd > 0.0 {
                            parts.push(format!("{spd:.1} MB/s"));
                        }
                    }
                    if !meta.timestamp.is_empty() {
                        parts.push(meta.timestamp.clone());
                    }
                    ui.label(
                        RichText::new(parts.join("  ·  "))
                            .size(10.7)
                            .color(pal().muted),
                    );
                });
            });

            ui.add_space(6.0);

            // Área de contenido de vista previa (calculada dinámicamente para no solapar el pie)
            let body_h = (ui.available_height() - 44.0).max(90.0);
            self.render_transfer_preview_body(ui, ctx, &meta, body_h, false);

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            // Barra de acciones del archivo seleccionado
            let exists_on_disk = Path::new(&meta.local_path).is_file();
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(exists_on_disk, studio_btn(tr("↗ Open", "↗ Abrir"), pal().win_blue))
                    .on_hover_text(tr(
                        "Open with default Windows application",
                        "Abrir con la aplicación predeterminada de Windows",
                    ))
                    .clicked()
                {
                    let _ = open_in_explorer(&meta.local_path);
                }
                if ui
                    .add_enabled(
                        exists_on_disk,
                        studio_btn(tr("📂 Reveal", "📂 Ubicación"), pal().neutral_btn_bg),
                    )
                    .on_hover_text(&meta.local_path)
                    .clicked()
                {
                    reveal_file_in_explorer(&meta.local_path);
                }
                if ui
                    .add_enabled(
                        connected && exists_on_disk,
                        studio_btn(tr("📤 Resend", "📤 Reenviar"), pal().win_green),
                    )
                    .on_hover_text(tr(
                        "Send this file to the connected phone",
                        "Enviar este archivo al móvil conectado",
                    ))
                    .clicked()
                {
                    self.lan
                        .send_files_to_phone(vec![PathBuf::from(&meta.local_path)]);
                }
            });
        });
    }

    fn render_transfer_preview_body(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        meta: &TransferPreviewMeta,
        body_h: f32,
        is_modal: bool,
    ) {
        match &self.transfer_preview_content {
            TransferPreviewContent::Empty => {}
            TransferPreviewContent::Loading => {
                let inner_box_h = (body_h - 26.0).max(60.0);
                Frame::none()
                    .fill(pal().chart_bg)
                    .stroke(Stroke::new(1.0_f32, pal().border))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.set_min_height(inner_box_h);
                        ui.set_max_height(inner_box_h);
                        ui.vertical_centered(|ui| {
                            ui.add_space((inner_box_h * 0.30).max(10.0));
                            ui.spinner();
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(tr("Loading preview...", "Cargando vista previa..."))
                                    .size(12.0)
                                    .color(pal().muted),
                            );
                        });
                    });
            }
            TransferPreviewContent::Image {
                texture,
                orig_w,
                orig_h,
                format_label,
            } => {
                let tex_id = texture.id();
                let tex_size = texture.size_vec2();
                let ow = *orig_w;
                let oh = *orig_h;
                let fmt_lbl = format_label.clone();

                // Barra de info + zoom
                ui.horizontal_wrapped(|ui| {
                    studio_chip(ui, &format!("{ow} × {oh} px"), pal().win_teal);
                    studio_chip(ui, &fmt_lbl, pal().win_blue);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(studio_btn("+", pal().neutral_btn_bg))
                            .on_hover_text(tr("Zoom in", "Acercar"))
                            .clicked()
                        {
                            let cur = if self.transfer_preview_zoom <= 0.0 {
                                1.0
                            } else {
                                self.transfer_preview_zoom
                            };
                            self.transfer_preview_zoom = (cur + 0.25).min(3.5);
                        }
                        if ui
                            .add(studio_btn(
                                if self.transfer_preview_zoom <= 0.0 {
                                    tr("Adjust", "Ajustar")
                                } else {
                                    "1:1"
                                },
                                pal().neutral_btn_bg,
                            ))
                            .on_hover_text(tr(
                                "Toggle auto-fit / real size",
                                "Alternar ajuste automático / tamaño real",
                            ))
                            .clicked()
                        {
                            self.transfer_preview_zoom = if self.transfer_preview_zoom <= 0.0 {
                                1.0
                            } else {
                                0.0
                            };
                        }
                        if ui
                            .add(studio_btn("-", pal().neutral_btn_bg))
                            .on_hover_text(tr("Zoom out", "Alejar"))
                            .clicked()
                        {
                            let cur = if self.transfer_preview_zoom <= 0.0 {
                                1.0
                            } else {
                                self.transfer_preview_zoom
                            };
                            self.transfer_preview_zoom = (cur - 0.25).max(0.25);
                        }
                    });
                });

                ui.add_space(6.0);

                let canvas_h = (body_h - 52.0).max(90.0);
                Frame::none()
                    .fill(pal().chart_bg)
                    .stroke(Stroke::new(1.0_f32, pal().border))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::same(6.0))
                    .show(ui, |ui| {
                        let avail_w = ui.available_width().max(120.0);
                        let aspect = if tex_size.y > 0.0 {
                            tex_size.x / tex_size.y
                        } else {
                            1.0
                        };

                        if self.transfer_preview_zoom <= 0.0 {
                            // Ajuste automático sin scroll
                            let mut draw_w = avail_w;
                            let mut draw_h = draw_w / aspect;
                            if draw_h > canvas_h {
                                draw_h = canvas_h;
                                draw_w = draw_h * aspect;
                            }
                            ui.allocate_ui_with_layout(
                                Vec2::new(avail_w, canvas_h),
                                Layout::centered_and_justified(egui::Direction::TopDown),
                                |ui| {
                                    let img_resp = ui.add(
                                        egui::Image::new((tex_id, Vec2::new(draw_w, draw_h)))
                                            .rounding(Rounding::same(6.0))
                                            .sense(Sense::click()),
                                    );
                                    if !is_modal && img_resp.clicked() {
                                        self.transfer_preview_modal_open = true;
                                    }
                                    if !is_modal {
                                        img_resp.on_hover_text(tr(
                                            "Click to expand preview",
                                            "Clic para ampliar vista previa",
                                        ));
                                    }
                                },
                            );
                        } else {
                            // Zoom manual con ScrollArea bidireccional
                            let z = self.transfer_preview_zoom;
                            let draw_size =
                                Vec2::new((tex_size.x * z).max(40.0), (tex_size.y * z).max(40.0));
                            egui::ScrollArea::both()
                                .id_salt(if is_modal {
                                    "transfer_img_zoom_modal"
                                } else {
                                    "transfer_img_zoom_pane"
                                })
                                .max_height(canvas_h)
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::Image::new((tex_id, draw_size))
                                            .rounding(Rounding::same(4.0)),
                                    );
                                });
                        }
                    });
            }
            TransferPreviewContent::Text {
                content,
                total_lines,
                truncated,
                lang_label,
            } => {
                let text_copy = content.clone();
                let lines_n = *total_lines;
                let is_trunc = *truncated;
                let lang = lang_label.clone();

                ui.horizontal_wrapped(|ui| {
                    studio_chip(ui, &lang, pal().win_blue);
                    studio_chip(
                        ui,
                        &(if is_en() {
                            format!("{lines_n} lines")
                        } else {
                            format!("{lines_n} líneas")
                        }),
                        pal().win_teal,
                    );
                    if is_trunc {
                        studio_chip(ui, tr("First 64 KB", "Primeros 64 KB"), pal().win_amber);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(studio_btn(tr("📋 Copy", "📋 Copiar"), pal().neutral_btn_bg))
                            .clicked()
                        {
                            ctx.copy_text(text_copy.clone());
                            self.show_toast(
                                tr(
                                    "📋 Text copied to clipboard",
                                    "📋 Texto copiado al portapapeles",
                                ),
                                pal().win_green,
                                2500,
                            );
                        }
                    });
                });

                ui.add_space(6.0);
                let box_h = (body_h - 58.0).max(90.0);
                Frame::none()
                    .fill(pal().chart_bg)
                    .stroke(Stroke::new(1.0_f32, pal().border))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::same(10.0))
                    .show(ui, |ui| {
                        egui::ScrollArea::both()
                            .id_salt(if is_modal {
                                "transfer_txt_modal_scroll"
                            } else {
                                "transfer_txt_pane_scroll"
                            })
                            .max_height(box_h)
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&text_copy)
                                            .monospace()
                                            .size(11.3)
                                            .color(pal().text),
                                    )
                                    .selectable(true),
                                );
                            });
                    });
            }
            TransferPreviewContent::Archive {
                entries,
                total_entries,
                total_uncompressed,
                truncated,
            } => {
                ui.horizontal_wrapped(|ui| {
                    studio_chip(
                        ui,
                        &(if is_en() {
                            format!("{total_entries} files")
                        } else {
                            format!("{total_entries} archivos")
                        }),
                        pal().rust_orange,
                    );
                    studio_chip(
                        ui,
                        &(if is_en() {
                            format!("{} uncompressed", format_bytes(*total_uncompressed))
                        } else {
                            format!("{} sin comprimir", format_bytes(*total_uncompressed))
                        }),
                        pal().win_teal,
                    );
                    if *truncated {
                        studio_chip(ui, "Top 120", pal().win_amber);
                    }
                });
                ui.add_space(6.0);
                let box_h = (body_h - 54.0).max(90.0);
                Frame::none()
                    .fill(pal().chart_bg)
                    .stroke(Stroke::new(1.0_f32, pal().border))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::same(8.0))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt(if is_modal {
                                "transfer_zip_modal_scroll"
                            } else {
                                "transfer_zip_pane_scroll"
                            })
                            .max_height(box_h)
                            .show(ui, |ui| {
                                for (name, sz) in entries {
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(name)
                                                    .monospace()
                                                    .size(11.0)
                                                    .color(pal().text),
                                            )
                                            .truncate(),
                                        )
                                        .on_hover_text(name);
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format_bytes(*sz))
                                                        .monospace()
                                                        .size(10.5)
                                                        .color(pal().muted),
                                                );
                                            },
                                        );
                                    });
                                }
                            });
                    });
            }
            TransferPreviewContent::BinaryInfo {
                kind_label,
                magic_desc,
                modified_str,
            } => {
                let (icon, _, badge_col, _) = classify_transfer_file(&meta.file_name);
                let inner_box_h = (body_h - 26.0).max(90.0);
                Frame::none()
                    .fill(pal().chart_bg)
                    .stroke(Stroke::new(1.0_f32, pal().border))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.set_min_height(inner_box_h);
                        ui.set_max_height(inner_box_h);
                        ui.vertical_centered(|ui| {
                            ui.add_space(8.0);
                            ui.label(RichText::new(icon).size(36.0).color(badge_col));
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(kind_label)
                                    .size(13.5)
                                    .strong()
                                    .color(pal().text),
                            );
                            ui.label(RichText::new(magic_desc).size(11.3).color(pal().win_teal));
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(if is_en() {
                                    format!(
                                        "Size: {} ({} bytes)",
                                        format_bytes(meta.size_bytes),
                                        meta.size_bytes
                                    )
                                } else {
                                    format!(
                                        "Tamaño: {} ({} bytes)",
                                        format_bytes(meta.size_bytes),
                                        meta.size_bytes
                                    )
                                })
                                .size(11.0)
                                .color(pal().muted),
                            );
                            if !modified_str.is_empty() {
                                ui.label(
                                    RichText::new(if is_en() {
                                        format!("Modified: {modified_str}")
                                    } else {
                                        format!("Modificado: {modified_str}")
                                    })
                                    .size(10.8)
                                    .color(pal().muted),
                                );
                            }
                            ui.add_space(10.0);
                            if ui
                                .add(
                                    studio_btn(
                                        tr(
                                            "▶ Open with system app",
                                            "▶ Abrir con aplicación del sistema",
                                        ),
                                        pal().win_blue,
                                    )
                                    .min_size(Vec2::new(200.0, 30.0)),
                                )
                                .clicked()
                            {
                                let _ = open_in_explorer(&meta.local_path);
                            }
                        });
                    });
            }
            TransferPreviewContent::Missing { reason } => {
                let inner_box_h = (body_h - 26.0).max(80.0);
                Frame::none()
                    .fill(pal().chart_bg)
                    .stroke(Stroke::new(1.0_f32, pal().win_amber))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.set_min_height(inner_box_h);
                        ui.set_max_height(inner_box_h);
                        ui.vertical_centered(|ui| {
                            ui.add_space(12.0);
                            ui.label(RichText::new("⚠").size(28.0).color(pal().win_amber));
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(tr(
                                    "Preview not available",
                                    "Vista previa no disponible",
                                ))
                                .size(12.8)
                                .strong()
                                .color(pal().text),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(reason).size(11.1).color(pal().muted),
                                )
                                .wrap(),
                            );
                        });
                    });
            }
        }
    }

    // ==================== MODAL AMPLIADO (LIGHTBOX) DE VISTA PREVIA ====================
    pub(super) fn render_transfer_preview_modal(&mut self, ctx: &egui::Context) {
        if !self.transfer_preview_modal_open {
            return;
        }
        let Some(meta) = self.transfer_preview_meta.clone() else {
            self.transfer_preview_modal_open = false;
            return;
        };

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.transfer_preview_modal_open = false;
            return;
        }

        let screen = ctx.screen_rect();
        let win_w = (screen.width() * 0.82).clamp(520.0, 1120.0);
        let win_h = (screen.height() * 0.82).clamp(400.0, 820.0);
        let mut open = self.transfer_preview_modal_open;

        egui::Window::new(if is_en() {
            format!("👁 Preview — {}", meta.file_name)
        } else {
            format!("👁 Vista Previa — {}", meta.file_name)
        })
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .default_size(Vec2::new(win_w, win_h))
        .frame(
            Frame::window(&ctx.style())
                .fill(pal().surface)
                .stroke(Stroke::new(1.5_f32, pal().win_blue))
                .rounding(Rounding::same(14.0))
                .inner_margin(Margin::same(14.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(&meta.local_path)
                            .size(11.0)
                            .monospace()
                            .color(pal().muted),
                    )
                    .truncate(),
                )
                .on_hover_text(&meta.local_path);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(studio_btn(
                            tr("📂 Location", "📂 Ubicación"),
                            pal().neutral_btn_bg,
                        ))
                        .clicked()
                    {
                        reveal_file_in_explorer(&meta.local_path);
                    }
                    if ui
                        .add(studio_btn(tr("↗ Open", "↗ Abrir"), pal().win_blue))
                        .clicked()
                    {
                        let _ = open_in_explorer(&meta.local_path);
                    }
                });
            });
            ui.add_space(6.0);
            let body_h = (ui.available_height() - 12.0).max(260.0);
            self.render_transfer_preview_body(ui, ctx, &meta, body_h, true);
        });

        self.transfer_preview_modal_open = open;
    }

    // ==================== MOTOR ASÍNCRONO DE VISTA PREVIA Y ESCANEO DE DISCO ====================
    fn refresh_transfer_disk_files(&mut self, dir: &Path, hist_len: usize) {
        self.transfer_disk_last_dir = dir.to_path_buf();
        self.transfer_disk_last_hist_len = hist_len;
        self.transfer_disk_last_scan = Instant::now();

        let mut items: Vec<LocalReceivedFile> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(dir) {
            for entry in rd.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let name = path
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                if name.is_empty() {
                    continue;
                }
                let meta = entry.metadata().ok();
                let size_bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                let (modified_ts, modified_str) = meta
                    .and_then(|m| m.modified().ok())
                    .map(|st| {
                        let ts = st
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_secs())
                            .unwrap_or(0);
                        let dt: chrono::DateTime<chrono::Local> = st.into();
                        (ts, dt.format("%d/%m %H:%M").to_string())
                    })
                    .unwrap_or_else(|| (0, "—".to_string()));
                items.push(LocalReceivedFile {
                    name,
                    path: path.to_string_lossy().to_string(),
                    size_bytes,
                    modified_str,
                    modified_ts,
                });
            }
        }
        items.sort_by(|a, b| {
            b.modified_ts
                .cmp(&a.modified_ts)
                .then_with(|| a.name.cmp(&b.name))
        });
        items.truncate(200);
        self.transfer_disk_files = items;
    }

    fn request_transfer_preview(&mut self, ctx: &egui::Context, meta: TransferPreviewMeta) {
        // Evitar recargar si ya está cargado el mismo archivo
        if let Some(cur) = &self.transfer_preview_meta {
            if cur.local_path == meta.local_path
                && !matches!(
                    self.transfer_preview_content,
                    TransferPreviewContent::Empty | TransferPreviewContent::Missing { .. }
                )
            {
                return;
            }
        }
        self.transfer_preview_gen = self.transfer_preview_gen.wrapping_add(1);
        let gen = self.transfer_preview_gen;
        let path_str = meta.local_path.clone();
        self.transfer_preview_meta = Some(meta);
        self.transfer_preview_content = TransferPreviewContent::Loading;
        self.transfer_preview_zoom = 0.0;

        let tx = self.tx.clone();
        let ctx2 = ctx.clone();
        thread::spawn(move || {
            let res = build_transfer_preview_result(&path_str);
            let _ = tx.send(UiEvent::TransferPreviewLoaded(gen, None, None, res));
            ctx2.request_repaint();
        });
    }

    pub(super) fn request_adb_remote_preview(
        &mut self,
        ctx: &egui::Context,
        item: &RemoteFileItem,
    ) {
        self.transfer_preview_gen = self.transfer_preview_gen.wrapping_add(1);
        let gen = self.transfer_preview_gen;
        let remote_path = item.full_path.clone();
        let file_name = item.name.clone();
        let cache_dir = transfer_preview_cache_dir().join("adb");
        let cached_file = cache_dir.join(&file_name);

        self.transfer_preview_meta = Some(TransferPreviewMeta {
            file_name: file_name.clone(),
            local_path: cached_file.to_string_lossy().to_string(),
            size_bytes: 0,
            direction: Some(TransferDir::PhoneToPc),
            speed_mbps: None,
            timestamp: item.modified_display.clone(),
            note: if is_en() {
                format!("Preview from phone: {remote_path}")
            } else {
                format!("Vista previa desde teléfono: {remote_path}")
            },
        });
        self.transfer_preview_content = TransferPreviewContent::Loading;
        self.transfer_preview_zoom = 0.0;

        let eng = Arc::clone(&self.engine);
        let tx = self.tx.clone();
        let ctx2 = ctx.clone();
        thread::spawn(move || {
            let pull_res = eng.pull_from_phone(&[remote_path.clone()], &cache_dir);
            if !pull_res.ok {
                let _ = tx.send(UiEvent::TransferPreviewLoaded(
                    gen,
                    None,
                    None,
                    TransferPreviewResult::Missing {
                        reason: if is_en() {
                            format!("Failed to get file from phone:\n{}", pull_res.message)
                        } else {
                            format!(
                                "No se pudo obtener el archivo del teléfono:\n{}",
                                pull_res.message
                            )
                        },
                    },
                ));
                ctx2.request_repaint();
                return;
            }
            let local_str = pull_res
                .extra_path
                .unwrap_or_else(|| cached_file.to_string_lossy().to_string());
            let sz = std::fs::metadata(&local_str).map(|m| m.len()).ok();
            let res = build_transfer_preview_result(&local_str);
            let _ = tx.send(UiEvent::TransferPreviewLoaded(
                gen,
                Some(local_str),
                sz,
                res,
            ));
            ctx2.request_repaint();
        });
    }

    fn request_lan_shared_preview(
        &mut self,
        ctx: &egui::Context,
        f: crate::companion_lan::PhoneSharedFile,
    ) {
        self.transfer_preview_gen = self.transfer_preview_gen.wrapping_add(1);
        let gen = self.transfer_preview_gen;
        let cache_dir = transfer_preview_cache_dir().join("lan");
        let safe_name: String = f
            .name
            .chars()
            .map(|c| match c {
                '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
                _ => c,
            })
            .collect();
        let cached_file = cache_dir.join(if safe_name.is_empty() {
            "archivo.bin".to_string()
        } else {
            safe_name
        });
        let cached_str = cached_file.to_string_lossy().to_string();

        self.transfer_preview_meta = Some(TransferPreviewMeta {
            file_name: f.name.clone(),
            local_path: cached_str.clone(),
            size_bytes: f.size,
            direction: Some(TransferDir::PhoneToPc),
            speed_mbps: None,
            timestamp: f.category.clone(),
            note: tr(
                "Direct Wi-Fi Direct preview",
                "Vista previa directa por Wi-Fi Directo",
            )
            .to_string(),
        });
        self.transfer_preview_content = TransferPreviewContent::Loading;
        self.transfer_preview_zoom = 0.0;

        let lan = Arc::clone(&self.lan);
        let tx = self.tx.clone();
        let ctx2 = ctx.clone();
        let fid = f.id.clone();
        thread::spawn(move || {
            match lan.fetch_phone_file_to_path(&fid, &cached_file) {
                Ok(sz) => {
                    let res = build_transfer_preview_result(&cached_str);
                    let _ = tx.send(UiEvent::TransferPreviewLoaded(
                        gen,
                        Some(cached_str),
                        Some(sz),
                        res,
                    ));
                }
                Err(e) => {
                    let _ = tx.send(UiEvent::TransferPreviewLoaded(
                        gen,
                        None,
                        None,
                        TransferPreviewResult::Missing { reason: e },
                    ));
                }
            }
            ctx2.request_repaint();
        });
    }
}

fn transfer_preview_cache_dir() -> PathBuf {
    std::env::temp_dir().join("MonitorTelefono_preview")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TransferFileCat {
    Image,
    Media,
    Doc,
    Package,
    Other,
}

fn classify_transfer_file(name: &str) -> (&'static str, &'static str, Color32, TransferFileCat) {
    let ext = Path::new(name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "ico" => {
            ("🖼", "IMG", pal().win_teal, TransferFileCat::Image)
        }
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "3gp" | "m4v" => {
            ("🎬", "VID", pal().win_purple, TransferFileCat::Media)
        }
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "opus" => {
            ("🎵", "AUD", pal().win_amber, TransferFileCat::Media)
        }
        "apk" | "xapk" | "apks" | "apkm" => {
            ("📦", "APK", pal().win_green, TransferFileCat::Package)
        }
        "zip" | "rar" | "7z" | "tar" | "gz" => {
            ("🗜", "ZIP", pal().rust_orange, TransferFileCat::Package)
        }
        "pdf" => ("📑", "PDF", pal().win_red, TransferFileCat::Doc),
        "txt" | "md" | "log" | "json" | "xml" | "csv" | "rs" | "py" | "js" | "ts" | "html"
        | "css" | "kt" | "java" | "c" | "cpp" | "h" | "ini" | "toml" | "yaml" | "yml" | "sh"
        | "bat" | "sql" | "cfg" | "conf" | "env" => {
            ("📄", "TXT", pal().win_blue, TransferFileCat::Doc)
        }
        _ => ("📁", "FILE", pal().muted, TransferFileCat::Other),
    }
}

fn matches_transfer_filter(
    filter: TransferFilterKind,
    dir: Option<TransferDir>,
    cat: TransferFileCat,
) -> bool {
    match filter {
        TransferFilterKind::All => true,
        TransferFilterKind::Sent => dir == Some(TransferDir::PcToPhone),
        TransferFilterKind::Received => dir == Some(TransferDir::PhoneToPc),
        TransferFilterKind::Images => cat == TransferFileCat::Image,
        TransferFilterKind::Media => cat == TransferFileCat::Media,
        TransferFilterKind::Docs => cat == TransferFileCat::Doc,
        TransferFilterKind::Packages => cat == TransferFileCat::Package,
    }
}

fn reveal_file_in_explorer(path: &str) {
    let p = Path::new(path);
    if p.exists() {
        let _ = std::process::Command::new("explorer")
            .arg(format!("/select,{}", path))
            .spawn();
    } else if let Some(parent) = p.parent() {
        let _ = open_in_explorer(&parent.to_string_lossy());
    }
}

fn build_transfer_preview_result(path_str: &str) -> TransferPreviewResult {
    use std::io::Read;

    let path = Path::new(path_str);
    if !path.is_file() {
        return TransferPreviewResult::Missing {
            reason: if is_en() {
                format!("File does not exist on disk:\n{path_str}")
            } else {
                format!("El archivo no existe en disco:\n{path_str}")
            },
        };
    }

    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    // 1. Vista previa de imágenes (PNG, JPG, WebP, GIF, BMP, ICO)
    if matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "ico"
    ) {
        match image::ImageReader::open(path)
            .and_then(|r| r.with_guessed_format())
            .map_err(|e| e.to_string())
            .and_then(|r| r.decode().map_err(|e| e.to_string()))
        {
            Ok(img) => {
                let orig_w = img.width();
                let orig_h = img.height();
                let max_dim = 1600u32;
                let scaled = if orig_w > max_dim || orig_h > max_dim {
                    img.resize(max_dim, max_dim, image::imageops::FilterType::Triangle)
                } else {
                    img
                };
                let rgba = scaled.to_rgba8();
                let (w, h) = (rgba.width() as usize, rgba.height() as usize);
                return TransferPreviewResult::Image {
                    width: w,
                    height: h,
                    orig_w,
                    orig_h,
                    rgba: rgba.into_raw(),
                    format_label: ext.to_ascii_uppercase(),
                };
            }
            Err(e) => {
                return TransferPreviewResult::Missing {
                    reason: if is_en() {
                        format!("Failed to decode image ({ext}): {e}")
                    } else {
                        format!("No se pudo decodificar la imagen ({ext}): {e}")
                    },
                };
            }
        }
    }

    // 2. Vista previa de contenido de archivos comprimidos y paquetes Android (ZIP / APK / XAPK / APKS)
    if matches!(ext.as_str(), "zip" | "apk" | "xapk" | "apks" | "apkm") {
        if let Ok(file) = std::fs::File::open(path) {
            if let Ok(mut archive) = zip::ZipArchive::new(file) {
                let total_entries = archive.len();
                let mut entries = Vec::with_capacity(total_entries.min(120));
                let mut total_uncompressed: u64 = 0;
                for i in 0..total_entries {
                    if let Ok(entry) = archive.by_index(i) {
                        let sz = entry.size();
                        total_uncompressed = total_uncompressed.saturating_add(sz);
                        if entries.len() < 120 {
                            entries.push((entry.name().to_string(), sz));
                        }
                    }
                }
                return TransferPreviewResult::Archive {
                    entries,
                    total_entries,
                    total_uncompressed,
                    truncated: total_entries > 120,
                };
            }
        }
    }

    // 3. Vista previa de texto / código / logs / JSON / XML / CSV
    let is_known_text = matches!(
        ext.as_str(),
        "txt"
            | "md"
            | "log"
            | "json"
            | "xml"
            | "csv"
            | "rs"
            | "py"
            | "js"
            | "ts"
            | "html"
            | "css"
            | "kt"
            | "java"
            | "c"
            | "cpp"
            | "h"
            | "ini"
            | "toml"
            | "yaml"
            | "yml"
            | "sh"
            | "bat"
            | "sql"
            | "cfg"
            | "conf"
            | "env"
    );

    if let Ok(mut file) = std::fs::File::open(path) {
        let file_len = file.metadata().map(|m| m.len()).unwrap_or(0);
        let max_read = 65_536usize;
        let mut buf = vec![0u8; (file_len as usize).min(max_read)];
        if file.read_exact(&mut buf).is_ok() {
            let looks_like_text = if is_known_text {
                true
            } else if file_len > 0 && file_len <= 256 * 1024 && !buf.is_empty() {
                let sample = &buf[..buf.len().min(1024)];
                !sample.contains(&0)
                    && sample
                        .iter()
                        .filter(|&&b| b < 0x09 || (b > 0x0D && b < 0x20))
                        .count()
                        * 20
                        < sample.len()
            } else {
                false
            };

            if looks_like_text {
                let text = String::from_utf8_lossy(&buf).into_owned();
                let total_lines = text.lines().count().max(1);
                let lang_label = if ext.is_empty() {
                    "TEXTO".to_string()
                } else {
                    ext.to_ascii_uppercase()
                };
                return TransferPreviewResult::Text {
                    content: text,
                    total_lines,
                    truncated: file_len > max_read as u64,
                    lang_label,
                };
            }

            // 4. Metadatos y firma mágica para binarios (Video, Audio, PDF, etc.)
            let magic_desc = detect_magic_description(&buf, &ext);
            let modified_str = file
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .map(|st| {
                    let dt: chrono::DateTime<chrono::Local> = st.into();
                    dt.format("%d/%m/%Y %H:%M").to_string()
                })
                .unwrap_or_default();
            let kind_label = match ext.as_str() {
                "mp4" | "mkv" | "mov" | "avi" | "webm" | "3gp" | "m4v" => {
                    tr("Video File", "Archivo de Video").to_string()
                }
                "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "opus" => {
                    tr("Audio File", "Archivo de Audio").to_string()
                }
                "pdf" => tr("PDF Document", "Documento PDF").to_string(),
                _ if ext.is_empty() => tr("Binary File", "Archivo Binario").to_string(),
                _ => {
                    if is_en() {
                        format!("File .{}", ext.to_ascii_uppercase())
                    } else {
                        format!("Archivo .{}", ext.to_ascii_uppercase())
                    }
                }
            };
            return TransferPreviewResult::BinaryInfo {
                kind_label,
                magic_desc,
                modified_str,
            };
        }
    }

    TransferPreviewResult::Missing {
        reason: tr(
            "Failed to read the file content.",
            "No se pudo leer el contenido del archivo.",
        )
        .to_string(),
    }
}

fn detect_magic_description(head: &[u8], ext: &str) -> String {
    if head.starts_with(b"%PDF-") {
        return "Firma detectada: Documento PDF".to_string();
    }
    if head.len() >= 12 && &head[4..8] == b"ftyp" {
        return tr(
            "Signature detected: Video/Container MP4 (ISO Base Media)",
            "Firma detectada: Video/Contenedor MP4 (ISO Base Media)",
        )
        .to_string();
    }
    if head.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        return "Firma detectada: Video Matroska / WebM".to_string();
    }
    if head.starts_with(b"ID3") || (head.len() >= 2 && head[0] == 0xFF && (head[1] & 0xE0) == 0xE0)
    {
        return tr(
            "Detected signature: Audio MP3",
            "Firma detectada: Audio MP3",
        )
        .to_string();
    }
    if head.starts_with(b"fLaC") {
        return "Firma detectada: Audio FLAC sin pérdida".to_string();
    }
    if head.starts_with(b"OggS") {
        return "Firma detectada: Audio OGG / Opus".to_string();
    }
    if head.len() >= 12 && head.starts_with(b"RIFF") && &head[8..12] == b"WAVE" {
        return tr(
            "Detected signature: Audio WAV (RIFF)",
            "Firma detectada: Audio WAV (RIFF)",
        )
        .to_string();
    }
    if head.starts_with(b"Rar!") {
        return "Firma detectada: Archivo comprimido RAR".to_string();
    }
    if head.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
        return tr(
            "Detected signature: 7-Zip compressed archive",
            "Firma detectada: Archivo comprimido 7-Zip",
        )
        .to_string();
    }
    if head.starts_with(b"MZ") {
        return "Firma detectada: Ejecutable Windows (PE)".to_string();
    }
    if ext.is_empty() {
        tr(
            "Binary file without integrated preview",
            "Archivo binario sin vista previa integrada",
        )
        .to_string()
    } else {
        if is_en() {
            format!(
                "Format .{} · Open with your default Windows app",
                ext.to_ascii_uppercase()
            )
        } else {
            format!(
                "Formato .{} · Ábrelo con tu app predeterminada de Windows",
                ext.to_ascii_uppercase()
            )
        }
    }
}
