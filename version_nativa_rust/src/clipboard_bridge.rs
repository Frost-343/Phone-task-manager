use crate::i18n::{is_en, tr};
use std::fs;
use std::path::PathBuf;

use crate::adb::{shell_quote, AdbEngine};
use crate::models::ActionResult;

static EMBEDDED_MT_CLIP_JAR: &[u8] = include_bytes!("assets/mt_clip.jar");
const REMOTE_CLIP_JAR: &str = "/data/local/tmp/mt_clip.jar";
const B64_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;

        out.push(B64_ALPHABET[((triple >> 18) & 0x3F) as usize] as char);
        out.push(B64_ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_ALPHABET[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_ALPHABET[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn b64_decode(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity((input.len() * 3) / 4);
    let mut buf = 0u32;
    let mut bits = 0u8;

    for b in input.bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'=' {
            break;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32;
        buf = (buf << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
}

#[cfg(windows)]
pub fn read_windows_clipboard_text() -> Option<String> {
    const CF_UNICODETEXT: u32 = 13;

    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(h_wnd_new_owner: *mut core::ffi::c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(u_format: u32) -> *mut core::ffi::c_void;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalLock(h_mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        fn GlobalUnlock(h_mem: *mut core::ffi::c_void) -> i32;
        fn GlobalSize(h_mem: *mut core::ffi::c_void) -> usize;
    }

    struct ClipGuard;
    impl Drop for ClipGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseClipboard();
            }
        }
    }

    unsafe {
        if OpenClipboard(core::ptr::null_mut()) == 0 {
            return None;
        }
        let _guard = ClipGuard;
        let handle = GetClipboardData(CF_UNICODETEXT);
        if handle.is_null() {
            return None;
        }
        let byte_size = GlobalSize(handle);
        if byte_size < 2 {
            return None;
        }
        let ptr = GlobalLock(handle) as *const u16;
        if ptr.is_null() {
            return None;
        }
        let max_units = (byte_size / 2).min(524_288);
        let slice = core::slice::from_raw_parts(ptr, max_units);
        let len = slice.iter().position(|&c| c == 0).unwrap_or(max_units);
        let raw = String::from_utf16_lossy(&slice[..len]);
        let _ = GlobalUnlock(handle);
        let normalized = raw.replace("\r\n", "\n");
        if normalized.is_empty() {
            None
        } else {
            Some(normalized)
        }
    }
}

#[cfg(not(windows))]
pub fn read_windows_clipboard_text() -> Option<String> {
    None
}

pub fn normalize_launchable_url(raw: &str) -> Result<String, String> {
    let trimmed = raw
        .trim()
        .trim_matches(|c| matches!(c, '"' | '\'' | '<' | '>'));
    if trimmed.is_empty() {
        return Err(tr(
            "Enter or paste a URL before opening it on the phone.",
            "Escribe o pega un enlace URL antes de abrirlo en el móvil.",
        )
        .to_string());
    }

    let candidate = if trimmed.chars().any(char::is_whitespace) {
        trimmed
            .split_whitespace()
            .map(|tok| tok.trim_matches(|c| matches!(c, '"' | '\'' | '<' | '>' | ',' | ';')))
            .find(|tok| {
                let low = tok.to_ascii_lowercase();
                low.starts_with("https://")
                    || low.starts_with("http://")
                    || low.starts_with("market://")
                    || low.starts_with("whatsapp://")
                    || low.starts_with("tg://")
                    || low.starts_with("mailto:")
                    || low.starts_with("tel:")
            })
            .ok_or_else(|| {
                tr(
                    "The text contains spaces and no valid URL was detected.",
                    "El texto contiene espacios y no se detectó ningún enlace URL válido.",
                )
                .to_string()
            })?
    } else {
        trimmed
    };

    let low = candidate.to_ascii_lowercase();
    let known_schemes = [
        "https://",
        "http://",
        "market://",
        "mailto:",
        "tel:",
        "sms:",
        "geo:",
        "whatsapp://",
        "tg://",
        "intent://",
    ];
    if known_schemes.iter().any(|s| low.starts_with(s)) {
        return Ok(candidate.to_string());
    }

    let host_part = candidate.split('/').next().unwrap_or(candidate);
    if (host_part.contains('.') || host_part.starts_with("localhost"))
        && !host_part.starts_with('.')
        && !host_part.ends_with('.')
    {
        return Ok(format!("https://{candidate}"));
    }

    Err(tr(
        "Invalid link format (example: https://youtube.com or google.com).",
        "Formato de enlace no válido (ejemplo: https://youtube.com o google.com).",
    )
    .to_string())
}

fn local_clip_jar_cache_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("MonitorTelefonoRust");
    let _ = fs::create_dir_all(&base);
    base.join("mt_clip.jar")
}

impl AdbEngine {
    fn ensure_remote_clip_helper(&self, serial: &str) -> Result<(), String> {
        let expected_len = EMBEDDED_MT_CLIP_JAR.len();
        let check_cmd = format!(
            "sz=$(stat -c '%s' {REMOTE_CLIP_JAR} 2>/dev/null || wc -c < {REMOTE_CLIP_JAR} 2>/dev/null || echo 0); echo \"SZ:$sz\""
        );
        let (code, out) = self.run_adb(&["shell", &check_cmd], Some(serial), 5_000);
        let already_ok = code == 0
            && out
                .lines()
                .find_map(|l| l.trim().strip_prefix("SZ:"))
                .and_then(|s| s.trim().parse::<usize>().ok())
                .is_some_and(|sz| sz == expected_len);

        if already_ok {
            return Ok(());
        }

        let local_jar = local_clip_jar_cache_path();
        if local_jar
            .metadata()
            .map(|m| m.len() as usize != expected_len)
            .unwrap_or(true)
        {
            fs::write(&local_jar, EMBEDDED_MT_CLIP_JAR).map_err(|e| {
                if is_en() {
                    format!("Failed to prepare mt_clip.jar locally: {e}")
                } else {
                    format!("No se pudo preparar mt_clip.jar local: {e}")
                }
            })?;
        }
        let local_str = local_jar.to_string_lossy().to_string();
        let (p_code, p_out) =
            self.run_adb(&["push", &local_str, REMOTE_CLIP_JAR], Some(serial), 10_000);
        if p_code != 0 {
            return Err(if is_en() {
                format!(
                    "Failed to install clipboard bridge on the phone: {}",
                    p_out.trim()
                )
            } else {
                format!(
                    "No se pudo instalar puente de portapapeles en el teléfono: {}",
                    p_out.trim()
                )
            });
        }
        Ok(())
    }

    pub fn set_phone_clipboard(&self, text: &str, auto_paste: bool) -> ActionResult {
        let Some(serial) = self.ensure_serial_pub() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };
        if text.is_empty() {
            return ActionResult::err(tr(
                "No text to send to the phone's clipboard.",
                "No hay texto para enviar al portapapeles del teléfono.",
            ));
        }
        if text.len() > 24_576 {
            return ActionResult::err(
                tr("The text exceeds the safe limit of 24 KB for direct clipboard transfer.", "El texto supera el límite seguro de 24 KB para transferencia directa de portapapeles."),
            );
        }

        if let Err(e) = self.ensure_remote_clip_helper(&serial) {
            return ActionResult::err(e);
        }

        let b64 = b64_encode(text.as_bytes());
        let paste_tail = if auto_paste {
            "; sleep 0.08; input keyevent 279 >/dev/null 2>&1"
        } else {
            ""
        };
        let cmd = format!(
            "CLASSPATH={REMOTE_CLIP_JAR} app_process / MtClip set '{}' 2>/dev/null{paste_tail}",
            b64
        );
        let (code, out) = self.run_adb(&["shell", &cmd], Some(&serial), 8_000);
        if code == 0 && out.contains("MT_CLIP_OK") {
            let chars = text.chars().count();
            return if auto_paste {
                ActionResult::ok(if is_en() {
                    format!("📲 Text copied and pasted on the phone ({chars} characters).")
                } else {
                    format!("📲 Texto copiado y pegado en el teléfono ({chars} caracteres).")
                })
            } else {
                ActionResult::ok(if is_en() {
                    format!("📤 Clipboard sent to the phone ({chars} characters).")
                } else {
                    format!("📤 Portapapeles enviado al teléfono ({chars} caracteres).")
                })
            };
        }

        let detail = out
            .lines()
            .find_map(|l| l.trim().strip_prefix("MT_CLIP_ERR:"))
            .unwrap_or_else(|| out.trim());
        ActionResult::err(if is_en() {
            format!(
                "Failed to write to the phone's clipboard: {}",
                if detail.is_empty() {
                    "servicio restringido por OEM"
                } else {
                    detail
                }
            )
        } else {
            format!(
                "No se pudo escribir en el portapapeles del móvil: {}",
                if detail.is_empty() {
                    "servicio restringido por OEM"
                } else {
                    detail
                }
            )
        })
    }

    pub fn get_phone_clipboard(&self) -> (ActionResult, Option<String>) {
        let Some(serial) = self.ensure_serial_pub() else {
            return (
                ActionResult::err(tr("No phone connected.", "No hay teléfono conectado.")),
                None,
            );
        };
        if let Err(e) = self.ensure_remote_clip_helper(&serial) {
            return (ActionResult::err(e), None);
        }

        let cmd = format!(
            "cmd appops set com.android.shell READ_CLIPBOARD_IN_BACKGROUND allow >/dev/null 2>&1; \
             appops set com.android.shell READ_CLIPBOARD_IN_BACKGROUND allow >/dev/null 2>&1; \
             CLASSPATH={REMOTE_CLIP_JAR} app_process / MtClip get 2>/dev/null"
        );
        let (code, out) = self.run_adb(&["shell", &cmd], Some(&serial), 8_000);
        if code == 0 {
            if let Some(b64_line) = out
                .lines()
                .find_map(|l| l.trim().strip_prefix("MT_CLIP_B64:"))
            {
                if let Some(bytes) = b64_decode(b64_line.trim()) {
                    if let Ok(decoded) = String::from_utf8(bytes) {
                        if !decoded.is_empty() {
                            let chars = decoded.chars().count();
                            return (
                                ActionResult::ok(if is_en() {
                                    format!(
                                    "📥 Clipboard from the phone copied to Windows ({chars} characters)."
                                )
                                } else {
                                    format!(
                                    "📥 Portapapeles del móvil copiado a Windows ({chars} caracteres)."
                                )
                                }),
                                Some(decoded),
                            );
                        }
                    }
                }
            }
            if out.contains("MT_CLIP_EMPTY") {
                return (
                    ActionResult::err(
                        tr("The phone's clipboard is empty (or contains non-textual content).", "El portapapeles del teléfono está vacío (o contiene contenido no textual)."),
                    ),
                    None,
                );
            }
        }

        let detail = out
            .lines()
            .find_map(|l| l.trim().strip_prefix("MT_CLIP_ERR:"))
            .unwrap_or_else(|| out.trim());
        (
            ActionResult::err(if is_en() {
                format!(
                    "Failed to read clipboard from the phone (unlock the screen and try again): {}",
                    if detail.is_empty() {
                        "acceso denegado"
                    } else {
                        detail
                    }
                )
            } else {
                format!(
                "No se pudo leer el portapapeles del móvil (desbloquea la pantalla e inténtalo de nuevo): {}",
                if detail.is_empty() { "acceso denegado" } else { detail }
            )
            }),
            None,
        )
    }

    pub fn open_url_on_phone(&self, raw_url: &str) -> ActionResult {
        let Some(serial) = self.ensure_serial_pub() else {
            return ActionResult::err(tr("No phone connected.", "No hay teléfono conectado."));
        };
        let url = match normalize_launchable_url(raw_url) {
            Ok(u) => u,
            Err(msg) => return ActionResult::err(msg),
        };

        let is_web = url.starts_with("https://") || url.starts_with("http://");
        let quoted = shell_quote(&url);

        if is_web {
            let cmd_browsable = format!(
                "am start -a android.intent.action.VIEW -c android.intent.category.BROWSABLE -d {quoted}"
            );
            let (code, out) = self.run_adb(&["shell", &cmd_browsable], Some(&serial), 7_000);
            if code == 0
                && !out.contains("Error:")
                && !out.to_ascii_lowercase().contains("unable to resolve")
            {
                return ActionResult::ok(if is_en() {
                    format!("🌐 Link opened on the phone: {url}")
                } else {
                    format!("🌐 Enlace abierto en el teléfono: {url}")
                });
            }
        }

        let cmd_generic = format!("am start -a android.intent.action.VIEW -d {quoted}");
        let (code, out) = self.run_adb(&["shell", &cmd_generic], Some(&serial), 7_000);
        if code == 0
            && !out.contains("Error:")
            && !out.to_ascii_lowercase().contains("unable to resolve")
        {
            ActionResult::ok(if is_en() {
                format!("🌐 Link opened on the phone: {url}")
            } else {
                format!("🌐 Enlace abierto en el teléfono: {url}")
            })
        } else {
            ActionResult::err(if is_en() {
                format!("Failed to open the link on the phone: {}", out.trim())
            } else {
                format!("No se pudo abrir el enlace en el teléfono: {}", out.trim())
            })
        }
    }
}
