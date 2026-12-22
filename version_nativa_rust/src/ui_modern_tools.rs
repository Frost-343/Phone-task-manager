use super::ui_modern::*;
use super::*;

impl MonitorApp {
    // ==================== PESTAÑA 4 STUDIO: SUITE ANDROID (5 MÓDULOS) ====================
    pub(super) fn render_modern_tools_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        stats: &PhoneStats,
    ) {
        // Barra superior unificada de navegación por cápsulas + atajos universales en 1 clic
        studio_subcard().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let crash_lbl = if self.logcat_crash_count > 0 {
                    format!("📜 Logcat ({} 💥)", self.logcat_crash_count)
                } else {
                    "📜 Logcat".to_string()
                };
                for (sub, lbl, acc) in [
                    (
                        ToolsSubTab::Transfer,
                        "⇄ Transferir (Wi-Fi)",
                        pal().win_green,
                    ),
                    (ToolsSubTab::Screen, "🖥 Pantalla & Puente", pal().win_teal),
                    (ToolsSubTab::Files, "📁 Archivos & APK", pal().win_blue),
                    (ToolsSubTab::Apps, "📦 Aplicaciones", pal().win_purple),
                    (
                        ToolsSubTab::Logcat,
                        crash_lbl.as_str(),
                        if self.logcat_crash_count > 0 {
                            pal().win_red
                        } else {
                            pal().win_amber
                        },
                    ),
                    (ToolsSubTab::Optimize, "🚀 Optimización", pal().win_green),
                ] {
                    if ui
                        .add(studio_pill_toggle(lbl, self.tools_subtab == sub, acc))
                        .clicked()
                    {
                        self.switch_tools_subtab(ctx, sub);
                    }
                }

                let mut render_modern_quick_btns = |ui: &mut egui::Ui| {
                    if ui
                        .add_enabled(
                            !self.busy_action,
                            studio_btn("🌐 URL a Móvil", pal().win_purple)
                                .min_size(Vec2::new(0.0, 24.0)),
                        )
                        .on_hover_text("Abre en el móvil el enlace copiado en Windows")
                        .clicked()
                    {
                        self.trigger_open_url_from_clipboard_or_input(ctx.clone(), true);
                    }
                    if ui
                        .add_enabled(
                            !self.busy_action,
                            studio_btn("📥 Móvil➔PC", pal().neutral_btn_bg)
                                .min_size(Vec2::new(0.0, 24.0)),
                        )
                        .on_hover_text("Traer texto del portapapeles del teléfono a Windows")
                        .clicked()
                    {
                        self.trigger_phone_clipboard_to_pc(ctx.clone());
                    }
                    if ui
                        .add_enabled(
                            !self.busy_action,
                            studio_btn("📤 PC➔Móvil", pal().win_blue)
                                .min_size(Vec2::new(0.0, 24.0)),
                        )
                        .on_hover_text(
                            "Enviar portapapeles de Windows al teléfono (Unicode / emojis)",
                        )
                        .clicked()
                    {
                        self.trigger_pc_clipboard_to_phone(ctx.clone(), false);
                    }
                    if ui
                        .add(studio_btn("📂", pal().neutral_btn_bg).min_size(Vec2::new(0.0, 24.0)))
                        .on_hover_text("Abrir carpeta local de capturas")
                        .clicked()
                    {
                        let folder = dirs_captures();
                        let _ = std::fs::create_dir_all(&folder);
                        let _ = open_in_explorer(&folder.to_string_lossy());
                    }
                    if ui
                        .add_enabled(
                            !self.busy_action && stats.connected,
                            studio_btn("📸 Captura", pal().win_teal).min_size(Vec2::new(0.0, 24.0)),
                        )
                        .on_hover_text("Guardar captura PNG del móvil en Pictures\\MonitorTelefono")
                        .clicked()
                    {
                        self.action_save_screenshot(ctx);
                    }
                };

                if ui.available_width() >= 470.0 {
                    ui.with_layout(
                        Layout::right_to_left(Align::Center),
                        render_modern_quick_btns,
                    );
                } else {
                    render_modern_quick_btns(ui);
                }
            });
        });

        ui.add_space(8.0);

        match self.tools_subtab {
            ToolsSubTab::Transfer => self.render_wifi_transfer_tab(ui, ctx),
            ToolsSubTab::Screen => self.render_modern_screen_subtab(ui, ctx, stats),
            ToolsSubTab::Files => self.render_modern_files_subtab(ui, ctx),
            ToolsSubTab::Apps => self.render_modern_apps_subtab(ui, ctx),
            ToolsSubTab::Logcat => self.render_modern_logcat_subtab(ui, ctx),
            ToolsSubTab::Optimize => self.render_modern_optimize_subtab(ui, ctx, stats),
        }
    }

    // ==================== 4.1 PANTALLA, PUENTE UNICODE Y VISOR EN VIVO ====================
    fn render_modern_screen_subtab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        stats: &PhoneStats,
    ) {
        let avail_h = ui.available_height().max(260.0);

        ui.columns(2, |cols| {
            // Columna izquierda: Scrcpy 60 FPS + Control Remoto + Puente Portapapeles & URL
            let lw = cols[0].available_width();
            ScrollArea::vertical()
                .id_salt("modern_screen_left_scroll")
                .max_height(avail_h)
                .auto_shrink([false, false])
                .show(&mut cols[0], |ui| {
                    ui.set_width((lw - 8.0).max(240.0));

                    // Tarjeta 1: Scrcpy Studio 60 FPS
                    studio_card_accent(pal().win_teal).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        studio_section_title(
                            ui,
                            "📱 Espejo Scrcpy 60 FPS Ultra-Baja Latencia",
                            "Control total con teclado y ratón en ventana dedicada acelerada",
                            pal().win_teal,
                        );
                        ui.add_space(8.0);

                        ui.horizontal_wrapped(|ui| {
                            for (id, lbl) in [
                                ("high", "🔥 Alta 60 FPS"),
                                ("wifi", "📶 Wi-Fi Fluido"),
                                ("eco", "🌱 Económico"),
                            ] {
                                if ui
                                    .add(studio_pill_toggle(
                                        lbl,
                                        self.scrcpy_preset == id,
                                        pal().win_teal,
                                    ))
                                    .clicked()
                                {
                                    self.scrcpy_preset = id.to_string();
                                }
                            }
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut self.scrcpy_turn_off, "Apagar pantalla física");
                            ui.checkbox(&mut self.scrcpy_on_top, "Siempre encima");
                            ui.checkbox(&mut self.scrcpy_view_only, "Solo lectura");
                            ui.checkbox(&mut self.scrcpy_mute, "Silenciar audio");
                        });
                        ui.add_space(8.0);
                        if ui
                            .add(
                                studio_btn("🚀 Lanzar Ventana Scrcpy 60 FPS", pal().win_teal)
                                    .min_size(Vec2::new(ui.available_width(), 32.0)),
                            )
                            .clicked()
                        {
                            self.action_launch_scrcpy();
                        }
                    });

                    ui.add_space(8.0);

                    // Tarjeta 2: Control Remoto Físico + Inyección rápida de texto
                    studio_card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        studio_section_title(
                            ui,
                            "🎮 Botonera Física & Teclado Remoto",
                            "Envía pulsaciones nativas de navegación, volumen y encendido",
                            pal().win_blue,
                        );
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            for (lbl, key) in [
                                ("◀ Atrás", 4),
                                ("⌂ Inicio", 3),
                                ("▢ Recientes", 187),
                                ("🔉 Vol -", 25),
                                ("🔊 Vol +", 24),
                                ("⏻ Power", 26),
                            ] {
                                if ui.add(studio_btn(lbl, pal().neutral_btn_bg)).clicked() {
                                    let eng = Arc::clone(&self.engine);
                                    thread::spawn(move || eng.send_key(key));
                                }
                            }
                        });
                        ui.add_space(7.0);
                        ui.horizontal(|ui| {
                            let iw = (ui.available_width() - 96.0).max(110.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.screen_text_input)
                                    .desired_width(iw)
                                    .hint_text("Escribir texto rápido ASCII en el foco actual..."),
                            );
                            if ui.add(studio_btn("⌨ Enviar", pal().win_blue)).clicked() {
                                let txt = self.screen_text_input.clone();
                                self.screen_text_input.clear();
                                self.spawn_action(ctx.clone(), "Enviando texto...", move |e| {
                                    e.send_text(&txt)
                                });
                            }
                        });
                    });

                    ui.add_space(8.0);

                    // Tarjeta 3: Puente Bidireccional Unicode + Lanzador de Enlaces URL
                    studio_card_accent(pal().win_purple).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        studio_section_title(
                            ui,
                            "📋 Puente Portapapeles Unicode & Enlaces URL",
                            "Soporte completo de tildes, ñ, emojis y apertura directa de deep-links",
                            pal().win_purple,
                        );
                        ui.add_space(8.0);

                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn("📤 PC ➔ Móvil", pal().win_blue),
                                )
                                .clicked()
                            {
                                self.trigger_pc_clipboard_to_phone(ctx.clone(), false);
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn("📲 Pegar en Móvil", pal().win_teal),
                                )
                                .clicked()
                            {
                                self.trigger_pc_clipboard_to_phone(ctx.clone(), true);
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn("📥 Móvil ➔ PC", pal().neutral_btn_bg),
                                )
                                .clicked()
                            {
                                self.trigger_phone_clipboard_to_pc(ctx.clone());
                            }
                        });

                        ui.add_space(6.0);
                        ui.add(
                            egui::TextEdit::multiline(&mut self.clipboard_sync_text)
                                .desired_rows(2)
                                .desired_width(ui.available_width())
                                .hint_text("Escribe o edita texto Unicode / emojis para transferir..."),
                        );
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.busy_action && !self.clipboard_sync_text.trim().is_empty(),
                                    studio_btn("📤 Copiar texto al móvil", pal().neutral_btn_bg),
                                )
                                .clicked()
                            {
                                let txt = self.clipboard_sync_text.clone();
                                self.spawn_action(
                                    ctx.clone(),
                                    "📤 Copiando texto al móvil...",
                                    move |e| e.set_phone_clipboard(&txt, false),
                                );
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action && !self.clipboard_sync_text.trim().is_empty(),
                                    studio_btn("📲 Copiar y pegar directo", pal().win_purple),
                                )
                                .clicked()
                            {
                                let txt = self.clipboard_sync_text.clone();
                                self.spawn_action(
                                    ctx.clone(),
                                    "📲 Pegando texto en el móvil...",
                                    move |e| e.set_phone_clipboard(&txt, true),
                                );
                            }
                        });

                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let uw = (ui.available_width() - 104.0).max(110.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.url_launch_input)
                                    .desired_width(uw)
                                    .hint_text("https://... o enlace YouTube / WhatsApp / Maps"),
                            );
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn("🌐 Abrir URL", pal().win_purple),
                                )
                                .clicked()
                            {
                                self.trigger_open_url_from_clipboard_or_input(ctx.clone(), false);
                            }
                        });
                    });
                });

            // Columna derecha: Visor táctil integrado con marco moderno
            let rw = cols[1].available_width();
            studio_card().show(&mut cols[1], |ui| {
                ui.set_width((rw - 26.0).max(220.0));
                ui.set_min_height((avail_h - 28.0).max(220.0));

                ui.horizontal(|ui| {
                    studio_section_title(
                        ui,
                        "🖼 Lienzo Táctil Integrado",
                        "Clic = Toque · Arrastrar = Deslizar",
                        if self.preview_live {
                            pal().win_green
                        } else {
                            pal().muted
                        },
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                stats.connected,
                                studio_btn("📸 Frame", pal().neutral_btn_bg),
                            )
                            .clicked()
                        {
                            self.request_preview_frame(ctx.clone());
                        }
                        let (lbl, col) = if self.preview_live {
                            ("⏸ Pausar Vivo", pal().danger_btn)
                        } else {
                            ("▶ Vista en Vivo", pal().win_blue)
                        };
                        if ui.add(studio_btn(lbl, col)).clicked() {
                            self.preview_live = !self.preview_live;
                            if self.preview_live {
                                self.request_preview_frame(ctx.clone());
                            }
                        }
                    });
                });
                ui.add_space(8.0);

                let canvas_avail = ui.available_size();
                Frame::none()
                    .fill(pal().card_alt)
                    .stroke(Stroke::new(1.5_f32, pal().border_hi))
                    .rounding(Rounding::same(16.0))
                    .inner_margin(Margin::same(8.0))
                    .show(ui, |ui| {
                        ui.set_min_size(Vec2::new(
                            (canvas_avail.x - 18.0).max(180.0),
                            (canvas_avail.y - 20.0).max(180.0),
                        ));
                        let inner = ui.available_size();
                        if let Some(tex) = &self.preview_texture {
                            let [iw, ih] = self.preview_img_size;
                            if iw > 0 && ih > 0 {
                                let scale = ((inner.x - 8.0) / iw as f32)
                                    .min((inner.y - 8.0).max(160.0) / ih as f32)
                                    .min(1.0);
                                let disp = Vec2::new(iw as f32 * scale, ih as f32 * scale);
                                let img_resp = ui
                                    .centered_and_justified(|ui| {
                                        ui.add(
                                            egui::Image::new((tex.id(), disp))
                                                .rounding(10.0)
                                                .sense(Sense::click_and_drag()),
                                        )
                                    })
                                    .inner;

                                let map_pos = |pos: Pos2, rect: Rect| -> (i32, i32) {
                                    let rx = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                                    let ry = ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
                                    ((rx * iw as f32) as i32, (ry * ih as f32) as i32)
                                };

                                if img_resp.drag_started() {
                                    if let Some(pos) = img_resp.interact_pointer_pos() {
                                        self.drag_start_phone = Some(map_pos(pos, img_resp.rect));
                                    }
                                }
                                if img_resp.drag_stopped() {
                                    if let (Some(p1), Some(pos)) =
                                        (self.drag_start_phone.take(), img_resp.interact_pointer_pos())
                                    {
                                        let p2 = map_pos(pos, img_resp.rect);
                                        let eng = Arc::clone(&self.engine);
                                        let dist =
                                            ((p2.0 - p1.0).pow(2) + (p2.1 - p1.1).pow(2)) as f32;
                                        thread::spawn(move || {
                                            if dist.sqrt() < 20.0 {
                                                eng.send_tap(p2.0, p2.1);
                                            } else {
                                                eng.send_swipe(p1.0, p1.1, p2.0, p2.1, 260);
                                            }
                                        });
                                    }
                                } else if img_resp.clicked() {
                                    if let Some(pos) = img_resp.interact_pointer_pos() {
                                        let p = map_pos(pos, img_resp.rect);
                                        let eng = Arc::clone(&self.engine);
                                        thread::spawn(move || eng.send_tap(p.0, p.1));
                                    }
                                }
                            }
                        } else {
                            ui.centered_and_justified(|ui| {
                                ui.label(
                                    RichText::new("📱 Pulsa «▶ Vista en Vivo» para interactuar con la pantalla aquí mismo")
                                        .size(12.0)
                                        .color(pal().muted),
                                );
                            });
                        }
                    });
            });
        });
    }

    // ==================== 4.2 EXPLORADOR DE ARCHIVOS & INSTALADOR SPLIT APK ====================
    fn render_modern_files_subtab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let avail_h = ui.available_height().max(250.0);
        let total_w = ui.available_width();
        let places_w = 192.0_f32.min(total_w * 0.25);
        let main_w = (total_w - places_w - 10.0).max(340.0);

        ui.horizontal_top(|ui| {
            // Barra lateral de Ubicaciones Rápidas + Instalador APK/Split
            ui.allocate_ui_with_layout(
                Vec2::new(places_w, avail_h),
                Layout::top_down(Align::Min),
                |ui| {
                    studio_card().show(ui, |ui| {
                        ui.set_width((places_w - 26.0).max(140.0));
                        ui.set_min_height((avail_h - 28.0).max(200.0));

                        ui.label(
                            RichText::new("UBICACIONES RÁPIDAS")
                                .size(10.3)
                                .strong()
                                .color(pal().muted),
                        );
                        ui.add_space(5.0);
                        let norm_cur = normalize_remote_path(&self.remote_path);
                        for (lbl, path) in [
                            ("⬇  Descargas", "/sdcard/Download"),
                            ("📷  Cámara (DCIM)", "/sdcard/DCIM"),
                            ("🖼  Imágenes", "/sdcard/Pictures"),
                            ("📄  Documentos", "/sdcard/Documents"),
                            ("🎵  Música", "/sdcard/Music"),
                            ("💾  Raíz /sdcard", "/sdcard"),
                        ] {
                            let active = norm_cur == path;
                            if ui
                                .add(
                                    studio_pill_toggle(lbl, active, pal().win_blue)
                                        .min_size(Vec2::new(ui.available_width(), 27.0)),
                                )
                                .clicked()
                            {
                                self.load_remote_dir(ctx.clone(), path.to_string());
                            }
                            ui.add_space(3.0);
                        }

                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(8.0);

                        ui.label(
                            RichText::new("INSTALADOR PAQUETES")
                                .size(10.3)
                                .strong()
                                .color(pal().muted),
                        );
                        ui.add_space(4.0);
                        if ui
                            .add_enabled(
                                !self.busy_action,
                                studio_btn("📦 Instalar APK / Split", pal().win_purple)
                                    .min_size(Vec2::new(ui.available_width(), 30.0)),
                            )
                            .on_hover_text("Instala .apk, .xapk, .apks, .apkm o múltiples splits")
                            .clicked()
                        {
                            if let Some(apks) = rfd::FileDialog::new()
                                .add_filter(
                                    "Paquetes Android",
                                    &["apk", "xapk", "apks", "apkm"],
                                )
                                .pick_files()
                            {
                                let smart = self.smart_apk_install;
                                self.spawn_action(
                                    ctx.clone(),
                                    "📦 Instalando paquete(s) APK / Split...",
                                    move |e| e.install_packages_batch(&apks, smart),
                                );
                            }
                        }

                        ui.add_space(6.0);
                        if ui
                            .checkbox(&mut self.smart_apk_install, "Auto-permisos (-r -d -g)")
                            .changed()
                        {
                            save_smart_apk_pref(self.smart_apk_install);
                        }

                        ui.add_space(8.0);
                        studio_subcard().show(ui, |ui| {
                            ui.label(
                                RichText::new("💡 También puedes arrastrar archivos o APKs desde Windows sobre cualquier pestaña.")
                                    .size(10.4)
                                    .color(pal().muted),
                            );
                        });
                    });
                },
            );

            // Panel principal del Explorador
            ui.allocate_ui_with_layout(
                Vec2::new(main_w, avail_h),
                Layout::top_down(Align::Min),
                |ui| {
                    studio_card().show(ui, |ui| {
                        ui.set_width((main_w - 28.0).max(280.0));
                        ui.set_min_height((avail_h - 28.0).max(200.0));

                        // Fila 1: Breadcrumbs interactivos + ruta editable
                        let norm = normalize_remote_path(&self.remote_path);
                        let mut jump_to: Option<String> = None;
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add(studio_btn("⬆", pal().neutral_btn_bg))
                                .on_hover_text("Subir a carpeta superior")
                                .clicked()
                            {
                                let parent = norm
                                    .rsplit_once('/')
                                    .map(|(a, _)| if a.is_empty() { "/" } else { a })
                                    .unwrap_or("/");
                                jump_to = Some(parent.to_string());
                            }
                            if ui
                                .add(studio_btn("↻", pal().neutral_btn_bg))
                                .on_hover_text("Recargar directorio")
                                .clicked()
                            {
                                jump_to = Some(self.remote_path.clone());
                            }

                            // Migas de pan (Breadcrumbs)
                            let mut acc_path = String::new();
                            for seg in norm.split('/').filter(|s| !s.is_empty()) {
                                acc_path.push('/');
                                acc_path.push_str(seg);
                                let target_p = acc_path.clone();
                                if ui
                                    .add(
                                        studio_pill_toggle(seg, target_p == norm, pal().win_blue)
                                            .min_size(Vec2::new(0.0, 23.0)),
                                    )
                                    .clicked()
                                {
                                    jump_to = Some(target_p);
                                }
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.add(studio_btn("Ir", pal().win_blue)).clicked() {
                                    jump_to = Some(self.remote_path.clone());
                                }
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.remote_path)
                                        .desired_width(190.0),
                                );
                            });
                        });
                        if let Some(dest) = jump_to {
                            self.load_remote_dir(ctx.clone(), dest);
                        }

                        ui.add_space(6.0);

                        // Fila 2: Acciones de transferencia y creación de carpeta
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn("📤 Subir archivos", pal().win_blue),
                                )
                                .clicked()
                            {
                                if let Some(files) = rfd::FileDialog::new().pick_files() {
                                    let dest_remote = self.remote_path.clone();
                                    self.busy_action = true;
                                    self.show_toast(
                                        format!("Enviando {} archivo(s)...", files.len()),
                                        pal().win_amber,
                                        0,
                                    );
                                    let eng = Arc::clone(&self.engine);
                                    let tx = self.tx.clone();
                                    let ctx2 = ctx.clone();
                                    thread::spawn(move || {
                                        let res = eng.push_to_phone(&files, &dest_remote);
                                        let _ = tx.send(UiEvent::FileOpFinished(res));
                                        ctx2.request_repaint();
                                    });
                                }
                            }

                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn("📁 Subir carpeta", pal().neutral_btn_bg),
                                )
                                .clicked()
                            {
                                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                    let dest_remote = self.remote_path.clone();
                                    self.busy_action = true;
                                    self.show_toast("Enviando carpeta...", pal().win_amber, 0);
                                    let eng = Arc::clone(&self.engine);
                                    let tx = self.tx.clone();
                                    let ctx2 = ctx.clone();
                                    thread::spawn(move || {
                                        let res = eng.push_to_phone(&[folder], &dest_remote);
                                        let _ = tx.send(UiEvent::FileOpFinished(res));
                                        ctx2.request_repaint();
                                    });
                                }
                            }

                            let sel_cnt = self.checked_remote_paths.len();
                            let dl_lbl = if sel_cnt > 0 {
                                format!("📥 Descargar ({sel_cnt})")
                            } else {
                                "📥 Descargar".to_string()
                            };
                            if ui
                                .add_enabled(
                                    !self.busy_action && sel_cnt > 0,
                                    studio_btn(&dl_lbl, pal().win_teal),
                                )
                                .clicked()
                            {
                                if let Some(dest_pc) = rfd::FileDialog::new().pick_folder() {
                                    let remote_list: Vec<String> =
                                        self.checked_remote_paths.iter().cloned().collect();
                                    self.busy_action = true;
                                    self.show_toast(
                                        format!("Descargando {} elemento(s)...", remote_list.len()),
                                        pal().win_amber,
                                        0,
                                    );
                                    let eng = Arc::clone(&self.engine);
                                    let tx = self.tx.clone();
                                    let ctx2 = ctx.clone();
                                    thread::spawn(move || {
                                        let res = eng.pull_from_phone(&remote_list, &dest_pc);
                                        let _ = tx.send(UiEvent::FileOpFinished(res));
                                        ctx2.request_repaint();
                                    });
                                }
                            }

                            if sel_cnt > 0
                                && ui.add(studio_btn("☐ Desmarcar", pal().neutral_btn_bg)).clicked()
                            {
                                self.checked_remote_paths.clear();
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add_enabled(
                                        !self.busy_action
                                            && !self.new_folder_name.trim().is_empty(),
                                        studio_btn("+ Crear", pal().neutral_btn_bg),
                                    )
                                    .clicked()
                                {
                                    let parent = self.remote_path.clone();
                                    let name = self.new_folder_name.clone();
                                    self.new_folder_name.clear();
                                    self.busy_action = true;
                                    let eng = Arc::clone(&self.engine);
                                    let tx = self.tx.clone();
                                    let ctx2 = ctx.clone();
                                    thread::spawn(move || {
                                        let res = eng.create_remote_folder(&parent, &name);
                                        let _ = tx.send(UiEvent::FileOpFinished(res));
                                        ctx2.request_repaint();
                                    });
                                }
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.new_folder_name)
                                        .desired_width(128.0)
                                        .hint_text("Nueva carpeta..."),
                                );
                            });
                        });

                        ui.add_space(6.0);

                        // Tabla moderna de archivos
                        let items = self.remote_items.clone();
                        let mut enter_dir: Option<String> = None;
                        let body_h = (avail_h - 118.0).max(120.0);

                        TableBuilder::new(ui)
                            .id_salt("modern_files_table")
                            .striped(true)
                            .cell_layout(Layout::left_to_right(Align::Center))
                            .min_scrolled_height(body_h)
                            .max_scroll_height(body_h)
                            .column(Column::exact(28.0))
                            .column(Column::remainder().at_least(200.0))
                            .column(Column::exact(96.0))
                            .column(Column::exact(90.0))
                            .column(Column::exact(130.0))
                            .header(24.0, |mut hdr| {
                                for h in ["✓", "Nombre", "Tipo", "Tamaño", "Modificado"] {
                                    hdr.col(|ui| {
                                        ui.label(RichText::new(h).size(11.0).strong().color(pal().muted));
                                    });
                                }
                            })
                            .body(|body| {
                                body.rows(29.0, items.len(), |mut row| {
                                    let it = &items[row.index()];
                                    row.col(|ui| {
                                        let mut ck = self.checked_remote_paths.contains(&it.full_path);
                                        if ui.checkbox(&mut ck, "").changed() {
                                            if ck {
                                                self.checked_remote_paths.insert(it.full_path.clone());
                                            } else {
                                                self.checked_remote_paths.remove(&it.full_path);
                                            }
                                        }
                                    });
                                    row.col(|ui| {
                                        let ico = if it.is_dir { "📁" } else { "📄" };
                                        let col = if it.is_dir { pal().win_amber } else { pal().text };
                                        let resp = ui.add(
                                            egui::Label::new(
                                                RichText::new(format!("{ico}  {}", it.name))
                                                    .size(12.0)
                                                    .strong()
                                                    .color(col),
                                            )
                                            .truncate()
                                            .sense(Sense::click()),
                                        );
                                        if resp.clicked() {
                                            if it.is_dir {
                                                enter_dir = Some(it.full_path.clone());
                                            } else if self.checked_remote_paths.contains(&it.full_path) {
                                                self.checked_remote_paths.remove(&it.full_path);
                                            } else {
                                                self.checked_remote_paths.insert(it.full_path.clone());
                                            }
                                        }
                                    });
                                    row.col(|ui| {
                                        studio_chip(
                                            ui,
                                            &it.kind_display,
                                            if it.is_dir { pal().win_amber } else { pal().win_blue },
                                        );
                                    });
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(&it.size_display).size(11.3).color(pal().text),
                                        );
                                    });
                                    row.col(|ui| {
                                        ui.label(
                                            RichText::new(&it.modified_display)
                                                .size(11.0)
                                                .color(pal().muted),
                                        );
                                    });
                                });
                            });

                        if let Some(dir) = enter_dir {
                            self.load_remote_dir(ctx.clone(), dir);
                        }
                    });
                },
            );
        });
    }

    // ==================== 4.3 GESTOR DE APLICACIONES & BACKUP SPLIT APKS ====================
    fn render_modern_apps_subtab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if !self.apps_loaded_once && !self.apps_busy {
            self.load_installed_apps(ctx.clone());
        }

        let user_cnt = self.installed_apps.iter().filter(|a| !a.is_system).count();
        let sys_cnt = self.installed_apps.iter().filter(|a| a.is_system).count();
        let dis_cnt = self.installed_apps.iter().filter(|a| !a.enabled).count();

        // Barra superior de inventario, filtros por ámbito e instalador
        studio_card_accent(pal().win_purple).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.apps_filter)
                        .desired_width(230.0)
                        .hint_text("🔍 Buscar aplicación o id de paquete..."),
                );
                if !self.apps_filter.is_empty()
                    && ui.add(studio_btn("✕", pal().neutral_btn_bg)).clicked()
                {
                    self.apps_filter.clear();
                }

                for (code, lbl, acc) in [
                    (0u8, format!("👤 Usuario ({user_cnt})"), pal().win_green),
                    (1u8, format!("⚙ Sistema ({sys_cnt})"), pal().win_blue),
                    (
                        2u8,
                        format!("🚫 Inhabilitadas ({dis_cnt})"),
                        pal().win_amber,
                    ),
                    (
                        3u8,
                        format!("🌐 Todas ({})", self.installed_apps.len()),
                        pal().win_purple,
                    ),
                ] {
                    if ui
                        .add(studio_pill_toggle(
                            &lbl,
                            self.apps_scope_filter == code,
                            acc,
                        ))
                        .clicked()
                    {
                        self.apps_scope_filter = code;
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let r_lbl = if self.apps_busy {
                        "⏳..."
                    } else {
                        "↻ Recargar"
                    };
                    if ui
                        .add_enabled(!self.apps_busy, studio_btn(r_lbl, pal().neutral_btn_bg))
                        .clicked()
                    {
                        self.load_installed_apps(ctx.clone());
                    }

                    if ui
                        .add_enabled(
                            !self.busy_action,
                            studio_btn("📦 Instalar APK / XAPK / Split", pal().win_purple),
                        )
                        .clicked()
                    {
                        if let Some(paths) = rfd::FileDialog::new()
                            .add_filter("Paquetes Android", &["apk", "xapk", "apks", "apkm"])
                            .pick_files()
                        {
                            let tx2 = self.tx.clone();
                            let ctx2 = ctx.clone();
                            let smart = self.smart_apk_install;
                            self.spawn_action(
                                ctx.clone(),
                                "📦 Instalando paquete(s) APK / Split...",
                                move |e| {
                                    let res = e.install_packages_batch(&paths, smart);
                                    if res.ok {
                                        let (ok, list, msg) = e.list_installed_apps();
                                        let _ =
                                            tx2.send(UiEvent::InstalledAppsLoaded(ok, list, msg));
                                        ctx2.request_repaint();
                                    }
                                    res
                                },
                            );
                        }
                    }

                    if ui
                        .checkbox(&mut self.smart_apk_install, "Smart APK")
                        .on_hover_text(
                            "Concede permisos automáticos (-r -d -g) y auto-instala en Drag & Drop",
                        )
                        .changed()
                    {
                        save_smart_apk_pref(self.smart_apk_install);
                    }
                });
            });
        });

        ui.add_space(8.0);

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

        // Confirmación segura de desinstalación en línea
        if let Some(pkg_confirm) = self.apps_confirm_uninstall.clone() {
            studio_card_accent(pal().win_red).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("⚠ ¿Desinstalar '{pkg_confirm}' del dispositivo?"))
                            .size(12.2)
                            .strong()
                            .color(pal().win_red),
                    );
                    if ui
                        .add_enabled(
                            !self.busy_action,
                            studio_btn("🗑 Sí, desinstalar", pal().danger_btn),
                        )
                        .clicked()
                    {
                        self.apps_confirm_uninstall = None;
                        let tx2 = self.tx.clone();
                        let ctx2 = ctx.clone();
                        self.spawn_action(
                            ctx.clone(),
                            &format!("🗑 Desinstalando {pkg_confirm}..."),
                            move |e| {
                                let res = e.uninstall_package_user0(&pkg_confirm);
                                let (ok, list, msg) = e.list_installed_apps();
                                let _ = tx2.send(UiEvent::InstalledAppsLoaded(ok, list, msg));
                                ctx2.request_repaint();
                                res
                            },
                        );
                    }
                    if ui
                        .add(studio_btn("Cancelar", pal().neutral_btn_bg))
                        .clicked()
                    {
                        self.apps_confirm_uninstall = None;
                    }
                });
            });
            ui.add_space(6.0);
        }

        let avail_h = ui.available_height().max(180.0);
        studio_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let body_h = (avail_h - 42.0).max(140.0);

            TableBuilder::new(ui)
                .id_salt("modern_apps_table")
                .striped(true)
                .cell_layout(Layout::left_to_right(Align::Center))
                .min_scrolled_height(body_h)
                .max_scroll_height(body_h)
                .column(Column::remainder().at_least(210.0))
                .column(Column::exact(100.0))
                .column(Column::exact(315.0))
                .header(24.0, |mut hdr| {
                    hdr.col(|ui| {
                        ui.label(
                            RichText::new(format!("Aplicación ({} mostradas)", filtered.len()))
                                .size(11.0)
                                .strong()
                                .color(pal().muted),
                        );
                    });
                    hdr.col(|ui| {
                        ui.label(
                            RichText::new("Estado")
                                .size(11.0)
                                .strong()
                                .color(pal().muted),
                        );
                    });
                    hdr.col(|ui| {
                        ui.label(
                            RichText::new("Acciones rápidas")
                                .size(11.0)
                                .strong()
                                .color(pal().muted),
                        );
                    });
                })
                .body(|body| {
                    body.rows(38.0, filtered.len(), |mut row| {
                        let item = &filtered[row.index()];
                        row.col(|ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&item.friendly_name)
                                            .size(12.2)
                                            .strong()
                                            .color(pal().text),
                                    )
                                    .truncate(),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&item.package)
                                            .size(10.5)
                                            .monospace()
                                            .color(pal().muted),
                                    )
                                    .truncate(),
                                );
                            });
                        });

                        row.col(|ui| {
                            if !item.enabled {
                                studio_chip(ui, "Inhabilitada", pal().win_amber);
                            } else if item.protected {
                                studio_chip(ui, "🔒 Crítica", pal().muted);
                            } else if item.is_system {
                                studio_chip(ui, "Sistema", pal().win_blue);
                            } else {
                                studio_chip(ui, "Usuario", pal().win_green);
                            }
                        });

                        row.col(|ui| {
                            ui.horizontal(|ui| {
                                if ui
                                    .add_enabled(
                                        !self.busy_action && item.enabled,
                                        studio_btn("▶ Abrir", pal().win_blue)
                                            .min_size(Vec2::new(0.0, 24.0)),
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
                                        studio_btn("💾 Backup", pal().win_teal)
                                            .min_size(Vec2::new(0.0, 24.0)),
                                    )
                                    .on_hover_text(
                                        "Extraer APK o paquete completo multi-split (.apks) al PC",
                                    )
                                    .clicked()
                                {
                                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                        let pkg = item.package.clone();
                                        self.spawn_action(
                                            ctx.clone(),
                                            &format!("💾 Extrayendo APK / Splits de {pkg}..."),
                                            move |e| e.backup_apk_to_pc(&pkg, &folder),
                                        );
                                    }
                                }

                                let toggle_lbl = if item.enabled { "⏸" } else { "▶ Hab." };
                                if ui
                                    .add_enabled(
                                        !self.busy_action && !item.protected,
                                        studio_btn(toggle_lbl, pal().neutral_btn_bg)
                                            .min_size(Vec2::new(0.0, 24.0)),
                                    )
                                    .on_hover_text(if item.enabled {
                                        "Inhabilitar paquete"
                                    } else {
                                        "Volver a habilitar paquete"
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
                                            let res = e.set_package_enabled(&pkg, next_en);
                                            let (ok, list, msg) = e.list_installed_apps();
                                            let _ = tx2
                                                .send(UiEvent::InstalledAppsLoaded(ok, list, msg));
                                            ctx2.request_repaint();
                                            res
                                        },
                                    );
                                }

                                if ui
                                    .add_enabled(
                                        !self.busy_action && !item.protected,
                                        studio_btn("🗑", pal().danger_btn)
                                            .min_size(Vec2::new(0.0, 24.0)),
                                    )
                                    .on_hover_text("Desinstalar paquete (user 0)")
                                    .clicked()
                                {
                                    self.apps_confirm_uninstall = Some(item.package.clone());
                                }
                            });
                        });
                    });
                });
        });
    }

    // ==================== 4.4 CONSOLA LOGCAT & DETECTOR DE CRASHES ====================
    fn render_modern_logcat_subtab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if !self.logcat_loaded_once && !self.logcat_busy {
            self.load_logcat_snapshot(ctx.clone());
        } else if self.logcat_auto_refresh
            && !self.logcat_busy
            && self.last_logcat_poll.elapsed() >= Duration::from_millis(2500)
        {
            self.load_logcat_snapshot(ctx.clone());
        }

        studio_card_accent(if self.logcat_crash_count > 0 {
            pal().win_red
        } else {
            pal().win_amber
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.logcat_filter)
                        .desired_width(205.0)
                        .hint_text("🔍 Tag, PID, paquete o excepción..."),
                );

                for (code, lbl, acc) in [
                    (0u8, "Todos", pal().win_blue),
                    (
                        1u8,
                        &format!("💥 Crashes ({})", self.logcat_crash_count),
                        pal().win_red,
                    ),
                    (2u8, "E · Error", pal().rust_orange),
                    (3u8, "W · Warn", pal().win_amber),
                ] {
                    if ui
                        .add(studio_pill_toggle(
                            lbl,
                            self.logcat_level_filter == code,
                            acc,
                        ))
                        .clicked()
                    {
                        self.logcat_level_filter = code;
                    }
                }

                if ui
                    .checkbox(&mut self.logcat_crashes_only, "Solo buffer Crash")
                    .changed()
                {
                    self.load_logcat_snapshot(ctx.clone());
                }
                ui.checkbox(&mut self.logcat_auto_refresh, "🔄 Auto 2.5s");

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            !self.busy_action,
                            studio_btn("🧹 Vaciar", pal().neutral_btn_bg),
                        )
                        .clicked()
                    {
                        let tx2 = self.tx.clone();
                        let ctx2 = ctx.clone();
                        let crashes_only = self.logcat_crashes_only;
                        self.spawn_action(ctx.clone(), "🧹 Limpiando logcat...", move |e| {
                            let res = e.clear_logcat_buffer();
                            let (ok, entries, crashes, msg) =
                                e.fetch_logcat_snapshot(450, crashes_only);
                            let _ = tx2.send(UiEvent::LogcatLoaded(ok, entries, crashes, msg));
                            ctx2.request_repaint();
                            res
                        });
                    }
                    if ui.add(studio_btn("💾 Exportar", pal().win_teal)).clicked() {
                        let dump: String = self
                            .logcat_entries
                            .iter()
                            .map(|e| {
                                format!(
                                    "{} {:>5} {} {}: {}",
                                    e.timestamp, e.pid, e.level, e.tag, e.message
                                )
                            })
                            .collect::<Vec<_>>()
                            .join("\n");
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("logcat_capture.log")
                            .save_file()
                        {
                            let _ = std::fs::write(&path, dump);
                            self.show_toast(
                                format!("💾 Log guardado en {}", path.display()),
                                pal().win_green,
                                4000,
                            );
                        }
                    }
                    if ui
                        .add_enabled(!self.logcat_busy, studio_btn("↻ Capturar", pal().win_blue))
                        .clicked()
                    {
                        self.load_logcat_snapshot(ctx.clone());
                    }
                });
            });
        });

        ui.add_space(8.0);

        let q = self.logcat_filter.trim().to_ascii_lowercase();
        let filtered: Vec<LogcatEntry> = self
            .logcat_entries
            .iter()
            .filter(|e| match self.logcat_level_filter {
                1 => e.is_crash || e.level == 'F',
                2 => matches!(e.level, 'E' | 'F') || e.is_crash,
                3 => matches!(e.level, 'W' | 'E' | 'F') || e.is_crash,
                _ => true,
            })
            .filter(|e| {
                q.is_empty()
                    || e.tag.to_ascii_lowercase().contains(&q)
                    || e.message.to_ascii_lowercase().contains(&q)
                    || e.pid.contains(&q)
            })
            .cloned()
            .collect();

        let avail_h = ui.available_height().max(180.0);
        Frame::none()
            .fill(pal().chart_bg)
            .stroke(Stroke::new(1.0_f32, pal().border))
            .rounding(Rounding::same(12.0))
            .inner_margin(Margin::same(10.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let body_h = (avail_h - 26.0).max(140.0);

                TableBuilder::new(ui)
                    .id_salt("modern_logcat_table")
                    .striped(true)
                    .cell_layout(Layout::left_to_right(Align::Center))
                    .min_scrolled_height(body_h)
                    .max_scroll_height(body_h)
                    .column(Column::exact(105.0))
                    .column(Column::exact(36.0))
                    .column(Column::exact(150.0))
                    .column(Column::remainder().at_least(260.0))
                    .header(22.0, |mut hdr| {
                        for h in ["Hora / PID", "Niv", "Tag", "Mensaje (clic para copiar)"] {
                            hdr.col(|ui| {
                                ui.label(RichText::new(h).size(10.8).strong().color(pal().muted));
                            });
                        }
                    })
                    .body(|body| {
                        body.rows(25.0, filtered.len(), |mut row| {
                            let e = &filtered[row.index()];
                            let sev_col = if e.is_crash || e.level == 'F' {
                                pal().win_red
                            } else if e.level == 'E' {
                                pal().rust_orange
                            } else if e.level == 'W' {
                                pal().win_amber
                            } else if e.level == 'I' {
                                pal().win_green
                            } else {
                                pal().muted
                            };

                            row.col(|ui| {
                                ui.label(
                                    RichText::new(format!("{} · {}", e.timestamp, e.pid))
                                        .size(10.4)
                                        .monospace()
                                        .color(pal().muted),
                                );
                            });
                            row.col(|ui| {
                                studio_chip(ui, &e.level.to_string(), sev_col);
                            });
                            row.col(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&e.tag)
                                            .size(11.0)
                                            .strong()
                                            .monospace()
                                            .color(sev_col),
                                    )
                                    .truncate(),
                                );
                            });
                            row.col(|ui| {
                                let resp = ui.add(
                                    egui::Label::new(
                                        RichText::new(&e.message)
                                            .size(11.0)
                                            .monospace()
                                            .color(if e.is_crash { sev_col } else { pal().text }),
                                    )
                                    .truncate()
                                    .sense(Sense::click()),
                                );
                                if resp.on_hover_text(&e.message).clicked() {
                                    ctx.copy_text(format!(
                                        "{} [{}] {}: {}",
                                        e.timestamp, e.level, e.tag, e.message
                                    ));
                                    self.show_toast("Línea logcat copiada.", pal().win_green, 2200);
                                }
                            });
                        });
                    });
            });
    }

    // ==================== 4.5 CENTRO DE OPTIMIZACIÓN STUDIO ====================
    fn render_modern_optimize_subtab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        stats: &PhoneStats,
    ) {
        ScrollArea::vertical()
            .id_salt("modern_optimize_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // 1. Banner Hero: Perfiles Inteligentes en 1 Clic
                studio_card_accent(pal().win_green).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        studio_section_title(
                            ui,
                            "🚀 Centro Maestro de Rendimiento y Energía",
                            "Perfiles seguros sin Root: procesos, animaciones, tasa de refresco, ART/DEX y red",
                            pal().win_green,
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    !self.busy_action && stats.connected,
                                    studio_btn("🚀 Optimización Turbo 1-Clic", pal().win_green)
                                        .min_size(Vec2::new(190.0, 32.0)),
                                )
                                .clicked()
                            {
                                self.action_quick_optimize(ctx);
                            }
                        });
                    });

                    ui.add_space(10.0);
                    ui.columns(3, |cols| {
                        for (idx, title, desc, prof, col) in [
                            (
                                0usize,
                                "🎮 Modo Gaming Pro",
                                "Cierra procesos pesados, animaciones 0x y fija el máximo de Hz",
                                "gaming",
                                pal().rust_orange,
                            ),
                            (
                                1usize,
                                "✨ Fluido Diario",
                                "Transiciones ágiles a 0.5x y tasa de refresco adaptativa equilibrada",
                                "balanced",
                                pal().win_blue,
                            ),
                            (
                                2usize,
                                "🔋 Ahorro Extremo",
                                "Activa ahorro Android, fija 60 Hz y limita drenaje en segundo plano",
                                "saver",
                                pal().win_teal,
                            ),
                        ] {
                            studio_subcard().show(&mut cols[idx], |ui| {
                                ui.set_width(ui.available_width());
                                ui.add(
                                    egui::Label::new(RichText::new(title).size(12.5).strong().color(pal().text))
                                        .wrap(),
                                );
                                ui.add(
                                    egui::Label::new(RichText::new(desc).size(10.6).color(pal().muted))
                                        .wrap(),
                                );
                                ui.add_space(6.0);
                                if ui
                                    .add_enabled(
                                        !self.busy_action && stats.connected,
                                        studio_btn("Aplicar perfil", col)
                                            .min_size(Vec2::new(ui.available_width(), 27.0)),
                                    )
                                    .clicked()
                                {
                                    self.action_apply_perf_profile(ctx, prof);
                                }
                            });
                        }
                    });
                });

                ui.add_space(10.0);

                // 2. Grid Bento de 2 columnas con todos los subsistemas de optimización
                ui.columns(2, |cols| {
                    // COLUMNA IZQUIERDA
                    // A. Tasa de Refresco (Hz), Escala FPS y Animaciones
                    studio_card_accent(pal().win_blue).show(&mut cols[0], |ui| {
                        ui.set_width(ui.available_width());
                        studio_section_title(
                            ui,
                            "🖥 Pantalla: Tasa de Refresco (Hz) & Escala FPS",
                            "Ajusta fluidez del panel y carga de renderizado GPU sin perder nitidez",
                            pal().win_blue,
                        );
                        ui.add_space(8.0);

                        let max_hz = self.device_specs.max_refresh_hz;
                        let sup = self.device_specs.supported_refresh_hz.clone();
                        ui.label(RichText::new("Tasa de refresco (Hz):").size(11.0).strong().color(pal().muted));
                        ui.horizontal_wrapped(|ui| {
                            for (hz_val, mode, lbl) in [
                                (60, "60", "60 Hz"),
                                (90, "90", "90 Hz"),
                                (120, "120", "120 Hz"),
                                (144, "144", "144 Hz"),
                            ] {
                                let ok_hz = stats.connected
                                    && (sup.contains(&hz_val)
                                        || (sup.is_empty() && max_hz.map_or(hz_val == 60, |m| hz_val <= m)));
                                if ui
                                    .add_enabled(
                                        !self.busy_action && ok_hz,
                                        studio_btn(lbl, pal().neutral_btn_bg),
                                    )
                                    .clicked()
                                {
                                    let m = mode.to_string();
                                    self.spawn_action(
                                        ctx.clone(),
                                        &format!("Configurando {lbl}..."),
                                        move |e| e.set_display_refresh_rate(&m),
                                    );
                                }
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action && stats.connected,
                                    studio_btn("🔄 Hz Auto", pal().win_teal),
                                )
                                .clicked()
                            {
                                self.spawn_action(
                                    ctx.clone(),
                                    "Restaurando refresco automático...",
                                    |e| e.set_display_refresh_rate("auto"),
                                );
                            }
                        });

                        ui.add_space(8.0);
                        ui.label(RichText::new("Escala de resolución Gaming (+FPS):").size(11.0).strong().color(pal().muted));
                        ui.horizontal_wrapped(|ui| {
                            for (pct, lbl, col) in [
                                (55u32, "🔥 55% Extremo", pal().rust_orange),
                                (75u32, "🎯 75% Gaming", pal().win_blue),
                                (85u32, "⚖ 85% Equilibrio", pal().neutral_btn_bg),
                            ] {
                                if ui
                                    .add_enabled(!self.busy_action && stats.connected, studio_btn(lbl, col))
                                    .clicked()
                                {
                                    self.spawn_action(
                                        ctx.clone(),
                                        &format!("Aplicando escala al {pct}%..."),
                                        move |e| e.set_display_resolution_scale(pct),
                                    );
                                }
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action && stats.connected,
                                    studio_btn("🔄 100% Nativa", pal().win_teal),
                                )
                                .clicked()
                            {
                                self.spawn_action(
                                    ctx.clone(),
                                    "Restaurando resolución original...",
                                    |e| e.reset_display_defaults(),
                                );
                            }
                        });

                        ui.add_space(8.0);
                        ui.label(RichText::new("Velocidad de animaciones del sistema:").size(11.0).strong().color(pal().muted));
                        ui.horizontal_wrapped(|ui| {
                            for (sc, lbl) in [
                                ("0.0", "⚡ 0x Instantáneo"),
                                ("0.5", "✨ 0.5x Rápido"),
                                ("1.0", "🔄 1.0x Estándar"),
                            ] {
                                if ui
                                    .add_enabled(
                                        !self.busy_action && stats.connected,
                                        studio_btn(lbl, pal().neutral_btn_bg),
                                    )
                                    .clicked()
                                {
                                    self.action_set_animation_scale(ctx, sc);
                                }
                            }
                        });
                    });

                    cols[0].add_space(8.0);

                    // B. Sueño Profundo (Doze) + DNS Privado Baja Latencia
                    studio_card_accent(pal().win_teal).show(&mut cols[0], |ui| {
                        ui.set_width(ui.available_width());
                        studio_section_title(
                            ui,
                            "🌙 Modo Doze & DNS Privado Gaming",
                            "Ahorra batería con pantalla apagada y mejora tiempos de respuesta DNS",
                            pal().win_teal,
                        );
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn("🌙 Forzar Doze Ahora", pal().win_purple),
                                )
                                .clicked()
                            {
                                self.action_set_doze_mode(ctx, true);
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn("☀ Despertar de Doze", pal().neutral_btn_bg),
                                )
                                .clicked()
                            {
                                self.action_set_doze_mode(ctx, false);
                            }
                        });
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            for (lbl, prov, col) in [
                                ("⚡ Cloudflare 1.1.1.1", "cloudflare", pal().win_blue),
                                ("🌐 Google DNS", "google", pal().neutral_btn_bg),
                                ("🛡 AdGuard (Sin Ads)", "adguard", pal().win_purple),
                                ("🔄 DNS Automático", "auto", pal().win_teal),
                            ] {
                                if ui.add_enabled(!self.busy_action, studio_btn(lbl, col)).clicked()
                                {
                                    self.action_set_private_dns(ctx, prov);
                                }
                            }
                        });
                    });

                    cols[0].add_space(8.0);

                    // C. Analizador de Espacio por Carpetas (/sdcard)
                    studio_card().show(&mut cols[0], |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            studio_section_title(
                                ui,
                                "📊 Mapa de Uso por Carpetas (/sdcard)",
                                "Escaneo de solo lectura para localizar gigabytes ocupados",
                                pal().win_amber,
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let lbl = if self.folders_busy { "⏳..." } else { "🔍 Analizar" };
                                if ui
                                    .add_enabled(
                                        !self.folders_busy && stats.connected,
                                        studio_btn(lbl, pal().win_amber),
                                    )
                                    .clicked()
                                {
                                    self.trigger_folder_analysis(ctx.clone());
                                }
                            });
                        });
                        ui.add_space(6.0);
                        if self.folders.is_empty() {
                            ui.label(RichText::new(&self.folders_msg).size(11.0).color(pal().muted));
                        } else {
                            let max_kb = self
                                .folders
                                .iter()
                                .map(|f| f.size_kb)
                                .max()
                                .unwrap_or(1)
                                .max(1) as f32;
                            for f in self.folders.iter().take(7) {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&f.label).size(11.3).strong().color(pal().text),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(&f.size_display)
                                                .size(11.0)
                                                .strong()
                                                .color(pal().win_amber),
                                        );
                                    });
                                });
                                paint_smooth_bar(
                                    ui,
                                    5.0,
                                    (f.size_kb as f32 / max_kb) * 100.0,
                                    pal().win_amber,
                                );
                                ui.add_space(3.0);
                            }
                        }
                    });

                    // COLUMNA DERECHA
                    // D. Compilador ART/DEX + Limpieza Profunda
                    studio_card_accent(pal().win_purple).show(&mut cols[1], |ui| {
                        ui.set_width(ui.available_width());
                        studio_section_title(
                            ui,
                            "⚙ Motor ART/DEX & Limpieza Profunda Segura",
                            "Pre-compila código nativo de tus juegos y purga cachés regenerables",
                            pal().win_purple,
                        );
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn("⚙ Compilar Todo ART/DEX", pal().win_purple),
                                )
                            .clicked()
                        {
                            self.action_optimize_apps_dex(ctx);
                        }
                        if ui
                            .add_enabled(
                                !self.busy_action,
                                studio_btn("🧹 Limpieza Profunda", pal().win_teal),
                            )
                            .clicked()
                        {
                            self.action_deep_clean_caches(ctx);
                        }
                        if ui
                            .add_enabled(
                                !self.busy_action,
                                studio_btn("⚡ Liberar RAM", pal().win_blue),
                            )
                            .clicked()
                        {
                            self.action_free_ram(ctx);
                        }
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let iw = (ui.available_width() - 122.0).max(110.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.dex_target_pkg)
                                    .desired_width(iw)
                                    .hint_text("com.juego.paquete (o elige abajo)..."),
                            );
                            if ui
                                .add_enabled(
                                    !self.busy_action && !self.dex_target_pkg.trim().is_empty(),
                                    studio_btn("🚀 Turbo App", pal().win_blue),
                                )
                                .clicked()
                            {
                                let pkg = self.dex_target_pkg.clone();
                                self.spawn_action(
                                    ctx.clone(),
                                    &format!("🚀 Compilando '{pkg}' (speed-profile)..."),
                                    move |e| e.compile_package_speed(&pkg),
                                );
                            }
                        });
                    });

                    cols[1].add_space(8.0);

                    // E. Gestor de Apps en Segundo Plano (Standby Buckets / Hibernación)
                    studio_card().show(&mut cols[1], |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            studio_section_title(
                                ui,
                                "🧊 Control de Apps en 2.º Plano (Standby)",
                                "Hiberna apps vampiro o reactiva notificaciones al instante",
                                pal().win_blue,
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let lbl = if self.standby_busy { "⏳..." } else { "↻ Leer" };
                                if ui
                                    .add_enabled(!self.standby_busy, studio_btn(lbl, pal().neutral_btn_bg))
                                    .clicked()
                                {
                                    self.load_standby_apps(ctx.clone());
                                }
                            });
                        });
                        ui.add_space(6.0);

                        ui.horizontal_wrapped(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.standby_filter)
                                    .desired_width(185.0)
                                    .hint_text("🔍 Filtrar paquete..."),
                            );
                            let sel_pkgs: Vec<String> = self.standby_checked.iter().cloned().collect();
                            if ui
                                .add_enabled(
                                    !self.busy_action && !sel_pkgs.is_empty(),
                                    studio_btn(
                                        &format!("🧊 Restringir ({})", sel_pkgs.len()),
                                        pal().win_purple,
                                    ),
                                )
                                .clicked()
                            {
                                let targets = sel_pkgs.clone();
                                let ctx2 = ctx.clone();
                                let tx2 = self.tx.clone();
                                self.spawn_action(
                                    ctx.clone(),
                                    "🧊 Restringiendo apps seleccionadas...",
                                    move |e| {
                                        let res = e.set_apps_standby_mode(&targets, true);
                                        let (ok, list, msg) = e.list_user_standby_apps();
                                        let _ = tx2.send(UiEvent::StandbyAppsLoaded(ok, list, msg));
                                        ctx2.request_repaint();
                                        res
                                    },
                                );
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action && !sel_pkgs.is_empty(),
                                    studio_btn("🔓 Activar", pal().win_teal),
                                )
                                .clicked()
                            {
                                let targets = sel_pkgs;
                                let ctx2 = ctx.clone();
                                let tx2 = self.tx.clone();
                                self.spawn_action(
                                    ctx.clone(),
                                    "🔓 Restaurando actividad normal...",
                                    move |e| {
                                        let res = e.set_apps_standby_mode(&targets, false);
                                        let (ok, list, msg) = e.list_user_standby_apps();
                                        let _ = tx2.send(UiEvent::StandbyAppsLoaded(ok, list, msg));
                                        ctx2.request_repaint();
                                        res
                                    },
                                );
                            }
                        });

                        ui.add_space(6.0);
                        let sq = self.standby_filter.trim().to_ascii_lowercase();
                        let s_filtered: Vec<StandbyAppItem> = self
                            .standby_apps
                            .iter()
                            .filter(|a| sq.is_empty() || a.package.to_ascii_lowercase().contains(&sq))
                            .cloned()
                            .collect();

                        ScrollArea::vertical()
                            .id_salt("modern_standby_list")
                            .max_height(250.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                for app in s_filtered {
                                    studio_subcard().show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            let mut ck = self.standby_checked.contains(&app.package);
                                            if ui.checkbox(&mut ck, "").changed() {
                                                if ck {
                                                    self.standby_checked.insert(app.package.clone());
                                                } else {
                                                    self.standby_checked.remove(&app.package);
                                                }
                                            }
                                            let resp = ui.add(
                                                egui::Label::new(
                                                    RichText::new(&app.package)
                                                        .size(11.2)
                                                        .monospace()
                                                        .color(pal().text),
                                                )
                                                .truncate()
                                                .sense(Sense::click()),
                                            );
                                            if resp
                                                .on_hover_text("Clic para usar en Turbo App ART/DEX")
                                                .clicked()
                                            {
                                                self.dex_target_pkg = app.package.clone();
                                            }
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    studio_chip(
                                                        ui,
                                                        &app.bucket_label,
                                                        if app.is_restricted {
                                                            pal().win_purple
                                                        } else {
                                                            pal().win_green
                                                        },
                                                    );
                                                },
                                            );
                                        });
                                    });
                                    ui.add_space(3.0);
                                }
                            });
                    });
                });
            });
    }
}
