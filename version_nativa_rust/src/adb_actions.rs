use super::*;
use crate::i18n::{is_en, tr};

impl AdbEngine {
    pub fn free_ram(&self) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "Connect a phone before freeing RAM.",
                "Conecta un teléfono antes de liberar memoria RAM.",
            ));
        };
        let before_mb = self.read_free_ram_mb(&serial);
        let (code, out) = self.run_adb(&["shell", "am kill-all"], Some(&serial), 8000);
        thread::sleep(Duration::from_millis(350));
        let after_mb = self.read_free_ram_mb(&serial);
        if code != 0 {
            return ActionResult::err(out.trim());
        }
        if let (Some(b), Some(a)) = (before_mb, after_mb) {
            if a > b {
                return ActionResult::ok(if is_en() {
                    format!(
                        "RAM optimized: +{} MB freed (Available now: {} MB).",
                        a - b,
                        a
                    )
                } else {
                    format!(
                        "RAM optimizada: +{} MB liberados (Disponible ahora: {} MB).",
                        a - b,
                        a
                    )
                });
            }
        }
        ActionResult::ok(tr(
            "Inactive processes in the background have been released correctly.",
            "Procesos inactivos en segundo plano liberados correctamente.",
        ))
    }

    pub fn free_storage_safe(&self) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "Connect a phone before freeing space.",
                "Conecta un teléfono antes de liberar espacio.",
            ));
        };
        let before_kb = self.read_free_storage_kb(&serial);
        let safe_clean_cmd = "\
pm trim-caches 999G >/dev/null 2>&1 || cmd package trim-caches 999999999999 >/dev/null 2>&1; \
for d in /sdcard/Android/data/*/cache /sdcard/Android/data/*/code_cache \
/storage/emulated/0/Android/data/*/cache /storage/emulated/0/Android/data/*/code_cache; do \
[ -d \"$d\" ] && rm -rf \"$d\"/* \"$d\"/.[!.]* 2>/dev/null; \
done; \
[ -d /data/local/tmp ] && rm -rf /data/local/tmp/* 2>/dev/null; \
logcat -c >/dev/null 2>&1; \
cmd stats clear-puller-cache >/dev/null 2>&1; \
sync; sleep 0.4";

        let (code, out) = self.run_adb(&["shell", safe_clean_cmd], Some(&serial), 20000);
        let after_kb = self.read_free_storage_kb(&serial);
        if code != 0 && after_kb.is_none() {
            return ActionResult::err(if out.trim().is_empty() {
                tr(
                    "Error clearing temporary cache.",
                    "Error al limpiar caché temporal.",
                )
            } else {
                out.trim()
            });
        }
        let freed_kb = match (before_kb, after_kb) {
            (Some(b), Some(a)) => (a - b).max(0),
            _ => 0,
        };
        let avail_now = after_kb
            .map(|k| format_kb(k as f64))
            .unwrap_or_else(|| self.get_latest().storage_avail);

        if freed_kb >= 512 {
            ActionResult::ok(if is_en() {
                format!(
                "¡Space freed: +{}! Available now: {} (only temporary caches; your photos, files, and accounts are intact).",
                format_kb(freed_kb as f64),
                avail_now
            )
            } else {
                format!(
                "¡Espacio liberado: +{}! Disponible ahora: {} (solo cachés temporales; tus fotos, archivos y cuentas están intactos).",
                format_kb(freed_kb as f64),
                avail_now
            )
            })
        } else {
            ActionResult::ok(if is_en() {
                format!(
                "Safe cleanup completed · Available: {avail_now}. The temporary caches were already cleaned (your personal files were not touched)."
            )
            } else {
                format!(
                "Limpieza segura finalizada · Disponible: {avail_now}. Las cachés temporales ya estaban limpias (tus archivos personales no fueron tocados)."
            )
            })
        }
    }

    pub fn quick_optimize(&self) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "Connect a phone before optimizing.",
                "Conecta un teléfono antes de optimizar.",
            ));
        };
        let ram_before = self.read_free_ram_mb(&serial);
        let sto_before = self.read_free_storage_kb(&serial);

        let _ = self.run_adb(&["shell", "am kill-all"], Some(&serial), 8000);
        let _ = self.free_storage_safe();
        thread::sleep(Duration::from_millis(300));

        let ram_after = self.read_free_ram_mb(&serial);
        let sto_after = self.read_free_storage_kb(&serial);

        let ram_gain = match (ram_before, ram_after) {
            (Some(b), Some(a)) if a > b => format!("+{} MB RAM", a - b),
            (_, Some(a)) => format!("{a} MB RAM libres"),
            _ => "RAM optimizada".to_string(),
        };
        let sto_gain = match (sto_before, sto_after) {
            (Some(b), Some(a)) if a > b + 256 => {
                if is_en() {
                    format!("+{} cache freed", format_kb((a - b) as f64))
                } else {
                    format!("+{} caché liberada", format_kb((a - b) as f64))
                }
            }
            (_, Some(a)) => format!("{} disponibles", format_kb(a as f64)),
            _ => tr("cache cleaned", "caché limpia").to_string(),
        };
        ActionResult::ok(if is_en() {
            format!(
            "🚀 Turbo Optimization Completed · {ram_gain} · {sto_gain} (personal files intact)."
        )
        } else {
            format!(
            "🚀 Optimización Turbo completada · {ram_gain} · {sto_gain} (archivos personales intactos)."
        )
        })
    }

    pub fn apply_performance_profile(&self, profile: &str) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "No phone is connected.",
                "No hay ningún teléfono conectado.",
            ));
        };
        let (cmd, msg) = match profile {
            "gaming" => (
                "am kill-all >/dev/null 2>&1; \
settings put global low_power 0 >/dev/null 2>&1; \
settings put global window_animation_scale 0.0; \
settings put global transition_animation_scale 0.0; \
settings put global animator_duration_scale 0.0; \
settings put system peak_refresh_rate 120.0 >/dev/null 2>&1; \
settings put system min_refresh_rate 120.0 >/dev/null 2>&1; \
pm trim-caches 999G >/dev/null 2>&1 || true",
                tr("🎮 Gaming Profile Activated: processes in the background closed, animations 0x, energy saving disabled, and maximum Hz.", "🎮 Perfil Gaming activado: procesos en 2.º plano cerrados, animaciones 0x, ahorro desactivado y Hz máximos."),
            ),
            "saver" => (
                "am kill-all >/dev/null 2>&1; \
settings put global low_power 1 >/dev/null 2>&1; \
settings put global window_animation_scale 0.5; \
settings put global transition_animation_scale 0.5; \
settings put global animator_duration_scale 0.5; \
settings put system peak_refresh_rate 60.0 >/dev/null 2>&1; \
settings put system min_refresh_rate 60.0 >/dev/null 2>&1; \
dumpsys deviceidle step >/dev/null 2>&1 || true",
                tr("🔋 Battery Saving Profile Activated: Android power saving mode enabled, 60 Hz, and background apps freed.", "🔋 Perfil Ahorro de Batería activado: modo ahorro Android encendido, 60 Hz y apps de fondo liberadas."),
            ),
            _ => (
                "settings put global low_power 0 >/dev/null 2>&1; \
settings put global window_animation_scale 0.5; \
settings put global transition_animation_scale 0.5; \
settings put global animator_duration_scale 0.5; \
settings delete system min_refresh_rate >/dev/null 2>&1; \
settings put system peak_refresh_rate 120.0 >/dev/null 2>&1 || true",
                tr("✨ Daily Fluid Profile Activated: smooth animations (0.5x), normal energy, and adaptive refresh rate.", "✨ Perfil Fluido Diario activado: animaciones suaves (0.5x), energía normal y tasa de refresco adaptativa."),
            ),
        };
        let (code, out) = self.run_adb(&["shell", cmd], Some(&serial), 12000);
        if code == 0 {
            ActionResult::ok(msg)
        } else {
            ActionResult::err(if out.trim().is_empty() {
                tr(
                    "Profile could not be applied.",
                    "No se pudo aplicar el perfil.",
                )
            } else {
                out.trim()
            })
        }
    }

    pub fn set_display_refresh_rate(&self, mode: &str) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "No phone is connected.",
                "No hay ningún teléfono conectado.",
            ));
        };
        let (cmd, label) = match mode {
            "60" => (
                "settings put system peak_refresh_rate 60.0 >/dev/null 2>&1; \
settings put system min_refresh_rate 60.0 >/dev/null 2>&1; \
settings put system user_refresh_rate 60 >/dev/null 2>&1; \
settings put system miui_refresh_rate 60 >/dev/null 2>&1; \
settings put system tran_refresh_rate 60 >/dev/null 2>&1; \
settings put system tran_refresh_mode 60 >/dev/null 2>&1; \
settings put system hw_screen_freq_mode 1 >/dev/null 2>&1; \
settings put secure oplus_customize_screen_refresh_rate 2 >/dev/null 2>&1; true",
                tr(
                    "60 Hz fixed (energy-saving multi-brand)",
                    "60 Hz fijos (ahorro energético multi-marca)",
                ),
            ),
            "90" => (
                "settings put system peak_refresh_rate 90.0 >/dev/null 2>&1; \
settings put system min_refresh_rate 90.0 >/dev/null 2>&1; \
settings put system user_refresh_rate 90 >/dev/null 2>&1; \
settings put system miui_refresh_rate 90 >/dev/null 2>&1; \
settings put system tran_refresh_rate 90 >/dev/null 2>&1; \
settings put system tran_refresh_mode 90 >/dev/null 2>&1; \
settings put system hw_screen_freq_mode 3 >/dev/null 2>&1; \
settings put secure oplus_customize_screen_refresh_rate 1 >/dev/null 2>&1; true",
                "90 Hz fluidos",
            ),
            "120" => (
                "settings put system peak_refresh_rate 120.0 >/dev/null 2>&1; \
settings put system min_refresh_rate 120.0 >/dev/null 2>&1; \
settings put system user_refresh_rate 120 >/dev/null 2>&1; \
settings put system miui_refresh_rate 120 >/dev/null 2>&1; \
settings put system tran_refresh_rate 120 >/dev/null 2>&1; \
settings put system tran_refresh_mode 120 >/dev/null 2>&1; \
settings put system hw_screen_freq_mode 2 >/dev/null 2>&1; \
settings put secure oplus_customize_screen_refresh_rate 3 >/dev/null 2>&1; true",
                "120 Hz fluidos",
            ),
            "144" => (
                "settings put system peak_refresh_rate 144.0 >/dev/null 2>&1; \
settings put system min_refresh_rate 144.0 >/dev/null 2>&1; \
settings put system user_refresh_rate 144 >/dev/null 2>&1; \
settings put system miui_refresh_rate 144 >/dev/null 2>&1; \
settings put system tran_refresh_rate 144 >/dev/null 2>&1; \
settings put system tran_refresh_mode 144 >/dev/null 2>&1; true",
                "144 Hz extremos",
            ),
            _ => (
                "settings delete system min_refresh_rate >/dev/null 2>&1; \
settings delete system peak_refresh_rate >/dev/null 2>&1; \
settings delete system user_refresh_rate >/dev/null 2>&1; \
settings delete system miui_refresh_rate >/dev/null 2>&1; \
settings put system tran_refresh_mode 0 >/dev/null 2>&1; \
settings put system hw_screen_freq_mode 0 >/dev/null 2>&1; \
settings put secure oplus_customize_screen_refresh_rate 0 >/dev/null 2>&1; true",
                tr(
                    "Automatic / Adaptive Factory",
                    "Automático / Adaptativo de fábrica",
                ),
            ),
        };
        let (code, out) = self.run_adb(&["shell", cmd], Some(&serial), 6000);
        if code == 0 {
            ActionResult::ok(format!("🖥 Tasa de refresco configurada en: {label}."))
        } else {
            ActionResult::err(out.trim())
        }
    }

    pub fn set_display_resolution_scale(&self, pct: u32) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "No phone is connected.",
                "No hay ningún teléfono conectado.",
            ));
        };
        if pct >= 100 {
            return self.reset_display_defaults();
        }
        let (_, wm_out) = self.run_adb(&["shell", "wm size; wm density"], Some(&serial), 6000);
        static PHYS_SZ: OnceLock<Regex> = OnceLock::new();
        static PHYS_DN: OnceLock<Regex> = OnceLock::new();
        let sz_re = PHYS_SZ.get_or_init(|| Regex::new(r"Physical size:\s*(\d+)x(\d+)").unwrap());
        let dn_re = PHYS_DN.get_or_init(|| Regex::new(r"Physical density:\s*(\d+)").unwrap());

        let Some(sz_cap) = sz_re.captures(&wm_out) else {
            return ActionResult::err(tr(
                "Failed to read the original physical resolution of the phone.",
                "No se pudo leer la resolución física original del teléfono.",
            ));
        };
        let w: u32 = sz_cap[1].parse().unwrap_or(0);
        let h: u32 = sz_cap[2].parse().unwrap_or(0);
        let dens: u32 = dn_re
            .captures(&wm_out)
            .and_then(|c| c[1].parse().ok())
            .unwrap_or(400);
        if w < 400 || h < 400 {
            return ActionResult::err(tr("Invalid base resolution.", "Resolución base inválida."));
        }

        let short_side = w.min(h);
        let raw_short = (short_side * pct / 100).max(540).min(short_side);
        let eff_ratio = raw_short as f64 / short_side as f64;
        let nw = (((w as f64 * eff_ratio).round() as u32) / 2) * 2;
        let nh = (((h as f64 * eff_ratio).round() as u32) / 2) * 2;
        let nd = ((dens as f64 * eff_ratio).round() as u32).max(140);

        let mode_lbl = if pct <= 60 {
            if is_en() {
                format!("🔥 Maximum Performance ({pct}%)")
            } else {
                format!("🔥 Rendimiento Máximo ({pct}%)")
            }
        } else {
            format!("🎮 Escala {pct}%")
        };

        let cmd = format!("wm size {nw}x{nh} && wm density {nd}");
        let (code, out) = self.run_adb(&["shell", &cmd], Some(&serial), 8000);
        if code == 0 {
            ActionResult::ok(if is_en() {
                format!(
                "{mode_lbl} applied ({nw}×{nh} px · {nd} dpi). Use 'Restore Factory (100%)' to go back to {w}×{h}."
            )
            } else {
                format!(
                "{mode_lbl} aplicada ({nw}×{nh} px · {nd} dpi). Usa 'Restaurar Fábrica (100%)' para volver a {w}×{h}."
            )
            })
        } else {
            ActionResult::err(if out.trim().is_empty() {
                tr("Your manufacturer blocks resolution changes via ADB (enable 'Developer USB: Security Settings' in MIUI).", "Tu fabricante bloquea cambios de resolución por ADB (activa 'Depuración USB: Ajustes de seguridad' en MIUI).")
            } else {
                out.trim()
            })
        }
    }

    pub fn reset_display_defaults(&self) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "No phone is connected.",
                "No hay ningún teléfono conectado.",
            ));
        };
        let cmd = "wm size reset; wm density reset; settings delete system min_refresh_rate >/dev/null 2>&1; settings delete system peak_refresh_rate >/dev/null 2>&1; settings delete system user_refresh_rate >/dev/null 2>&1; true";
        let (code, out) = self.run_adb(&["shell", cmd], Some(&serial), 8000);
        if code == 0 {
            ActionResult::ok(tr("🔄 Screen restored to the original factory values (Resolution, DPI, and Hz).", "🔄 Pantalla restaurada al 100% de sus valores originales de fábrica (Resolución, DPI y Hz)."))
        } else {
            ActionResult::err(out.trim())
        }
    }

    pub fn compile_package_speed(&self, package: &str) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "No phone is connected.",
                "No hay ningún teléfono conectado.",
            ));
        };
        let pkg = package.trim();
        if pkg.is_empty()
            || pkg
                .chars()
                .any(|c| !c.is_ascii_alphanumeric() && c != '.' && c != '_')
        {
            return ActionResult::err(tr(
                "Select or write a valid package name (e.g., com.dts.freefireth).",
                "Selecciona o escribe un nombre de paquete válido (ej. com.dts.freefireth).",
            ));
        }
        let cmd = format!("cmd package compile -m speed-profile -f {pkg}");
        let (code, out) = self.run_adb(&["shell", &cmd], Some(&serial), 45000);
        if code == 0 || out.to_ascii_lowercase().contains("success") {
            ActionResult::ok(if is_en() {
                format!("⚡ App/Juego '{pkg}' compiled in high-speed mode (speed-profile).")
            } else {
                format!("⚡ App/Juego '{pkg}' compilado en modo alta velocidad (speed-profile).")
            })
        } else {
            ActionResult::err(out.trim())
        }
    }

    pub fn deep_clean_caches_safe(&self) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "Connect a phone before clearing cache.",
                "Conecta un teléfono antes de limpiar cachés.",
            ));
        };
        let before_kb = self.read_free_storage_kb(&serial);
        let cmd = "\
pm trim-caches 999G >/dev/null 2>&1 || cmd package trim-caches 999999999999 >/dev/null 2>&1; \
for d in /sdcard/Android/data/*/cache /sdcard/Android/data/*/code_cache \
/storage/emulated/0/Android/data/*/cache /storage/emulated/0/Android/data/*/code_cache \
/sdcard/DCIM/.thumbnails /sdcard/Pictures/.thumbnails /sdcard/Movies/.thumbnails; do \
[ -d \"$d\" ] && rm -rf \"$d\"/* \"$d\"/.[!.]* 2>/dev/null; \
done; \
[ -d /data/local/tmp ] && rm -rf /data/local/tmp/* 2>/dev/null; \
logcat -c >/dev/null 2>&1; \
cmd stats clear-puller-cache >/dev/null 2>&1; \
sync; sleep 0.4";
        let _ = self.run_adb(&["shell", cmd], Some(&serial), 25000);
        let after_kb = self.read_free_storage_kb(&serial);
        let freed_kb = match (before_kb, after_kb) {
            (Some(b), Some(a)) => (a - b).max(0),
            _ => 0,
        };
        let avail_now = after_kb
            .map(|k| format_kb(k as f64))
            .unwrap_or_else(|| self.get_latest().storage_avail);
        if freed_kb >= 256 {
            ActionResult::ok(if is_en() {
                format!(
                "🧹 Deep Clean Completed: +{} recovered · Free: {avail_now} (cleared caches and temporary thumbnails).",
                format_kb(freed_kb as f64)
            )
            } else {
                format!(
                "🧹 Limpieza profunda completada: +{} recuperados · Libre: {avail_now} (cachés y miniaturas temporales limpias).",
                format_kb(freed_kb as f64)
            )
            })
        } else {
            ActionResult::ok(if is_en() {
                format!(
                "🧹 Deep Clean Completed · Available: {avail_now} (the system was already clean; your files are still intact)."
            )
            } else {
                format!(
                "🧹 Limpieza profunda completada · Disponible: {avail_now} (el sistema ya estaba limpio; tus archivos siguen intactos)."
            )
            })
        }
    }

    pub fn list_user_standby_apps(&self) -> (bool, Vec<StandbyAppItem>, String) {
        let Some(serial) = self.ensure_serial() else {
            return (
                false,
                Vec::new(),
                tr(
                    "No phone is connected.",
                    "No hay ningún teléfono conectado.",
                )
                .to_string(),
            );
        };
        let cmd = "echo '=== PKGS ==='; pm list packages -3 2>/dev/null; echo '=== BUCKETS ==='; am get-standby-bucket 2>/dev/null";
        let (code, out) = self.run_adb(&["shell", cmd], Some(&serial), 14000);
        if code != 0 && !out.contains("=== PKGS ===") {
            return (
                false,
                Vec::new(),
                tr(
                    "Failed to query the list of user apps.",
                    "No se pudo consultar la lista de apps de usuario.",
                )
                .to_string(),
            );
        }

        let mut bucket_map: std::collections::HashMap<String, i32> =
            std::collections::HashMap::new();
        let mut in_buckets = false;
        let mut pkgs: Vec<String> = Vec::new();

        for line in out.lines() {
            let t = line.trim();
            if t == "=== PKGS ===" {
                in_buckets = false;
                continue;
            }
            if t == "=== BUCKETS ===" {
                in_buckets = true;
                continue;
            }
            if !in_buckets {
                if let Some(p) = t.strip_prefix("package:") {
                    let clean = p.trim();
                    if !clean.is_empty() && is_stoppable_package(clean) {
                        pkgs.push(clean.to_string());
                    }
                }
            } else if let Some((p, val)) = t.split_once(':') {
                if let Ok(b_num) = val.trim().parse::<i32>() {
                    bucket_map.insert(p.trim().to_string(), b_num);
                }
            }
        }

        pkgs.sort();
        pkgs.dedup();

        let items: Vec<StandbyAppItem> = pkgs
            .into_iter()
            .map(|pkg| {
                let code_b = bucket_map.get(&pkg).copied().unwrap_or(10);
                let (lbl, rest) = match code_b {
                    5 => ("Exenta", false),
                    10 => ("Activa", false),
                    20 => ("Frecuente", false),
                    30 => ("Ocasional", false),
                    40 => ("Rara (Ahorro)", true),
                    45..=50 => ("Restringida 🧊", true),
                    _ => ("Normal", false),
                };
                StandbyAppItem {
                    package: pkg,
                    bucket_label: lbl.to_string(),
                    is_restricted: rest,
                }
            })
            .collect();

        let count = items.len();
        (
            true,
            items,
            if is_en() {
                format!("{count} user apps analyzed.")
            } else {
                format!("{count} aplicaciones de usuario analizadas.")
            },
        )
    }

    pub fn set_apps_standby_mode(&self, packages: &[String], restrict: bool) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "No phone is connected.",
                "No hay ningún teléfono conectado.",
            ));
        };
        if packages.is_empty() {
            return ActionResult::err(tr(
                "Mark at least one app from the list.",
                "Marca al menos una aplicación de la lista.",
            ));
        }
        let target_bucket = if restrict { "restricted" } else { "active" };
        let mut cmds = Vec::new();
        for pkg in packages {
            let clean = pkg.trim();
            if clean.is_empty() || !is_stoppable_package(clean) {
                continue;
            }
            if restrict {
                cmds.push(format!(
                    "(am set-standby-bucket {clean} restricted 2>/dev/null || am set-standby-bucket {clean} rare 2>/dev/null); am force-stop {clean} 2>/dev/null"
                ));
            } else {
                cmds.push(format!(
                    "am set-standby-bucket {clean} {target_bucket} 2>/dev/null"
                ));
            }
        }
        if cmds.is_empty() {
            return ActionResult::err(tr(
                "None of the selected apps can be modified.",
                "Ninguna de las apps seleccionadas puede modificarse.",
            ));
        }
        let joined = cmds.join("; ");
        let _ = self.run_adb(&["shell", &joined], Some(&serial), 20000);
        if restrict {
            ActionResult::ok(if is_en() {
                format!(
                "🧊 {} app(s) put to Deep Sleep Mode (2nd plane restricted without deleting your data).",
                cmds.len()
            )
            } else {
                format!(
                "🧊 {} app(s) puestas en Reposo Profundo (2.º plano restringido sin borrar tus datos).",
                cmds.len()
            )
            })
        } else {
            ActionResult::ok(if is_en() {
                format!(
                    "✅ {} app(s) restored to normal execution in the background.",
                    cmds.len()
                )
            } else {
                format!(
                    "✅ {} app(s) restauradas a ejecución normal en segundo plano.",
                    cmds.len()
                )
            })
        }
    }

    pub fn set_doze_mode(&self, force_idle: bool) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "No phone is connected.",
                "No hay ningún teléfono conectado.",
            ));
        };
        let cmd = if force_idle {
            "dumpsys deviceidle enable >/dev/null 2>&1; dumpsys deviceidle force-idle"
        } else {
            "dumpsys deviceidle unforce; dumpsys deviceidle reset >/dev/null 2>&1; true"
        };
        let (code, out) = self.run_adb(&["shell", cmd], Some(&serial), 8000);
        if code == 0 {
            ActionResult::ok(if force_idle {
                tr(
                    "🌙 Deep Sleep Mode (Doze) Activated: reduced power consumption in sleep mode.",
                    "🌙 Modo Sueño Profundo (Doze) activado: consumo en reposo minimizado.",
                )
            } else {
                tr(
                    "☀ Doze Restored to Normal System Behavior.",
                    "☀ Modo Doze restaurado al comportamiento normal del sistema.",
                )
            })
        } else {
            ActionResult::err(out.trim())
        }
    }

    pub fn set_private_dns(&self, provider: &str) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "No phone is connected.",
                "No hay ningún teléfono conectado.",
            ));
        };
        let (cmd, label) = match provider {
            "cloudflare" => (
                "settings put global private_dns_mode hostname && settings put global private_dns_specifier one.one.one.one",
                tr("Cloudflare DNS (one.one.one.one · Low latency)", "Cloudflare DNS (one.one.one.one · Baja latencia)"),
            ),
            "google" => (
                "settings put global private_dns_mode hostname && settings put global private_dns_specifier dns.google",
                "Google Public DNS (dns.google)",
            ),
            "adguard" => (
                "settings put global private_dns_mode hostname && settings put global private_dns_specifier dns.adguard-dns.com",
                "AdGuard DNS (dns.adguard-dns.com)",
            ),
            _ => (
                "settings put global private_dns_mode opportunistic && settings delete global private_dns_specifier >/dev/null 2>&1; true",
                tr("Automatic (default DNS of your network)", "Automático (DNS predeterminado de tu red)"),
            ),
        };
        let (code, out) = self.run_adb(&["shell", cmd], Some(&serial), 6000);
        if code == 0 {
            ActionResult::ok(format!("🌐 DNS Privado actualizado a: {label}."))
        } else {
            ActionResult::err(out.trim())
        }
    }

    pub fn stop_app_safe(&self, package: &str) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "No phone is connected.",
                "No hay ningún teléfono conectado.",
            ));
        };
        let pkg = package.split(':').next().unwrap_or("").trim();
        if !is_stoppable_package(pkg) {
            return ActionResult::err(if is_en() {
                format!(
                "For security, '{package}' is a protected system process and will not be stopped."
            )
            } else {
                format!(
                "Por seguridad, '{package}' es un proceso protegido del sistema y no se detendrá."
            )
            });
        }
        let cmd = format!("am force-stop {pkg}");
        let (code, out) = self.run_adb(&["shell", &cmd], Some(&serial), 6000);
        if code == 0 {
            ActionResult::ok(if is_en() {
                format!("Application '{pkg}' stopped safely.")
            } else {
                format!("Aplicación '{pkg}' detenida de forma segura.")
            })
        } else {
            ActionResult::err(out.trim())
        }
    }

    pub fn stop_apps_batch(&self, packages: &[String]) -> (ActionResult, Vec<String>) {
        let mut ok_count = 0usize;
        let mut stopped = Vec::new();
        let mut last_err = String::new();
        let mut seen = HashSet::new();

        for p in packages {
            let pkg = p.split(':').next().unwrap_or("").trim().to_string();
            if pkg.is_empty() || !seen.insert(pkg.clone()) {
                continue;
            }
            let res = self.stop_app_safe(&pkg);
            if res.ok {
                ok_count += 1;
                stopped.push(pkg);
            } else {
                last_err = res.message;
            }
        }
        let total = seen.len();
        let msg = if total == 0 {
            tr(
                "No valid applications selected.",
                "No hay aplicaciones válidas seleccionadas.",
            )
            .to_string()
        } else if ok_count == total {
            if is_en() {
                format!("Successfully stopped {ok_count} application(s).")
            } else {
                format!("Se detuvieron {ok_count} aplicación(es) correctamente.")
            }
        } else {
            if is_en() {
                format!("Successfully stopped {ok_count} of {total} application(s). {last_err}")
            } else {
                format!("Se detuvieron {ok_count} de {total} aplicación(es). {last_err}")
            }
        };
        (
            ActionResult {
                ok: ok_count > 0,
                message: msg,
                extra_path: None,
            },
            stopped,
        )
    }

    pub fn set_animation_scale(&self, scale: &str) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "No phone is connected.",
                "No hay ningún teléfono conectado.",
            ));
        };
        let val = match scale {
            "0.0" | "0.5" | "1.0" => scale,
            _ => "1.0",
        };
        let cmd = format!(
            "settings put global window_animation_scale {val} && \
settings put global transition_animation_scale {val} && \
settings put global animator_duration_scale {val}"
        );
        let (code, out) = self.run_adb(&["shell", &cmd], Some(&serial), 6000);
        let desc = match val {
            "0.0" => tr(
                "Ultra fast (no animations)",
                "Ultra rápido (sin animaciones)",
            ),
            "0.5" => tr("Fluid (0.5x recommended)", "Fluido (0.5x recomendado)"),
            _ => tr("Standard (1.0x)", "Estándar (1.0x)"),
        };
        if code == 0 {
            ActionResult::ok(format!("Fluidez visual ajustada a {desc}."))
        } else {
            ActionResult::err(out.trim())
        }
    }

    pub fn optimize_apps_dex(&self) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr(
                "No phone is connected.",
                "No hay ningún teléfono conectado.",
            ));
        };
        let (code, out) = self.run_adb(
            &["shell", "cmd package bg-dexopt-job"],
            Some(&serial),
            45000,
        );
        if code == 0 || out.to_ascii_lowercase().contains("success") {
            ActionResult::ok(tr(
                "ART/DEX optimization completed successfully.",
                "Optimización profunda de aplicaciones (ART/DEX) completada con éxito.",
            ))
        } else {
            ActionResult::err(if out.trim().is_empty() {
                tr(
                    "System postponed optimization.",
                    "Optimización pospuesta por el sistema.",
                )
            } else {
                out.trim()
            })
        }
    }

    pub fn analyze_folders_readonly(&self) -> (bool, Vec<FolderUsageItem>, String) {
        let Some(serial) = self.ensure_serial() else {
            return (
                false,
                Vec::new(),
                tr(
                    "No phone is connected.",
                    "No hay ningún teléfono conectado.",
                )
                .to_string(),
            );
        };
        let cmd = "\
for p in \
'DCIM:Fotos y Cámara (/sdcard/DCIM)' \
'Pictures:Imágenes y Capturas (/sdcard/Pictures)' \
'Movies:Videos y Películas (/sdcard/Movies)' \
'Download:Descargas (/sdcard/Download)' \
'Music:Música y Audio (/sdcard/Music)' \
'Documents:Documentos (/sdcard/Documents)' \
'Android/media:Multimedia de Apps (WhatsApp, etc.)' \
'Android/data:Datos y Caché de Apps'; do \
dir=${p%%:*}; lbl=${p#*:}; \
if [ -d \"/sdcard/$dir\" ]; then \
kb=$(du -sk \"/sdcard/$dir\" 2>/dev/null | awk '{print $1}'); \
echo \"$kb|$lbl\"; \
fi; done";
        let (code, out) = self.run_adb(&["shell", cmd], Some(&serial), 20000);
        let mut list = Vec::new();
        for ln in out.lines() {
            if let Some((kb_s, lbl)) = ln.trim().split_once('|') {
                if let Ok(kb) = kb_s.trim().parse::<i64>() {
                    list.push(FolderUsageItem {
                        label: lbl.to_string(),
                        size_kb: kb,
                        size_display: format_kb(kb as f64),
                    });
                }
            }
        }
        list.sort_by(|a, b| b.size_kb.cmp(&a.size_kb));
        (
            code == 0 || !list.is_empty(),
            list,
            tr(
                "Read-only analysis completed (no files were modified).",
                "Análisis de solo lectura completado (ningún archivo fue modificado).",
            )
            .to_string(),
        )
    }

    pub fn launch_scrcpy(&self, cfg: &ScrcpyLaunchConfig) -> ActionResult {
        let Some(serial) = self.get_serial() else {
            return ActionResult::err(tr(
                "Connect your phone before opening the shared screen.",
                "Conecta un teléfono antes de abrir la pantalla compartida.",
            ));
        };
        let Some(scrcpy) = self.scrcpy_path.as_ref().filter(|p| p.is_file()) else {
            return ActionResult::err(tr(
                "scrcpy.exe not found; use the integrated viewer on the right.",
                "No se encontró scrcpy.exe; usa el visor integrado a la derecha.",
            ));
        };
        if cfg.record_session {
            if let Some(parent) = cfg.record_path.as_ref().and_then(|p| p.parent()) {
                if let Err(e) = std::fs::create_dir_all(parent) {
                    return ActionResult::err(if is_en() {
                        format!("Failed to create recordings folder: {e}")
                    } else {
                        format!("No se pudo crear carpeta de grabaciones: {e}")
                    });
                }
            }
        }

        let model = self.get_latest().model;
        let is_wireless = is_wireless_serial(&serial);
        let args = build_scrcpy_args(&serial, &model, is_wireless, cfg);
        let no_window = cfg.mode == ScrcpyMode::AudioOnly;

        let mut cmd = Command::new(scrcpy);
        if let Some(parent) = scrcpy.parent() {
            cmd.current_dir(parent);
        }
        cmd.env("ADB", &self.adb_path);
        cmd.args(&args);
        cmd.stdin(Stdio::null());
        cmd.stdout(Stdio::null());
        cmd.stderr(Stdio::piped());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        match cmd.spawn() {
            Ok(mut child) => {
                let pid = child.id();
                let stderr_pipe = child.stderr.take();
                let child_arc = Arc::new(Mutex::new(child));
                let stopped_by_user = Arc::new(AtomicBool::new(false));
                self.register_scrcpy_session(
                    pid,
                    no_window,
                    Arc::clone(&stopped_by_user),
                    Arc::clone(&child_arc),
                );

                let sessions_ref = Arc::clone(&self.scrcpy_sessions);
                let alert_ref = Arc::clone(&self.scrcpy_last_alert);
                let error_log_ref = Arc::clone(&self.error_log);
                let repaint_ref = Arc::clone(&self.repaint_ctx);
                thread::spawn(move || {
                    let mut stderr_buf = String::new();
                    if let Some(mut pipe) = stderr_pipe {
                        let _ = pipe.read_to_string(&mut stderr_buf);
                    }
                    let exit_status = child_arc.lock().ok().and_then(|mut c| c.wait().ok());
                    if let Ok(mut list) = sessions_ref.lock() {
                        list.retain(|s| s.pid != pid);
                    }
                    let user_stopped = stopped_by_user.load(Ordering::Relaxed);
                    if !user_stopped {
                        let failed = exit_status.map(|s| !s.success()).unwrap_or(false);
                        if failed {
                            let summary =
                                extract_scrcpy_error_summary(&stderr_buf).unwrap_or_else(|| {
                                    tr(
                                        "scrcpy exited unexpectedly.",
                                        "scrcpy se cerró inesperadamente.",
                                    )
                                    .to_string()
                                });
                            if let Ok(mut log) = error_log_ref.lock() {
                                if log.len() >= 200 {
                                    log.pop_front();
                                }
                                log.push_back(AppErrorEntry {
                                    timestamp: Local::now().format("%H:%M:%S").to_string(),
                                    source: "Scrcpy".to_string(),
                                    message: summary.clone(),
                                });
                            }
                            if let Ok(mut alert) = alert_ref.lock() {
                                *alert = Some(if is_en() {
                                    format!("⚠ Scrcpy 5.2 closed with error: {summary}")
                                } else {
                                    format!("⚠ Scrcpy 5.2 se cerró con error: {summary}")
                                });
                            }
                        }
                    }
                    if let Ok(guard) = repaint_ref.lock() {
                        if let Some(ctx) = guard.as_ref() {
                            ctx.request_repaint();
                        }
                    }
                });

                let rec_note = if cfg.record_session {
                    if let Some(p) = &cfg.record_path {
                        if is_en() {
                            format!(" · Recording to {}", p.to_string_lossy())
                        } else {
                            format!(" · Grabando en {}", p.to_string_lossy())
                        }
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };

                let decode_note = if cfg.mode == ScrcpyMode::AudioOnly {
                    ""
                } else {
                    match cfg.hwdec {
                        ScrcpyHwDec::Disabled => tr(" (CPU decode)", " (decodificación CPU)"),
                        ScrcpyHwDec::D3d11va => tr(" (D3D11VA GPU)", " (GPU D3D11VA)"),
                        ScrcpyHwDec::Auto => tr(" (GPU auto)", " (GPU auto)"),
                    }
                };

                let msg = match cfg.mode {
                    ScrcpyMode::AudioOnly => {
                        if is_en() {
                            format!("Audio-only bridge started ({model}){rec_note}. Use ⏹ in Screen tab to stop.")
                        } else {
                            format!("Puente de solo audio iniciado ({model}){rec_note}. Pulsa ⏹ en Pantalla para detener.")
                        }
                    }
                    ScrcpyMode::Camera => {
                        if is_en() {
                            format!("Phone camera stream started ({model}){decode_note}{rec_note}. Alt+↑/↓ zoom · Alt+T torch.")
                        } else {
                            format!("Cámara del móvil iniciada ({model}){decode_note}{rec_note}. Alt+↑/↓ zoom · Alt+T linterna.")
                        }
                    }
                    ScrcpyMode::VirtualDisplay => {
                        if let Some(app) = sanitize_scrcpy_start_app(&cfg.vd_start_app) {
                            if is_en() {
                                format!("Virtual PC window started for {app} ({model}){decode_note}{rec_note}.")
                            } else {
                                format!("Ventana virtual iniciada para {app} ({model}){decode_note}{rec_note}.")
                            }
                        } else if is_en() {
                            format!("Flex Desktop window started ({model}){decode_note}{rec_note}.")
                        } else {
                            format!("Escritorio Flex iniciado ({model}){decode_note}{rec_note}.")
                        }
                    }
                    ScrcpyMode::Mirror => {
                        if is_en() {
                            format!("Scrcpy 5.2 mirror started ({model}){decode_note}{rec_note}. Mouse, keyboard, or drag files onto it.")
                        } else {
                            format!("Espejo Scrcpy 5.2 iniciado ({model}){decode_note}{rec_note}. Ratón, teclado o arrastra archivos allí.")
                        }
                    }
                };
                ActionResult::ok(msg)
            }
            Err(e) => ActionResult::err(if is_en() {
                format!("Failed to start scrcpy: {e}")
            } else {
                format!("No se pudo iniciar scrcpy: {e}")
            }),
        }
    }

    pub fn capture_screen_png(&self) -> Option<Vec<u8>> {
        let serial = self.ensure_serial()?;
        let (code, bytes, _) =
            self.run_adb_bytes(&["exec-out", "screencap", "-p"], Some(&serial), 16000);
        if code == 0
            && bytes.len() > 24
            && &bytes[0..8] == b"\x89PNG\r\n\x1a\n"
            && bytes.ends_with(b"IEND\xAE\x42\x60\x82")
        {
            return Some(bytes);
        }

        // Respaldo seguro por archivo temporal si exec-out se corta por Wi-Fi
        let tmp_remote = "/data/local/tmp/monitortelefono_cap.png";
        let (c1, _) = self.run_adb(
            &["shell", &format!("screencap -p {tmp_remote}")],
            Some(&serial),
            16000,
        );
        if c1 != 0 {
            return None;
        }
        let tmp_local = std::env::temp_dir().join(format!(
            "mon_cap_{}.png",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0)
        ));
        let local_str = tmp_local.to_string_lossy().to_string();
        let (c2, _) = self.run_adb(&["pull", tmp_remote, &local_str], Some(&serial), 20000);
        let _ = self.run_adb(
            &["shell", &format!("rm -f {tmp_remote}")],
            Some(&serial),
            4000,
        );
        if c2 == 0 {
            let data = std::fs::read(&tmp_local).ok();
            let _ = std::fs::remove_file(&tmp_local);
            if let Some(buf) = data {
                if buf.len() > 24 && &buf[0..8] == b"\x89PNG\r\n\x1a\n" {
                    return Some(buf);
                }
            }
        } else {
            let _ = std::fs::remove_file(&tmp_local);
        }
        None
    }

    pub fn save_screenshot_to_pc(&self, target_folder: &Path) -> ActionResult {
        if self.ensure_serial().is_none() {
            return ActionResult::err(tr(
                "Connect your phone via USB or Wi-Fi before capturing the screen.",
                "Conecta primero tu teléfono por USB o Wi-Fi antes de capturar pantalla.",
            ));
        }
        let Some(png) = self.capture_screen_png() else {
            return ActionResult::err(
                tr("Failed to capture the screen (unlock the phone or avoid DRM-protected screens).", "No se pudo capturar la pantalla (desbloquea el teléfono o evita pantallas protegidas por DRM)."),
            );
        };
        if let Err(e) = std::fs::create_dir_all(target_folder) {
            return ActionResult::err(if is_en() {
                format!("Failed to create capture folder: {e}")
            } else {
                format!("No se pudo crear carpeta de capturas: {e}")
            });
        }
        let filename = format!("captura_{}.png", Local::now().format("%Y%m%d_%H%M%S"));
        let full_path = target_folder.join(filename);
        match std::fs::write(&full_path, png) {
            Ok(_) => {
                let path_str = full_path.to_string_lossy().to_string();
                ActionResult::ok_with_path(
                    if is_en() {
                        format!("📸 Captured saved to: {path_str}")
                    } else {
                        format!("📸 Captura guardada en: {path_str}")
                    },
                    path_str,
                )
            }
            Err(e) => ActionResult::err(if is_en() {
                format!("Error saving capture: {e}")
            } else {
                format!("Error guardando captura: {e}")
            }),
        }
    }

    pub fn send_tap(&self, x: i32, y: i32) {
        if let Some(serial) = self.get_serial() {
            let cmd = format!("input tap {} {}", x.max(0), y.max(0));
            let _ = self.run_adb(&["shell", &cmd], Some(&serial), 4000);
        }
    }

    pub fn send_swipe(&self, x1: i32, y1: i32, x2: i32, y2: i32, dur_ms: i32) {
        if let Some(serial) = self.get_serial() {
            let cmd = format!(
                "input swipe {} {} {} {} {}",
                x1.max(0),
                y1.max(0),
                x2.max(0),
                y2.max(0),
                dur_ms.clamp(60, 2000)
            );
            let _ = self.run_adb(&["shell", &cmd], Some(&serial), 5000);
        }
    }

    pub fn send_key(&self, keycode: i32) {
        if let Some(serial) = self.get_serial() {
            let cmd = format!("input keyevent {keycode}");
            let _ = self.run_adb(&["shell", &cmd], Some(&serial), 4000);
        }
    }

    pub fn send_text(&self, text: &str) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr("Phone disconnected.", "Teléfono desconectado."));
        };
        let clean: String = text
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || " @._:/,+=-".contains(*c))
            .collect();
        if clean.is_empty() {
            return ActionResult::err(tr(
                "Use standard ASCII characters.",
                "Usa caracteres estándar ASCII.",
            ));
        }
        let encoded = clean.replace(' ', "%s");
        let cmd = format!("input text {}", shell_quote(&encoded));
        let (code, out) = self.run_adb(&["shell", &cmd], Some(&serial), 5000);
        if code == 0 {
            ActionResult::ok(tr("Text sent to phone.", "Texto enviado al teléfono."))
        } else {
            ActionResult::err(out.trim())
        }
    }

    pub fn list_remote_files(
        &self,
        remote_dir: &str,
    ) -> (bool, String, Vec<RemoteFileItem>, String) {
        let Some(serial) = self.ensure_serial() else {
            return (
                false,
                remote_dir.to_string(),
                Vec::new(),
                tr("No phone connected.", "No hay teléfono conectado.").to_string(),
            );
        };
        let norm_dir = normalize_remote_path(remote_dir);
        let script = format!(
            "cd {} 2>/dev/null || exit 2; \
echo '=== ENTRIES ==='; \
for f in * .[!.]*; do \
[ -e \"$f\" ] || continue; \
stat -L -c '%F|%s|%Y|%n' \"$f\" 2>/dev/null || \
( [ -d \"$f\" ] && echo \"directory|0|0|$f\" || echo \"regular file|0|0|$f\" ); \
done",
            shell_quote(&norm_dir)
        );
        let (code, out) = self.run_adb(&["shell", &script], Some(&serial), 12000);
        if code != 0 || !out.contains("=== ENTRIES ===") {
            return (
                false,
                norm_dir.clone(),
                Vec::new(),
                if is_en() {
                    format!("Could not open '{norm_dir}'.")
                } else {
                    format!("No se pudo abrir '{norm_dir}'.")
                },
            );
        }
        let entries_part = out.split("=== ENTRIES ===").nth(1).unwrap_or("");
        let mut items = Vec::new();
        for raw_line in entries_part.lines() {
            let line = raw_line.trim();
            if line.is_empty() || !line.contains('|') {
                continue;
            }
            let parts: Vec<&str> = line.splitn(4, '|').collect();
            if parts.len() != 4 {
                continue;
            }
            let ftype = parts[0];
            let name = parts[3];
            if matches!(name, "." | ".." | "") {
                continue;
            }
            let is_dir = ftype.to_ascii_lowercase().contains("directory");
            let size_b = parts[1].parse::<i64>().unwrap_or(0);
            let mtime_epoch = parts[2].parse::<i64>().unwrap_or(0);
            let modified_display = if mtime_epoch > 0 {
                chrono::DateTime::from_timestamp(mtime_epoch, 0)
                    .map(|dt| {
                        dt.with_timezone(&Local)
                            .format("%Y-%m-%d %H:%M")
                            .to_string()
                    })
                    .unwrap_or_else(|| "--".to_string())
            } else {
                "--".to_string()
            };
            let full_path = if norm_dir == "/" {
                format!("/{name}")
            } else {
                format!("{}/{}", norm_dir.trim_end_matches('/'), name)
            };
            let kind_display = if is_dir {
                tr("Folder", "Carpeta").to_string()
            } else {
                get_file_kind(name)
            };
            items.push(RemoteFileItem {
                name: name.to_string(),
                full_path,
                is_dir,
                size_display: if is_dir {
                    tr("Folder", "Carpeta").to_string()
                } else {
                    format_bytes(size_b as f64)
                },
                modified_display,
                kind_display,
            });
        }
        items.sort_by(|a, b| {
            b.is_dir.cmp(&a.is_dir).then_with(|| {
                a.name
                    .to_ascii_lowercase()
                    .cmp(&b.name.to_ascii_lowercase())
            })
        });
        let msg = format!("{} elementos en {norm_dir}", items.len());
        (true, norm_dir, items, msg)
    }

    pub fn create_remote_folder(&self, parent_dir: &str, folder_name: &str) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };
        let clean = folder_name.trim().trim_matches(|c| c == '/' || c == '\\');
        if clean.is_empty() || clean.contains("..") || clean.contains('/') || clean.contains('\\') {
            return ActionResult::err("Nombre de carpeta no válido.");
        }
        let target = format!(
            "{}/{}",
            normalize_remote_path(parent_dir).trim_end_matches('/'),
            clean
        );
        let cmd = format!("mkdir -p {}", shell_quote(&target));
        let (code, out) = self.run_adb(&["shell", &cmd], Some(&serial), 6000);
        if code == 0 {
            ActionResult::ok(if is_en() {
                format!("Created folder: {target}")
            } else {
                format!("Carpeta creada: {target}")
            })
        } else {
            ActionResult::err(out.trim())
        }
    }

    pub fn push_to_phone(&self, local_paths: &[PathBuf], remote_dir: &str) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };
        let norm_dest = normalize_remote_path(remote_dir);
        let dest_arg = format!("{}/", norm_dest.trim_end_matches('/'));
        let mut sent = 0usize;

        for lp in local_paths {
            if !lp.exists() {
                continue;
            }
            let lp_str = lp.to_string_lossy().to_string();
            let (code, _) = self.run_adb(&["push", &lp_str, &dest_arg], Some(&serial), 300_000);
            if code == 0 {
                sent += 1;
                if lp.is_file() {
                    if let Some(fname) = lp.file_name().and_then(|s| s.to_str()) {
                        let remote_file = format!("{}/{}", norm_dest.trim_end_matches('/'), fname);
                        let scan_cmd = format!(
                            "am broadcast -a android.intent.action.MEDIA_SCANNER_SCAN_FILE -d {} >/dev/null 2>&1",
                            shell_quote(&format!("file://{remote_file}"))
                        );
                        let _ = self.run_adb(&["shell", &scan_cmd], Some(&serial), 4000);
                    }
                }
            }
        }
        if sent > 0 {
            ActionResult::ok(format!(
                "Se enviaron {sent} elemento(s) correctamente a {norm_dest}."
            ))
        } else {
            ActionResult::err(tr(
                "Could not send selected files.",
                "No se pudieron enviar los archivos seleccionados.",
            ))
        }
    }

    pub fn pull_from_phone(&self, remote_paths: &[String], local_dest_dir: &Path) -> ActionResult {
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };
        if let Err(e) = std::fs::create_dir_all(local_dest_dir) {
            return ActionResult::err(if is_en() {
                format!("Could not prepare destination folder: {e}")
            } else {
                format!("No se pudo preparar carpeta destino: {e}")
            });
        }
        let mut pulled = 0usize;
        let mut last_saved: Option<String> = None;

        for rp in remote_paths {
            let norm_rp = normalize_remote_path(rp);
            let base = norm_rp
                .trim_end_matches('/')
                .rsplit('/')
                .next()
                .unwrap_or("archivo");
            let target_local = local_dest_dir.join(base);
            let local_str = target_local.to_string_lossy().to_string();

            let (mut code, _) = self.run_adb(
                &["pull", "-a", &norm_rp, &local_str],
                Some(&serial),
                300_000,
            );
            if code != 0 {
                (code, _) = self.run_adb(&["pull", &norm_rp, &local_str], Some(&serial), 300_000);
            }
            if code == 0 {
                pulled += 1;
                last_saved = Some(local_str);
            }
        }
        if pulled > 0 {
            let dest_str =
                last_saved.unwrap_or_else(|| local_dest_dir.to_string_lossy().to_string());
            ActionResult::ok_with_path(
                format!(
                    "Se guardaron {pulled} elemento(s) en {}.",
                    local_dest_dir.to_string_lossy()
                ),
                dest_str,
            )
        } else {
            ActionResult::err("No se pudieron descargar los elementos seleccionados.")
        }
    }

    #[allow(dead_code)]
    pub fn install_apk(&self, apk_path: &Path) -> ActionResult {
        self.install_apk_with_mode(apk_path, true)
    }

    pub fn install_apk_with_mode(&self, apk_path: &Path, smart_mode: bool) -> ActionResult {
        if crate::adb_features::is_split_bundle_archive(apk_path) {
            return self.install_split_bundle_with_mode(apk_path, smart_mode);
        }
        let Some(serial) = self.ensure_serial() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };
        let p_str = apk_path.to_string_lossy().to_string();
        let fname = apk_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("app.apk");

        if smart_mode {
            let (code, out) = self.run_adb(
                &["install", "-r", "-d", "-g", &p_str],
                Some(&serial),
                120_000,
            );
            if code == 0 && out.to_ascii_lowercase().contains("success") {
                return ActionResult::ok(if is_en() {
                    format!(
                    "APK '{fname}' installed in smart mode (data preserved + permissions granted)."
                )
                } else {
                    format!(
                    "APK '{fname}' instalado en modo inteligente (datos conservados + permisos concedidos)."
                )
                });
            }
            // Fallback automático si la capa OEM restringe `-g` o `-d` por seguridad USB
            let (fb_code, fb_out) =
                self.run_adb(&["install", "-r", &p_str], Some(&serial), 120_000);
            if fb_code == 0 && fb_out.to_ascii_lowercase().contains("success") {
                return ActionResult::ok(if is_en() {
                    format!("APK '{fname}' installed successfully (secure fallback without -g).")
                } else {
                    format!("APK '{fname}' instalado correctamente (fallback seguro sin -g).")
                });
            }
            ActionResult::err(fb_out.trim())
        } else {
            let (code, out) = self.run_adb(&["install", "-r", &p_str], Some(&serial), 120_000);
            if code == 0 && out.to_ascii_lowercase().contains("success") {
                ActionResult::ok(if is_en() {
                    format!("APK '{fname}' installed successfully (standard mode).")
                } else {
                    format!("APK '{fname}' instalado correctamente (modo estándar).")
                })
            } else {
                ActionResult::err(out.trim())
            }
        }
    }

    pub fn enable_wifi_from_usb(&self, usb_serial: &str) -> ActionResult {
        let (code, ip_out) = self.run_adb(
            &["shell", "ip -f inet addr show wlan0 | grep 'inet '"],
            Some(usb_serial),
            6000,
        );
        static IP_RE: OnceLock<Regex> = OnceLock::new();
        static ROUTE_RE: OnceLock<Regex> = OnceLock::new();
        let ip_re = IP_RE.get_or_init(|| Regex::new(r"inet\s+(\d+\.\d+\.\d+\.\d+)").unwrap());
        let route_re = ROUTE_RE.get_or_init(|| Regex::new(r"src\s+(\d+\.\d+\.\d+\.\d+)").unwrap());

        let mut ip = if code == 0 {
            ip_re.captures(&ip_out).map(|c| c[1].to_string())
        } else {
            None
        };
        if ip.is_none() {
            let (_, route_out) = self.run_adb(&["shell", "ip route"], Some(usb_serial), 6000);
            ip = route_re.captures(&route_out).map(|c| c[1].to_string());
        }
        let Some(ip) = ip else {
            return ActionResult::err(tr(
                "Could not detect Wi-Fi IP of the phone.",
                "No se pudo detectar la IP Wi-Fi del teléfono.",
            ));
        };

        let (tcp_code, tcp_out) = self.run_adb(&["tcpip", "5555"], Some(usb_serial), 8000);
        if tcp_code != 0 {
            return ActionResult::err(tcp_out.trim());
        }
        thread::sleep(Duration::from_millis(1400));
        let target = format!("{ip}:5555");
        let (c_code, c_out) = self.run_adb(&["connect", &target], None, 8000);
        let ok = c_code == 0 && c_out.to_ascii_lowercase().contains("connected");
        if ok {
            self.set_serial(Some(target.clone()));
            ActionResult::ok(if is_en() {
                format!("Connected to Wi-Fi to {target}. You can now disconnect the USB cable.")
            } else {
                format!("Conectado por Wi-Fi a {target}. Ya puedes desconectar el cable USB.")
            })
        } else {
            ActionResult::err(c_out.trim())
        }
    }

    pub fn connect_wireless(&self, target: &str) -> ActionResult {
        let mut addr = target.trim().to_string();
        if addr.is_empty() {
            return ActionResult::err(tr(
                "Enter a valid IP:Port (e.g. 192.168.1.50:5555).",
                "Escribe una IP:Puerto válida (ej. 192.168.1.50:5555).",
            ));
        }
        if !addr.contains(':') {
            addr.push_str(":5555");
        }
        let (code, out) = self.run_adb(&["connect", &addr], None, 8000);
        let ok = code == 0 && out.to_ascii_lowercase().contains("connected");
        if ok {
            self.set_serial(Some(addr.clone()));
        }
        ActionResult {
            ok,
            message: if out.trim().is_empty() {
                if is_en() {
                    format!("Connected to {addr}")
                } else {
                    format!("Conectado a {addr}")
                }
            } else {
                out.trim().to_string()
            },
            extra_path: None,
        }
    }

    pub fn fetch_device_specs(&self) -> (bool, DeviceSpecs, String) {
        let Some(serial) = self.ensure_serial() else {
            return (
                false,
                DeviceSpecs::default(),
                tr(
                    "Connect an Android phone via USB or Wi-Fi to read its specifications.",
                    "Conecta un teléfono Android por USB o Wi-Fi para leer sus especificaciones.",
                )
                .to_string(),
            );
        };

        let probe_script = "\
echo '=== PROPS ==='; \
for p in \
ro.product.manufacturer ro.product.brand ro.product.model \
ro.product.marketname ro.product.vendor.marketname ro.vendor.product.marketname ro.config.marketing_name \
msc.config.marketing_name ro.tranos.product.name ro.transsion.market.name ro.product.System.marketname ro.product.odm.marketname \
ro.product.oplus.market.name ro.vivo.market.name ro.mot.product_display \
ro.product.device ro.product.name ro.product.board ro.board.platform ro.hardware \
ro.soc.manufacturer ro.soc.model ro.hardware.chipname ro.mediatek.platform ro.board.chiptype \
ro.product.cpu.abi ro.product.cpu.abilist \
ro.build.version.release ro.build.version.sdk ro.build.version.security_patch \
ro.build.id ro.build.display.id ro.build.version.incremental ro.build.fingerprint \
ro.mi.os.version.name ro.miui.ui.version.name ro.build.version.oneui ro.build.version.emui hw_sc.build.platform.version \
ro.magic.version msc.config.magic.version ro.build.version.magic ro.honor.build.version \
ro.tranos.version ro.transsion.os.version ro.hios.version ro.xos.version ro.os_product.version ro.tranos.type \
ro.build.version.realmeui ro.build.version.oplusrom ro.oxygen.version ro.rom.version \
ro.vivo.os.build.display.id ro.vivo.rom.version ro.nothing.version.id ro.build.nubia.rom.name ro.build.nubia.rom.code \
ro.build.version.motorola ro.build.asus.sku \
gsm.version.baseband gsm.sim.operator.alpha gsm.operator.alpha gsm.network.type \
ro.boot.serialno ro.serialno ro.boot.vbmeta.device_state ro.boot.verifiedbootstate ro.crypto.state \
dalvik.vm.heapsize dalvik.vm.heapgrowthlimit ro.sf.lcd_density \
persist.sys.timezone persist.sys.locale ro.product.locale; \
do echo \"$p=$(getprop $p 2>/dev/null)\"; done; \
echo '=== CPUHW ==='; grep -m1 '^Hardware' /proc/cpuinfo 2>/dev/null; \
echo '=== NPROC ==='; nproc 2>/dev/null; \
echo '=== CLUSTERS ==='; for c in /sys/devices/system/cpu/cpu[0-9]*; do echo \"$(basename $c):$(cat $c/cpufreq/cpuinfo_min_freq 2>/dev/null)-$(cat $c/cpufreq/cpuinfo_max_freq 2>/dev/null)\"; done; \
echo '=== GOV ==='; cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor 2>/dev/null; \
echo '=== GLES ==='; dumpsys SurfaceFlinger 2>/dev/null | grep 'GLES:' | head -n 3; \
echo '=== WM ==='; wm size 2>/dev/null; wm density 2>/dev/null; \
echo '=== DISPLAY ==='; dumpsys display 2>/dev/null | grep -E 'mBaseDisplayInfo|DisplayModeRecord|supportedModes'; \
echo '=== MEM ==='; head -n 30 /proc/meminfo 2>/dev/null; \
echo '=== DF_DATA ==='; df -k /data 2>/dev/null; \
echo '=== DF_SYS ==='; df -k / 2>/dev/null; df -k /system 2>/dev/null; \
echo '=== APPS_USR ==='; pm list packages -3 2>/dev/null | wc -l; \
echo '=== APPS_SYS ==='; pm list packages -s 2>/dev/null | wc -l; \
echo '=== BATSYS ==='; for f in \
/sys/class/power_supply/battery/charge_full_design \
/sys/class/power_supply/battery/charge_full \
/sys/class/power_supply/battery/technology \
/sys/class/power_supply/battery/cycle_count \
/sys/class/power_supply/Battery/charge_full_design \
/sys/class/power_supply/Battery/charge_full \
/sys/class/power_supply/Battery/technology \
/sys/class/power_supply/Battery/cycle_count \
/sys/class/power_supply/bms/charge_full_design \
/sys/class/power_supply/bms/charge_full \
/sys/class/power_supply/bms/cycle_count; \
do [ -r \"$f\" ] && echo \"$f=$(cat \"$f\" 2>/dev/null)\"; done; \
echo '=== BATSTATS ==='; dumpsys batterystats 2>/dev/null | grep -i 'capacity:'; \
echo '=== KERNEL ==='; uname -r 2>/dev/null; uname -m 2>/dev/null; getenforce 2>/dev/null; \
echo '=== WLAN ==='; ip -4 addr show wlan0 2>/dev/null; cat /sys/class/net/wlan0/address 2>/dev/null; \
echo '=== FEATURES ==='; pm list features 2>/dev/null";

        let (code, raw) = self.run_adb(&["shell", probe_script], Some(&serial), 16000);
        if code != 0 && !raw.contains("=== PROPS ===") {
            let msg = if raw.trim().is_empty() {
                tr(
                    "Could not read device specifications.",
                    "No se pudieron leer las características del dispositivo.",
                )
                .to_string()
            } else {
                raw.trim().to_string()
            };
            return (false, DeviceSpecs::default(), msg);
        }

        let specs = parse_device_specs_output(&serial, &raw);
        let msg = if is_en() {
            format!(
                "Full information loaded: {} ({})",
                specs.market_name, specs.soc_name
            )
        } else {
            format!(
                "Información completa cargada: {} ({})",
                specs.market_name, specs.soc_name
            )
        };
        (true, specs, msg)
    }
}

pub fn sanitize_scrcpy_start_app(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (plus_prefix, rest) = if let Some(r) = trimmed.strip_prefix('+') {
        ("+", r)
    } else {
        ("", trimmed)
    };
    let (query_prefix, body) = if let Some(r) = rest.strip_prefix('?') {
        ("?", r)
    } else {
        ("", rest)
    };
    if body.is_empty() {
        return None;
    }
    if body
        .chars()
        .any(|c| c.is_control() || matches!(c, ';' | '|' | '&' | '"' | '\''))
    {
        return None;
    }
    if query_prefix.is_empty() {
        if !body
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        {
            return None;
        }
    } else if !body
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-' | ' '))
    {
        return None;
    }
    Some(format!("{plus_prefix}{query_prefix}{body}"))
}

pub fn extract_scrcpy_error_summary(stderr: &str) -> Option<String> {
    let error_lines: Vec<&str> = stderr
        .lines()
        .map(str::trim)
        .filter(|l| l.contains("ERROR:"))
        .take(2)
        .collect();
    let joined = if !error_lines.is_empty() {
        error_lines.join(" | ")
    } else {
        stderr
            .lines()
            .map(str::trim)
            .rev()
            .find(|l| !l.is_empty() && !l.starts_with("INFO:") && !l.starts_with("WARN:"))?
            .to_string()
    };
    let mut out = joined;
    if out.chars().count() > 220 {
        out = out.chars().take(219).collect::<String>() + "…";
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

pub fn build_scrcpy_args(
    serial: &str,
    model: &str,
    is_wireless: bool,
    cfg: &ScrcpyLaunchConfig,
) -> Vec<String> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum EffectivePreset {
        AutoUsb,
        Ultra120,
        High60,
        Wifi,
        Eco,
    }

    let eff = match cfg.preset {
        ScrcpyPreset::Auto => {
            if is_wireless {
                EffectivePreset::Wifi
            } else {
                EffectivePreset::AutoUsb
            }
        }
        ScrcpyPreset::Ultra120 => EffectivePreset::Ultra120,
        ScrcpyPreset::High60 => EffectivePreset::High60,
        ScrcpyPreset::Wifi => EffectivePreset::Wifi,
        ScrcpyPreset::Eco => EffectivePreset::Eco,
    };

    let mut args = vec!["-s".to_string(), serial.to_string()];

    if cfg.mode == ScrcpyMode::AudioOnly {
        args.push("--no-video".to_string());
        args.push("--no-control".to_string());
        args.push("--no-window".to_string());
        match cfg.audio_mode {
            ScrcpyAudioMode::Off | ScrcpyAudioMode::PcOnly => {}
            ScrcpyAudioMode::Duplicate => args.push("--audio-dup".to_string()),
            ScrcpyAudioMode::Mic => args.push("--audio-source=mic".to_string()),
        }
        args.push("--audio-buffer=80".to_string());
        if eff == EffectivePreset::Eco {
            args.push("--audio-bit-rate=64K".to_string());
        } else if is_wireless || eff == EffectivePreset::Wifi {
            args.push("--audio-bit-rate=96K".to_string());
        }
        if cfg.record_session {
            if let Some(path) = &cfg.record_path {
                args.push(format!("--record={}", path.to_string_lossy()));
            }
        }
        return args;
    }

    let sanitized_app = sanitize_scrcpy_start_app(&cfg.vd_start_app);
    let title = match cfg.mode {
        ScrcpyMode::Mirror => format!("--window-title=Scrcpy 5.2 · {model}"),
        ScrcpyMode::VirtualDisplay => {
            if let Some(app) = &sanitized_app {
                format!("--window-title=Desktop · {app} ({model})")
            } else {
                format!("--window-title=Desktop Flex · {model}")
            }
        }
        ScrcpyMode::Camera => {
            let facing_lbl = match cfg.camera_facing {
                ScrcpyCameraFacing::Back => "Back",
                ScrcpyCameraFacing::Front => "Front",
            };
            format!("--window-title=Camera ({facing_lbl}) · {model}")
        }
        ScrcpyMode::AudioOnly => unreachable!(),
    };
    args.push(title);

    match cfg.hwdec {
        ScrcpyHwDec::Auto => args.push("--hwdec=auto".to_string()),
        ScrcpyHwDec::D3d11va => args.push("--hwdec=d3d11va".to_string()),
        ScrcpyHwDec::Disabled => args.push("--hwdec=disabled".to_string()),
    }

    match cfg.codec {
        ScrcpyCodec::H264 => {}
        ScrcpyCodec::H265 => args.push("--video-codec=h265".to_string()),
        ScrcpyCodec::Av1 => args.push("--video-codec=av1".to_string()),
        ScrcpyCodec::Vp9 => args.push("--video-codec=vp9".to_string()),
    }

    let (max_size_opt, bit_rate, max_fps) = match eff {
        EffectivePreset::AutoUsb => (Some("1920"), "10M", "60"),
        EffectivePreset::Ultra120 => (None, "16M", "120"),
        EffectivePreset::High60 => (Some("1920"), "8M", "60"),
        EffectivePreset::Wifi => (Some("1280"), "4M", "60"),
        EffectivePreset::Eco => (Some("800"), "2M", "30"),
    };

    match cfg.mode {
        ScrcpyMode::Camera => {
            args.push("--video-source=camera".to_string());
            let facing = match cfg.camera_facing {
                ScrcpyCameraFacing::Back => "back",
                ScrcpyCameraFacing::Front => "front",
            };
            args.push(format!("--camera-facing={facing}"));
            args.push("--camera-ar=16:9".to_string());
            let cam_max_size = match eff {
                EffectivePreset::AutoUsb | EffectivePreset::Ultra120 | EffectivePreset::High60 => {
                    "1920"
                }
                EffectivePreset::Wifi => "1280",
                EffectivePreset::Eco => "800",
            };
            args.push(format!("--max-size={cam_max_size}"));
            let cam_fps = if eff == EffectivePreset::Eco {
                "30"
            } else {
                "60"
            };
            args.push(format!("--camera-fps={cam_fps}"));
            args.push(format!("--video-bit-rate={bit_rate}"));
            if cfg.camera_torch && cfg.camera_facing == ScrcpyCameraFacing::Back {
                args.push("--camera-torch".to_string());
            }
            if cfg.camera_zoom > 1.05 {
                args.push(format!(
                    "--camera-zoom={:.1}",
                    cfg.camera_zoom.clamp(1.0, 8.0)
                ));
            }
        }
        ScrcpyMode::VirtualDisplay => {
            let flex_active = cfg.vd_flex && !cfg.view_only;
            if flex_active {
                args.push("--new-display".to_string());
                args.push("--flex-display".to_string());
            } else {
                args.push("--new-display=1280x720/160".to_string());
            }
            args.push("--vd-name=PhoneTaskManager".to_string());
            args.push("--display-ime-policy=local".to_string());
            if cfg.vd_desktop_mode {
                args.push("--vd-desktop-mode".to_string());
            }
            if cfg.vd_keep_content_on_close {
                args.push("--no-vd-destroy-content".to_string());
            }
            args.push(format!("--video-bit-rate={bit_rate}"));
            args.push(format!("--max-fps={max_fps}"));
        }
        ScrcpyMode::Mirror => {
            if let Some(sz) = max_size_opt {
                args.push(format!("--max-size={sz}"));
            }
            args.push(format!("--video-bit-rate={bit_rate}"));
            args.push(format!("--max-fps={max_fps}"));
        }
        ScrcpyMode::AudioOnly => unreachable!(),
    }

    if cfg.mode == ScrcpyMode::Camera {
        if cfg.audio_mode == ScrcpyAudioMode::Off {
            args.push("--no-audio".to_string());
        } else {
            args.push("--audio-source=mic".to_string());
        }
    } else {
        match cfg.audio_mode {
            ScrcpyAudioMode::Off => args.push("--no-audio".to_string()),
            ScrcpyAudioMode::PcOnly => {}
            ScrcpyAudioMode::Duplicate => args.push("--audio-dup".to_string()),
            ScrcpyAudioMode::Mic => args.push("--audio-source=mic".to_string()),
        }
    }

    if cfg.audio_mode != ScrcpyAudioMode::Off {
        if eff == EffectivePreset::Eco {
            args.push("--audio-bit-rate=64K".to_string());
        } else if eff == EffectivePreset::Wifi {
            args.push("--audio-bit-rate=96K".to_string());
            args.push("--audio-buffer=60".to_string());
        }
    }

    if cfg.mode == ScrcpyMode::Mirror || cfg.mode == ScrcpyMode::VirtualDisplay {
        let control_enabled =
            !cfg.view_only || (cfg.mode == ScrcpyMode::VirtualDisplay && cfg.vd_flex);
        if !control_enabled {
            args.push("--no-control".to_string());
        } else {
            let need_keep_active =
                cfg.keep_active || cfg.turn_screen_off || cfg.mode == ScrcpyMode::VirtualDisplay;
            if cfg.turn_screen_off {
                args.push("--turn-screen-off".to_string());
            }
            if need_keep_active {
                args.push("--keep-active".to_string());
            }
            if cfg.mode == ScrcpyMode::VirtualDisplay {
                if let Some(app) = sanitized_app {
                    args.push(format!("--start-app={app}"));
                }
            }
            if cfg.uhid_keyboard {
                args.push("--keyboard=uhid".to_string());
            }
            if cfg.uhid_gamepad {
                args.push("--gamepad=uhid".to_string());
            }
            if eff == EffectivePreset::Wifi || eff == EffectivePreset::Eco {
                args.push("--no-mouse-hover".to_string());
            }
        }
    }

    if cfg.always_on_top {
        args.push("--always-on-top".to_string());
    }
    if let Some(hex) = &cfg.background_hex {
        let h = hex.trim();
        if !h.is_empty() {
            args.push(format!("--background-color={h}"));
        }
    }
    if cfg.record_session {
        if let Some(path) = &cfg.record_path {
            args.push(format!("--record={}", path.to_string_lossy()));
        }
    }

    args
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has(args: &[String], flag: &str) -> bool {
        args.iter().any(|a| a == flag)
    }

    fn has_prefix(args: &[String], prefix: &str) -> bool {
        args.iter().any(|a| a.starts_with(prefix))
    }

    #[test]
    fn test_build_scrcpy_args_auto_usb_vs_wifi() {
        let mut cfg = ScrcpyLaunchConfig::default();
        cfg.audio_mode = ScrcpyAudioMode::PcOnly;

        let usb = build_scrcpy_args("ABC123", "Pixel 9", false, &cfg);
        assert!(has(&usb, "-s"));
        assert!(has(&usb, "ABC123"));
        assert!(has(&usb, "--hwdec=auto"));
        assert!(has(&usb, "--max-size=1920"));
        assert!(has(&usb, "--video-bit-rate=10M"));
        assert!(has(&usb, "--max-fps=60"));
        assert!(!has(&usb, "--no-mouse-hover"));
        assert!(!has(&usb, "--audio-buffer=60"));
        assert!(!has(&usb, "--no-audio"));

        let wifi = build_scrcpy_args("192.168.1.50:5555", "Pixel 9", true, &cfg);
        assert!(has(&wifi, "--max-size=1280"));
        assert!(has(&wifi, "--video-bit-rate=4M"));
        assert!(has(&wifi, "--max-fps=60"));
        assert!(has(&wifi, "--no-mouse-hover"));
        assert!(has(&wifi, "--audio-bit-rate=96K"));
        assert!(has(&wifi, "--audio-buffer=60"));
    }

    #[test]
    fn test_build_scrcpy_args_ultra120_h265_uhid() {
        let cfg = ScrcpyLaunchConfig {
            preset: ScrcpyPreset::Ultra120,
            codec: ScrcpyCodec::H265,
            hwdec: ScrcpyHwDec::D3d11va,
            uhid_keyboard: true,
            uhid_gamepad: true,
            audio_mode: ScrcpyAudioMode::Duplicate,
            ..Default::default()
        };
        let args = build_scrcpy_args("SER1", "S25", false, &cfg);
        assert!(!has_prefix(&args, "--max-size="));
        assert!(has(&args, "--video-bit-rate=16M"));
        assert!(has(&args, "--max-fps=120"));
        assert!(has(&args, "--video-codec=h265"));
        assert!(has(&args, "--hwdec=d3d11va"));
        assert!(has(&args, "--keyboard=uhid"));
        assert!(has(&args, "--gamepad=uhid"));
        assert!(has(&args, "--audio-dup"));
    }

    #[test]
    fn test_build_scrcpy_args_virtual_display_flex_v52() {
        let cfg = ScrcpyLaunchConfig {
            mode: ScrcpyMode::VirtualDisplay,
            vd_flex: true,
            vd_desktop_mode: true,
            vd_keep_content_on_close: true,
            vd_start_app: "org.mozilla.firefox".to_string(),
            view_only: false,
            background_hex: Some("#090C12".to_string()),
            ..Default::default()
        };
        let args = build_scrcpy_args("SER1", "Pixel", false, &cfg);
        assert!(has(&args, "--new-display"));
        assert!(has(&args, "--flex-display"));
        assert!(!has_prefix(&args, "--max-size="));
        assert!(has(&args, "--vd-name=PhoneTaskManager"));
        assert!(has(&args, "--display-ime-policy=local"));
        assert!(has(&args, "--vd-desktop-mode"));
        assert!(has(&args, "--no-vd-destroy-content"));
        assert!(has(&args, "--start-app=org.mozilla.firefox"));
        assert!(has(&args, "--keep-active"));
        assert!(!has(&args, "--no-control"));
        assert!(has(&args, "--background-color=#090C12"));
    }

    #[test]
    fn test_build_scrcpy_args_view_only_omits_control_flags() {
        let cfg = ScrcpyLaunchConfig {
            mode: ScrcpyMode::Mirror,
            preset: ScrcpyPreset::Wifi,
            view_only: true,
            turn_screen_off: true,
            keep_active: true,
            uhid_keyboard: true,
            uhid_gamepad: true,
            ..Default::default()
        };
        let args = build_scrcpy_args("SER1", "Pixel", true, &cfg);
        assert!(has(&args, "--no-control"));
        assert!(!has(&args, "--turn-screen-off"));
        assert!(!has(&args, "--keep-active"));
        assert!(!has(&args, "--keyboard=uhid"));
        assert!(!has(&args, "--gamepad=uhid"));
        assert!(!has(&args, "--no-mouse-hover"));
    }

    #[test]
    fn test_build_scrcpy_args_camera_safety() {
        let cfg = ScrcpyLaunchConfig {
            mode: ScrcpyMode::Camera,
            camera_facing: ScrcpyCameraFacing::Back,
            camera_torch: true,
            camera_zoom: 2.0,
            audio_mode: ScrcpyAudioMode::Duplicate,
            turn_screen_off: true,
            keep_active: true,
            preset: ScrcpyPreset::Wifi,
            ..Default::default()
        };
        let args = build_scrcpy_args("SER1", "Pixel", true, &cfg);
        assert!(has(&args, "--video-source=camera"));
        assert!(has(&args, "--camera-facing=back"));
        assert!(has(&args, "--camera-torch"));
        assert!(has(&args, "--camera-zoom=2.0"));
        assert!(has(&args, "--audio-source=mic"));
        assert!(!has(&args, "--audio-dup"));
        assert!(!has(&args, "--turn-screen-off"));
        assert!(!has(&args, "--keep-active"));
        assert!(!has(&args, "--no-mouse-hover"));
        assert!(!has_prefix(&args, "--vd-"));
    }

    #[test]
    fn test_build_scrcpy_args_audio_only_with_recording() {
        let cfg = ScrcpyLaunchConfig {
            mode: ScrcpyMode::AudioOnly,
            audio_mode: ScrcpyAudioMode::Off,
            codec: ScrcpyCodec::Av1,
            hwdec: ScrcpyHwDec::D3d11va,
            record_session: true,
            record_path: Some(PathBuf::from("audio_20261226.opus")),
            always_on_top: true,
            keep_active: true,
            ..Default::default()
        };
        let args = build_scrcpy_args("192.168.1.20:5555", "Pixel", true, &cfg);
        assert!(has(&args, "--no-video"));
        assert!(has(&args, "--no-control"));
        assert!(has(&args, "--no-window"));
        assert!(has(&args, "--audio-buffer=80"));
        assert!(has(&args, "--audio-bit-rate=96K"));
        assert!(has(&args, "--record=audio_20261226.opus"));
        assert!(!has(&args, "--no-audio"));
        assert!(!has_prefix(&args, "--hwdec="));
        assert!(!has_prefix(&args, "--video-codec="));
        assert!(!has(&args, "--always-on-top"));
        assert!(!has(&args, "--keep-active"));
    }

    #[test]
    fn test_extract_scrcpy_error_summary_and_sanitize_start_app() {
        let stderr = "INFO: scrcpy 5.2\nERROR: Could not find any ADB device\nERROR: Server connection failed\n";
        assert_eq!(
            extract_scrcpy_error_summary(stderr).as_deref(),
            Some("ERROR: Could not find any ADB device | ERROR: Server connection failed")
        );
        assert_eq!(extract_scrcpy_error_summary("INFO: ok\nWARN: minor"), None);

        assert_eq!(
            sanitize_scrcpy_start_app("  com.android.settings  ").as_deref(),
            Some("com.android.settings")
        );
        assert_eq!(
            sanitize_scrcpy_start_app("+?Firefox").as_deref(),
            Some("+?Firefox")
        );
        assert_eq!(sanitize_scrcpy_start_app("com.bad;rm -rf /"), None);
        assert_eq!(sanitize_scrcpy_start_app("   "), None);
    }

    #[test]
    fn test_scrcpy_config_prefs_roundtrip() {
        let cfg = ScrcpyLaunchConfig {
            mode: ScrcpyMode::VirtualDisplay,
            preset: ScrcpyPreset::Ultra120,
            codec: ScrcpyCodec::Av1,
            hwdec: ScrcpyHwDec::D3d11va,
            audio_mode: ScrcpyAudioMode::Duplicate,
            turn_screen_off: true,
            keep_active: true,
            always_on_top: true,
            view_only: false,
            uhid_keyboard: true,
            uhid_gamepad: true,
            record_session: true,
            vd_flex: false,
            vd_desktop_mode: true,
            vd_keep_content_on_close: false,
            vd_start_app: "org.videolan.vlc".to_string(),
            camera_facing: ScrcpyCameraFacing::Front,
            camera_torch: true,
            camera_zoom: 2.5,
            background_hex: Some("#112233".to_string()),
            record_path: Some(PathBuf::from("test.mp4")),
        };
        let raw = cfg.serialize_prefs();
        assert!(!raw.contains("background_hex"));
        assert!(!raw.contains("record_path"));
        let loaded = ScrcpyLaunchConfig::deserialize_prefs(&raw);
        assert_eq!(loaded.mode, cfg.mode);
        assert_eq!(loaded.preset, cfg.preset);
        assert_eq!(loaded.codec, cfg.codec);
        assert_eq!(loaded.hwdec, cfg.hwdec);
        assert_eq!(loaded.audio_mode, cfg.audio_mode);
        assert_eq!(loaded.turn_screen_off, cfg.turn_screen_off);
        assert_eq!(loaded.keep_active, cfg.keep_active);
        assert_eq!(loaded.always_on_top, cfg.always_on_top);
        assert_eq!(loaded.uhid_keyboard, cfg.uhid_keyboard);
        assert_eq!(loaded.uhid_gamepad, cfg.uhid_gamepad);
        assert_eq!(loaded.record_session, cfg.record_session);
        assert_eq!(loaded.vd_flex, cfg.vd_flex);
        assert_eq!(loaded.vd_desktop_mode, cfg.vd_desktop_mode);
        assert_eq!(
            loaded.vd_keep_content_on_close,
            cfg.vd_keep_content_on_close
        );
        assert_eq!(loaded.vd_start_app, cfg.vd_start_app);
        assert_eq!(loaded.camera_facing, cfg.camera_facing);
        assert_eq!(loaded.camera_torch, cfg.camera_torch);
        assert!((loaded.camera_zoom - cfg.camera_zoom).abs() < 0.01);
        assert!(loaded.background_hex.is_none());
        assert!(loaded.record_path.is_none());
    }
}
