<div align="center">

<img src="android-companion/res/mipmap-xxxhdpi/ic_launcher.png" alt="Phone Task Manager Icon" width="110" height="110" />

# Phone Task Manager

**Cross-platform suite to monitor, manage, and transfer files between your Windows PC and your Android phone.**

Connect via **USB**, **Wi-Fi ADB**, or **direct Wi-Fi without Developer Options** using the companion app.

<p>
  <a href="README.md"><img src="https://img.shields.io/badge/Language-English-2563EB?style=flat-square" alt="English" /></a>
  <a href="README.es.md"><img src="https://img.shields.io/badge/Idioma-Espa%C3%B1ol-64748B?style=flat-square" alt="Español" /></a>
</p>

<p>
  <a href="https://github.com/Frost-343/Phone-task-manager/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Frost-343/Phone-task-manager/ci.yml?branch=main&style=flat-square&label=CI" alt="CI Status" /></a>
  <a href="https://github.com/Frost-343/Phone-task-manager/releases"><img src="https://img.shields.io/github/v/release/Frost-343/Phone-task-manager?include_prereleases&style=flat-square&label=Release&color=2563EB" alt="Latest Release" /></a>
  <img src="https://img.shields.io/badge/Windows-Rust_Desktop-0078D6?style=flat-square&logo=windows&logoColor=white" alt="Windows" />
  <img src="https://img.shields.io/badge/Android-8.0%2B-3DDC84?style=flat-square&logo=android&logoColor=white" alt="Android 8.0+" />
  <img src="https://img.shields.io/badge/Desktop-Beta_0.7.1-2563EB?style=flat-square&logo=rust&logoColor=white" alt="Desktop Beta 0.7.1" />
  <img src="https://img.shields.io/badge/Companion-Beta_0.6.0-10B981?style=flat-square" alt="Companion Beta 0.6.0" />
  <img src="https://img.shields.io/badge/Languages-EN%20%7C%20ES-475569?style=flat-square" alt="Languages EN | ES" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache_2.0-F59E0B?style=flat-square" alt="Apache 2.0 License" /></a>
</p>

[Screenshots](#-screenshots) ·
[Features](#-key-features) ·
[Connection modes](#-connection-modes) ·
[Architecture](#-architecture) ·
[Structure](#-repository-structure) ·
[Download](#-download--releases) ·
[Building](#-building) ·
[Documentation](#-documentation) ·
[Feedback](#-feedback) ·
[License](#-license)

</div>

---

## What is Phone Task Manager?

**Phone Task Manager** brings together a real-time performance monitor, process manager, file explorer/transfer tool, **scrcpy** screen mirroring, and diagnostic/optimization utilities for Android devices inside a single native Windows application (built with **Rust + egui/eframe**).

You don't need to install **ADB** or **scrcpy** separately: the app bundles and automatically verifies its internal tools on startup.

> [!NOTE]
> No feature deletes your photos, chats, or personal files. An **interactive guide** is also available inside the app at any time.

---

## 📸 Screenshots

### Desktop App (Windows · Rust)

<p align="center">
  <img src="docs/screenshots/desktop-performance.png" alt="Desktop Performance Dashboard" width="100%" />
  <br />
  <em>Live Performance Bento Dashboard (CPU, GPU/FPS, RAM/ZRAM, Battery, Storage & Network)</em>
</p>

| Processes Manager | Device Identity & Specs |
| :---: | :---: |
| <img src="docs/screenshots/desktop-processes.png" alt="Desktop Processes Manager" width="100%" /> | <img src="docs/screenshots/desktop-device.png" alt="Desktop Device Identity" width="100%" /> |

### Android Companion App (Studio UI · Beta 0.6.0)

| Performance | Wi-Fi Transfer | Device Specs | Suite & Diagnostics |
| :---: | :---: | :---: | :---: |
| <img src="docs/screenshots/companion-performance-v06.jpg" alt="Companion Performance" width="210" /> | <img src="docs/screenshots/companion-transfer-v06.jpg" alt="Companion Transfer" width="210" /> | <img src="docs/screenshots/companion-device-v06.jpg" alt="Companion Device" width="210" /> | <img src="docs/screenshots/companion-suite-v06.jpg" alt="Companion Suite" width="210" /> |

---

## ✨ Key features

| Area | What you can do |
| :--- | :--- |
| **📊 Live performance** | Bento dashboard with Health/100 score, **CPU** charts (total, kernel, and per-core MHz), **GPU/FPS VSYNC**, **RAM / Swap / ZRAM**, **battery** (Watts, °C, %, and mAh), **storage**, and **network** with CSV export. |
| **⚙️ Processes** | Live list with CPU %, RAM %, and PID, friendly multi-brand names (Xiaomi, Honor, Samsung, Tecno, Infinix, etc.), and single or batch kill while protecting critical services. |
| **📱 Device sheet** | Real commercial model name, OEM skin, SoC/processor, OpenGL GPU, resolution/DPI/HDR, estimated real battery capacity, cycles, security patch, SELinux status, and report export. |
| **🖥️ Screen (scrcpy 5.2)** | **GPU-accelerated** mirroring (up to **120 FPS**, H.264/H.265/AV1/VP9), **Flex Virtual Desktop** (v5.2 Desktop Mode & per-app PC windows), phone **Camera** (torch/zoom), **Audio-Only** / PC+Phone audio, UHID keyboard/gamepad, rotation-safe MP4/OPUS recording, interactive preview, and screenshots in `Pictures\MonitorTelefono`. |
| **⇄ Files & Wi-Fi Transfer** | `/sdcard` file explorer and fast **drag & drop** transfer of photos, videos, documents, and links from Windows, even without cables or Developer Options. |
| **📦 Apps & APK** | Inventory of user and system apps, `.APK` backup to PC, open, freeze/enable, uninstall with double confirmation, and **smart APK installation** (`-r -d -g`). |
| **🩺 Logcat / Crashes** | Critical crash detection (`FATAL EXCEPTION` / `ANR`), auto-refresh, level/text filtering, quick copy, and `.log` export. |
| **🚀 Optimization** | *Gaming / Smooth / Power Saver* profiles, safe RAM and cache cleanup, universal **60/90/120/144 Hz** selector, resolution scaling, private DNS (AdGuard / Cloudflare / Google), Doze mode, and storage inspector. |
| **📋 Clipboard & UI** | PC ↔ Android clipboard bridge, smart temperature and charging alerts, themes (*Studio Dark / Studio Aurora / Studio Light*), and bilingual interface (**English / Spanish**). |

---

## 🔌 Connection modes

Choose the method that best fits what you need to do:

| Method | Developer Options | Requirements | Best for |
| :--- | :---: | :--- | :--- |
| **Direct Wi-Fi (Companion app)** | ❌ Not required | Same Wi-Fi network + *Phone Task Manager Companion* | Instantly send/receive files, photos, APKs, links, and view battery/temperature. |
| **USB cable** | ✅ Yes | USB data cable | Maximum stability, 60 FPS screen mirroring, processes, and full optimization. |
| **Wireless QR code** | ✅ Yes | Android 11+ and same Wi-Fi network | All advanced tools wirelessly without typing an IP or password. |
| **6-digit pairing code** | ✅ Yes | Android 11+ and same Wi-Fi network | Wireless pairing when you prefer to enter IP:port manually. |
| **USB → Wi-Fi (port 5555)** | ✅ Yes | Android 8–15 (cable needed only the 1st time) | Link over USB in 1 click and then unplug the cable. |

> [!TIP]
> First time connecting your phone? Check the [Step-by-step phone connection guide](docs/CONNECT_PHONE_GUIDE.md), which includes specific settings for **Xiaomi/Redmi/POCO**, **Samsung**, **Honor/Huawei**, and **Tecno/Infinix**.

---

## 🧩 Architecture

<p align="center">
  <img src="docs/architecture.en.svg" alt="Phone Task Manager Architecture" width="100%" />
</p>

---

## 📁 Repository structure

```text
Phone-task-manager/
├── .github/                  # CI workflow, issue templates, and PR template
├── version_nativa_rust/      # Native desktop app (Rust + egui/eframe · Beta 0.7.1)
│   ├── src/                  # UI, ADB engine, parsers, LAN transfer, i18n, and guide
│   └── compilar_rust.bat     # Windows build script
├── android-companion/        # Android companion app (Java + Rust JNI · Beta 0.6.0)
│   ├── src/                  # Activities, foreground service, tile, and widget
│   ├── rust/                 # Native Rust core compiled via JNI
│   ├── res/                  # Layouts, drawables, icons, and resources
│   └── build_apk.ps1         # APK build and signing script
├── version_nativa_csharp/    # Legacy C#/WPF version + shared embedded resources
├── docs/                     # User guides, architecture diagrams, and screenshots (EN & ES)
│   ├── CONNECT_PHONE_GUIDE.md
│   ├── GUIA_CONECTAR_TELEFONO.md
│   ├── architecture.en.svg
│   ├── architecture.svg
│   └── screenshots/          # Desktop and Android Companion app screenshots
├── releases/                 # (Local · ignored by Git) .exe and .apk binaries
├── _backups/                 # (Local · ignored by Git) Compressed backups (.rar)
├── adb/                      # (Local · ignored by Git) Runtime ADB binaries
└── scrcpy/                   # (Local · ignored by Git) Runtime scrcpy binaries
```

> [!WARNING]
> Do not move or delete `version_nativa_csharp/app.ico` or `version_nativa_csharp/runtime_tools.zip`: the `version_nativa_rust` project references them at compile time (`app.rc`, `build.rs`, and `src/runtime_tools.rs`).

---

## 📦 Download & Releases

Compiled binaries (`Phone task manager.exe` and `Phone task manager.apk`) are **not** tracked in Git.

- Visit the [GitHub Releases](https://github.com/Frost-343/Phone-task-manager/releases) page to download the latest packaged builds (along with their `SHA-256` checksums when published).
- Or compile them locally by following the instructions below.

---

## 🛠️ Building

### 1. Desktop app (Windows · Rust)

**Requirements:**
- Rust with the `stable-x86_64-pc-windows-gnu` target
- MSYS2/MinGW (`windres`)

```bat
cd version_nativa_rust
compilar_rust.bat
```

The compiled executable is automatically copied to `version_nativa_rust\dist\Phone task manager.exe` and `releases\Phone task manager.exe`.

### 2. Companion app (Android · Java + Rust JNI)

**Requirements:**
- JDK 11 or higher
- Android SDK (`build-tools 35.0.0`, `platforms/android-34`)
- Cargo / Rust
- Android NDK *(optional, to rebuild the native `libmonitor_core.so` libraries)*

```powershell
cd android-companion
.\build_apk.ps1
```

---

## 📚 Documentation

- [Changelog (EN)](CHANGELOG.md) · [Notas de cambios (ES)](CHANGELOG.es.md)
- [Step-by-step phone connection guide (EN)](docs/CONNECT_PHONE_GUIDE.md) · [Guía paso a paso (ES)](docs/GUIA_CONECTAR_TELEFONO.md)
- [Contributing Guide](CONTRIBUTING.md)
- [Security Policy](SECURITY.md)
- [Third-Party Notices](NOTICE)

---

## 💬 Feedback

Your feedback helps improve **Phone Task Manager**! Whether you found a bug, have an idea, or just want to share how the app runs on your phone, feel free to open an issue in **English** or **Spanish**:

| Type | Link |
| :--- | :--- |
| **💬 General Feedback** | [Share your experience](https://github.com/Frost-343/Phone-task-manager/issues/new?template=feedback.yml) |
| **🐞 Bug Report** | [Report a bug](https://github.com/Frost-343/Phone-task-manager/issues/new?template=bug_report.yml) |
| **✨ Feature Request** | [Suggest a feature](https://github.com/Frost-343/Phone-task-manager/issues/new?template=feature_request.yml) |

> [!TIP]
> When sharing feedback, including your **phone model**, **Android version**, and **connection mode** makes it much easier to test and improve compatibility.

---

## 📄 License

This project is distributed under the **Apache License 2.0**. See the [LICENSE](LICENSE) and [NOTICE](NOTICE) files for details.

> **Third-party components:** The tools bundled inside `version_nativa_csharp/runtime_tools.zip` (**ADB / Android Platform Tools** and **scrcpy**) remain under their own third-party licenses (Apache License 2.0) and belong to their respective authors.

> [!NOTE]
> **Disclaimer:** **Antigravity** was used as an AI-assisted development tool during the creation and maintenance of this project.
