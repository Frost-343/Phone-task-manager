mod jni_mini;

use jni_mini::{
    get_rust_string, new_jstring, JBoolean, JClass, JFloat, JInt, JLong, JNIEnv, JString,
};
use std::fs;

fn read_trimmed(path: &str) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn read_i64_file(path: &str) -> Option<i64> {
    read_trimmed(path)?.parse::<i64>().ok()
}

/// Returns version & architecture badge for Beta 0.2.9.
#[no_mangle]
pub extern "C" fn Java_com_monitortelefono_companion_NativeCore_getNativeEngineInfo(
    env: JNIEnv,
    _class: JClass,
) -> JString {
    let info = format!(
        "BETA {} · Rust {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::ARCH
    );
    new_jstring(env, &info)
}

/// Evaluates battery/device temperature in Celsius:
/// 0 = Normal (< 38.0 C), 1 = Warm (38.0 - 41.9 C), 2 = High (>= 42.0 C).
#[no_mangle]
pub extern "C" fn Java_com_monitortelefono_companion_NativeCore_evaluateThermalState(
    _env: JNIEnv,
    _class: JClass,
    temp_c: JFloat,
) -> JInt {
    if temp_c >= 42.0 {
        2
    } else if temp_c >= 38.0 {
        1
    } else {
        0
    }
}

/// Formats a concise PC link summary string in Rust from JNI parameters.
#[no_mangle]
pub extern "C" fn Java_com_monitortelefono_companion_NativeCore_formatPcStatusSummary(
    env: JNIEnv,
    _class: JClass,
    connected: JBoolean,
    pc_name: JString,
    transport: JString,
    age_secs: JLong,
) -> JString {
    let pc = get_rust_string(env, pc_name);
    let via = get_rust_string(env, transport);
    let pc_label = if pc.is_empty() { "PC" } else { pc.as_str() };
    let via_label = if via.is_empty() { "ADB" } else { via.as_str() };

    let summary = if connected != 0 {
        format!("Enlace activo con {pc_label} vía {via_label} (latido hace {age_secs}s)")
    } else if !pc.is_empty() && age_secs >= 0 {
        format!("Última sesión: {pc_label} vía {via_label} (hace {age_secs}s)")
    } else {
        "Esperando señal de MonitorTelefono en la PC".to_string()
    };

    new_jstring(env, &summary)
}

/// Reads live CPU per-core frequencies, clusters, and governor directly from sysfs.
/// Format: avg_ghz|max_ghz|cores|governor|clusters|per_core_lines
#[no_mangle]
pub extern "C" fn Java_com_monitortelefono_companion_NativeCore_readCpuSnapshot(
    env: JNIEnv,
    _class: JClass,
) -> JString {
    let mut cur_khz_list: Vec<(usize, i64)> = Vec::new();
    let mut ranges: Vec<(usize, i64, i64)> = Vec::new();
    let mut core_count = 0usize;

    for idx in 0..16usize {
        let base = format!("/sys/devices/system/cpu/cpu{idx}");
        if fs::metadata(&base).is_err() {
            continue;
        }
        core_count += 1;
        let cur = read_i64_file(&format!("{base}/cpufreq/scaling_cur_freq"))
            .or_else(|| read_i64_file(&format!("{base}/cpufreq/cpuinfo_cur_freq")))
            .unwrap_or(0);
        let min_f = read_i64_file(&format!("{base}/cpufreq/cpuinfo_min_freq")).unwrap_or(0);
        let max_f = read_i64_file(&format!("{base}/cpufreq/cpuinfo_max_freq")).unwrap_or(0);
        if cur > 0 {
            cur_khz_list.push((idx, cur));
        }
        if max_f > 0 {
            ranges.push((idx, min_f, max_f));
        }
    }

    let avg_ghz = if !cur_khz_list.is_empty() {
        let sum: i64 = cur_khz_list.iter().map(|(_, k)| *k).sum();
        let g = (sum as f64 / cur_khz_list.len() as f64) / 1_000_000.0;
        format!("{g:.2} GHz")
    } else {
        "-- GHz".to_string()
    };

    let max_khz = ranges.iter().map(|(_, _, mx)| *mx).max().unwrap_or(0);
    let max_ghz = if max_khz > 0 {
        format!("{:.2} GHz", max_khz as f64 / 1_000_000.0)
    } else {
        "-- GHz".to_string()
    };

    let governor = read_trimmed("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
        .unwrap_or_else(|| "schedutil".to_string());

    let mut sorted_ranges = ranges.clone();
    sorted_ranges.sort_by_key(|r| (r.2, r.1, r.0));
    let clusters = if !sorted_ranges.is_empty() {
        let mut groups: Vec<(usize, i64, i64)> = Vec::new();
        for (_, mn, mx) in sorted_ranges {
            if let Some(last) = groups.last_mut() {
                if last.1 == mn && last.2 == mx {
                    last.0 += 1;
                    continue;
                }
            }
            groups.push((1, mn, mx));
        }
        groups
            .into_iter()
            .map(|(cnt, mn, mx)| {
                let mx_g = mx as f64 / 1_000_000.0;
                if mn > 0 {
                    format!("{cnt}× {:.2}–{mx_g:.2} GHz", mn as f64 / 1_000_000.0)
                } else {
                    format!("{cnt}× máx {mx_g:.2} GHz")
                }
            })
            .collect::<Vec<_>>()
            .join(" + ")
    } else if core_count > 0 {
        format!("{core_count} núcleos activos")
    } else {
        "--".to_string()
    };

    let per_core = if !cur_khz_list.is_empty() {
        let mut parts: Vec<String> = Vec::with_capacity(cur_khz_list.len());
        for (idx, khz) in &cur_khz_list {
            parts.push(format!("C{idx}: {:.2} GHz", *khz as f64 / 1_000_000.0));
        }
        let mut lines: Vec<String> = Vec::new();
        for chunk in parts.chunks(4) {
            lines.push(chunk.join("  ·  "));
        }
        lines.join("\n")
    } else {
        "Frecuencias por núcleo protegidas por Android".to_string()
    };

    let out = format!("{avg_ghz}|{max_ghz}|{core_count}|{governor}|{clusters}|{per_core}");
    new_jstring(env, &out)
}

/// Computes live charging power (Watts, mA), current stored mAh, and real battery capacity in mAh.
/// Format: watts_str|ma_str|stored_mah_str|real_cap_str
#[no_mangle]
pub extern "C" fn Java_com_monitortelefono_companion_NativeCore_computeBatteryPowerSummary(
    env: JNIEnv,
    _class: JClass,
    current_raw: JLong,
    voltage_mv: JInt,
    charging: JBoolean,
    counter_uah: JLong,
    level_pct: JInt,
    fallback_design_mah: JInt,
) -> JString {
    let volts = if voltage_mv > 100_000 {
        voltage_mv as f64 / 1_000_000.0
    } else if voltage_mv > 100 {
        voltage_mv as f64 / 1000.0
    } else {
        4.0
    };

    let norm_amps = |raw: i64| -> f64 {
        let a = raw.abs() as f64;
        if a > 20_000.0 {
            a / 1_000_000.0
        } else if a > 20.0 {
            a / 1_000.0
        } else {
            a
        }
    };

    // Prefer sysfs USB input power if readable, else BatteryManager current * voltage
    let sys_usb_v = read_i64_file("/sys/class/power_supply/usb/voltage_now").map(|v| {
        let a = v.abs() as f64;
        if a > 100_000.0 {
            a / 1_000_000.0
        } else {
            a / 1000.0
        }
    });
    let sys_usb_i = read_i64_file("/sys/class/power_supply/usb/input_current_now")
        .or_else(|| read_i64_file("/sys/class/power_supply/usb/current_now"))
        .filter(|&v| v != 0)
        .map(norm_amps);

    let amps = if current_raw != 0 && current_raw != i64::MIN && current_raw != i32::MIN as i64 {
        norm_amps(current_raw)
    } else {
        read_i64_file("/sys/class/power_supply/battery/current_now")
            .filter(|&v| v != 0)
            .map(norm_amps)
            .unwrap_or(0.0)
    };

    let ma_val = (amps * 1000.0).round() as i64;
    let watts = if charging != 0 {
        if let (Some(uv), Some(ui)) = (sys_usb_v, sys_usb_i) {
            let w = uv * ui;
            if w > 0.1 {
                w
            } else {
                volts * amps
            }
        } else {
            volts * amps
        }
    } else {
        0.0
    };

    let watts_str = if charging != 0 && watts > 0.05 {
        format!("⚡ {watts:.1} W")
    } else if charging != 0 {
        "⚡ Cargando".to_string()
    } else {
        "0.0 W".to_string()
    };

    let ma_str = if ma_val > 0 {
        format!("{ma_val} mA")
    } else {
        "-- mA".to_string()
    };

    // Stored charge in mAh
    let stored_mah: Option<i64> = if counter_uah > 0 {
        let m = if counter_uah > 100_000 {
            (counter_uah as f64 / 1000.0).round() as i64
        } else {
            counter_uah
        };
        if m > 0 {
            Some(m)
        } else {
            None
        }
    } else {
        None
    };

    // Real full capacity in mAh: sysfs charge_full -> counter / (pct/100) -> fallback design mAh
    let sys_full_mah = read_i64_file("/sys/class/power_supply/battery/charge_full")
        .or_else(|| read_i64_file("/sys/class/power_supply/bms/charge_full"))
        .filter(|&v| v > 0)
        .map(|v| {
            if v > 100_000 {
                (v as f64 / 1000.0).round() as i64
            } else {
                v
            }
        });

    let sys_design_mah = read_i64_file("/sys/class/power_supply/battery/charge_full_design")
        .or_else(|| read_i64_file("/sys/class/power_supply/bms/charge_full_design"))
        .filter(|&v| v > 0)
        .map(|v| {
            if v > 100_000 {
                (v as f64 / 1000.0).round() as i64
            } else {
                v
            }
        })
        .or_else(|| {
            if fallback_design_mah > 500 {
                Some(fallback_design_mah as i64)
            } else {
                None
            }
        });

    let real_mah = sys_full_mah
        .or_else(|| {
            if let Some(st) = stored_mah {
                if level_pct >= 20 {
                    let est = ((st as f64) * 100.0 / (level_pct as f64)).round() as i64;
                    if (1000..=15000).contains(&est) {
                        return Some(est);
                    }
                }
            }
            None
        })
        .or(sys_design_mah);

    let stored_str = match (stored_mah, real_mah, level_pct) {
        (Some(st), _, _) => format!("~{st} mAh"),
        (None, Some(rc), lvl) if lvl > 0 => {
            let est = ((rc as f64) * (lvl as f64) / 100.0).round() as i64;
            format!("~{est} mAh")
        }
        _ => "-- mAh".to_string(),
    };

    let real_cap_str = match (real_mah, sys_design_mah) {
        (Some(rc), Some(des)) if des > 0 && (rc - des).abs() >= 40 => {
            let pct = ((rc as f64 / des as f64) * 100.0).clamp(10.0, 115.0);
            format!("{rc} mAh (de {des} mAh · {pct:.0}%)")
        }
        (Some(rc), _) => format!("{rc} mAh"),
        _ => "-- mAh".to_string(),
    };

    let out = format!("{watts_str}|{ma_str}|{stored_str}|{real_cap_str}");
    new_jstring(env, &out)
}

/// Reads Linux kernel version and system uptime directly from /proc.
#[no_mangle]
pub extern "C" fn Java_com_monitortelefono_companion_NativeCore_readKernelAndUptime(
    env: JNIEnv,
    _class: JClass,
) -> JString {
    let kernel = read_trimmed("/proc/version")
        .and_then(|v| v.split_whitespace().nth(2).map(str::to_string))
        .unwrap_or_else(|| "Linux Android".to_string());

    let uptime = read_trimmed("/proc/uptime")
        .and_then(|u| u.split_whitespace().next()?.parse::<f64>().ok())
        .map(|secs| {
            let mins = (secs / 60.0) as i64;
            let days = mins / 1440;
            let hours = (mins % 1440) / 60;
            let rem_m = mins % 60;
            if days > 0 {
                format!("{days}d {hours}h {rem_m}m")
            } else if hours > 0 {
                format!("{hours}h {rem_m}m")
            } else {
                format!("{rem_m} min")
            }
        })
        .unwrap_or_else(|| "--".to_string());

    new_jstring(env, &format!("{kernel}|{uptime}"))
}
