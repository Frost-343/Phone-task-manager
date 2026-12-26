<div align="center">

<img src="android-companion/res/mipmap-xxxhdpi/ic_launcher.png" alt="Phone Task Manager Icon" width="110" height="110" />

# Phone Task Manager

**Suite multiplataforma para monitorear, administrar y transferir archivos entre tu PC con Windows y tu teléfono Android.**

Conéctate por **USB**, **Wi-Fi ADB** o **Wi-Fi directo sin Opciones de Desarrollador** usando la app compañera.

<p>
  <a href="README.md"><img src="https://img.shields.io/badge/Language-English-64748B?style=flat-square" alt="English" /></a>
  <a href="README.es.md"><img src="https://img.shields.io/badge/Idioma-Espa%C3%B1ol-2563EB?style=flat-square" alt="Español" /></a>
</p>

<p>
  <a href="https://github.com/Frost-343/Phone-task-manager/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Frost-343/Phone-task-manager/ci.yml?branch=main&style=flat-square&label=CI" alt="Estado CI" /></a>
  <a href="https://github.com/Frost-343/Phone-task-manager/releases"><img src="https://img.shields.io/github/v/release/Frost-343/Phone-task-manager?include_prereleases&style=flat-square&label=Release&color=2563EB" alt="Último Release" /></a>
  <img src="https://img.shields.io/badge/Windows-Escritorio_Rust-0078D6?style=flat-square&logo=windows&logoColor=white" alt="Windows" />
  <img src="https://img.shields.io/badge/Android-8.0%2B-3DDC84?style=flat-square&logo=android&logoColor=white" alt="Android 8.0+" />
  <img src="https://img.shields.io/badge/Desktop-Beta_0.7.1-2563EB?style=flat-square&logo=rust&logoColor=white" alt="Desktop Beta 0.7.1" />
  <img src="https://img.shields.io/badge/Companion-Beta_0.6.0-10B981?style=flat-square" alt="Companion Beta 0.6.0" />
  <img src="https://img.shields.io/badge/Idiomas-ES%20%7C%20EN-475569?style=flat-square" alt="Idiomas ES | EN" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licencia-Apache_2.0-F59E0B?style=flat-square" alt="Licencia Apache 2.0" /></a>
</p>

[Capturas](#-capturas-de-pantalla) ·
[Características](#-características-principales) ·
[Modos de conexión](#-modos-de-conexión) ·
[Arquitectura](#-arquitectura) ·
[Estructura](#-estructura-del-repositorio) ·
[Descargas](#-descargas-y-releases) ·
[Compilación](#-compilación) ·
[Documentación](#-documentación) ·
[Feedback](#-feedback) ·
[Licencia](#-licencia)

</div>

---

## ¿Qué es Phone Task Manager?

**Phone Task Manager** reúne en una sola aplicación nativa para Windows (construida en **Rust + egui/eframe**) un monitor de rendimiento en tiempo real, gestor de procesos, explorador/transferencia de archivos, espejo de pantalla con **scrcpy** y herramientas de diagnóstico/optimización para dispositivos Android.

No necesitas instalar **ADB** ni **scrcpy** por separado: la aplicación incluye y verifica sus herramientas internas automáticamente al abrirse.

> [!NOTE]
> Ninguna función borra tus fotos, chats ni archivos personales. Dentro de la aplicación también tienes una **guía interactiva** accesible en cualquier momento.

---

## 📸 Capturas de pantalla

### App de Escritorio (Windows · Rust)

<p align="center">
  <img src="docs/screenshots/desktop-performance.png" alt="Panel de rendimiento en escritorio" width="100%" />
  <br />
  <em>Panel Bento de rendimiento en vivo (CPU, GPU/FPS, RAM/ZRAM, batería, almacenamiento y red)</em>
</p>

| Gestor de procesos | Ficha del dispositivo |
| :---: | :---: |
| <img src="docs/screenshots/desktop-processes.png" alt="Gestor de procesos en escritorio" width="100%" /> | <img src="docs/screenshots/desktop-device.png" alt="Ficha del dispositivo en escritorio" width="100%" /> |

### App Compañera Android (Studio UI · Beta 0.6.0)

| Rendimiento | Transferencia Wi-Fi | Equipo | Suite |
| :---: | :---: | :---: | :---: |
| <img src="docs/screenshots/companion-performance-v06.jpg" alt="Rendimiento en Phone Task Manager Companion" width="210" /> | <img src="docs/screenshots/companion-transfer-v06.jpg" alt="Transferencia Wi-Fi en Phone Task Manager Companion" width="210" /> | <img src="docs/screenshots/companion-device-v06.jpg" alt="Ficha del equipo en Phone Task Manager Companion" width="210" /> | <img src="docs/screenshots/companion-suite-v06.jpg" alt="Suite en Phone Task Manager Companion" width="210" /> |

---

## ✨ Características principales

| Área | Qué puedes hacer |
| :--- | :--- |
| **📊 Rendimiento en vivo** | Panel Bento con Salud/100, gráficas de **CPU** (total, kernel y por núcleo en MHz), **GPU/FPS VSYNC**, **RAM / Swap / ZRAM**, **batería** (Watts, °C, % y mAh), **almacenamiento** y **red** con exportación a CSV. |
| **⚙️ Procesos** | Lista en vivo con % CPU, % RAM y PID, nombres amigables multi-marca (Xiaomi, Honor, Samsung, Tecno, Infinix, etc.) y cierre individual o por lotes protegiendo servicios críticos. |
| **📱 Ficha del dispositivo** | Nombre comercial real, capa OEM, SoC/procesador, GPU OpenGL, resolución/DPI/HDR, capacidad real estimada de batería, ciclos, parche de seguridad, SELinux y exportación de reporte. |
| **🖥️ Pantalla (scrcpy 5.2)** | Espejo **acelerado por GPU** (hasta **120 FPS**, H.264/H.265/AV1/VP9), **Escritorio Flex virtual** (Modo Escritorio v5.2 y ventanas de apps en PC), **Cámara** del móvil (linterna/zoom), **Solo Audio** / PC+Móvil, teclado/mando UHID, grabación MP4/OPUS segura ante rotación, vista previa interactiva y capturas en `Pictures\MonitorTelefono`. |
| **⇄ Archivos y Transferencia Wi-Fi** | Explorador de `/sdcard` y envío rápido de fotos, videos, documentos y enlaces por **drag & drop** desde Windows, incluso sin cables ni Opciones de Desarrollador. |
| **📦 Aplicaciones y APK** | Inventario de apps de usuario y sistema, respaldo de `.APK` a la PC, abrir, congelar/habilitar, desinstalar con doble confirmación e **instalación inteligente de APK** (`-r -d -g`). |
| **🩺 Logcat / Crashes** | Detección de fallos críticos (`FATAL EXCEPTION` / `ANR`), auto-refresco, filtro por nivel/texto, copia rápida y exportación a `.log`. |
| **🚀 Optimización** | Perfiles *Gaming / Fluido / Ahorro*, limpieza segura de RAM y caché, selector universal de **60/90/120/144 Hz**, escala de resolución, DNS privado (AdGuard / Cloudflare / Google), modo Doze e inspector de espacio. |
| **📋 Portapapeles e interfaz** | Puente de portapapeles PC ↔ Android, alertas inteligentes de temperatura y carga, temas (*Studio Oscuro / Studio Aurora / Studio Claro*) e interfaz bilingüe (**Español / Inglés**). |

---

## 🔌 Modos de conexión

Elige el método que mejor se adapte a lo que necesitas hacer:

| Método | Opciones de Desarrollador | Requisitos | Ideal para |
| :--- | :---: | :--- | :--- |
| **Wi-Fi Directo (App compañera)** | ❌ No requiere | Misma red Wi-Fi + *Phone Task Manager Companion* | Enviar/recibir archivos, fotos, APKs, enlaces y ver batería/temperatura al instante. |
| **Cable USB** | ✅ Sí | Cable USB de datos | Máxima estabilidad, espejo de pantalla 60 FPS, procesos y optimización completa. |
| **Código QR inalámbrico** | ✅ Sí | Android 11+ y misma red Wi-Fi | Todas las herramientas avanzadas sin cables y sin escribir IP ni contraseña. |
| **Código de 6 dígitos** | ✅ Sí | Android 11+ y misma red Wi-Fi | Emparejar inalámbricamente cuando prefieres ingresar IP:puerto manualmente. |
| **USB → Wi-Fi (puerto 5555)** | ✅ Sí | Android 8–15 (cable solo la 1.ª vez) | Enlazar por USB en 1 clic y luego desconectar el cable. |

> [!TIP]
> ¿Primera vez conectando tu teléfono? Revisa la [Guía paso a paso para conectar el teléfono](docs/GUIA_CONECTAR_TELEFONO.md), que incluye ajustes específicos para **Xiaomi/Redmi/POCO**, **Samsung**, **Honor/Huawei** y **Tecno/Infinix**.

---

## 🧩 Arquitectura

<p align="center">
  <img src="docs/architecture.svg" alt="Arquitectura de Phone Task Manager" width="100%" />
</p>

---

## 📁 Estructura del repositorio

```text
Phone-task-manager/
├── .github/                  # Workflow CI, plantillas de issues y PR
├── version_nativa_rust/      # App de escritorio nativa (Rust + egui/eframe · Beta 0.7.1)
│   ├── src/                  # UI, motor ADB, parsers, transferencia LAN, i18n y guía
│   └── compilar_rust.bat     # Script de compilación para Windows
├── android-companion/        # App compañera Android (Java + Rust JNI · Beta 0.6.0)
│   ├── src/                  # Actividades, servicio en primer plano, tile y widget
│   ├── rust/                 # Núcleo nativo en Rust compilado por JNI
│   ├── res/                  # Layouts, drawables, íconos y recursos
│   └── build_apk.ps1         # Script de compilación y firma del APK
├── version_nativa_csharp/    # Versión C#/WPF anterior + recursos embebidos compartidos
├── docs/                     # Guías, diagramas de arquitectura y capturas (EN y ES)
│   ├── CONNECT_PHONE_GUIDE.md
│   ├── GUIA_CONECTAR_TELEFONO.md
│   ├── architecture.en.svg
│   ├── architecture.svg
│   └── screenshots/          # Capturas de pantalla de la app de escritorio y Android Companion
├── releases/                 # (Local · ignorada en Git) Binarios .exe y .apk
├── _backups/                 # (Local · ignorada en Git) Respaldos comprimidos (.rar)
├── adb/                      # (Local · ignorada en Git) Binarios ADB en ejecución
└── scrcpy/                   # (Local · ignorada en Git) Binarios scrcpy en ejecución
```

> [!WARNING]
> No muevas ni elimines `version_nativa_csharp/app.ico` ni `version_nativa_csharp/runtime_tools.zip`: el proyecto `version_nativa_rust` los referencia en tiempo de compilación (`app.rc`, `build.rs` y `src/runtime_tools.rs`).

---

## 📦 Descargas y Releases

Los binarios compilados (`Phone task manager.exe` y `Phone task manager.apk`) **no** se versionan en Git.

- Visita la página de [GitHub Releases](https://github.com/Frost-343/Phone-task-manager/releases) para descargar las compilaciones publicadas (junto con sus sumas `SHA-256` cuando estén disponibles).
- O compílalos localmente siguiendo los pasos a continuación.

---

## 🛠️ Compilación

### 1. App de escritorio (Windows · Rust)

**Requisitos:**
- Rust con target `stable-x86_64-pc-windows-gnu`
- MSYS2/MinGW (`windres`)

```bat
cd version_nativa_rust
compilar_rust.bat
```

El ejecutable compilado se copia automáticamente a `version_nativa_rust\dist\Phone task manager.exe` y `releases\Phone task manager.exe`.

### 2. App compañera (Android · Java + Rust JNI)

**Requisitos:**
- JDK 11 o superior
- Android SDK (`build-tools 35.0.0`, `platforms/android-34`)
- Cargo / Rust
- Android NDK *(opcional, para recompilar las librerías nativas `libmonitor_core.so`)*

```powershell
cd android-companion
.\build_apk.ps1
```

---

## 📚 Documentación

- [Notas de cambios (ES)](CHANGELOG.es.md) · [Changelog (EN)](CHANGELOG.md)
- [Guía paso a paso para conectar el teléfono (ES)](docs/GUIA_CONECTAR_TELEFONO.md) · [Connection guide (EN)](docs/CONNECT_PHONE_GUIDE.md)
- [Guía de contribución (EN)](CONTRIBUTING.md)
- [Política de seguridad (EN)](SECURITY.md)
- [Avisos de terceros (NOTICE)](NOTICE)

---

## 💬 Feedback

¡Tu opinión ayuda a mejorar **Phone Task Manager**! Si encontraste un error, tienes una idea o simplemente quieres contar cómo funciona en tu teléfono, abre un issue en **Español** o **Inglés**:

| Tipo | Enlace |
| :--- | :--- |
| **💬 Feedback general** | [Compartir tu experiencia](https://github.com/Frost-343/Phone-task-manager/issues/new?template=feedback.yml) |
| **🐞 Reporte de error** | [Reportar un bug](https://github.com/Frost-343/Phone-task-manager/issues/new?template=bug_report.yml) |
| **✨ Sugerencia** | [Proponer una función](https://github.com/Frost-343/Phone-task-manager/issues/new?template=feature_request.yml) |

> [!TIP]
> Si incluyes tu **modelo de teléfono**, **versión de Android** y **modo de conexión**, nos ayuda mucho a probar y mejorar la compatibilidad.

---

## 📄 Licencia

Este proyecto se distribuye bajo la licencia **Apache License 2.0**. Consulta los archivos [LICENSE](LICENSE) y [NOTICE](NOTICE) para más detalles.

> **Componentes de terceros:** Las herramientas incluidas en `version_nativa_csharp/runtime_tools.zip` (**ADB / Android Platform Tools** y **scrcpy**) mantienen sus propias licencias de terceros (Apache License 2.0) y pertenecen a sus respectivos autores.

> [!NOTE]
> **Aviso (Disclaimer):** Se utilizó **Antigravity** como herramienta de desarrollo asistido por IA durante la creación y el mantenimiento de este proyecto.
