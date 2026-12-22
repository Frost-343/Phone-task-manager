use super::*;
use crate::i18n::{is_en, tr};

pub(crate) fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

pub fn normalize_remote_path(path: &str) -> String {
    let raw = if path.trim().is_empty() {
        "/sdcard/Download".to_string()
    } else {
        path.trim().replace('\\', "/")
    };
    let mut parts: Vec<&str> = Vec::new();
    for seg in raw.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            parts.pop();
        } else {
            parts.push(seg);
        }
    }
    format!("/{}", parts.join("/"))
}

pub(super) fn get_file_kind(name: &str) -> String {
    let ext = Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| format!(".{}", s.to_ascii_lowercase()))
        .unwrap_or_default();
    match ext.as_str() {
        ".jpg" | ".jpeg" | ".png" | ".webp" | ".gif" | ".heic" => tr("Image", "Imagen").to_string(),
        ".mp4" | ".mkv" | ".mov" | ".avi" | ".webm" => "Video".to_string(),
        ".mp3" | ".wav" | ".flac" | ".ogg" | ".m4a" | ".opus" => "Audio".to_string(),
        ".apk" => "App APK".to_string(),
        ".pdf" | ".doc" | ".docx" | ".xls" | ".xlsx" | ".txt" => {
            tr("Document", "Documento").to_string()
        }
        ".zip" | ".rar" | ".7z" | ".tar" | ".gz" => tr("Compressed", "Comprimido").to_string(),
        "" => tr("File", "Archivo").to_string(),
        other => {
            if is_en() {
                format!("File {other}")
            } else {
                format!("Archivo {other}")
            }
        }
    }
}

pub(super) fn parse_df_kb(df_text: &str) -> (i64, i64, i64, i32) {
    let lines: Vec<&str> = df_text
        .lines()
        .map(str::trim)
        .filter(|l| {
            !l.is_empty()
                && !l.to_ascii_lowercase().starts_with("filesystem")
                && !l.to_ascii_lowercase().starts_with("sistema")
        })
        .collect();
    let mut merged = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !lines[i].contains(' ') && i + 1 < lines.len() {
            merged.push(format!("{} {}", lines[i], lines[i + 1]));
            i += 2;
        } else {
            merged.push(lines[i].to_string());
            i += 1;
        }
    }
    static DF_RE: OnceLock<Regex> = OnceLock::new();
    let df_re = DF_RE.get_or_init(|| Regex::new(r"(\d+)\s+(\d+)\s+(\d+)\s+(\d+)%").unwrap());
    for row in merged {
        if let Some(c) = df_re.captures(&row) {
            let sz = c[1].parse::<i64>().unwrap_or(0);
            let us = c[2].parse::<i64>().unwrap_or(0);
            let av = c[3].parse::<i64>().unwrap_or(0);
            let pct = c[4].parse::<i32>().unwrap_or(0).clamp(0, 100);
            return (sz, us, av, pct);
        }
    }
    (0, 0, 0, 0)
}

pub(super) fn compute_health(
    cpu: f64,
    ram_pct: i32,
    temp_c: Option<f64>,
    sto_pct: i32,
    uptime_sec: Option<f64>,
) -> (i32, String, Vec<String>) {
    let mut score = 100;
    let mut tips = Vec::new();

    if sto_pct >= 92 {
        score -= 26;
        tips.push(tr("Critical storage usage (>92%): tap 'Free space' on the storage card to clear caches without deleting your files.", "Almacenamiento crítico (>92%): pulsa 'Liberar espacio' en la tarjeta de almacenamiento para limpiar cachés sin borrar tus archivos.").to_string());
    } else if sto_pct >= 82 {
        score -= 12;
        tips.push(
            tr(
                "Reduced free space: use 'Free space' to clear temporary cache.",
                "Espacio libre reducido: usa 'Liberar espacio' para limpiar cachés temporales.",
            )
            .to_string(),
        );
    }

    if ram_pct >= 90 {
        score -= 22;
        tips.push(tr("Very high RAM usage: tap 'Free RAM' on the RAM card or stop background apps.", "Memoria RAM muy saturada: pulsa 'Liberar RAM' dentro de la tarjeta de RAM o detén apps en segundo plano.").to_string());
    } else if ram_pct >= 80 {
        score -= 10;
        tips.push(
            tr(
                "High RAM usage: freeing inactive processes will improve multitasking.",
                "Uso de RAM elevado: liberar procesos inactivos mejorará la multitarea.",
            )
            .to_string(),
        );
    }

    if let Some(t) = temp_c {
        if t >= 43.0 {
            score -= 28;
            tips.push(if is_en() {
                format!("High temperature ({t:.1} °C): avoid demanding games while loading.")
            } else {
                format!("Temperatura alta ({t:.1} °C): evita juegos exigentes mientras carga.")
            });
        } else if t >= 39.0 {
            score -= 12;
            tips.push(if is_en() {
                format!("Tibia Temperature ({t:.1} °C): Monitorize background apps.")
            } else {
                format!("Temperatura tibia ({t:.1} °C): vigila aplicaciones en segundo plano.")
            });
        }
    }

    if cpu >= 85.0 {
        score -= 18;
        tips.push(tr("High CPU load (>85%): Check Active Processes to see which app consumes battery.", "Carga de CPU intensa (>85%): revisa Procesos Activos para ver qué app consume batería.").to_string());
    } else if cpu >= 65.0 {
        score -= 8;
    }

    if uptime_sec.is_some_and(|u| u >= 7.0 * 86400.0) {
        score -= 5;
        tips.push(
            tr(
                "More than 7 days running without restart: Periodic restart improves fluidity.",
                "Más de 7 días encendido sin reiniciar: un reinicio periódico mejora la fluidez.",
            )
            .to_string(),
        );
    }

    score = score.clamp(0, 100);
    let label = if score >= 85 {
        tr("Excellent", "Excelente")
    } else if score >= 65 {
        tr("Good", "Bueno")
    } else if score >= 45 {
        "Moderado"
    } else {
        tr("Attention", "Atención")
    }
    .to_string();

    if tips.is_empty() {
        tips.push(tr("Native Rust engine active: Phone operates at optimal temperature, memory, and space parameters.", "Motor nativo Rust activo: el teléfono funciona en parámetros óptimos de temperatura, memoria y espacio.").to_string());
    }
    (score, label, tips)
}

#[derive(Default)]
pub(super) struct BatteryDump {
    pub(super) level: Option<i32>,
    pub(super) temp_tenths: Option<i32>,
    pub(super) status: Option<i32>,
    pub(super) health: Option<i32>,
    pub(super) voltage_raw: Option<i32>,
    pub(super) max_chg_curr: Option<i32>,
    pub(super) max_chg_volt: Option<i32>,
    pub(super) ac_pow: bool,
    pub(super) usb_pow: bool,
    pub(super) wl_pow: bool,
}

pub(super) fn parse_battery_dump(text: &str) -> BatteryDump {
    let mut dump = BatteryDump::default();
    for line in text.lines() {
        let Some((k_raw, v_raw)) = line.split_once(':') else {
            continue;
        };
        let key = k_raw.trim();
        let val = v_raw.trim();
        if key.eq_ignore_ascii_case("level") {
            dump.level = val.parse::<i32>().ok();
        } else if key.eq_ignore_ascii_case("temperature") {
            dump.temp_tenths = val.parse::<i32>().ok();
        } else if key.eq_ignore_ascii_case("status") {
            dump.status = val.parse::<i32>().ok();
        } else if key.eq_ignore_ascii_case("health") {
            dump.health = val.parse::<i32>().ok();
        } else if key.eq_ignore_ascii_case("voltage") {
            dump.voltage_raw = val.parse::<i32>().ok();
        } else if key.eq_ignore_ascii_case("Max charging current") {
            dump.max_chg_curr = val.parse::<i32>().ok();
        } else if key.eq_ignore_ascii_case("Max charging voltage") {
            dump.max_chg_volt = val.parse::<i32>().ok();
        } else if key.eq_ignore_ascii_case("AC powered") {
            dump.ac_pow = val.eq_ignore_ascii_case("true");
        } else if key.eq_ignore_ascii_case("USB powered") {
            dump.usb_pow = val.eq_ignore_ascii_case("true");
        } else if key.eq_ignore_ascii_case("Wireless powered") {
            dump.wl_pow = val.eq_ignore_ascii_case("true");
        }
    }
    dump
}

#[derive(Default)]
pub(super) struct ProcMemKb {
    pub(super) total: i64,
    pub(super) avail: i64,
    pub(super) free: i64,
    pub(super) buffers: i64,
    pub(super) cached: i64,
    pub(super) sreclaim: i64,
    pub(super) swap_total: i64,
    pub(super) swap_free: i64,
}

pub(super) fn parse_kb_num(raw: &str) -> i64 {
    raw.split_whitespace()
        .next()
        .and_then(|tok| {
            if tok.contains(',') {
                tok.replace(',', "").parse::<i64>().ok()
            } else {
                tok.parse::<i64>().ok()
            }
        })
        .unwrap_or(0)
}

pub(super) fn parse_procmem_kb(text: &str) -> ProcMemKb {
    let mut pm = ProcMemKb::default();
    for line in text.lines() {
        let Some((k_raw, v_raw)) = line.split_once(':') else {
            continue;
        };
        match k_raw.trim() {
            "MemTotal" => pm.total = parse_kb_num(v_raw),
            "MemAvailable" => pm.avail = parse_kb_num(v_raw),
            "MemFree" => pm.free = parse_kb_num(v_raw),
            "Buffers" => pm.buffers = parse_kb_num(v_raw),
            "Cached" => pm.cached = parse_kb_num(v_raw),
            "SReclaimable" => pm.sreclaim = parse_kb_num(v_raw),
            "SwapTotal" => pm.swap_total = parse_kb_num(v_raw),
            "SwapFree" => pm.swap_free = parse_kb_num(v_raw),
            _ => {}
        }
    }
    pm
}

pub(super) fn extract_meminfo_kb(text: &str, target_key: &str) -> i64 {
    for line in text.lines() {
        if let Some((k_raw, v_raw)) = line.split_once(':') {
            if k_raw.trim().eq_ignore_ascii_case(target_key) {
                return parse_kb_num(v_raw);
            }
        }
    }
    0
}

pub fn format_kb(kb: f64) -> String {
    let v = kb.max(0.0);
    if v >= 1024.0 * 1024.0 {
        format!("{:.2} GB", v / (1024.0 * 1024.0))
    } else if v >= 1024.0 {
        format!("{:.1} MB", v / 1024.0)
    } else {
        format!("{} KB", v as i64)
    }
}

pub fn format_bytes(b: f64) -> String {
    let v = b.max(0.0);
    if v >= 1024.0 * 1024.0 * 1024.0 {
        format!("{:.2} GB", v / (1024.0 * 1024.0 * 1024.0))
    } else if v >= 1024.0 * 1024.0 {
        format!("{:.1} MB", v / (1024.0 * 1024.0))
    } else if v >= 1024.0 {
        format!("{:.1} KB", v / 1024.0)
    } else {
        format!("{} B", v as i64)
    }
}

pub fn format_rate_kbps(kbps: f64) -> String {
    if kbps >= 1024.0 {
        format!("{:.2} MB/s", kbps / 1024.0)
    } else {
        format!("{:.1} KB/s", kbps.max(0.0))
    }
}

pub fn format_uptime(sec: Option<f64>) -> String {
    let Some(s) = sec.filter(|v| *v > 0.0) else {
        return "--".to_string();
    };
    let total_mins = (s / 60.0) as i64;
    let days = total_mins / 1440;
    let rem = total_mins % 1440;
    let hours = rem / 60;
    let mins = rem % 60;
    if days > 0 {
        format!("{days}d {hours}h {mins}m")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{mins} min")
    }
}

pub(super) fn compute_charging_watts(
    status_code: Option<i32>,
    any_powered: bool,
    bat_voltage_v: Option<f64>,
    max_chg_curr_raw: Option<i32>,
    max_chg_volt_raw: Option<i32>,
    power_text: &str,
) -> (Option<f64>, bool, Option<i32>) {
    let mut map = std::collections::HashMap::new();
    for line in power_text.lines() {
        if let Some((k, v)) = line.trim().split_once('=') {
            if let Ok(val) = v.trim().parse::<i64>() {
                map.insert(k.trim(), val);
            }
        }
    }

    let is_charging = status_code == Some(2) || any_powered;

    let norm_volts = |raw: i64| -> f64 {
        let abs = raw.abs() as f64;
        if abs > 100_000.0 {
            abs / 1_000_000.0
        } else if abs > 100.0 {
            abs / 1_000.0
        } else {
            abs
        }
    };

    let norm_amps = |raw: i64| -> f64 {
        let abs = raw.abs() as f64;
        if abs > 12_000.0 {
            abs / 1_000_000.0
        } else if abs > 20.0 {
            abs / 1_000.0
        } else {
            abs
        }
    };

    let bat_v_sysfs = map
        .get("/sys/class/power_supply/Battery/voltage_now")
        .copied()
        .filter(|&v| v > 0)
        .map(norm_volts)
        .or(bat_voltage_v);

    let bat_curr_ma = [
        "/sys/class/power_supply/battery/current_now",
        "/sys/class/power_supply/Battery/current_now",
        "/sys/class/power_supply/bms/current_now",
        "/sys/class/power_supply/battery/current_avg",
        "/sys/class/power_supply/battery/BatteryAverageCurrent",
        "/sys/class/oplus_chg/battery/bcc_current",
    ]
    .iter()
    .find_map(|k| map.get(k).copied().filter(|&v| v != 0))
    .map(|raw| (norm_amps(raw) * 1000.0).round() as i32);

    if !is_charging {
        return (Some(0.0), false, bat_curr_ma);
    }

    // 1. Direct power_now (uW)
    if let Some(&pw) = map
        .get("/sys/class/power_supply/battery/power_now")
        .or_else(|| map.get("/sys/class/power_supply/Battery/power_now"))
    {
        if pw != 0 {
            let w = round1(pw.abs() as f64 / 1_000_000.0);
            return (Some(w), false, bat_curr_ma);
        }
    }

    // 1b. Honor / Huawei SuperCharge bus (vbus en mV, ibus en mA)
    if let (Some(&vbus), Some(&ibus)) = (
        map.get("/sys/class/hw_power/charger/charge_data/vbus"),
        map.get("/sys/class/hw_power/charger/charge_data/ibus"),
    ) {
        if vbus > 0 && ibus > 0 {
            let v = norm_volts(vbus);
            let i = norm_amps(ibus);
            let w = round1(v * i);
            if w > 0.2 {
                return (Some(w), false, Some((i * 1000.0).round() as i32));
            }
        }
    }

    // 2. USB / Charger input voltage * input current (Qualcomm, MediaTek Tecno, Honor)
    let usb_v = [
        "/sys/class/power_supply/usb/voltage_now",
        "/sys/class/power_supply/Usb/voltage_now",
        "/sys/class/power_supply/mtk-master-charger/voltage_now",
        "/sys/class/power_supply/charger/voltage_now",
    ]
    .iter()
    .find_map(|k| map.get(k).copied().filter(|&v| v > 0))
    .map(norm_volts);
    let usb_i = [
        "/sys/class/power_supply/usb/input_current_now",
        "/sys/class/power_supply/usb/current_now",
        "/sys/class/power_supply/Usb/current_now",
        "/sys/class/power_supply/Mains/current_now",
        "/sys/class/power_supply/mtk-master-charger/current_now",
        "/sys/class/power_supply/charger/current_now",
        "/sys/class/power_supply/ac/current_now",
        "/sys/class/power_supply/main/current_now",
    ]
    .iter()
    .find_map(|k| map.get(k).copied().filter(|&v| v != 0))
    .map(norm_amps);

    if let (Some(v), Some(i)) = (usb_v, usb_i) {
        let w = round1(v * i);
        if w > 0.0 {
            return (Some(w), false, Some((i * 1000.0).round() as i32));
        }
    }

    // 3. Battery voltage * battery current
    if let (Some(v), Some(ma)) = (bat_v_sysfs, bat_curr_ma) {
        if ma > 0 {
            let w = round1(v * (ma as f64 / 1000.0));
            if w > 0.0 {
                return (Some(w), false, Some(ma));
            }
        }
    }

    // 4. Fallback: negotiated max charging current & voltage from dumpsys battery
    if let Some(mc) = max_chg_curr_raw.filter(|&c| c > 0) {
        let amps = norm_amps(mc as i64);
        let volts = max_chg_volt_raw
            .filter(|&v| v > 0)
            .map(|v| norm_volts(v as i64))
            .or(bat_voltage_v)
            .unwrap_or(5.0);
        let w = round1(volts * amps);
        if w > 0.0 {
            return (Some(w), true, Some((amps * 1000.0).round() as i32));
        }
    }

    (None, false, bat_curr_ma)
}

pub(super) fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub(super) fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub(super) fn parse_static_cpu_meta(cpuinfo_text: &str) -> StaticCpuMeta {
    let mut mfg = "";
    let mut soc_mod = "";
    let mut chip = "";
    let mut hw = "";
    let mut plat = "";
    let mut abi = "";
    let mut cpuhw = "";
    let mut max_khz: Option<f64> = None;
    let mut core_max_mhz_map: HashMap<usize, u32> = HashMap::new();

    for line in cpuinfo_text.lines() {
        let Some((k, v)) = line.trim().split_once('=') else {
            continue;
        };
        let val = v.trim();
        match k.trim() {
            "mfg" => mfg = val,
            "mod" => soc_mod = val,
            "chip" => chip = val,
            "hw" => hw = val,
            "plat" => plat = val,
            "abi" => abi = val,
            "cpuhw" => cpuhw = val,
            "max" => {
                if let Ok(k_val) = val.parse::<f64>() {
                    if k_val > 0.0 {
                        max_khz = Some(k_val);
                    }
                }
            }
            "coremax" => {
                for tok in val.split_whitespace() {
                    if let Some((ci, cm)) = tok.split_once(':') {
                        if let (Ok(idx), Ok(khz)) = (ci.parse::<usize>(), cm.parse::<u64>()) {
                            if khz > 0 {
                                core_max_mhz_map.insert(idx, (khz / 1000) as u32);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    let mfg_norm = match mfg.to_ascii_lowercase().as_str() {
        "" => String::new(),
        "mediatek" | "mtk" => "MediaTek".to_string(),
        "qti" | "qualcomm" => "Qualcomm".to_string(),
        "samsung" => "Samsung".to_string(),
        "hisilicon" => "HiSilicon".to_string(),
        "unisoc" | "spreadtrum" => "Unisoc".to_string(),
        "google" => "Google".to_string(),
        _ => {
            let mut chars = mfg.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        }
    };

    let raw_model = [soc_mod, chip, cpuhw, plat, hw]
        .into_iter()
        .find(|s| !s.is_empty())
        .unwrap_or("");

    let base_cpu_name = if !mfg_norm.is_empty() && !raw_model.is_empty() {
        if raw_model
            .to_ascii_lowercase()
            .contains(&mfg_norm.to_ascii_lowercase())
        {
            raw_model.to_string()
        } else {
            format!("{mfg_norm} {raw_model}")
        }
    } else if !raw_model.is_empty() {
        raw_model.to_string()
    } else if !mfg_norm.is_empty() {
        mfg_norm
    } else {
        tr("Unknown", "Desconocido").to_string()
    };
    let cpu_name = enrich_soc_marketing_name(&base_cpu_name);

    let cpu_abi = if abi.is_empty() {
        tr("Unknown", "Desconocida").to_string()
    } else {
        abi.to_string()
    };

    let default_max_mhz = max_khz.map(|k| (k / 1000.0).round() as u32).unwrap_or(0);
    let cpu_max_ghz = max_khz.map(|khz| round2(khz / 1_000_000.0));

    StaticCpuMeta {
        cpu_name,
        cpu_abi,
        cpu_max_ghz,
        default_max_mhz,
        core_max_mhz_map,
    }
}

pub(super) fn parse_cpufreq_live(
    cpufreq_text: &str,
    meta: &StaticCpuMeta,
) -> (Option<f64>, Vec<(usize, u32, u32)>) {
    let mut freq_sum = 0.0;
    let mut freq_cnt = 0usize;
    let mut core_freqs: Vec<(usize, u32, u32)> = Vec::with_capacity(16);
    for (seq_i, line) in cpufreq_text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (c_idx, khz_res) = if let Some((lhs, rhs)) = trimmed.split_once('=') {
            (
                lhs.trim().parse::<usize>().unwrap_or(seq_i),
                rhs.trim().parse::<f64>(),
            )
        } else {
            (seq_i, trimmed.parse::<f64>())
        };
        if let Ok(khz) = khz_res {
            if khz > 0.0 {
                freq_sum += khz;
                freq_cnt += 1;
                let cur_mhz = (khz / 1000.0).round() as u32;
                let max_m = meta
                    .core_max_mhz_map
                    .get(&c_idx)
                    .copied()
                    .unwrap_or(meta.default_max_mhz)
                    .max(cur_mhz);
                core_freqs.push((c_idx, cur_mhz, max_m));
            }
        }
    }
    for (&c_idx, &mx_mhz) in &meta.core_max_mhz_map {
        if !core_freqs.iter().any(|&(i, _, _)| i == c_idx) {
            core_freqs.push((c_idx, 0, mx_mhz));
        }
    }
    core_freqs.sort_by_key(|&(i, _, _)| i);

    let cpu_cur_ghz = if freq_cnt > 0 {
        Some(round2((freq_sum / freq_cnt as f64) / 1_000_000.0))
    } else {
        None
    };

    (cpu_cur_ghz, core_freqs)
}

pub(super) fn format_brand_market_model(brand: &str, model: &str, mkt: &str) -> String {
    let cap_brand = capitalize_first(brand.trim());
    let mdl = model.trim();
    let mk = mkt.trim();
    if !mk.is_empty() && !mk.eq_ignore_ascii_case(mdl) {
        let with_brand = if !cap_brand.is_empty()
            && !mk
                .to_ascii_lowercase()
                .contains(&cap_brand.to_ascii_lowercase())
        {
            format!("{cap_brand} {mk}")
        } else {
            mk.to_string()
        };
        let short_code = if !cap_brand.is_empty()
            && mdl
                .to_ascii_lowercase()
                .starts_with(&format!("{} ", cap_brand.to_ascii_lowercase()))
        {
            mdl[cap_brand.len()..].trim()
        } else {
            mdl
        };
        if !short_code.is_empty()
            && !with_brand
                .to_ascii_lowercase()
                .contains(&short_code.to_ascii_lowercase())
        {
            return format!("{with_brand} ({short_code})");
        }
        return with_brand;
    }
    if !cap_brand.is_empty()
        && !mdl
            .to_ascii_lowercase()
            .contains(&cap_brand.to_ascii_lowercase())
    {
        format!("{cap_brand} {mdl}").trim().to_string()
    } else {
        mdl.to_string()
    }
}

pub(super) fn enrich_soc_marketing_name(raw_cpu_name: &str) -> String {
    if raw_cpu_name.contains('(') {
        return raw_cpu_name.to_string();
    }
    let up = raw_cpu_name.to_ascii_uppercase();
    const SOC_TABLE: &[(&str, &str)] = &[
        ("MT6789", "MediaTek Helio G99 (MT6789)"),
        ("MT6781", "MediaTek Helio G96 (MT6781)"),
        ("MT6785", "MediaTek Helio G90T/G95 (MT6785)"),
        ("MT6769", "MediaTek Helio G85/G88 (MT6769)"),
        ("MT6768", "MediaTek Helio G80/G85 (MT6768)"),
        ("MT6765", "MediaTek Helio G35/G37 (MT6765)"),
        ("MT6762", "MediaTek Helio G25/P22 (MT6762)"),
        ("MT6833", "MediaTek Dimensity 700/6020 (MT6833)"),
        ("MT6835", "MediaTek Dimensity 6100+/6080 (MT6835)"),
        ("MT6855", "MediaTek Dimensity 930/7020 (MT6855)"),
        ("MT6877", "MediaTek Dimensity 1080/7050 (MT6877)"),
        ("MT6886", "MediaTek Dimensity 7200 (MT6886)"),
        ("MT6893", "MediaTek Dimensity 1200/8050 (MT6893)"),
        ("MT6895", "MediaTek Dimensity 8100/8200 (MT6895)"),
        ("MT6897", "MediaTek Dimensity 8300 (MT6897)"),
        ("MT6983", "MediaTek Dimensity 9000 (MT6983)"),
        ("MT6985", "MediaTek Dimensity 9200 (MT6985)"),
        ("MT6989", "MediaTek Dimensity 9300 (MT6989)"),
        ("UMS9230", "Unisoc Tiger T606/T616"),
        ("SP9863A", "Unisoc SC9863A"),
        ("UMS512", "Unisoc Tiger T610/T618"),
        ("HI6260", "HiSilicon Kirin 710"),
        ("KIRIN710", "HiSilicon Kirin 710"),
        ("HI3660", "HiSilicon Kirin 960"),
        ("KIRIN960", "HiSilicon Kirin 960"),
        ("HI3670", "HiSilicon Kirin 970"),
        ("KIRIN970", "HiSilicon Kirin 970"),
        ("HI3680", "HiSilicon Kirin 980"),
        ("KIRIN980", "HiSilicon Kirin 980"),
        ("HI3690", "HiSilicon Kirin 990"),
        ("KIRIN990", "HiSilicon Kirin 990"),
        ("KIRIN9000", "HiSilicon Kirin 9000"),
        ("KIRIN8000", "HiSilicon Kirin 8000"),
        ("SM6225", "Qualcomm Snapdragon 680 (SM6225)"),
        ("SM6375", "Qualcomm Snapdragon 695 (SM6375)"),
        ("SM6450", "Qualcomm Snapdragon 6 Gen 1 (SM6450)"),
        ("SM7325", "Qualcomm Snapdragon 778G (SM7325)"),
        ("SM7450", "Qualcomm Snapdragon 7 Gen 1 (SM7450)"),
        ("SM7550", "Qualcomm Snapdragon 7 Gen 3 (SM7550)"),
        ("SM8250", "Qualcomm Snapdragon 865/870 (SM8250)"),
        ("SM8350", "Qualcomm Snapdragon 888 (SM8350)"),
        ("SM8450", "Qualcomm Snapdragon 8 Gen 1 (SM8450)"),
        ("SM8475", "Qualcomm Snapdragon 8+ Gen 1 (SM8475)"),
        ("SM8550", "Qualcomm Snapdragon 8 Gen 2 (SM8550)"),
        ("SM8650", "Qualcomm Snapdragon 8 Gen 3 (SM8650)"),
    ];
    for &(code, friendly) in SOC_TABLE {
        if up.contains(code) {
            return friendly.to_string();
        }
    }
    raw_cpu_name.to_string()
}

pub(super) fn parse_cpu_identity(
    cpuinfo_text: &str,
    cpufreq_text: &str,
) -> (
    String,
    String,
    Option<f64>,
    Option<f64>,
    Vec<(usize, u32, u32)>,
) {
    let meta = parse_static_cpu_meta(cpuinfo_text);
    let (cpu_cur_ghz, core_freqs) = parse_cpufreq_live(cpufreq_text, &meta);
    (
        meta.cpu_name,
        meta.cpu_abi,
        cpu_cur_ghz,
        meta.cpu_max_ghz,
        core_freqs,
    )
}

pub(super) fn gcd_u32(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a.max(1)
}

pub(super) fn capitalize_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => format!("{}{}", f.to_uppercase(), c.as_str()),
        None => String::new(),
    }
}

pub(super) fn commercial_ram_gb(total_mb: i64) -> Option<i32> {
    if total_mb <= 0 {
        return None;
    }
    let gb_raw = total_mb as f64 / 1024.0;
    for tier in [1, 2, 3, 4, 6, 8, 10, 12, 16, 18, 24, 32] {
        if gb_raw <= tier as f64 + 0.15 {
            return Some(tier);
        }
    }
    Some(gb_raw.ceil() as i32)
}

pub(super) fn parse_device_specs_output(serial: &str, raw: &str) -> DeviceSpecs {
    let mut sections: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut cur_key: Option<String> = None;
    let mut buf = String::new();

    for line in raw.lines() {
        let t = line.trim();
        if t.starts_with("=== ") && t.ends_with(" ===") && t.len() > 8 {
            if let Some(prev_k) = cur_key.take() {
                sections.insert(prev_k, std::mem::take(&mut buf));
            }
            cur_key = Some(t[4..t.len() - 4].trim().to_string());
        } else if cur_key.is_some() {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    if let Some(prev_k) = cur_key {
        sections.insert(prev_k, buf);
    }

    let mut props: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    if let Some(p_txt) = sections.get("PROPS") {
        for line in p_txt.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let val = v.trim();
                if !val.is_empty() {
                    props.insert(k.trim().to_string(), val.to_string());
                }
            }
        }
    }
    let prop = |keys: &[&str]| -> String {
        keys.iter()
            .find_map(|k| props.get(*k))
            .cloned()
            .unwrap_or_default()
    };
    let non_empty_or = |s: String, fallback: &str| -> String {
        if s.trim().is_empty() {
            fallback.to_string()
        } else {
            s
        }
    };

    // 1. Identidad
    let manufacturer = non_empty_or(
        capitalize_first(&prop(&["ro.product.manufacturer"])),
        "Desconocido",
    );
    let brand = non_empty_or(
        capitalize_first(&prop(&["ro.product.brand"])),
        &manufacturer,
    );
    let model = non_empty_or(prop(&["ro.product.model"]), "Android");
    let raw_market = prop(&[
        "msc.config.marketing_name",
        "ro.config.marketing_name",
        "ro.tranos.product.name",
        "ro.transsion.market.name",
        "ro.product.System.marketname",
        "ro.product.odm.marketname",
        "ro.product.marketname",
        "ro.product.vendor.marketname",
        "ro.vendor.product.marketname",
        "ro.product.oplus.market.name",
        "ro.vivo.market.name",
        "ro.mot.product_display",
    ]);
    let market_name = format_brand_market_model(&brand, &model, &raw_market);

    let dev_code = prop(&["ro.product.device"]);
    let prod_name = prop(&["ro.product.name"]);
    let codename = match (
        dev_code.is_empty(),
        prod_name.is_empty() || prod_name == dev_code,
    ) {
        (false, true) => dev_code,
        (false, false) => format!("{dev_code} ({prod_name})"),
        (true, false) => prod_name,
        (true, true) => "--".to_string(),
    };

    let board = prop(&["ro.product.board"]);
    let plat = prop(&["ro.board.platform", "ro.hardware"]);
    let board_platform = match (board.is_empty(), plat.is_empty() || plat == board) {
        (false, true) => board,
        (false, false) => format!("{board} · {plat}"),
        (true, false) => plat.clone(),
        (true, true) => "--".to_string(),
    };

    let hw_ser = prop(&["ro.boot.serialno", "ro.serialno"]);
    let hardware_serial = if !hw_ser.is_empty() {
        hw_ser
    } else if !is_wireless_serial(serial) {
        serial.to_string()
    } else {
        "Oculto (Wi-Fi ADB)".to_string()
    };
    let transport = if is_wireless_serial(serial) {
        "Wi-Fi ADB"
    } else {
        "USB ADB"
    };
    let connection_endpoint = format!("{serial} ({transport})");

    // 2. CPU / SoC y GPU
    let cpuhw = sections
        .get("CPUHW")
        .and_then(|s| s.split_once(':').map(|(_, v)| v.trim().to_string()))
        .unwrap_or_default();
    let cpuinfo_synth = format!(
        "mfg={}\nmod={}\nchip={}\nhw={}\nplat={}\nabi={}\ncpuhw={}\n",
        prop(&["ro.soc.manufacturer"]),
        prop(&["ro.soc.model", "ro.mediatek.platform", "ro.board.chiptype"]),
        prop(&["ro.hardware.chipname"]),
        prop(&["ro.hardware"]),
        prop(&["ro.board.platform"]),
        prop(&["ro.product.cpu.abi"]),
        cpuhw
    );
    let (soc_name, primary_abi, _, _, _) = parse_cpu_identity(&cpuinfo_synth, "");

    let kernel_lines: Vec<&str> = sections
        .get("KERNEL")
        .map(|s| s.lines().map(str::trim).filter(|l| !l.is_empty()).collect())
        .unwrap_or_default();
    let kernel_ver_raw = kernel_lines.first().copied().unwrap_or("--");
    let kernel_machine = kernel_lines.get(1).copied().unwrap_or("");
    let selinux_mode = kernel_lines.get(2).copied().unwrap_or("");

    let cpu_arch = if !kernel_machine.is_empty() && kernel_machine != primary_abi {
        format!("{primary_abi} ({kernel_machine})")
    } else {
        primary_abi.clone()
    };
    let supported_abis = non_empty_or(
        prop(&["ro.product.cpu.abilist"]).replace(',', ", "),
        &primary_abi,
    );

    let nproc_val = sections
        .get("NPROC")
        .and_then(|s| s.trim().parse::<i32>().ok());

    // Clústeres de CPU
    let mut core_ranges: Vec<(i32, i64, i64)> = Vec::new();
    if let Some(cl_txt) = sections.get("CLUSTERS") {
        for line in cl_txt.lines() {
            let t = line.trim();
            let Some((cpu_lbl, rng)) = t.split_once(':') else {
                continue;
            };
            let idx = cpu_lbl
                .trim_start_matches("cpu")
                .parse::<i32>()
                .unwrap_or(999);
            if let Some((min_s, max_s)) = rng.split_once('-') {
                let min_k = min_s.trim().parse::<i64>().unwrap_or(0);
                let max_k = max_s.trim().parse::<i64>().unwrap_or(0);
                if max_k > 0 {
                    core_ranges.push((idx, min_k, max_k));
                }
            }
        }
    }
    core_ranges.sort_by_key(|c| (c.2, c.1, c.0));
    let total_cores = nproc_val.unwrap_or(core_ranges.len() as i32);
    let cores_count = if total_cores > 0 {
        if is_en() {
            format!("{total_cores} cores")
        } else {
            format!("{total_cores} núcleos")
        }
    } else {
        "--".to_string()
    };

    let cpu_clusters = if !core_ranges.is_empty() {
        let mut groups: Vec<(usize, i64, i64)> = Vec::new();
        for (_, min_k, max_k) in core_ranges {
            if let Some(last) = groups.last_mut() {
                if last.1 == min_k && last.2 == max_k {
                    last.0 += 1;
                    continue;
                }
            }
            groups.push((1, min_k, max_k));
        }
        groups
            .into_iter()
            .map(|(cnt, min_k, max_k)| {
                let max_g = max_k as f64 / 1_000_000.0;
                if min_k > 0 {
                    let min_g = min_k as f64 / 1_000_000.0;
                    format!("{cnt}× {min_g:.2}–{max_g:.2} GHz")
                } else {
                    if is_en() {
                        format!("{cnt}× max {max_g:.2} GHz")
                    } else {
                        format!("{cnt}× máx {max_g:.2} GHz")
                    }
                }
            })
            .collect::<Vec<_>>()
            .join("  +  ")
    } else {
        cores_count.clone()
    };

    let cpu_governor = sections
        .get("GOV")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| tr("Automatic (kernel)", "Automático (kernel)").to_string());

    // GPU y OpenGL ES
    let mut gpu_renderer = "Integrada SoC".to_string();
    let mut opengl_version = "--".to_string();
    if let Some(gles_txt) = sections.get("GLES") {
        if let Some(line) = gles_txt.lines().find(|l| l.contains("GLES:")) {
            let after = line
                .split_once("GLES:")
                .map(|(_, r)| r.trim())
                .unwrap_or("");
            let parts: Vec<&str> = after.split(',').map(str::trim).collect();
            if parts.len() >= 2 {
                let vendor = parts[0];
                let renderer = parts[1];
                gpu_renderer = if renderer
                    .to_ascii_lowercase()
                    .starts_with(&vendor.to_ascii_lowercase())
                {
                    renderer.to_string()
                } else {
                    format!("{vendor} {renderer}")
                };
            }
            if let Some(gl_part) = parts.get(2) {
                static GL_RE: OnceLock<Regex> = OnceLock::new();
                let gl_re = GL_RE.get_or_init(|| Regex::new(r"(?i)(OpenGL ES\s+[0-9.]+)").unwrap());
                opengl_version = gl_re
                    .captures(gl_part)
                    .map(|c| c[1].to_string())
                    .unwrap_or_else(|| (*gl_part).to_string());
            }
        }
    }

    // Features & Vulkan
    let feat_txt = sections.get("FEATURES").map(String::as_str).unwrap_or("");
    let mut vulkan_ver: Option<String> = None;
    let mut vulkan_lvl: Option<i32> = None;
    let mut feat_set: HashSet<&str> = HashSet::new();
    for line in feat_txt.lines() {
        let t = line.trim().trim_start_matches("feature:");
        if let Some((name, val)) = t.split_once('=') {
            feat_set.insert(name.trim());
            if name.trim() == "android.hardware.vulkan.version" {
                if let Ok(v) = val.trim().parse::<u32>() {
                    let major = v >> 22;
                    let minor = (v >> 12) & 0x3ff;
                    let patch = v & 0xfff;
                    vulkan_ver = Some(if patch > 0 {
                        format!("Vulkan {major}.{minor}.{patch}")
                    } else {
                        format!("Vulkan {major}.{minor}")
                    });
                }
            } else if name.trim() == "android.hardware.vulkan.level" {
                vulkan_lvl = val.trim().parse::<i32>().ok();
            }
        } else if !t.is_empty() {
            feat_set.insert(t);
        }
    }
    let vulkan_support = match (vulkan_ver, vulkan_lvl) {
        (Some(v), Some(l)) => format!("{v} (Nivel HW {l})"),
        (Some(v), None) => v,
        _ => "No reportado".to_string(),
    };

    // 3. Pantalla
    let wm_txt = sections.get("WM").map(String::as_str).unwrap_or("");
    let disp_txt = sections.get("DISPLAY").map(String::as_str).unwrap_or("");
    static WM_SIZE_RE: OnceLock<Regex> = OnceLock::new();
    static REAL_SIZE_RE: OnceLock<Regex> = OnceLock::new();
    static WM_DENS_RE: OnceLock<Regex> = OnceLock::new();
    static DISP_DPI_RE: OnceLock<Regex> = OnceLock::new();
    static FPS_RE: OnceLock<Regex> = OnceLock::new();
    static HDR_RE: OnceLock<Regex> = OnceLock::new();
    static LUM_RE: OnceLock<Regex> = OnceLock::new();

    let wm_size_re =
        WM_SIZE_RE.get_or_init(|| Regex::new(r"Physical size:\s*(\d+)x(\d+)").unwrap());
    let real_size_re =
        REAL_SIZE_RE.get_or_init(|| Regex::new(r"real\s+(\d+)\s*x\s*(\d+)").unwrap());
    let wm_dens_re = WM_DENS_RE.get_or_init(|| Regex::new(r"Physical density:\s*(\d+)").unwrap());
    let disp_dpi_re = DISP_DPI_RE.get_or_init(|| {
        Regex::new(r"density\s+(\d+)\s*\(([0-9.]+)\s*x\s*([0-9.]+)\)\s*dpi").unwrap()
    });
    let fps_re = FPS_RE.get_or_init(|| Regex::new(r"fps=([0-9.]+)").unwrap());
    let hdr_re = HDR_RE.get_or_init(|| Regex::new(r"mSupportedHdrTypes=\[([^\]]*)\]").unwrap());
    let lum_re = LUM_RE.get_or_init(|| Regex::new(r"mMaxLuminance=([0-9.]+)").unwrap());

    let dims: Option<(u32, u32)> = wm_size_re
        .captures(wm_txt)
        .or_else(|| real_size_re.captures(disp_txt))
        .and_then(|c| Some((c[1].parse().ok()?, c[2].parse().ok()?)));

    let screen_resolution = if let Some((w, h)) = dims {
        let g = gcd_u32(w, h);
        let rw = w / g;
        let rh = h / g;
        let tier = match w.min(h) {
            0..=799 => "HD+",
            800..=1199 => "FHD+",
            1200..=1599 => "1.5K / QHD+",
            _ => "UHD / 4K",
        };
        format!("{w} × {h} px ({rw}:{rh} · {tier})")
    } else {
        "--".to_string()
    };

    let dpi_caps = disp_dpi_re.captures(disp_txt);
    let logical_dpi = dpi_caps
        .as_ref()
        .and_then(|c| c[1].parse::<u32>().ok())
        .or_else(|| {
            wm_dens_re
                .captures(wm_txt)
                .and_then(|c| c[1].parse::<u32>().ok())
        })
        .or_else(|| prop(&["ro.sf.lcd_density"]).parse::<u32>().ok());

    let phys_ppi: Option<(f64, f64)> = dpi_caps.and_then(|c| {
        let x = c[2].parse::<f64>().ok()?;
        let y = c[3].parse::<f64>().ok()?;
        if x > 50.0 && y > 50.0 {
            Some((x, y))
        } else {
            None
        }
    });

    let screen_density = match (logical_dpi, phys_ppi) {
        (Some(d), Some((px, py))) => {
            if is_en() {
                format!("{d} dpi ({:.0} × {:.0} physical ppi)", px, py)
            } else {
                format!("{d} dpi ({:.0} × {:.0} ppi físicos)", px, py)
            }
        }
        (Some(d), None) => format!("{d} dpi"),
        _ => "--".to_string(),
    };

    let screen_size_inches = match (dims, phys_ppi) {
        (Some((w, h)), Some((px, py))) => {
            let wi = w as f64 / px;
            let hi = h as f64 / py;
            let diag = (wi * wi + hi * hi).sqrt();
            if (3.0..=16.0).contains(&diag) {
                format!("~{diag:.2}\" ({:.0} × {:.0} mm)", wi * 25.4, hi * 25.4)
            } else {
                "--".to_string()
            }
        }
        _ => "--".to_string(),
    };

    let mut fps_vals: Vec<i32> = fps_re
        .captures_iter(disp_txt)
        .filter_map(|c| c[1].parse::<f64>().ok().map(|f| f.round() as i32))
        .filter(|&f| (30..=240).contains(&f))
        .collect();
    static ALT_FPS_RE: OnceLock<Regex> = OnceLock::new();
    let alt_fps_re =
        ALT_FPS_RE.get_or_init(|| Regex::new(r"alternativeRefreshRates=\[([^\]]*)\]").unwrap());
    for cap in alt_fps_re.captures_iter(disp_txt) {
        for tok in cap[1].split(',') {
            if let Ok(v) = tok.trim().parse::<f64>() {
                let hz = v.round() as i32;
                if (30..=240).contains(&hz) {
                    fps_vals.push(hz);
                }
            }
        }
    }
    let cur_fps = fps_vals.first().copied();
    fps_vals.sort_unstable();
    fps_vals.dedup();
    if fps_vals.is_empty() {
        fps_vals.push(60);
    }
    let max_refresh_hz = fps_vals.last().copied();
    let supported_refresh_hz = fps_vals.clone();
    let refresh_rate = match (cur_fps, max_refresh_hz) {
        (Some(cur), Some(max_f)) if max_f > cur => {
            let list_s = fps_vals
                .iter()
                .map(|f| f.to_string())
                .collect::<Vec<_>>()
                .join(" / ");
            format!("{cur} Hz (soporta {list_s} Hz)")
        }
        (Some(cur), _) => format!("{cur} Hz"),
        _ => "60 Hz".to_string(),
    };

    let hdr_supported = hdr_re
        .captures(disp_txt)
        .map(|c| !c[1].trim().is_empty())
        .unwrap_or(false);
    let max_nits = lum_re
        .captures(disp_txt)
        .and_then(|c| c[1].parse::<f64>().ok())
        .filter(|&n| n > 50.0);
    let hdr_capabilities = match (hdr_supported, max_nits) {
        (true, Some(n)) => {
            if is_en() {
                format!("HDR compatible (max luminance ~{n:.0} nits)")
            } else {
                format!("HDR compatible (luminancia máx ~{n:.0} nits)")
            }
        }
        (true, None) => "HDR compatible".to_string(),
        (false, _) => tr("Standard range (SDR)", "Rango estándar (SDR)").to_string(),
    };

    // 4. Memoria y Almacenamiento
    let mem_txt = sections.get("MEM").map(String::as_str).unwrap_or("");
    let mem_total_kb = extract_meminfo_kb(mem_txt, "MemTotal");
    let swap_total_kb = extract_meminfo_kb(mem_txt, "SwapTotal");
    let mem_total_mb = (mem_total_kb as f64 / 1024.0).round() as i64;
    let swap_total_mb = (swap_total_kb as f64 / 1024.0).round() as i64;

    let ram_total = if mem_total_mb > 0 {
        if let Some(gb) = commercial_ram_gb(mem_total_mb) {
            format!("{mem_total_mb} MB (~{gb} GB)")
        } else {
            format!("{mem_total_mb} MB")
        }
    } else {
        "--".to_string()
    };
    let zram_swap = if swap_total_mb > 0 {
        format!(
            "{swap_total_mb} MB ({:.1} GB)",
            swap_total_mb as f64 / 1024.0
        )
    } else {
        tr("Disabled (0 MB)", "Desactivado (0 MB)").to_string()
    };
    let dalvik_heap = non_empty_or(
        prop(&["dalvik.vm.heapsize", "dalvik.vm.heapgrowthlimit"]),
        "--",
    );

    let (d_sz, d_us, d_av, d_pct) =
        parse_df_kb(sections.get("DF_DATA").map(String::as_str).unwrap_or(""));
    let storage_data = if d_sz > 0 {
        if is_en() {
            format!(
                "{} used of {} · {} free ({}%)",
                format_kb(d_us as f64),
                format_kb(d_sz as f64),
                format_kb(d_av as f64),
                d_pct
            )
        } else {
            format!(
                "{} usados de {} · {} libres ({}%)",
                format_kb(d_us as f64),
                format_kb(d_sz as f64),
                format_kb(d_av as f64),
                d_pct
            )
        }
    } else {
        "--".to_string()
    };

    let (s_sz, s_us, _, s_pct) =
        parse_df_kb(sections.get("DF_SYS").map(String::as_str).unwrap_or(""));
    let storage_system = if s_sz > 0 {
        format!(
            "{} / {} ({}%)",
            format_kb(s_us as f64),
            format_kb(s_sz as f64),
            s_pct
        )
    } else {
        "--".to_string()
    };

    let usr_apps = sections
        .get("APPS_USR")
        .and_then(|s| s.trim().parse::<i32>().ok())
        .unwrap_or(0);
    let sys_apps = sections
        .get("APPS_SYS")
        .and_then(|s| s.trim().parse::<i32>().ok())
        .unwrap_or(0);
    let installed_apps = if usr_apps > 0 || sys_apps > 0 {
        if is_en() {
            format!(
                "{usr_apps} user apps · {sys_apps} system apps ({} total)",
                usr_apps + sys_apps
            )
        } else {
            format!(
                "{usr_apps} de usuario · {sys_apps} del sistema ({} total)",
                usr_apps + sys_apps
            )
        }
    } else {
        "--".to_string()
    };

    // 5. Batería física
    let mut bat_map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    if let Some(b_txt) = sections.get("BATSYS") {
        for line in b_txt.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let val = v.trim();
                if !val.is_empty() {
                    bat_map.insert(k.trim().to_string(), val.to_string());
                }
            }
        }
    }
    let norm_mah = |raw_opt: Option<&String>| -> Option<f64> {
        let v = raw_opt?.parse::<f64>().ok()?;
        if v <= 0.0 {
            None
        } else if v > 100_000.0 {
            Some(v / 1000.0)
        } else {
            Some(v)
        }
    };
    let mut design_mah = norm_mah(
        bat_map
            .get("/sys/class/power_supply/battery/charge_full_design")
            .or_else(|| bat_map.get("/sys/class/power_supply/Battery/charge_full_design"))
            .or_else(|| bat_map.get("/sys/class/power_supply/bms/charge_full_design")),
    );
    let mut full_mah = norm_mah(
        bat_map
            .get("/sys/class/power_supply/battery/charge_full")
            .or_else(|| bat_map.get("/sys/class/power_supply/Battery/charge_full"))
            .or_else(|| bat_map.get("/sys/class/power_supply/bms/charge_full")),
    );

    if design_mah.is_none() || full_mah.is_none() {
        let bs_txt = sections.get("BATSTATS").map(String::as_str).unwrap_or("");
        static BS_CAP_RE: OnceLock<Regex> = OnceLock::new();
        static BS_LEARN_RE: OnceLock<Regex> = OnceLock::new();
        static BS_EST_RE: OnceLock<Regex> = OnceLock::new();
        let bs_cap_re =
            BS_CAP_RE.get_or_init(|| Regex::new(r"(?im)^\s*Capacity:\s*([0-9.]+)").unwrap());
        let bs_learn_re = BS_LEARN_RE
            .get_or_init(|| Regex::new(r"(?i)Last learned battery capacity:\s*([0-9.]+)").unwrap());
        let bs_est_re = BS_EST_RE
            .get_or_init(|| Regex::new(r"(?i)Estimated battery capacity:\s*([0-9.]+)").unwrap());

        if design_mah.is_none() {
            design_mah = bs_cap_re
                .captures(bs_txt)
                .and_then(|c| c[1].parse::<f64>().ok())
                .filter(|&v| v > 100.0);
        }
        if full_mah.is_none() {
            full_mah = bs_learn_re
                .captures(bs_txt)
                .or_else(|| bs_est_re.captures(bs_txt))
                .and_then(|c| c[1].parse::<f64>().ok())
                .filter(|&v| v > 100.0);
        }
    }

    let battery_real_mah = full_mah
        .or(design_mah)
        .map(|m| m.round() as i32)
        .filter(|&m| m > 0);
    let battery_design_mah_num = design_mah.map(|m| m.round() as i32).filter(|&m| m > 0);

    let battery_design_mah = design_mah
        .map(|m| format!("{:.0} mAh", m))
        .unwrap_or_else(|| "No reportado por kernel".to_string());
    let battery_current_full_mah = match (full_mah, design_mah) {
        (Some(cur), Some(des)) if des > 0.0 => {
            let pct = ((cur / des) * 100.0).clamp(1.0, 115.0);
            format!("{:.0} mAh ({pct:.1}% capacidad retenida)", cur)
        }
        (Some(cur), _) => format!("{:.0} mAh", cur),
        _ => "No reportado".to_string(),
    };
    let battery_technology = bat_map
        .get("/sys/class/power_supply/battery/technology")
        .or_else(|| bat_map.get("/sys/class/power_supply/Battery/technology"))
        .cloned()
        .unwrap_or_else(|| "Li-ion / Li-poly".to_string());
    let battery_cycles = bat_map
        .get("/sys/class/power_supply/battery/cycle_count")
        .or_else(|| bat_map.get("/sys/class/power_supply/Battery/cycle_count"))
        .or_else(|| bat_map.get("/sys/class/power_supply/bms/cycle_count"))
        .and_then(|c| c.parse::<i32>().ok())
        .filter(|&c| c >= 0)
        .map(|c| format!("{c} ciclos"))
        .unwrap_or_else(|| "No reportado".to_string());

    // 6. Sistema Operativo y Seguridad
    let rel = prop(&["ro.build.version.release"]);
    let sdk = prop(&["ro.build.version.sdk"]);
    let android_release = if !rel.is_empty() && !sdk.is_empty() {
        format!("Android {rel} (API / SDK {sdk})")
    } else if !rel.is_empty() {
        format!("Android {rel}")
    } else {
        "--".to_string()
    };

    let inc = prop(&["ro.build.version.incremental"]);
    let disp_id = prop(&["ro.build.display.id"]);
    let brand_low = brand.to_ascii_lowercase();
    let hyper_os = prop(&["ro.mi.os.version.name"]);
    let miui_ver = prop(&["ro.miui.ui.version.name"]);
    let oneui_ver = prop(&["ro.build.version.oneui"]);
    let magic_ver = prop(&[
        "msc.config.magic.version",
        "ro.magic.version",
        "ro.build.version.magic",
        "ro.honor.build.version",
    ]);
    let harmony_ver = prop(&["hw_sc.build.platform.version"]);
    let emui_ver = prop(&["ro.build.version.emui"]);
    let hios_ver = prop(&["ro.hios.version"]);
    let xos_ver = prop(&["ro.xos.version"]);
    let tranos_ver = prop(&[
        "ro.tranos.version",
        "ro.transsion.os.version",
        "ro.os_product.version",
    ]);
    let tranos_type = prop(&["ro.tranos.type"]);
    let realme_ver = prop(&["ro.build.version.realmeui"]);
    let oplus_ver = prop(&[
        "ro.build.version.oplusrom",
        "ro.oxygen.version",
        "ro.rom.version",
    ]);
    let vivo_ver = prop(&["ro.vivo.os.build.display.id", "ro.vivo.rom.version"]);
    let nothing_ver = prop(&["ro.nothing.version.id"]);
    let nubia_ver = prop(&["ro.build.nubia.rom.name", "ro.build.nubia.rom.code"]);
    let moto_ver = prop(&["ro.build.version.motorola"]);

    let custom_ui = if !hyper_os.is_empty() {
        format!("Xiaomi HyperOS {hyper_os} ({inc})")
    } else if !miui_ver.is_empty() {
        let clean = miui_ver.trim_start_matches('V');
        let miui_num = match clean {
            "140" => "14".to_string(),
            "130" => "13".to_string(),
            "125" => "12.5".to_string(),
            _ => miui_ver.clone(),
        };
        if !inc.is_empty() {
            format!("MIUI {miui_num} ({inc})")
        } else {
            format!("MIUI {miui_num}")
        }
    } else if !magic_ver.is_empty() || (brand_low.contains("honor") && !emui_ver.is_empty()) {
        let mv = if !magic_ver.is_empty() {
            magic_ver
        } else {
            emui_ver
                .trim_start_matches("MagicUI_")
                .trim_start_matches("MagicOS_")
                .to_string()
        };
        format!("Honor MagicOS {mv}")
    } else if !hios_ver.is_empty()
        || (brand_low.contains("tecno") && !tranos_ver.is_empty())
        || tranos_type.eq_ignore_ascii_case("hios")
        || disp_id.to_ascii_lowercase().contains("hios")
    {
        let hv = if !hios_ver.is_empty() {
            hios_ver
        } else if !tranos_ver.is_empty() {
            tranos_ver
        } else {
            disp_id.clone()
        };
        format!("Tecno HiOS {hv}")
    } else if !xos_ver.is_empty()
        || (brand_low.contains("infinix") && !tranos_ver.is_empty())
        || tranos_type.eq_ignore_ascii_case("xos")
        || disp_id.to_ascii_lowercase().contains("xos")
    {
        let xv = if !xos_ver.is_empty() {
            xos_ver
        } else if !tranos_ver.is_empty() {
            tranos_ver
        } else {
            disp_id.clone()
        };
        format!("Infinix XOS {xv}")
    } else if !tranos_ver.is_empty() {
        format!("Transsion OS {tranos_ver}")
    } else if !oneui_ver.is_empty() {
        if let Ok(n) = oneui_ver.parse::<u32>() {
            let maj = n / 10000;
            let min = (n % 10000) / 100;
            format!("Samsung One UI {maj}.{min} ({inc})")
        } else {
            format!("Samsung One UI {oneui_ver}")
        }
    } else if !harmony_ver.is_empty() {
        format!("Huawei HarmonyOS {harmony_ver}")
    } else if !emui_ver.is_empty() {
        format!("Huawei EMUI {emui_ver}")
    } else if !realme_ver.is_empty() {
        format!("Realme UI {realme_ver}")
    } else if !oplus_ver.is_empty() {
        if brand_low.contains("oneplus") {
            format!("OxygenOS {oplus_ver}")
        } else {
            format!("ColorOS {oplus_ver}")
        }
    } else if !vivo_ver.is_empty() {
        vivo_ver
    } else if !nothing_ver.is_empty() {
        format!("Nothing OS {nothing_ver}")
    } else if !nubia_ver.is_empty() {
        format!("Nubia / RedMagic {nubia_ver}")
    } else if brand_low.contains("motorola") && !moto_ver.is_empty() {
        format!("Motorola Hello UI / MyUX ({moto_ver})")
    } else if !inc.is_empty() {
        format!("Android ({inc})")
    } else {
        tr("Android Standard", "Android Estándar").to_string()
    };

    let security_patch = non_empty_or(prop(&["ro.build.version.security_patch"]), "--");
    let build_id = non_empty_or(prop(&["ro.build.display.id", "ro.build.id"]), "--");
    let kernel_version = kernel_ver_raw.to_string();

    let vb_state = prop(&["ro.boot.vbmeta.device_state"]);
    let ver_boot = prop(&["ro.boot.verifiedbootstate"]);
    let bootloader_state = match vb_state.to_ascii_lowercase().as_str() {
        "locked" => {
            if ver_boot.is_empty() {
                tr("Blocked (Official)", "Bloqueado (Oficial)").to_string()
            } else {
                if is_en() {
                    format!("Blocked ({ver_boot})")
                } else {
                    format!("Bloqueado ({ver_boot})")
                }
            }
        }
        "unlocked" => {
            if ver_boot.is_empty() {
                tr("Unlocked (Unlocked)", "Desbloqueado (Unlocked)").to_string()
            } else {
                if is_en() {
                    format!("Unlocked ({ver_boot})")
                } else {
                    format!("Desbloqueado ({ver_boot})")
                }
            }
        }
        _ if !ver_boot.is_empty() => capitalize_first(&ver_boot),
        _ => tr("Standard", "Estándar").to_string(),
    };

    let crypto = prop(&["ro.crypto.state"]);
    let crypto_es = match crypto.as_str() {
        "encrypted" => tr("Active encryption", "Cifrado activo"),
        "unencrypted" => tr("No encryption", "Sin cifrar"),
        "" => tr("Standard", "Estándar"),
        other => other,
    };
    let encryption_selinux = if !selinux_mode.is_empty() {
        format!("{crypto_es} · SELinux {selinux_mode}")
    } else {
        crypto_es.to_string()
    };

    let locale = non_empty_or(prop(&["persist.sys.locale", "ro.product.locale"]), "--");
    let tz = non_empty_or(prop(&["persist.sys.timezone"]), "--");
    let locale_timezone = format!("{locale} · {tz}");
    let fingerprint = non_empty_or(prop(&["ro.build.fingerprint"]), "--");

    // 7. Conectividad y Sensores
    let clean_csv = |s: String| -> String {
        let parts: Vec<&str> = s
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty() && !p.eq_ignore_ascii_case("unknown"))
            .collect();
        let mut dedup: Vec<&str> = Vec::new();
        for p in parts {
            if !dedup.contains(&p) {
                dedup.push(p);
            }
        }
        if dedup.is_empty() {
            tr("No card / No signal", "Sin tarjeta / Sin señal").to_string()
        } else {
            dedup.join(" / ")
        }
    };
    let sim_operator = clean_csv(prop(&["gsm.sim.operator.alpha", "gsm.operator.alpha"]));
    let mobile_network_type = clean_csv(prop(&["gsm.network.type"]));
    let baseband = {
        let b = clean_csv(prop(&["gsm.version.baseband"]));
        if b == "Sin tarjeta / Sin señal" {
            "--".to_string()
        } else {
            b
        }
    };

    let wlan_txt = sections.get("WLAN").map(String::as_str).unwrap_or("");
    static INET_RE: OnceLock<Regex> = OnceLock::new();
    static MAC_RE: OnceLock<Regex> = OnceLock::new();
    let inet_re = INET_RE.get_or_init(|| Regex::new(r"inet\s+([0-9.]+/\d+)").unwrap());
    let mac_re =
        MAC_RE.get_or_init(|| Regex::new(r"(?im)^([0-9a-f]{2}(?::[0-9a-f]{2}){5})$").unwrap());
    let wifi_ip = inet_re
        .captures(wlan_txt)
        .map(|c| c[1].to_string())
        .unwrap_or_else(|| tr("No Wi-Fi connection", "Sin conexión Wi-Fi").to_string());
    let wifi_mac = mac_re
        .captures(wlan_txt)
        .map(|c| c[1].to_uppercase())
        .unwrap_or_else(|| "Aleatoria / Privada".to_string());

    let hardware_features = vec![
        (
            "Lector de huella".to_string(),
            feat_set.contains("android.hardware.fingerprint"),
        ),
        ("NFC".to_string(), feat_set.contains("android.hardware.nfc")),
        (
            "Bluetooth LE".to_string(),
            feat_set.contains("android.hardware.bluetooth_le"),
        ),
        (
            "GPS Satelital".to_string(),
            feat_set.contains("android.hardware.location.gps"),
        ),
        (
            "USB OTG (Host)".to_string(),
            feat_set.contains("android.hardware.usb.host"),
        ),
        (
            tr("Mobile telephony", "Telefonía móvil").to_string(),
            feat_set.contains("android.hardware.telephony"),
        ),
        (
            tr("Cameras", "Cámaras").to_string(),
            feat_set.contains("android.hardware.camera.any"),
        ),
        (
            "Flash LED".to_string(),
            feat_set.contains("android.hardware.camera.flash"),
        ),
        (
            "Wi-Fi Direct".to_string(),
            feat_set.contains("android.hardware.wifi.direct"),
        ),
        (
            "Giroscopio".to_string(),
            feat_set.contains("android.hardware.sensor.gyroscope"),
        ),
        (
            tr("Compass (Magnetometer)", "Brújula (Magnetómetro)").to_string(),
            feat_set.contains("android.hardware.sensor.compass"),
        ),
        (
            "Infrarrojos (IR)".to_string(),
            feat_set.contains("android.hardware.consumerir"),
        ),
    ];

    DeviceSpecs {
        loaded_for_serial: serial.to_string(),
        fetched_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        market_name,
        manufacturer,
        brand,
        model,
        codename,
        board_platform,
        hardware_serial,
        connection_endpoint,
        soc_name,
        cpu_arch,
        supported_abis,
        cores_count,
        cpu_clusters,
        cpu_governor,
        gpu_renderer,
        opengl_version,
        vulkan_support,
        screen_resolution,
        screen_density,
        screen_size_inches,
        refresh_rate,
        max_refresh_hz,
        supported_refresh_hz,
        hdr_capabilities,
        ram_total,
        zram_swap,
        dalvik_heap,
        storage_data,
        storage_system,
        installed_apps,
        battery_real_mah,
        battery_design_mah_num,
        battery_design_mah,
        battery_current_full_mah,
        battery_technology,
        battery_cycles,
        android_release,
        custom_ui,
        security_patch,
        build_id,
        kernel_version,
        bootloader_state,
        encryption_selinux,
        locale_timezone,
        fingerprint,
        sim_operator,
        mobile_network_type,
        baseband,
        wifi_ip,
        wifi_mac,
        hardware_features,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shell_quote_and_normalize_remote_path() {
        assert_eq!(shell_quote("simple"), "'simple'");
        assert_eq!(shell_quote("it's ok"), "'it'\\''s ok'");
        assert_eq!(normalize_remote_path(""), "/sdcard/Download");
        assert_eq!(
            normalize_remote_path("/sdcard/DCIM/../Download/./a.jpg"),
            "/sdcard/Download/a.jpg"
        );
        assert_eq!(normalize_remote_path("\\sdcard\\Music\\"), "/sdcard/Music");
    }

    #[test]
    fn test_get_file_kind_and_formatters() {
        assert_eq!(get_file_kind("photo.HEIC"), tr("Image", "Imagen"));
        assert_eq!(get_file_kind("clip.mp4"), "Video");
        assert_eq!(get_file_kind("song.flac"), "Audio");
        assert_eq!(get_file_kind("app.apk"), "App APK");
        assert_eq!(get_file_kind("report.pdf"), tr("Document", "Documento"));
        assert_eq!(get_file_kind("bundle.zip"), tr("Compressed", "Comprimido"));
        assert_eq!(get_file_kind("README"), tr("File", "Archivo"));

        assert_eq!(format_kb(512.0), "512 KB");
        assert_eq!(format_kb(2048.0), "2.0 MB");
        assert_eq!(format_kb(2.0 * 1024.0 * 1024.0), "2.00 GB");
        assert_eq!(format_bytes(500.0), "500 B");
        assert_eq!(format_bytes(1024.0 * 1024.0), "1.0 MB");
        assert_eq!(format_rate_kbps(512.0), "512.0 KB/s");
        assert_eq!(format_rate_kbps(2048.0), "2.00 MB/s");
        assert_eq!(format_uptime(None), "--");
        assert_eq!(format_uptime(Some(90060.0)), "1d 1h 1m");
        assert_eq!(commercial_ram_gb(7680), Some(8));
        assert_eq!(commercial_ram_gb(11500), Some(12));
        assert_eq!(commercial_ram_gb(0), None);
    }

    #[test]
    fn test_parse_df_kb_single_and_wrapped() {
        let single = "Filesystem 1K-blocks Used Available Use% Mounted on\n/dev/block/dm-5 117000000 58500000 58500000 50% /data\n";
        assert_eq!(
            parse_df_kb(single),
            (117_000_000, 58_500_000, 58_500_000, 50)
        );

        let wrapped = "Filesystem 1K-blocks Used Available Use% Mounted on\n/dev/block/by-name/userdata\n  64000000 48000000 16000000 75% /data\n";
        assert_eq!(
            parse_df_kb(wrapped),
            (64_000_000, 48_000_000, 16_000_000, 75)
        );

        assert_eq!(parse_df_kb("no numbers here"), (0, 0, 0, 0));
    }

    #[test]
    fn test_parse_battery_dump() {
        let raw = "\
Current Battery Service state:
  AC powered: true
  USB powered: false
  Wireless powered: false
  Max charging current: 5000000
  Max charging voltage: 9000000
  status: 2
  health: 2
  level: 78
  voltage: 4185
  temperature: 342
";
        let b = parse_battery_dump(raw);
        assert!(b.ac_pow);
        assert!(!b.usb_pow);
        assert!(!b.wl_pow);
        assert_eq!(b.level, Some(78));
        assert_eq!(b.temp_tenths, Some(342));
        assert_eq!(b.status, Some(2));
        assert_eq!(b.health, Some(2));
        assert_eq!(b.voltage_raw, Some(4185));
        assert_eq!(b.max_chg_curr, Some(5_000_000));
        assert_eq!(b.max_chg_volt, Some(9_000_000));
    }

    #[test]
    fn test_parse_procmem_kb_and_extract() {
        let raw = "\
MemTotal:       11,842,560 kB
MemFree:         1,024,000 kB
MemAvailable:    4,200,000 kB
Buffers:           128,000 kB
Cached:          2,500,000 kB
SReclaimable:      300,000 kB
SwapTotal:       4,194,304 kB
SwapFree:        3,000,000 kB
";
        let pm = parse_procmem_kb(raw);
        assert_eq!(pm.total, 11_842_560);
        assert_eq!(pm.avail, 4_200_000);
        assert_eq!(pm.free, 1_024_000);
        assert_eq!(pm.buffers, 128_000);
        assert_eq!(pm.cached, 2_500_000);
        assert_eq!(pm.sreclaim, 300_000);
        assert_eq!(pm.swap_total, 4_194_304);
        assert_eq!(pm.swap_free, 3_000_000);
        assert_eq!(extract_meminfo_kb(raw, "memavailable"), 4_200_000);
        assert_eq!(extract_meminfo_kb(raw, "MissingKey"), 0);
    }

    #[test]
    fn test_compute_health_levels() {
        let (score_ok, label_ok, tips_ok) = compute_health(20.0, 45, Some(31.0), 40, Some(3600.0));
        assert!(score_ok >= 90);
        assert!(!label_ok.is_empty());
        assert!(!tips_ok.is_empty());

        let (score_bad, _, tips_bad) =
            compute_health(92.0, 95, Some(46.0), 95, Some(15.0 * 86400.0));
        assert!(score_bad < 50);
        assert!(tips_bad.len() >= 3);
    }

    #[test]
    fn test_cpu_meta_and_cpufreq_live() {
        let cpuinfo = "\
mfg=mediatek
mod=MT6789
abi=arm64-v8a
max=2200000
coremax=0:2000000 1:2000000 6:2200000 7:2200000
";
        let meta = parse_static_cpu_meta(cpuinfo);
        assert!(meta.cpu_name.contains("Helio G99"));
        assert_eq!(meta.cpu_abi, "arm64-v8a");
        assert_eq!(meta.cpu_max_ghz, Some(2.2));

        let freq_live = "0=1500000\n1=1800000\n6=2200000\n7=2000000\n";
        let (cur_ghz, cores) = parse_cpufreq_live(freq_live, &meta);
        assert!(cur_ghz.is_some());
        assert_eq!(cores.len(), 4);
        assert_eq!(cores[2], (6, 2200, 2200));
    }

    #[test]
    fn test_soc_and_brand_market_formatting() {
        assert_eq!(
            enrich_soc_marketing_name("MT6789"),
            "MediaTek Helio G99 (MT6789)"
        );
        assert_eq!(
            enrich_soc_marketing_name("Qualcomm SM8650"),
            "Qualcomm Snapdragon 8 Gen 3 (SM8650)"
        );
        assert_eq!(
            enrich_soc_marketing_name("Snapdragon 8 Gen 2 (SM8550)"),
            "Snapdragon 8 Gen 2 (SM8550)"
        );
        assert_eq!(
            format_brand_market_model("tecno", "TECNO KL4", "SPARK 30C"),
            "Tecno SPARK 30C (KL4)"
        );
        assert_eq!(
            format_brand_market_model("xiaomi", "2311DRK48G", "POCO X6 Pro"),
            "Xiaomi POCO X6 Pro (2311DRK48G)"
        );
    }

    #[test]
    fn test_wireless_and_package_protection() {
        assert!(is_wireless_serial("192.168.1.50:5555"));
        assert!(is_wireless_serial("adb-XYZ._adb-tls-connect._tcp"));
        assert!(!is_wireless_serial("R58M12345AB"));

        assert!(is_protected_package("com.android.systemui"));
        assert!(is_protected_package("com.transsion.hilauncher"));
        assert!(is_protected_package("com.monitortelefono.companion"));
        assert!(!is_protected_package("com.spotify.music"));

        assert!(is_stoppable_package("com.spotify.music"));
        assert!(!is_stoppable_package("com.android.systemui"));
        assert!(!is_stoppable_package("not a package"));
    }

    #[test]
    fn test_parse_device_specs_output_minimal() {
        let raw = "\
=== PROPS ===
ro.product.manufacturer=TECNO
ro.product.brand=TECNO
ro.product.model=TECNO KL4
ro.product.marketname=SPARK 30C
ro.product.device=KL4
ro.board.platform=mt6768
ro.build.version.release=14
ro.build.version.sdk=34
ro.build.version.security_patch=2025-02-05
ro.product.cpu.abi=arm64-v8a
=== MEM ===
MemTotal:        7800000 kB
SwapTotal:       4194304 kB
=== WM ===
Physical size: 720x1600
Physical density: 320
";
        let specs = parse_device_specs_output("192.168.1.20:5555", raw);
        assert_eq!(specs.loaded_for_serial, "192.168.1.20:5555");
        assert!(specs.market_name.contains("SPARK 30C"));
        assert!(specs.android_release.contains("14"));
        assert!(specs.screen_resolution.contains("720"));
        assert!(specs.screen_density.contains("320"));
    }
}
