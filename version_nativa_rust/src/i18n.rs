use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppLang {
    En,
    Es,
}

impl AppLang {
    pub fn to_code(self) -> u8 {
        match self {
            AppLang::En => 0,
            AppLang::Es => 1,
        }
    }

    pub fn from_code(code: u8) -> Self {
        match code {
            1 => AppLang::Es,
            _ => AppLang::En,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            AppLang::En => "🌐 EN",
            AppLang::Es => "🌐 ES",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            AppLang::En => AppLang::Es,
            AppLang::Es => AppLang::En,
        }
    }
}

/// Idioma activo global (0 = English por defecto, 1 = Español).
static ACTIVE_LANG: AtomicU8 = AtomicU8::new(0);

#[inline]
pub fn current_lang() -> AppLang {
    AppLang::from_code(ACTIVE_LANG.load(Ordering::Relaxed))
}

#[inline]
pub fn is_en() -> bool {
    current_lang() == AppLang::En
}

pub fn set_current_lang(lang: AppLang) {
    ACTIVE_LANG.store(lang.to_code(), Ordering::Relaxed);
}

#[inline]
pub fn tr<'a>(en: &'a str, es: &'a str) -> &'a str {
    match current_lang() {
        AppLang::En => en,
        AppLang::Es => es,
    }
}

fn lang_pref_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("MonitorTelefonoRust")
        .join("lang_pref.txt")
}

fn lang_picker_skip_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("MonitorTelefonoRust")
        .join("lang_picker_skip.txt")
}

pub fn load_saved_lang() -> Option<AppLang> {
    let raw = std::fs::read_to_string(lang_pref_path()).ok()?;
    match raw.trim().to_ascii_lowercase().as_str() {
        "es" | "spanish" | "español" => Some(AppLang::Es),
        "en" | "english" => Some(AppLang::En),
        _ => None,
    }
}

pub fn save_lang_pref(lang: AppLang) {
    let p = lang_pref_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let val = match lang {
        AppLang::En => "en",
        AppLang::Es => "es",
    };
    let _ = std::fs::write(p, val);
}

pub fn load_saved_skip_lang_picker() -> bool {
    std::fs::read_to_string(lang_picker_skip_path())
        .ok()
        .map(|s| matches!(s.trim(), "1" | "true" | "on"))
        .unwrap_or(false)
}

pub fn save_skip_lang_picker(skip: bool) {
    let p = lang_picker_skip_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(p, if skip { "1" } else { "0" });
}
