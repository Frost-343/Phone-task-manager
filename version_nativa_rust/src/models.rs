#![allow(dead_code)]
use crate::i18n::{is_en, tr};

#[derive(Clone, Debug)]
pub struct DeviceEntry {
    pub serial: String,
    pub state: String,
    pub model: String,
    pub transport: String,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct ActionResult {
    pub ok: bool,
    pub message: String,
    pub extra_path: Option<String>,
}

impl ActionResult {
    pub fn ok(message: impl Into<String>) -> Self {
        Self {
            ok: true,
            message: message.into(),
            extra_path: None,
        }
    }

    pub fn err(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            message: message.into(),
            extra_path: None,
        }
    }

    pub fn ok_with_path(message: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            ok: true,
            message: message.into(),
            extra_path: Some(path.into()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ProcessItem {
    pub pid: i32,
    pub name: String,
    pub package: String,
    pub stoppable: bool,
    pub cpu_pct: f64,
    pub mem_pct: f64,
}

#[derive(Clone, Debug)]
pub struct RemoteFileItem {
    pub name: String,
    pub full_path: String,
    pub is_dir: bool,
    pub size_display: String,
    pub modified_display: String,
    pub kind_display: String,
}

#[derive(Clone, Debug)]
pub struct FolderUsageItem {
    pub label: String,
    pub size_kb: i64,
    pub size_display: String,
}

#[derive(Clone, Debug, Default)]
pub struct CoreLiveStat {
    pub index: usize,
    pub usage_pct: Option<f64>,
    pub cur_mhz: u32,
    pub max_mhz: u32,
}

impl CoreLiveStat {
    pub fn effective_pct(&self) -> f64 {
        if let Some(u) = self.usage_pct {
            u.clamp(0.0, 100.0)
        } else if self.max_mhz > 0 {
            ((self.cur_mhz as f64 / self.max_mhz as f64) * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        }
    }
}

#[derive(Clone, Debug)]
pub struct HistorySample {
    pub epoch_sec: f64,
    pub time_str: String,
    pub cpu_pct: f64,
    pub cpu_sys_pct: f64,
    pub cpu_ghz: Option<f64>,
    pub ram_used_pct: f64,
    pub ram_free_mb: i32,
    pub battery_pct: Option<i32>,
    pub temp_c: Option<f64>,
    pub charge_watts: Option<f64>,
    pub rx_kbps: f64,
    pub tx_kbps: f64,
    pub rx_bytes: i64,
    pub tx_bytes: i64,
    pub health_score: i32,
    pub gpu_pct: Option<f64>,
    pub gpu_mhz: Option<u32>,
    pub display_fps: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct HistorySummary {
    pub count: usize,
    pub duration_str: String,
    pub cpu_avg: f64,
    pub cpu_max: f64,
    pub cpu_min: f64,
    pub ram_avg: f64,
    pub ram_max: f64,
    pub ram_min_free_mb: i32,
    pub temp_avg: Option<f64>,
    pub temp_max: Option<f64>,
    pub temp_min: Option<f64>,
    pub watts_avg: Option<f64>,
    pub watts_max: Option<f64>,
    pub bat_rate_per_hour: Option<f64>,
    pub rx_total_mb: f64,
    pub tx_total_mb: f64,
    pub rx_peak_kbps: f64,
    pub tx_peak_kbps: f64,
    pub gpu_avg: Option<f64>,
    pub gpu_max: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct PhoneStats {
    pub connected: bool,
    pub error: String,
    pub timestamp: String,
    pub serial: String,
    pub transport: String,
    pub model: String,
    pub android_version: String,
    pub sdk_version: String,
    pub cores: Option<i32>,
    pub uptime: String,
    pub cpu_name: String,
    pub cpu_abi: String,
    pub cpu_cur_ghz: Option<f64>,
    pub cpu_max_ghz: Option<f64>,

    pub gpu_load_pct: Option<f64>,
    pub gpu_freq_mhz: Option<u32>,
    pub gpu_model_live: String,
    pub display_fps: Option<f64>,

    pub cpu_total_pct: f64,
    pub cpu_user_pct: f64,
    pub cpu_sys_pct: f64,
    pub cpu_iowait_pct: f64,
    pub cpu_cores_live: Vec<CoreLiveStat>,

    pub ram_total_mb: i32,
    pub ram_free_mb: i32,
    pub ram_used_pct: i32,
    pub ram_in_use_mb: i32,
    pub ram_cached_mb: i32,
    pub ram_strict_free_mb: i32,
    pub swap_total_mb: i32,
    pub swap_used_mb: i32,

    pub battery_level: Option<i32>,
    pub temp_c: Option<f64>,
    pub battery_status: String,
    pub battery_health: String,
    pub power_source: String,
    pub voltage_v: Option<f64>,
    pub charge_watts: Option<f64>,
    pub charge_watts_is_max: bool,
    pub charge_current_ma: Option<i32>,

    pub storage_size: String,
    pub storage_used: String,
    pub storage_avail: String,
    pub storage_pct: i32,

    pub net_rx_str: String,
    pub net_tx_str: String,
    pub net_rx_kbps: f64,
    pub net_tx_kbps: f64,

    pub health_score: i32,
    pub health_label: String,
    pub health_tips: Vec<String>,
    pub processes: Vec<ProcessItem>,
}

impl Default for PhoneStats {
    fn default() -> Self {
        Self {
            connected: false,
            error: tr(
                "Searching for Android device via USB or Wi-Fi...",
                "Buscando dispositivo Android por USB o Wi-Fi...",
            )
            .to_string(),
            timestamp: "--:--:--".to_string(),
            serial: String::new(),
            transport: String::new(),
            model: String::new(),
            android_version: String::new(),
            sdk_version: String::new(),
            cores: None,
            uptime: "--".to_string(),
            cpu_name: "--".to_string(),
            cpu_abi: "--".to_string(),
            cpu_cur_ghz: None,
            cpu_max_ghz: None,
            gpu_load_pct: None,
            gpu_freq_mhz: None,
            gpu_model_live: String::new(),
            display_fps: None,
            cpu_total_pct: 0.0,
            cpu_user_pct: 0.0,
            cpu_sys_pct: 0.0,
            cpu_iowait_pct: 0.0,
            cpu_cores_live: Vec::new(),
            ram_total_mb: 0,
            ram_free_mb: 0,
            ram_used_pct: 0,
            ram_in_use_mb: 0,
            ram_cached_mb: 0,
            ram_strict_free_mb: 0,
            swap_total_mb: 0,
            swap_used_mb: 0,
            battery_level: None,
            temp_c: None,
            battery_status: "--".to_string(),
            battery_health: "--".to_string(),
            power_source: "--".to_string(),
            voltage_v: None,
            charge_watts: None,
            charge_watts_is_max: false,
            charge_current_ma: None,
            storage_size: "--".to_string(),
            storage_used: "--".to_string(),
            storage_avail: "--".to_string(),
            storage_pct: 0,
            net_rx_str: "0.0 KB/s".to_string(),
            net_tx_str: "0.0 KB/s".to_string(),
            net_rx_kbps: 0.0,
            net_tx_kbps: 0.0,
            health_score: 0,
            health_label: "--".to_string(),
            health_tips: Vec::new(),
            processes: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct DeviceSpecs {
    pub loaded_for_serial: String,
    pub fetched_at: String,

    // 1. Identidad general
    pub market_name: String,
    pub manufacturer: String,
    pub brand: String,
    pub model: String,
    pub codename: String,
    pub board_platform: String,
    pub hardware_serial: String,
    pub connection_endpoint: String,

    // 2. Procesador (CPU / SoC) y Gráficos (GPU)
    pub soc_name: String,
    pub cpu_arch: String,
    pub supported_abis: String,
    pub cores_count: String,
    pub cpu_clusters: String,
    pub cpu_governor: String,
    pub gpu_renderer: String,
    pub opengl_version: String,
    pub vulkan_support: String,

    // 3. Pantalla
    pub screen_resolution: String,
    pub screen_density: String,
    pub screen_size_inches: String,
    pub refresh_rate: String,
    pub max_refresh_hz: Option<i32>,
    pub supported_refresh_hz: Vec<i32>,
    pub hdr_capabilities: String,

    // 4. Memoria y Almacenamiento
    pub ram_total: String,
    pub zram_swap: String,
    pub dalvik_heap: String,
    pub storage_data: String,
    pub storage_system: String,
    pub installed_apps: String,

    // 5. Batería (física)
    pub battery_real_mah: Option<i32>,
    pub battery_design_mah_num: Option<i32>,
    pub battery_design_mah: String,
    pub battery_current_full_mah: String,
    pub battery_technology: String,
    pub battery_cycles: String,

    // 6. Sistema Operativo y Seguridad
    pub android_release: String,
    pub custom_ui: String,
    pub security_patch: String,
    pub build_id: String,
    pub kernel_version: String,
    pub bootloader_state: String,
    pub encryption_selinux: String,
    pub locale_timezone: String,
    pub fingerprint: String,

    // 7. Conectividad, Radio y Sensores
    pub sim_operator: String,
    pub mobile_network_type: String,
    pub baseband: String,
    pub wifi_ip: String,
    pub wifi_mac: String,
    pub hardware_features: Vec<(String, bool)>,
}

impl Default for DeviceSpecs {
    fn default() -> Self {
        Self {
            loaded_for_serial: String::new(),
            fetched_at: "--:--:--".to_string(),
            market_name: "--".to_string(),
            manufacturer: "--".to_string(),
            brand: "--".to_string(),
            model: "--".to_string(),
            codename: "--".to_string(),
            board_platform: "--".to_string(),
            hardware_serial: "--".to_string(),
            connection_endpoint: "--".to_string(),
            soc_name: "--".to_string(),
            cpu_arch: "--".to_string(),
            supported_abis: "--".to_string(),
            cores_count: "--".to_string(),
            cpu_clusters: "--".to_string(),
            cpu_governor: "--".to_string(),
            gpu_renderer: "--".to_string(),
            opengl_version: "--".to_string(),
            vulkan_support: "--".to_string(),
            screen_resolution: "--".to_string(),
            screen_density: "--".to_string(),
            screen_size_inches: "--".to_string(),
            refresh_rate: "--".to_string(),
            max_refresh_hz: None,
            supported_refresh_hz: Vec::new(),
            hdr_capabilities: "--".to_string(),
            ram_total: "--".to_string(),
            zram_swap: "--".to_string(),
            dalvik_heap: "--".to_string(),
            storage_data: "--".to_string(),
            storage_system: "--".to_string(),
            installed_apps: "--".to_string(),
            battery_real_mah: None,
            battery_design_mah_num: None,
            battery_design_mah: "--".to_string(),
            battery_current_full_mah: "--".to_string(),
            battery_technology: "--".to_string(),
            battery_cycles: "--".to_string(),
            android_release: "--".to_string(),
            custom_ui: "--".to_string(),
            security_patch: "--".to_string(),
            build_id: "--".to_string(),
            kernel_version: "--".to_string(),
            bootloader_state: "--".to_string(),
            encryption_selinux: "--".to_string(),
            locale_timezone: "--".to_string(),
            fingerprint: "--".to_string(),
            sim_operator: "--".to_string(),
            mobile_network_type: "--".to_string(),
            baseband: "--".to_string(),
            wifi_ip: "--".to_string(),
            wifi_mac: "--".to_string(),
            hardware_features: Vec::new(),
        }
    }
}

impl DeviceSpecs {
    pub fn to_report_text(&self, live: &PhoneStats) -> String {
        let mut s = String::with_capacity(2048);
        s.push_str("============================================================\n");
        s.push_str(
            &(if is_en() {
                format!("DEVICE TECHNICAL REPORT: {}\n", self.market_name)
            } else {
                format!(" INFORME TÉCNICO DEL DISPOSITIVO: {}\n", self.market_name)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!(" Generated: {}\n", self.fetched_at)
            } else {
                format!(" Generado: {}\n", self.fetched_at)
            }),
        );
        s.push_str("============================================================\n\n");

        s.push_str(tr(
            "[DEVICE IDENTIFICATION]\n",
            "[IDENTIDAD DEL DISPOSITIVO]\n",
        ));
        s.push_str(
            &(if is_en() {
                format!("  Commercial Name: {}\n", self.market_name)
            } else {
                format!("  Nombre comercial : {}\n", self.market_name)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!(
                    "  Manufacturer/Brand: {} / {}\n",
                    self.manufacturer, self.brand
                )
            } else {
                format!(
                    "  Fabricante / Marca: {} / {}\n",
                    self.manufacturer, self.brand
                )
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Technical Model: {}\n", self.model)
            } else {
                format!("  Modelo técnico   : {}\n", self.model)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Key Name: {}\n", self.codename)
            } else {
                format!("  Nombre clave     : {}\n", self.codename)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Hardware Platform: {}\n", self.board_platform)
            } else {
                format!("  Placa / Plataforma: {}\n", self.board_platform)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  HW Serial Number: {}\n", self.hardware_serial)
            } else {
                format!("  N.º de serie HW  : {}\n", self.hardware_serial)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  ADB Connection: {}\n\n", self.connection_endpoint)
            } else {
                format!("  Conexión ADB     : {}\n\n", self.connection_endpoint)
            }),
        );

        s.push_str(tr(
            "[PROCESSOR (CPU / SoC) AND GRAPHICS (GPU)]\n",
            "[PROCESADOR (CPU / SoC) Y GRÁFICOS (GPU)]\n",
        ));
        s.push_str(
            &(if is_en() {
                format!("  Processor / SoC: {}\n", self.soc_name)
            } else {
                format!("  Procesador / SoC : {}\n", self.soc_name)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Architecture: {}\n", self.cpu_arch)
            } else {
                format!("  Arquitectura     : {}\n", self.cpu_arch)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Supported ABIs: {}\n", self.supported_abis)
            } else {
                format!("  ABIs soportadas  : {}\n", self.supported_abis)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  CPU Cores: {}\n", self.cores_count)
            } else {
                format!("  Núcleos          : {}\n", self.cores_count)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  CPU Clusters: {}\n", self.cpu_clusters)
            } else {
                format!("  Clústeres CPU    : {}\n", self.cpu_clusters)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  CPU Governor: {}\n", self.cpu_governor)
            } else {
                format!("  Gobernador CPU   : {}\n", self.cpu_governor)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  GPU / Rendering: {}\n", self.gpu_renderer)
            } else {
                format!("  GPU / Render     : {}\n", self.gpu_renderer)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  OpenGL ES: {}\n", self.opengl_version)
            } else {
                format!("  OpenGL ES        : {}\n", self.opengl_version)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Vulkan: {}\n\n", self.vulkan_support)
            } else {
                format!("  Vulkan           : {}\n\n", self.vulkan_support)
            }),
        );

        s.push_str(tr(
            "[SCREEN AND VISUALIZATION]\n",
            "[PANTALLA Y VISUALIZACIÓN]\n",
        ));
        s.push_str(
            &(if is_en() {
                format!("  Physical Resolution: {}\n", self.screen_resolution)
            } else {
                format!("  Resolución física: {}\n", self.screen_resolution)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Estimated size  : {}\n", self.screen_size_inches)
            } else {
                format!("  Tamaño estimado  : {}\n", self.screen_size_inches)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Density         : {}\n", self.screen_density)
            } else {
                format!("  Densidad         : {}\n", self.screen_density)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Refresh rate    : {}\n", self.refresh_rate)
            } else {
                format!("  Tasa de refresco : {}\n", self.refresh_rate)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  HDR support     : {}\n\n", self.hdr_capabilities)
            } else {
                format!("  Soporte HDR      : {}\n\n", self.hdr_capabilities)
            }),
        );

        s.push_str(tr("[MEMORY AND STORAGE]\n", "[MEMORIA Y ALMACENAMIENTO]\n"));
        s.push_str(
            &(if is_en() {
                format!("  Total RAM       : {}\n", self.ram_total)
            } else {
                format!("  Memoria RAM total: {}\n", self.ram_total)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Swap / ZRAM     : {}\n", self.zram_swap)
            } else {
                format!("  Swap / ZRAM      : {}\n", self.zram_swap)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Dalvik/ART Heap : {}\n", self.dalvik_heap)
            } else {
                format!("  Heap Dalvik/ART  : {}\n", self.dalvik_heap)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  /data partition : {}\n", self.storage_data)
            } else {
                format!("  Partición /data  : {}\n", self.storage_data)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  System partition: {}\n", self.storage_system)
            } else {
                format!("  Partición sistema: {}\n", self.storage_system)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Installed apps  : {}\n\n", self.installed_apps)
            } else {
                format!("  Apps instaladas  : {}\n\n", self.installed_apps)
            }),
        );

        s.push_str(tr("[BATTERY AND ENERGY]\n", "[BATERÍA Y ENERGÍA]\n"));
        s.push_str(
            &(if is_en() {
                format!("  Design capacity : {}\n", self.battery_design_mah)
            } else {
                format!("  Capacidad diseño : {}\n", self.battery_design_mah)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Current capacity: {}\n", self.battery_current_full_mah)
            } else {
                format!("  Capacidad actual : {}\n", self.battery_current_full_mah)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Technology      : {}\n", self.battery_technology)
            } else {
                format!("  Tecnología       : {}\n", self.battery_technology)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Charge cycles   : {}\n", self.battery_cycles)
            } else {
                format!("  Ciclos de carga  : {}\n", self.battery_cycles)
            }),
        );
        if live.connected {
            s.push_str(
                &(if is_en() {
                    format!(
                        "  Current status  : {}% · {} · {:.1} °C · {:.2} V\n\n",
                        live.battery_level.unwrap_or(0),
                        live.battery_status,
                        live.temp_c.unwrap_or(0.0),
                        live.voltage_v.unwrap_or(0.0)
                    )
                } else {
                    format!(
                        "  Estado actual    : {}% · {} · {:.1} °C · {:.2} V\n\n",
                        live.battery_level.unwrap_or(0),
                        live.battery_status,
                        live.temp_c.unwrap_or(0.0),
                        live.voltage_v.unwrap_or(0.0)
                    )
                }),
            );
        } else {
            s.push('\n');
        }

        s.push_str(tr(
            "[OPERATING SYSTEM AND SECURITY]\n",
            "[SISTEMA OPERATIVO Y SEGURIDAD]\n",
        ));
        s.push_str(
            &(if is_en() {
                format!("  Android version : {}\n", self.android_release)
            } else {
                format!("  Versión Android  : {}\n", self.android_release)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Skin / Interface: {}\n", self.custom_ui)
            } else {
                format!("  Capa / Interfaz  : {}\n", self.custom_ui)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Security patch  : {}\n", self.security_patch)
            } else {
                format!("  Parche seguridad : {}\n", self.security_patch)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Build           : {}\n", self.build_id)
            } else {
                format!("  Compilación      : {}\n", self.build_id)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Linux kernel    : {}\n", self.kernel_version)
            } else {
                format!("  Kernel Linux     : {}\n", self.kernel_version)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Bootloader      : {}\n", self.bootloader_state)
            } else {
                format!("  Bootloader       : {}\n", self.bootloader_state)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Security        : {}\n", self.encryption_selinux)
            } else {
                format!("  Seguridad        : {}\n", self.encryption_selinux)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Language / Region  : {}\n", self.locale_timezone)
            } else {
                format!("  Idioma / Región  : {}\n", self.locale_timezone)
            }),
        );
        s.push_str(&format!("  Fingerprint      : {}\n\n", self.fingerprint));

        s.push_str(tr(
            "[CONNECTIVITY AND SENSORS]\n",
            "[CONECTIVIDAD Y SENSORES]\n",
        ));
        s.push_str(
            &(if is_en() {
                format!("  SIM Operator     : {}\n", self.sim_operator)
            } else {
                format!("  Operador SIM     : {}\n", self.sim_operator)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Mobile Network   : {}\n", self.mobile_network_type)
            } else {
                format!("  Red móvil        : {}\n", self.mobile_network_type)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Baseband         : {}\n", self.baseband)
            } else {
                format!("  Banda base       : {}\n", self.baseband)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Wi-Fi IP (wlan0) : {}\n", self.wifi_ip)
            } else {
                format!("  IP Wi-Fi (wlan0) : {}\n", self.wifi_ip)
            }),
        );
        s.push_str(
            &(if is_en() {
                format!("  Wi-Fi MAC        : {}\n", self.wifi_mac)
            } else {
                format!("  MAC Wi-Fi        : {}\n", self.wifi_mac)
            }),
        );
        if !self.hardware_features.is_empty() {
            s.push_str(tr("  Features         :\n", "  Características  :\n"));
            for (name, ok) in &self.hardware_features {
                s.push_str(&format!(
                    "    - {:<22}: {}\n",
                    name,
                    if *ok {
                        tr("Available", "Disponible")
                    } else {
                        tr("Not detected", "No detectado")
                    }
                ));
            }
        }
        s
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AppTab {
    Processes,
    Performance,
    DeviceInfo,
    Tools,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolsSubTab {
    Transfer,
    Screen,
    Files,
    Apps,
    Logcat,
    Optimize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppTheme {
    StudioDark,
    StudioAurora,
    StudioLight,
}

impl AppTheme {
    pub const ALL: [AppTheme; 3] = [Self::StudioDark, Self::StudioAurora, Self::StudioLight];

    pub fn to_code(self) -> u8 {
        match self {
            Self::StudioDark => 0,
            Self::StudioAurora => 1,
            Self::StudioLight => 2,
        }
    }

    pub fn from_code(v: u8) -> Self {
        match v {
            1 => Self::StudioAurora,
            2 => Self::StudioLight,
            _ => Self::StudioDark,
        }
    }

    pub fn id_str(self) -> &'static str {
        match self {
            Self::StudioDark => "studio_dark",
            Self::StudioAurora => "studio_aurora",
            Self::StudioLight => "studio_light",
        }
    }

    pub fn from_id_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "studio_aurora" | "aurora" => Self::StudioAurora,
            "studio_light" | "light" | "claro" => Self::StudioLight,
            _ => Self::StudioDark,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::StudioDark => crate::i18n::tr("✨ Studio Dark", "✨ Studio Oscuro"),
            Self::StudioAurora => tr("🌌 Aurora Studio", "🌌 Studio Aurora"),
            Self::StudioLight => crate::i18n::tr("☀ Studio Light", "☀ Studio Claro"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProcSortCol {
    Pid,
    Name,
    Kind,
    Cpu,
    Mem,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RefreshInterval {
    Sec1,
    Sec2_5,
    Sec3,
}

impl RefreshInterval {
    pub fn millis(self) -> u64 {
        match self {
            Self::Sec1 => 1000,
            Self::Sec2_5 => 2500,
            Self::Sec3 => 3000,
        }
    }

    pub fn from_millis(ms: u64) -> Self {
        match ms {
            2200..=2799 => Self::Sec2_5,
            2800.. => Self::Sec3,
            _ => Self::Sec1,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Sec1 => "1s",
            Self::Sec2_5 => "2.5s",
            Self::Sec3 => "3s",
        }
    }

    /// Shell sleep inside ADB loop (~0.35s command execution time compensated).
    pub fn shell_sleep_arg(self) -> &'static str {
        match self {
            Self::Sec1 => "0.65",
            Self::Sec2_5 => "2.15",
            Self::Sec3 => "2.65",
        }
    }
}

#[derive(Clone, Debug)]
pub struct StandbyAppItem {
    pub package: String,
    pub bucket_label: String,
    pub is_restricted: bool,
}

#[derive(Clone, Debug)]
pub struct InstalledAppItem {
    pub package: String,
    pub friendly_name: String,
    pub apk_path: String,
    pub is_system: bool,
    pub enabled: bool,
    pub protected: bool,
}

#[derive(Clone, Debug)]
pub struct LogcatEntry {
    pub timestamp: String,
    pub pid: String,
    pub level: char,
    pub tag: String,
    pub message: String,
    pub is_crash: bool,
}

#[derive(Clone, Debug)]
pub struct AppErrorEntry {
    pub timestamp: String,
    pub source: String,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrcpyMode {
    Mirror,
    VirtualDisplay,
    Camera,
    AudioOnly,
}

impl ScrcpyMode {
    pub fn id_str(self) -> &'static str {
        match self {
            Self::Mirror => "mirror",
            Self::VirtualDisplay => "virtual_display",
            Self::Camera => "camera",
            Self::AudioOnly => "audio_only",
        }
    }

    pub fn from_id_str(s: &str) -> Self {
        match s.trim() {
            "virtual_display" | "vd" => Self::VirtualDisplay,
            "camera" => Self::Camera,
            "audio_only" | "audio" => Self::AudioOnly,
            _ => Self::Mirror,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrcpyPreset {
    Auto,
    Ultra120,
    High60,
    Wifi,
    Eco,
}

impl ScrcpyPreset {
    pub fn id_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Ultra120 => "ultra120",
            Self::High60 => "high",
            Self::Wifi => "wifi",
            Self::Eco => "eco",
        }
    }

    pub fn from_id_str(s: &str) -> Self {
        match s.trim() {
            "ultra120" | "120" => Self::Ultra120,
            "high" | "high60" => Self::High60,
            "wifi" => Self::Wifi,
            "eco" => Self::Eco,
            _ => Self::Auto,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrcpyCodec {
    H264,
    H265,
    Av1,
    Vp9,
}

impl ScrcpyCodec {
    pub fn id_str(self) -> &'static str {
        match self {
            Self::H264 => "h264",
            Self::H265 => "h265",
            Self::Av1 => "av1",
            Self::Vp9 => "vp9",
        }
    }

    pub fn from_id_str(s: &str) -> Self {
        match s.trim() {
            "h265" | "hevc" => Self::H265,
            "av1" => Self::Av1,
            "vp9" => Self::Vp9,
            _ => Self::H264,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrcpyHwDec {
    Auto,
    D3d11va,
    Disabled,
}

impl ScrcpyHwDec {
    pub fn id_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::D3d11va => "d3d11va",
            Self::Disabled => "disabled",
        }
    }

    pub fn from_id_str(s: &str) -> Self {
        match s.trim() {
            "d3d11va" => Self::D3d11va,
            "disabled" | "sw" | "cpu" => Self::Disabled,
            _ => Self::Auto,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrcpyAudioMode {
    Off,
    PcOnly,
    Duplicate,
    Mic,
}

impl ScrcpyAudioMode {
    pub fn id_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::PcOnly => "pc",
            Self::Duplicate => "dup",
            Self::Mic => "mic",
        }
    }

    pub fn from_id_str(s: &str) -> Self {
        match s.trim() {
            "pc" | "output" => Self::PcOnly,
            "dup" | "duplicate" => Self::Duplicate,
            "mic" => Self::Mic,
            _ => Self::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrcpyCameraFacing {
    Back,
    Front,
}

impl ScrcpyCameraFacing {
    pub fn id_str(self) -> &'static str {
        match self {
            Self::Back => "back",
            Self::Front => "front",
        }
    }

    pub fn from_id_str(s: &str) -> Self {
        match s.trim() {
            "front" => Self::Front,
            _ => Self::Back,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScrcpyLaunchConfig {
    pub mode: ScrcpyMode,
    pub preset: ScrcpyPreset,
    pub codec: ScrcpyCodec,
    pub hwdec: ScrcpyHwDec,
    pub audio_mode: ScrcpyAudioMode,
    pub turn_screen_off: bool,
    pub keep_active: bool,
    pub always_on_top: bool,
    pub view_only: bool,
    pub uhid_keyboard: bool,
    pub uhid_gamepad: bool,
    pub record_session: bool,
    pub vd_flex: bool,
    pub vd_desktop_mode: bool,
    pub vd_keep_content_on_close: bool,
    pub vd_start_app: String,
    pub camera_facing: ScrcpyCameraFacing,
    pub camera_torch: bool,
    pub camera_zoom: f32,
    pub background_hex: Option<String>,
    pub record_path: Option<std::path::PathBuf>,
}

impl Default for ScrcpyLaunchConfig {
    fn default() -> Self {
        Self {
            mode: ScrcpyMode::Mirror,
            preset: ScrcpyPreset::Auto,
            codec: ScrcpyCodec::H264,
            hwdec: ScrcpyHwDec::Auto,
            audio_mode: ScrcpyAudioMode::Off,
            turn_screen_off: false,
            keep_active: false,
            always_on_top: false,
            view_only: false,
            uhid_keyboard: false,
            uhid_gamepad: false,
            record_session: false,
            vd_flex: true,
            vd_desktop_mode: false,
            vd_keep_content_on_close: true,
            vd_start_app: String::new(),
            camera_facing: ScrcpyCameraFacing::Back,
            camera_torch: false,
            camera_zoom: 1.0,
            background_hex: None,
            record_path: None,
        }
    }
}

impl ScrcpyLaunchConfig {
    pub fn serialize_prefs(&self) -> String {
        let bool_s = |b: bool| if b { "1" } else { "0" };
        let clean_app = self
            .vd_start_app
            .replace(['\r', '\n'], "")
            .trim()
            .to_string();
        [
            format!("mode={}", self.mode.id_str()),
            format!("preset={}", self.preset.id_str()),
            format!("codec={}", self.codec.id_str()),
            format!("hwdec={}", self.hwdec.id_str()),
            format!("audio_mode={}", self.audio_mode.id_str()),
            format!("turn_screen_off={}", bool_s(self.turn_screen_off)),
            format!("keep_active={}", bool_s(self.keep_active)),
            format!("always_on_top={}", bool_s(self.always_on_top)),
            format!("view_only={}", bool_s(self.view_only)),
            format!("uhid_keyboard={}", bool_s(self.uhid_keyboard)),
            format!("uhid_gamepad={}", bool_s(self.uhid_gamepad)),
            format!("record_session={}", bool_s(self.record_session)),
            format!("vd_flex={}", bool_s(self.vd_flex)),
            format!("vd_desktop_mode={}", bool_s(self.vd_desktop_mode)),
            format!(
                "vd_keep_content_on_close={}",
                bool_s(self.vd_keep_content_on_close)
            ),
            format!("vd_start_app={clean_app}"),
            format!("camera_facing={}", self.camera_facing.id_str()),
            format!("camera_torch={}", bool_s(self.camera_torch)),
            format!("camera_zoom={:.1}", self.camera_zoom.clamp(1.0, 8.0)),
        ]
        .join("\n")
    }

    pub fn deserialize_prefs(raw: &str) -> Self {
        let parse_bool = |v: &str| matches!(v.trim(), "1" | "true" | "on" | "yes");
        let mut cfg = Self::default();
        for line in raw.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            match k.trim() {
                "mode" => cfg.mode = ScrcpyMode::from_id_str(v),
                "preset" => cfg.preset = ScrcpyPreset::from_id_str(v),
                "codec" => cfg.codec = ScrcpyCodec::from_id_str(v),
                "hwdec" => cfg.hwdec = ScrcpyHwDec::from_id_str(v),
                "audio_mode" => cfg.audio_mode = ScrcpyAudioMode::from_id_str(v),
                "turn_screen_off" => cfg.turn_screen_off = parse_bool(v),
                "keep_active" => cfg.keep_active = parse_bool(v),
                "always_on_top" => cfg.always_on_top = parse_bool(v),
                "view_only" => cfg.view_only = parse_bool(v),
                "uhid_keyboard" => cfg.uhid_keyboard = parse_bool(v),
                "uhid_gamepad" => cfg.uhid_gamepad = parse_bool(v),
                "record_session" => cfg.record_session = parse_bool(v),
                "vd_flex" => cfg.vd_flex = parse_bool(v),
                "vd_desktop_mode" => cfg.vd_desktop_mode = parse_bool(v),
                "vd_keep_content_on_close" => cfg.vd_keep_content_on_close = parse_bool(v),
                "vd_start_app" => cfg.vd_start_app = v.trim().to_string(),
                "camera_facing" => cfg.camera_facing = ScrcpyCameraFacing::from_id_str(v),
                "camera_torch" => cfg.camera_torch = parse_bool(v),
                "camera_zoom" => {
                    if let Ok(z) = v.trim().parse::<f32>() {
                        if z.is_finite() {
                            cfg.camera_zoom = z.clamp(1.0, 8.0);
                        }
                    }
                }
                _ => {}
            }
        }
        cfg
    }
}
