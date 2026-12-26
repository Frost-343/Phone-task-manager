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
                        tr("⇄ Transfer (Wi-Fi)", "⇄ Transferir (Wi-Fi)"),
                        pal().win_green,
                    ),
                    (
                        ToolsSubTab::Screen,
                        tr("🖥 Screen & Bridge", "🖥 Pantalla & Puente"),
                        pal().win_teal,
                    ),
                    (
                        ToolsSubTab::Files,
                        tr("📁 Files & APK", "📁 Archivos & APK"),
                        pal().win_blue,
                    ),
                    (
                        ToolsSubTab::Apps,
                        tr("📦 Apps", "📦 Aplicaciones"),
                        pal().win_purple,
                    ),
                    (
                        ToolsSubTab::Logcat,
                        crash_lbl.as_str(),
                        if self.logcat_crash_count > 0 {
                            pal().win_red
                        } else {
                            pal().win_amber
                        },
                    ),
                    (
                        ToolsSubTab::Optimize,
                        tr("🚀 Optimization", "🚀 Optimización"),
                        pal().win_green,
                    ),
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
                            studio_btn(tr("🌐 URL to Phone", "🌐 URL a Móvil"), pal().win_purple)
                                .min_size(Vec2::new(0.0, 24.0)),
                        )
                        .on_hover_text(tr(
                            "Open the link copied on Windows on your phone",
                            "Abre en el móvil el enlace copiado en Windows",
                        ))
                        .clicked()
                    {
                        self.trigger_open_url_from_clipboard_or_input(ctx.clone(), true);
                    }
                    if ui
                        .add_enabled(
                            !self.busy_action,
                            studio_btn(tr("📥 Phone➔PC", "📥 Móvil➔PC"), pal().neutral_btn_bg)
                                .min_size(Vec2::new(0.0, 24.0)),
                        )
                        .on_hover_text(tr(
                            "Pull clipboard text from phone to Windows",
                            "Traer texto del portapapeles del teléfono a Windows",
                        ))
                        .clicked()
                    {
                        self.trigger_phone_clipboard_to_pc(ctx.clone());
                    }
                    if ui
                        .add_enabled(
                            !self.busy_action,
                            studio_btn(tr("📤 PC➔Phone", "📤 PC➔Móvil"), pal().win_blue)
                                .min_size(Vec2::new(0.0, 24.0)),
                        )
                        .on_hover_text(tr(
                            "Send Windows clipboard to phone (Unicode / emojis)",
                            "Enviar portapapeles de Windows al teléfono (Unicode / emojis)",
                        ))
                        .clicked()
                    {
                        self.trigger_pc_clipboard_to_phone(ctx.clone(), false);
                    }
                    if ui
                        .add(studio_btn("📂", pal().neutral_btn_bg).min_size(Vec2::new(0.0, 24.0)))
                        .on_hover_text(tr(
                            "Open local screenshots folder",
                            "Abrir carpeta local de capturas",
                        ))
                        .clicked()
                    {
                        let folder = dirs_captures();
                        let _ = std::fs::create_dir_all(&folder);
                        let _ = open_in_explorer(&folder.to_string_lossy());
                    }
                    if ui
                        .add_enabled(
                            !self.busy_action && stats.connected,
                            studio_btn(tr("📸 Screenshot", "📸 Captura"), pal().win_teal)
                                .min_size(Vec2::new(0.0, 24.0)),
                        )
                        .on_hover_text(tr(
                            "Save PNG screenshot from phone to Pictures\\MonitorTelefono",
                            "Guardar captura PNG del móvil en Pictures\\MonitorTelefono",
                        ))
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

                    // Tarjeta 1: Scrcpy 5.2 Studio (GPU, Flex Desktop, Camera, Audio)
                    studio_card_accent(pal().win_teal).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let active_sessions = self.engine.active_scrcpy_count();
                        let mut changed = false;

                        ui.horizontal(|ui| {
                            studio_section_title(
                                ui,
                                tr(
                                    "📱 Scrcpy 5.2 · GPU Accelerated",
                                    "📱 Scrcpy 5.2 · Acelerado por GPU",
                                ),
                                tr(
                                    "Hardware decoding, Flex Desktop, camera, audio & MP4 recording",
                                    "Decodificación por GPU, Escritorio Flex, cámara, audio y grabación MP4",
                                ),
                                pal().win_teal,
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if active_sessions > 0 {
                                    if ui
                                        .add(
                                            studio_btn("⏹", pal().danger_btn)
                                                .min_size(Vec2::new(26.0, 22.0)),
                                        )
                                        .on_hover_text(tr(
                                            "Stop all active Scrcpy sessions",
                                            "Detener todas las sesiones activas de Scrcpy",
                                        ))
                                        .clicked()
                                    {
                                        self.action_stop_scrcpy();
                                    }
                                    studio_chip(
                                        ui,
                                        &format!("● {active_sessions}"),
                                        pal().win_green,
                                    );
                                } else {
                                    let badge = if self.scrcpy_cfg.hwdec == ScrcpyHwDec::Disabled {
                                        "v5.2 · CPU"
                                    } else {
                                        "v5.2 · GPU"
                                    };
                                    studio_chip(ui, badge, pal().win_teal);
                                }
                            });
                        });
                        ui.add_space(8.0);

                        // Selector de modo principal
                        ui.horizontal_wrapped(|ui| {
                            for (mode, lbl) in [
                                (ScrcpyMode::Mirror, tr("📱 Mirror", "📱 Espejo")),
                                (
                                    ScrcpyMode::VirtualDisplay,
                                    tr("🖥 Flex Desktop", "🖥 Escritorio Flex"),
                                ),
                                (ScrcpyMode::Camera, tr("📷 Camera", "📷 Cámara")),
                                (
                                    ScrcpyMode::AudioOnly,
                                    tr("🎧 Audio Only", "🎧 Solo Audio"),
                                ),
                            ] {
                                if ui
                                    .add(studio_pill_toggle(
                                        lbl,
                                        self.scrcpy_cfg.mode == mode,
                                        pal().win_teal,
                                    ))
                                    .clicked()
                                    && self.scrcpy_cfg.mode != mode
                                {
                                    self.scrcpy_cfg.mode = mode;
                                    changed = true;
                                }
                            }
                        });

                        // Perfiles de rendimiento adaptativos (ocultos en Solo Audio)
                        if self.scrcpy_cfg.mode != ScrcpyMode::AudioOnly {
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                for (preset, lbl, tip) in [
                                    (
                                        ScrcpyPreset::Auto,
                                        tr("⚡ Auto", "⚡ Auto"),
                                        tr(
                                            "Adapts automatically: USB 1080p 60 FPS (10 Mbps) or Wi-Fi 1280p 60 FPS (4 Mbps + tuned audio/no-hover)",
                                            "Se adapta automáticamente: USB 1080p 60 FPS (10 Mbps) o Wi-Fi 1280p 60 FPS (4 Mbps + audio optimizado sin hover)",
                                        ),
                                    ),
                                    (
                                        ScrcpyPreset::Ultra120,
                                        tr("🎮 120 FPS", "🎮 120 FPS"),
                                        tr(
                                            "Native resolution · up to 120 FPS · 16 Mbps (ideal for USB gaming)",
                                            "Resolución nativa · hasta 120 FPS · 16 Mbps (ideal gaming por USB)",
                                        ),
                                    ),
                                    (
                                        ScrcpyPreset::High60,
                                        tr("🔥 60 FPS", "🔥 60 FPS"),
                                        tr(
                                            "1920px max · 60 FPS · 8 Mbps",
                                            "Máx. 1920px · 60 FPS · 8 Mbps",
                                        ),
                                    ),
                                    (
                                        ScrcpyPreset::Wifi,
                                        tr("📶 Wi-Fi", "📶 Wi-Fi"),
                                        tr(
                                            "1280px max · 60 FPS · 4 Mbps · no mouse hover · 96K/60ms audio",
                                            "Máx. 1280px · 60 FPS · 4 Mbps · sin hover de ratón · audio 96K/60ms",
                                        ),
                                    ),
                                    (
                                        ScrcpyPreset::Eco,
                                        tr("🌱 Eco", "🌱 Eco"),
                                        tr(
                                            "800px max · 30 FPS · 2 Mbps · minimal battery & bandwidth (64K audio)",
                                            "Máx. 800px · 30 FPS · 2 Mbps · mínimo consumo y ancho de banda (audio 64K)",
                                        ),
                                    ),
                                ] {
                                    if ui
                                        .add(studio_pill_toggle(
                                            lbl,
                                            self.scrcpy_cfg.preset == preset,
                                            pal().win_blue,
                                        ))
                                        .on_hover_text(tip)
                                        .clicked()
                                        && self.scrcpy_cfg.preset != preset
                                    {
                                        self.scrcpy_cfg.preset = preset;
                                        changed = true;
                                    }
                                }
                            });
                        }

                        // Sub-panel contextual según el modo
                        match self.scrcpy_cfg.mode {
                            ScrcpyMode::VirtualDisplay => {
                                ui.add_space(6.0);
                                studio_subcard().show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal_wrapped(|ui| {
                                        changed |= ui
                                            .checkbox(
                                                &mut self.scrcpy_cfg.vd_flex,
                                                tr("↔ Flex resize", "↔ Redimensionado Flex"),
                                            )
                                            .on_hover_text(tr(
                                                "Dynamically resizes the virtual display to match PC window physical pixels (v5.1)",
                                                "Ajusta la pantalla virtual dinámicamente a los píxeles físicos de la ventana (v5.1)",
                                            ))
                                            .changed();
                                        changed |= ui
                                            .checkbox(
                                                &mut self.scrcpy_cfg.vd_desktop_mode,
                                                tr("🪟 Desktop Mode (v5.2)", "🪟 Modo Escritorio (v5.2)"),
                                            )
                                            .on_hover_text(tr(
                                                "Opt-in desktop mode for floating windows & Android 17+ launchers (--vd-desktop-mode)",
                                                "Modo escritorio opcional para ventanas flotantes y launchers Android 17+ (--vd-desktop-mode)",
                                            ))
                                            .changed();
                                        changed |= ui
                                            .checkbox(
                                                &mut self.scrcpy_cfg.vd_keep_content_on_close,
                                                tr("♻ Keep apps on close", "♻ Conservar apps al cerrar"),
                                            )
                                            .on_hover_text(tr(
                                                "Moves running apps back to the phone screen instead of closing them",
                                                "Mueve las apps activas a la pantalla del móvil en lugar de cerrarlas",
                                            ))
                                            .changed();
                                    });
                                    ui.add_space(4.0);
                                    changed |= ui
                                        .add(
                                            egui::TextEdit::singleline(
                                                &mut self.scrcpy_cfg.vd_start_app,
                                            )
                                            .desired_width(ui.available_width())
                                            .hint_text(tr(
                                                "Optional start app package (e.g. org.mozilla.firefox or ?Chrome)",
                                                "Paquete de inicio opcional (ej. org.mozilla.firefox o ?Chrome)",
                                            )),
                                        )
                                        .changed();
                                });
                            }
                            ScrcpyMode::Camera => {
                                ui.add_space(6.0);
                                studio_subcard().show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal_wrapped(|ui| {
                                        for (facing, lbl) in [
                                            (
                                                ScrcpyCameraFacing::Back,
                                                tr("📷 Rear", "📷 Trasera"),
                                            ),
                                            (
                                                ScrcpyCameraFacing::Front,
                                                tr("🤳 Front", "🤳 Frontal"),
                                            ),
                                        ] {
                                            if ui
                                                .add(studio_pill_toggle(
                                                    lbl,
                                                    self.scrcpy_cfg.camera_facing == facing,
                                                    pal().win_purple,
                                                ))
                                                .clicked()
                                                && self.scrcpy_cfg.camera_facing != facing
                                            {
                                                self.scrcpy_cfg.camera_facing = facing;
                                                changed = true;
                                            }
                                        }
                                        if self.scrcpy_cfg.camera_facing
                                            == ScrcpyCameraFacing::Back
                                        {
                                            changed |= ui
                                                .checkbox(
                                                    &mut self.scrcpy_cfg.camera_torch,
                                                    tr("🔦 Torch", "🔦 Linterna"),
                                                )
                                                .changed();
                                        }
                                    });
                                    ui.add_space(4.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(tr("Zoom:", "Zoom:"))
                                                .size(11.0)
                                                .color(pal().muted),
                                        );
                                        for (z, lbl) in [
                                            (1.0_f32, "1.0×"),
                                            (1.5_f32, "1.5×"),
                                            (2.0_f32, "2.0×"),
                                            (3.0_f32, "3.0×"),
                                        ] {
                                            let active =
                                                (self.scrcpy_cfg.camera_zoom - z).abs() < 0.1;
                                            if ui
                                                .add(studio_pill_toggle(
                                                    lbl,
                                                    active,
                                                    pal().win_amber,
                                                ))
                                                .clicked()
                                                && !active
                                            {
                                                self.scrcpy_cfg.camera_zoom = z;
                                                changed = true;
                                            }
                                        }
                                    });
                                    ui.label(
                                        RichText::new(tr(
                                            "Shortcuts: Alt+↑/↓ zoom · Alt+T torch",
                                            "Atajos: Alt+↑/↓ zoom · Alt+T linterna",
                                        ))
                                        .size(10.5)
                                        .color(pal().muted),
                                    );
                                });
                            }
                            ScrcpyMode::Mirror | ScrcpyMode::AudioOnly => {}
                        }

                        // Opciones principales
                        if self.scrcpy_cfg.mode != ScrcpyMode::AudioOnly {
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                if matches!(
                                    self.scrcpy_cfg.mode,
                                    ScrcpyMode::Mirror | ScrcpyMode::VirtualDisplay
                                ) {
                                    changed |= ui
                                        .checkbox(
                                            &mut self.scrcpy_cfg.turn_screen_off,
                                            tr(
                                                "Turn off phone screen",
                                                "Apagar pantalla física",
                                            ),
                                        )
                                        .changed();
                                    changed |= ui
                                        .checkbox(
                                            &mut self.scrcpy_cfg.keep_active,
                                            tr("Keep active", "Mantener activo"),
                                        )
                                        .on_hover_text(tr(
                                            "Prevents sleep over USB and Wi-Fi without altering Android global settings (--keep-active)",
                                            "Evita suspensión por USB y Wi-Fi sin modificar ajustes globales de Android (--keep-active)",
                                        ))
                                        .changed();
                                }
                                changed |= ui
                                    .checkbox(
                                        &mut self.scrcpy_cfg.always_on_top,
                                        tr("Always on top", "Siempre encima"),
                                    )
                                    .changed();
                                if matches!(
                                    self.scrcpy_cfg.mode,
                                    ScrcpyMode::Mirror | ScrcpyMode::VirtualDisplay
                                ) {
                                    let flex_locks_control = self.scrcpy_cfg.mode
                                        == ScrcpyMode::VirtualDisplay
                                        && self.scrcpy_cfg.vd_flex;
                                    changed |= ui
                                        .add_enabled(
                                            !flex_locks_control,
                                            egui::Checkbox::new(
                                                &mut self.scrcpy_cfg.view_only,
                                                tr("View only", "Solo lectura"),
                                            ),
                                        )
                                        .on_hover_text(if flex_locks_control {
                                            tr(
                                                "Flex Display requires control enabled to resize dynamically",
                                                "Escritorio Flex requiere control activo para redimensionar dinámicamente",
                                            )
                                        } else {
                                            tr(
                                                "Mirror without injecting touch/keyboard control",
                                                "Reflejar sin inyectar control táctil ni de teclado",
                                            )
                                        })
                                        .changed();
                                }
                            });
                        }

                        // Fila de Audio + Grabación
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(tr("Audio:", "Audio:"))
                                    .size(11.0)
                                    .color(pal().muted),
                            );
                            for (amode, lbl, tip) in [
                                (
                                    ScrcpyAudioMode::Off,
                                    tr("🔇 Off", "🔇 No"),
                                    tr("Disable audio forwarding", "Desactivar audio"),
                                ),
                                (
                                    ScrcpyAudioMode::PcOnly,
                                    tr("🔊 PC", "🔊 PC"),
                                    tr(
                                        "Forward device audio to PC only",
                                        "Enviar audio del móvil solo al PC",
                                    ),
                                ),
                                (
                                    ScrcpyAudioMode::Duplicate,
                                    tr("🔁 PC+Phone", "🔁 PC+Móvil"),
                                    tr(
                                        "Keep audio playing on phone & PC (Android 13+, v5.0 captures all usages)",
                                        "Reproducir audio en móvil y PC a la vez (Android 13+, v5.0 captura todos los usos)",
                                    ),
                                ),
                                (
                                    ScrcpyAudioMode::Mic,
                                    tr("🎙 Mic", "🎙 Mic"),
                                    tr(
                                        "Forward phone microphone to PC",
                                        "Enviar micrófono del móvil al PC",
                                    ),
                                ),
                            ] {
                                if self.scrcpy_cfg.mode == ScrcpyMode::AudioOnly
                                    && amode == ScrcpyAudioMode::Off
                                {
                                    continue;
                                }
                                if self.scrcpy_cfg.mode == ScrcpyMode::Camera
                                    && amode == ScrcpyAudioMode::Duplicate
                                {
                                    continue;
                                }
                                let effective_selected = if self.scrcpy_cfg.mode
                                    == ScrcpyMode::AudioOnly
                                    && self.scrcpy_cfg.audio_mode == ScrcpyAudioMode::Off
                                {
                                    amode == ScrcpyAudioMode::PcOnly
                                } else if self.scrcpy_cfg.mode == ScrcpyMode::Camera
                                    && self.scrcpy_cfg.audio_mode == ScrcpyAudioMode::Duplicate
                                {
                                    amode == ScrcpyAudioMode::Mic
                                } else {
                                    self.scrcpy_cfg.audio_mode == amode
                                };
                                if ui
                                    .add(studio_pill_toggle(lbl, effective_selected, pal().win_green))
                                    .on_hover_text(tip)
                                    .clicked()
                                    && self.scrcpy_cfg.audio_mode != amode
                                {
                                    self.scrcpy_cfg.audio_mode = amode;
                                    changed = true;
                                }
                            }
                            changed |= ui
                                .checkbox(
                                    &mut self.scrcpy_cfg.record_session,
                                    tr("⏺ Record", "⏺ Grabar"),
                                )
                                .on_hover_text(tr(
                                    "Save rotation-safe MP4 (or OPUS in Audio Only) to Videos\\MonitorTelefono",
                                    "Guardar MP4 seguro ante rotación (o OPUS en Solo Audio) en Videos\\MonitorTelefono",
                                ))
                                .changed();
                            if self.scrcpy_cfg.record_session
                                && ui
                                    .add(
                                        studio_btn("📂", pal().neutral_btn_bg)
                                            .min_size(Vec2::new(26.0, 22.0)),
                                    )
                                    .on_hover_text(tr(
                                        "Open local recordings folder",
                                        "Abrir carpeta local de grabaciones",
                                    ))
                                    .clicked()
                            {
                                let folder = dirs_recordings();
                                let _ = std::fs::create_dir_all(&folder);
                                let _ = open_in_explorer(&folder.to_string_lossy());
                            }
                        });

                        // Panel colapsable avanzado: GPU / Códec / Entrada UHID
                        if self.scrcpy_cfg.mode != ScrcpyMode::AudioOnly {
                            ui.add_space(4.0);
                            egui::CollapsingHeader::new(
                                RichText::new(tr(
                                    "⚙ Advanced · GPU / Codec / Input",
                                    "⚙ Avanzado · GPU / Códec / Entrada",
                                ))
                                .size(11.4)
                                .color(pal().muted),
                            )
                            .id_salt("scrcpy_v52_advanced")
                            .default_open(false)
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(tr("Decode:", "Decod.:"))
                                            .size(11.0)
                                            .color(pal().muted),
                                    );
                                    for (hw, lbl) in [
                                        (
                                            ScrcpyHwDec::Auto,
                                            tr("⚡ Auto (GPU)", "⚡ Auto (GPU)"),
                                        ),
                                        (ScrcpyHwDec::D3d11va, "🖥 D3D11VA"),
                                        (
                                            ScrcpyHwDec::Disabled,
                                            tr("🐢 CPU (SW)", "🐢 CPU (SW)"),
                                        ),
                                    ] {
                                        if ui
                                            .add(studio_pill_toggle(
                                                lbl,
                                                self.scrcpy_cfg.hwdec == hw,
                                                pal().win_teal,
                                            ))
                                            .clicked()
                                            && self.scrcpy_cfg.hwdec != hw
                                        {
                                            self.scrcpy_cfg.hwdec = hw;
                                            changed = true;
                                        }
                                    }
                                });
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(tr("Codec:", "Códec:"))
                                            .size(11.0)
                                            .color(pal().muted),
                                    );
                                    for (codec, lbl) in [
                                        (ScrcpyCodec::H264, "H.264"),
                                        (ScrcpyCodec::H265, "H.265"),
                                        (ScrcpyCodec::Av1, "AV1"),
                                        (ScrcpyCodec::Vp9, "VP9"),
                                    ] {
                                        if ui
                                            .add(studio_pill_toggle(
                                                lbl,
                                                self.scrcpy_cfg.codec == codec,
                                                pal().win_purple,
                                            ))
                                            .clicked()
                                            && self.scrcpy_cfg.codec != codec
                                        {
                                            self.scrcpy_cfg.codec = codec;
                                            changed = true;
                                        }
                                    }
                                });
                                if matches!(
                                    self.scrcpy_cfg.mode,
                                    ScrcpyMode::Mirror | ScrcpyMode::VirtualDisplay
                                ) {
                                    ui.add_space(4.0);
                                    ui.horizontal_wrapped(|ui| {
                                        changed |= ui
                                            .checkbox(
                                                &mut self.scrcpy_cfg.uhid_keyboard,
                                                tr("⌨ UHID Keyboard", "⌨ Teclado UHID"),
                                            )
                                            .on_hover_text(tr(
                                                "Simulates physical HID keyboard (Alt+K for layout; v5.0 fixes dropped keys & AltGr)",
                                                "Simula teclado físico HID (Alt+K para idioma; v5.0 corrige teclas perdidas y AltGr)",
                                            ))
                                            .changed();
                                        changed |= ui
                                            .checkbox(
                                                &mut self.scrcpy_cfg.uhid_gamepad,
                                                tr("🎮 UHID Gamepad", "🎮 Mando UHID"),
                                            )
                                            .on_hover_text(tr(
                                                "Forwards PC gamepads as Xbox 360 HID controllers (v5.1 fixes duplicates)",
                                                "Envía mandos del PC como controladores HID Xbox 360 (v5.1 corrige duplicados)",
                                            ))
                                            .changed();
                                    });
                                }
                            });
                        }

                        if changed {
                            save_scrcpy_config(&self.scrcpy_cfg);
                        }

                        ui.add_space(8.0);
                        let launch_lbl = match self.scrcpy_cfg.mode {
                            ScrcpyMode::Mirror => tr(
                                "🚀 Launch Scrcpy 5.2 Mirror",
                                "🚀 Lanzar Espejo Scrcpy 5.2",
                            ),
                            ScrcpyMode::VirtualDisplay => tr(
                                "🖥 Launch Flex Desktop Window",
                                "🖥 Lanzar Ventana Escritorio Flex",
                            ),
                            ScrcpyMode::Camera => tr(
                                "📷 Open Phone Camera Stream",
                                "📷 Abrir Cámara del Móvil",
                            ),
                            ScrcpyMode::AudioOnly => tr(
                                "🎧 Start Audio-Only Bridge",
                                "🎧 Iniciar Puente de Solo Audio",
                            ),
                        };
                        if ui
                            .add(
                                studio_btn(launch_lbl, pal().win_teal)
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
                            tr(
                                "🎮 Hardware Keys & Remote Keyboard",
                                "🎮 Botonera Física & Teclado Remoto",
                            ),
                            tr(
                                "Send native navigation, volume, and power key events",
                                "Envía pulsaciones nativas de navegación, volumen y encendido",
                            ),
                            pal().win_blue,
                        );
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            for (lbl, key) in [
                                (tr("◀ Back", "◀ Atrás"), 4),
                                (tr("⌂ Home", "⌂ Inicio"), 3),
                                (tr("▢ Recents", "▢ Recientes"), 187),
                                (tr("🔉 Volume -", "🔉 Vol -"), 25),
                                (tr("🔊 Volume +", "🔊 Vol +"), 24),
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
                                    .hint_text(tr(
                                        "Type quick ASCII text into focused field...",
                                        "Escribir texto rápido ASCII en el foco actual...",
                                    )),
                            );
                            if ui
                                .add(studio_btn(tr("⌨ Send", "⌨ Enviar"), pal().win_blue))
                                .clicked()
                            {
                                let txt = self.screen_text_input.clone();
                                self.screen_text_input.clear();
                                self.spawn_action(
                                    ctx.clone(),
                                    tr("Sending text...", "Enviando texto..."),
                                    move |e| e.send_text(&txt),
                                );
                            }
                        });
                    });

                    ui.add_space(8.0);

                    // Tarjeta 3: Puente Bidireccional Unicode + Lanzador de Enlaces URL
                    studio_card_accent(pal().win_purple).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        studio_section_title(
                            ui,
                            tr(
                                "📋 Unicode Clipboard Bridge & URL Launcher",
                                "📋 Puente Portapapeles Unicode & Enlaces URL",
                            ),
                            tr(
                                "Full support for accents, emojis, and direct deep-link opening",
                                "Soporte completo de tildes, ñ, emojis y apertura directa de deep-links",
                            ),
                            pal().win_purple,
                        );
                        ui.add_space(8.0);

                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn(tr("📤 PC ➔ Phone", "📤 PC ➔ Móvil"), pal().win_blue),
                                )
                                .clicked()
                            {
                                self.trigger_pc_clipboard_to_phone(ctx.clone(), false);
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn(
                                        tr("📲 Paste on Phone", "📲 Pegar en Móvil"),
                                        pal().win_teal,
                                    ),
                                )
                                .clicked()
                            {
                                self.trigger_pc_clipboard_to_phone(ctx.clone(), true);
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn(
                                        tr("📥 Phone ➔ PC", "📥 Móvil ➔ PC"),
                                        pal().neutral_btn_bg,
                                    ),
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
                                .hint_text(tr(
                                    "Type or edit Unicode text / emojis to transfer...",
                                    "Escribe o edita texto Unicode / emojis para transferir...",
                                )),
                        );
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.busy_action && !self.clipboard_sync_text.trim().is_empty(),
                                    studio_btn(
                                        tr("📤 Copy text to phone", "📤 Copiar texto al móvil"),
                                        pal().neutral_btn_bg,
                                    ),
                                )
                                .clicked()
                            {
                                let txt = self.clipboard_sync_text.clone();
                                self.spawn_action(
                                    ctx.clone(),
                                    tr(
                                        "📤 Copying text to phone...",
                                        "📤 Copiando texto al móvil...",
                                    ),
                                    move |e| e.set_phone_clipboard(&txt, false),
                                );
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action && !self.clipboard_sync_text.trim().is_empty(),
                                    studio_btn(
                                        tr("📲 Copy & paste directly", "📲 Copiar y pegar directo"),
                                        pal().win_purple,
                                    ),
                                )
                                .clicked()
                            {
                                let txt = self.clipboard_sync_text.clone();
                                self.spawn_action(
                                    ctx.clone(),
                                    tr(
                                        "📲 Pasting text on phone...",
                                        "📲 Pegando texto en el móvil...",
                                    ),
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
                                    .hint_text(tr(
                                        "https://... or YouTube / WhatsApp / Maps link",
                                        "https://... o enlace YouTube / WhatsApp / Maps",
                                    )),
                            );
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn(tr("🌐 Open URL", "🌐 Abrir URL"), pal().win_purple),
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
                        tr("🖼 Integrated Touch Canvas", "🖼 Lienzo Táctil Integrado"),
                        tr("Click = Tap · Drag = Swipe", "Clic = Toque · Arrastrar = Deslizar"),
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
                            (tr("⏸ Pause Live", "⏸ Pausar Vivo"), pal().danger_btn)
                        } else {
                            (tr("▶ Live View", "▶ Vista en Vivo"), pal().win_blue)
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
                                    RichText::new(tr(
                                        "📱 Click \"▶ Live View\" to interact with the screen right here",
                                        "📱 Pulsa «▶ Vista en Vivo» para interactuar con la pantalla aquí mismo",
                                    ))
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
                            RichText::new(tr("QUICK LOCATIONS", "UBICACIONES RÁPIDAS"))
                                .size(10.3)
                                .strong()
                                .color(pal().muted),
                        );
                        ui.add_space(5.0);
                        let norm_cur = normalize_remote_path(&self.remote_path);
                        for (lbl, path) in [
                            (tr("⬇  Downloads", "⬇  Descargas"), "/sdcard/Download"),
                            (tr("📷  Camera (DCIM)", "📷  Cámara (DCIM)"), "/sdcard/DCIM"),
                            (tr("🖼  Pictures", "🖼  Imágenes"), "/sdcard/Pictures"),
                            (tr("📄  Documents", "📄  Documentos"), "/sdcard/Documents"),
                            (tr("🎵  Music", "🎵  Música"), "/sdcard/Music"),
                            (tr("💾  Root /sdcard", "💾  Raíz /sdcard"), "/sdcard"),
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
                            RichText::new(tr("PACKAGE INSTALLER", "INSTALADOR PAQUETES"))
                                .size(10.3)
                                .strong()
                                .color(pal().muted),
                        );
                        ui.add_space(4.0);
                        if ui
                            .add_enabled(
                                !self.busy_action,
                                studio_btn(
                                    tr("📦 Install APK / Split", "📦 Instalar APK / Split"),
                                    pal().win_purple,
                                )
                                .min_size(Vec2::new(ui.available_width(), 30.0)),
                            )
                            .on_hover_text(tr(
                                "Install .apk, .xapk, .apks, .apkm or multiple splits",
                                "Instala .apk, .xapk, .apks, .apkm o múltiples splits",
                            ))
                            .clicked()
                        {
                            if let Some(apks) = rfd::FileDialog::new()
                                .add_filter(
                                    tr("Android Packages", "Paquetes Android"),
                                    &["apk", "xapk", "apks", "apkm"],
                                )
                                .pick_files()
                            {
                                let smart = self.smart_apk_install;
                                self.spawn_action(
                                    ctx.clone(),
                                    tr(
                                        "📦 Installing APK / Split package(s)...",
                                        "📦 Instalando paquete(s) APK / Split...",
                                    ),
                                    move |e| e.install_packages_batch(&apks, smart),
                                );
                            }
                        }

                        ui.add_space(6.0);
                        if ui
                            .checkbox(
                                &mut self.smart_apk_install,
                                tr("Auto-permissions (-r -d -g)", "Auto-permisos (-r -d -g)"),
                            )
                            .changed()
                        {
                            save_smart_apk_pref(self.smart_apk_install);
                        }

                        ui.add_space(8.0);
                        studio_subcard().show(ui, |ui| {
                            ui.label(
                                RichText::new(tr(
                                    "💡 You can also drag files or APKs from Windows onto any tab.",
                                    "💡 También puedes arrastrar archivos o APKs desde Windows sobre cualquier pestaña.",
                                ))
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
                                .on_hover_text(tr("Go up one folder", "Subir a carpeta superior"))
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
                                .on_hover_text(tr("Reload directory", "Recargar directorio"))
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
                                if ui.add(studio_btn(tr("Go", "Ir"), pal().win_blue)).clicked() {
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
                                    studio_btn(tr("📤 Upload files", "📤 Subir archivos"), pal().win_blue),
                                )
                                .clicked()
                            {
                                if let Some(files) = rfd::FileDialog::new().pick_files() {
                                    let dest_remote = self.remote_path.clone();
                                    self.busy_action = true;
                                    let msg = if current_lang() == AppLang::En {
                                        format!("Uploading {} file(s)...", files.len())
                                    } else {
                                        if is_en() { format!("Sending {} file(s)...", files.len()) } else { format!("Enviando {} archivo(s)...", files.len()) }
                                    };
                                    self.show_toast(msg, pal().win_amber, 0);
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
                                    studio_btn(
                                        tr("📁 Upload folder", "📁 Subir carpeta"),
                                        pal().neutral_btn_bg,
                                    ),
                                )
                                .clicked()
                            {
                                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                    let dest_remote = self.remote_path.clone();
                                    self.busy_action = true;
                                    self.show_toast(
                                        tr("Uploading folder...", "Enviando carpeta..."),
                                        pal().win_amber,
                                        0,
                                    );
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
                                format!("📥 {} ({sel_cnt})", tr("Download", "Descargar"))
                            } else {
                                tr("📥 Download", "📥 Descargar").to_string()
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
                                    let msg = if current_lang() == AppLang::En {
                                        format!("Downloading {} item(s)...", remote_list.len())
                                    } else {
                                        if is_en() { format!("Downloading {} element(s)...", remote_list.len()) } else { format!("Descargando {} elemento(s)...", remote_list.len()) }
                                    };
                                    self.show_toast(msg, pal().win_amber, 0);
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
                                && ui
                                    .add(studio_btn(
                                        tr("☐ Uncheck", "☐ Desmarcar"),
                                        pal().neutral_btn_bg,
                                    ))
                                    .clicked()
                            {
                                self.checked_remote_paths.clear();
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add_enabled(
                                        !self.busy_action
                                            && !self.new_folder_name.trim().is_empty(),
                                        studio_btn(tr("+ Create", "+ Crear"), pal().neutral_btn_bg),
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
                                        .hint_text(tr("New folder...", "Nueva carpeta...")),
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
                                for h in [
                                    "✓",
                                    tr("Name", "Nombre"),
                                    tr("Type", "Tipo"),
                                    tr("Size", "Tamaño"),
                                    tr("Modified", "Modificado"),
                                ] {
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
                        .hint_text(tr(
                            "🔍 Search app or package ID...",
                            "🔍 Buscar aplicación o id de paquete...",
                        )),
                );
                if !self.apps_filter.is_empty()
                    && ui.add(studio_btn("✕", pal().neutral_btn_bg)).clicked()
                {
                    self.apps_filter.clear();
                }

                for (code, lbl, acc) in [
                    (0u8, format!("👤 {} ({user_cnt})", tr("User", "Usuario")), pal().win_green),
                    (1u8, format!("⚙ {} ({sys_cnt})", tr("System", "Sistema")), pal().win_blue),
                    (
                        2u8,
                        format!("🚫 {} ({dis_cnt})", tr("Disabled", "Inhabilitadas")),
                        pal().win_amber,
                    ),
                    (
                        3u8,
                        format!("🌐 {} ({})", tr("All", "Todas"), self.installed_apps.len()),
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
                        tr("↻ Reload", "↻ Recargar")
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
                            studio_btn(
                                tr("📦 Install APK / XAPK / Split", "📦 Instalar APK / XAPK / Split"),
                                pal().win_purple,
                            ),
                        )
                        .clicked()
                    {
                        if let Some(paths) = rfd::FileDialog::new()
                            .add_filter(
                                tr("Android Packages", "Paquetes Android"),
                                &["apk", "xapk", "apks", "apkm"],
                            )
                            .pick_files()
                        {
                            let tx2 = self.tx.clone();
                            let ctx2 = ctx.clone();
                            let smart = self.smart_apk_install;
                            self.spawn_action(
                                ctx.clone(),
                                tr(
                                    "📦 Installing APK / Split package(s)...",
                                    "📦 Instalando paquete(s) APK / Split...",
                                ),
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
                        .on_hover_text(tr(
                            "Grants automatic permissions (-r -d -g) and auto-installs on Drag & Drop",
                            "Concede permisos automáticos (-r -d -g) y auto-instala en Drag & Drop",
                        ))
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
                    let confirm_txt = if current_lang() == AppLang::En {
                        format!("⚠ Uninstall '{pkg_confirm}' from device?")
                    } else {
                        if is_en() { format!("⚠️ Are you sure you want to uninstall '{pkg_confirm}' from the device?") } else { format!("⚠ ¿Desinstalar '{pkg_confirm}' del dispositivo?") }
                    };
                    ui.label(
                        RichText::new(confirm_txt)
                            .size(12.2)
                            .strong()
                            .color(pal().win_red),
                    );
                    if ui
                        .add_enabled(
                            !self.busy_action,
                            studio_btn(tr("🗑 Yes, uninstall", "🗑 Sí, desinstalar"), pal().danger_btn),
                        )
                        .clicked()
                    {
                        self.apps_confirm_uninstall = None;
                        let tx2 = self.tx.clone();
                        let ctx2 = ctx.clone();
                        let msg = if current_lang() == AppLang::En {
                            format!("🗑 Uninstalling {pkg_confirm}...")
                        } else {
                            if is_en() { format!("🗑 Uninstalling {pkg_confirm}...") } else { format!("🗑 Desinstalando {pkg_confirm}...") }
                        };
                        self.spawn_action(
                            ctx.clone(),
                            &msg,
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
                        .add(studio_btn(tr("Cancel", "Cancelar"), pal().neutral_btn_bg))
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
                .column(Column::exact(355.0))
                .header(24.0, |mut hdr| {
                    hdr.col(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} ({} {})",
                                tr("Application", "Aplicación"),
                                filtered.len(),
                                tr("shown", "mostradas")
                            ))
                            .size(11.0)
                            .strong()
                            .color(pal().muted),
                        );
                    });
                    hdr.col(|ui| {
                        ui.label(
                            RichText::new(tr("Status", "Estado"))
                                .size(11.0)
                                .strong()
                                .color(pal().muted),
                        );
                    });
                    hdr.col(|ui| {
                        ui.label(
                            RichText::new(tr("Quick actions", "Acciones rápidas"))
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
                                studio_chip(ui, tr("Disabled", "Inhabilitada"), pal().win_amber);
                            } else if item.protected {
                                studio_chip(ui, tr("🔒 Critical", "🔒 Crítica"), pal().muted);
                            } else if item.is_system {
                                studio_chip(ui, tr("System", "Sistema"), pal().win_blue);
                            } else {
                                studio_chip(ui, tr("User", "Usuario"), pal().win_green);
                            }
                        });

                        row.col(|ui| {
                            ui.horizontal(|ui| {
                                if ui
                                    .add_enabled(
                                        !self.busy_action && item.enabled,
                                        studio_btn(tr("▶ Open", "▶ Abrir"), pal().win_blue)
                                            .min_size(Vec2::new(0.0, 24.0)),
                                    )
                                    .clicked()
                                {
                                    let pkg = item.package.clone();
                                    let msg = if current_lang() == AppLang::En {
                                        format!("▶ Opening {pkg}...")
                                    } else {
                                        if is_en() {
                                            format!("▶️ Opening {pkg}...")
                                        } else {
                                            format!("▶ Abriendo {pkg}...")
                                        }
                                    };
                                    self.spawn_action(ctx.clone(), &msg, move |e| {
                                        e.launch_app_package(&pkg)
                                    });
                                }

                                if ui
                                    .add_enabled(
                                        !self.busy_action && item.enabled,
                                        studio_btn("🖥", pal().win_teal)
                                            .min_size(Vec2::new(0.0, 24.0)),
                                    )
                                    .on_hover_text(tr(
                                        "Open app in a resizable PC window (Scrcpy 5.2 Flex Display)",
                                        "Abrir app en ventana redimensionable en PC (Scrcpy 5.2 Flex Display)",
                                    ))
                                    .clicked()
                                {
                                    self.action_launch_scrcpy_app_window(
                                        &item.package,
                                        &item.friendly_name,
                                    );
                                }

                                if ui
                                    .add_enabled(
                                        !self.busy_action,
                                        studio_btn("💾 Backup", pal().win_teal)
                                            .min_size(Vec2::new(0.0, 24.0)),
                                    )
                                    .on_hover_text(tr(
                                        "Extract APK or full multi-split package (.apks) to PC",
                                        "Extraer APK o paquete completo multi-split (.apks) al PC",
                                    ))
                                    .clicked()
                                {
                                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                        let pkg = item.package.clone();
                                        let msg = if current_lang() == AppLang::En {
                                            format!("💾 Extracting APK / Splits for {pkg}...")
                                        } else {
                                            if is_en() {
                                                format!("💾 Extracting APK / Splits from {pkg}...")
                                            } else {
                                                format!("💾 Extrayendo APK / Splits de {pkg}...")
                                            }
                                        };
                                        self.spawn_action(ctx.clone(), &msg, move |e| {
                                            e.backup_apk_to_pc(&pkg, &folder)
                                        });
                                    }
                                }

                                let toggle_lbl = if item.enabled {
                                    "⏸"
                                } else {
                                    tr("▶ Enable", "▶ Hab.")
                                };
                                if ui
                                    .add_enabled(
                                        !self.busy_action && !item.protected,
                                        studio_btn(toggle_lbl, pal().neutral_btn_bg)
                                            .min_size(Vec2::new(0.0, 24.0)),
                                    )
                                    .on_hover_text(if item.enabled {
                                        tr("Disable package", "Inhabilitar paquete")
                                    } else {
                                        tr("Re-enable package", "Volver a habilitar paquete")
                                    })
                                    .clicked()
                                {
                                    let pkg = item.package.clone();
                                    let next_en = !item.enabled;
                                    let tx2 = self.tx.clone();
                                    let ctx2 = ctx.clone();
                                    let msg = if current_lang() == AppLang::En {
                                        format!("Updating status of {pkg}...")
                                    } else {
                                        if is_en() {
                                            format!("Updating {pkg} status...")
                                        } else {
                                            format!("Actualizando estado de {pkg}...")
                                        }
                                    };
                                    self.spawn_action(ctx.clone(), &msg, move |e| {
                                        let res = e.set_package_enabled(&pkg, next_en);
                                        let (ok, list, msg) = e.list_installed_apps();
                                        let _ =
                                            tx2.send(UiEvent::InstalledAppsLoaded(ok, list, msg));
                                        ctx2.request_repaint();
                                        res
                                    });
                                }

                                if ui
                                    .add_enabled(
                                        !self.busy_action && !item.protected,
                                        studio_btn("🗑", pal().danger_btn)
                                            .min_size(Vec2::new(0.0, 24.0)),
                                    )
                                    .on_hover_text(tr(
                                        "Uninstall package (user 0)",
                                        "Desinstalar paquete (user 0)",
                                    ))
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
                        .hint_text(tr(
                            "🔍 Tag, PID, package or exception...",
                            "🔍 Tag, PID, paquete o excepción...",
                        )),
                );

                for (code, lbl, acc) in [
                    (0u8, tr("All", "Todos"), pal().win_blue),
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
                    .checkbox(
                        &mut self.logcat_crashes_only,
                        tr("Crash buffer only", "Solo buffer Crash"),
                    )
                    .changed()
                {
                    self.load_logcat_snapshot(ctx.clone());
                }
                ui.checkbox(&mut self.logcat_auto_refresh, "🔄 Auto 2.5s");

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            !self.busy_action,
                            studio_btn(tr("🧹 Clear", "🧹 Vaciar"), pal().neutral_btn_bg),
                        )
                        .clicked()
                    {
                        let tx2 = self.tx.clone();
                        let ctx2 = ctx.clone();
                        let crashes_only = self.logcat_crashes_only;
                        self.spawn_action(
                            ctx.clone(),
                            tr("🧹 Clearing logcat...", "🧹 Limpiando logcat..."),
                            move |e| {
                                let res = e.clear_logcat_buffer();
                                let (ok, entries, crashes, msg) =
                                    e.fetch_logcat_snapshot(450, crashes_only);
                                let _ = tx2.send(UiEvent::LogcatLoaded(ok, entries, crashes, msg));
                                ctx2.request_repaint();
                                res
                            },
                        );
                    }
                    if ui
                        .add(studio_btn(tr("💾 Export", "💾 Exportar"), pal().win_teal))
                        .clicked()
                    {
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
                                format!(
                                    "💾 {} {}",
                                    tr("Log saved to", "Log guardado en"),
                                    path.display()
                                ),
                                pal().win_green,
                                4000,
                            );
                        }
                    }
                    if ui
                        .add_enabled(
                            !self.logcat_busy,
                            studio_btn(tr("↻ Capture", "↻ Capturar"), pal().win_blue),
                        )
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
                        for h in [
                            tr("Time / PID", "Hora / PID"),
                            tr("Lvl", "Niv"),
                            "Tag",
                            tr("Message (click to copy)", "Mensaje (clic para copiar)"),
                        ] {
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
                                    self.show_toast(
                                        tr("Logcat line copied.", "Línea logcat copiada."),
                                        pal().win_green,
                                        2200,
                                    );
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
                            tr(
                                "🚀 Master Performance & Power Center",
                                "🚀 Centro Maestro de Rendimiento y Energía",
                            ),
                            tr(
                                "Safe rootless profiles: processes, animations, refresh rate, ART/DEX & network",
                                "Perfiles seguros sin Root: procesos, animaciones, tasa de refresco, ART/DEX y red",
                            ),
                            pal().win_green,
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    !self.busy_action && stats.connected,
                                    studio_btn(
                                        tr("🚀 1-Click Turbo Optimize", "🚀 Optimización Turbo 1-Clic"),
                                        pal().win_green,
                                    )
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
                                tr("🎮 Gaming Pro Mode", "🎮 Modo Gaming Pro"),
                                tr(
                                    "Closes heavy processes, sets 0x animations and max refresh Hz",
                                    "Cierra procesos pesados, animaciones 0x y fija el máximo de Hz",
                                ),
                                "gaming",
                                pal().rust_orange,
                            ),
                            (
                                1usize,
                                tr("✨ Smooth Daily", "✨ Fluido Diario"),
                                tr(
                                    "Snappy 0.5x transitions and balanced adaptive refresh rate",
                                    "Transiciones ágiles a 0.5x y tasa de refresco adaptativa equilibrada",
                                ),
                                "balanced",
                                pal().win_blue,
                            ),
                            (
                                2usize,
                                tr("🔋 Extreme Battery Saver", "🔋 Ahorro Extremo"),
                                tr(
                                    "Enables Android battery saver, locks 60 Hz and limits background drain",
                                    "Activa ahorro Android, fija 60 Hz y limita drenaje en segundo plano",
                                ),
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
                                        studio_btn(tr("Apply profile", "Aplicar perfil"), col)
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
                            tr(
                                "🖥 Display: Refresh Rate (Hz) & FPS Scale",
                                "🖥 Pantalla: Tasa de Refresco (Hz) & Escala FPS",
                            ),
                            tr(
                                "Tune panel smoothness and GPU rendering load while keeping sharpness",
                                "Ajusta fluidez del panel y carga de renderizado GPU sin perder nitidez",
                            ),
                            pal().win_blue,
                        );
                        ui.add_space(8.0);

                        let max_hz = self.device_specs.max_refresh_hz;
                        let sup = self.device_specs.supported_refresh_hz.clone();
                        ui.label(
                            RichText::new(tr("Refresh rate (Hz):", "Tasa de refresco (Hz):"))
                                .size(11.0)
                                .strong()
                                .color(pal().muted),
                        );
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
                                    let msg = if current_lang() == AppLang::En {
                                        format!("Setting {lbl}...")
                                    } else {
                                        if is_en() { format!("Configuring {lbl}...") } else { format!("Configurando {lbl}...") }
                                    };
                                    self.spawn_action(
                                        ctx.clone(),
                                        &msg,
                                        move |e| e.set_display_refresh_rate(&m),
                                    );
                                }
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action && stats.connected,
                                    studio_btn(tr("🔄 Auto Hz", "🔄 Hz Auto"), pal().win_teal),
                                )
                                .clicked()
                            {
                                self.spawn_action(
                                    ctx.clone(),
                                    tr(
                                        "Restoring automatic refresh rate...",
                                        "Restaurando refresco automático...",
                                    ),
                                    |e| e.set_display_refresh_rate("auto"),
                                );
                            }
                        });

                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(tr(
                                "Gaming resolution scale (+FPS):",
                                "Escala de resolución Gaming (+FPS):",
                            ))
                            .size(11.0)
                            .strong()
                            .color(pal().muted),
                        );
                        ui.horizontal_wrapped(|ui| {
                            for (pct, lbl, col) in [
                                (55u32, tr("🔥 55% Extreme", "🔥 55% Extremo"), pal().rust_orange),
                                (75u32, "🎯 75% Gaming", pal().win_blue),
                                (85u32, tr("⚖ 85% Balanced", "⚖ 85% Equilibrio"), pal().neutral_btn_bg),
                            ] {
                                if ui
                                    .add_enabled(!self.busy_action && stats.connected, studio_btn(lbl, col))
                                    .clicked()
                                {
                                    let msg = if current_lang() == AppLang::En {
                                        format!("Applying {pct}% scale...")
                                    } else {
                                        if is_en() { format!("Applying scale to {pct}%...") } else { format!("Aplicando escala al {pct}%...") }
                                    };
                                    self.spawn_action(
                                        ctx.clone(),
                                        &msg,
                                        move |e| e.set_display_resolution_scale(pct),
                                    );
                                }
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action && stats.connected,
                                    studio_btn(tr("🔄 100% Native", "🔄 100% Nativa"), pal().win_teal),
                                )
                                .clicked()
                            {
                                self.spawn_action(
                                    ctx.clone(),
                                    tr(
                                        "Restoring native resolution...",
                                        "Restaurando resolución original...",
                                    ),
                                    |e| e.reset_display_defaults(),
                                );
                            }
                        });

                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(tr(
                                "System animation speed:",
                                "Velocidad de animaciones del sistema:",
                            ))
                            .size(11.0)
                            .strong()
                            .color(pal().muted),
                        );
                        ui.horizontal_wrapped(|ui| {
                            for (sc, lbl) in [
                                ("0.0", tr("⚡ 0x Instant", "⚡ 0x Instantáneo")),
                                ("0.5", tr("✨ 0.5x Fast", "✨ 0.5x Rápido")),
                                ("1.0", tr("🔄 1.0x Standard", "🔄 1.0x Estándar")),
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
                            tr(
                                "🌙 Doze Mode & Low-Latency Private DNS",
                                "🌙 Modo Doze & DNS Privado Gaming",
                            ),
                            tr(
                                "Save battery with screen off and improve DNS response times",
                                "Ahorra batería con pantalla apagada y mejora tiempos de respuesta DNS",
                            ),
                            pal().win_teal,
                        );
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn(
                                        tr("🌙 Force Doze Now", "🌙 Forzar Doze Ahora"),
                                        pal().win_purple,
                                    ),
                                )
                                .clicked()
                            {
                                self.action_set_doze_mode(ctx, true);
                            }
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn(
                                        tr("☀ Wake from Doze", "☀ Despertar de Doze"),
                                        pal().neutral_btn_bg,
                                    ),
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
                                (tr("🛡 AdGuard (Ad-Block)", "🛡 AdGuard (Sin Ads)"), "adguard", pal().win_purple),
                                (tr("🔄 Auto DNS", "🔄 DNS Automático"), "auto", pal().win_teal),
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
                                tr(
                                    "📊 Folder Usage Map (/sdcard)",
                                    "📊 Mapa de Uso por Carpetas (/sdcard)",
                                ),
                                tr(
                                    "Read-only scan to locate used gigabytes",
                                    "Escaneo de solo lectura para localizar gigabytes ocupados",
                                ),
                                pal().win_amber,
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let lbl = if self.folders_busy {
                                    "⏳..."
                                } else {
                                    tr("🔍 Analyze", "🔍 Analizar")
                                };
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
                            tr(
                                "⚙ ART/DEX Engine & Safe Deep Clean",
                                "⚙ Motor ART/DEX & Limpieza Profunda Segura",
                            ),
                            tr(
                                "Pre-compile native code for your games and purge regenerable caches",
                                "Pre-compila código nativo de tus juegos y purga cachés regenerables",
                            ),
                            pal().win_purple,
                        );
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !self.busy_action,
                                    studio_btn(
                                        tr("⚙ Compile All ART/DEX", "⚙ Compilar Todo ART/DEX"),
                                        pal().win_purple,
                                    ),
                                )
                            .clicked()
                        {
                            self.action_optimize_apps_dex(ctx);
                        }
                        if ui
                            .add_enabled(
                                !self.busy_action,
                                studio_btn(tr("🧹 Deep Clean", "🧹 Limpieza Profunda"), pal().win_teal),
                            )
                            .clicked()
                        {
                            self.action_deep_clean_caches(ctx);
                        }
                        if ui
                            .add_enabled(
                                !self.busy_action,
                                studio_btn(tr("⚡ Free RAM", "⚡ Liberar RAM"), pal().win_blue),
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
                                    .hint_text(tr(
                                        "com.game.package (or pick below)...",
                                        "com.juego.paquete (o elige abajo)...",
                                    )),
                            );
                            if ui
                                .add_enabled(
                                    !self.busy_action && !self.dex_target_pkg.trim().is_empty(),
                                    studio_btn("🚀 Turbo App", pal().win_blue),
                                )
                                .clicked()
                            {
                                let pkg = self.dex_target_pkg.clone();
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
                        });
                    });

                    cols[1].add_space(8.0);

                    // E. Gestor de Apps en Segundo Plano (Standby Buckets / Hibernación)
                    studio_card().show(&mut cols[1], |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            studio_section_title(
                                ui,
                                tr(
                                    "🧊 Background Apps Control (Standby)",
                                    "🧊 Control de Apps en 2.º Plano (Standby)",
                                ),
                                tr(
                                    "Hibernate draining apps or restore notifications instantly",
                                    "Hiberna apps vampiro o reactiva notificaciones al instante",
                                ),
                                pal().win_blue,
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let lbl = if self.standby_busy {
                                    "⏳..."
                                } else {
                                    tr("↻ Read", "↻ Leer")
                                };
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
                                    .hint_text(tr("🔍 Filter package...", "🔍 Filtrar paquete...")),
                            );
                            let sel_pkgs: Vec<String> = self.standby_checked.iter().cloned().collect();
                            if ui
                                .add_enabled(
                                    !self.busy_action && !sel_pkgs.is_empty(),
                                    studio_btn(
                                        &format!("🧊 {} ({})", tr("Restrict", "Restringir"), sel_pkgs.len()),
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
                                    tr(
                                        "🧊 Restricting selected apps...",
                                        "🧊 Restringiendo apps seleccionadas...",
                                    ),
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
                                    studio_btn(tr("🔓 Enable", "🔓 Activar"), pal().win_teal),
                                )
                                .clicked()
                            {
                                let targets = sel_pkgs;
                                let ctx2 = ctx.clone();
                                let tx2 = self.tx.clone();
                                self.spawn_action(
                                    ctx.clone(),
                                    tr(
                                        "🔓 Restoring normal activity...",
                                        "🔓 Restaurando actividad normal...",
                                    ),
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
                                                .on_hover_text(tr(
                                                    "Click to use in Turbo App ART/DEX",
                                                    "Clic para usar en Turbo App ART/DEX",
                                                ))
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
