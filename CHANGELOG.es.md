# Notas de Parches (Changelog) — Phone task manager

<p>
  <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/Language-English-64748B?style=flat-square" alt="English" /></a>
  <a href="CHANGELOG.es.md"><img src="https://img.shields.io/badge/Idioma-Espa%C3%B1ol-2563EB?style=flat-square" alt="Español" /></a>
</p>

Historial completo de versiones, mejoras, rediseños y correcciones aplicadas durante todo el desarrollo de **Phone task manager** (app de escritorio Windows en Rust + app compañera Android en Java/Rust JNI).

---

## App de Escritorio — Windows (`version_nativa_rust`)

### [0.7.1-beta] — Actualización a Scrcpy v5.2, eficiencia GPU y nuevos modos
- **Runtime embebido actualizado a `scrcpy v5.2` + `adb 37.0.4`** (`version_nativa_csharp/runtime_tools.zip`, `src/runtime_tools.rs`, `version_nativa_csharp/RuntimeTools.cs`):
  - Descarga oficial `scrcpy-win64-v5.2.zip` verificada por SHA-256, caché elevada a `runtime_v3` con sello `runtime_stamp.txt` y prueba unitaria de integridad del archivo embebido.
- **Eficiencia y decodificación por GPU** (`src/models.rs`, `src/adb_actions.rs`, `src/adb.rs`, `version_nativa_csharp/AdbEngine.cs`):
  - Activación de `--hwdec=auto` (con selectores `D3D11VA` / `CPU`), `--keep-active` (USB y Wi-Fi sin modificar ajustes globales de Android), perfil `Auto` adaptativo (USB `1920px`/10M/60 FPS vs Wi-Fi `1280px`/4M/60 FPS + `--no-mouse-hover` + audio `96K`/`60ms`), `Ultra120` (120 FPS / 16M), `Eco` (30 FPS / 2M / audio `64K`), `--background-color` acorde al tema y auto-pausa de la vista previa `screencap` al lanzar scrcpy.
  - Preferencias tipadas y persistentes (`scrcpy_config_v1.txt`), seguimiento de sesiones con resumen de errores de `stderr`, botón para detener sesiones activas y limpieza en `Drop` para procesos `AudioOnly`.
- **Nuevas funciones de scrcpy v4.x–v5.2 en la interfaz Studio** (`src/ui_modern_tools.rs`, `src/ui_actions.rs`, `src/ui_widgets.rs`, `src/guide_data.rs`):
  - **Escritorio Flex virtual** (`--new-display`, `--flex-display`, `--vd-name=PhoneTaskManager`, `--vd-desktop-mode` opcional de v5.2, `--no-vd-destroy-content`, `--display-ime-policy=local`, `--start-app`) y botón rápido (`🖥`) en la pestaña **Apps** para abrir cualquier app en ventana redimensionable en PC.
  - **Modo Cámara** (trasera/frontal, linterna y zoom), **Solo Audio** y **`--audio-dup`** v5.0 (PC+Móvil), selector de códec (`H.264`/`H.265`/`AV1`/`VP9`), **teclado y mando UHID**, y grabación **MP4/OPUS** segura ante rotación en `Videos\MonitorTelefono`.
  - Guía interactiva y READMEs actualizados en EN/ES; **0 warnings** en `cargo check --tests` y **24/24 pruebas unitarias** aprobadas.

### [0.7.0-beta] — Parches de internacionalización, documentación y publicación
- **Internacionalización completa bilingüe (`English / Español`)** (`src/i18n.rs`, `src/app.rs`, `src/ui_modern.rs`, `src/ui_modern_tools.rs`, `src/ui_transfer.rs`, `src/ui_features.rs`, `src/ui_actions.rs`, `src/ui_widgets.rs`):
  - Soporte completo para inglés (por defecto) y español en todas las secciones de escritorio, herramientas, hub de transferencia Wi-Fi y ventanas modales.
  - Ventana modal de selección de idioma al abrir la aplicación con opción persistente para recordar la elección.
  - Botón rápido `🌐 EN / ES` en la barra superior para alternar el idioma al instante sin reiniciar.
- **Guía interactiva rediseñada** (`src/guide_data.rs`, `src/ui_features.rs`, `src/app.rs`):
  - Lenguaje simplificado bilingüe (EN/ES) con nueva pestaña `🚀 Quick Start / Inicio Rápido`.
  - Apertura automática al iniciar el programa y casilla persistente *"No mostrar esta guía automáticamente al abrir el programa"* (`%LOCALAPPDATA%\MonitorTelefonoRust\guide_startup_pref.txt`).
- **Documentación, licencia y repositorio en GitHub**:
  - Publicación bajo licencia **Apache 2.0** (`LICENSE`) y aviso de componentes de terceros (`ADB` y `scrcpy`).
  - Rediseño del `README.md` (inglés por defecto) y `README.es.md` (español) con selector de idioma, badges, tablas de características/modos de conexión, diagramas vectoriales de arquitectura (`docs/architecture.en.svg` y `docs/architecture.svg`), guías en Markdown (`docs/CONNECT_PHONE_GUIDE.md` y `docs/GUIA_CONECTAR_TELEFONO.md`) y disclaimer de Antigravity.
  - Incorporación de `CONTRIBUTING.md`, `SECURITY.md`, `NOTICE`, plantillas de GitHub (`.github/ISSUE_TEMPLATE/`, `PULL_REQUEST_TEMPLATE.md`) y workflow de CI (`.github/workflows/ci.yml`).
  - Auditoría de código: sin rutas personales, secretos ni logs de depuración; formateo con `cargo fmt`, **0 warnings** en `cargo check --tests` y **15/15 pruebas unitarias** aprobadas.
  - Configuración de `.gitignore`, `.editorconfig` y separación de binarios compilados en `releases/` (para publicación en GitHub Releases).

### [0.7.0-beta] — Conexión Simple sin Opciones de Desarrollador, Transferencia Wi-Fi Directo y Studio UI
- **Conexión Simple sin Opciones de Desarrollador + Transferencia Wi-Fi Directo (`PC ↔ Móvil`)** (`src/companion_lan.rs`, `src/ui_transfer.rs`):
  - Radar automático por UDP (`:45678`) en 1 clic para descubrir dispositivos en la red local sin activar depuración USB.
  - Servidor HTTP embebido en PC (`:8766`) para recibir archivos en `Downloads\MonitorTelefono` con barra de progreso y velocidad en `MB/s` en vivo.
  - Generación de QR escaneable con la cámara normal del móvil (`monitorcompanero://pair`) y enlace directo a la vista web.
  - Exploración y descarga de archivos/APKs desde el móvil sin ADB, Drag & Drop universal en modo Wi-Fi Directo y *fallback* transparente de telemetría, portapapeles y URLs cuando ADB no está activo.
- **Rediseño integral de la pestaña `⇄ Transferir (Wi-Fi)` y Vista Previa** (`src/ui_transfer.rs`):
  - Barra superior compacta de conexión/radar/contadores y zona interactiva de Drag & Drop.
  - Selector segmentado de 4 sub-vistas: `🕒 Transferidos`, `📂 Recibidos`, `📁 Teléfono` (explorador completo del dispositivo con caché temporal) y `📱 Móvil` (vista previa directa sin ADB).
  - Filtros por dirección y tipo de archivo, corrección de alturas sin solapamientos ni recortes.
  - **Inspector lateral de Vista Previa asíncrona** (imágenes `PNG/JPG/WebP/GIF/BMP/ICO` con zoom, texto/código/logs/JSON/XML, contenido de paquetes `APK/XAPK/APKS/ZIP` y ficha de binarios) + **Modal Lightbox ampliado** (`⛶ Ampliar` / `Esc`).
- **Rediseño Studio UI y unificación visual** (`src/ui_modern.rs`, `src/ui_modern_tools.rs`, `src/ui_widgets.rs`, `src/ui_actions.rs`):
  - Nuevo shell moderno con riel lateral de navegación, cabecera HUD y 3 temas visuales: `✨ Studio Oscuro` (por defecto), `🌌 Studio Aurora` y `☀ Studio Claro`.
  - Eliminación posterior de la antigua UI Clásica (`ui_classic_*.rs`, `AppTheme::Classic`, `PAL_CLASSIC`), migrando el análisis de carpetas, la cuadrícula de núcleos CPU y el inspector de almacenamiento a Studio UI.
- **Refactorización modular, pruebas unitarias y diagnóstico**:
  - División de `adb.rs` y `app.rs` en módulos especializados: `adb_parsers.rs`, `adb_actions.rs`, `ui_actions.rs` y `ui_widgets.rs`.
  - Incorporación de **15 pruebas unitarias** para parsers de ADB y `logcat` (`adb_parsers.rs` y `adb_features.rs`), incluyendo la corrección del bug `" libc"` en `parse_logcat_time_line`.
  - Nuevo modal visible de **Registro de errores y diagnóstico** (`⚠ Log` / `⚠ Errores (N)`) con captura automática de fallos/timeouts ADB (`record_error`), filtros, copia al portapapeles y limpieza.
- **Mejoras de calidad de vida y correcciones de layout**:
  - Atajos globales de teclado (`Ctrl+1..4` para cambiar de pestaña y `F5` para refrescar) y tecla `Enter` en campos de IP/rutas/carpetas.
  - Eliminación integral de solapamientos `right_to_left` y desbordes de texto largo (`.wrap()` / `.truncate()` con tooltips completos) en todas las pestañas y cabeceras.
  - Corrección del orden `1s · 2.5s · 3s` en el selector de frecuencia de actualización y eliminación de advertencias de `Stroke::new` con `f32`.

### [0.6.0-beta] — Funcionalidades Avanzadas, Split APKs, Portapapeles Unicode y Compatibilidad Multi-marca
- **Telemetría avanzada y herramientas de diagnóstico** (`src/adb_features.rs`, `src/ui_features.rs`):
  - Telemetría de **GPU y FPS/VSYNC en vivo** integrada en gráficas e historial.
  - **Vinculación inalámbrica Android 11+** sin cable (`adb pair` + descubrimiento mDNS).
  - **Conexión rápida por Código QR** (`📷 Conectar QR`) con generación vectorial `WIFI:T:ADB;S:...;P:...;;` y emparejamiento + conexión automática sin escribir IP ni PIN.
  - **Alertas inteligentes** térmicas y de estado de carga.
  - **Gestor de Aplicaciones/APKs** con respaldo a PC y **Visor `Logcat` / Detector de Crashes**.
- **Soporte integral de Split APKs** (`src/adb_features.rs`):
  - Instalación directa por Drag & Drop o selector para `.apk`, `.xapk`, `.apks`, `.apkm` y lotes `base.apk + split_*.apk` mediante `adb install-multiple -r -d -g` con copia automática de datos `.obb` y *fallback* seguro.
  - Respaldo completo de aplicaciones multi-split en un único archivo `.apks` sin pérdida.
  - Casilla persistente para activar/desactivar la **Instalación inteligente de APKs** con auto-permisos.
- **Portapapeles Bidireccional Unicode y Envío Rápido de Enlaces URL** (`src/clipboard_bridge.rs`, `src/assets/mt_clip.jar`):
  - Transferencia en 1 clic `PC ➔ Móvil`, `Pegar en Móvil` (`KEYCODE_PASTE`) y `Móvil ➔ PC` con soporte completo UTF-8, tildes, emojis y texto multilínea sin requerir APK instalada (lector Win32 `CF_UNICODETEXT` acotado por `GlobalSize` + helper DEX embebido de 2.9 KB vía `app_process` / `IClipboard`).
  - Normalizador y lanzador directo de enlaces web y deep-links en el teléfono (`am start -a android.intent.action.VIEW`).
- **Compatibilidad universal multi-marca**:
  - Ampliación de sensores de carga/batería, GPU, red, tasa de refresco (Hz), nombres comerciales y lista blindada de paquetes críticos para **Tecno (HiOS), Infinix (XOS), Honor (MagicOS), Huawei (HarmonyOS), Samsung, Xiaomi, Realme UI, OPPO/OnePlus, Vivo, Motorola, Nothing, Nubia/ASUS** y SoCs MediaTek, Unisoc y Kirin.
- **Pulido de ventana y experiencia de uso**:
  - Unificación de la barra de título (*Title Bar*) con la cabecera de la app (`with_decorations(false)`), botones vectoriales `—` / `□` / `✕`, arrastre nativo, doble clic para maximizar y redimensionado en 8 direcciones.
  - Primera versión de la **Guía Interactiva Paso a Paso y Manual de Funciones** (`src/guide_data.rs`) y actualización de `docs/GUIA_CONECTAR_TELEFONO.txt`.
  - Limpieza de la barra lateral de **Rendimiento** dejando 8 tarjetas de subsistemas con altura uniforme de `48 px`.

### [0.5.x-beta] — Migración a Rust Nativo y Optimización del Motor ADB
- **Reescritura nativa en Rust (`eframe`/`egui`)** reemplazando la versión anterior en C#/WPF (`version_nativa_csharp/`), logrando menor consumo de memoria, arranque instantáneo y un único ejecutable autocontenido con extracción automática de `runtime_tools.zip`.
- **Optimización integral del motor ADB**:
  - Lectura en una sola pasada (*single-pass*) sin Regex pesados, uso de *builtins* de shell en Android, cadencia adaptativa para `STORAGE`/`TOP` y buffers `VecDeque` para historial y *sparklines*.
- **Rework de la pestaña de Rendimiento**: reorganización completa de métricas en tiempo real y gráficas por subsistema.
- **Almacenamiento local de capturas**: las capturas de pantalla se guardan localmente en `Pictures\MonitorTelefono` excluyendo carpetas sincronizadas con OneDrive.

### [Legacy] — Versión inicial en C# / WPF (`version_nativa_csharp`)
- Primera implementación funcional de monitoreo ADB, gestor básico de procesos, explorador de archivos, herramientas rápidas y empaquetado de utilidades (`runtime_tools.zip` + `app.ico`).

---

## App Compañera — Android (`android-companion`)

### [0.6.0-beta] — Rediseño Studio UI, Tarjetas Bento y Gráficas Nativas
- **Renovación visual Studio UI Beta 0.6.0** (`res/layout/activity_main.xml`, `res/drawable/bg_*.xml`, `res/drawable/progress_purple.xml`, `ThemeManager.java`):
  - Interfaz móvil rediseñada en línea con Studio UI de escritorio, con tarjetas Bento de telemetría, soporte de tema OLED y nuevos degradados y píldoras de acento.
  - Cabecera actualizada (`Phone Task Manager` + insignia `Beta 0.6`) y pestañas inferiores renombradas a **📊 Rendimiento**, **⇄ Transferir**, **📱 Equipo** y **⚙ Suite**.
- **Nuevas vistas nativas personalizadas** (`HealthScoreRingView.java`, `BentoAreaChartView.java`):
  - Nuevo `HealthScoreRingView`, anillo circular compacto de puntuación de salud al estilo del panel lateral de escritorio.
  - Nuevo `BentoAreaChartView`, gráfica de área ligera con relleno degradado suave, cuadrícula sutil, trazo suavizado y punto final luminoso para RAM, historial de temperatura/carga y velocidad/ping Wi-Fi.
- **Datos, historial y manifiesto** (`MainActivity.java`, `TelemetryHistoryStore.java`, `AndroidManifest.xml`, `res/values*/strings.xml`):
  - Integración de las nuevas tarjetas Bento, bloques de CPU por núcleo y gráficas nativas en `MainActivity`, junto con mejoras en `TelemetryHistoryStore`.
  - Actualización de `AndroidManifest.xml` a `versionCode="8"` y `versionName="0.6.0-beta"` (pie de versión: `Beta 0.6.0 · Studio UI · Rust JNI`).

### [0.5.0-beta] — Rebuild Completo de UI/UX, Arquitectura Modular y Corrección de Errores
- **Interfaz móvil reconstruida enfocada en facilidad de uso** (`res/layout/activity_main.xml`, `res/drawable/bg_hero_cta.xml`, `bg_transfer_*.xml`):
  - Layout reconstruido de 1.610 a ~730 líneas con tarjetas limpias, respuesta táctil `<ripple>` en todos los botones y 4 pestañas claras (**🏠 Inicio**, **⇄ Transferir**, **📱 Equipo**, **⚙ Ajustes**).
  - Cabecera en 2 filas que evita el aplastamiento de la píldora `BETA 0.5.0` en fuentes anchas del sistema, más botón directo de **Guía Rápida (`?`)**.
  - Nuevo **tablero 2×2 de Estado del Teléfono** (Batería, Temperatura calibrada 20–55 °C, RAM con `⚡ Limpiar` en 1 toque y Espacio libre) legible de un vistazo.
  - **Rediseño estético glassmórfico del widget de pantalla de inicio** (`widget_monitor.xml`, `widget_monitor_info.xml`, `MonitorAppWidget.java`, `bg_widget*.xml`, `bg_pill_wifi_ready.xml`, `ic_widget_refresh.xml`, `progress_widget_temp.xml`):
    - Tarjeta oscura translúcida tipo cristal (`24 dp` de radio) con cabecera limpia: icono vectorial en *badge* cyan, título compacto `Phone Monitor` (sin truncado), *pill* cyan dedicado para `● Wi-Fi Listo` y botón circular con icono vectorial de refresco.
    - Banda esmerilada de red `LAN` + `ADB` y tablero expandible de 2 tarjetas de telemetría (Batería `%` / `W` + barra de progreso horizontal, y Temperatura `°C` / estado térmico + barra de progreso con gradiente), eliminando espacios verticales muertos y corrigiendo el doble icono `⚡`.
    - Añadidos metadatos de tamaño `targetCellWidth="4"` / `targetCellHeight="2"` e indicadores activos de enlace Wi-Fi Directo con la PC.
- **Modularización y corrección de temas/diálogos** (`ThemeManager.java`, `AppDialogs.java`, `MainActivity.java`):
  - Nuevo `ThemeManager.java` para los 4 temas visuales, corrigiendo los iconos invisibles en barra de estado y navegación en **Modo Claro** (API 26–34) y unificando el tema de los diálogos.
  - Nuevo `AppDialogs.java` con Guía Rápida de 3 pasos, validación segura de `IP:puerto` manual y carga asíncrona de APKs instaladas en segundo plano (sin congelar la UI).
- **Correcciones de red, telemetría e idioma** (`CompanionLanServer.java`, `MonitorForegroundService.java`, `CompanionWebUi.java`, `res/values*/strings.xml`):
  - Corregido `setReuseAddress(true)` antes de `bind()` en `ServerSocket` y `DatagramSocket` para reinicios limpios del servidor LAN.
  - Corregida la detección de carga completa (`plugged != 0`), optimizadas las lecturas de CPU/red solo en pestañas activas y reescritas las cadenas EN/ES con lenguaje claro sin jerga ni `%s` literales.
  - Actualizado `build_apk.ps1` (`versionCode=7`, `versionName="0.5.0-beta"`) con copia automática a `releases/MonitorCompanero_Beta_0.5.0.apk`.

### [0.4.0-beta] — Rediseño Móvil y Transferencia Wi-Fi Directo sin Opciones de Desarrollador
- **Motor Wi-Fi LAN directo** (`CompanionLanServer.java`, `TransferStore.java`, `CompanionWebUi.java`):
  - Descubrimiento automático por Radar UDP (`:45678`) y servidor HTTP embebido (`:8765`) con API `/api/pair`, `/api/telemetry`, `/api/upload` (streaming de 64 KB hacia `MediaStore.Downloads/MonitorCompanero`), `/api/shared`, `/api/download`, `/api/clipboard` y `/api/open-url`.
  - Modo Web accesible desde cualquier navegador en `http://<ip>:8765`.
  - Vinculación por deep-link QR (`monitorcompanero://pair`) escaneable con la cámara normal.
  - Integración con el menú compartir de Android (`ACTION_SEND` / `ACTION_SEND_MULTIPLE`) para enviar archivos directamente a la PC desde cualquier app.
- **Rediseño de la interfaz móvil** (`MainActivity.java`, `res/layout/activity_main.xml`):
  - Nueva barra de navegación inferior de 4 pestañas (**Panel**, **⇄ Transferir**, **Hardware**, **Útiles**) y 4 temas visuales (`✨ Studio Oscuro`, `🌙 OLED Carbón`, `☀ Claro Día`, `🌌 Aurora`).
  - Pestaña **⇄ Transferir** con radar de PCs en 1 toque, IP/PIN manual, botones `↑ ENVIAR` / `↓ RECIBIR`, 6 categorías rápidas (`Fotos`, `Videos`, `Música`, `Apps APK`, `Docs`, `Todo`), progreso `MB/s` en vivo e historial bidireccional `PC ↔ Móvil`.
- **Pipeline de compilación actualizado** (`build_apk.ps1`): compilación y firma verificada con `build-tools 35.0.0` (compatible con JDK 25) sin necesidad de Gradle.

### [0.3.0-beta] — Arquitectura Híbrida Java + Rust JNI, Widget, Historial y Portapapeles PC
- **Núcleo nativo Rust JNI** (`NativeCore.java`, `rust/src/lib.rs`, `rust/src/jni_mini.rs`): biblioteca `libmonitor_core.so` (`cdylib` sin dependencias externas) compilada multi-ABI (`arm64-v8a`, `armeabi-v7a`, `x86_64`) con *fallback* seguro en Java.
- **Recepción de Portapapeles y Enlaces desde PC** (`PcClipboardReceiver.java`): soporte para intents ADB (`PC_CLIPBOARD`, `PC_OPEN_URL`, `PC_SEND`) con copia automática, normalización/apertura de URLs y notificación con acción rápida *"Abrir enlace"*.
- **Widget de pantalla de inicio** (`MonitorAppWidget.java`): widget redimensionable con IP Wi-Fi actual, estado de enlace PC/ADB, temperatura coloreada, porcentaje/potencia de batería (`W`) y botón `↻` de refresco inmediato.
- **Historial corto de carga y temperatura** (`TelemetryHistoryStore.java`): buffer circular en memoria (`240` muestras) integrado con el servicio en segundo plano, con cálculo de mínima/media/pico, ritmo `%/h` y gráficas *sparkline* en la pestaña **Panel**.
- **Servicio persistente y Quick Settings Tile** (`MonitorForegroundService.java`, `MonitorTileService.java`): monitoreo continuo cada `4 s` con alertas térmicas (`>= 42.0 °C`), vigilancia de límite de carga y mosaico de Ajustes Rápidos compatible con Android 14+.
