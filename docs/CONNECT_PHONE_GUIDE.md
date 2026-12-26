# Step-by-step phone connection guide

<p>
  <a href="CONNECT_PHONE_GUIDE.md"><img src="https://img.shields.io/badge/Language-English-2563EB?style=flat-square" alt="English" /></a>
  <a href="GUIA_CONECTAR_TELEFONO.md"><img src="https://img.shields.io/badge/Idioma-Espa%C3%B1ol-64748B?style=flat-square" alt="Español" /></a>
</p>

> [!NOTE]
> **100% safe mode:**
> - You don't need to install **ADB** or **scrcpy** separately: the desktop app automatically extracts and verifies its bundled internal tools on startup.
> - No feature deletes your photos, chats, or personal files.
> - Inside the app you can also open the interactive guide at any time using the **Guide** button.

---

## Quick option without cables or Developer Options

If you only want to **send or receive files, photos, videos, APKs, and links**, and view **battery/temperature**:

1. Connect your PC and your Android phone to the **same Wi-Fi network**.
2. Open the **Monitor Compañero** app on your phone.
3. On the desktop app, open **⇄ Transfer (Wi-Fi)**.
4. Your phone will appear automatically in ~1 second: click **Connect** (or scan the QR code with your normal camera).
5. Done! Drag and drop files from Windows onto the window to send them to your phone.

---

## Part 1: How to connect via ADB (full control)

### Step 1 — Enable "Developer options" and "USB debugging"

1. Open **Settings** on your Android phone and go to **About phone**:
   - *Samsung:* **Software information**
   - *Tecno / Infinix:* **My Phone**
2. Tap the build number **7 times in a row**:
   - **Xiaomi / Redmi / POCO:** *MIUI version* or *OS version (HyperOS)*.
   - **Honor / Huawei (MagicOS / EMUI):** *Build number*.
   - **Tecno / Infinix / Itel (HiOS / XOS):** *Build number*.
   - **Samsung / Motorola / Realme / OPPO / Vivo / Pixel:** *Build number*.
3. Enter your PIN or pattern if prompted until you see **"You are now a developer!"**.
4. Go to **Settings → System** (or *Additional settings*) **→ Developer options** and enable **USB debugging**.

#### Recommended settings by brand

| Brand | Additional setting |
| :--- | :--- |
| **Xiaomi / Redmi / POCO** | Also enable *USB debugging (Security settings)* to allow mouse control in scrcpy, Hz switching, and smart APK installation. |
| **Honor / Huawei** | Enable *Allow ADB debugging in charge only mode*. |
| **Tecno / Infinix** | When connecting via USB, always select *File transfer*. |
| **Samsung (One UI 6+)** | If *USB debugging* is grayed out, disable *Auto Blocker* in **Settings → Security and privacy**. |

---

### Step 2 — Choose one of the 4 ADB connection methods

#### Method A: Quick connection via QR code *(wireless · Android 11+)*
1. Connect your PC and phone to the same Wi-Fi network.
2. On the desktop app's top bar, click **Connect QR**.
3. On your phone, go to **Developer options → Wireless debugging** (turn it on) and tap **Pair device with QR code**.
4. Scan the QR code shown on screen: the app will discover the phone via mDNS, pair it, and start graphing automatically.

#### Method B: Via USB cable *(maximum stability and zero latency)*
1. Connect the phone to the PC using a **USB data cable** (not charge-only).
2. Choose **File transfer (MTP)** if the phone asks for the USB mode.
3. In the *"Allow USB debugging?"* prompt, check **Always allow from this computer** and tap **Allow**.

#### Method C: Pair with a 6-digit code *(Android 11+ wireless)*
1. Click **Pair 11+** on the top bar.
2. On your phone, go to **Wireless debugging → Pair device with pairing code**.
3. Enter the pop-up `IP:Port` and the 6-digit code, then click **Pair & Connect**.

#### Method D: Switch from USB cable to Wi-Fi in 1 click *(port 5555 · Android 8 to 15)*
1. Connect the phone via USB cable first.
2. Click **USB Wi-Fi** on the top bar.
3. In ~3 seconds it will be linked over Wi-Fi and you can unplug the cable. To reconnect another day, enter its IP and click **Connect IP**.

---

## Part 2: What each tab and feature does

1. **Top bar and smart alerts**
   - **Device** selector and reload button (`↻`) to switch between connected phones.
   - **Alerts:** automatic notifications when temperature exceeds your threshold (38–45 °C) or when battery reaches your target level (80–100%).
   - Refresh interval (`1s / 2.5s / 3s`), **Theme** switcher (*Studio Dark / Studio Aurora / Studio Light*), and language toggle (**EN / ES**).
2. **Processes**
   - Live list of active processes with `% CPU`, `% RAM`, `PID`, and friendly multi-brand names.
   - Single or batch stopping while protecting launchers and critical system services.
3. **Performance**
   - Bento view with Health/100, CPU+GPU, RAM, Battery, Temperature, Network, and Disk.
   - Detailed curves for CPU (total, kernel, and per-core MHz), GPU/FPS VSYNC, RAM/Swap/ZRAM, battery power in Watts, and network traffic with CSV export.
4. **Device**
   - Complete spec sheet: commercial model name, OEM skin, SoC, OpenGL GPU, resolution/DPI/HDR, estimated retained battery capacity in mAh, cycles, security patch, SELinux status, and report export.
5. **Tools**
   - **Screen:** **scrcpy 5.2** GPU-accelerated window (up to 120 FPS, H.264/H.265/AV1/VP9) with mouse/keyboard/UHID control, Flex Virtual Desktop, Camera & Audio-Only modes, rotation-safe MP4/OPUS recording (`Videos\MonitorTelefono`), interactive preview, and local screenshots in `Pictures\MonitorTelefono`.
   - **Files + Drag & Drop:** `/sdcard` explorer to upload, download, and create folders, or drag files directly from Windows onto the window.
   - **Apps + Smart APK install:** Inventory of user and system apps, `.APK` backup, open, freeze/enable, and uninstall with double confirmation.
     - *Enabled*: dragging an `.APK` installs it with auto-permissions (`-r -d -g`).
     - *Disabled*: dragging an `.APK` only copies it as a file to the phone.
   - **Logcat / Crashes:** Critical crash viewer (`FATAL EXCEPTION` / `ANR`), auto-refresh, level/text filtering, 1-click copy, and `.log` export.
   - **Optimization:** *Gaming / Smooth / Power Saver* profiles, safe RAM and cache cleanup, universal 60/90/120/144 Hz selector, resolution scaling, private DNS (AdGuard / Cloudflare / Google), Doze mode, Standby Buckets, and folder storage inspector.

---

[← Back to main README](../README.md)
