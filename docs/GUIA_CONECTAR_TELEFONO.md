# Guía paso a paso para conectar tu teléfono

<p>
  <a href="CONNECT_PHONE_GUIDE.md"><img src="https://img.shields.io/badge/Language-English-64748B?style=flat-square" alt="English" /></a>
  <a href="GUIA_CONECTAR_TELEFONO.md"><img src="https://img.shields.io/badge/Idioma-Espa%C3%B1ol-2563EB?style=flat-square" alt="Español" /></a>
</p>

> [!NOTE]
> **Modo 100% seguro:**
> - No necesitas instalar **ADB** ni **scrcpy** por separado: la app de escritorio extrae y verifica sus herramientas internas automáticamente al abrirse.
> - Ninguna función borra tus fotos, chats ni archivos personales.
> - Dentro del programa también puedes abrir la guía interactiva en cualquier momento desde el botón **Guía**.

---

## Opción rápida sin cables ni Opciones de Desarrollador

Si solo quieres **enviar o recibir archivos, fotos, videos, APKs, enlaces** y ver **batería/temperatura**:

1. Conecta tu PC y tu teléfono Android a la **misma red Wi-Fi**.
2. Abre la app **Monitor Compañero** en tu teléfono.
3. En la app de escritorio abre **⇄ Transferir (Wi-Fi)**.
4. Tu teléfono aparecerá automáticamente en ~1 segundo: haz clic en **Conectar** (o escanea el QR con la cámara normal).
5. ¡Listo! Arrastra archivos desde Windows sobre la ventana para enviarlos al teléfono.

---

## Parte 1: Cómo conectar por ADB (control completo)

### Paso 1 — Activar «Opciones de desarrollador» y «Depuración USB»

1. Abre los **Ajustes** de tu teléfono Android y entra en **Acerca del teléfono**:
   - *Samsung:* **Información de software**
   - *Tecno / Infinix:* **Mi teléfono**
2. Toca **7 veces seguidas** sobre el número de compilación:
   - **Xiaomi / Redmi / POCO:** *Versión de MIUI* o *Versión del SO (HyperOS)*.
   - **Honor / Huawei (MagicOS / EMUI):** *Número de compilación*.
   - **Tecno / Infinix / Itel (HiOS / XOS):** *Número de compilación*.
   - **Samsung / Motorola / Realme / OPPO / Vivo / Pixel:** *Número de compilación*.
3. Ingresa tu PIN o patrón si lo solicita hasta ver el mensaje **«¡Ya eres desarrollador!»**.
4. Ve a **Ajustes → Sistema** (o *Ajustes adicionales*) **→ Opciones de desarrollador** y activa **Depuración por USB**.

#### Ajustes recomendados según tu marca

| Marca | Ajuste adicional |
| :--- | :--- |
| **Xiaomi / Redmi / POCO** | Activa también *Depuración USB (Ajustes de seguridad)* para permitir control con ratón en scrcpy, cambio de Hz e instalación inteligente. |
| **Honor / Huawei** | Activa *Permitir depuración ADB en modo solo carga*. |
| **Tecno / Infinix** | Al conectar por USB selecciona siempre *Transferencia de archivos*. |
| **Samsung (One UI 6+)** | Si *Depuración USB* aparece en gris, desactiva *Bloqueador automático (Auto Blocker)* en **Ajustes → Seguridad y privacidad**. |

---

### Paso 2 — Elige uno de los 4 métodos de conexión ADB

#### Método A: Conexión rápida por código QR *(sin cables · Android 11+)*
1. Conecta tu PC y tu teléfono a la misma red Wi-Fi.
2. En la barra superior de la app de escritorio pulsa **Conectar QR**.
3. En el teléfono ve a **Opciones de desarrollador → Depuración inalámbrica** (actívala) y toca **Vincular dispositivo con código QR**.
4. Escanea el código QR mostrado en pantalla: el programa detectará el teléfono por mDNS, lo vinculará y empezará a graficar automáticamente.

#### Método B: Por cable USB *(máxima estabilidad y cero latencia)*
1. Conecta el teléfono a la PC con un **cable USB de datos** (no solo de carga).
2. Elige **Transferencia de archivos (MTP)** si el teléfono pregunta el modo USB.
3. En la ventana *«¿Permitir depuración por USB?»*, marca **Permitir siempre desde esta computadora** y toca **Permitir**.

#### Método C: Vincular con código de 6 dígitos *(Android 11+ sin cable)*
1. Pulsa **Vincular 11+** en la barra superior.
2. En el teléfono entra a **Depuración inalámbrica → Vincular dispositivo con código de vinculación**.
3. Escribe la `IP:Puerto` emergente y el código de 6 dígitos, luego pulsa **Vincular y Conectar**.

#### Método D: Pasar de cable USB a Wi-Fi en 1 clic *(puerto 5555 · Android 8 a 15)*
1. Conecta primero el teléfono por cable USB.
2. Haz clic en **Wi-Fi USB** en la barra superior.
3. En ~3 segundos quedará enlazado por Wi-Fi y podrás retirar el cable. Para reconectar otro día, escribe su IP y pulsa **Conectar IP**.

---

## Parte 2: Qué hace cada pestaña y función

1. **Barra superior y alertas inteligentes**
   - Selector de **Dispositivo** y botón de recarga (`↻`) para cambiar entre teléfonos conectados.
   - **Alertas:** avisos automáticos si la temperatura supera tu límite (38–45 °C) o cuando la batería alcanza el nivel deseado (80–100%).
   - Frecuencia de actualización (`1s / 2.5s / 3s`), selector de **Tema** (*Clásico / Oscuro / Claro*) y cambio de idioma (**ES / EN**).
2. **Procesos**
   - Lista en vivo de procesos activos con `% CPU`, `% RAM`, `PID` y nombres amigables multi-marca.
   - Detención individual o por lotes protegiendo launchers y servicios críticos.
3. **Rendimiento**
   - Vista Bento con Salud/100, CPU+GPU, RAM, Batería, Temperatura, Red y Disco.
   - Curvas detalladas de CPU (total, kernel y por núcleo en MHz), GPU/FPS VSYNC, RAM/Swap/ZRAM, potencia de batería en Watts y tráfico de red con exportación a CSV.
4. **Dispositivo**
   - Ficha técnica completa: nombre comercial, capa OEM, SoC, GPU OpenGL, resolución/DPI/HDR, capacidad real retenida de batería en mAh, ciclos, parche de seguridad, SELinux y exportación de reporte.
5. **Herramientas**
   - **Pantalla:** Ventana **scrcpy 5.2** acelerada por GPU (hasta 120 FPS, H.264/H.265/AV1/VP9) con control de ratón/teclado/UHID, Escritorio Flex virtual, modos Cámara y Solo Audio, grabación MP4/OPUS segura ante rotación (`Videos\MonitorTelefono`), vista previa interactiva y capturas locales en `Pictures\MonitorTelefono`.
   - **Archivos + Drag & Drop:** Explorador de `/sdcard` para subir, descargar y crear carpetas, o arrastrar archivos desde Windows directamente sobre la ventana.
   - **Aplicaciones + Instalación inteligente APK:** Inventario de apps usuario y sistema, backup del `.APK`, abrir, congelar/habilitar y desinstalar con doble confirmación.
     - *Activada*: arrastrar un `.APK` lo instala con auto-permisos (`-r -d -g`).
     - *Desactivada*: arrastrar un `.APK` solo lo copia como archivo al teléfono.
   - **Logcat / Crashes:** Lector de fallos críticos (`FATAL EXCEPTION` / `ANR`), auto-refresco, filtro por nivel/texto, copia en 1 clic y exportación a `.log`.
   - **Optimización:** Perfiles *Gaming / Fluido / Ahorro*, limpieza segura de RAM y caché, selector universal 60/90/120/144 Hz, escala de resolución, DNS privado (AdGuard / Cloudflare / Google), modo Doze, Standby Buckets e inspector de espacio por carpetas.

---

[← Volver al README en español](../README.es.md)
