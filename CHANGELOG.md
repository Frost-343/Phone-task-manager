# Changelog — Phone Task Manager

<p>
  <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/Language-English-2563EB?style=flat-square" alt="English" /></a>
  <a href="CHANGELOG.es.md"><img src="https://img.shields.io/badge/Idioma-Espa%C3%B1ol-64748B?style=flat-square" alt="Español" /></a>
</p>

Complete history of versions, improvements, redesigns, and fixes throughout the development of **Phone Task Manager** (Windows desktop app in Rust + Android companion app in Java/Rust JNI).

---

## Desktop App — Windows (`version_nativa_rust`)

### [0.7.1-beta] — Scrcpy v5.2 Upgrade, GPU Efficiency, and New Modes
- **Bundled runtime upgraded to `scrcpy v5.2` + `adb 37.0.4`** (`version_nativa_csharp/runtime_tools.zip`, `src/runtime_tools.rs`, `version_nativa_csharp/RuntimeTools.cs`):
  - Verified official `scrcpy-win64-v5.2.zip` SHA-256, bumped cache folder to `runtime_v3` with `runtime_stamp.txt` version validation, and added an embedded zip integrity unit test.
- **Efficiency & GPU hardware decoding** (`src/models.rs`, `src/adb_actions.rs`, `src/adb.rs`, `version_nativa_csharp/AdbEngine.cs`):
  - Enabled `--hwdec=auto` (with `D3D11VA` / `CPU` selectors), `--keep-active` (USB & Wi-Fi without mutating Android global settings), adaptive `Auto` preset (USB `1920px`/10M/60 FPS vs Wi-Fi `1280px`/4M/60 FPS + `--no-mouse-hover` + `96K`/`60ms` audio buffer), `Ultra120` (120 FPS / 16M), `Eco` (30 FPS / 2M / `64K` audio), theme-matched `--background-color`, and auto-pausing live `screencap` preview on launch.
  - Added typed persistent preferences (`scrcpy_config_v1.txt`), background session tracking with `stderr` error summaries/alerts, stop-all button, and `Drop` cleanup for `AudioOnly` processes.
- **New scrcpy v4.x–v5.2 features in Studio UI** (`src/ui_modern_tools.rs`, `src/ui_actions.rs`, `src/ui_widgets.rs`, `src/guide_data.rs`):
  - **Flex Virtual Desktop** (`--new-display`, `--flex-display`, `--vd-name=PhoneTaskManager`, opt-in v5.2 `--vd-desktop-mode`, `--no-vd-destroy-content`, `--display-ime-policy=local`, `--start-app`) plus 1-click PC window launch (`🖥`) from the **Apps** tab.
  - **Camera mode** (rear/front, torch, and zoom), **Audio-Only** bridge & v5.0 all-usage **`--audio-dup`** (PC+Phone), video codec selector (`H.264`/`H.265`/`AV1`/`VP9`), **UHID keyboard & gamepad**, and rotation-safe **MP4/OPUS** recording to local `Videos\MonitorTelefono`.
  - Updated EN/ES interactive guide and READMEs; **0 warnings** on `cargo check --tests` and **24/24 unit tests** passing.

### [0.7.0-beta] — Internationalization, documentation, and publishing patches
- **Full bilingual internationalization (`English / Español`)** (`src/i18n.rs`, `src/app.rs`, `src/ui_modern.rs`, `src/ui_modern_tools.rs`, `src/ui_transfer.rs`, `src/ui_features.rs`, `src/ui_actions.rs`, `src/ui_widgets.rs`):
  - Complete English (default) and Spanish support across all desktop sections, tools, Wi-Fi transfer hub, and modal dialogs.
  - Language selection modal on startup with persistent preference saving.
  - Quick `🌐 EN / ES` toggle button in the top bar to switch languages instantly without restarting.
- **Redesigned interactive guide** (`src/guide_data.rs`, `src/ui_features.rs`, `src/app.rs`):
  - Simplified bilingual wording (EN/ES) with a new `🚀 Quick Start / Inicio Rápido` tab.
  - Automatic launch on startup with a persistent *"Do not show this guide automatically on startup"* checkbox (`%LOCALAPPDATA%\MonitorTelefonoRust\guide_startup_pref.txt`).
- **Documentation, license, and GitHub repository**:
  - Published under the **Apache 2.0** license (`LICENSE`) with third-party notices for **ADB** and **scrcpy** (`NOTICE`).
  - Bilingual `README.md` (English default) and `README.es.md` (Spanish) with language switcher, badges, feature/connection-mode tables, architecture diagrams (`docs/architecture.en.svg` and `docs/architecture.svg`), Markdown guides (`docs/CONNECT_PHONE_GUIDE.md` and `docs/GUIA_CONECTAR_TELEFONO.md`), and Antigravity tool disclaimer.
  - Added `CONTRIBUTING.md`, `SECURITY.md`, `NOTICE`, GitHub templates (`.github/ISSUE_TEMPLATE/`, `PULL_REQUEST_TEMPLATE.md`), and CI workflow (`.github/workflows/ci.yml`).
  - Code audit: no personal paths, secrets, or stray debug logs; formatted with `cargo fmt`, **0 warnings** on `cargo check --tests`, and **15/15 unit tests** passing.
  - Configured `.gitignore`, `.editorconfig`, and separated compiled binaries into `releases/` (for GitHub Releases).

### [0.7.0-beta] — Developer-Options-Free Connection, Direct Wi-Fi Transfer, and Studio UI
- **Simple connection without Developer Options + Direct Wi-Fi Transfer (`PC ↔ Phone`)** (`src/companion_lan.rs`, `src/ui_transfer.rs`):
  - 1-click UDP radar (`:45678`) to discover devices on the local network without enabling USB debugging.
  - Embedded HTTP server on PC (`:8766`) to receive files in `Downloads\MonitorTelefono` with live progress bar and `MB/s` speed.
  - Scannable QR generation for the standard phone camera (`monitorcompanero://pair`) and direct link to the web view.
  - Browse and download files/APKs from the phone without ADB, universal Drag & Drop in direct Wi-Fi mode, and transparent fallback for telemetry, clipboard, and URLs when ADB is inactive.
- **Full redesign of the `⇄ Transfer (Wi-Fi)` tab and Preview Inspector** (`src/ui_transfer.rs`):
  - Compact top bar for connection/radar/counters and interactive Drag & Drop zone.
  - Segmented selector with 4 sub-views: `🕒 Transferred`, `📂 Received`, `📁 Phone` (full device explorer with temp cache), and `📱 Mobile` (direct preview without ADB).
  - Direction and file-type filters, plus fixed heights without overlapping or clipping.
  - **Asynchronous side Preview Inspector** (`PNG/JPG/WebP/GIF/BMP/ICO` images with zoom, text/code/logs/JSON/XML, `APK/XAPK/APKS/ZIP` archive contents, and binary info card) + **expanded Lightbox modal** (`⛶ Expand` / `Esc`).
- **Studio UI redesign and visual unification** (`src/ui_modern.rs`, `src/ui_modern_tools.rs`, `src/ui_widgets.rs`, `src/ui_actions.rs`):
  - New modern shell with side navigation rail, HUD header, and 3 visual themes: `✨ Studio Dark` (default), `🌌 Studio Aurora`, and `☀ Studio Light`.
  - Removed legacy Classic UI (`ui_classic_*.rs`, `AppTheme::Classic`, `PAL_CLASSIC`), migrating folder analysis, CPU core grid, and storage inspector to Studio UI.
- **Modular refactoring, unit tests, and diagnostics**:
  - Split `adb.rs` and `app.rs` into focused modules: `adb_parsers.rs`, `adb_actions.rs`, `ui_actions.rs`, and `ui_widgets.rs`.
  - Added **15 unit tests** for ADB and `logcat` parsers (`adb_parsers.rs` and `adb_features.rs`), including fixing the `" libc"` bug in `parse_logcat_time_line`.
  - Added visible **Error & Diagnostic Log** modal (`⚠ Log` / `⚠ Errors (N)`) capturing ADB failures/timeouts (`record_error`), with filtering, clipboard copy, and clear actions.
- **Quality-of-life improvements and layout fixes**:
  - Global keyboard shortcuts (`Ctrl+1..4` to switch tabs and `F5` to refresh) and `Enter` key support in IP/path/folder fields.
  - Removed all `right_to_left` overlaps and long text overflows (`.wrap()` / `.truncate()` with full tooltips) across tabs and headers.
  - Fixed `1s · 2.5s · 3s` order in the refresh rate selector and eliminated `Stroke::new` `f32` warnings.

### [0.6.0-beta] — Advanced Features, Split APKs, Unicode Clipboard, and Multi-Brand Support
- **Advanced telemetry and diagnostic tools** (`src/adb_features.rs`, `src/ui_features.rs`):
  - Live **GPU and FPS/VSYNC** telemetry integrated into charts and history.
  - **Android 11+ wireless pairing** without cables (`adb pair` + mDNS discovery).
  - **Quick QR Code connection** (`📷 Connect QR`) with vector `WIFI:T:ADB;S:...;P:...;;` generation and automatic pairing/connection without typing an IP or PIN.
  - **Smart alerts** for temperature and charging status.
  - **Apps/APK Manager** with PC backup and **`Logcat` / Crash Detector**.
- **Comprehensive Split APK support** (`src/adb_features.rs`):
  - Direct Drag & Drop or picker installation for `.apk`, `.xapk`, `.apks`, `.apkm`, and `base.apk + split_*.apk` batches using `adb install-multiple -r -d -g` with automatic `.obb` copying and safe fallback.
  - Full backup of multi-split apps into a single lossless `.apks` file.
  - Persistent checkbox to enable/disable **Smart APK installation** with auto-permissions.
- **Bidirectional Unicode Clipboard and Quick URL Sender** (`src/clipboard_bridge.rs`, `src/assets/mt_clip.jar`):
  - 1-click `PC ➔ Phone`, `Paste on Phone` (`KEYCODE_PASTE`), and `Phone ➔ PC` transfer with full UTF-8, accents, emoji, and multiline support without requiring an installed APK (Win32 `CF_UNICODETEXT` reader bounded by `GlobalSize` + embedded 2.9 KB DEX helper via `app_process` / `IClipboard`).
  - Normalizer and direct launcher for web links and deep-links on the phone (`am start -a android.intent.action.VIEW`).
- **Universal multi-brand compatibility**:
  - Expanded charging/battery, GPU, network, refresh-rate (Hz), commercial-model sensors, and protected critical-package lists for **Tecno (HiOS), Infinix (XOS), Honor (MagicOS), Huawei (HarmonyOS), Samsung, Xiaomi, Realme UI, OPPO/OnePlus, Vivo, Motorola, Nothing, Nubia/ASUS**, and MediaTek, Unisoc, and Kirin SoCs.
- **Window polish and UX**:
  - Unified frameless title bar (`with_decorations(false)`) with vector `—` / `□` / `✕` buttons, native dragging, double-click maximize, and 8-direction resizing.
  - Initial version of the **Step-by-step Interactive Guide & Feature Manual** (`src/guide_data.rs`) and updated connection docs.
  - Cleaned up the **Performance** sidebar to 8 subsystem cards with uniform `48 px` height.

### [0.5.x-beta] — Migration to Native Rust and ADB Engine Optimization
- **Native Rust rewrite (`eframe`/`egui`)** replacing the previous C#/WPF version (`version_nativa_csharp/`), achieving lower memory usage, instant startup, and a single self-contained executable with automatic `runtime_tools.zip` extraction.
- **ADB engine optimization**:
  - Single-pass parsing without heavy regexes, Android shell builtins, adaptive cadence for `STORAGE`/`TOP`, and `VecDeque` buffers for history and sparklines.
- **Performance tab rework**: complete reorganization of real-time metrics and per-subsystem charts.
- **Local screenshot storage**: screenshots are saved locally to `Pictures\MonitorTelefono`, avoiding OneDrive-synced folders.

### [Legacy] — Initial C# / WPF Version (`version_nativa_csharp`)
- First working implementation of ADB monitoring, basic process manager, file explorer, quick tools, and bundled utilities (`runtime_tools.zip` + `app.ico`).

---

## Companion App — Android (`android-companion`)

### [0.6.0-beta] — Studio UI Redesign, Bento Cards, and Native Charts
- **Studio UI Beta 0.6.0 visual overhaul** (`res/layout/activity_main.xml`, `res/drawable/bg_*.xml`, `res/drawable/progress_purple.xml`, `ThemeManager.java`):
  - Redesigned mobile interface aligned with the desktop Studio UI, featuring Bento telemetry cards, OLED-friendly styling, and updated pill/gradient accents.
  - Updated header branding (`Phone Task Manager` + `Beta 0.6` badge) and renamed bottom navigation tabs to **📊 Performance**, **⇄ Transfer**, **📱 Device**, and **⚙ Suite**.
- **New native custom views** (`HealthScoreRingView.java`, `BentoAreaChartView.java`):
  - Added `HealthScoreRingView` compact circular Health Score ring matching the PC Studio device score badge.
  - Added `BentoAreaChartView` lightweight area chart with smooth gradient fill, subtle gridlines, anti-aliased stroke, and glowing endpoint dot for live RAM, temperature/charge history, and Wi-Fi speed/ping telemetry.
- **Data, history & manifest updates** (`MainActivity.java`, `TelemetryHistoryStore.java`, `AndroidManifest.xml`, `res/values*/strings.xml`):
  - Wired new Bento cards, per-core CPU tiles, and native charts into `MainActivity` and expanded `TelemetryHistoryStore`.
  - Updated `AndroidManifest.xml` to `versionCode="8"` and `versionName="0.6.0-beta"` (footer: `Beta 0.6.0 · Studio UI · Rust JNI`).

### [0.5.0-beta] — Full UI/UX Rebuild, Modular Architecture, and Stability Fixes
- **Redesigned mobile UI for clarity and ease of use** (`res/layout/activity_main.xml`, `res/drawable/bg_hero_cta.xml`, `bg_transfer_*.xml`):
  - Rebuilt layout from 1,610 to ~730 lines with spacious modern cards, tactile `<ripple>` feedback across all buttons, and 4 user-friendly tabs (**🏠 Home**, **⇄ Transfer**, **📱 Device**, **⚙ Tools**).
  - Two-row header layout preventing version pill (`BETA 0.5.0`) compression on wide custom system fonts, plus a new **Quick Start Guide (`?`)** button.
  - New **2×2 Phone Status grid** (Battery, calibrated 20–55 °C Temperature bar, RAM with 1-tap `⚡ Clean`, and Storage) for 1-glance readability.
  - **Glassmorphic home screen widget redesign** (`widget_monitor.xml`, `widget_monitor_info.xml`, `MonitorAppWidget.java`, `bg_widget*.xml`, `bg_pill_wifi_ready.xml`, `ic_widget_refresh.xml`, `progress_widget_temp.xml`):
    - Translucent dark glass card (`24 dp` corners) with a clean header featuring a vector monitor badge, compact `Phone Monitor` title (no truncation), color-matched cyan `● Wi-Fi Ready` pill, and circular vector refresh button.
    - Frosted `LAN` + `ADB` connection strip and an expandable 2-column telemetry grid (Battery `%` / `W` + horizontal progress bar, and Temperature `°C` / thermal status + gradient progress bar) eliminating empty vertical space and fixing the duplicate `⚡` icon.
    - Added `targetCellWidth="4"` / `targetCellHeight="2"` sizing metadata and active Wi-Fi Direct PC link indicators.
- **Modularization & theme/dialog fixes** (`ThemeManager.java`, `AppDialogs.java`, `MainActivity.java`):
  - Extracted centralized 4-theme manager (`ThemeManager.java`) fixing invisible white-on-white status/navigation bar icons in **Light Mode** (API 26–34) and applying matching alert dialog themes.
  - Extracted dialogs into `AppDialogs.java` with a 3-step Quick Start Guide, safe manual `IP:port` parsing, and asynchronous installed-APK listing on a background thread (preventing UI freezes).
- **Networking, telemetry, and localization fixes** (`CompanionLanServer.java`, `MonitorForegroundService.java`, `CompanionWebUi.java`, `res/values*/strings.xml`):
  - Fixed `setReuseAddress(true)` ordering before `bind()` on `ServerSocket` and `DatagramSocket` for reliable restarts.
  - Fixed `plugged != 0` battery-full detection, skipped unnecessary CPU/network polling on inactive tabs, and rewrote EN/ES strings in plain language without jargon, hardcoded Spanish, or literal `%s` placeholders.
  - Updated `build_apk.ps1` (`versionCode=7`, `versionName="0.5.0-beta"`) to also copy signed builds to `releases/MonitorCompanero_Beta_0.5.0.apk`.

### [0.4.0-beta] — Mobile Redesign and Direct Wi-Fi Transfer without Developer Options
- **Direct Wi-Fi LAN engine** (`CompanionLanServer.java`, `TransferStore.java`, `CompanionWebUi.java`):
  - Automatic UDP radar discovery (`:45678`) and embedded HTTP server (`:8765`) with `/api/pair`, `/api/telemetry`, `/api/upload` (64 KB streaming to `MediaStore.Downloads/MonitorCompanero`), `/api/shared`, `/api/download`, `/api/clipboard`, and `/api/open-url` APIs.
  - Web mode accessible from any browser at `http://<ip>:8765`.
  - QR deep-link pairing (`monitorcompanero://pair`) scannable with the default camera.
  - Android share-sheet integration (`ACTION_SEND` / `ACTION_SEND_MULTIPLE`) to send files directly to the PC from any app.
- **Mobile UI redesign** (`MainActivity.java`, `res/layout/activity_main.xml`):
  - New 4-tab bottom navigation bar (**Panel**, **⇄ Transfer**, **Hardware**, **Utilities**) and 4 visual themes (`✨ Studio Dark`, `🌙 OLED Carbon`, `☀ Clear Day`, `🌌 Aurora`).
  - **⇄ Transfer** tab with 1-tap PC radar, manual IP/PIN, `↑ SEND` / `↓ RECEIVE` buttons, 6 quick categories (`Photos`, `Videos`, `Music`, `APK Apps`, `Docs`, `All`), live `MB/s` progress, and bidirectional `PC ↔ Mobile` history.
- **Updated build pipeline** (`build_apk.ps1`): verified build and signing with `build-tools 35.0.0` (JDK 25 compatible) without Gradle.

### [0.3.0-beta] — Hybrid Java + Rust JNI Architecture, Widget, History, and PC Clipboard
- **Native Rust JNI core** (`NativeCore.java`, `rust/src/lib.rs`, `rust/src/jni_mini.rs`): dependency-free `libmonitor_core.so` (`cdylib`) compiled multi-ABI (`arm64-v8a`, `armeabi-v7a`, `x86_64`) with safe Java fallback.
- **PC Clipboard and URL Receiver** (`PcClipboardReceiver.java`): supports ADB intents (`PC_CLIPBOARD`, `PC_OPEN_URL`, `PC_SEND`) with auto-copy, URL normalization/opening, and a quick *"Open link"* notification action.
- **Home screen widget** (`MonitorAppWidget.java`): resizable widget showing current Wi-Fi IP, PC/ADB link state, color-coded temperature, battery %/power (`W`), and instant `↻` refresh button.
- **Short charge & temperature history** (`TelemetryHistoryStore.java`): in-memory circular buffer (`240` samples) tied to the foreground service, computing min/avg/peak, `%/h` rate, and sparklines in the **Panel** tab.
- **Persistent service & Quick Settings Tile** (`MonitorForegroundService.java`, `MonitorTileService.java`): continuous `4 s` monitoring with thermal alerts (`>= 42.0 °C`), charge-limit watch, and Android 14+ compatible Quick Settings tile.
