use super::*;

#[allow(dead_code)]
impl MonitorApp {
    /// Libera memoria RAM cerrando procesos en segundo plano de forma segura.
    pub(super) fn action_free_ram(&mut self, ctx: &egui::Context) {
        self.spawn_action(
            ctx.clone(),
            tr("⚡ Freeing up RAM...", "⚡ Liberando memoria RAM..."),
            |e| e.free_ram(),
        );
    }

    /// Limpia cachés temporales de forma segura sin eliminar archivos personales.
    pub(super) fn action_free_storage_safe(&mut self, ctx: &egui::Context) {
        self.spawn_action(
            ctx.clone(),
            tr(
                "🧹 Clearing temporary caches...",
                "🧹 Liberando espacio en caché...",
            ),
            |e| e.free_storage_safe(),
        );
    }

    /// Optimización rápida integral (RAM + caché + ajustes seguros).
    pub(super) fn action_quick_optimize(&mut self, ctx: &egui::Context) {
        self.spawn_action(
            ctx.clone(),
            tr(
                "🚀 Running quick optimization...",
                "🚀 Ejecutando optimización rápida...",
            ),
            |e| e.quick_optimize(),
        );
    }

    /// Limpieza profunda segura de cachés.
    pub(super) fn action_deep_clean_caches(&mut self, ctx: &egui::Context) {
        self.spawn_action(
            ctx.clone(),
            tr(
                "🧹 Deep cleaning caches (safe mode)...",
                "🧹 Limpieza profunda de cachés (modo seguro)...",
            ),
            |e| e.deep_clean_caches_safe(),
        );
    }

    /// Optimización ART/DEX de aplicaciones instaladas.
    pub(super) fn action_optimize_apps_dex(&mut self, ctx: &egui::Context) {
        self.spawn_action(
            ctx.clone(),
            tr(
                "⚙ Optimizing ART/DEX compilation for apps...",
                "⚙ Optimizando compilación ART/DEX de apps...",
            ),
            |e| e.optimize_apps_dex(),
        );
    }

    /// Aplica perfil de rendimiento (`gaming`, `balanced`, `saver`).
    pub(super) fn action_apply_perf_profile(&mut self, ctx: &egui::Context, profile: &str) {
        let p = profile.to_string();
        let msg = if current_lang() == AppLang::En {
            format!("Applying '{p}' profile...")
        } else {
            if is_en() {
                format!("Applying profile '{p}'...")
            } else {
                format!("Aplicando perfil '{p}'...")
            }
        };
        self.spawn_action(ctx.clone(), &msg, move |e| e.apply_performance_profile(&p));
    }

    /// Cambia la tasa de refresco de pantalla (`auto`, `60`, `90`, `120`, etc.).
    pub(super) fn action_set_refresh_rate(&mut self, ctx: &egui::Context, mode: &str) {
        let m = mode.to_string();
        let msg = if m == "auto" {
            tr(
                "Restoring automatic refresh rate...",
                "Restaurando tasa de refresco automática...",
            )
            .to_string()
        } else if current_lang() == AppLang::En {
            format!("Setting display to {m} Hz...")
        } else {
            if is_en() {
                format!("Setting screen to {m} Hz...")
            } else {
                format!("Configurando pantalla a {m} Hz...")
            }
        };
        self.spawn_action(ctx.clone(), &msg, move |e| e.set_display_refresh_rate(&m));
    }

    /// Ajusta la escala de animaciones del sistema (`0.0`, `0.5`, `1.0`, etc.).
    pub(super) fn action_set_animation_scale(&mut self, ctx: &egui::Context, scale: &str) {
        let s = scale.to_string();
        let msg = if is_en() {
            format!("Adjusting animation scale to {s}x...")
        } else {
            format!("Ajustando escala de animaciones a {s}x...")
        };
        self.spawn_action(ctx.clone(), &msg, move |e| e.set_animation_scale(&s));
    }

    /// Activa o desactiva el modo Doze profundo.
    pub(super) fn action_set_doze_mode(&mut self, ctx: &egui::Context, force_idle: bool) {
        let msg = if force_idle {
            tr(
                "Activating deep Doze mode...",
                "Activando modo Doze profundo...",
            )
        } else {
            tr("Exiting Doze mode...", "Saliendo de modo Doze...")
        };
        self.spawn_action(ctx.clone(), msg, move |e| e.set_doze_mode(force_idle));
    }

    /// Configura el DNS privado del dispositivo (`adguard`, `cloudflare`, `google`, `off`, etc.).
    pub(super) fn action_set_private_dns(&mut self, ctx: &egui::Context, provider: &str) {
        let p = provider.to_string();
        let msg = if is_en() {
            format!("Setting private DNS ({p})...")
        } else {
            format!("Configurando DNS privado ({p})...")
        };
        self.spawn_action(ctx.clone(), &msg, move |e| e.set_private_dns(&p));
    }

    /// Detiene una aplicación no crítica de forma segura.
    pub(super) fn action_stop_app(&mut self, ctx: &egui::Context, pkg: String) {
        let msg = if is_en() {
            format!("Stopping {pkg}...")
        } else {
            format!("Deteniendo {pkg}...")
        };
        self.spawn_action(ctx.clone(), &msg, move |e| e.stop_app_safe(&pkg));
    }

    /// Activa el puerto ADB TCP/IP 5555 desde el dispositivo USB actual.
    pub(super) fn action_enable_wifi_from_usb(&mut self, ctx: &egui::Context) {
        let usb = self
            .devices
            .iter()
            .find(|d| d.state == "device" && !is_wireless_serial(&d.serial))
            .map(|d| d.serial.clone());
        if let Some(usb_ser) = usb {
            let ctx2 = ctx.clone();
            self.spawn_action(
                ctx.clone(),
                tr(
                    "Enabling ADB over Wi-Fi (5555)...",
                    "Activando ADB por Wi-Fi (5555)...",
                ),
                move |e| {
                    let res = e.enable_wifi_from_usb(&usb_ser);
                    if res.ok {
                        e.restart_stream();
                    }
                    ctx2.request_repaint();
                    res
                },
            );
        } else {
            self.show_toast(
                tr(
                    "Connect first via USB to activate ADB Wi-Fi 5555.",
                    "Conecta primero por USB para activar ADB Wi-Fi 5555.",
                ),
                pal().win_amber,
                4500,
            );
        }
    }

    /// Conecta a un dispositivo ADB inalámbrico (`ip:puerto`).
    pub(super) fn action_connect_wireless(&mut self, ctx: &egui::Context, target: String) {
        self.spawn_action(
            ctx.clone(),
            &(if is_en() {
                format!("Connecting to {target}...")
            } else {
                format!("Conectando a {target}...")
            }),
            move |e| {
                let res = e.connect_wireless(&target);
                if res.ok {
                    e.restart_stream();
                }
                res
            },
        );
    }

    /// Captura la pantalla del teléfono y guarda el PNG en `Pictures\MonitorTelefono`.
    pub(super) fn action_save_screenshot(&mut self, ctx: &egui::Context) {
        let folder = dirs_captures();
        self.spawn_action(
            ctx.clone(),
            tr("📸 Capturing screen...", "📸 Capturando pantalla..."),
            move |e| e.save_screenshot_to_pc(&folder),
        );
    }

    /// Lanza la ventana de espejo Scrcpy con las opciones activas del usuario.
    pub(super) fn action_launch_scrcpy(&mut self) {
        let res = self.engine.launch_scrcpy(
            &self.scrcpy_preset,
            self.scrcpy_turn_off,
            self.scrcpy_on_top,
            self.scrcpy_view_only,
            self.scrcpy_mute,
        );
        if !res.ok {
            self.engine.record_error("Scrcpy", &res.message);
        }
        let col = if res.ok {
            pal().win_green
        } else {
            pal().win_red
        };
        self.show_toast(res.message, col, 4500);
    }

    /// Limpia el buffer de Logcat en el dispositivo y limpia el visor local.
    pub(super) fn action_clear_logcat(&mut self, ctx: &egui::Context) {
        self.logcat_entries.clear();
        self.logcat_crash_count = 0;
        self.spawn_action(
            ctx.clone(),
            tr(
                "🧹 Clearing Logcat buffer...",
                "🧹 Limpiando buffer Logcat...",
            ),
            |e| e.clear_logcat_buffer(),
        );
    }
}
