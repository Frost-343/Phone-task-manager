use crate::i18n::{is_en, tr};
use crate::models::{ActionResult, DeviceSpecs, PhoneStats};
use chrono::Local;
use eframe::egui;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const PHONE_HTTP_PORT: u16 = 8765;
pub const PC_HTTP_PORT: u16 = 8766;
pub const DISCOVERY_UDP_PORT: u16 = 45678;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransferDir {
    PcToPhone,
    PhoneToPc,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct DiscoveredPhone {
    pub name: String,
    pub brand_model: String,
    pub android_ver: String,
    pub ip: String,
    pub port: u16,
    pub pin: String,
    pub battery_pct: i32,
    pub temp_c: f64,
    pub ram_pct: i32,
    pub last_seen: Instant,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct CompanionPeer {
    pub name: String,
    pub model: String,
    pub ip: String,
    pub port: u16,
    pub pin: String,
    pub connected_since: Instant,
    pub last_ok: Instant,
}

#[derive(Clone, Debug, Default)]
pub struct ActiveTransfer {
    pub active: bool,
    pub direction: Option<TransferDir>,
    pub file_name: String,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub speed_mbps: f64,
    pub queue_index: usize,
    pub queue_total: usize,
}

impl ActiveTransfer {
    pub fn progress_frac(&self) -> f32 {
        if self.bytes_total == 0 {
            0.0
        } else {
            (self.bytes_done as f64 / self.bytes_total as f64).clamp(0.0, 1.0) as f32
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct TransferHistoryItem {
    pub id: u64,
    pub direction: TransferDir,
    pub file_name: String,
    pub size_bytes: u64,
    pub speed_mbps: f64,
    pub timestamp: String,
    pub local_path: Option<String>,
    pub ok: bool,
    pub note: String,
}

#[derive(Clone, Debug)]
pub struct PhoneSharedFile {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub category: String,
}

#[allow(dead_code)]
#[derive(Clone)]
pub struct LanSnapshot {
    pub pc_name: String,
    pub pc_ip: String,
    pub pc_port: u16,
    pub pc_pin: String,
    pub server_ok: bool,
    pub peer: Option<CompanionPeer>,
    pub discovered: Vec<DiscoveredPhone>,
    pub active_transfer: ActiveTransfer,
    pub history: Vec<TransferHistoryItem>,
    pub shared_files: Vec<PhoneSharedFile>,
    pub shared_loading: bool,
    pub latest_stats: Option<PhoneStats>,
    pub latest_specs: Option<DeviceSpecs>,
    pub download_dir: PathBuf,
}

struct LanInner {
    pc_name: String,
    pc_ip: String,
    pc_port: u16,
    pc_pin: String,
    server_ok: bool,
    peer: Option<CompanionPeer>,
    discovered: HashMap<String, DiscoveredPhone>,
    active_transfer: ActiveTransfer,
    history: Vec<TransferHistoryItem>,
    next_hist_id: u64,
    shared_files: Vec<PhoneSharedFile>,
    shared_loading: bool,
    latest_stats: Option<PhoneStats>,
    latest_specs: Option<DeviceSpecs>,
    download_dir: PathBuf,
}

pub struct CompanionLanEngine {
    inner: Arc<Mutex<LanInner>>,
    repaint_ctx: Arc<Mutex<Option<egui::Context>>>,
    stop_flag: Arc<AtomicBool>,
}

impl CompanionLanEngine {
    pub fn new() -> Arc<Self> {
        let pc_name = std::env::var("COMPUTERNAME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "PC-Windows".to_string());
        let pc_ip = detect_local_ipv4().unwrap_or_else(|| "127.0.0.1".to_string());
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(4821);
        let pin_num = 1000 + (nanos % 9000);
        let pc_pin = format!("{pin_num:04}");
        let download_dir = default_downloads_dir();
        let _ = fs::create_dir_all(&download_dir);

        let inner = LanInner {
            pc_name,
            pc_ip,
            pc_port: PC_HTTP_PORT,
            pc_pin,
            server_ok: false,
            peer: None,
            discovered: HashMap::new(),
            active_transfer: ActiveTransfer::default(),
            history: Vec::new(),
            next_hist_id: 1,
            shared_files: Vec::new(),
            shared_loading: false,
            latest_stats: None,
            latest_specs: None,
            download_dir,
        };

        Arc::new(Self {
            inner: Arc::new(Mutex::new(inner)),
            repaint_ctx: Arc::new(Mutex::new(None)),
            stop_flag: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn set_repaint_ctx(&self, ctx: egui::Context) {
        if let Ok(mut g) = self.repaint_ctx.lock() {
            *g = Some(ctx);
        }
    }

    fn request_repaint(&self) {
        if let Ok(g) = self.repaint_ctx.lock() {
            if let Some(ctx) = g.as_ref() {
                ctx.request_repaint();
            }
        }
    }

    pub fn shutdown(&self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }

    pub fn start(self: &Arc<Self>) {
        self.start_http_server();
        self.start_udp_discovery();
        self.start_telemetry_poller();
    }

    pub fn get_snapshot(&self) -> LanSnapshot {
        let now = Instant::now();
        let mut g = self.inner.lock().unwrap();
        g.discovered
            .retain(|_, d| now.duration_since(d.last_seen) <= Duration::from_secs(15));
        let mut discovered: Vec<DiscoveredPhone> = g.discovered.values().cloned().collect();
        discovered.sort_by(|a, b| a.name.cmp(&b.name));
        LanSnapshot {
            pc_name: g.pc_name.clone(),
            pc_ip: g.pc_ip.clone(),
            pc_port: g.pc_port,
            pc_pin: g.pc_pin.clone(),
            server_ok: g.server_ok,
            peer: g.peer.clone(),
            discovered,
            active_transfer: g.active_transfer.clone(),
            history: g.history.clone(),
            shared_files: g.shared_files.clone(),
            shared_loading: g.shared_loading,
            latest_stats: g.latest_stats.clone(),
            latest_specs: g.latest_specs.clone(),
            download_dir: g.download_dir.clone(),
        }
    }

    pub fn set_download_dir(&self, dir: PathBuf) {
        let _ = fs::create_dir_all(&dir);
        if let Ok(mut g) = self.inner.lock() {
            g.download_dir = dir;
        }
        self.request_repaint();
    }

    pub fn clear_history(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.history.clear();
        }
        self.request_repaint();
    }

    pub fn get_connected_duration_str(&self) -> String {
        if let Ok(g) = self.inner.lock() {
            if let Some(p) = &g.peer {
                let secs = p.connected_since.elapsed().as_secs();
                let m = secs / 60;
                let s = secs % 60;
                return if m >= 60 {
                    format!("{}h {:02}m", m / 60, m % 60)
                } else {
                    format!("{m:02}:{s:02}")
                };
            }
        }
        "00:00".to_string()
    }

    pub fn generate_simple_qr_matrix(&self) -> Option<(String, usize, Vec<bool>)> {
        let (ip, port, pin) = {
            let mut g = self.inner.lock().ok()?;
            if let Some(fresh) = detect_local_ipv4() {
                g.pc_ip = fresh;
            }
            (g.pc_ip.clone(), g.pc_port, g.pc_pin.clone())
        };
        let url = format!("http://{ip}:{port}/connect?pin={pin}");
        let code = qrcode::QrCode::new(url.as_bytes()).ok()?;
        let width = code.width();
        let mut modules = Vec::with_capacity(width * width);
        for y in 0..width {
            for x in 0..width {
                modules.push(code[(x, y)] == qrcode::Color::Dark);
            }
        }
        Some((url, width, modules))
    }

    pub fn send_discovery_burst(self: &Arc<Self>) {
        let me = Arc::clone(self);
        thread::spawn(move || {
            if let Some(fresh) = detect_local_ipv4() {
                if let Ok(mut g) = me.inner.lock() {
                    g.pc_ip = fresh;
                }
            }
            me.broadcast_pc_beacon();
        });
    }

    pub fn disconnect_phone(&self) {
        let peer_opt = {
            let mut g = self.inner.lock().unwrap();
            g.latest_stats = None;
            g.latest_specs = None;
            g.shared_files.clear();
            g.peer.take()
        };
        if let Some(p) = peer_opt {
            thread::spawn(move || {
                let _ = http_simple_request(
                    &p.ip,
                    p.port,
                    "POST",
                    "/api/unpair",
                    &[],
                    &[],
                    Duration::from_secs(2),
                );
            });
        }
        self.request_repaint();
    }

    pub fn connect_to_phone(self: &Arc<Self>, ip: String, port: u16, pin: String) -> ActionResult {
        let clean_ip = ip.trim().to_string();
        if clean_ip.is_empty() {
            return ActionResult::err(tr(
                "Write the Wi-Fi IP address that appears in Companion Monitor.",
                "Escribe la IP Wi-Fi que aparece en Monitor Compañero.",
            ));
        }
        let target_port = if port == 0 { PHONE_HTTP_PORT } else { port };
        let (pc_name, pc_ip, pc_port, pc_pin) = {
            let mut g = self.inner.lock().unwrap();
            if let Some(fresh) = detect_local_ipv4() {
                g.pc_ip = fresh;
            }
            (
                g.pc_name.clone(),
                g.pc_ip.clone(),
                g.pc_port,
                g.pc_pin.clone(),
            )
        };
        let hdrs = vec![
            ("X-Pc-Name".to_string(), url_encode(&pc_name)),
            ("X-Pc-Ip".to_string(), pc_ip),
            ("X-Pc-Port".to_string(), pc_port.to_string()),
            ("X-Pc-Pin".to_string(), pc_pin),
            ("X-Pin".to_string(), pin.trim().to_string()),
        ];

        match http_simple_request(
            &clean_ip,
            target_port,
            "POST",
            "/api/pair",
            &hdrs,
            &[],
            Duration::from_secs(4),
        ) {
            Ok((200, body)) => {
                let model = json_str(&body, "model")
                    .or_else(|| json_str(&body, "deviceName"))
                    .unwrap_or_else(|| format!("Android ({clean_ip})"));
                let brand = json_str(&body, "brand").unwrap_or_default();
                let display = if !brand.is_empty()
                    && !model.to_lowercase().starts_with(&brand.to_lowercase())
                {
                    format!("{} {}", capitalize(&brand), model)
                } else {
                    model.clone()
                };
                let remote_pin = json_str(&body, "pin").unwrap_or(pin);
                let now = Instant::now();
                {
                    let mut g = self.inner.lock().unwrap();
                    g.peer = Some(CompanionPeer {
                        name: display.clone(),
                        model: display.clone(),
                        ip: clean_ip.clone(),
                        port: target_port,
                        pin: remote_pin,
                        connected_since: now,
                        last_ok: now,
                    });
                }
                self.request_repaint();
                self.refresh_phone_shared_files();
                ActionResult::ok(if is_en() {
                    format!("✅ Connected to {display} ({clean_ip}) without Developer Options")
                } else {
                    format!("✅ Conectado a {display} ({clean_ip}) sin Opciones de Desarrollador")
                })
            }
            Ok((code, _)) => ActionResult::err(if is_en() {
                format!(
                    "The mobile responded with HTTP {code}. Verify that Companion Monitor is open."
                )
            } else {
                format!(
                    "El móvil respondió HTTP {code}. Verifica que Monitor Compañero esté abierto."
                )
            }),
            Err(e) => ActionResult::err(if is_en() {
                format!(
                "Could not connect to {clean_ip}:{target_port} ({e}). Verify that both are on the same Wi-Fi network."
            )
            } else {
                format!(
                "No se pudo conectar a {clean_ip}:{target_port} ({e}). Verifica que ambos estén en el mismo Wi-Fi."
            )
            }),
        }
    }

    pub fn send_files_to_phone(self: &Arc<Self>, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        let me = Arc::clone(self);
        thread::spawn(move || {
            let peer = {
                let g = me.inner.lock().unwrap();
                g.peer.clone()
            };
            let Some(peer) = peer else {
                me.push_history(
                    TransferDir::PcToPhone,
                    if is_en() {
                        format!("{} file(s)", paths.len())
                    } else {
                        format!("{} archivo(s)", paths.len())
                    },
                    0,
                    0.0,
                    None,
                    false,
                    tr(
                        "Connect a mobile via Wi-Fi Direct first",
                        "Conecta primero un móvil por Wi-Fi Directo",
                    )
                    .to_string(),
                );
                return;
            };

            let total_files = paths.len();
            for (idx, path) in paths.into_iter().enumerate() {
                if !path.is_file() {
                    continue;
                }
                let file_name = path
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "archivo.bin".to_string());
                let meta_len = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                let res = me.stream_single_file_to_phone(
                    &peer,
                    &path,
                    &file_name,
                    meta_len,
                    idx + 1,
                    total_files,
                );
                match res {
                    Ok((sent, mbps)) => {
                        me.push_history(
                            TransferDir::PcToPhone,
                            file_name,
                            sent,
                            mbps,
                            Some(path.to_string_lossy().to_string()),
                            true,
                            if is_en() {
                                format!("Sent to {} (Downloads/MonitorCompanero)", peer.name)
                            } else {
                                format!("Enviado a {} (Descargas/MonitorCompanero)", peer.name)
                            },
                        );
                    }
                    Err(e) => {
                        me.push_history(
                            TransferDir::PcToPhone,
                            file_name,
                            0,
                            0.0,
                            Some(path.to_string_lossy().to_string()),
                            false,
                            format!("Error: {e}"),
                        );
                    }
                }
            }
            {
                let mut g = me.inner.lock().unwrap();
                g.active_transfer = ActiveTransfer::default();
            }
            me.request_repaint();
            me.refresh_phone_shared_files();
        });
    }

    fn stream_single_file_to_phone(
        &self,
        peer: &CompanionPeer,
        path: &Path,
        file_name: &str,
        file_size: u64,
        queue_idx: usize,
        queue_total: usize,
    ) -> Result<(u64, f64), String> {
        let mut file = File::open(path).map_err(|e| e.to_string())?;
        let addr = format!("{}:{}", peer.ip, peer.port);
        let sock_addr: SocketAddr = addr.parse().map_err(|e| format!("{e}"))?;
        let mut stream = TcpStream::connect_timeout(&sock_addr, Duration::from_secs(5))
            .map_err(|e| e.to_string())?;
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_write_timeout(Some(Duration::from_secs(120)));
        let _ = stream.set_read_timeout(Some(Duration::from_secs(120)));

        let pc_name = self.inner.lock().unwrap().pc_name.clone();
        let hdr = format!(
            "POST /api/upload HTTP/1.1\r\n\
             Host: {}:{}\r\n\
             Content-Type: application/octet-stream\r\n\
             Content-Length: {}\r\n\
             X-File-Name: {}\r\n\
             X-File-Size: {}\r\n\
             X-Pc-Name: {}\r\n\
             Connection: close\r\n\r\n",
            peer.ip,
            peer.port,
            file_size,
            url_encode(file_name),
            file_size,
            url_encode(&pc_name)
        );
        stream
            .write_all(hdr.as_bytes())
            .map_err(|e| e.to_string())?;

        let start = Instant::now();
        let mut sent: u64 = 0;
        let mut buf = vec![0u8; 65536];
        let mut last_ui = Instant::now();
        {
            let mut g = self.inner.lock().unwrap();
            g.active_transfer = ActiveTransfer {
                active: true,
                direction: Some(TransferDir::PcToPhone),
                file_name: file_name.to_string(),
                bytes_done: 0,
                bytes_total: file_size,
                speed_mbps: 0.0,
                queue_index: queue_idx,
                queue_total,
            };
        }
        self.request_repaint();

        loop {
            let n = match file.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => n,
                Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.to_string()),
            };
            stream.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            sent += n as u64;
            if last_ui.elapsed() >= Duration::from_millis(120) {
                let sec = start.elapsed().as_secs_f64().max(0.05);
                let mbps = (sent as f64 / (1024.0 * 1024.0)) / sec;
                if let Ok(mut g) = self.inner.lock() {
                    g.active_transfer.bytes_done = sent;
                    g.active_transfer.speed_mbps = mbps;
                }
                self.request_repaint();
                last_ui = Instant::now();
            }
        }
        stream.flush().map_err(|e| e.to_string())?;
        if sent != file_size {
            return Err(if is_en() {
                format!("Incomplete local read ({} / {} bytes)", sent, file_size)
            } else {
                format!("Lectura local incompleta ({} / {} bytes)", sent, file_size)
            });
        }

        let mut resp = String::new();
        let _ = stream.read_to_string(&mut resp);
        let status_ok = resp.lines().next().unwrap_or("").contains("200");
        let body = resp.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
        let remote_bytes = json_num(body, "bytes").map(|v| v as u64);
        let sec = start.elapsed().as_secs_f64().max(0.05);
        let mbps = (sent as f64 / (1024.0 * 1024.0)) / sec;
        if status_ok && remote_bytes.map(|b| b == sent).unwrap_or(true) {
            Ok((sent, mbps))
        } else if let Some(rb) = remote_bytes {
            Err(if is_en() {
                format!(
                    "The mobile received an incomplete file ({} / {} bytes)",
                    rb, sent
                )
            } else {
                format!(
                    "El móvil recibió archivo incompleto ({} / {} bytes)",
                    rb, sent
                )
            })
        } else {
            Err(tr(
                "Mobile did not confirm full file reception.",
                "El móvil no confirmó la recepción completa del archivo",
            )
            .to_string())
        }
    }

    pub fn refresh_phone_shared_files(self: &Arc<Self>) {
        let me = Arc::clone(self);
        thread::spawn(move || {
            let peer = {
                let mut g = me.inner.lock().unwrap();
                let Some(p) = g.peer.clone() else {
                    g.shared_loading = false;
                    return;
                };
                g.shared_loading = true;
                p
            };
            me.request_repaint();
            let list = match http_simple_request(
                &peer.ip,
                peer.port,
                "GET",
                "/api/shared",
                &[],
                &[],
                Duration::from_secs(5),
            ) {
                Ok((200, body)) => parse_shared_files_json(&body),
                _ => Vec::new(),
            };
            if let Ok(mut g) = me.inner.lock() {
                g.shared_files = list;
                g.shared_loading = false;
            }
            me.request_repaint();
        });
    }

    /// Descarga un archivo compartido del móvil a una ruta local específica (ej. caché de vista previa) sin alterar el historial.
    pub fn fetch_phone_file_to_path(&self, id: &str, dest: &Path) -> Result<u64, String> {
        let peer = {
            let g = self.inner.lock().unwrap();
            g.peer.clone()
        };
        let Some(peer) = peer else {
            return Err(tr(
                "No mobile connected via Wi-Fi Direct.",
                "No hay móvil conectado por Wi-Fi Directo.",
            )
            .to_string());
        };
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let target_path = format!("/api/download?id={}", url_encode(id));
        let addr = format!("{}:{}", peer.ip, peer.port);
        let sock_addr: SocketAddr = addr.parse().map_err(|_| {
            tr(
                "Invalid mobile IP address.",
                "Dirección IP del móvil inválida",
            )
            .to_string()
        })?;
        let mut stream =
            TcpStream::connect_timeout(&sock_addr, Duration::from_secs(5)).map_err(|e| {
                if is_en() {
                    format!("Failed to connect to mobile: {e}")
                } else {
                    format!("No se pudo conectar al móvil: {e}")
                }
            })?;
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
        let req = format!(
            "GET {target_path} HTTP/1.1\r\nHost: {}:{}\r\nConnection: close\r\n\r\n",
            peer.ip, peer.port
        );
        stream.write_all(req.as_bytes()).map_err(|e| {
            if is_en() {
                format!("Error sending request: {e}")
            } else {
                format!("Error enviando solicitud: {e}")
            }
        })?;
        let mut reader = BufReader::with_capacity(65536, stream);
        let mut status_line = String::new();
        if reader.read_line(&mut status_line).is_err() || !status_line.contains("200") {
            return Err("Archivo no disponible en el móvil.".to_string());
        }
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            if line.trim().is_empty() {
                break;
            }
        }
        let mut out_file = File::create(dest).map_err(|e| {
            if is_en() {
                format!("Failed to create temporary cache: {e}")
            } else {
                format!("No se pudo crear caché temporal: {e}")
            }
        })?;
        let mut buf = vec![0u8; 65536];
        let mut total = 0u64;
        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    out_file.write_all(&buf[..n]).map_err(|e| {
                        if is_en() {
                            format!("Failed to write cache: {e}")
                        } else {
                            format!("Error escribiendo caché: {e}")
                        }
                    })?;
                    total += n as u64;
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => {
                    return Err(if is_en() {
                        format!("Failed to download preview: {e}")
                    } else {
                        format!("Error descargando vista previa: {e}")
                    })
                }
            }
        }
        let _ = out_file.flush();
        Ok(total)
    }

    pub fn download_phone_file(self: &Arc<Self>, id: String, name: String) {
        let me = Arc::clone(self);
        thread::spawn(move || {
            let (peer, dl_dir) = {
                let g = me.inner.lock().unwrap();
                (g.peer.clone(), g.download_dir.clone())
            };
            let Some(peer) = peer else {
                return;
            };
            let _ = fs::create_dir_all(&dl_dir);
            let safe_name = sanitize_filename(&name);
            let dest = unique_path(&dl_dir, &safe_name);
            let target_path = format!("/api/download?id={}", url_encode(&id));
            let addr = format!("{}:{}", peer.ip, peer.port);
            let Ok(sock_addr) = addr.parse::<SocketAddr>() else {
                return;
            };
            let Ok(mut stream) = TcpStream::connect_timeout(&sock_addr, Duration::from_secs(5))
            else {
                me.push_history(
                    TransferDir::PhoneToPc,
                    safe_name,
                    0,
                    0.0,
                    None,
                    false,
                    tr(
                        "Failed to connect to mobile",
                        "No se pudo conectar al móvil",
                    )
                    .to_string(),
                );
                return;
            };
            let _ = stream.set_nonblocking(false);
            let _ = stream.set_read_timeout(Some(Duration::from_secs(120)));
            let req = format!(
                "GET {target_path} HTTP/1.1\r\nHost: {}:{}\r\nConnection: close\r\n\r\n",
                peer.ip, peer.port
            );
            if stream.write_all(req.as_bytes()).is_err() {
                return;
            }
            let mut reader = BufReader::with_capacity(65536, stream);
            let mut status_line = String::new();
            if reader.read_line(&mut status_line).is_err() || !status_line.contains("200") {
                me.push_history(
                    TransferDir::PhoneToPc,
                    safe_name,
                    0,
                    0.0,
                    None,
                    false,
                    tr(
                        "File not available on mobile",
                        "Archivo no disponible en el móvil",
                    )
                    .to_string(),
                );
                return;
            }
            let mut content_len: u64 = 0;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    break;
                }
                if let Some((k, v)) = trimmed.split_once(':') {
                    if k.trim().eq_ignore_ascii_case("content-length") {
                        content_len = v.trim().parse::<u64>().unwrap_or(0);
                    }
                }
            }

            let Ok(mut out_file) = File::create(&dest) else {
                return;
            };
            let start = Instant::now();
            let mut received: u64 = 0;
            let mut last_ui = Instant::now();
            {
                let mut g = me.inner.lock().unwrap();
                g.active_transfer = ActiveTransfer {
                    active: true,
                    direction: Some(TransferDir::PhoneToPc),
                    file_name: safe_name.clone(),
                    bytes_done: 0,
                    bytes_total: content_len,
                    speed_mbps: 0.0,
                    queue_index: 1,
                    queue_total: 1,
                };
            }
            me.request_repaint();

            let mut buf = vec![0u8; 65536];
            let mut io_err: Option<String> = None;
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if let Err(e) = out_file.write_all(&buf[..n]) {
                            io_err = Some(e.to_string());
                            break;
                        }
                        received += n as u64;
                        if last_ui.elapsed() >= Duration::from_millis(120) {
                            let sec = start.elapsed().as_secs_f64().max(0.05);
                            let mbps = (received as f64 / (1024.0 * 1024.0)) / sec;
                            if let Ok(mut g) = me.inner.lock() {
                                g.active_transfer.bytes_done = received;
                                g.active_transfer.speed_mbps = mbps;
                            }
                            me.request_repaint();
                            last_ui = Instant::now();
                        }
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(e) => {
                        io_err = Some(e.to_string());
                        break;
                    }
                }
            }
            let _ = out_file.flush();
            drop(out_file);
            let sec = start.elapsed().as_secs_f64().max(0.05);
            let mbps = (received as f64 / (1024.0 * 1024.0)) / sec;
            {
                let mut g = me.inner.lock().unwrap();
                g.active_transfer = ActiveTransfer::default();
            }
            let complete = io_err.is_none() && (content_len == 0 || received == content_len);
            if complete {
                me.push_history(
                    TransferDir::PhoneToPc,
                    safe_name,
                    received,
                    mbps,
                    Some(dest.to_string_lossy().to_string()),
                    true,
                    format!("Descargado en {}", dest.display()),
                );
            } else {
                let _ = fs::remove_file(&dest);
                let reason = io_err.unwrap_or_else(|| {
                    if is_en() {
                        format!(
                            "Incomplete download ({} / {})",
                            format_bytes(received),
                            format_bytes(content_len)
                        )
                    } else {
                        format!(
                            "Descarga incompleta ({} / {})",
                            format_bytes(received),
                            format_bytes(content_len)
                        )
                    }
                });
                me.push_history(
                    TransferDir::PhoneToPc,
                    safe_name,
                    received,
                    mbps,
                    None,
                    false,
                    reason,
                );
            }
            me.request_repaint();
        });
    }

    pub fn send_clipboard_to_phone(&self, text: &str) -> ActionResult {
        let peer = self.inner.lock().unwrap().peer.clone();
        let Some(p) = peer else {
            return ActionResult::err(tr(
                "No mobile connected via Wi-Fi Direct.",
                "No hay móvil conectado por Wi-Fi Directo.",
            ));
        };
        match http_simple_request(
            &p.ip,
            p.port,
            "POST",
            "/api/clipboard",
            &[(
                "Content-Type".to_string(),
                "text/plain; charset=utf-8".to_string(),
            )],
            text.as_bytes(),
            Duration::from_secs(4),
        ) {
            Ok((200, _)) => ActionResult::ok(tr(
                "📋 Clipboard sent to mobile via Wi-Fi Direct.",
                "📋 Portapapeles enviado al móvil vía Wi-Fi Directo.",
            )),
            Ok((c, _)) => ActionResult::err(if is_en() {
                format!("HTTP {c} error sending clipboard.")
            } else {
                format!("Error HTTP {c} enviando portapapeles.")
            }),
            Err(e) => ActionResult::err(if is_en() {
                format!("Network error: {e}")
            } else {
                format!("Error de red: {e}")
            }),
        }
    }

    pub fn fetch_clipboard_from_phone(&self) -> Result<String, String> {
        let peer = self.inner.lock().unwrap().peer.clone();
        let Some(p) = peer else {
            return Err(tr(
                "No mobile connected via Wi-Fi Direct.",
                "No hay móvil conectado por Wi-Fi Directo.",
            )
            .to_string());
        };
        match http_simple_request(
            &p.ip,
            p.port,
            "GET",
            "/api/clipboard",
            &[],
            &[],
            Duration::from_secs(4),
        ) {
            Ok((200, body)) => Ok(json_str(&body, "text").unwrap_or_default()),
            Ok((c, _)) => Err(format!("HTTP {c}")),
            Err(e) => Err(e),
        }
    }

    pub fn open_url_on_phone(&self, url: &str) -> ActionResult {
        let peer = self.inner.lock().unwrap().peer.clone();
        let Some(p) = peer else {
            return ActionResult::err(tr(
                "No mobile connected via Wi-Fi Direct.",
                "No hay móvil conectado por Wi-Fi Directo.",
            ));
        };
        match http_simple_request(
            &p.ip,
            p.port,
            "POST",
            "/api/open-url",
            &[(
                "Content-Type".to_string(),
                "text/plain; charset=utf-8".to_string(),
            )],
            url.as_bytes(),
            Duration::from_secs(4),
        ) {
            Ok((200, _)) => ActionResult::ok(if is_en() {
                format!("🌐 Link opened in {} (Wi-Fi Direct).", p.name)
            } else {
                format!("🌐 Enlace abierto en {} (Wi-Fi Directo).", p.name)
            }),
            Ok((c, _)) => ActionResult::err(if is_en() {
                format!("HTTP {c} opening link.")
            } else {
                format!("HTTP {c} abriendo enlace.")
            }),
            Err(e) => ActionResult::err(if is_en() {
                format!("Network error: {e}")
            } else {
                format!("Error de red: {e}")
            }),
        }
    }

    fn push_history(
        &self,
        direction: TransferDir,
        file_name: String,
        size_bytes: u64,
        speed_mbps: f64,
        local_path: Option<String>,
        ok: bool,
        note: String,
    ) {
        if let Ok(mut g) = self.inner.lock() {
            let id = g.next_hist_id;
            g.next_hist_id += 1;
            g.history.insert(
                0,
                TransferHistoryItem {
                    id,
                    direction,
                    file_name,
                    size_bytes,
                    speed_mbps,
                    timestamp: Local::now().format("%H:%M:%S").to_string(),
                    local_path,
                    ok,
                    note,
                },
            );
            if g.history.len() > 80 {
                g.history.truncate(80);
            }
        }
        self.request_repaint();
    }

    // ==================== SERVIDOR HTTP EMBEBIDO EN PC (:8766) ====================

    fn start_http_server(self: &Arc<Self>) {
        let me = Arc::clone(self);
        thread::spawn(move || {
            let listener = match TcpListener::bind(("0.0.0.0", PC_HTTP_PORT)) {
                Ok(l) => {
                    if let Ok(mut g) = me.inner.lock() {
                        g.server_ok = true;
                    }
                    l
                }
                Err(_) => return,
            };
            let _ = listener.set_nonblocking(true);
            while !me.stop_flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, addr)) => {
                        let _ = stream.set_nonblocking(false);
                        let me2 = Arc::clone(&me);
                        thread::spawn(move || {
                            me2.handle_pc_http_client(stream, addr);
                        });
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(60));
                    }
                    Err(_) => {
                        thread::sleep(Duration::from_millis(200));
                    }
                }
            }
        });
    }

    fn handle_pc_http_client(&self, stream: TcpStream, peer_addr: SocketAddr) {
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(120)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(120)));
        let Ok(mut out_stream) = stream.try_clone() else {
            return;
        };
        let mut reader = BufReader::with_capacity(65536, stream);

        let mut req_line = String::new();
        if reader.read_line(&mut req_line).unwrap_or(0) == 0 {
            return;
        }
        let mut parts = req_line.split_whitespace();
        let method = parts.next().unwrap_or("").to_uppercase();
        let target = parts.next().unwrap_or("/");
        let path = target.split('?').next().unwrap_or("/");

        let mut headers: HashMap<String, String> = HashMap::new();
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            let trimmed = line.trim();
            if trimmed.is_empty() {
                break;
            }
            if let Some((k, v)) = trimmed.split_once(':') {
                headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
            }
        }
        let content_len = headers
            .get("content-length")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let is_chunked = headers
            .get("transfer-encoding")
            .map(|s| s.to_ascii_lowercase().contains("chunked"))
            .unwrap_or(false);
        if headers
            .get("expect")
            .map(|s| s.to_ascii_lowercase().contains("100-continue"))
            .unwrap_or(false)
        {
            let _ = out_stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
            let _ = out_stream.flush();
        }

        if method == "OPTIONS" {
            let _ = write_http_response(&mut out_stream, 200, "OK", "text/plain", "");
            return;
        }

        if method == "GET" && (path == "/" || path == "/connect") {
            let (pc_name, pc_ip, pc_port, pc_pin) = {
                let g = self.inner.lock().unwrap();
                (
                    g.pc_name.clone(),
                    g.pc_ip.clone(),
                    g.pc_port,
                    g.pc_pin.clone(),
                )
            };
            let html = build_pc_mobile_landing_html(&pc_name, &pc_ip, pc_port, &pc_pin);
            let _ = write_http_response(
                &mut out_stream,
                200,
                "OK",
                "text/html; charset=utf-8",
                &html,
            );
            return;
        }

        if method == "GET" && path == "/api/pc-info" {
            let (pc_name, pc_ip, pc_port, pc_pin) = {
                let g = self.inner.lock().unwrap();
                (
                    g.pc_name.clone(),
                    g.pc_ip.clone(),
                    g.pc_port,
                    g.pc_pin.clone(),
                )
            };
            let json = if is_en() {
                format!(
                "{{\"ok\":true, \"pcName\":\"{}\", \"ip\":\"{}\", \"port\":{}, \"pin\":{}, \"version\":\"0.7.1-beta\"}}",
                esc_json(&pc_name),
                esc_json(&pc_ip),
                pc_port,
                esc_json(&pc_pin)
            )
            } else {
                format!(
                "{{\"ok\":true,\"pcName\":\"{}\",\"ip\":\"{}\",\"port\":{},\"pin\":\"{}\",\"version\":\"0.7.1-beta\"}}",
                esc_json(&pc_name),
                esc_json(&pc_ip),
                pc_port,
                esc_json(&pc_pin)
            )
            };
            let _ = write_http_response(
                &mut out_stream,
                200,
                "OK",
                "application/json; charset=utf-8",
                &json,
            );
            return;
        }

        if method == "POST" && path == "/api/pair" {
            drain_reader(&mut reader, content_len.min(8192));
            let phone_ip = headers
                .get("x-phone-ip")
                .filter(|s| !s.is_empty())
                .cloned()
                .unwrap_or_else(|| peer_addr.ip().to_string());
            let phone_port = headers
                .get("x-phone-port")
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(PHONE_HTTP_PORT);
            let phone_model = headers
                .get("x-phone-model")
                .or_else(|| headers.get("x-phone-name"))
                .map(|s| url_decode(s))
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| format!("Android ({phone_ip})"));
            let phone_pin = headers.get("x-phone-pin").cloned().unwrap_or_default();

            let (pc_name, pc_ip, pc_port, pc_pin) = {
                let mut g = self.inner.lock().unwrap();
                let now = Instant::now();
                g.peer = Some(CompanionPeer {
                    name: phone_model.clone(),
                    model: phone_model,
                    ip: phone_ip,
                    port: phone_port,
                    pin: phone_pin,
                    connected_since: now,
                    last_ok: now,
                });
                (
                    g.pc_name.clone(),
                    g.pc_ip.clone(),
                    g.pc_port,
                    g.pc_pin.clone(),
                )
            };
            self.request_repaint();

            let json = format!(
                "{{\"ok\":true,\"pcName\":\"{}\",\"ip\":\"{}\",\"port\":{},\"pin\":\"{}\"}}",
                esc_json(&pc_name),
                esc_json(&pc_ip),
                pc_port,
                esc_json(&pc_pin)
            );
            let _ = write_http_response(
                &mut out_stream,
                200,
                "OK",
                "application/json; charset=utf-8",
                &json,
            );
            return;
        }

        if method == "POST" && path == "/api/upload" {
            let raw_name = headers
                .get("x-file-name")
                .map(|s| url_decode(s))
                .unwrap_or_else(|| format!("archivo_{}.bin", Local::now().format("%H%M%S")));
            let safe_name = sanitize_filename(&raw_name);
            let total = if content_len > 0 {
                content_len
            } else {
                headers
                    .get("x-file-size")
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(0)
            };
            let dl_dir = self.inner.lock().unwrap().download_dir.clone();
            let _ = fs::create_dir_all(&dl_dir);
            let dest = unique_path(&dl_dir, &safe_name);

            let Ok(mut out_file) = File::create(&dest) else {
                let _ = write_http_response(
                    &mut out_stream,
                    500,
                    "Error",
                    "application/json",
                    "{\"ok\":false}",
                );
                return;
            };

            let start = Instant::now();
            let mut received: u64 = 0;
            let mut last_ui = Instant::now();
            {
                let mut g = self.inner.lock().unwrap();
                g.active_transfer = ActiveTransfer {
                    active: true,
                    direction: Some(TransferDir::PhoneToPc),
                    file_name: safe_name.clone(),
                    bytes_done: 0,
                    bytes_total: total,
                    speed_mbps: 0.0,
                    queue_index: 1,
                    queue_total: 1,
                };
            }
            self.request_repaint();

            let mut buf = vec![0u8; 65536];
            let mut io_err: Option<String> = None;
            let mut chunked_eof_ok = !is_chunked;

            if is_chunked {
                loop {
                    let mut size_line = String::new();
                    match reader.read_line(&mut size_line) {
                        Ok(0) => {
                            io_err = Some("Fin inesperado en stream chunked".to_string());
                            break;
                        }
                        Ok(_) => {
                            let hex = size_line.split(';').next().unwrap_or("").trim();
                            let Ok(mut chunk_rem) = u64::from_str_radix(hex, 16) else {
                                io_err = Some(
                                    tr("Invalid chunked header", "Cabecera chunked inválida")
                                        .to_string(),
                                );
                                break;
                            };
                            if chunk_rem == 0 {
                                let mut trail = String::new();
                                let _ = reader.read_line(&mut trail);
                                chunked_eof_ok = true;
                                break;
                            }
                            while chunk_rem > 0 {
                                let want = chunk_rem.min(buf.len() as u64) as usize;
                                match reader.read(&mut buf[..want]) {
                                    Ok(0) => {
                                        io_err = Some(
                                            tr(
                                                "Connection closed mid-chunk",
                                                "Conexión cerrada a mitad de un bloque",
                                            )
                                            .to_string(),
                                        );
                                        break;
                                    }
                                    Ok(n) => {
                                        if let Err(e) = out_file.write_all(&buf[..n]) {
                                            io_err = Some(e.to_string());
                                            break;
                                        }
                                        received += n as u64;
                                        chunk_rem -= n as u64;
                                        if last_ui.elapsed() >= Duration::from_millis(120) {
                                            let sec = start.elapsed().as_secs_f64().max(0.05);
                                            let mbps = (received as f64 / (1024.0 * 1024.0)) / sec;
                                            if let Ok(mut g) = self.inner.lock() {
                                                g.active_transfer.bytes_done = received;
                                                g.active_transfer.speed_mbps = mbps;
                                            }
                                            self.request_repaint();
                                            last_ui = Instant::now();
                                        }
                                    }
                                    Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => {
                                        continue
                                    }
                                    Err(e) => {
                                        io_err = Some(e.to_string());
                                        break;
                                    }
                                }
                            }
                            if io_err.is_some() {
                                break;
                            }
                            let mut crlf = String::new();
                            let _ = reader.read_line(&mut crlf);
                        }
                        Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(e) => {
                            io_err = Some(e.to_string());
                            break;
                        }
                    }
                }
            } else {
                while total == 0 || received < total {
                    let want = if total > 0 {
                        (total - received).min(buf.len() as u64) as usize
                    } else {
                        buf.len()
                    };
                    match reader.read(&mut buf[..want]) {
                        Ok(0) => break,
                        Ok(n) => {
                            if let Err(e) = out_file.write_all(&buf[..n]) {
                                io_err = Some(e.to_string());
                                break;
                            }
                            received += n as u64;
                            if last_ui.elapsed() >= Duration::from_millis(120) {
                                let sec = start.elapsed().as_secs_f64().max(0.05);
                                let mbps = (received as f64 / (1024.0 * 1024.0)) / sec;
                                if let Ok(mut g) = self.inner.lock() {
                                    g.active_transfer.bytes_done = received;
                                    g.active_transfer.speed_mbps = mbps;
                                }
                                self.request_repaint();
                                last_ui = Instant::now();
                            }
                        }
                        Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(e) => {
                            io_err = Some(e.to_string());
                            break;
                        }
                    }
                }
            }
            let flush_ok = out_file.flush().is_ok();
            drop(out_file);
            let sec = start.elapsed().as_secs_f64().max(0.05);
            let mbps = (received as f64 / (1024.0 * 1024.0)) / sec;
            {
                let mut g = self.inner.lock().unwrap();
                g.active_transfer = ActiveTransfer::default();
            }

            let complete = io_err.is_none()
                && flush_ok
                && chunked_eof_ok
                && (is_chunked || total == 0 || received == total);

            if complete {
                self.push_history(
                    TransferDir::PhoneToPc,
                    safe_name.clone(),
                    received,
                    mbps,
                    Some(dest.to_string_lossy().to_string()),
                    true,
                    if is_en() {
                        format!("Saved in {}", dest.display())
                    } else {
                        format!("Guardado en {}", dest.display())
                    },
                );
                let resp = format!(
                    "{{\"ok\":true,\"savedName\":\"{}\",\"bytes\":{}}}",
                    esc_json(&safe_name),
                    received
                );
                let _ = write_http_response(
                    &mut out_stream,
                    200,
                    "OK",
                    "application/json; charset=utf-8",
                    &resp,
                );
            } else {
                let _ = fs::remove_file(&dest);
                let err_msg = io_err.unwrap_or_else(|| {
                    if is_en() {
                        format!(
                            "Incomplete file ({} / {})",
                            format_bytes(received),
                            format_bytes(total)
                        )
                    } else {
                        format!(
                            "Archivo incompleto ({} / {})",
                            format_bytes(received),
                            format_bytes(total)
                        )
                    }
                });
                self.push_history(
                    TransferDir::PhoneToPc,
                    safe_name.clone(),
                    received,
                    mbps,
                    None,
                    false,
                    err_msg.clone(),
                );
                let resp = format!(
                    "{{\"ok\":false,\"bytes\":{},\"error\":\"{}\"}}",
                    received,
                    esc_json(&err_msg)
                );
                let _ = write_http_response(
                    &mut out_stream,
                    400,
                    "Bad Request",
                    "application/json; charset=utf-8",
                    &resp,
                );
            }
            return;
        }

        let _ = write_http_response(
            &mut out_stream,
            404,
            "Not Found",
            "application/json",
            "{\"error\":\"not_found\"}",
        );
    }

    // ==================== DESCUBRIMIENTO UDP (:45678) ====================

    fn start_udp_discovery(self: &Arc<Self>) {
        let me_rx = Arc::clone(self);
        thread::spawn(move || {
            let Ok(sock) = UdpSocket::bind(("0.0.0.0", DISCOVERY_UDP_PORT)) else {
                return;
            };
            let _ = sock.set_broadcast(true);
            let _ = sock.set_read_timeout(Some(Duration::from_millis(600)));
            let mut buf = [0u8; 1024];
            while !me_rx.stop_flag.load(Ordering::Relaxed) {
                match sock.recv_from(&mut buf) {
                    Ok((len, src)) => {
                        let msg = String::from_utf8_lossy(&buf[..len]).trim().to_string();
                        if msg.starts_with("MT_PHONE|v1|") {
                            let parts: Vec<&str> = msg.split('|').collect();
                            if parts.len() >= 8 {
                                let name = parts[2].trim().to_string();
                                let brand_model = parts[3].trim().to_string();
                                let android_ver = parts[4].trim().to_string();
                                let mut ip = parts[5].trim().to_string();
                                if ip.is_empty() || ip == "0.0.0.0" {
                                    ip = src.ip().to_string();
                                }
                                let port = parts[6].parse::<u16>().unwrap_or(PHONE_HTTP_PORT);
                                let pin = parts[7].trim().to_string();
                                let bat = parts
                                    .get(8)
                                    .and_then(|s| s.parse::<i32>().ok())
                                    .unwrap_or(0);
                                let temp10 = parts
                                    .get(9)
                                    .and_then(|s| s.parse::<i32>().ok())
                                    .unwrap_or(0);
                                let ram_pct = parts
                                    .get(10)
                                    .and_then(|s| s.parse::<i32>().ok())
                                    .unwrap_or(0);
                                let is_new = {
                                    let mut g = me_rx.inner.lock().unwrap();
                                    let existed = g.discovered.contains_key(&ip);
                                    g.discovered.insert(
                                        ip.clone(),
                                        DiscoveredPhone {
                                            name: if name.is_empty() {
                                                "Android".to_string()
                                            } else {
                                                name
                                            },
                                            brand_model: if brand_model.is_empty() {
                                                ip.clone()
                                            } else {
                                                brand_model
                                            },
                                            android_ver,
                                            ip,
                                            port,
                                            pin,
                                            battery_pct: bat,
                                            temp_c: temp10 as f64 / 10.0,
                                            ram_pct,
                                            last_seen: Instant::now(),
                                        },
                                    );
                                    !existed
                                };
                                if is_new {
                                    me_rx.request_repaint();
                                }
                            }
                        }
                    }
                    Err(_) => {}
                }
            }
        });

        let me_tx = Arc::clone(self);
        thread::spawn(move || {
            let mut tick = 0u32;
            while !me_tx.stop_flag.load(Ordering::Relaxed) {
                if tick % 5 == 0 {
                    if let Some(fresh) = detect_local_ipv4() {
                        if let Ok(mut g) = me_tx.inner.lock() {
                            g.pc_ip = fresh;
                        }
                    }
                }
                me_tx.broadcast_pc_beacon();
                tick = tick.wrapping_add(1);
                for _ in 0..25 {
                    if me_tx.stop_flag.load(Ordering::Relaxed) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(100));
                }
            }
        });
    }

    fn broadcast_pc_beacon(&self) {
        let (pc_name, pc_ip, pc_port, pc_pin) = {
            let g = self.inner.lock().unwrap();
            (
                g.pc_name.clone(),
                g.pc_ip.clone(),
                g.pc_port,
                g.pc_pin.clone(),
            )
        };
        let payload = format!(
            "MT_PC|v1|{}|{}|{}|{}",
            pc_name.replace('|', " "),
            pc_ip,
            pc_port,
            pc_pin
        );
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            let _ = sock.set_broadcast(true);
            let _ = sock.send_to(payload.as_bytes(), ("255.255.255.255", DISCOVERY_UDP_PORT));
            if let Ok(ipv4) = pc_ip.parse::<Ipv4Addr>() {
                let o = ipv4.octets();
                let sub = Ipv4Addr::new(o[0], o[1], o[2], 255);
                let _ = sock.send_to(payload.as_bytes(), (sub, DISCOVERY_UDP_PORT));
            }
        }
    }

    // ==================== POLLER DE TELEMETRÍA EN VIVO (SIN ADB) ====================

    fn start_telemetry_poller(self: &Arc<Self>) {
        let me = Arc::clone(self);
        thread::spawn(move || {
            let mut consecutive_fails = 0u32;
            while !me.stop_flag.load(Ordering::Relaxed) {
                let peer = {
                    let g = me.inner.lock().unwrap();
                    g.peer.clone()
                };
                if let Some(p) = peer {
                    match http_simple_request(
                        &p.ip,
                        p.port,
                        "GET",
                        "/api/telemetry",
                        &[],
                        &[],
                        Duration::from_secs(3),
                    ) {
                        Ok((200, body)) => {
                            consecutive_fails = 0;
                            let (stats, specs) = telemetry_json_to_models(&body, &p);
                            if let Ok(mut g) = me.inner.lock() {
                                if let Some(ref mut cur) = g.peer {
                                    cur.last_ok = Instant::now();
                                }
                                g.latest_stats = Some(stats);
                                g.latest_specs = Some(specs);
                            }
                            me.request_repaint();
                        }
                        _ => {
                            consecutive_fails += 1;
                            if consecutive_fails >= 7 {
                                if let Ok(mut g) = me.inner.lock() {
                                    if !g.active_transfer.active {
                                        g.peer = None;
                                        g.latest_stats = None;
                                        g.latest_specs = None;
                                    }
                                }
                                consecutive_fails = 0;
                                me.request_repaint();
                            }
                        }
                    }
                    thread::sleep(Duration::from_millis(1600));
                } else {
                    consecutive_fails = 0;
                    thread::sleep(Duration::from_millis(600));
                }
            }
        });
    }
}

// ==================== CONVERSIÓN TELEMETRÍA + PARSERS ====================

fn telemetry_json_to_models(json: &str, peer: &CompanionPeer) -> (PhoneStats, DeviceSpecs) {
    let mut s = PhoneStats::default();
    let model = json_str(json, "model").unwrap_or_else(|| peer.model.clone());
    let brand = json_str(json, "brand").unwrap_or_default();
    let full_model =
        if !brand.is_empty() && !model.to_lowercase().starts_with(&brand.to_lowercase()) {
            format!("{} {}", capitalize(&brand), model)
        } else {
            model.clone()
        };

    s.connected = true;
    s.serial = format!("lan:{}", peer.ip);
    s.model = full_model.clone();
    s.android_version = json_str(json, "androidVersion").unwrap_or_else(|| "Android".to_string());
    s.sdk_version = json_num(json, "sdk")
        .map(|v| format!("{}", v as i32))
        .unwrap_or_else(|| "--".to_string());
    s.transport = tr("Wi-Fi Direct", "Wi-Fi Directo").to_string();
    s.timestamp = Local::now().format("%H:%M:%S").to_string();
    s.cores = json_num(json, "cpuCores").map(|v| v as i32);
    s.cpu_name = json_str(json, "soc").unwrap_or_else(|| "--".to_string());
    s.cpu_abi = json_str(json, "abi").unwrap_or_else(|| "arm64-v8a".to_string());

    s.battery_level = json_num(json, "batteryPct").map(|v| v.round() as i32);
    s.temp_c = json_num(json, "tempC");
    s.voltage_v = json_num(json, "voltageMv").map(|mv| mv / 1000.0);
    s.charge_current_ma = json_num(json, "currentMa").map(|v| v.round() as i32);
    s.charge_watts = json_num(json, "watts");
    s.battery_status =
        json_str(json, "chargeStatus").unwrap_or_else(|| tr("In use", "En uso").to_string());
    s.power_source = if s
        .battery_status
        .eq_ignore_ascii_case(tr("Loading", "Cargando"))
    {
        "Cargador".to_string()
    } else {
        tr("Battery", "Batería").to_string()
    };

    let ram_used = json_num(json, "ramUsedMb").unwrap_or(0.0);
    let ram_total = json_num(json, "ramTotalMb").unwrap_or(0.0);
    let ram_free = (ram_total - ram_used).max(0.0);
    s.ram_total_mb = ram_total.round() as i32;
    s.ram_in_use_mb = ram_used.round() as i32;
    s.ram_free_mb = ram_free.round() as i32;
    s.ram_strict_free_mb = ram_free.round() as i32;
    s.ram_used_pct = if ram_total > 0.0 {
        ((ram_used / ram_total) * 100.0).round().clamp(0.0, 100.0) as i32
    } else {
        0
    };

    let st_used = json_num(json, "storageUsedGb").unwrap_or(0.0);
    let st_total = json_num(json, "storageTotalGb").unwrap_or(0.0);
    let st_avail = (st_total - st_used).max(0.0);
    s.storage_size = format!("{st_total:.1} GB");
    s.storage_used = format!("{st_used:.1} GB");
    s.storage_avail = format!("{st_avail:.1} GB");
    s.storage_pct = if st_total > 0.0 {
        ((st_used / st_total) * 100.0).round().clamp(0.0, 100.0) as i32
    } else {
        0
    };

    s.net_rx_kbps = json_num(json, "netRxKbs").unwrap_or(0.0);
    s.net_tx_kbps = json_num(json, "netTxKbs").unwrap_or(0.0);
    s.net_rx_str = format!("{:.1} KB/s", s.net_rx_kbps);
    s.net_tx_str = format!("{:.1} KB/s", s.net_tx_kbps);
    s.display_fps = json_num(json, "refreshHz");
    if let Some(up) = json_num(json, "uptimeSecs") {
        let secs = up as u64;
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        s.uptime = format!("{h}h {m:02}m");
    }

    let mut health = 100;
    if let Some(t) = s.temp_c {
        if t >= 43.0 {
            health -= 25;
        } else if t >= 39.0 {
            health -= 10;
        }
    }
    if s.ram_used_pct >= 88 {
        health -= 15;
    } else if s.ram_used_pct >= 75 {
        health -= 6;
    }
    if s.storage_pct >= 92 {
        health -= 10;
    }
    s.health_score = health.clamp(35, 100);
    s.health_label = if s.health_score >= 85 {
        tr("Optimal · Wi-Fi Direct", "Óptimo · Wi-Fi Directo").to_string()
    } else if s.health_score >= 65 {
        tr("Stable · Wi-Fi Direct", "Estable · Wi-Fi Directo").to_string()
    } else {
        tr("Thermal Alert/RAM", "Atención térmica/RAM").to_string()
    };
    s.health_tips = vec![tr(
        "Connected via Wi-Fi Direct without Developer Options (Wi-Fi transfer active).",
        "Conectado por Wi-Fi Directo sin Opciones de Desarrollador (Transferencia Wi-Fi activa).",
    )
    .to_string()];

    let mut sp = DeviceSpecs::default();
    sp.loaded_for_serial = s.serial.clone();
    sp.fetched_at = s.timestamp.clone();
    sp.brand = capitalize(&brand);
    sp.manufacturer = capitalize(&brand);
    sp.model = model;
    sp.market_name = full_model;
    sp.codename = json_str(json, "device").unwrap_or_else(|| "—".to_string());
    sp.connection_endpoint = if is_en() {
        format!("{}:{} (Wi-Fi Direct without ADB)", peer.ip, peer.port)
    } else {
        format!("{}:{} (Wi-Fi Directo sin ADB)", peer.ip, peer.port)
    };
    sp.android_release = format!("Android {} (SDK {})", s.android_version, s.sdk_version);
    sp.soc_name = s.cpu_name.clone();
    sp.cpu_arch = s.cpu_abi.clone();
    sp.supported_abis = s.cpu_abi.clone();
    sp.cores_count = s
        .cores
        .map(|c| {
            if is_en() {
                format!("{c} cores")
            } else {
                format!("{c} núcleos")
            }
        })
        .unwrap_or_else(|| "—".to_string());
    sp.screen_resolution = json_str(json, "screenRes").unwrap_or_else(|| "—".to_string());
    sp.refresh_rate = s
        .display_fps
        .map(|h| format!("{h:.0} Hz"))
        .unwrap_or_else(|| "60 Hz".to_string());
    sp.wifi_ip = json_str(json, "wifiIp").unwrap_or_else(|| peer.ip.clone());
    sp.ram_total = format!("{:.2} GB ({} MB)", ram_total / 1024.0, s.ram_total_mb);
    sp.storage_data = format!(
        "{} / {} ({}%)",
        s.storage_used, s.storage_size, s.storage_pct
    );

    (s, sp)
}

fn build_pc_mobile_landing_html(pc_name: &str, pc_ip: &str, pc_port: u16, pc_pin: &str) -> String {
    let deep_link = format!(
        "monitorcompanero://pair?ip={}&port={}&pin={}&name={}",
        url_encode(pc_ip),
        pc_port,
        url_encode(pc_pin),
        url_encode(pc_name)
    );
    format!(
        "<!DOCTYPE html><html lang=\"es\"><head><meta charset=\"UTF-8\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <title>Conectar con {pc_name}</title>\
         <style>\
         body{{margin:0;background:#090E1A;color:#F1F5FF;font-family:-apple-system,Segoe UI,Roboto,sans-serif;padding:20px}}\
         .card{{max-width:460px;margin:0 auto;background:#121B31;border:1px solid #263B66;border-radius:20px;padding:22px;text-align:center}}\
         h1{{font-size:21px;margin:0 0 6px;color:#00E5A0}}\
         p{{color:#9BB0DC;font-size:13px;line-height:1.45}}\
         .btn{{display:block;width:100%;padding:14px;border-radius:14px;border:none;font-size:15px;font-weight:700;color:#fff;text-decoration:none;margin-top:14px;cursor:pointer;box-sizing:border-box}}\
         .b1{{background:linear-gradient(135deg,#00D084,#0EA5E9)}}\
         .b2{{background:linear-gradient(135deg,#6366F1,#A855F7)}}\
         .prog{{height:10px;background:#0A1120;border-radius:99px;overflow:hidden;margin-top:12px}}\
         .fill{{height:100%;width:0;background:#00E5A0}}\
         </style></head><body>\
         <div class=\"card\">\
         <h1>⇄ MonitorTelefono PC</h1>\
         <p><b>{pc_name}</b> · {pc_ip}:{pc_port} · PIN <b>{pc_pin}</b><br>Conexión directa sin Opciones de Desarrollador</p>\
         <a class=\"btn b1\" href=\"{deep_link}\">⚡ Abrir y Vincular en Monitor Compañero</a>\
         <input type=\"file\" id=\"fi\" multiple style=\"display:none\">\
         <button class=\"btn b2\" onclick=\"document.getElementById('fi').click()\">↑ Enviar archivos directo a la PC</button>\
         <div class=\"prog\"><div class=\"fill\" id=\"pf\"></div></div>\
         <p id=\"st\">También puedes enviar archivos aquí mismo sin instalar nada.</p>\
         </div>\
         <script>\
         const fi=document.getElementById('fi'),pf=document.getElementById('pf'),st=document.getElementById('st');\
         fi.onchange=async()=>{{for(let i=0;i<fi.files.length;i++){{const f=fi.files[i];await new Promise(r=>{{\
           const x=new XMLHttpRequest();x.open('POST','/api/upload',true);\
           x.setRequestHeader('X-File-Name',encodeURIComponent(f.name));\
           x.setRequestHeader('X-File-Size',String(f.size));\
           x.upload.onprogress=e=>{{if(e.lengthComputable){{const p=Math.round(e.loaded/e.total*100);pf.style.width=p+'%';st.textContent='Enviando '+f.name+' ('+p+'%)';}}}};\
           x.onload=()=>{{pf.style.width='100%';st.textContent=x.status===200?'✅ Enviado: '+f.name:'❌ Error';r();}};\
           x.onerror=()=>{{st.textContent='❌ Error de red';r();}};x.send(f);\
         }});}}}};\
         </script></body></html>"
    )
}

fn http_simple_request(
    ip: &str,
    port: u16,
    method: &str,
    path: &str,
    headers: &[(String, String)],
    body: &[u8],
    timeout: Duration,
) -> Result<(u16, String), String> {
    let addr: SocketAddr = format!("{ip}:{port}").parse().map_err(|e| format!("{e}"))?;
    let mut stream = TcpStream::connect_timeout(&addr, timeout).map_err(|e| e.to_string())?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {ip}:{port}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (k, v) in headers {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    req.push_str("\r\n");
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;
    if !body.is_empty() {
        stream.write_all(body).map_err(|e| e.to_string())?;
    }
    let _ = stream.flush();

    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let text = String::from_utf8_lossy(&raw).to_string();
    let status = text
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);
    let body_str = text
        .split_once("\r\n\r\n")
        .map(|(_, b)| b.to_string())
        .unwrap_or_default();
    Ok((status, body_str))
}

fn write_http_response(
    out: &mut TcpStream,
    code: u16,
    status: &str,
    content_type: &str,
    body: &str,
) -> std::io::Result<()> {
    let bytes = body.as_bytes();
    let hdr = format!(
        "HTTP/1.1 {code} {status}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Headers: *\r\n\
         Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
         Connection: close\r\n\r\n",
        bytes.len()
    );
    out.write_all(hdr.as_bytes())?;
    out.write_all(bytes)?;
    out.flush()
}

fn drain_reader<R: Read>(r: &mut R, mut rem: u64) {
    let mut buf = [0u8; 1024];
    while rem > 0 {
        let want = (rem as usize).min(buf.len());
        match r.read(&mut buf[..want]) {
            Ok(0) | Err(_) => break,
            Ok(n) => rem -= n as u64,
        }
    }
}

pub fn detect_local_ipv4() -> Option<String> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    if sock.connect("8.8.8.8:80").is_ok() || sock.connect("192.168.1.1:80").is_ok() {
        if let Ok(local) = sock.local_addr() {
            let ip = local.ip().to_string();
            if !ip.starts_with("127.") && ip != "0.0.0.0" {
                return Some(ip);
            }
        }
    }
    None
}

pub fn default_downloads_dir() -> PathBuf {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let dl = PathBuf::from(profile)
            .join("Downloads")
            .join("MonitorTelefono");
        return dl;
    }
    PathBuf::from("MonitorTelefono_Recibidos")
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

fn sanitize_filename(raw: &str) -> String {
    let base = raw.replace('\\', "/");
    let tail = base.rsplit('/').next().unwrap_or("archivo.bin");
    let cleaned: String = tail
        .chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "archivo.bin".to_string()
    } else {
        trimmed.to_string()
    }
}

fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let stem = Path::new(name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| name.to_string());
    let ext = Path::new(name)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    for i in 1..1000 {
        let cand = dir.join(format!("{stem} ({i}){ext}"));
        if !cand.exists() {
            return cand;
        }
    }
    dir.join(format!("{stem}_{}{ext}", Local::now().format("%H%M%S")))
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn esc_json(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn json_str(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\":\"");
    let start = json.find(&pat)? + pat.len();
    let mut out = String::new();
    let mut chars = json[start..].chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(n) = chars.next() {
                match n {
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    _ => out.push(n),
                }
            }
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

fn json_num(json: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{key}\":");
    let start = json.find(&pat)? + pat.len();
    let rest = json[start..].trim_start();
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
        .unwrap_or(rest.len());
    rest[..end].parse::<f64>().ok()
}

fn parse_shared_files_json(json: &str) -> Vec<PhoneSharedFile> {
    let mut out = Vec::new();
    let mut rest = json;
    while let Some(start) = rest.find('{') {
        let slice = &rest[start..];
        let Some(end) = slice.find('}') else { break };
        let obj = &slice[..=end];
        if let (Some(id), Some(name)) = (json_str(obj, "id"), json_str(obj, "name")) {
            let size = json_num(obj, "size").unwrap_or(0.0).max(0.0) as u64;
            let category =
                json_str(obj, "category").unwrap_or_else(|| tr("File", "Archivo").to_string());
            out.push(PhoneSharedFile {
                id,
                name,
                size,
                category,
            });
        }
        rest = &slice[end + 1..];
    }
    out
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
    }
}
