use crate::i18n::{is_en, tr};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use qrcode::{Color as QrColor, EcLevel, QrCode};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::adb::{is_protected_package, shell_quote, AdbEngine};
use crate::models::{ActionResult, InstalledAppItem, LogcatEntry};

pub fn is_split_bundle_archive(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        e.eq_ignore_ascii_case("xapk")
            || e.eq_ignore_ascii_case("apks")
            || e.eq_ignore_ascii_case("apkm")
    })
}

pub fn is_apk_or_split_package(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("apk"))
        || is_split_bundle_archive(path)
}

pub fn is_likely_split_apk_group(paths: &[PathBuf]) -> bool {
    if paths.len() <= 1 {
        return false;
    }
    let all_apk = paths.iter().all(|p| {
        p.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("apk"))
    });
    if !all_apk {
        return false;
    }
    paths.iter().any(|p| {
        let lower = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        lower == "base.apk"
            || lower.starts_with("split_")
            || lower.starts_with("split.")
            || lower.starts_with("config.")
    })
}

fn make_temp_split_dir(prefix: &str) -> Result<PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "monitortelefono_{prefix}_{}_{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).map_err(|e| {
        if is_en() {
            format!("Failed to create temporary folder: {e}")
        } else {
            format!("No se pudo crear carpeta temporal: {e}")
        }
    })?;
    Ok(dir)
}

fn extract_split_bundle(
    bundle_path: &Path,
    staging_dir: &Path,
) -> Result<(Vec<PathBuf>, Vec<(String, PathBuf)>), String> {
    let ext = bundle_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let file = File::open(bundle_path).map_err(|e| {
        if is_en() {
            format!("Failed to open package '{}': {e}", bundle_path.display())
        } else {
            format!(
                "No se pudo abrir el paquete '{}': {e}",
                bundle_path.display()
            )
        }
    })?;
    let mut archive = ZipArchive::new(file).map_err(|e| {
        if ext == "apkm" {
            if is_en() { format!(
                "Failed to read .apkm file (if it's encrypted with a proprietary APKMirror DRM, use a .apks, .xapk, or standard .apk file): {e}"
            ) } else { format!(
                "No se pudo leer el archivo .apkm (si está cifrado con DRM propietario de APKMirror, usa un paquete .apks, .xapk o .apk estándar): {e}"
            ) }
        } else {
            if is_en() { format!("The package is not a valid ZIP archive (.xapk/.apks): {e}") } else { format!("El paquete no es un archivo comprimido ZIP válido (.xapk/.apks): {e}") }
        }
    })?;

    let mut apk_files: Vec<PathBuf> = Vec::new();
    let mut obb_files: Vec<(String, PathBuf)> = Vec::new();
    let mut used_names: HashSet<String> = HashSet::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| {
            if is_en() {
                format!("Error reading entry #{i} of the package: {e}")
            } else {
                format!("Error leyendo entrada #{i} del paquete: {e}")
            }
        })?;
        if entry.is_dir() {
            continue;
        }
        let Some(rel_path) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let rel_norm = rel_path.to_string_lossy().replace('\\', "/");
        let entry_ext = rel_path.extension().and_then(|e| e.to_str()).unwrap_or("");

        if entry_ext.eq_ignore_ascii_case("apk") {
            let raw_fname = rel_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("split.apk");
            let mut safe_fname = raw_fname.replace(['/', '\\', ':'], "_");
            if !used_names.insert(safe_fname.to_ascii_lowercase()) {
                safe_fname = format!("{i}_{safe_fname}");
                used_names.insert(safe_fname.to_ascii_lowercase());
            }
            let out_apk = staging_dir.join(&safe_fname);
            let mut out_f = File::create(&out_apk).map_err(|e| {
                if is_en() {
                    format!("Failed to extract '{safe_fname}': {e}")
                } else {
                    format!("No se pudo extraer '{safe_fname}': {e}")
                }
            })?;
            io::copy(&mut entry, &mut out_f)
                .map_err(|e| format!("Error extrayendo '{safe_fname}': {e}"))?;
            apk_files.push(out_apk);
        } else if entry_ext.eq_ignore_ascii_case("obb") {
            let obb_rel = if let Some(idx) = rel_norm.to_ascii_lowercase().find("android/obb/") {
                rel_norm[idx + "android/obb/".len()..].to_string()
            } else {
                continue;
            };
            if obb_rel.is_empty() || obb_rel.contains("..") {
                continue;
            }
            let out_obb = staging_dir.join("obb").join(&obb_rel);
            if let Some(parent) = out_obb.parent() {
                fs::create_dir_all(parent).map_err(|e| {
                    if is_en() {
                        format!("Failed to create OBB temporary folder: {e}")
                    } else {
                        format!("Error creando carpeta temporal OBB: {e}")
                    }
                })?;
            }
            let mut out_f =
                File::create(&out_obb).map_err(|e| format!("Error creando OBB temporal: {e}"))?;
            io::copy(&mut entry, &mut out_f).map_err(|e| {
                if is_en() {
                    format!("Failed to extract OBB data: {e}")
                } else {
                    format!("Error extrayendo datos OBB: {e}")
                }
            })?;
            obb_files.push((obb_rel, out_obb));
        }
    }

    if apk_files.is_empty() {
        return Err(tr(
            "The package does not contain any installable .apk files inside.",
            "El paquete no contiene ningún archivo .apk instalable en su interior.",
        )
        .to_string());
    }

    apk_files.sort_by(|a, b| {
        let an = a
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let bn = b
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let a_base = an == "base.apk";
        let b_base = bn == "base.apk";
        b_base.cmp(&a_base).then_with(|| an.cmp(&bn))
    });

    Ok((apk_files, obb_files))
}

fn pack_apks_bundle(apk_files: &[PathBuf], out_apks_path: &Path) -> Result<u64, String> {
    let out_file = File::create(out_apks_path).map_err(|e| {
        if is_en() {
            format!("Failed to create .apks package: {e}")
        } else {
            format!("No se pudo crear paquete .apks: {e}")
        }
    })?;
    let mut zip = ZipWriter::new(out_file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    for (idx, apk) in apk_files.iter().enumerate() {
        let entry_name = apk
            .file_name()
            .and_then(|s| s.to_str())
            .map(str::to_string)
            .unwrap_or_else(|| format!("split_{idx}.apk"));
        zip.start_file(&entry_name, opts).map_err(|e| {
            if is_en() {
                format!("Failed to add '{entry_name}' to the .apks package: {e}")
            } else {
                format!("Error agregando '{entry_name}' al paquete .apks: {e}")
            }
        })?;
        let mut src = File::open(apk).map_err(|e| {
            if is_en() {
                format!("Failed to read '{entry_name}': {e}")
            } else {
                format!("No se pudo leer '{entry_name}': {e}")
            }
        })?;
        io::copy(&mut src, &mut zip)
            .map_err(|e| format!("Error empaquetando '{entry_name}': {e}"))?;
    }

    let finished = zip.finish().map_err(|e| {
        if is_en() {
            format!("Failed to close .apks package: {e}")
        } else {
            format!("Error cerrando paquete .apks: {e}")
        }
    })?;
    drop(finished);
    out_apks_path.metadata().map(|m| m.len()).map_err(|e| {
        if is_en() {
            format!("Failed to verify .apks package size: {e}")
        } else {
            format!("No se pudo verificar tamaño del paquete .apks: {e}")
        }
    })
}

pub fn generate_adb_qr_session(seed: u64) -> Option<(String, String, usize, Vec<bool>)> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15);
    let mut x = nanos ^ seed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;

    let service_name = format!("studio-{:08x}", (x & 0xFFFF_FFFF) as u32);
    let pass_num = ((x >> 32) % 90_000_000) + 10_000_000;
    let password = format!("{pass_num:08}");
    let payload = format!("WIFI:T:ADB;S:{service_name};P:{password};;");

    let code = QrCode::with_error_correction_level(payload.as_bytes(), EcLevel::M).ok()?;
    let width = code.width();
    let modules: Vec<bool> = code
        .to_colors()
        .into_iter()
        .map(|c| c == QrColor::Dark)
        .collect();
    Some((service_name, password, width, modules))
}

pub fn parse_mdns_pairing_addr(mdns_out: &str, expected_service: &str) -> Option<String> {
    let extract_addr = |line: &str| -> Option<String> {
        line.split_whitespace()
            .rev()
            .find(|tok| tok.contains(':') && tok.chars().next().is_some_and(|c| c.is_ascii_digit()))
            .map(str::to_string)
    };
    for line in mdns_out.lines() {
        if line.contains("_adb-tls-pairing._tcp") && line.contains(expected_service) {
            if let Some(addr) = extract_addr(line) {
                return Some(addr);
            }
        }
    }
    for line in mdns_out.lines() {
        if line.contains("_adb-tls-pairing._tcp") {
            if let Some(addr) = extract_addr(line) {
                return Some(addr);
            }
        }
    }
    None
}

pub fn parse_gpu_and_fps(
    gpu_sec: &str,
    fps_sec: &str,
) -> (Option<f64>, Option<u32>, String, Option<f64>) {
    let mut load_pct: Option<f64> = None;
    let mut freq_mhz: Option<u32> = None;
    let mut model = String::new();
    let mut fps: Option<f64> = None;

    for line in gpu_sec.lines() {
        let Some((k_raw, v_raw)) = line.split_once('=') else {
            continue;
        };
        let key = k_raw.trim();
        let val = v_raw.trim();
        if val.is_empty() {
            continue;
        }
        if key.ends_with("gpu_busy")
            || key.ends_with("gpu_busy_percentage")
            || key.ends_with("gpu_loading")
            || key.ends_with("gpu_utilization")
            || key.ends_with("utilization")
            || key.ends_with("/load")
        {
            // Soporta "14 %", "24 0 76" (MediaTek GED) y "35@550000000Hz" (Mali/Unisoc devfreq)
            let before_at = val.split('@').next().unwrap_or(val);
            let cleaned = before_at.trim_end_matches('%').trim();
            if let Some(tok) = cleaned.split_whitespace().next() {
                if let Ok(v) = tok.trim_end_matches('%').parse::<f64>() {
                    if load_pct.is_none() || key.ends_with("gpu_busy") {
                        load_pct = Some(((v * 10.0).round() / 10.0).clamp(0.0, 100.0));
                    }
                }
            }
            if freq_mhz.is_none() {
                if let Some((_, hz_part)) = val.split_once('@') {
                    let num_s = hz_part.trim_end_matches("Hz").trim();
                    if let Ok(v) = num_s.parse::<u64>() {
                        let mhz = if v > 10_000_000 {
                            (v / 1_000_000) as u32
                        } else if v > 10_000 {
                            (v / 1_000) as u32
                        } else {
                            v as u32
                        };
                        if mhz > 0 {
                            freq_mhz = Some(mhz);
                        }
                    }
                }
            }
        } else if key.ends_with("gpubusy") && load_pct.is_none() {
            let mut it = val.split_whitespace();
            if let (Some(b_s), Some(t_s)) = (it.next(), it.next()) {
                if let (Ok(busy), Ok(total)) = (b_s.parse::<u64>(), t_s.parse::<u64>()) {
                    if total > 0 {
                        let pct = (busy as f64 * 100.0) / total as f64;
                        load_pct = Some(((pct * 10.0).round() / 10.0).clamp(0.0, 100.0));
                    } else {
                        load_pct = Some(0.0);
                    }
                }
            }
        } else if key.ends_with("gpu_clock")
            || key.ends_with("gpuclk")
            || key.ends_with("cur_freq")
            || key.ends_with("current_freqency")
        {
            if let Some(tok) = val.split_whitespace().next() {
                if let Ok(v) = tok.parse::<u64>() {
                    let mhz = if v > 10_000_000 {
                        (v / 1_000_000) as u32
                    } else if v > 10_000 {
                        (v / 1_000) as u32
                    } else {
                        v as u32
                    };
                    if mhz > 0 && freq_mhz.is_none() {
                        freq_mhz = Some(mhz);
                    }
                }
            }
        } else if key.ends_with("gpu_model") && model.is_empty() {
            model = val.to_string();
        }
    }

    for raw_ln in fps_sec.lines() {
        let ln = raw_ln.trim();
        if ln.is_empty() {
            continue;
        }
        if let Some(idx) = ln.find("fps:").or_else(|| ln.find("fps=")) {
            let after = &ln[idx + 4..];
            if let Some(tok) = after.split_whitespace().next() {
                if let Ok(v) = tok.trim_end_matches(',').parse::<f64>() {
                    if (1.0..=360.0).contains(&v) {
                        fps = Some((v * 10.0).round() / 10.0);
                        break;
                    }
                }
            }
        } else if let Some(tok) = ln.split_whitespace().next() {
            if let Ok(ns) = tok.parse::<u64>() {
                if (2_000_000..=50_000_000).contains(&ns) {
                    let calc = 1_000_000_000.0 / ns as f64;
                    fps = Some((calc * 10.0).round() / 10.0);
                    break;
                }
            }
        }
    }

    (load_pct, freq_mhz, model, fps)
}

fn friendly_pkg_title(pkg: &str) -> String {
    let segs: Vec<&str> = pkg.split('.').filter(|s| !s.is_empty()).collect();
    let generic = [
        "android", "app", "apps", "client", "mobile", "global", "lite", "pro", "free", "main", "ui",
    ];
    let chosen = segs
        .iter()
        .rev()
        .copied()
        .find(|s| s.len() > 2 && !generic.contains(&s.to_ascii_lowercase().as_str()))
        .or_else(|| segs.last().copied())
        .unwrap_or(pkg);

    let mut out = String::with_capacity(chosen.len() + 4);
    for (i, part) in chosen
        .split(['_', '-'])
        .filter(|p| !p.is_empty())
        .enumerate()
    {
        if i > 0 {
            out.push(' ');
        }
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            for up in first.to_uppercase() {
                out.push(up);
            }
            out.push_str(chars.as_str());
        }
    }
    if out.is_empty() {
        pkg.to_string()
    } else {
        out
    }
}

fn parse_logcat_time_line(line: &str) -> Option<LogcatEntry> {
    let trimmed = line.trim_end_matches('\r');
    if trimmed.len() < 22 || trimmed.starts_with("---------") {
        return None;
    }
    let bytes = trimmed.as_bytes();
    // Formato `-v time`: "MM-DD HH:MM:SS.mmm L/Tag( 1234): mensaje"
    if bytes.get(2) == Some(&b'-') && bytes.get(5) == Some(&b' ') && bytes.get(18) == Some(&b' ') {
        let timestamp = trimmed[..18].to_string();
        let rest = trimmed[19..].trim_start();
        let mut chars = rest.chars();
        let level = chars.next()?;
        if chars.next() != Some('/') {
            return None;
        }
        let after_slash = chars.as_str();
        let (head, msg_raw) = after_slash.split_once("): ")?;
        let paren_idx = head.rfind('(')?;
        let tag = head[..paren_idx].trim().to_string();
        let pid = head[paren_idx + 1..].trim().to_string();
        let message = msg_raw.to_string();
        let is_crash = level == 'F'
            || message.contains("FATAL EXCEPTION")
            || message.contains("ANR in ")
            || message.contains("SIGSEGV")
            || message.contains("SIGABRT")
            || message.contains("has died")
            || tag.eq_ignore_ascii_case("DEBUG")
            || tag.eq_ignore_ascii_case("libc");
        return Some(LogcatEntry {
            timestamp,
            pid,
            level,
            tag,
            message,
            is_crash,
        });
    }
    None
}

impl AdbEngine {
    pub fn try_complete_qr_pair_and_connect(
        &self,
        pair_addr: &str,
        password: &str,
        prior_serials: &HashSet<String>,
    ) -> Result<String, String> {
        let (code, out) = self.run_adb(&["pair", pair_addr, password], None, 15_000);
        let low = out.to_ascii_lowercase();
        if code != 0 || (!low.contains("successfully paired") && !low.contains("paired")) {
            return Err(if out.trim().is_empty() {
                if is_en() {
                    format!("Failed to complete TLS handshake with {pair_addr}.")
                } else {
                    format!("No se pudo completar el handshake TLS con {pair_addr}.")
                }
            } else {
                out.trim().to_string()
            });
        }

        let paired_ip = pair_addr.split(':').next().unwrap_or("").trim();
        for _ in 0..12 {
            if let Some(conn_addr) = self.discover_mdns_connect_addr(pair_addr) {
                let c_res = self.connect_wireless(&conn_addr);
                if c_res.ok {
                    return Ok(conn_addr);
                }
            }
            let devs = self.list_devices();
            if let Some(found) = devs.iter().find(|d| {
                d.state == "device"
                    && (!prior_serials.contains(&d.serial)
                        || (!paired_ip.is_empty() && d.serial.starts_with(paired_ip))
                        || d.serial.contains("_adb-tls-connect._tcp"))
            }) {
                self.set_serial(Some(found.serial.clone()));
                return Ok(found.label.clone());
            }
            thread::sleep(Duration::from_millis(550));
        }

        Ok(format!("{pair_addr} (vinculado)"))
    }

    pub fn discover_mdns_connect_addr(&self, hint_ip_port: &str) -> Option<String> {
        let hint_ip = hint_ip_port.trim().split(':').next().unwrap_or("").trim();
        let (code, out) = self.run_adb(&["mdns", "services"], None, 4500);
        if code != 0 {
            return None;
        }
        let mut fallback: Option<String> = None;
        for line in out.lines() {
            if !line.contains("_adb-tls-connect._tcp") && !line.contains("_adb._tcp") {
                continue;
            }
            for tok in line.split_whitespace().rev() {
                if tok.contains(':') && tok.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                    if !hint_ip.is_empty() && tok.starts_with(hint_ip) {
                        return Some(tok.to_string());
                    }
                    if fallback.is_none() {
                        fallback = Some(tok.to_string());
                    }
                }
            }
        }
        fallback
    }

    pub fn pair_and_connect_wireless(
        &self,
        pair_addr: &str,
        pair_code: &str,
        connect_addr: &str,
    ) -> ActionResult {
        let p_addr = pair_addr.trim();
        let p_code = pair_code.trim();
        if p_addr.is_empty() || !p_addr.contains(':') {
            return ActionResult::err(tr(
                "Enter the IP:Port to connect (e.g. 192.168.1.50:39123).",
                "Ingresa el IP:Puerto de vinculación (ej. 192.168.1.50:39123).",
            ));
        }
        if p_code.is_empty() {
            return ActionResult::err(tr(
                "Enter the 6-digit Wi-Fi code that appears on the phone.",
                "Ingresa el código Wi-Fi de 6 dígitos que muestra el teléfono.",
            ));
        }

        let (code, out) = self.run_adb(&["pair", p_addr, p_code], None, 16_000);
        let low = out.to_ascii_lowercase();
        let paired_ok =
            code == 0 && (low.contains("successfully paired") || low.contains("paired"));
        if !paired_ok {
            let msg = if out.trim().is_empty() {
                if is_en() {
                    format!(
                        "Failed to connect to {p_addr}. Make sure the code window is still open."
                    )
                } else {
                    format!("No se pudo vincular con {p_addr}. Verifica que la ventana del código siga abierta.")
                }
            } else {
                if is_en() {
                    format!("Connection failed: {}", out.trim())
                } else {
                    format!("Error al vincular: {}", out.trim())
                }
            };
            return ActionResult::err(msg);
        }

        let target_opt = if !connect_addr.trim().is_empty() {
            Some(connect_addr.trim().to_string())
        } else {
            self.discover_mdns_connect_addr(p_addr)
        };

        if let Some(conn_target) = target_opt {
            let conn_res = self.connect_wireless(&conn_target);
            if conn_res.ok {
                ActionResult::ok(if is_en() {
                    format!("✅ Connected and connected wirelessly to {conn_target} (Android 11+).")
                } else {
                    format!("✅ Vinculado y conectado sin cables a {conn_target} (Android 11+).")
                })
            } else {
                ActionResult::ok(if is_en() {
                    format!(
                    "✅ Successfully connected to {p_addr}. Enter the main debugging port and click Connect IP ({})",
                    conn_res.message
                )
                } else {
                    format!(
                    "✅ Vinculado con éxito a {p_addr}. Ingresa el puerto principal de Depuración inalámbrica y pulsa Conectar IP ({})",
                    conn_res.message
                )
                })
            }
        } else {
            ActionResult::ok(if is_en() {
                format!(
                "✅ Successfully connected to {p_addr}. Now write the IP:Port of 'Debugging over Wi-Fi' in the top bar and click Connect IP."
            )
            } else {
                format!(
                "✅ Vinculado con éxito a {p_addr}. Ahora escribe el IP:Puerto de 'Depuración inalámbrica' en la barra superior y pulsa Conectar IP."
            )
            })
        }
    }

    pub fn list_installed_apps(&self) -> (bool, Vec<InstalledAppItem>, String) {
        let Some(serial) = self.ensure_serial_pub() else {
            return (
                false,
                Vec::new(),
                tr("No phone connected.", "No hay teléfono conectado.").to_string(),
            );
        };

        let script = "\
echo '=== DIS ==='; pm list packages -d 2>/dev/null; \
echo '=== USR ==='; pm list packages -3 2>/dev/null; \
echo '=== ALL ==='; pm list packages -f 2>/dev/null";

        let (code, out) = self.run_adb(&["shell", script], Some(&serial), 18_000);
        if code != 0 && out.trim().is_empty() {
            return (
                false,
                Vec::new(),
                tr(
                    "Failed to query the list of installed packages.",
                    "No se pudo consultar la lista de paquetes instalados.",
                )
                .to_string(),
            );
        }

        let mut disabled_set: HashSet<String> = HashSet::new();
        let mut user_set: HashSet<String> = HashSet::new();
        let mut items: Vec<InstalledAppItem> = Vec::new();
        let mut mode = 0u8; // 1=DIS, 2=USR, 3=ALL

        for raw in out.lines() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            match line {
                "=== DIS ===" => {
                    mode = 1;
                    continue;
                }
                "=== USR ===" => {
                    mode = 2;
                    continue;
                }
                "=== ALL ===" => {
                    mode = 3;
                    continue;
                }
                _ => {}
            }

            let Some(rest) = line.strip_prefix("package:") else {
                continue;
            };
            match mode {
                1 => {
                    disabled_set.insert(rest.trim().to_string());
                }
                2 => {
                    user_set.insert(rest.trim().to_string());
                }
                3 => {
                    let (apk_path, pkg) = if let Some(eq_idx) = rest.rfind('=') {
                        (rest[..eq_idx].trim(), rest[eq_idx + 1..].trim())
                    } else {
                        ("", rest.trim())
                    };
                    if pkg.is_empty() {
                        continue;
                    }
                    let is_system = !user_set.contains(pkg)
                        && (apk_path.starts_with("/system")
                            || apk_path.starts_with("/product")
                            || apk_path.starts_with("/vendor")
                            || apk_path.starts_with("/apex")
                            || apk_path.starts_with("/system_ext")
                            || !user_set.is_empty());
                    let enabled = !disabled_set.contains(pkg);
                    let protected = is_protected_package(pkg);
                    items.push(InstalledAppItem {
                        friendly_name: friendly_pkg_title(pkg),
                        package: pkg.to_string(),
                        apk_path: apk_path.to_string(),
                        is_system,
                        enabled,
                        protected,
                    });
                }
                _ => {}
            }
        }

        items.sort_by(|a, b| {
            a.is_system
                .cmp(&b.is_system)
                .then_with(|| {
                    a.friendly_name
                        .to_ascii_lowercase()
                        .cmp(&b.friendly_name.to_ascii_lowercase())
                })
                .then_with(|| a.package.cmp(&b.package))
        });

        let usr_cnt = items.iter().filter(|i| !i.is_system).count();
        let sys_cnt = items.len().saturating_sub(usr_cnt);
        (
            true,
            items,
            if is_en() {
                format!("Packages loaded: {usr_cnt} user · {sys_cnt} system.")
            } else {
                format!("Paquetes cargados: {usr_cnt} de usuario · {sys_cnt} de sistema.")
            },
        )
    }

    pub fn install_multiple_apks(
        &self,
        apk_paths: &[PathBuf],
        bundle_label: &str,
        smart_mode: bool,
    ) -> ActionResult {
        if apk_paths.is_empty() {
            return ActionResult::err(tr(
                "No APK files to install.",
                "No se encontraron archivos APK para instalar.",
            ));
        }
        if apk_paths.len() == 1 {
            return self.install_apk_with_mode(&apk_paths[0], smart_mode);
        }
        let Some(serial) = self.ensure_serial_pub() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };

        let mut ordered = apk_paths.to_vec();
        ordered.sort_by(|a, b| {
            let an = a
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let bn = b
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            (bn == "base.apk")
                .cmp(&(an == "base.apk"))
                .then_with(|| an.cmp(&bn))
        });

        let path_strings: Vec<String> = ordered
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect();
        let n = path_strings.len();

        if smart_mode {
            let mut args: Vec<&str> = Vec::with_capacity(5 + n);
            args.extend_from_slice(&["install-multiple", "-r", "-d", "-g"]);
            for s in &path_strings {
                args.push(s.as_str());
            }
            let (code, out) = self.run_adb(&args, Some(&serial), 240_000);
            if code == 0 && out.to_ascii_lowercase().contains("success") {
                return ActionResult::ok(format!(
                    "📦 Split APKs '{bundle_label}' ({n} partes) instalados en modo inteligente."
                ));
            }

            let mut fb_args: Vec<&str> = Vec::with_capacity(3 + n);
            fb_args.extend_from_slice(&["install-multiple", "-r"]);
            for s in &path_strings {
                fb_args.push(s.as_str());
            }
            let (fb_code, fb_out) = self.run_adb(&fb_args, Some(&serial), 240_000);
            if fb_code == 0 && fb_out.to_ascii_lowercase().contains("success") {
                return ActionResult::ok(if is_en() {
                    format!(
                    "📦 Split APKs '{bundle_label}' ({n} parts) installed (fallback secure without -g)."
                )
                } else {
                    format!(
                    "📦 Split APKs '{bundle_label}' ({n} partes) instalados (fallback seguro sin -g)."
                )
                });
            }
            ActionResult::err(if is_en() {
                format!(
                    "Failed to install Split APKs '{bundle_label}': {}",
                    fb_out.trim()
                )
            } else {
                format!(
                    "Fallo al instalar Split APKs '{bundle_label}': {}",
                    fb_out.trim()
                )
            })
        } else {
            let mut args: Vec<&str> = Vec::with_capacity(3 + n);
            args.extend_from_slice(&["install-multiple", "-r"]);
            for s in &path_strings {
                args.push(s.as_str());
            }
            let (code, out) = self.run_adb(&args, Some(&serial), 240_000);
            if code == 0 && out.to_ascii_lowercase().contains("success") {
                ActionResult::ok(format!(
                    "📦 Split APKs '{bundle_label}' ({n} partes) instalados correctamente."
                ))
            } else {
                ActionResult::err(if is_en() {
                    format!(
                        "Failed to install Split APKs '{bundle_label}': {}",
                        out.trim()
                    )
                } else {
                    format!(
                        "Fallo al instalar Split APKs '{bundle_label}': {}",
                        out.trim()
                    )
                })
            }
        }
    }

    pub fn install_split_bundle_with_mode(
        &self,
        bundle_path: &Path,
        smart_mode: bool,
    ) -> ActionResult {
        let Some(serial) = self.ensure_serial_pub() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };
        let fname = bundle_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("paquete.apks");
        let staging_dir = match make_temp_split_dir("split_in") {
            Ok(d) => d,
            Err(e) => return ActionResult::err(e),
        };

        let result = match extract_split_bundle(bundle_path, &staging_dir) {
            Ok((apk_files, obb_files)) => {
                let mut res = if apk_files.len() == 1 {
                    let single = self.install_apk_with_mode(&apk_files[0], smart_mode);
                    if single.ok {
                        ActionResult::ok(if is_en() {
                            format!("📦 Package '{fname}' (1 internal APK) installed successfully.")
                        } else {
                            format!("📦 Paquete '{fname}' (1 APK interno) instalado correctamente.")
                        })
                    } else {
                        single
                    }
                } else {
                    self.install_multiple_apks(&apk_files, fname, smart_mode)
                };

                if res.ok && !obb_files.is_empty() {
                    let mut obb_ok = 0usize;
                    for (rel_obb, local_obb) in &obb_files {
                        let remote_obb =
                            format!("/sdcard/Android/obb/{}", rel_obb.trim_start_matches('/'));
                        if let Some((remote_dir, _)) = remote_obb.rsplit_once('/') {
                            let mkdir_cmd = format!("mkdir -p {}", shell_quote(remote_dir));
                            let _ = self.run_adb(&["shell", &mkdir_cmd], Some(&serial), 8_000);
                        }
                        let local_s = local_obb.to_string_lossy().to_string();
                        let (p_code, _) =
                            self.run_adb(&["push", &local_s, &remote_obb], Some(&serial), 240_000);
                        if p_code == 0 {
                            obb_ok += 1;
                        }
                    }
                    if obb_ok > 0 {
                        res.message.push_str(
                            &(if is_en() {
                                format!(" (+{obb_ok} file(s) OBB copied(s))")
                            } else {
                                format!(" (+{obb_ok} archivo(s) OBB copiado(s))")
                            }),
                        );
                    }
                }
                res
            }
            Err(e) => ActionResult::err(e),
        };

        let _ = fs::remove_dir_all(&staging_dir);
        result
    }

    pub fn install_packages_batch(&self, paths: &[PathBuf], smart_mode: bool) -> ActionResult {
        if paths.is_empty() {
            return ActionResult::err(tr(
                "No package selected for installation.",
                "No se seleccionó ningún paquete para instalar.",
            ));
        }
        if paths.len() == 1 {
            return self.install_apk_with_mode(&paths[0], smart_mode);
        }
        if is_likely_split_apk_group(paths) {
            let label = paths
                .iter()
                .find_map(|p| {
                    let n = p.file_name()?.to_str()?;
                    if n.eq_ignore_ascii_case("base.apk") {
                        p.parent()
                            .and_then(|d| d.file_name())
                            .and_then(|s| s.to_str())
                            .map(str::to_string)
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| "base + splits".to_string());
            return self.install_multiple_apks(paths, &label, smart_mode);
        }

        let mut ok_all = true;
        let mut notes = Vec::with_capacity(paths.len());
        for p in paths {
            let r = self.install_apk_with_mode(p, smart_mode);
            if !r.ok {
                ok_all = false;
            }
            notes.push(r.message);
        }
        let summary = notes.join(" · ");
        if ok_all {
            ActionResult::ok(summary)
        } else {
            ActionResult::err(summary)
        }
    }

    pub fn backup_apk_to_pc(&self, package: &str, dest_dir: &Path) -> ActionResult {
        let Some(serial) = self.ensure_serial_pub() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };
        let pkg = package.trim();
        if pkg.is_empty() {
            return ActionResult::err(tr("Invalid package.", "Paquete inválido."));
        }
        let (code, out) = self.run_adb(&["shell", &format!("pm path {pkg}")], Some(&serial), 8000);
        if code != 0 {
            return ActionResult::err(if is_en() {
                format!("Failed to locate the APK of {pkg}: {}", out.trim())
            } else {
                format!("No se pudo localizar el APK de {pkg}: {}", out.trim())
            });
        }
        let remote_apks: Vec<&str> = out
            .lines()
            .map(str::trim)
            .filter_map(|l| l.strip_prefix("package:"))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if remote_apks.is_empty() {
            return ActionResult::err(if is_en() {
                format!("The system did not report the APK path for {pkg}.")
            } else {
                format!("El sistema no reportó ruta APK para {pkg}.")
            });
        }

        let _ = fs::create_dir_all(dest_dir);
        let safe_name = pkg.replace(['/', '\\', ':'], "_");

        if remote_apks.len() == 1 {
            let local_file = dest_dir.join(format!("{safe_name}.apk"));
            let local_str = local_file.to_string_lossy().to_string();
            let (p_code, p_out) = self.run_adb(
                &["pull", remote_apks[0], &local_str],
                Some(&serial),
                120_000,
            );
            return if p_code == 0 && local_file.exists() {
                let mb = local_file
                    .metadata()
                    .map(|m| m.len() as f64 / (1024.0 * 1024.0))
                    .unwrap_or(0.0);
                ActionResult::ok_with_path(
                    if is_en() {
                        format!("💾 APK extracted: {safe_name}.apk ({mb:.1} MB)")
                    } else {
                        format!("💾 APK extraído: {safe_name}.apk ({mb:.1} MB)")
                    },
                    dest_dir.to_string_lossy().to_string(),
                )
            } else {
                ActionResult::err(if is_en() {
                    format!("Failed to extract APK: {}", p_out.trim())
                } else {
                    format!("Fallo al extraer APK: {}", p_out.trim())
                })
            };
        }

        // App compuesta por múltiples Split APKs (base.apk + split_config.*.apk) -> empaquetar en .apks
        let staging_dir = match make_temp_split_dir("split_bak") {
            Ok(d) => d,
            Err(e) => return ActionResult::err(e),
        };
        let mut pulled_files: Vec<PathBuf> = Vec::with_capacity(remote_apks.len());
        let mut used_names: HashSet<String> = HashSet::new();

        for (idx, r_apk) in remote_apks.iter().enumerate() {
            let raw_name = r_apk.rsplit('/').next().unwrap_or("split.apk");
            let mut clean_name = raw_name.replace(['/', '\\', ':'], "_");
            if !clean_name.to_ascii_lowercase().ends_with(".apk") {
                clean_name.push_str(".apk");
            }
            if !used_names.insert(clean_name.to_ascii_lowercase()) {
                clean_name = format!("split_{idx}_{clean_name}");
                used_names.insert(clean_name.to_ascii_lowercase());
            }
            let local_part = staging_dir.join(&clean_name);
            let local_str = local_part.to_string_lossy().to_string();
            let (p_code, p_out) =
                self.run_adb(&["pull", r_apk, &local_str], Some(&serial), 120_000);
            if p_code != 0 || !local_part.exists() {
                let _ = fs::remove_dir_all(&staging_dir);
                return ActionResult::err(if is_en() {
                    format!(
                        "Failed to extract split '{clean_name}' from {pkg}: {}",
                        p_out.trim()
                    )
                } else {
                    format!(
                        "Fallo extrayendo split '{clean_name}' de {pkg}: {}",
                        p_out.trim()
                    )
                });
            }
            pulled_files.push(local_part);
        }

        let out_apks = dest_dir.join(format!("{safe_name}.apks"));
        let pack_res = pack_apks_bundle(&pulled_files, &out_apks);
        let _ = fs::remove_dir_all(&staging_dir);

        match pack_res {
            Ok(bytes) => {
                let mb = bytes as f64 / (1024.0 * 1024.0);
                ActionResult::ok_with_path(
                    format!(
                        "💾 Split APKs respaldados ({} partes): {safe_name}.apks ({mb:.1} MB)",
                        remote_apks.len()
                    ),
                    dest_dir.to_string_lossy().to_string(),
                )
            }
            Err(e) => ActionResult::err(e),
        }
    }

    pub fn launch_app_package(&self, package: &str) -> ActionResult {
        let Some(serial) = self.ensure_serial_pub() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };
        let cmd = format!(
            "monkey -p {} -c android.intent.category.LAUNCHER 1 >/dev/null 2>&1",
            package.trim()
        );
        let (code, _) = self.run_adb(&["shell", &cmd], Some(&serial), 6000);
        if code == 0 {
            ActionResult::ok(if is_en() {
                format!("▶ Application '{}' opened on the phone.", package.trim())
            } else {
                format!("▶ Aplicación '{}' abierta en el teléfono.", package.trim())
            })
        } else {
            ActionResult::err(if is_en() {
                format!(
                    "Failed to start '{}' (it may be a service without a main screen).",
                    package.trim()
                )
            } else {
                format!(
                    "No se pudo iniciar '{}' (puede ser un servicio sin pantalla principal).",
                    package.trim()
                )
            })
        }
    }

    pub fn set_package_enabled(&self, package: &str, enable: bool) -> ActionResult {
        let Some(serial) = self.ensure_serial_pub() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };
        let pkg = package.trim();
        if !enable && is_protected_package(pkg) {
            return ActionResult::err(if is_en() {
                format!(
                "🛡 Critical package protected ({pkg}): it is not allowed to disable it for security."
            )
            } else {
                format!(
                "🛡 Paquete crítico protegido ({pkg}): no se permite deshabilitarlo por seguridad."
            )
            });
        }
        let cmd = if enable {
            format!("pm enable {pkg}")
        } else {
            format!("pm disable-user --user 0 {pkg}")
        };
        let (code, out) = self.run_adb(&["shell", &cmd], Some(&serial), 10_000);
        if code == 0 {
            ActionResult::ok(if enable {
                if is_en() {
                    format!("✅ Package '{pkg}' enabled.")
                } else {
                    format!("✅ Paquete '{pkg}' habilitado.")
                }
            } else {
                if is_en() {
                    format!("⏸ Package '{pkg}' disabled reversibly.")
                } else {
                    format!("⏸ Paquete '{pkg}' deshabilitado de forma reversible.")
                }
            })
        } else {
            ActionResult::err(if is_en() {
                format!("Failed to change state of {pkg}: {}", out.trim())
            } else {
                format!("No se pudo cambiar estado de {pkg}: {}", out.trim())
            })
        }
    }

    pub fn uninstall_package_user0(&self, package: &str) -> ActionResult {
        let Some(serial) = self.ensure_serial_pub() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };
        let pkg = package.trim();
        if is_protected_package(pkg) {
            return ActionResult::err(if is_en() {
                format!("🛡 Critical system package ({pkg}): blocked against uninstallation.")
            } else {
                format!("🛡 Paquete crítico del sistema ({pkg}): bloqueado contra desinstalación.")
            });
        }
        let (code, out) = self.run_adb(
            &["shell", &format!("pm uninstall --user 0 {pkg}")],
            Some(&serial),
            20_000,
        );
        if code == 0 && out.to_ascii_lowercase().contains("success") {
            ActionResult::ok(if is_en() {
                format!("🗑 Application '{pkg}' uninstalled for the current user.")
            } else {
                format!("🗑 Aplicación '{pkg}' desinstalada para el usuario actual.")
            })
        } else {
            ActionResult::err(if is_en() {
                format!("Failed to uninstall {pkg}: {}", out.trim())
            } else {
                format!("No se pudo desinstalar {pkg}: {}", out.trim())
            })
        }
    }

    pub fn fetch_logcat_snapshot(
        &self,
        max_lines: usize,
        crashes_only: bool,
    ) -> (bool, Vec<LogcatEntry>, usize, String) {
        let Some(serial) = self.ensure_serial_pub() else {
            return (
                false,
                Vec::new(),
                0,
                tr("No phone connected.", "No hay teléfono conectado.").to_string(),
            );
        };
        let cap = max_lines.clamp(100, 1500);
        let cmd = if crashes_only {
            format!(
                "logcat -b crash -d -v time -t {cap} 2>/dev/null; logcat -d -v time -t {cap} *:E 2>/dev/null"
            )
        } else {
            format!("logcat -d -v time -t {cap} 2>/dev/null")
        };

        let (code, out) = self.run_adb(&["shell", &cmd], Some(&serial), 12_000);
        if code != 0 && out.trim().is_empty() {
            return (
                false,
                Vec::new(),
                0,
                tr(
                    "Failed to read logcat buffer.",
                    "No se pudo leer el buffer de logcat.",
                )
                .to_string(),
            );
        }

        let mut entries: Vec<LogcatEntry> = Vec::with_capacity(cap.min(600));
        let mut crash_count = 0usize;
        for line in out.lines() {
            if let Some(entry) = parse_logcat_time_line(line) {
                if entry.is_crash {
                    crash_count += 1;
                }
                entries.push(entry);
            } else if let Some(last) = entries.last_mut() {
                let extra = line.trim();
                if !extra.is_empty() && !extra.starts_with("---------") && last.message.len() < 420
                {
                    last.message.push_str(" | ");
                    last.message.push_str(extra);
                    if extra.contains("FATAL EXCEPTION") || extra.contains("ANR in ") {
                        if !last.is_crash {
                            last.is_crash = true;
                            crash_count += 1;
                        }
                    }
                }
            }
        }

        let msg = if is_en() {
            format!(
                "Updated logcat: {} events read · {} critical/crash alerts.",
                entries.len(),
                crash_count
            )
        } else {
            format!(
                "Logcat actualizado: {} eventos leídos · {} alertas críticas/crashes.",
                entries.len(),
                crash_count
            )
        };
        (true, entries, crash_count, msg)
    }

    pub fn clear_logcat_buffer(&self) -> ActionResult {
        let Some(serial) = self.ensure_serial_pub() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };
        let (code, out) = self.run_adb(&["logcat", "-c"], Some(&serial), 6000);
        if code == 0 {
            ActionResult::ok(tr(
                "🧹 Cleared logcat buffer on the device.",
                "🧹 Buffer de Logcat limpiado en el dispositivo.",
            ))
        } else {
            ActionResult::err(if is_en() {
                format!("Failed to clear logcat: {}", out.trim())
            } else {
                format!("No se pudo limpiar logcat: {}", out.trim())
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_apk_detection() {
        assert!(is_split_bundle_archive(Path::new("game.xapk")));
        assert!(is_split_bundle_archive(Path::new("backup.APKS")));
        assert!(is_split_bundle_archive(Path::new("pkg.apkm")));
        assert!(!is_split_bundle_archive(Path::new("app.apk")));

        assert!(is_apk_or_split_package(Path::new("app.apk")));
        assert!(is_apk_or_split_package(Path::new("app.xapk")));
        assert!(!is_apk_or_split_package(Path::new("notes.txt")));

        let split_group = vec![
            PathBuf::from("base.apk"),
            PathBuf::from("split_config.arm64_v8a.apk"),
        ];
        assert!(is_likely_split_apk_group(&split_group));

        let unrelated_apks = vec![PathBuf::from("app1.apk"), PathBuf::from("app2.apk")];
        assert!(!is_likely_split_apk_group(&unrelated_apks));
    }

    #[test]
    fn test_parse_mdns_pairing_addr() {
        let mdns = "\
adb-123456\t_adb-tls-connect._tcp.\t192.168.1.44:37891
studio-mt99\t_adb-tls-pairing._tcp.\t192.168.1.44:41235
other-svc\t_adb-tls-pairing._tcp.\t192.168.1.50:40001
";
        assert_eq!(
            parse_mdns_pairing_addr(mdns, "studio-mt99"),
            Some("192.168.1.44:41235".to_string())
        );
        assert_eq!(
            parse_mdns_pairing_addr(mdns, "non-existent"),
            Some("192.168.1.44:41235".to_string())
        );
        assert_eq!(parse_mdns_pairing_addr("no services", "studio-mt99"), None);
    }

    #[test]
    fn test_parse_gpu_and_fps_variants() {
        // Qualcomm kgsl + fps:
        let gpu_qcom = "gpubusy=4500 10000\ngpuclk=585000000\ngpu_model=Adreno650\n";
        let fps_qcom = "refresh-rate: 120.00 Hz, fps: 119.6\n";
        let (load, freq, model, fps) = parse_gpu_and_fps(gpu_qcom, fps_qcom);
        assert_eq!(load, Some(45.0));
        assert_eq!(freq, Some(585));
        assert_eq!(model, "Adreno650");
        assert_eq!(fps, Some(119.6));

        // Mali/Unisoc devfreq "35@550000000Hz" + frame period in ns
        let gpu_mali = "utilization=35@550000000Hz\n";
        let fps_ns = "16666667\n";
        let (load2, freq2, _, fps2) = parse_gpu_and_fps(gpu_mali, fps_ns);
        assert_eq!(load2, Some(35.0));
        assert_eq!(freq2, Some(550));
        assert_eq!(fps2, Some(60.0));

        // MediaTek GED "24 0 76"
        let gpu_mtk = "gpu_loading=24 0 76\ncur_freq=800000\n";
        let (load3, freq3, _, fps3) = parse_gpu_and_fps(gpu_mtk, "");
        assert_eq!(load3, Some(24.0));
        assert_eq!(freq3, Some(800));
        assert_eq!(fps3, None);
    }

    #[test]
    fn test_parse_logcat_time_line() {
        let info = "12-21 20:15:01.123 I/ActivityManager( 1234): Start proc com.example.app";
        let e = parse_logcat_time_line(info).expect("valid info line");
        assert_eq!(e.timestamp, "12-21 20:15:01.123");
        assert_eq!(e.level, 'I');
        assert_eq!(e.tag, "ActivityManager");
        assert_eq!(e.pid, "1234");
        assert!(!e.is_crash);

        let crash = "12-21 20:15:02.456 E/AndroidRuntime( 5678): FATAL EXCEPTION: main";
        let c = parse_logcat_time_line(crash).expect("valid crash line");
        assert!(c.is_crash);

        let libc_crash = "12-21 20:15:03.789 E/libc( 999): Fatal signal 11 (SIGSEGV)";
        let lc = parse_logcat_time_line(libc_crash).expect("valid libc crash");
        assert!(lc.is_crash);

        assert!(parse_logcat_time_line("--------- beginning of main").is_none());
        assert!(parse_logcat_time_line("short").is_none());
    }

    #[test]
    fn test_friendly_pkg_title() {
        assert_eq!(friendly_pkg_title("com.spotify.music"), "Music");
        assert_eq!(friendly_pkg_title("com.whatsapp"), "Whatsapp");
        assert_eq!(
            friendly_pkg_title("org.telegram.messenger_beta"),
            "Messenger Beta"
        );
    }
}
