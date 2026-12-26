use crate::i18n::{is_en, tr};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use chrono::Local;
use eframe::egui;
use regex::Regex;

use crate::models::{
    ActionResult, AppErrorEntry, CoreLiveStat, DeviceEntry, DeviceSpecs, FolderUsageItem,
    HistorySample, HistorySummary, PhoneStats, ProcessItem, RefreshInterval, RemoteFileItem,
    ScrcpyAudioMode, ScrcpyCameraFacing, ScrcpyCodec, ScrcpyHwDec, ScrcpyLaunchConfig, ScrcpyMode,
    ScrcpyPreset, StandbyAppItem,
};
use crate::runtime_tools;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const MAX_HISTORY_SAMPLES: usize = 2400;

pub fn is_wireless_serial(serial: &str) -> bool {
    serial.contains(':') || serial.contains("_adb-tls-") || serial.contains("._tcp")
}

pub(crate) fn is_protected_package(pkg: &str) -> bool {
    const PROTECTED: &[&str] = &[
        "android",
        "system",
        "system_server",
        "com.android.systemui",
        "com.android.phone",
        "com.android.settings",
        "com.android.shell",
        "com.android.nfc",
        "com.android.bluetooth",
        "com.android.se",
        "com.android.networkstack",
        "com.android.incallui",
        "com.google.android.dialer",
        "com.google.android.networkstack",
        "com.google.android.gms",
        "com.google.android.gsf",
        "com.google.android.ims",
        "com.google.android.ext.services",
        "com.google.android.permissioncontroller",
        "com.android.permissioncontroller",
        "com.mediatek.ims",
        "com.mediatek.telephony",
        "com.qualcomm.qti.telephonyservice",
        "com.shannon.imsservice",
        // Honor (MagicOS / Magic UI) y Huawei (EMUI / HarmonyOS)
        "com.hihonor.android.launcher",
        "com.hihonor.systemmanager",
        "com.hihonor.iaware",
        "com.hihonor.powergenie",
        "com.hihonor.ims",
        "com.hihonor.systemserver",
        "com.huawei.android.launcher",
        "com.huawei.systemmanager",
        "com.huawei.iaware",
        "com.huawei.powergenie",
        "com.huawei.ims",
        // Tecno / Infinix / Itel (Transsion HiOS / XOS)
        "com.transsion.hilauncher",
        "com.transsion.xoslauncher",
        "com.transsion.itel.launcher",
        "com.transsion.launcher3",
        "com.transsion.phonemaster",
        "com.transsion.ossettingsext",
        "com.transsion.batterylab",
        "com.rlk.weathers",
        // Xiaomi / Samsung / OPPO / Realme / Vivo / Motorola / Nothing / ASUS / Nubia
        "com.miui.securitycenter",
        "com.miui.powerkeeper",
        "com.oplus.battery",
        "com.coloros.safecenter",
        "com.bbk.launcher2",
        "com.vivo.abe",
        "com.motorola.launcher3",
        "com.nothing.launcher",
        "com.asus.launcher",
        "cn.nubia.launcher",
        "com.monitortelefono.companion",
    ];
    const PREFIXES: &[&str] = &[
        "com.android.providers.",
        "com.android.server.",
        "com.android.inputmethod",
        "com.google.android.inputmethod",
        "com.touchtype.swiftkey",
        "com.samsung.android.honeyboard",
        "com.samsung.android.incallui",
        "com.sec.android.app.launcher",
        "com.sec.ims",
        "com.miui.home",
        "com.huawei.android.launcher",
        "com.hihonor.android.launcher",
        "com.hihonor.telephony",
        "com.transsion.hilauncher",
        "com.transsion.xoslauncher",
        "com.transsion.telephony",
        "com.oppo.launcher",
        "com.oplus.launcher",
        "com.heytap.launcher",
        "com.android.launcher",
        "com.google.android.apps.nexuslauncher",
        "com.sprd.ims",
        "com.unisoc.",
    ];
    if pkg.is_empty() {
        return true;
    }
    let low = pkg.to_ascii_lowercase();
    if PROTECTED.iter().any(|p| *p == low) {
        return true;
    }
    PREFIXES.iter().any(|pref| low.starts_with(pref))
}

pub fn is_stoppable_package(pkg: &str) -> bool {
    static PKG_RE: OnceLock<Regex> = OnceLock::new();
    let re =
        PKG_RE.get_or_init(|| Regex::new(r"^[a-zA-Z][a-zA-Z0-9_]*(\.[a-zA-Z0-9_]+)+$").unwrap());
    !is_protected_package(pkg) && re.is_match(pkg)
}

#[derive(Clone)]
struct CpuPrev {
    total: i64,
    user: i64,
    sys: i64,
    idle: i64,
    iowait: i64,
    cores: Vec<(usize, i64, i64)>,
}

#[derive(Clone, Copy)]
struct NetPrev {
    at: Instant,
    rx_bytes: i64,
    tx_bytes: i64,
}

#[derive(Clone)]
struct StaticCpuMeta {
    cpu_name: String,
    cpu_abi: String,
    cpu_max_ghz: Option<f64>,
    default_max_mhz: u32,
    core_max_mhz_map: HashMap<usize, u32>,
}

#[derive(Clone)]
struct CachedDeviceStatic {
    serial: String,
    full_model: String,
    android_ver: String,
    sdk_ver: String,
    cores: Option<i32>,
    cpu_meta: StaticCpuMeta,
}

struct EngineInner {
    serial: Option<String>,
    latest: PhoneStats,
    history: VecDeque<HistorySample>,
    history_paused: bool,
    prev_cpu: Option<(String, CpuPrev)>,
    prev_net: Option<(String, NetPrev)>,
    cached_static: Option<CachedDeviceStatic>,
    cached_storage: Option<(String, (i64, i64, i64, i32))>,
    active_stream_pid: Option<u32>,
    connected_since: Option<(String, Instant)>,
}

struct TrackedScrcpySession {
    pid: u32,
    no_window: bool,
    stopped_by_user: Arc<AtomicBool>,
    child: Arc<Mutex<std::process::Child>>,
}

pub struct AdbEngine {
    adb_path: PathBuf,
    scrcpy_path: Option<PathBuf>,
    inner: Arc<Mutex<EngineInner>>,
    stop_flag: Arc<AtomicBool>,
    stream_gen: Arc<Mutex<u64>>,
    refresh_interval_ms: AtomicU64,
    processes_active: AtomicBool,
    repaint_ctx: Arc<Mutex<Option<egui::Context>>>,
    error_log: Arc<Mutex<VecDeque<AppErrorEntry>>>,
    scrcpy_sessions: Arc<Mutex<Vec<TrackedScrcpySession>>>,
    scrcpy_last_alert: Arc<Mutex<Option<String>>>,
}

impl AdbEngine {
    pub fn new(initial_interval: RefreshInterval) -> Arc<Self> {
        let (adb_path, scrcpy_path) = runtime_tools::ensure_tools();

        Arc::new(Self {
            adb_path,
            scrcpy_path,
            inner: Arc::new(Mutex::new(EngineInner {
                serial: None,
                latest: PhoneStats::default(),
                history: VecDeque::with_capacity(MAX_HISTORY_SAMPLES),
                history_paused: false,
                prev_cpu: None,
                prev_net: None,
                cached_static: None,
                cached_storage: None,
                active_stream_pid: None,
                connected_since: None,
            })),
            stop_flag: Arc::new(AtomicBool::new(false)),
            stream_gen: Arc::new(Mutex::new(0)),
            refresh_interval_ms: AtomicU64::new(initial_interval.millis()),
            processes_active: AtomicBool::new(true),
            repaint_ctx: Arc::new(Mutex::new(None)),
            error_log: Arc::new(Mutex::new(VecDeque::with_capacity(200))),
            scrcpy_sessions: Arc::new(Mutex::new(Vec::new())),
            scrcpy_last_alert: Arc::new(Mutex::new(None)),
        })
    }

    pub fn record_error(&self, source: &str, message: impl Into<String>) {
        let msg = message.into().trim().to_string();
        if msg.is_empty() {
            return;
        }
        let mut log = self.error_log.lock().unwrap();
        if let Some(last) = log.back() {
            if last.source == source && last.message == msg {
                return;
            }
        }
        if log.len() >= 200 {
            log.pop_front();
        }
        log.push_back(AppErrorEntry {
            timestamp: Local::now().format("%H:%M:%S").to_string(),
            source: source.to_string(),
            message: msg,
        });
    }

    pub fn get_error_log(&self) -> Vec<AppErrorEntry> {
        self.error_log.lock().unwrap().iter().cloned().collect()
    }

    pub fn error_log_count(&self) -> usize {
        self.error_log.lock().unwrap().len()
    }

    pub fn clear_error_log(&self) {
        self.error_log.lock().unwrap().clear();
    }

    pub fn set_processes_active(self: &Arc<Self>, active: bool) {
        let prev = self.processes_active.swap(active, Ordering::Relaxed);
        if prev != active {
            self.restart_stream();
        }
    }

    pub fn get_refresh_interval(&self) -> RefreshInterval {
        RefreshInterval::from_millis(self.refresh_interval_ms.load(Ordering::Relaxed))
    }

    pub fn set_refresh_interval(self: &Arc<Self>, interval: RefreshInterval) {
        let prev = self
            .refresh_interval_ms
            .swap(interval.millis(), Ordering::Relaxed);
        if prev != interval.millis() {
            self.restart_stream();
        }
    }

    pub fn get_connected_duration_str(&self) -> String {
        if let Ok(g) = self.inner.lock() {
            if g.latest.connected {
                if let Some((_, since)) = &g.connected_since {
                    let secs = since.elapsed().as_secs();
                    let h = secs / 3600;
                    let m = (secs % 3600) / 60;
                    let s = secs % 60;
                    return format!("{h:02}:{m:02}:{s:02}");
                }
            }
        }
        "00:00:00".to_string()
    }

    pub fn set_repaint_ctx(&self, ctx: egui::Context) {
        if let Ok(mut guard) = self.repaint_ctx.lock() {
            *guard = Some(ctx);
        }
    }

    fn request_repaint(&self) {
        if let Ok(guard) = self.repaint_ctx.lock() {
            if let Some(ctx) = guard.as_ref() {
                ctx.request_repaint();
            }
        }
    }

    #[allow(dead_code)]
    pub fn has_scrcpy(&self) -> bool {
        self.scrcpy_path.as_ref().is_some_and(|p| p.is_file())
    }

    fn register_scrcpy_session(
        &self,
        pid: u32,
        no_window: bool,
        stopped_by_user: Arc<AtomicBool>,
        child: Arc<Mutex<std::process::Child>>,
    ) {
        if let Ok(mut list) = self.scrcpy_sessions.lock() {
            list.push(TrackedScrcpySession {
                pid,
                no_window,
                stopped_by_user,
                child,
            });
        }
    }

    pub fn active_scrcpy_count(&self) -> usize {
        self.scrcpy_sessions.lock().map(|l| l.len()).unwrap_or(0)
    }

    pub fn take_scrcpy_alert(&self) -> Option<String> {
        self.scrcpy_last_alert
            .lock()
            .ok()
            .and_then(|mut a| a.take())
    }

    pub fn stop_all_scrcpy_sessions(&self) -> ActionResult {
        let sessions = if let Ok(mut list) = self.scrcpy_sessions.lock() {
            std::mem::take(&mut *list)
        } else {
            Vec::new()
        };
        let count = sessions.len();
        for sess in sessions {
            sess.stopped_by_user.store(true, Ordering::Relaxed);
            if let Ok(mut c) = sess.child.lock() {
                let _ = c.kill();
            }
        }
        self.request_repaint();
        if count == 0 {
            ActionResult::ok(tr(
                "No active Scrcpy sessions to stop.",
                "No hay sesiones activas de Scrcpy para detener.",
            ))
        } else if is_en() {
            ActionResult::ok(format!("Stopped {count} active Scrcpy session(s)."))
        } else {
            ActionResult::ok(format!(
                "Se detuvieron {count} sesión(es) activa(s) de Scrcpy."
            ))
        }
    }

    pub fn get_serial(&self) -> Option<String> {
        self.inner.lock().ok().and_then(|g| g.serial.clone())
    }

    pub fn set_serial(&self, serial: Option<String>) {
        if let Ok(mut g) = self.inner.lock() {
            g.serial = serial.filter(|s| !s.trim().is_empty());
        }
    }

    pub fn get_latest(&self) -> PhoneStats {
        self.inner
            .lock()
            .map(|g| g.latest.clone())
            .unwrap_or_default()
    }

    pub fn is_history_paused(&self) -> bool {
        self.inner.lock().map(|g| g.history_paused).unwrap_or(false)
    }

    pub fn toggle_history_pause(&self) -> ActionResult {
        let mut paused = false;
        if let Ok(mut g) = self.inner.lock() {
            g.history_paused = !g.history_paused;
            paused = g.history_paused;
        }
        ActionResult::ok(if paused {
            tr(
                "Recording history paused.",
                "Grabación de historial en pausa.",
            )
        } else {
            tr(
                "Recording history resumed.",
                "Grabación de historial reanudada.",
            )
        })
    }

    pub fn clear_history(&self) -> ActionResult {
        if let Ok(mut g) = self.inner.lock() {
            g.history.clear();
        }
        ActionResult::ok(tr(
            "Performance history reset.",
            "Historial de rendimiento reiniciado.",
        ))
    }

    pub fn get_history_snapshot(
        &self,
        window_seconds: i64,
    ) -> (Vec<HistorySample>, HistorySummary) {
        let snapshot: Vec<HistorySample> = if let Ok(g) = self.inner.lock() {
            if window_seconds > 0 {
                if let Some(last) = g.history.back() {
                    let cutoff = last.epoch_sec - window_seconds as f64;
                    g.history
                        .iter()
                        .skip_while(|s| s.epoch_sec < cutoff)
                        .cloned()
                        .collect()
                } else {
                    Vec::new()
                }
            } else {
                g.history.iter().cloned().collect()
            }
        } else {
            Vec::new()
        };

        if snapshot.is_empty() {
            return (
                snapshot,
                HistorySummary {
                    duration_str: "0 s".to_string(),
                    ..Default::default()
                },
            );
        }

        let count = snapshot.len();
        let elapsed =
            (snapshot.last().unwrap().epoch_sec - snapshot.first().unwrap().epoch_sec).max(0.0);
        let duration_str = if elapsed >= 60.0 {
            format_uptime(Some(elapsed))
        } else {
            format!("{} s", elapsed as i64)
        };

        let cpu_avg = round1(snapshot.iter().map(|s| s.cpu_pct).sum::<f64>() / count as f64);
        let cpu_max = round1(snapshot.iter().map(|s| s.cpu_pct).fold(0.0_f64, f64::max));
        let cpu_min = round1(
            snapshot
                .iter()
                .map(|s| s.cpu_pct)
                .fold(100.0_f64, f64::min)
                .min(cpu_max),
        );
        let ram_avg = round1(snapshot.iter().map(|s| s.ram_used_pct).sum::<f64>() / count as f64);
        let ram_max = round1(
            snapshot
                .iter()
                .map(|s| s.ram_used_pct)
                .fold(0.0_f64, f64::max),
        );
        let ram_min_free_mb = snapshot.iter().map(|s| s.ram_free_mb).min().unwrap_or(0);

        let temps: Vec<f64> = snapshot.iter().filter_map(|s| s.temp_c).collect();
        let temp_avg = if temps.is_empty() {
            None
        } else {
            Some(round1(temps.iter().sum::<f64>() / temps.len() as f64))
        };
        let temp_max = temps.iter().copied().reduce(f64::max).map(round1);
        let temp_min = temps.iter().copied().reduce(f64::min).map(round1);

        let watts_vals: Vec<f64> = snapshot
            .iter()
            .filter_map(|s| s.charge_watts)
            .filter(|w| *w > 0.05)
            .collect();
        let watts_avg = if watts_vals.is_empty() {
            None
        } else {
            Some(round1(
                watts_vals.iter().sum::<f64>() / watts_vals.len() as f64,
            ))
        };
        let watts_max = watts_vals.iter().copied().reduce(f64::max).map(round1);

        let bats: Vec<&HistorySample> = snapshot
            .iter()
            .filter(|s| s.battery_pct.is_some())
            .collect();
        let bat_rate_per_hour = if bats.len() >= 4 {
            let dt = bats.last().unwrap().epoch_sec - bats.first().unwrap().epoch_sec;
            if dt >= 30.0 {
                let dh = dt / 3600.0;
                let diff = bats.last().unwrap().battery_pct.unwrap()
                    - bats.first().unwrap().battery_pct.unwrap();
                Some(round1(diff as f64 / dh))
            } else {
                None
            }
        } else {
            None
        };

        let rx_total_mb = round2(
            ((snapshot.last().unwrap().rx_bytes - snapshot.first().unwrap().rx_bytes).max(0)
                as f64)
                / (1024.0 * 1024.0),
        );
        let tx_total_mb = round2(
            ((snapshot.last().unwrap().tx_bytes - snapshot.first().unwrap().tx_bytes).max(0)
                as f64)
                / (1024.0 * 1024.0),
        );
        let rx_peak_kbps = round1(snapshot.iter().map(|s| s.rx_kbps).fold(0.0_f64, f64::max));
        let tx_peak_kbps = round1(snapshot.iter().map(|s| s.tx_kbps).fold(0.0_f64, f64::max));

        let gpu_vals: Vec<f64> = snapshot.iter().filter_map(|s| s.gpu_pct).collect();
        let gpu_avg = if gpu_vals.is_empty() {
            None
        } else {
            Some(round1(gpu_vals.iter().sum::<f64>() / gpu_vals.len() as f64))
        };
        let gpu_max = gpu_vals.iter().copied().reduce(f64::max).map(round1);

        (
            snapshot,
            HistorySummary {
                count,
                duration_str,
                cpu_avg,
                cpu_max,
                cpu_min,
                ram_avg,
                ram_max,
                ram_min_free_mb,
                temp_avg,
                temp_max,
                temp_min,
                watts_avg,
                watts_max,
                bat_rate_per_hour,
                rx_total_mb,
                tx_total_mb,
                rx_peak_kbps,
                tx_peak_kbps,
                gpu_avg,
                gpu_max,
            },
        )
    }

    pub fn build_history_csv(&self) -> String {
        let snapshot = self
            .inner
            .lock()
            .map(|g| g.history.clone())
            .unwrap_or_default();
        let mut out = String::from(
            "Hora,CPU_Pct,CPU_Kernel_Pct,CPU_GHz,RAM_Usada_Pct,RAM_Libre_MB,Bateria_Pct,Temperatura_C,Potencia_W,Descarga_KBs,Subida_KBs,Salud_Score\n",
        );
        for s in snapshot {
            let ghz = s.cpu_ghz.map(|v| format!("{v:.2}")).unwrap_or_default();
            let bat = s.battery_pct.map(|v| v.to_string()).unwrap_or_default();
            let tmp = s.temp_c.map(|v| format!("{v:.1}")).unwrap_or_default();
            let watts = s
                .charge_watts
                .map(|v| format!("{v:.2}"))
                .unwrap_or_default();
            out.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{},{}\n",
                s.time_str,
                s.cpu_pct,
                s.cpu_sys_pct,
                ghz,
                s.ram_used_pct,
                s.ram_free_mb,
                bat,
                tmp,
                watts,
                s.rx_kbps,
                s.tx_kbps,
                s.health_score
            ));
        }
        out
    }

    pub fn start_streaming_loop(self: &Arc<Self>) {
        let eng = Arc::clone(self);
        thread::spawn(move || {
            while !eng.stop_flag.load(Ordering::Relaxed) {
                let serial = eng.get_serial().or_else(|| {
                    let devs = eng.list_devices();
                    devs.into_iter().find(|d| d.state == "device").map(|d| {
                        eng.set_serial(Some(d.serial.clone()));
                        d.serial
                    })
                });

                let Some(serial) = serial else {
                    eng.publish_disconnected(tr(
                        "Connect an Android phone via USB (Debug USB) or Wi-Fi ADB.",
                        "Conecta un teléfono Android por USB (Depuración USB) o Wi-Fi ADB.",
                    ));
                    thread::sleep(Duration::from_millis(1800));
                    continue;
                };

                let before_gen = eng.stream_gen.lock().map(|g| *g).unwrap_or(0);
                eng.run_stream_for_device(&serial);
                let after_gen = eng.stream_gen.lock().map(|g| *g).unwrap_or(0);
                if !eng.stop_flag.load(Ordering::Relaxed) && after_gen == before_gen {
                    thread::sleep(Duration::from_millis(1200));
                }
            }
        });
    }

    pub fn restart_stream(self: &Arc<Self>) {
        if let Ok(mut gen) = self.stream_gen.lock() {
            *gen += 1;
        }
        self.kill_active_stream();
    }

    pub fn shutdown(&self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        self.kill_active_stream();
    }

    fn kill_active_stream(&self) {
        let pid = self
            .inner
            .lock()
            .ok()
            .and_then(|mut g| g.active_stream_pid.take());
        if let Some(pid) = pid {
            let stop_now = self.stop_flag.load(Ordering::Relaxed);
            let kill_fn = move || {
                let mut cmd = Command::new("taskkill");
                cmd.args(["/PID", &pid.to_string(), "/T", "/F"]);
                #[cfg(windows)]
                cmd.creation_flags(CREATE_NO_WINDOW);
                let _ = cmd.output();
            };
            if stop_now {
                kill_fn();
            } else {
                thread::spawn(kill_fn);
            }
        }
    }

    fn publish_disconnected(&self, reason: &str) {
        if let Ok(mut g) = self.inner.lock() {
            g.connected_since = None;
            g.latest = PhoneStats {
                connected: false,
                error: reason.to_string(),
                timestamp: Local::now().format("%H:%M:%S").to_string(),
                ..Default::default()
            };
        }
        self.request_repaint();
    }

    fn run_stream_for_device(&self, serial: &str) {
        let my_gen = self.stream_gen.lock().map(|g| *g).unwrap_or(0);
        let transport = if is_wireless_serial(serial) {
            "Wi-Fi"
        } else {
            "USB"
        };
        let pc_name = std::env::var("COMPUTERNAME")
            .unwrap_or_else(|_| "PC".to_string())
            .replace('\'', "");
        let interval = self.get_refresh_interval();
        let sleep_arg = interval.shell_sleep_arg();
        let hb_mod = if interval == RefreshInterval::Sec1 {
            2
        } else {
            1
        };
        let top_mod = if self.processes_active.load(Ordering::Relaxed) {
            1
        } else {
            4
        };
        let has_static_cache = self
            .inner
            .lock()
            .ok()
            .and_then(|g| g.cached_static.as_ref().map(|c| c.serial == serial))
            .unwrap_or(false);

        let static_init = if has_static_cache {
            ""
        } else {
            "brand=$(getprop ro.product.brand 2>/dev/null); \
model=$(getprop ro.product.model 2>/dev/null); \
mkt=$(for mp in msc.config.marketing_name ro.config.marketing_name ro.tranos.product.name ro.transsion.market.name ro.product.System.marketname ro.product.marketname ro.vendor.product.marketname ro.product.vendor.marketname ro.product.oplus.market.name ro.vivo.market.name; do v=$(getprop $mp 2>/dev/null); [ -n \"$v\" ] && { echo \"$v\"; break; }; done); \
rel=$(getprop ro.build.version.release 2>/dev/null); \
sdk=$(getprop ro.build.version.sdk 2>/dev/null); \
cores=$(nproc 2>/dev/null); \
soc_mfg=$(getprop ro.soc.manufacturer 2>/dev/null); \
soc_mod=$(getprop ro.soc.model 2>/dev/null); \
chip=$(getprop ro.hardware.chipname 2>/dev/null); \
hw=$(getprop ro.hardware 2>/dev/null); \
plat=$(getprop ro.board.platform 2>/dev/null); \
abi=$(getprop ro.product.cpu.abi 2>/dev/null); \
cpuhw=$(grep -m1 '^Hardware' /proc/cpuinfo 2>/dev/null | sed 's/.*:[[:space:]]*//'); \
maxkhz=$(cat /sys/devices/system/cpu/cpu*/cpufreq/cpuinfo_max_freq 2>/dev/null | sort -nr | head -n1); \
coremax=$(for d in /sys/devices/system/cpu/cpu[0-9]*; do [ -r \"$d/cpufreq/cpuinfo_max_freq\" ] && { read -r cm < \"$d/cpufreq/cpuinfo_max_freq\" && echo \"${d##*/cpu}:$cm\"; } 2>/dev/null; done | tr '\\n' ' '); "
        };
        let static_emit = if has_static_cache {
            ""
        } else {
            "if [ $n -eq 0 ]; then \
echo '=== DEVICE ==='; echo \"$brand\"; echo \"$model\"; echo \"$rel\"; echo \"$sdk\"; echo \"$cores\"; echo \"$mkt\"; \
echo '=== CPUINFO ==='; echo \"mfg=$soc_mfg\"; echo \"mod=$soc_mod\"; echo \"chip=$chip\"; echo \"hw=$hw\"; echo \"plat=$plat\"; echo \"abi=$abi\"; echo \"cpuhw=$cpuhw\"; echo \"max=$maxkhz\"; echo \"coremax=$coremax\"; \
fi; "
        };

        let stream_script = format!(
            "{static_init}\
n=0; \
while true; do \
echo '=== TICK ==='; \
{static_emit}\
echo '=== CPUFREQ ==='; for d in /sys/devices/system/cpu/cpu[0-9]*; do [ -r \"$d/cpufreq/scaling_cur_freq\" ] && {{ read -r cf < \"$d/cpufreq/scaling_cur_freq\" && echo \"${{d##*/cpu}}=$cf\"; }} 2>/dev/null; done; \
echo '=== GPU ==='; for gf in /sys/kernel/gpu/gpu_busy /sys/kernel/gpu/gpu_clock /sys/kernel/gpu/gpu_model /sys/class/kgsl/kgsl-3d0/gpu_busy_percentage /sys/class/kgsl/kgsl-3d0/gpubusy /sys/class/kgsl/kgsl-3d0/gpuclk /sys/class/kgsl/kgsl-3d0/devfreq/cur_freq /sys/module/ged/parameters/gpu_loading /sys/kernel/ged/hal/gpu_utilization /sys/kernel/ged/hal/current_freqency /sys/class/devfreq/gpufreq/cur_freq /sys/class/devfreq/gpufreq/mali_ondemand/utilization /sys/class/misc/mali0/device/utilization /sys/class/devfreq/*mali*/cur_freq /sys/class/devfreq/*mali*/utilization /sys/class/devfreq/*gpu*/cur_freq /sys/class/devfreq/*gpu*/load; do [ -r \"$gf\" ] && {{ read -r gv < \"$gf\" && echo \"$gf=$gv\"; }} 2>/dev/null; done; \
if [ $((n % 2)) -eq 0 ]; then echo '=== FPS ==='; if [ -r /sys/class/drm/sde-crtc-0/measured_fps ]; then {{ read -r mf < /sys/class/drm/sde-crtc-0/measured_fps && echo \"$mf\"; }} 2>/dev/null; else dumpsys SurfaceFlinger --latency 2>/dev/null; fi; fi; \
echo '=== UPTIME ==='; {{ read -r up < /proc/uptime && echo \"$up\"; }} 2>/dev/null; \
echo '=== CPUSTAT ==='; while read -r ck crest; do case \"$ck\" in cpu*) echo \"$ck $crest\";; *) break;; esac; done < /proc/stat 2>/dev/null; \
echo '=== BATTERY ==='; dumpsys battery 2>/dev/null; \
echo '=== POWER ==='; for f in /sys/class/power_supply/usb/voltage_now /sys/class/power_supply/usb/input_current_now /sys/class/power_supply/usb/current_now /sys/class/power_supply/Usb/voltage_now /sys/class/power_supply/Usb/current_now /sys/class/power_supply/Mains/current_now /sys/class/power_supply/ac/current_now /sys/class/power_supply/main/current_now /sys/class/power_supply/charger/voltage_now /sys/class/power_supply/charger/current_now /sys/class/power_supply/mtk-master-charger/voltage_now /sys/class/power_supply/mtk-master-charger/current_now /sys/class/hw_power/charger/charge_data/vbus /sys/class/hw_power/charger/charge_data/ibus /sys/class/oplus_chg/battery/bcc_current /sys/class/power_supply/battery/current_now /sys/class/power_supply/battery/current_avg /sys/class/power_supply/battery/BatteryAverageCurrent /sys/class/power_supply/Battery/current_now /sys/class/power_supply/Battery/voltage_now /sys/class/power_supply/bms/current_now /sys/class/power_supply/battery/power_now /sys/class/power_supply/Battery/power_now; do [ -r \"$f\" ] && {{ read -r pv < \"$f\" && echo \"$f=$pv\"; }} 2>/dev/null; done; \
echo '=== PROCMEM ==='; while IFS= read -r mln; do case \"$mln\" in MemTotal:*|MemAvailable:*|MemFree:*|Buffers:*|Cached:*|SReclaimable:*|SwapTotal:*|SwapFree:*) echo \"$mln\";; esac; done < /proc/meminfo 2>/dev/null; \
if [ $((n % 10)) -eq 0 ]; then echo '=== STORAGE ==='; df -k /data 2>/dev/null; fi; \
echo '=== NET ==='; while IFS= read -r nln; do echo \"$nln\"; done < /proc/net/dev 2>/dev/null; \
if [ $((n % {top_mod})) -eq 0 ]; then echo '=== TOP ==='; top -n 1 -b -m 15 2>/dev/null; fi; \
echo '=== END_TICK ==='; \
n=$((n + 1)); \
if [ $((n % {hb_mod})) -eq 0 ]; then \
am broadcast -a com.monitortelefono.companion.PC_HEARTBEAT -p com.monitortelefono.companion --es pc '{pc_name}' --es transport '{transport}' >/dev/null 2>&1 & \
fi; \
sleep {sleep_arg}; \
done"
        );

        let mut cmd = Command::new(&self.adb_path);
        cmd.args(["-s", serial, "shell", &stream_script])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let Ok(mut child) = cmd.spawn() else {
            self.publish_disconnected(tr(
                "Failed to execute adb.exe.",
                "No se pudo ejecutar adb.exe.",
            ));
            return;
        };

        if let Ok(mut g) = self.inner.lock() {
            g.active_stream_pid = Some(child.id());
        }

        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            let mut tick_buf = String::with_capacity(8192);
            let mut in_tick = false;

            for line_res in reader.lines() {
                if self.stop_flag.load(Ordering::Relaxed) {
                    break;
                }
                let cur_gen = self.stream_gen.lock().map(|g| *g).unwrap_or(0);
                if cur_gen != my_gen {
                    break;
                }
                let Ok(line) = line_res else {
                    break;
                };
                let trimmed = line.trim_end_matches('\r');
                if trimmed == "=== TICK ===" {
                    tick_buf.clear();
                    in_tick = true;
                    continue;
                }
                if trimmed == "=== END_TICK ===" && in_tick {
                    in_tick = false;
                    self.process_raw_tick(serial, transport, &tick_buf);
                    continue;
                }
                if in_tick {
                    tick_buf.push_str(trimmed);
                    tick_buf.push('\n');
                }
            }
        }

        let _ = child.kill();
        let _ = child.wait();
        if let Ok(mut g) = self.inner.lock() {
            g.active_stream_pid = None;
        }

        let cur_gen = self.stream_gen.lock().map(|g| *g).unwrap_or(0);
        if !self.stop_flag.load(Ordering::Relaxed)
            && cur_gen == my_gen
            && self.get_serial().as_deref() == Some(serial)
        {
            self.publish_disconnected(
                &(if is_en() {
                    format!("Lost connection with {serial}. Waiting for reconnection...")
                } else {
                    format!("Se perdió la conexión con {serial}. Esperando reconexión...")
                }),
            );
            self.set_serial(None);
        }
    }

    fn process_raw_tick(&self, serial: &str, transport: &str, raw: &str) {
        let mut sections: HashMap<&str, &str> = HashMap::with_capacity(12);
        let mut cur_key: Option<&str> = None;
        let mut content_start = 0usize;
        let mut offset = 0usize;

        for raw_line in raw.split_inclusive('\n') {
            let line_end = offset + raw_line.len();
            let line = raw_line.trim_end_matches(['\r', '\n']);
            if line.starts_with("=== ") && line.ends_with(" ===") && line.len() > 8 {
                if let Some(k) = cur_key.take() {
                    sections.insert(k, &raw[content_start..offset]);
                }
                cur_key = Some(line[4..line.len() - 4].trim());
                content_start = line_end;
            }
            offset = line_end;
        }
        if let Some(k) = cur_key {
            sections.insert(k, &raw[content_start..raw.len()]);
        }

        let Some(&bat_text) = sections.get("BATTERY") else {
            return;
        };

        // Dispositivo y metadatos estáticos de CPU (cacheados tras el tick inicial)
        let parsed_new_static = sections.get("DEVICE").map(|dev_sec| {
            let mut dev_it = dev_sec.lines().map(str::trim);
            let brand = dev_it.next().unwrap_or("");
            let model = dev_it.next().filter(|s| !s.is_empty()).unwrap_or("Android");
            let android_ver = dev_it.next().unwrap_or("").to_string();
            let sdk_ver = dev_it.next().unwrap_or("").to_string();
            let cores = dev_it.next().and_then(|s| s.parse::<i32>().ok());
            let mkt = dev_it.next().unwrap_or("").trim();
            let full_model = format_brand_market_model(brand, model, mkt);
            let cpu_meta = parse_static_cpu_meta(sections.get("CPUINFO").copied().unwrap_or(""));
            CachedDeviceStatic {
                serial: serial.to_string(),
                full_model,
                android_ver,
                sdk_ver,
                cores,
                cpu_meta,
            }
        });

        let static_info = if let Some(st) = parsed_new_static {
            if let Ok(mut g) = self.inner.lock() {
                g.cached_static = Some(st.clone());
            }
            st
        } else if let Some(cached) = self.inner.lock().ok().and_then(|g| {
            g.cached_static
                .as_ref()
                .filter(|c| c.serial == serial)
                .cloned()
        }) {
            cached
        } else {
            CachedDeviceStatic {
                serial: serial.to_string(),
                full_model: "Android".to_string(),
                android_ver: String::new(),
                sdk_ver: String::new(),
                cores: None,
                cpu_meta: parse_static_cpu_meta(""),
            }
        };

        let (cpu_cur_ghz, core_freqs) = parse_cpufreq_live(
            sections.get("CPUFREQ").copied().unwrap_or(""),
            &static_info.cpu_meta,
        );
        let has_fps_sec = sections.contains_key("FPS");
        let (gpu_load_pct, gpu_freq_mhz, gpu_model_parsed, parsed_fps) =
            crate::adb_features::parse_gpu_and_fps(
                sections.get("GPU").copied().unwrap_or(""),
                sections.get("FPS").copied().unwrap_or(""),
            );
        let full_model = static_info.full_model;
        let android_ver = static_info.android_ver;
        let sdk_ver = static_info.sdk_ver;
        let cores = static_info.cores;
        let cpu_name = static_info.cpu_meta.cpu_name;
        let cpu_abi = static_info.cpu_meta.cpu_abi;
        let cpu_max_ghz = static_info.cpu_meta.cpu_max_ghz;

        // Uptime
        let uptime_sec = sections
            .get("UPTIME")
            .and_then(|s| s.split_whitespace().next())
            .and_then(|t| t.parse::<f64>().ok());

        // Batería (single-pass sin Regex)
        let bat = parse_battery_dump(bat_text);
        let bat_level = bat.level;
        let temp_tenths = bat.temp_tenths;
        let status_code = bat.status;
        let health_code = bat.health;
        let voltage_raw = bat.voltage_raw;
        let max_chg_curr = bat.max_chg_curr;
        let max_chg_volt = bat.max_chg_volt;
        let ac_pow = bat.ac_pow;
        let usb_pow = bat.usb_pow;
        let wl_pow = bat.wl_pow;

        let temp_c = temp_tenths.map(|v| round1(v as f64 / 10.0));
        let voltage_v = voltage_raw.filter(|v| *v > 0).map(|v| {
            let div = if v > 100_000 { 1_000_000.0 } else { 1000.0 };
            round2(v as f64 / div)
        });
        let power_text = sections.get("POWER").copied().unwrap_or("");
        let (charge_watts, charge_watts_is_max, charge_current_ma) = compute_charging_watts(
            status_code,
            ac_pow || usb_pow || wl_pow,
            voltage_v,
            max_chg_curr,
            max_chg_volt,
            power_text,
        );
        let bat_status = match status_code {
            Some(2) => tr("Loading", "Cargando"),
            Some(3) => tr("In use", "En uso"),
            Some(4) => tr("Not loaded", "Sin carga"),
            Some(5) => tr("Complete", "Completa"),
            _ => tr("Unknown", "Desconocido"),
        }
        .to_string();
        let bat_health = match health_code {
            Some(2) => tr("Good", "Buena"),
            Some(3) => tr("Overheated", "Sobrecalentada"),
            Some(4) => "Degradada",
            Some(5) => tr("Overstrained", "Sobretensión"),
            Some(7) => tr("Cold", "Fría"),
            _ => tr("Good", "Buena"),
        }
        .to_string();
        let power_source = if ac_pow {
            tr("Current CA", "Corriente CA")
        } else if wl_pow {
            tr("Wireless", "Inalámbrica")
        } else if usb_pow {
            tr("USB port", "Puerto USB")
        } else {
            tr("Battery", "Batería")
        }
        .to_string();

        // RAM (single-pass sin Regex)
        let proc_mem = sections.get("PROCMEM").copied().unwrap_or("");
        let pm = parse_procmem_kb(proc_mem);
        let mem_total_kb = pm.total;
        let mem_avail_kb = pm.avail;
        let mem_free_kb = pm.free;
        let buffers_kb = pm.buffers;
        let cached_kb = pm.cached;
        let sreclaim_kb = pm.sreclaim;
        let swap_total_kb = pm.swap_total;
        let swap_free_kb = pm.swap_free;

        let total_mb = (mem_total_kb as f64 / 1024.0).round() as i32;
        let free_mb = ((if mem_avail_kb > 0 {
            mem_avail_kb
        } else {
            mem_free_kb
        }) as f64
            / 1024.0)
            .round() as i32;
        let strict_free_mb =
            ((mem_free_kb as f64 / 1024.0).round() as i32).clamp(0, free_mb.max(0));
        let ram_in_use_mb = (total_mb - free_mb).max(0);
        let raw_cache_mb = ((buffers_kb + cached_kb + sreclaim_kb) as f64 / 1024.0).round() as i32;
        let ram_cached_mb = if mem_avail_kb > 0 {
            (free_mb - strict_free_mb).max(0)
        } else {
            raw_cache_mb.clamp(0, (total_mb - strict_free_mb).max(0))
        };
        let swap_total_mb = (swap_total_kb as f64 / 1024.0).round() as i32;
        let swap_used_mb = (((swap_total_kb - swap_free_kb).max(0)) as f64 / 1024.0).round() as i32;
        let ram_used_pct = if total_mb > 0 {
            (((total_mb - free_mb) as f64 * 100.0) / total_mb as f64)
                .round()
                .clamp(0.0, 100.0) as i32
        } else {
            0
        };

        // Almacenamiento (cadencia cada 10 ticks con caché en memoria)
        let parsed_storage = sections.get("STORAGE").map(|s| parse_df_kb(s));

        // CPU y Procesos (cadencia adaptativa de `top`)
        let has_top_section = sections.contains_key("TOP");
        let top_text = sections.get("TOP").copied().unwrap_or("");
        let mut cpu_total = 0.0;
        let mut cpu_user = 0.0;
        let mut cpu_sys = 0.0;

        let mut processes = Vec::new();
        if has_top_section {
            static TOP_CPU_RE: OnceLock<Regex> = OnceLock::new();
            let top_re = TOP_CPU_RE.get_or_init(|| {
                Regex::new(r"(\d+)%cpu\s+(\d+)%user\s+\d+%nice\s+(\d+)%sys\s+(\d+)%idle").unwrap()
            });
            if let Some(c) = top_re.captures(top_text) {
                let cap = c[1].parse::<f64>().unwrap_or(100.0).max(100.0);
                let u = c[2].parse::<f64>().unwrap_or(0.0);
                let s = c[3].parse::<f64>().unwrap_or(0.0);
                let idl = c[4].parse::<f64>().unwrap_or(0.0);
                cpu_user = round1((u / cap) * 100.0);
                cpu_sys = round1((s / cap) * 100.0);
                cpu_total = round1((((cap - idl) / cap) * 100.0).clamp(0.0, 100.0));
            }

            static PROC_RE: OnceLock<Regex> = OnceLock::new();
            let proc_re = PROC_RE.get_or_init(|| {
                Regex::new(r"^\s*(\d+)\s+\S+\s+\S+\s+\S+\s+\S+\s+\S+\s+\S+\s+\S+\s+([\d.]+)\s+([\d.]+)\s+\S+\s+(.+)$")
                    .unwrap()
            });
            processes.reserve(16);
            let mut in_table = false;
            for ln in top_text.lines() {
                if ln.contains("PID")
                    && (ln.contains("ARGS") || ln.contains("NAME") || ln.contains("CMD"))
                {
                    in_table = true;
                    continue;
                }
                if !in_table || ln.trim().is_empty() {
                    continue;
                }
                let Some(m) = proc_re.captures(ln) else {
                    continue;
                };
                let cmd = m[4].trim();
                if cmd.starts_with("top -n 1")
                    || cmd == "top"
                    || cmd.contains("getprop ro.product.brand")
                    || cmd.contains("=== TICK ===")
                {
                    continue;
                }
                let pid = m[1].parse::<i32>().unwrap_or(0);
                let p_cpu = m[2].parse::<f64>().unwrap_or(0.0);
                let p_mem = m[3].parse::<f64>().unwrap_or(0.0);
                let pkg_cand = cmd.split(':').next().unwrap_or("").trim();
                let stoppable = is_stoppable_package(pkg_cand);
                let short_name: String = cmd.chars().take(75).collect();
                processes.push(ProcessItem {
                    pid,
                    name: short_name,
                    package: if stoppable {
                        pkg_cand.to_string()
                    } else {
                        String::new()
                    },
                    stoppable,
                    cpu_pct: p_cpu,
                    mem_pct: p_mem,
                });
                if processes.len() >= 15 {
                    break;
                }
            }
        }

        // Red (sin alloc de Vec por interfaz)
        let mut rx_bytes: i64 = 0;
        let mut tx_bytes: i64 = 0;
        for ln in sections.get("NET").copied().unwrap_or("").lines() {
            let Some((iface_raw, rest)) = ln.split_once(':') else {
                continue;
            };
            let iface = iface_raw.trim();
            if iface == "lo" || iface.starts_with("dummy") || iface.starts_with("tun") {
                continue;
            }
            if iface.starts_with("wlan")
                || iface.starts_with("swlan")
                || iface.starts_with("rmnet")
                || iface.starts_with("ccmni")
                || iface.starts_with("seth_lte")
                || iface.starts_with("hisinet")
                || iface.starts_with("pdp")
                || iface.starts_with("wwan")
                || iface.starts_with("eth")
                || iface.starts_with("rndis")
            {
                let mut cols = rest.split_whitespace();
                let rxb_opt = cols.next().and_then(|s| s.parse::<i64>().ok());
                let txb_opt = cols.nth(7).and_then(|s| s.parse::<i64>().ok());
                if let (Some(rxb), Some(txb)) = (rxb_opt, txb_opt) {
                    rx_bytes += rxb;
                    tx_bytes += txb;
                }
            }
        }

        let now_instant = Instant::now();
        let now_epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);
        let now_time_str = Local::now().format("%H:%M:%S").to_string();
        let mut rx_kbps = 0.0;
        let mut tx_kbps = 0.0;

        let cpu_stat_text = sections.get("CPUSTAT").copied().unwrap_or("");
        let mut global_jiffies: Option<(i64, i64, i64, i64, i64)> = None;
        let mut cur_core_jiffies: Vec<(usize, i64, i64)> = Vec::with_capacity(16);
        for st_line in cpu_stat_text.lines() {
            let mut it = st_line.split_whitespace();
            let Some(tag) = it.next().and_then(|t| t.strip_prefix("cpu")) else {
                continue;
            };
            let mut vals = [0i64; 7];
            let mut ok = true;
            for slot in &mut vals {
                if let Some(v) = it.next().and_then(|s| s.parse::<i64>().ok()) {
                    *slot = v;
                } else {
                    ok = false;
                    break;
                }
            }
            if !ok {
                continue;
            }
            let usr_j = vals[0] + vals[1];
            let sys_j = vals[2] + vals[5] + vals[6];
            let idle_j = vals[3] + vals[4];
            let tot_j = usr_j + sys_j + idle_j;
            if tag.is_empty() {
                global_jiffies = Some((tot_j, usr_j, sys_j, idle_j, vals[4]));
            } else if let Ok(cidx) = tag.parse::<usize>() {
                cur_core_jiffies.push((cidx, tot_j, idle_j));
            }
        }
        let mut cpu_iowait = 0.0;
        let mut core_usage_map: HashMap<usize, f64> = HashMap::with_capacity(16);

        if let Ok(mut g) = self.inner.lock() {
            let (sto_size_kb, sto_used_kb, sto_avail_kb, sto_pct) = if let Some(st) = parsed_storage
            {
                g.cached_storage = Some((serial.to_string(), st));
                st
            } else if let Some((c_ser, st)) = &g.cached_storage {
                if c_ser == serial {
                    *st
                } else {
                    (0, 0, 0, 0)
                }
            } else {
                (0, 0, 0, 0)
            };

            if !has_top_section && g.latest.serial == serial {
                processes = g.latest.processes.clone();
            }
            if let Some((tot_j, usr_j, sys_j, idle_j, iow_j)) = global_jiffies {
                if let Some((prev_ser, prev)) = &g.prev_cpu {
                    if prev_ser == serial {
                        let d_tot = tot_j - prev.total;
                        let d_usr = usr_j - prev.user;
                        let d_sys = sys_j - prev.sys;
                        let d_idl = idle_j - prev.idle;
                        let d_iow = (iow_j - prev.iowait).max(0);
                        if d_tot > 0 {
                            cpu_total = round1(
                                (((d_tot - d_idl) as f64 * 100.0) / d_tot as f64).clamp(0.0, 100.0),
                            );
                            cpu_user = round1(((d_usr as f64 * 100.0) / d_tot as f64).max(0.0));
                            cpu_sys = round1(((d_sys as f64 * 100.0) / d_tot as f64).max(0.0));
                            cpu_iowait =
                                round1(((d_iow as f64 * 100.0) / d_tot as f64).clamp(0.0, 100.0));
                        }
                        for &(cidx, c_tot, c_idl) in &cur_core_jiffies {
                            if let Some(&(_, p_tot, p_idl)) =
                                prev.cores.iter().find(|&&(pi, _, _)| pi == cidx)
                            {
                                let cd_tot = c_tot - p_tot;
                                let cd_idl = c_idl - p_idl;
                                if cd_tot > 0 {
                                    let pct = round1(
                                        (((cd_tot - cd_idl) as f64 * 100.0) / cd_tot as f64)
                                            .clamp(0.0, 100.0),
                                    );
                                    core_usage_map.insert(cidx, pct);
                                }
                            }
                        }
                    }
                }
                g.prev_cpu = Some((
                    serial.to_string(),
                    CpuPrev {
                        total: tot_j,
                        user: usr_j,
                        sys: sys_j,
                        idle: idle_j,
                        iowait: iow_j,
                        cores: cur_core_jiffies,
                    },
                ));
            } else if cpu_total == 0.0 && !processes.is_empty() {
                let div = cores.filter(|c| *c > 0).unwrap_or(4) as f64;
                cpu_total =
                    round1((processes.iter().map(|p| p.cpu_pct).sum::<f64>() / div).min(100.0));
            }

            let mut cpu_cores_live: Vec<CoreLiveStat> = Vec::new();
            let total_cores_n = cores
                .unwrap_or(0)
                .max(core_freqs.len() as i32)
                .max(core_usage_map.len() as i32)
                .clamp(0, 16) as usize;
            let fallback_max_mhz = cpu_max_ghz
                .map(|g| (g * 1000.0).round() as u32)
                .unwrap_or(0);
            for idx in 0..total_cores_n {
                let freq_entry = core_freqs.iter().find(|&&(i, _, _)| i == idx).copied();
                let cur_mhz = freq_entry.map(|(_, cur, _)| cur).unwrap_or(0);
                let max_mhz = freq_entry
                    .map(|(_, _, mx)| if mx > 0 { mx } else { fallback_max_mhz })
                    .unwrap_or(fallback_max_mhz);
                cpu_cores_live.push(CoreLiveStat {
                    index: idx,
                    usage_pct: core_usage_map.get(&idx).copied(),
                    cur_mhz,
                    max_mhz,
                });
            }

            if let Some((prev_ser, prev)) = &g.prev_net {
                if prev_ser == serial {
                    let dt = (now_instant - prev.at).as_secs_f64().max(0.2);
                    rx_kbps = round1(((rx_bytes - prev.rx_bytes).max(0) as f64) / 1024.0 / dt);
                    tx_kbps = round1(((tx_bytes - prev.tx_bytes).max(0) as f64) / 1024.0 / dt);
                }
            }
            g.prev_net = Some((
                serial.to_string(),
                NetPrev {
                    at: now_instant,
                    rx_bytes,
                    tx_bytes,
                },
            ));

            let display_fps = if has_fps_sec {
                parsed_fps.or(if g.latest.serial == serial {
                    g.latest.display_fps
                } else {
                    None
                })
            } else if g.latest.serial == serial {
                g.latest.display_fps
            } else {
                None
            };
            let gpu_model_live = if !gpu_model_parsed.is_empty() {
                gpu_model_parsed
            } else if g.latest.serial == serial {
                g.latest.gpu_model_live.clone()
            } else {
                String::new()
            };

            let (h_score, h_label, h_tips) =
                compute_health(cpu_total, ram_used_pct, temp_c, sto_pct, uptime_sec);

            let stats = PhoneStats {
                connected: true,
                error: String::new(),
                timestamp: now_time_str.clone(),
                serial: serial.to_string(),
                transport: transport.to_string(),
                model: full_model,
                android_version: android_ver,
                sdk_version: sdk_ver,
                cores,
                cpu_name,
                cpu_abi,
                cpu_cur_ghz,
                cpu_max_ghz,
                gpu_load_pct,
                gpu_freq_mhz,
                gpu_model_live,
                display_fps,
                uptime: format_uptime(uptime_sec),
                cpu_total_pct: cpu_total,
                cpu_user_pct: cpu_user,
                cpu_sys_pct: cpu_sys,
                cpu_iowait_pct: cpu_iowait,
                cpu_cores_live,
                ram_total_mb: total_mb,
                ram_free_mb: free_mb,
                ram_used_pct,
                ram_in_use_mb,
                ram_cached_mb,
                ram_strict_free_mb: strict_free_mb,
                swap_total_mb,
                swap_used_mb,
                battery_level: bat_level,
                temp_c,
                battery_status: bat_status,
                battery_health: bat_health,
                power_source,
                voltage_v,
                charge_watts,
                charge_watts_is_max,
                charge_current_ma,
                storage_size: format_kb(sto_size_kb as f64),
                storage_used: format_kb(sto_used_kb as f64),
                storage_avail: format_kb(sto_avail_kb as f64),
                storage_pct: sto_pct,
                net_rx_str: format_rate_kbps(rx_kbps),
                net_tx_str: format_rate_kbps(tx_kbps),
                net_rx_kbps: rx_kbps,
                net_tx_kbps: tx_kbps,
                health_score: h_score,
                health_label: h_label,
                health_tips: h_tips,
                processes,
            };

            if g.connected_since.as_ref().map(|(s, _)| s.as_str()) != Some(serial) {
                g.connected_since = Some((serial.to_string(), Instant::now()));
            }
            g.latest = stats;
            if !g.history_paused {
                if g.history.len() >= MAX_HISTORY_SAMPLES {
                    g.history.pop_front();
                }
                g.history.push_back(HistorySample {
                    epoch_sec: now_epoch,
                    time_str: now_time_str,
                    cpu_pct: cpu_total,
                    cpu_sys_pct: cpu_sys,
                    cpu_ghz: cpu_cur_ghz,
                    ram_used_pct: ram_used_pct as f64,
                    ram_free_mb: free_mb,
                    battery_pct: bat_level,
                    temp_c,
                    charge_watts,
                    rx_kbps,
                    tx_kbps,
                    rx_bytes,
                    tx_bytes,
                    health_score: h_score,
                    gpu_pct: gpu_load_pct,
                    gpu_mhz: gpu_freq_mhz,
                    display_fps,
                });
            }
        }

        self.request_repaint();
    }

    pub fn run_adb(&self, args: &[&str], serial: Option<&str>, timeout_ms: u64) -> (i32, String) {
        let mut cmd = Command::new(&self.adb_path);
        if let Some(ser) = serial.filter(|s| !s.is_empty()) {
            cmd.args(["-s", ser]);
        }
        cmd.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let Ok(mut child) = cmd.spawn() else {
            let msg = tr("Failed to execute adb.exe.", "No se pudo ejecutar adb.exe.").to_string();
            self.record_error("ADB", &msg);
            return (-1, msg);
        };

        let out_pipe = child.stdout.take();
        let err_pipe = child.stderr.take();
        let out_handle = thread::spawn(move || {
            let mut s = String::new();
            if let Some(mut p) = out_pipe {
                let _ = p.read_to_string(&mut s);
            }
            s
        });
        let err_handle = thread::spawn(move || {
            let mut s = String::new();
            if let Some(mut p) = err_pipe {
                let _ = p.read_to_string(&mut s);
            }
            s
        });

        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let out = out_handle.join().unwrap_or_default();
                    let err = err_handle.join().unwrap_or_default();
                    let code = status.code().unwrap_or(-1);
                    let combined = format!("{out}{err}");
                    if code != 0 {
                        let cmd_preview =
                            args.iter().take(4).copied().collect::<Vec<_>>().join(" ");
                        let detail = combined.trim();
                        let short_detail: String = detail.chars().take(220).collect();
                        self.record_error(
                            "ADB",
                            format!("[exit {code}] adb {cmd_preview}: {short_detail}"),
                        );
                    }
                    return (code, combined);
                }
                Ok(None) => {
                    if Instant::now() >= deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        let cmd_preview =
                            args.iter().take(4).copied().collect::<Vec<_>>().join(" ");
                        self.record_error(
                            "ADB",
                            format!("Timeout ({timeout_ms} ms) ejecutando: adb {cmd_preview}"),
                        );
                        return (
                            -1,
                            tr(
                                "Timeout waiting to communicate with ADB.",
                                "Tiempo de espera agotado al comunicar con ADB.",
                            )
                            .to_string(),
                        );
                    }
                    thread::sleep(Duration::from_millis(25));
                }
                Err(e) => {
                    let msg = format!("Error ADB: {e}");
                    self.record_error("ADB", &msg);
                    return (-1, msg);
                }
            }
        }
    }

    pub fn run_adb_bytes(
        &self,
        args: &[&str],
        serial: Option<&str>,
        timeout_ms: u64,
    ) -> (i32, Vec<u8>, String) {
        let mut cmd = Command::new(&self.adb_path);
        if let Some(ser) = serial.filter(|s| !s.is_empty()) {
            cmd.args(["-s", ser]);
        }
        cmd.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let Ok(mut child) = cmd.spawn() else {
            return (
                -1,
                Vec::new(),
                tr("Failed to execute adb.exe.", "No se pudo ejecutar adb.exe.").to_string(),
            );
        };

        let out_pipe = child.stdout.take();
        let err_pipe = child.stderr.take();
        let out_handle = thread::spawn(move || {
            let mut v = Vec::new();
            if let Some(mut p) = out_pipe {
                let _ = p.read_to_end(&mut v);
            }
            v
        });
        let err_handle = thread::spawn(move || {
            let mut s = String::new();
            if let Some(mut p) = err_pipe {
                let _ = p.read_to_string(&mut s);
            }
            s
        });

        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let bytes = out_handle.join().unwrap_or_default();
                    let err = err_handle.join().unwrap_or_default();
                    return (status.code().unwrap_or(-1), bytes, err);
                }
                Ok(None) => {
                    if Instant::now() >= deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        return (-1, Vec::new(), "Tiempo agotado.".to_string());
                    }
                    thread::sleep(Duration::from_millis(25));
                }
                Err(e) => return (-1, Vec::new(), format!("Error ADB: {e}")),
            }
        }
    }

    pub fn list_devices(&self) -> Vec<DeviceEntry> {
        let (code, output) = self.run_adb(&["devices", "-l"], None, 5000);
        let mut list = Vec::new();
        if code != 0 {
            return list;
        }
        static MODEL_RE: OnceLock<Regex> = OnceLock::new();
        let model_re = MODEL_RE.get_or_init(|| Regex::new(r"model:(\S+)").unwrap());

        for raw_line in output.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with("List of devices") || line.starts_with('*') {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 2 {
                continue;
            }
            let serial = parts[0].to_string();
            let state = parts[1].to_string();
            let model = model_re
                .captures(line)
                .map(|c| c[1].replace('_', " "))
                .unwrap_or_else(|| serial.clone());
            let transport = if is_wireless_serial(&serial) {
                "Wi-Fi"
            } else {
                "USB"
            }
            .to_string();
            let state_es = match state.as_str() {
                "device" => tr("Connected", "Conectado"),
                "unauthorized" => tr("Authorize on screen", "Autorizar en pantalla"),
                "offline" => tr("No connection", "Sin conexión"),
                other => other,
            };
            let label = if state == "device" {
                format!("{model} [{transport}] ({serial})")
            } else {
                format!("{serial} [{state_es}]")
            };
            list.push(DeviceEntry {
                serial,
                state,
                model,
                transport,
                label,
            });
        }
        list
    }

    pub(crate) fn ensure_serial_pub(&self) -> Option<String> {
        self.ensure_serial()
    }

    fn ensure_serial(&self) -> Option<String> {
        if let Some(cur) = self.get_serial() {
            return Some(cur);
        }
        let devs = self.list_devices();
        if let Some(ready) = devs.into_iter().find(|d| d.state == "device") {
            self.set_serial(Some(ready.serial.clone()));
            return Some(ready.serial);
        }
        None
    }

    fn read_free_ram_mb(&self, serial: &str) -> Option<i32> {
        let (code, out) = self.run_adb(
            &["shell", "grep -E '^(MemAvailable|MemFree):' /proc/meminfo"],
            Some(serial),
            5000,
        );
        if code != 0 {
            return None;
        }
        let mut avail_kb = extract_meminfo_kb(&out, "MemAvailable");
        if avail_kb <= 0 {
            avail_kb = extract_meminfo_kb(&out, "MemFree");
        }
        if avail_kb > 0 {
            Some((avail_kb as f64 / 1024.0).round() as i32)
        } else {
            None
        }
    }

    fn read_free_storage_kb(&self, serial: &str) -> Option<i64> {
        let (code, out) = self.run_adb(&["shell", "df -k /data"], Some(serial), 6000);
        if code != 0 {
            return None;
        }
        let (size_kb, _, avail_kb, _) = parse_df_kb(&out);
        if size_kb > 0 {
            Some(avail_kb)
        } else {
            None
        }
    }
}

impl Drop for AdbEngine {
    fn drop(&mut self) {
        if let Ok(mut list) = self.scrcpy_sessions.lock() {
            for sess in list.drain(..) {
                if sess.no_window {
                    sess.stopped_by_user.store(true, Ordering::Relaxed);
                    if let Ok(mut c) = sess.child.lock() {
                        let _ = c.kill();
                    }
                }
            }
        }
    }
}

#[path = "adb_actions.rs"]
mod adb_actions;
#[path = "adb_parsers.rs"]
mod adb_parsers;
pub(crate) use adb_parsers::shell_quote;
use adb_parsers::*;
pub use adb_parsers::{
    format_bytes, format_kb, format_rate_kbps, format_uptime, normalize_remote_path,
};
