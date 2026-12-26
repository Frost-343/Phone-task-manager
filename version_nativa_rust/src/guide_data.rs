use crate::i18n::AppLang;

pub struct GuideCard {
    /// 0 = Quick Start, 1 = More Connections / By Brand, 2 = Features, 3 = Troubleshooting
    pub category: u8,
    pub action_key: &'static str,
    pub badge: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub steps: &'static [&'static str],
}

pub fn guide_cards_for(lang: AppLang) -> &'static [GuideCard] {
    match lang {
        AppLang::En => GUIDE_CARDS_EN,
        AppLang::Es => GUIDE_CARDS_ES,
    }
}

pub const GUIDE_CARDS_EN: &[GuideCard] = &[
    // ==================== 0: QUICK START ====================
    GuideCard {
        category: 0,
        action_key: "transfer",
        badge: "OPTION 1 · EASIEST (WI-FI)",
        title: "Connect without cables or developer settings",
        summary: "Best for sending photos, videos, music, APK apps, links and viewing battery/temp right away.",
        steps: &[
            "1. Connect your PC and Android phone to the same Wi-Fi network.",
            "2. Open the 'Monitor Compañero' app on your Android phone.",
            "3. In this app open '⇄ Transfer (Wi-Fi)' (or click '➔ Go to Wi-Fi Transfer' on the right).",
            "4. Your phone appears automatically in ~1 second: click '⚡ Connect' (or scan the QR with your normal camera).",
            "5. Done! You can drag & drop files from Windows onto this window to send them to your phone.",
        ],
    },
    GuideCard {
        category: 0,
        action_key: "",
        badge: "OPTION 2 · USB CABLE",
        title: "Connect via USB cable (60 FPS screen & full control)",
        summary: "Recommended to view/control your phone screen on PC, close processes or optimize performance.",
        steps: &[
            "1. Enable 'USB Debugging' once on your phone (see '🔌 More Connections' tab if you need help).",
            "2. Plug your phone into the PC with a data USB cable (not a charge-only cable).",
            "3. Unlock your phone and choose 'File Transfer' if it asks for the USB mode.",
            "4. When 'Allow USB debugging?' pops up, check 'Always allow' and tap 'Allow'.",
            "5. Within 2 seconds the top indicator turns green ('● USB') and all features unlock.",
        ],
    },
    GuideCard {
        category: 0,
        action_key: "qr",
        badge: "OPTION 3 · QUICK QR",
        title: "Wireless connection via QR Code (Android 11+)",
        summary: "Get all advanced tools (60 FPS screen, processes, optimizer) with no USB cable.",
        steps: &[
            "1. Connect both PC and phone to the same Wi-Fi network.",
            "2. Click '📷 Open QR now' here or in the top bar.",
            "3. On your phone go to Settings → Developer options → turn on 'Wireless debugging' and open it.",
            "4. Tap 'Pair device with QR code' and scan the code shown on your PC.",
            "5. Done! It pairs automatically without typing any IP or password.",
        ],
    },
    // ==================== 1: MORE CONNECTIONS & BRANDS ====================
    GuideCard {
        category: 1,
        action_key: "",
        badge: "ONE-TIME SETUP",
        title: "How to enable Developer Options & USB Debugging",
        summary: "Only needed for USB Cable, Wireless QR or 60 FPS Screen Mirroring.",
        steps: &[
            "1. On your phone open Settings → About phone (Samsung: Software information; Tecno/Infinix: My Phone).",
            "2. Tap 'Build number' 7 times in a row (Xiaomi: 'MIUI / HyperOS version') until it says 'You are now a developer!'.",
            "3. Go back to Settings → System (or Additional settings) → 'Developer options' and enable 'USB debugging'.",
            "• Xiaomi / Redmi / POCO: also enable 'USB debugging (Security settings)' so mouse clicks work on screen mirror.",
            "• Honor / Huawei: enable 'Allow ADB debugging in charge only mode' to avoid disconnects.",
            "• Samsung (One UI 6+): if USB debugging is grayed out, disable 'Auto Blocker' in Security and privacy.",
            "• Tecno / Infinix / Itel: always choose 'File Transfer' when plugging in the cable.",
        ],
    },
    GuideCard {
        category: 1,
        action_key: "pair11",
        badge: "METHOD · 6-DIGIT CODE",
        title: "Connect via Wi-Fi using a 6-digit pairing code (no camera)",
        summary: "Use this if your camera cannot scan the QR or your router blocks automatic discovery.",
        steps: &[
            "1. Click '🔐 Open Pair 11+' here or in the top bar.",
            "2. On your phone open Developer options → Wireless debugging → 'Pair device with pairing code'.",
            "3. Enter the IP:Port and 6-digit code shown on your phone.",
            "4. Click '⚡ Pair & Connect' and wait a few seconds.",
        ],
    },
    GuideCard {
        category: 1,
        action_key: "",
        badge: "METHOD · USB TO WI-FI",
        title: "Switch from USB cable to Wi-Fi in 1 click (Android 8, 9, 10+)",
        summary: "Works even on older Android phones without Wireless Debugging.",
        steps: &[
            "1. Connect your phone via USB cable first until it shows green ('● USB').",
            "2. Click the '📶 Wi-Fi USB' button in the top bar.",
            "3. Wait ~3 seconds for Wi-Fi reconnection, then you can unplug the cable.",
        ],
    },
    // ==================== 2: FEATURES ====================
    GuideCard {
        category: 2,
        action_key: "transfer",
        badge: "WI-FI TRANSFER",
        title: "⇄ Send & receive files over Wi-Fi (PC ↔ Phone)",
        summary: "Move photos, videos, documents and APKs at full Wi-Fi speed with no cable.",
        steps: &[
            "• Drag & drop any file from Windows onto the window to send it to your phone.",
            "• Browse and download files or apps from your phone straight into 'Downloads\\MonitorTelefono'.",
            "• Built-in preview for images, text files and APK/ZIP archives.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "processes",
        badge: "TAB · PROCESSES",
        title: "See which apps use the most CPU & RAM (and close them safely)",
        summary: "Like Windows Task Manager, built for your Android phone.",
        steps: &[
            "• Sort apps by processor (% CPU) or memory (% RAM) usage.",
            "• Filter by User Apps or System and search any app by name.",
            "• Safely stop heavy background apps: critical Android system packages are protected automatically.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "performance",
        badge: "TAB · PERFORMANCE",
        title: "Live charts for CPU, GPU, RAM, Battery & Temperature",
        summary: "Monitor your phone's health and performance in real time.",
        steps: &[
            "• Overview dashboard with Health Score, CPU/GPU load, free RAM, charging Watts and temperature.",
            "• Inspect per-core CPU frequencies, GPU load and live screen FPS/Hz.",
            "• Set smart alerts ('🔔') to get notified on high temperature or target battery percentage.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "device",
        badge: "TAB · DEVICE",
        title: "Full hardware specs & real battery health",
        summary: "Check detailed hardware, screen, battery and system info.",
        steps: &[
            "• Shows exact commercial model, SoC, display (resolution & Hz), Android version and security patch.",
            "• Displays design vs current retained battery capacity (mAh) and charge cycles.",
            "• Copy or export a complete hardware report in one click.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "screen",
        badge: "TOOLS · SCREEN",
        title: "📱 Scrcpy 5.2 (GPU) · Flex Desktop, Camera, Audio & Clipboard",
        summary: "Mirror and control your phone with GPU hardware decoding up to 120 FPS.",
        steps: &[
            "• Scrcpy 5.2 uses PC GPU decoding (D3D11VA/auto) and adaptive USB/Wi-Fi presets (up to 120 FPS, H.264/H.265/AV1/VP9).",
            "• Launch Flex Virtual Desktop (with optional Desktop Mode v5.2) or open any app in a resizable PC window directly from the Apps tab.",
            "• Stream your phone Camera (with torch & zoom), forward Audio-Only or PC+Phone audio (Android 13+), use UHID keyboard/gamepad, and record rotation-safe MP4/OPUS.",
            "• Copy & paste Unicode text (accents, emojis), open links on your phone, and save PNG screenshots in 'Pictures\\MonitorTelefono'.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "files",
        badge: "TOOLS · FILES",
        title: "📂 Phone file explorer via ADB",
        summary: "Browse Downloads, Camera, Pictures, Music and storage folders.",
        steps: &[
            "• One-click shortcuts to main folders.",
            "• Upload files from PC, download folders or create new directories.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "apps",
        badge: "TOOLS · APPS",
        title: "📦 Install, backup & manage apps (APK / XAPK / APKS)",
        summary: "Supports standard APKs and modern split bundles (.XAPK, .APKS, .APKM).",
        steps: &[
            "• Drag an .apk or .xapk onto the window to install it automatically.",
            "• Create full backups ('💾 Backup') of installed apps to your PC.",
            "• Launch, disable or uninstall apps directly from the list.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "optimize",
        badge: "TOOLS · OPTIMIZE",
        title: "🚀 Optimize speed, battery, refresh rate & Private DNS",
        summary: "100% safe one-click tweaks without touching your photos, chats or files.",
        steps: &[
            "• Free RAM, clear temp caches and apply Gaming / Smooth / Battery Saver profiles.",
            "• Adjust screen refresh rate (60 / 90 / 120 / 144 Hz) and animation scale.",
            "• Enable Private DNS in 1 click (AdGuard ad-blocker, Cloudflare, Google) and inspect storage usage.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "logcat",
        badge: "TOOLS · LOGCAT",
        title: "🩺 Crash detector & live system logs (Logcat)",
        summary: "Technical diagnostics to see why an app crashes.",
        steps: &[
            "• Automatically highlights fatal exceptions, ANRs and crashes.",
            "• Filter by text/severity, copy lines or export to a '.log' file.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "",
        badge: "SHORTCUTS & THEMES",
        title: "Keyboard shortcuts, themes & language",
        summary: "Navigate faster and customize the look and language anytime.",
        steps: &[
            "• Press Ctrl+1..4 to switch between Processes, Performance, Device and Android Suite.",
            "• Press F5 to refresh immediately.",
            "• Switch language (🌐 EN / ES) or theme (Studio Dark, Aurora, Light) anytime in the top bar.",
        ],
    },
    // ==================== 3: TROUBLESHOOTING ====================
    GuideCard {
        category: 3,
        action_key: "",
        badge: "ISSUE · USB CABLE",
        title: "Phone not detected or says 'Authorize on screen'",
        summary: "Quick checks when plugging in the cable does nothing.",
        steps: &[
            "1. Unlock your phone and accept 'Allow USB debugging?' (check 'Always allow').",
            "2. Pull down the notification shade, tap the USB notification and switch from 'Charging' to 'File Transfer'.",
            "3. Try another cable or USB port: many cheap cables only charge and have no data wires.",
            "4. Click the '↻' refresh button in the top bar.",
        ],
    },
    GuideCard {
        category: 3,
        action_key: "",
        badge: "ISSUE · WI-FI / QR",
        title: "QR won't connect or clicks don't work in Screen Mirror",
        summary: "What to check if Wi-Fi pairing or touch input fails.",
        steps: &[
            "• Make sure both PC and phone are on the same Wi-Fi (avoid Guest Wi-Fi and mobile data).",
            "• If QR stays waiting after scanning, use '🔐 Pair 11+' with the 6-digit code.",
            "• If you see the screen on PC but clicks don't respond (Xiaomi/Redmi/POCO): enable 'USB debugging (Security settings)' in Developer options.",
        ],
    },
];

pub const GUIDE_CARDS_ES: &[GuideCard] = &[
    // ==================== 0: INICIO RÁPIDO ====================
    GuideCard {
        category: 0,
        action_key: "transfer",
        badge: "OPCIÓN 1 · MÁS FÁCIL (WI-FI)",
        title: "Conectar sin cable y sin configuraciones técnicas",
        summary: "Ideal para pasar fotos, videos, música, apps APK, enlaces y ver batería/temperatura al instante.",
        steps: &[
            "1. Conecta tu PC y tu teléfono a la misma red Wi-Fi.",
            "2. Abre la app 'Monitor Compañero' en tu teléfono Android.",
            "3. En este programa entra a '⇄ Transferir' (o pulsa el botón '➔ Ir a Transferir Wi-Fi' de arriba).",
            "4. Tu teléfono aparecerá solo en 1 segundo: pulsa '⚡ Conectar' (o escanea el QR con la cámara normal).",
            "5. ¡Listo! Ya puedes arrastrar archivos desde Windows hacia la ventana para enviarlos al móvil.",
        ],
    },
    GuideCard {
        category: 0,
        action_key: "",
        badge: "OPCIÓN 2 · CABLE USB",
        title: "Conectar por cable USB (pantalla 60 FPS y control total)",
        summary: "Recomendado si quieres ver y controlar la pantalla del móvil en tu PC, cerrar procesos u optimizarlo.",
        steps: &[
            "1. Activa 'Depuración por USB' una sola vez en tu teléfono (mira la pestaña '🔌 Más Conexiones' si no sabes cómo).",
            "2. Conecta el teléfono a la PC con un cable USB de datos (no solo de carga).",
            "3. Desbloquea el teléfono y elige 'Transferencia de archivos' si te pregunta el modo USB.",
            "4. Cuando salga '¿Permitir depuración por USB?', marca 'Permitir siempre' y toca 'Permitir'.",
            "5. En 2 segundos verás el estado en verde '● USB' arriba y todas las funciones estarán activas.",
        ],
    },
    GuideCard {
        category: 0,
        action_key: "qr",
        badge: "OPCIÓN 3 · QR RÁPIDO",
        title: "Conectar sin cable por Código QR (Android 11 o superior)",
        summary: "Obtén todas las funciones avanzadas (pantalla 60 FPS, procesos, optimizar) sin usar cable USB.",
        steps: &[
            "1. Conecta tu PC y tu teléfono al mismo Wi-Fi.",
            "2. Pulsa el botón '📷 Abrir QR ahora' en esta tarjeta o en la barra superior.",
            "3. En tu móvil ve a Ajustes → Opciones de desarrollador → activa 'Depuración inalámbrica' y entra.",
            "4. Toca 'Vincular dispositivo con código QR' y escanea el código de la pantalla.",
            "5. ¡Listo! Se conectará automáticamente sin escribir ninguna IP ni contraseña.",
        ],
    },
    // ==================== 1: MÁS CONEXIONES Y PREPARACIÓN POR MARCA ====================
    GuideCard {
        category: 1,
        action_key: "",
        badge: "PREPARACIÓN · 1 SOLA VEZ",
        title: "Cómo activar Opciones de Desarrollador y Depuración USB",
        summary: "Solo es necesario si vas a usar Cable USB, QR inalámbrico o Pantalla 60 FPS.",
        steps: &[
            "1. En tu teléfono abre 'Ajustes' → 'Acerca del teléfono' (en Samsung: 'Información de software'; en Tecno/Infinix: 'Mi teléfono').",
            "2. Toca 7 veces seguidas en 'Número de compilación' (en Xiaomi: 'Versión de MIUI / HyperOS') hasta ver '¡Ya eres desarrollador!'.",
            "3. Vuelve a Ajustes → Sistema (o Ajustes adicionales) → 'Opciones de desarrollador' y activa 'Depuración por USB'.",
            "• Xiaomi / Redmi / POCO: activa también 'Depuración USB (Ajustes de seguridad)' para poder hacer clic en la pantalla desde la PC.",
            "• Honor / Huawei: activa 'Permitir depuración ADB en modo solo carga' para evitar desconexiones.",
            "• Samsung (One UI 6+): si la opción aparece en gris, desactiva 'Bloqueador automático' en Ajustes → Seguridad y privacidad.",
            "• Tecno / Infinix / Itel: al conectar el cable elige siempre 'Transferencia de archivos'.",
        ],
    },
    GuideCard {
        category: 1,
        action_key: "pair11",
        badge: "MÉTODO · CÓDIGO 11+",
        title: "Conectar por Wi-Fi con código de 6 dígitos (sin cámara)",
        summary: "Úsalo si la cámara no lee el QR o si tu Wi-Fi no detecta el teléfono automáticamente.",
        steps: &[
            "1. Pulsa '🔐 Abrir Vincular 11+' aquí o en la barra superior.",
            "2. En el móvil entra a Opciones de desarrollador → Depuración inalámbrica → 'Vincular con código de vinculación'.",
            "3. Copia la dirección IP:Puerto y el código de 6 dígitos en la ventana del programa.",
            "4. Pulsa '⚡ Vincular y Conectar' y espera unos segundos.",
        ],
    },
    GuideCard {
        category: 1,
        action_key: "",
        badge: "MÉTODO · USB A WI-FI",
        title: "Pasar de cable USB a Wi-Fi en 1 clic (Android 8, 9 y 10+)",
        summary: "Funciona incluso en teléfonos antiguos que no tienen menú de Depuración inalámbrica.",
        steps: &[
            "1. Conecta primero el teléfono por cable USB hasta verlo en verde ('● USB').",
            "2. Pulsa el botón '📶 Wi-Fi USB' en la barra superior.",
            "3. Espera ~3 segundos a que reconecte por Wi-Fi y ya podrás desconectar el cable.",
        ],
    },
    // ==================== 2: QUÉ PUEDES HACER EN EL PROGRAMA ====================
    GuideCard {
        category: 2,
        action_key: "transfer",
        badge: "TRANSFERIR WI-FI",
        title: "⇄ Enviar y recibir archivos por Wi-Fi (PC ↔ Móvil)",
        summary: "Pasa fotos, videos, documentos y APKs a máxima velocidad sin cables.",
        steps: &[
            "• Arrastra y suelta cualquier archivo desde Windows sobre la ventana para enviarlo al teléfono.",
            "• Explora y descarga archivos o apps del móvil directo a tu carpeta 'Descargas\\MonitorTelefono'.",
            "• Incluye vista previa integrada de imágenes, textos y archivos comprimidos/APK.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "processes",
        badge: "PESTAÑA · PROCESOS",
        title: "Ver qué apps consumen más CPU y RAM (y cerrarlas sin riesgo)",
        summary: "Como el Administrador de Tareas de Windows, pero para tu teléfono Android.",
        steps: &[
            "• Ordena las aplicaciones por consumo de procesador (% CPU) o memoria (% RAM).",
            "• Filtra entre 'Solo Apps' o 'Sistema' y busca cualquier aplicación por su nombre.",
            "• Cierra apps pesadas con seguridad: el sistema protege automáticamente los servicios vitales de Android.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "performance",
        badge: "PESTAÑA · RENDIMIENTO",
        title: "Gráficas en vivo de CPU, GPU, RAM, Batería y Temperatura",
        summary: "Revisa la salud y el rendimiento de tu teléfono en tiempo real.",
        steps: &[
            "• Panel general con nota de salud, uso de CPU/GPU, memoria libre, potencia de carga en Watts y temperatura.",
            "• Mira cada núcleo del procesador, la carga gráfica y los FPS/Hz de pantalla.",
            "• Configura alertas en '🔔 Alertas' para que te avise si se calienta mucho o llega al % de carga deseado.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "device",
        badge: "PESTAÑA · DISPOSITIVO",
        title: "Ficha técnica completa y salud real de la batería",
        summary: "Consulta todos los detalles del hardware y sistema de tu teléfono.",
        steps: &[
            "• Muestra modelo exacto, procesador, pantalla (resolución y Hz), Android y parche de seguridad.",
            "• Muestra la capacidad original vs actual de tu batería y ciclos de carga.",
            "• Permite copiar o exportar un informe completo en texto.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "screen",
        badge: "HERRAMIENTAS · PANTALLA",
        title: "📱 Scrcpy 5.2 (GPU) · Escritorio Flex, Cámara, Audio y Portapapeles",
        summary: "Ve y controla tu teléfono con decodificación por GPU hasta 120 FPS.",
        steps: &[
            "• Scrcpy 5.2 usa decodificación por GPU (D3D11VA/auto) y perfiles USB/Wi-Fi adaptativos (hasta 120 FPS, H.264/H.265/AV1/VP9).",
            "• Lanza Escritorio Flex virtual (con Modo Escritorio v5.2 opcional) o abre cualquier app en ventana redimensionable desde la pestaña Apps.",
            "• Transmite la Cámara del móvil (linterna y zoom), Solo Audio o PC+Móvil (Android 13+), teclado/mando UHID y grabación MP4/OPUS segura ante rotación.",
            "• Copia y pega texto Unicode (tildes, emojis), abre enlaces en el móvil y guarda capturas PNG en 'Imágenes\\MonitorTelefono'.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "files",
        badge: "HERRAMIENTAS · ARCHIVOS",
        title: "📂 Explorador de archivos del teléfono por ADB",
        summary: "Navega por Descargas, Cámara, Imágenes, Música y carpetas del almacenamiento.",
        steps: &[
            "• Accesos rápidos a las carpetas principales en un solo clic.",
            "• Sube archivos desde tu PC, descarga carpetas completas o crea nuevas carpetas.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "apps",
        badge: "HERRAMIENTAS · APPS",
        title: "📦 Instalar, respaldar y administrar aplicaciones (APK / XAPK)",
        summary: "Compatible con APK normales y paquetes divididos modernos (.XAPK, .APKS, .APKM).",
        steps: &[
            "• Arrastra un archivo .apk o .xapk a la ventana para instalarlo automáticamente.",
            "• Haz copias de seguridad ('💾 Backup') de tus apps instaladas hacia tu PC.",
            "• Abre, deshabilita o desinstala aplicaciones cómodamente desde la lista.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "optimize",
        badge: "HERRAMIENTAS · OPTIMIZAR",
        title: "🚀 Optimizar velocidad, batería, Hz y bloqueador de anuncios",
        summary: "Mejoras seguras en 1 clic sin borrar tus fotos, chats ni archivos.",
        steps: &[
            "• Libera RAM, limpia cachés temporales y elige perfiles (Gaming, Fluido o Ahorro).",
            "• Cambia los Hz de pantalla (60 / 90 / 120 / 144 Hz) y la velocidad de animaciones.",
            "• Activa DNS Privado en 1 clic (AdGuard para reducir anuncios, Cloudflare o Google) y revisa qué carpetas ocupan más espacio.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "logcat",
        badge: "HERRAMIENTAS · LOGCAT",
        title: "🩺 Detector de fallos y cierres inesperados (Logcat)",
        summary: "Herramienta técnica para ver por qué se cierra una aplicación.",
        steps: &[
            "• Resalta automáticamente errores graves y cierres forzosos (crashes).",
            "• Permite filtrar por texto, copiar líneas o exportar el registro a un archivo '.log'.",
        ],
    },
    GuideCard {
        category: 2,
        action_key: "",
        badge: "ATAJOS Y TEMAS",
        title: "Atajos rápidos de teclado, temas e idioma",
        summary: "Muévete más rápido por el programa y cambia el estilo o idioma cuando quieras.",
        steps: &[
            "• Usa Ctrl+1..4 para cambiar entre Procesos, Rendimiento, Dispositivo y Suite Android.",
            "• Pulsa F5 para actualizar la lectura en cualquier momento.",
            "• Cambia el idioma (🌐 EN / ES) o tema (Studio Oscuro, Aurora, Claro) desde la barra superior.",
        ],
    },
    // ==================== 3: SOLUCIÓN DE PROBLEMAS ====================
    GuideCard {
        category: 3,
        action_key: "",
        badge: "PROBLEMA · CABLE USB",
        title: "El teléfono no aparece o dice 'Autorizar en pantalla'",
        summary: "Soluciones rápidas si conectas el cable y no pasa nada.",
        steps: &[
            "1. Revisa la pantalla del teléfono: desbloquéalo y acepta el aviso '¿Permitir depuración por USB?' marcando 'Permitir siempre'.",
            "2. Baja la barra de notificaciones del móvil, toca la notificación USB y cambia de 'Solo carga' a 'Transferencia de archivos'.",
            "3. Prueba otro cable o puerto USB: muchos cables baratos solo cargan y no transfieren datos.",
            "4. Pulsa el botón '↻' arriba en MonitorTelefono para volver a buscar.",
        ],
    },
    GuideCard {
        category: 3,
        action_key: "",
        badge: "PROBLEMA · WI-FI / QR",
        title: "El QR no conecta o no puedes hacer clic en la pantalla",
        summary: "Qué revisar si falla el Wi-Fi o el control táctil en Scrcpy.",
        steps: &[
            "• Asegúrate de que PC y teléfono estén en el mismo Wi-Fi (evita redes de 'Invitados' y datos móviles).",
            "• Si el QR se queda esperando tras escanearlo, usa '🔐 Vincular 11+' con el código de 6 dígitos.",
            "• Si ves la pantalla en tu PC pero no responde a los clics (Xiaomi/Redmi/POCO): activa 'Depuración USB (Ajustes de seguridad)' en Opciones de desarrollador.",
        ],
    },
];

pub fn filter_guide_indices(cards: &[GuideCard], category: u8, query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    cards
        .iter()
        .enumerate()
        .filter(|(_, c)| category >= 4 || c.category == category)
        .filter(|(_, c)| {
            q.is_empty()
                || c.badge.to_lowercase().contains(&q)
                || c.title.to_lowercase().contains(&q)
                || c.summary.to_lowercase().contains(&q)
                || c.steps.iter().any(|s| s.to_lowercase().contains(&q))
        })
        .map(|(i, _)| i)
        .collect()
}
