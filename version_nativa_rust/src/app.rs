use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Color32, FontId, Frame, Layout, Margin, Pos2, Rect, RichText, Rounding,
    ScrollArea, Sense, Stroke, TextureHandle, Vec2,
};
use egui_extras::{Column, TableBuilder};

use crate::adb::{format_rate_kbps, is_wireless_serial, normalize_remote_path, AdbEngine};
use crate::companion_lan::CompanionLanEngine;
use crate::i18n::{
    current_lang, is_en, load_saved_lang, load_saved_skip_lang_picker, save_lang_pref,
    save_skip_lang_picker, set_current_lang, tr, AppLang,
};
use crate::models::{
    ActionResult, AppTab, AppTheme, DeviceEntry, DeviceSpecs, FolderUsageItem, HistorySample,
    HistorySummary, InstalledAppItem, LogcatEntry, PhoneStats, ProcSortCol, ProcessItem,
    RefreshInterval, RemoteFileItem, ScrcpyAudioMode, ScrcpyCameraFacing, ScrcpyCodec, ScrcpyHwDec,
    ScrcpyLaunchConfig, ScrcpyMode, ScrcpyPreset, StandbyAppItem, ToolsSubTab,
};

struct Palette {
    is_light: bool,
    bg: Color32,
    surface: Color32,
    card_bg: Color32,
    card_alt: Color32,
    border: Color32,
    border_hi: Color32,
    text: Color32,
    muted: Color32,
    win_blue: Color32,
    win_purple: Color32,
    win_green: Color32,
    win_teal: Color32,
    win_amber: Color32,
    win_red: Color32,
    danger_btn: Color32,
    rust_orange: Color32,
    neutral_btn_bg: Color32,
    neutral_btn_fg: Color32,
    hovered_widget_bg: Color32,
    selected_tile_bg: Color32,
    selection_bg: Color32,
    faint_stripe_bg: Color32,
    chart_bg: Color32,
    chart_grid: Color32,
    heat_high: Color32,
    heat_med: Color32,
    heat_low: Color32,
}

// 1. Studio Oscuro (Obsidiana moderna + Índigo eléctrico / Cian)
const PAL_STUDIO_DARK: Palette = Palette {
    is_light: false,
    bg: Color32::from_rgb(0x09, 0x0C, 0x12),
    surface: Color32::from_rgb(0x0F, 0x13, 0x1D),
    card_bg: Color32::from_rgb(0x14, 0x1A, 0x26),
    card_alt: Color32::from_rgb(0x0D, 0x11, 0x1A),
    border: Color32::from_rgb(0x22, 0x2B, 0x3E),
    border_hi: Color32::from_rgb(0x33, 0x42, 0x5E),
    text: Color32::from_rgb(0xF3, 0xF6, 0xFC),
    muted: Color32::from_rgb(0x8D, 0x9B, 0xB5),
    win_blue: Color32::from_rgb(0x5B, 0x7C, 0xFA),
    win_purple: Color32::from_rgb(0xA8, 0x55, 0xF7),
    win_green: Color32::from_rgb(0x22, 0xC5, 0x5E),
    win_teal: Color32::from_rgb(0x0E, 0xA5, 0xE9),
    win_amber: Color32::from_rgb(0xF5, 0x9E, 0x0B),
    win_red: Color32::from_rgb(0xF4, 0x3F, 0x5E),
    danger_btn: Color32::from_rgb(0xBE, 0x12, 0x3C),
    rust_orange: Color32::from_rgb(0xFB, 0x71, 0x85),
    neutral_btn_bg: Color32::from_rgb(0x1B, 0x23, 0x33),
    neutral_btn_fg: Color32::from_rgb(0xE8, 0xEE, 0xF9),
    hovered_widget_bg: Color32::from_rgb(0x26, 0x31, 0x47),
    selected_tile_bg: Color32::from_rgb(0x1D, 0x27, 0x3F),
    selection_bg: Color32::from_rgb(0x27, 0x3C, 0x75),
    faint_stripe_bg: Color32::from_rgb(0x11, 0x16, 0x21),
    chart_bg: Color32::from_rgb(0x0A, 0x0E, 0x16),
    chart_grid: Color32::from_rgb(0x1B, 0x24, 0x35),
    heat_high: Color32::from_rgb(0x58, 0x1C, 0x2C),
    heat_med: Color32::from_rgb(0x45, 0x2C, 0x16),
    heat_low: Color32::from_rgb(0x1E, 0x28, 0x32),
};

// 2. Studio Aurora (Medianoche Esmeralda / Turquesa / Violeta)
const PAL_STUDIO_AURORA: Palette = Palette {
    is_light: false,
    bg: Color32::from_rgb(0x06, 0x0D, 0x12),
    surface: Color32::from_rgb(0x0B, 0x15, 0x1C),
    card_bg: Color32::from_rgb(0x10, 0x1E, 0x27),
    card_alt: Color32::from_rgb(0x09, 0x12, 0x18),
    border: Color32::from_rgb(0x1D, 0x34, 0x42),
    border_hi: Color32::from_rgb(0x2A, 0x4D, 0x60),
    text: Color32::from_rgb(0xEC, 0xFE, 0xFF),
    muted: Color32::from_rgb(0x84, 0xA9, 0xB8),
    win_blue: Color32::from_rgb(0x14, 0xB8, 0xA6),
    win_purple: Color32::from_rgb(0x8B, 0x5C, 0xF6),
    win_green: Color32::from_rgb(0x34, 0xD3, 0x99),
    win_teal: Color32::from_rgb(0x02, 0x84, 0xC7),
    win_amber: Color32::from_rgb(0xFB, 0xBF, 0x24),
    win_red: Color32::from_rgb(0xFB, 0x71, 0x85),
    danger_btn: Color32::from_rgb(0x9F, 0x12, 0x39),
    rust_orange: Color32::from_rgb(0x38, 0xBD, 0xF8),
    neutral_btn_bg: Color32::from_rgb(0x16, 0x27, 0x33),
    neutral_btn_fg: Color32::from_rgb(0xEC, 0xFE, 0xFF),
    hovered_widget_bg: Color32::from_rgb(0x1F, 0x37, 0x47),
    selected_tile_bg: Color32::from_rgb(0x13, 0x2F, 0x38),
    selection_bg: Color32::from_rgb(0x11, 0x5E, 0x59),
    faint_stripe_bg: Color32::from_rgb(0x0D, 0x18, 0x20),
    chart_bg: Color32::from_rgb(0x07, 0x10, 0x15),
    chart_grid: Color32::from_rgb(0x16, 0x29, 0x34),
    heat_high: Color32::from_rgb(0x52, 0x20, 0x2A),
    heat_med: Color32::from_rgb(0x3D, 0x2E, 0x14),
    heat_low: Color32::from_rgb(0x13, 0x2A, 0x2E),
};

// 3. Studio Claro (Fluent Daylight / Alabastro moderno)
const PAL_STUDIO_LIGHT: Palette = Palette {
    is_light: true,
    bg: Color32::from_rgb(0xF3, 0xF5, 0xFA),
    surface: Color32::from_rgb(0xFA, 0xFB, 0xFE),
    card_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    card_alt: Color32::from_rgb(0xEE, 0xF2, 0xF9),
    border: Color32::from_rgb(0xD8, 0xE0, 0xEE),
    border_hi: Color32::from_rgb(0xB4, 0xC2, 0xD8),
    text: Color32::from_rgb(0x0F, 0x17, 0x2A),
    muted: Color32::from_rgb(0x52, 0x62, 0x7A),
    win_blue: Color32::from_rgb(0x4F, 0x46, 0xE5),
    win_purple: Color32::from_rgb(0x7C, 0x3A, 0xED),
    win_green: Color32::from_rgb(0x05, 0x96, 0x69),
    win_teal: Color32::from_rgb(0x02, 0x84, 0xC7),
    win_amber: Color32::from_rgb(0xD9, 0x77, 0x06),
    win_red: Color32::from_rgb(0xE1, 0x1D, 0x48),
    danger_btn: Color32::from_rgb(0xDC, 0x26, 0x26),
    rust_orange: Color32::from_rgb(0xEA, 0x58, 0x0C),
    neutral_btn_bg: Color32::from_rgb(0xE8, 0xED, 0xF7),
    neutral_btn_fg: Color32::from_rgb(0x1E, 0x29, 0x3B),
    hovered_widget_bg: Color32::from_rgb(0xDB, 0xE4, 0xF5),
    selected_tile_bg: Color32::from_rgb(0xE0, 0xE7, 0xFF),
    selection_bg: Color32::from_rgb(0xC7, 0xD2, 0xFE),
    faint_stripe_bg: Color32::from_rgb(0xF1, 0xF5, 0xFB),
    chart_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    chart_grid: Color32::from_rgb(0xE2, 0xE8, 0xF0),
    heat_high: Color32::from_rgb(0xFE, 0xCA, 0xCA),
    heat_med: Color32::from_rgb(0xFD, 0xE6, 0x8A),
    heat_low: Color32::from_rgb(0xE0, 0xF2, 0xFE),
};

static ACTIVE_THEME: AtomicU8 = AtomicU8::new(0);

#[inline]
fn pal() -> &'static Palette {
    match AppTheme::from_code(ACTIVE_THEME.load(Ordering::Relaxed)) {
        AppTheme::StudioDark => &PAL_STUDIO_DARK,
        AppTheme::StudioAurora => &PAL_STUDIO_AURORA,
        AppTheme::StudioLight => &PAL_STUDIO_LIGHT,
    }
}

fn theme_pref_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("MonitorTelefonoRust")
        .join("theme_pref_v2.txt")
}

fn load_saved_theme() -> AppTheme {
    std::fs::read_to_string(theme_pref_path())
        .map(|s| AppTheme::from_id_str(&s))
        .unwrap_or(AppTheme::StudioDark)
}

fn save_theme_pref(theme: AppTheme) {
    let p = theme_pref_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(p, theme.id_str());
}

fn refresh_pref_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("MonitorTelefonoRust")
        .join("refresh_pref.txt")
}

fn load_saved_refresh() -> RefreshInterval {
    std::fs::read_to_string(refresh_pref_path())
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .map(RefreshInterval::from_millis)
        .unwrap_or(RefreshInterval::Sec1)
}

fn save_refresh_pref(interval: RefreshInterval) {
    let p = refresh_pref_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(p, interval.millis().to_string());
}

fn smart_apk_pref_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("MonitorTelefonoRust")
        .join("smart_apk_pref.txt")
}

fn load_saved_smart_apk() -> bool {
    std::fs::read_to_string(smart_apk_pref_path())
        .ok()
        .map(|s| !matches!(s.trim(), "0" | "false" | "off"))
        .unwrap_or(true)
}

pub(crate) fn save_smart_apk_pref(enabled: bool) {
    let p = smart_apk_pref_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(p, if enabled { "1" } else { "0" });
}

fn guide_startup_pref_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("MonitorTelefonoRust")
        .join("guide_startup_pref.txt")
}

fn load_saved_show_guide_on_startup() -> bool {
    std::fs::read_to_string(guide_startup_pref_path())
        .ok()
        .map(|s| !matches!(s.trim(), "0" | "false" | "off"))
        .unwrap_or(true)
}

pub(crate) fn save_show_guide_on_startup_pref(show_on_startup: bool) {
    let p = guide_startup_pref_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(p, if show_on_startup { "1" } else { "0" });
}

fn scrcpy_pref_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("MonitorTelefonoRust")
        .join("scrcpy_config_v1.txt")
}

fn load_saved_scrcpy_config() -> ScrcpyLaunchConfig {
    std::fs::read_to_string(scrcpy_pref_path())
        .map(|s| ScrcpyLaunchConfig::deserialize_prefs(&s))
        .unwrap_or_default()
}

pub(crate) fn save_scrcpy_config(cfg: &ScrcpyLaunchConfig) {
    let p = scrcpy_pref_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(p, cfg.serialize_prefs());
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PerfMetric {
    Overview,
    Cpu,
    Gpu,
    Memory,
    Battery,
    Storage,
    Network,
    Combined,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CpuViewMode {
    Overall,
    PerCore,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatteryChartMode {
    LevelPct,
    TempC,
    Watts,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
enum SidebarThumb<'a> {
    Spark {
        data: &'a VecDeque<f32>,
        red_marker: Option<f32>,
    },
    Overview {
        cpu: f32,
        ram: f32,
        bat: f32,
        sto: f32,
    },
    Gauge {
        pct: f32,
    },
    MultiSpark {
        s1: &'a VecDeque<f32>,
        c1: Color32,
        s2: &'a VecDeque<f32>,
        c2: Color32,
        s3: &'a VecDeque<f32>,
        c3: Color32,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TransferSubView {
    History,
    ReceivedDisk,
    PhoneBrowser,
    PhoneShared,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TransferFilterKind {
    All,
    Sent,
    Received,
    Images,
    Media,
    Docs,
    Packages,
}

#[derive(Clone)]
struct LocalReceivedFile {
    name: String,
    path: String,
    size_bytes: u64,
    modified_str: String,
    modified_ts: u64,
}

#[derive(Clone)]
struct TransferPreviewMeta {
    file_name: String,
    local_path: String,
    size_bytes: u64,
    direction: Option<crate::companion_lan::TransferDir>,
    speed_mbps: Option<f64>,
    timestamp: String,
    note: String,
}

enum TransferPreviewContent {
    Empty,
    Loading,
    Image {
        texture: TextureHandle,
        orig_w: u32,
        orig_h: u32,
        format_label: String,
    },
    Text {
        content: String,
        total_lines: usize,
        truncated: bool,
        lang_label: String,
    },
    Archive {
        entries: Vec<(String, u64)>,
        total_entries: usize,
        total_uncompressed: u64,
        truncated: bool,
    },
    BinaryInfo {
        kind_label: String,
        magic_desc: String,
        modified_str: String,
    },
    Missing {
        reason: String,
    },
}

enum TransferPreviewResult {
    Image {
        width: usize,
        height: usize,
        orig_w: u32,
        orig_h: u32,
        rgba: Vec<u8>,
        format_label: String,
    },
    Text {
        content: String,
        total_lines: usize,
        truncated: bool,
        lang_label: String,
    },
    Archive {
        entries: Vec<(String, u64)>,
        total_entries: usize,
        total_uncompressed: u64,
        truncated: bool,
    },
    BinaryInfo {
        kind_label: String,
        magic_desc: String,
        modified_str: String,
    },
    Missing {
        reason: String,
    },
}

enum UiEvent {
    DevicesLoaded(Vec<DeviceEntry>),
    Toast(ActionResult, bool),
    BatchStopped(ActionResult, Vec<String>),
    FoldersAnalyzed(bool, Vec<FolderUsageItem>, String),
    RemoteFilesLoaded(bool, String, Vec<RemoteFileItem>, String),
    PreviewFrame(Option<Vec<u8>>),
    FileOpFinished(ActionResult),
    DeviceSpecsLoaded(bool, DeviceSpecs, String),
    StandbyAppsLoaded(bool, Vec<StandbyAppItem>, String),
    InstalledAppsLoaded(bool, Vec<InstalledAppItem>, String),
    LogcatLoaded(bool, Vec<LogcatEntry>, usize, String),
    QrStatus(u64, String, bool),
    QrFinished(u64, ActionResult),
    PhoneClipboardLoaded(ActionResult, Option<String>),
    TransferPreviewLoaded(u64, Option<String>, Option<u64>, TransferPreviewResult),
}

pub struct MonitorApp {
    engine: Arc<AdbEngine>,
    lan: Arc<CompanionLanEngine>,
    tx: Sender<UiEvent>,
    rx: Receiver<UiEvent>,

    devices: Vec<DeviceEntry>,
    selected_device_idx: usize,
    wifi_input: String,
    active_tab: AppTab,
    tools_subtab: ToolsSubTab,
    theme: AppTheme,
    refresh_interval: RefreshInterval,
    perf_metric: PerfMetric,
    busy_action: bool,
    toast_text: String,
    toast_color: Color32,
    toast_until: Option<Instant>,

    // Series en vivo para la barra lateral de Rendimiento
    cpu_spark: VecDeque<f32>,
    gpu_spark: VecDeque<f32>,
    ram_spark: VecDeque<f32>,
    bat_spark: VecDeque<f32>,
    temp_spark: VecDeque<f32>,
    net_spark: VecDeque<f32>,
    core_sparks: Vec<VecDeque<f32>>,
    last_spark_ts: String,

    // Pestaña Procesos
    proc_filter: String,
    proc_type_filter: u8, // 0=Todos, 1=Solo Apps, 2=Sistema
    proc_sort_col: ProcSortCol,
    proc_sort_desc: bool,
    selected_proc_pid: Option<i32>,
    checked_proc_packages: HashSet<String>,

    // Pestaña Rendimiento / Historial
    hist_window_secs: i64,
    hist_show_cpu: bool,
    hist_show_ram: bool,
    hist_show_bat: bool,
    hist_show_temp: bool,
    hist_show_net: bool,
    perf_cpu_mode: CpuViewMode,
    perf_cpu_show_kernel: bool,
    perf_bat_mode: BatteryChartMode,

    // Pestaña Pantalla
    scrcpy_cfg: ScrcpyLaunchConfig,
    screen_text_input: String,
    clipboard_sync_text: String,
    url_launch_input: String,
    preview_live: bool,
    preview_busy: bool,
    last_preview_req: Instant,
    preview_texture: Option<TextureHandle>,
    preview_img_size: [u32; 2],
    drag_start_phone: Option<(i32, i32)>,
    app_icon_texture: Option<TextureHandle>,

    // Pestaña Archivos
    remote_path: String,
    remote_items: Vec<RemoteFileItem>,
    checked_remote_paths: HashSet<String>,
    new_folder_name: String,
    files_loaded_once: bool,

    // Pestaña Optimización (Centro de Optimización Completo)
    folders: Vec<FolderUsageItem>,
    folders_msg: String,
    folders_busy: bool,
    standby_apps: Vec<StandbyAppItem>,
    standby_checked: HashSet<String>,
    standby_filter: String,
    standby_busy: bool,
    standby_loaded_once: bool,
    dex_target_pkg: String,

    // Pestaña Dispositivo (Información y Características)
    device_specs: DeviceSpecs,
    device_specs_loading: bool,
    device_specs_filter: String,
    last_specs_attempt: Instant,

    // Vinculación inalámbrica Android 11+ (adb pair + QR rápido)
    show_pair_window: bool,
    pair_addr_input: String,
    pair_code_input: String,
    show_qr_window: bool,
    qr_session_gen: Arc<AtomicU64>,
    qr_active_id: u64,
    qr_width: usize,
    qr_modules: Vec<bool>,
    qr_status_msg: String,
    qr_busy_pairing: bool,

    // Alertas inteligentes (Térmica y Carga óptima), Idioma y Guía interactiva
    show_alerts_window: bool,
    show_lang_picker: bool,
    lang_picker_dont_ask: bool,
    show_guide_window: bool,
    guide_dont_show_on_startup: bool,
    guide_category: u8,
    guide_search: String,
    alert_temp_enabled: bool,
    alert_temp_limit_c: f64,
    alert_temp_latched: bool,
    alert_bat_enabled: bool,
    alert_bat_limit_pct: i32,
    alert_bat_latched: bool,
    active_alert_banner: Option<(String, bool)>,

    // Sub-pestaña Gestor de Aplicaciones (APKs)
    installed_apps: Vec<InstalledAppItem>,
    apps_filter: String,
    apps_scope_filter: u8,
    apps_busy: bool,
    apps_loaded_once: bool,
    apps_confirm_uninstall: Option<String>,
    smart_apk_install: bool,

    // Sub-pestaña Visor Logcat / Crashes
    logcat_entries: Vec<LogcatEntry>,
    logcat_filter: String,
    logcat_level_filter: u8,
    logcat_crashes_only: bool,
    logcat_auto_refresh: bool,
    logcat_busy: bool,
    logcat_loaded_once: bool,
    logcat_crash_count: usize,
    last_logcat_poll: Instant,

    // Conexión Simple Wi-Fi Directo (Sin Opciones de Desarrollador) y Transferencia Wi-Fi
    show_simple_connect_window: bool,
    simple_ip_input: String,
    simple_pin_input: String,
    simple_qr_url: String,
    simple_qr_width: usize,
    simple_qr_modules: Vec<bool>,
    transfer_shared_filter: String,
    transfer_subview: TransferSubView,
    transfer_filter_kind: TransferFilterKind,
    transfer_search: String,
    transfer_disk_files: Vec<LocalReceivedFile>,
    transfer_disk_last_scan: Instant,
    transfer_disk_last_dir: PathBuf,
    transfer_disk_last_hist_len: usize,
    transfer_preview_meta: Option<TransferPreviewMeta>,
    transfer_preview_content: TransferPreviewContent,
    transfer_preview_gen: u64,
    transfer_preview_zoom: f32,
    transfer_preview_modal_open: bool,

    // Registro de errores y diagnóstico visible en la app
    show_error_log_window: bool,
    error_log_filter: String,
}

impl MonitorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let initial_lang = load_saved_lang().unwrap_or(AppLang::En);
        let skip_lang_picker = load_saved_skip_lang_picker();
        set_current_lang(initial_lang);
        let initial_theme = load_saved_theme();
        let initial_refresh = load_saved_refresh();
        ACTIVE_THEME.store(initial_theme.to_code(), Ordering::Relaxed);
        load_windows_fonts(&cc.egui_ctx);
        apply_theme_visuals(&cc.egui_ctx, initial_theme);
        let engine = AdbEngine::new(initial_refresh);
        engine.set_repaint_ctx(cc.egui_ctx.clone());
        engine.start_streaming_loop();

        let lan = CompanionLanEngine::new();
        lan.set_repaint_ctx(cc.egui_ctx.clone());
        lan.start();

        let app_icon_texture = image::load_from_memory_with_format(
            include_bytes!("../../android-companion/res/mipmap-xxxhdpi/ic_launcher.png"),
            image::ImageFormat::Png,
        )
        .ok()
        .map(|img| {
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let color_img = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            cc.egui_ctx
                .load_texture("app_header_icon", color_img, egui::TextureOptions::LINEAR)
        });

        let (tx, rx) = mpsc::channel();
        let app = Self {
            engine,
            lan,
            tx,
            rx,
            devices: Vec::new(),
            selected_device_idx: 0,
            wifi_input: String::new(),
            active_tab: AppTab::Processes,
            tools_subtab: ToolsSubTab::Screen,
            theme: initial_theme,
            refresh_interval: initial_refresh,
            perf_metric: PerfMetric::Overview,
            busy_action: false,
            toast_text: tr(
                "Ready · Safe mode active (no action deletes your personal files).",
                "Listo · Modo seguro activo (ninguna acción elimina tus archivos personales).",
            )
            .to_string(),
            toast_color: pal().muted,
            toast_until: None,
            cpu_spark: VecDeque::with_capacity(60),
            gpu_spark: VecDeque::with_capacity(60),
            ram_spark: VecDeque::with_capacity(60),
            bat_spark: VecDeque::with_capacity(60),
            temp_spark: VecDeque::with_capacity(60),
            net_spark: VecDeque::with_capacity(60),
            core_sparks: (0..16).map(|_| VecDeque::with_capacity(60)).collect(),
            last_spark_ts: String::new(),
            proc_filter: String::new(),
            proc_type_filter: 0,
            proc_sort_col: ProcSortCol::Cpu,
            proc_sort_desc: true,
            selected_proc_pid: None,
            checked_proc_packages: HashSet::new(),
            hist_window_secs: 300,
            hist_show_cpu: true,
            hist_show_ram: true,
            hist_show_bat: true,
            hist_show_temp: true,
            hist_show_net: false,
            perf_cpu_mode: CpuViewMode::Overall,
            perf_cpu_show_kernel: true,
            perf_bat_mode: BatteryChartMode::LevelPct,
            scrcpy_cfg: load_saved_scrcpy_config(),
            screen_text_input: String::new(),
            clipboard_sync_text: String::new(),
            url_launch_input: String::new(),
            preview_live: false,
            preview_busy: false,
            last_preview_req: Instant::now() - Duration::from_secs(5),
            preview_texture: None,
            preview_img_size: [0, 0],
            drag_start_phone: None,
            app_icon_texture,
            remote_path: "/sdcard/Download".to_string(),
            remote_items: Vec::new(),
            checked_remote_paths: HashSet::new(),
            new_folder_name: String::new(),
            files_loaded_once: false,
            folders: Vec::new(),
            folders_msg: tr(
                "Click 'Analyze folders' to see what uses the most space (read-only).",
                "Pulsa 'Analizar carpetas' para ver qué ocupa más espacio (solo lectura).",
            )
            .to_string(),
            folders_busy: false,
            standby_apps: Vec::new(),
            standby_checked: HashSet::new(),
            standby_filter: String::new(),
            standby_busy: false,
            standby_loaded_once: false,
            dex_target_pkg: String::new(),
            device_specs: DeviceSpecs::default(),
            device_specs_loading: false,
            device_specs_filter: String::new(),
            last_specs_attempt: Instant::now() - Duration::from_secs(10),
            show_pair_window: false,
            pair_addr_input: String::new(),
            pair_code_input: String::new(),
            show_qr_window: false,
            qr_session_gen: Arc::new(AtomicU64::new(0)),
            qr_active_id: 0,
            qr_width: 0,
            qr_modules: Vec::new(),
            qr_status_msg: String::new(),
            qr_busy_pairing: false,
            show_alerts_window: false,
            show_lang_picker: !skip_lang_picker,
            lang_picker_dont_ask: skip_lang_picker,
            show_guide_window: load_saved_show_guide_on_startup(),
            guide_dont_show_on_startup: !load_saved_show_guide_on_startup(),
            guide_category: 0,
            guide_search: String::new(),
            alert_temp_enabled: true,
            alert_temp_limit_c: 42.0,
            alert_temp_latched: false,
            alert_bat_enabled: false,
            alert_bat_limit_pct: 80,
            alert_bat_latched: false,
            active_alert_banner: None,
            installed_apps: Vec::new(),
            apps_filter: String::new(),
            apps_scope_filter: 0,
            apps_busy: false,
            apps_loaded_once: false,
            apps_confirm_uninstall: None,
            smart_apk_install: load_saved_smart_apk(),
            logcat_entries: Vec::new(),
            logcat_filter: String::new(),
            logcat_level_filter: 0,
            logcat_crashes_only: false,
            logcat_auto_refresh: false,
            logcat_busy: false,
            logcat_loaded_once: false,
            logcat_crash_count: 0,
            last_logcat_poll: Instant::now() - Duration::from_secs(5),
            show_simple_connect_window: false,
            simple_ip_input: String::new(),
            simple_pin_input: String::new(),
            simple_qr_url: String::new(),
            simple_qr_width: 0,
            simple_qr_modules: Vec::new(),
            transfer_shared_filter: String::new(),
            transfer_subview: TransferSubView::History,
            transfer_filter_kind: TransferFilterKind::All,
            transfer_search: String::new(),
            transfer_disk_files: Vec::new(),
            transfer_disk_last_scan: Instant::now() - Duration::from_secs(30),
            transfer_disk_last_dir: PathBuf::new(),
            transfer_disk_last_hist_len: 0,
            transfer_preview_meta: None,
            transfer_preview_content: TransferPreviewContent::Empty,
            transfer_preview_gen: 0,
            transfer_preview_zoom: 0.0,
            transfer_preview_modal_open: false,
            show_error_log_window: false,
            error_log_filter: String::new(),
        };
        app.refresh_devices(cc.egui_ctx.clone());
        app
    }

    fn show_toast(&mut self, text: impl Into<String>, color: Color32, duration_ms: u64) {
        self.toast_text = text.into();
        self.toast_color = color;
        self.toast_until = if duration_ms > 0 {
            Some(Instant::now() + Duration::from_millis(duration_ms))
        } else {
            None
        };
    }

    fn set_theme(&mut self, ctx: &egui::Context, new_theme: AppTheme) {
        if self.theme == new_theme {
            return;
        }
        self.theme = new_theme;
        ACTIVE_THEME.store(new_theme.to_code(), Ordering::Relaxed);
        apply_theme_visuals(ctx, new_theme);
        save_theme_pref(new_theme);
        self.show_toast(
            if is_en() {
                format!("Theme changed to {} (saved preference).", new_theme.label())
            } else {
                format!(
                    "Tema cambiado a {} (preferencia guardada).",
                    new_theme.label()
                )
            },
            pal().win_green,
            3500,
        );
    }

    fn set_refresh_rate(&mut self, interval: RefreshInterval) {
        if self.refresh_interval == interval {
            return;
        }
        self.refresh_interval = interval;
        self.engine.set_refresh_interval(interval);
        save_refresh_pref(interval);
        self.show_toast(
            if current_lang() == AppLang::En {
                format!(
                    "⏱ Refresh speed set to {} (preference saved).",
                    interval.label()
                )
            } else {
                if is_en() {
                    format!(
                        "⏱ Update speed adjusted to {} (saved preference).",
                        interval.label()
                    )
                } else {
                    format!(
                        "⏱ Velocidad de actualización ajustada a {} (preferencia guardada).",
                        interval.label()
                    )
                }
            },
            pal().win_green,
            3500,
        );
    }

    fn load_standby_apps(&mut self, ctx: egui::Context) {
        if self.standby_busy {
            return;
        }
        self.standby_busy = true;
        self.standby_loaded_once = true;
        let eng = Arc::clone(&self.engine);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let (ok, list, msg) = eng.list_user_standby_apps();
            let _ = tx.send(UiEvent::StandbyAppsLoaded(ok, list, msg));
            ctx.request_repaint();
        });
    }

    fn spawn_action<F>(&mut self, ctx: egui::Context, pending_msg: &str, f: F)
    where
        F: FnOnce(Arc<AdbEngine>) -> ActionResult + Send + 'static,
    {
        self.busy_action = true;
        self.show_toast(pending_msg, pal().win_amber, 0);
        let eng = Arc::clone(&self.engine);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let res = f(eng);
            let _ = tx.send(UiEvent::Toast(res, true));
            ctx.request_repaint();
        });
    }

    fn refresh_devices(&self, ctx: egui::Context) {
        let eng = Arc::clone(&self.engine);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let devs = eng.list_devices();
            let _ = tx.send(UiEvent::DevicesLoaded(devs));
            ctx.request_repaint();
        });
    }

    fn load_remote_dir(&mut self, ctx: egui::Context, path: String) {
        self.show_toast(
            if is_en() {
                format!("Opening '{path}'...")
            } else {
                format!("Abriendo '{path}'...")
            },
            pal().win_amber,
            0,
        );
        let eng = Arc::clone(&self.engine);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let (ok, norm, items, msg) = eng.list_remote_files(&path);
            let _ = tx.send(UiEvent::RemoteFilesLoaded(ok, norm, items, msg));
            ctx.request_repaint();
        });
    }

    fn request_preview_frame(&mut self, ctx: egui::Context) {
        if self.preview_busy {
            return;
        }
        self.preview_busy = true;
        self.last_preview_req = Instant::now();
        let eng = Arc::clone(&self.engine);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let png = eng.capture_screen_png();
            let _ = tx.send(UiEvent::PreviewFrame(png));
            ctx.request_repaint();
        });
    }

    fn request_device_specs(&mut self, ctx: egui::Context) {
        if self.device_specs_loading {
            return;
        }
        self.device_specs_loading = true;
        self.last_specs_attempt = Instant::now();
        if self.active_tab == AppTab::DeviceInfo {
            self.show_toast(
                tr(
                    "🔍 Reading detailed device info and specs...",
                    "🔍 Leyendo información detallada y características del dispositivo...",
                ),
                pal().win_amber,
                0,
            );
        }
        let eng = Arc::clone(&self.engine);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let (ok, specs, msg) = eng.fetch_device_specs();
            let _ = tx.send(UiEvent::DeviceSpecsLoaded(ok, specs, msg));
            ctx.request_repaint();
        });
    }

    fn real_battery_mah(&self, stats: &PhoneStats) -> (Option<i32>, Option<i32>) {
        if stats.connected
            && !stats.serial.is_empty()
            && self.device_specs.loaded_for_serial == stats.serial
        {
            (
                self.device_specs.battery_real_mah,
                self.device_specs.battery_design_mah_num,
            )
        } else {
            (None, None)
        }
    }

    fn process_events(&mut self, ctx: &egui::Context) {
        if let Some(alert) = self.engine.take_scrcpy_alert() {
            self.show_toast(alert, pal().win_amber, 6500);
        }
        if let Some(until) = self.toast_until {
            if Instant::now() >= until {
                self.toast_text = tr(
                    "Ready · Safe mode active (no action deletes your personal files).",
                    "Listo · Modo seguro activo (ninguna acción elimina tus archivos personales).",
                )
                .to_string();
                self.toast_color = pal().muted;
                self.toast_until = None;
            }
        }

        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                UiEvent::DevicesLoaded(devs) => {
                    let cur = self.engine.get_serial().unwrap_or_default();
                    self.devices = devs;
                    if let Some(idx) = self.devices.iter().position(|d| d.serial == cur) {
                        self.selected_device_idx = idx;
                    } else if let Some(idx) = self.devices.iter().position(|d| d.state == "device")
                    {
                        self.selected_device_idx = idx;
                        self.engine
                            .set_serial(Some(self.devices[idx].serial.clone()));
                        self.engine.restart_stream();
                    } else {
                        self.selected_device_idx = 0;
                    }
                }
                UiEvent::Toast(res, open_if_path) => {
                    self.busy_action = false;
                    if !res.ok {
                        self.engine
                            .record_error(tr("Action", "Acción"), &res.message);
                    }
                    self.show_toast(
                        &res.message,
                        if res.ok {
                            pal().win_green
                        } else {
                            pal().win_amber
                        },
                        5500,
                    );
                    if open_if_path {
                        if let Some(p) = res.extra_path {
                            let _ = open_in_explorer(&p);
                        }
                    }
                }
                UiEvent::BatchStopped(res, stopped) => {
                    self.busy_action = false;
                    if !res.ok {
                        self.engine
                            .record_error(tr("Processes", "Procesos"), &res.message);
                    }
                    for pkg in stopped {
                        self.checked_proc_packages.remove(&pkg);
                    }
                    self.show_toast(
                        res.message,
                        if res.ok {
                            pal().win_green
                        } else {
                            pal().win_amber
                        },
                        5500,
                    );
                }
                UiEvent::FoldersAnalyzed(ok, list, msg) => {
                    self.folders_busy = false;
                    self.folders = list;
                    self.folders_msg = msg.clone();
                    if !ok {
                        self.engine
                            .record_error(tr("Storage", "Almacenamiento"), &msg);
                    }
                    self.show_toast(
                        msg,
                        if ok { pal().win_green } else { pal().win_amber },
                        4500,
                    );
                }
                UiEvent::RemoteFilesLoaded(ok, norm, items, msg) => {
                    self.remote_path = norm;
                    self.remote_items = items;
                    self.checked_remote_paths.clear();
                    self.files_loaded_once = true;
                    if !ok {
                        self.engine.record_error(tr("Files", "Archivos"), &msg);
                    }
                    self.show_toast(
                        msg,
                        if ok { pal().win_green } else { pal().win_amber },
                        3500,
                    );
                }
                UiEvent::PreviewFrame(png_opt) => {
                    self.preview_busy = false;
                    if let Some(bytes) = png_opt {
                        if let Ok(img) =
                            image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
                        {
                            let rgba = img.to_rgba8();
                            let size = [rgba.width() as usize, rgba.height() as usize];
                            self.preview_img_size = [rgba.width(), rgba.height()];
                            let color_img =
                                egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                            self.preview_texture = Some(ctx.load_texture(
                                "phone_screen_preview",
                                color_img,
                                egui::TextureOptions::LINEAR,
                            ));
                        }
                    }
                }
                UiEvent::FileOpFinished(res) => {
                    self.busy_action = false;
                    if !res.ok {
                        self.engine
                            .record_error(tr("Files", "Archivos"), &res.message);
                    }
                    self.show_toast(
                        &res.message,
                        if res.ok {
                            pal().win_green
                        } else {
                            pal().win_amber
                        },
                        5500,
                    );
                    if let Some(p) = res.extra_path {
                        let _ = open_in_explorer(&p);
                    }
                    self.load_remote_dir(ctx.clone(), self.remote_path.clone());
                }
                UiEvent::DeviceSpecsLoaded(ok, specs, msg) => {
                    self.device_specs_loading = false;
                    if ok {
                        self.device_specs = specs;
                    } else {
                        self.engine.record_error(tr("Device", "Dispositivo"), &msg);
                    }
                    self.show_toast(
                        msg,
                        if ok { pal().win_green } else { pal().win_amber },
                        4500,
                    );
                }
                UiEvent::StandbyAppsLoaded(ok, list, msg) => {
                    self.standby_busy = false;
                    if ok {
                        self.standby_apps = list;
                    }
                    self.show_toast(
                        msg,
                        if ok { pal().win_green } else { pal().win_amber },
                        3500,
                    );
                }
                UiEvent::InstalledAppsLoaded(ok, list, msg) => {
                    self.apps_busy = false;
                    if ok {
                        self.installed_apps = list;
                    }
                    self.show_toast(
                        msg,
                        if ok { pal().win_green } else { pal().win_amber },
                        3500,
                    );
                }
                UiEvent::LogcatLoaded(ok, entries, crashes, msg) => {
                    self.logcat_busy = false;
                    if ok {
                        self.logcat_entries = entries;
                        self.logcat_crash_count = crashes;
                    }
                    if !self.logcat_auto_refresh || !ok {
                        self.show_toast(
                            msg,
                            if ok { pal().win_green } else { pal().win_amber },
                            3000,
                        );
                    }
                }
                UiEvent::QrStatus(sid, msg, pairing_now) => {
                    if sid == self.qr_active_id && self.show_qr_window {
                        self.qr_status_msg = msg;
                        self.qr_busy_pairing = pairing_now;
                    }
                }
                UiEvent::QrFinished(sid, res) => {
                    if sid == self.qr_active_id {
                        self.qr_busy_pairing = false;
                        if res.ok {
                            self.show_qr_window = false;
                            self.qr_session_gen.fetch_add(1, Ordering::Relaxed);
                            self.refresh_devices(ctx.clone());
                            self.show_toast(&res.message, pal().win_green, 6500);
                        } else {
                            self.qr_status_msg = res.message.clone();
                            self.show_toast(&res.message, pal().win_amber, 5000);
                        }
                    }
                }
                UiEvent::PhoneClipboardLoaded(res, text_opt) => {
                    self.busy_action = false;
                    if let Some(txt) = text_opt {
                        ctx.copy_text(txt.clone());
                        self.clipboard_sync_text = txt;
                    }
                    self.show_toast(
                        &res.message,
                        if res.ok {
                            pal().win_green
                        } else {
                            pal().win_amber
                        },
                        5000,
                    );
                }
                UiEvent::TransferPreviewLoaded(gen, resolved_path, resolved_size, res) => {
                    if gen == self.transfer_preview_gen {
                        if let Some(meta) = self.transfer_preview_meta.as_mut() {
                            if let Some(p) = resolved_path {
                                meta.local_path = p;
                            }
                            if let Some(sz) = resolved_size {
                                meta.size_bytes = sz;
                            }
                        }
                        self.transfer_preview_content = match res {
                            TransferPreviewResult::Image {
                                width,
                                height,
                                orig_w,
                                orig_h,
                                rgba,
                                format_label,
                            } => {
                                let color_img = egui::ColorImage::from_rgba_unmultiplied(
                                    [width, height],
                                    &rgba,
                                );
                                let tex = ctx.load_texture(
                                    format!("transfer_preview_tex_{gen}"),
                                    color_img,
                                    egui::TextureOptions::LINEAR,
                                );
                                TransferPreviewContent::Image {
                                    texture: tex,
                                    orig_w,
                                    orig_h,
                                    format_label,
                                }
                            }
                            TransferPreviewResult::Text {
                                content,
                                total_lines,
                                truncated,
                                lang_label,
                            } => TransferPreviewContent::Text {
                                content,
                                total_lines,
                                truncated,
                                lang_label,
                            },
                            TransferPreviewResult::Archive {
                                entries,
                                total_entries,
                                total_uncompressed,
                                truncated,
                            } => TransferPreviewContent::Archive {
                                entries,
                                total_entries,
                                total_uncompressed,
                                truncated,
                            },
                            TransferPreviewResult::BinaryInfo {
                                kind_label,
                                magic_desc,
                                modified_str,
                            } => TransferPreviewContent::BinaryInfo {
                                kind_label,
                                magic_desc,
                                modified_str,
                            },
                            TransferPreviewResult::Missing { reason } => {
                                TransferPreviewContent::Missing { reason }
                            }
                        };
                    }
                }
            }
        }
    }
}

impl eframe::App for MonitorApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.qr_session_gen.fetch_add(1, Ordering::Relaxed);
        self.lan.shutdown();
        self.engine.shutdown();
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_events(ctx);
        let adb_stats = self.engine.get_latest();
        let lan_snap = self.lan.get_snapshot();
        let stats = if adb_stats.connected {
            adb_stats
        } else if let Some(lan_stats) = lan_snap.latest_stats.clone() {
            if let Some(lan_specs) = lan_snap.latest_specs.clone() {
                if self.device_specs.loaded_for_serial != lan_specs.loaded_for_serial {
                    self.device_specs = lan_specs;
                }
            }
            lan_stats
        } else {
            adb_stats
        };

        if stats.connected && stats.timestamp != self.last_spark_ts {
            self.last_spark_ts = stats.timestamp.clone();
            push_spark(&mut self.cpu_spark, stats.cpu_total_pct as f32);
            let gpu_spark_val = stats
                .gpu_load_pct
                .map(|g| g as f32)
                .or_else(|| {
                    stats
                        .display_fps
                        .map(|f| ((f / 120.0) * 100.0).clamp(0.0, 100.0) as f32)
                })
                .unwrap_or(0.0);
            push_spark(&mut self.gpu_spark, gpu_spark_val);
            push_spark(&mut self.ram_spark, stats.ram_used_pct as f32);
            push_spark(&mut self.bat_spark, stats.battery_level.unwrap_or(0) as f32);
            let temp_norm = ((stats.temp_c.unwrap_or(25.0) - 15.0) * 2.2).clamp(0.0, 100.0) as f32;
            push_spark(&mut self.temp_spark, temp_norm);
            let net_val = (((stats.net_rx_kbps + stats.net_tx_kbps).min(2048.0) / 20.48) as f32)
                .clamp(0.0, 100.0);
            push_spark(&mut self.net_spark, net_val);
            for c in &stats.cpu_cores_live {
                if c.index >= self.core_sparks.len() {
                    self.core_sparks
                        .resize_with(c.index + 1, || VecDeque::with_capacity(60));
                }
                push_spark(&mut self.core_sparks[c.index], c.effective_pct() as f32);
            }
        }

        if self.active_tab == AppTab::Tools
            && self.tools_subtab == ToolsSubTab::Screen
            && self.preview_live
            && !self.preview_busy
            && self.last_preview_req.elapsed() >= Duration::from_millis(850)
        {
            self.request_preview_frame(ctx.clone());
        }

        if stats.connected
            && !stats.serial.is_empty()
            && !stats.serial.starts_with("lan:")
            && !self.device_specs_loading
            && self.device_specs.loaded_for_serial != stats.serial
            && self.last_specs_attempt.elapsed() >= Duration::from_secs(6)
        {
            self.request_device_specs(ctx.clone());
        }

        if self.active_tab == AppTab::Tools
            && self.tools_subtab == ToolsSubTab::Optimize
            && stats.connected
            && !self.standby_loaded_once
            && !self.standby_busy
        {
            self.load_standby_apps(ctx.clone());
        }

        self.evaluate_smart_alerts(ctx, &stats);
        self.render_simple_connect_modal(ctx);
        self.render_transfer_preview_modal(ctx);
        self.render_modals_and_drop_overlay(ctx, &stats);
        self.handle_frameless_resize_and_border(ctx);

        if self.toast_until.is_some()
            || self.preview_live
            || lan_snap.active_transfer.active
            || (self.active_tab == AppTab::Tools
                && self.tools_subtab == ToolsSubTab::Logcat
                && self.logcat_auto_refresh)
        {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else if stats.connected || !lan_snap.discovered.is_empty() {
            ctx.request_repaint_after(Duration::from_secs(1));
        }

        // Atajos de teclado globales (Ctrl+1..4 cambian pestaña, F5 refresca la vista actual)
        let (go_tab, hit_f5) = ctx.input(|i| {
            let ctrl = i.modifiers.ctrl || i.modifiers.command;
            let tab = if ctrl && i.key_pressed(egui::Key::Num1) {
                Some(AppTab::Processes)
            } else if ctrl && i.key_pressed(egui::Key::Num2) {
                Some(AppTab::Performance)
            } else if ctrl && i.key_pressed(egui::Key::Num3) {
                Some(AppTab::DeviceInfo)
            } else if ctrl && i.key_pressed(egui::Key::Num4) {
                Some(AppTab::Tools)
            } else {
                None
            };
            (tab, i.key_pressed(egui::Key::F5))
        });
        if let Some(tab) = go_tab {
            self.active_tab = tab;
            self.engine.set_processes_active(tab == AppTab::Processes);
            if tab == AppTab::Tools
                && self.tools_subtab == ToolsSubTab::Files
                && !self.files_loaded_once
            {
                self.load_remote_dir(ctx.clone(), self.remote_path.clone());
            } else if tab == AppTab::DeviceInfo && self.device_specs.loaded_for_serial.is_empty() {
                self.request_device_specs(ctx.clone());
            }
        }
        if hit_f5 {
            self.refresh_devices(ctx.clone());
            match self.active_tab {
                AppTab::DeviceInfo => self.request_device_specs(ctx.clone()),
                AppTab::Tools => match self.tools_subtab {
                    ToolsSubTab::Files => {
                        let p = self.remote_path.clone();
                        self.load_remote_dir(ctx.clone(), p);
                    }
                    ToolsSubTab::Apps => self.load_installed_apps(ctx.clone()),
                    ToolsSubTab::Logcat => self.load_logcat_snapshot(ctx.clone()),
                    ToolsSubTab::Transfer => self.lan.refresh_phone_shared_files(),
                    _ => {}
                },
                _ => {}
            }
        }

        self.render_modern_shell(ctx, &stats);
    }
}

#[path = "ui_actions.rs"]
mod ui_actions;

#[path = "ui_widgets.rs"]
mod ui_widgets;
use ui_widgets::*;
#[path = "ui_features.rs"]
mod ui_features;
#[path = "ui_modern.rs"]
mod ui_modern;
#[path = "ui_modern_tools.rs"]
mod ui_modern_tools;
#[path = "ui_transfer.rs"]
mod ui_transfer;
