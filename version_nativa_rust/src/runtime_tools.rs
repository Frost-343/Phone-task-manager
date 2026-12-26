use std::fs::{self, File};
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};

static EMBEDDED_RUNTIME_TOOLS: &[u8] =
    include_bytes!("../../version_nativa_csharp/runtime_tools.zip");

pub const BUNDLED_SCRCPY_VERSION: &str = "5.2";
const RUNTIME_CACHE_DIR: &str = "runtime_v3";
const RUNTIME_STAMP_FILE: &str = "runtime_stamp.txt";
const BUNDLED_RUNTIME_STAMP: &str = "scrcpy-5.2-adb-37.0.4";

pub fn ensure_tools() -> (PathBuf, Option<PathBuf>) {
    // 1. Si existen junto al ejecutable o en el workspace, usarlos directamente
    let local_adb = find_local_tool(&["adb/adb.exe", "adb.exe"]);
    let local_scrcpy = find_local_tool(&["scrcpy/scrcpy.exe", "scrcpy.exe"]);
    if let (Some(adb), Some(scrcpy)) = (&local_adb, &local_scrcpy) {
        return (adb.clone(), Some(scrcpy.clone()));
    }

    // 2. Extraer runtime_tools.zip embebido en %LOCALAPPDATA%\MonitorTelefonoRust\runtime_v3
    let cache_root = local_app_data_dir()
        .join("MonitorTelefonoRust")
        .join(RUNTIME_CACHE_DIR);
    let cached_adb = cache_root.join("adb").join("adb.exe");
    let cached_scrcpy = cache_root.join("scrcpy").join("scrcpy.exe");
    let cached_server = cache_root.join("scrcpy").join("scrcpy-server");
    let stamp_path = cache_root.join(RUNTIME_STAMP_FILE);
    let stamp_ok = fs::read_to_string(&stamp_path)
        .map(|s| s.trim() == BUNDLED_RUNTIME_STAMP)
        .unwrap_or(false);

    if !cached_adb.is_file() || !cached_scrcpy.is_file() || !cached_server.is_file() || !stamp_ok {
        if extract_embedded_zip(&cache_root).is_ok() {
            let _ = fs::write(&stamp_path, BUNDLED_RUNTIME_STAMP);
        }
    }

    let adb = if let Some(a) = local_adb {
        a
    } else if cached_adb.is_file() {
        cached_adb
    } else {
        find_system_adb().unwrap_or_else(|| PathBuf::from("adb.exe"))
    };

    let scrcpy = if let Some(s) = local_scrcpy {
        Some(s)
    } else if cached_scrcpy.is_file() {
        Some(cached_scrcpy)
    } else {
        None
    };

    (adb, scrcpy)
}

fn extract_embedded_zip(dest_dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dest_dir)?;
    let reader = Cursor::new(EMBEDDED_RUNTIME_TOOLS);
    let mut archive = zip::ZipArchive::new(reader)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
        let Some(rel_path) = entry.enclosed_name() else {
            continue;
        };
        let out_path = dest_dir.join(rel_path);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out_file = File::create(&out_path)?;
            io::copy(&mut entry, &mut out_file)?;
        }
    }
    Ok(())
}

fn local_app_data_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
}

fn find_local_tool(candidates: &[&str]) -> Option<PathBuf> {
    let mut bases = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        let mut cur = exe.parent().map(Path::to_path_buf);
        for _ in 0..4 {
            if let Some(p) = cur {
                bases.push(p.clone());
                cur = p.parent().map(Path::to_path_buf);
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        bases.push(cwd);
    }
    for base in bases {
        for rel in candidates {
            let cand = base.join(rel);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

fn find_system_adb() -> Option<PathBuf> {
    let local = local_app_data_dir();
    let candidates = [
        local
            .join("Android")
            .join("Sdk")
            .join("platform-tools")
            .join("adb.exe"),
        PathBuf::from(r"C:\platform-tools\adb.exe"),
        PathBuf::from(r"C:\adb\adb.exe"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn test_embedded_runtime_tools_zip_integrity() {
        let reader = Cursor::new(EMBEDDED_RUNTIME_TOOLS);
        let mut archive = zip::ZipArchive::new(reader).expect("runtime_tools.zip should open");
        let mut names = std::collections::HashSet::new();
        for i in 0..archive.len() {
            let entry = archive.by_index(i).expect("zip entry readable");
            assert!(
                entry.enclosed_name().is_some(),
                "unsafe zip entry path: {}",
                entry.name()
            );
            names.insert(entry.name().replace('\\', "/"));
        }
        for required in [
            "adb/adb.exe",
            "adb/AdbWinApi.dll",
            "adb/AdbWinUsbApi.dll",
            "scrcpy/scrcpy.exe",
            "scrcpy/scrcpy-server",
            "scrcpy/SDL3.dll",
        ] {
            assert!(
                names.contains(required),
                "missing required runtime entry: {required}"
            );
        }

        let mut scrcpy_exe = Vec::new();
        archive
            .by_name("scrcpy/scrcpy.exe")
            .expect("scrcpy/scrcpy.exe readable")
            .read_to_end(&mut scrcpy_exe)
            .expect("read scrcpy.exe");
        let marker = format!("scrcpy {BUNDLED_SCRCPY_VERSION}");
        assert!(
            scrcpy_exe
                .windows(marker.len())
                .any(|w| w == marker.as_bytes()),
            "scrcpy.exe should contain marker '{marker}'"
        );
    }
}
