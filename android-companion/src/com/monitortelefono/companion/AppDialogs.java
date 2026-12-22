package com.monitortelefono.companion;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageManager;
import android.os.Handler;
import android.os.Looper;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.Toast;

import java.io.File;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Locale;

/**
 * Clean, themed, user-friendly dialogs for Monitor Companion Beta 0.5.0.
 * Offloads heavy work (like listing installed APKs) to background threads to prevent UI jank.
 */
public final class AppDialogs {

    public interface OnThemeSelected {
        void onSelected(int themeMode);
    }

    public interface OnPcConnected {
        void onResult(boolean ok, String message);
    }

    public interface OnCopyAction {
        void onCopy(String label, String value, String toastMsg);
    }

    private AppDialogs() {}

    public static void showQuickGuideDialog(Activity act, int themeMode, Runnable onOpenTransfer) {
        String ip = MonitorForegroundService.getWifiIpv4();
        String webLine = (ip == null || ip.isEmpty())
                ? I18n.tr("Connect to Wi-Fi to get your address", "Conéctate a Wi-Fi para ver tu dirección")
                : ("http://" + ip + ":" + TransferStore.PHONE_HTTP_PORT);
        String pin = TransferStore.getOrCreatePin(act);

        String body = I18n.tr(
                "Connect your phone to your PC in 3 easy steps — no cables or developer mode needed:\n\n"
                        + "1️⃣  Connect both your PC and phone to the SAME Wi-Fi network.\n\n"
                        + "2️⃣  Open Phone Task Manager on your PC and go to the Transfer tab (or press Simple Connection).\n\n"
                        + "3️⃣  Open the Transfer tab here and tap ⚡ Connect on your PC.\n\n"
                        + "💡 Bonus (Browser Mode): You can also open this address in any PC browser to drag & drop files:\n"
                        + webLine + "  (PIN: " + pin + ")",
                "Conecta tu teléfono a tu PC en 3 pasos fáciles — sin cables ni modo desarrollador:\n\n"
                        + "1️⃣  Conecta tu PC y tu teléfono a la MISMA red Wi-Fi.\n\n"
                        + "2️⃣  Abre MonitorTelefono en tu PC y entra en Transferir (o Conexión Simple).\n\n"
                        + "3️⃣  Abre la pestaña Transferir aquí y toca ⚡ Conectar junto a tu PC.\n\n"
                        + "💡 Extra (Modo Navegador): También puedes abrir esta dirección en cualquier navegador de tu PC para arrastrar archivos:\n"
                        + webLine + "  (PIN: " + pin + ")"
        );

        new AlertDialog.Builder(act, ThemeManager.dialogTheme(themeMode))
                .setTitle(I18n.tr("❓ Quick Start Guide", "❓ Guía Rápida de Uso"))
                .setMessage(body)
                .setPositiveButton(I18n.tr("⇄ Go to Transfer", "⇄ Ir a Transferir"), (d, w) -> {
                    if (onOpenTransfer != null) onOpenTransfer.run();
                })
                .setNegativeButton(I18n.tr("Got it", "Entendido"), null)
                .show();
    }

    public static void showLanguageDialog(Activity act, int themeMode) {
        final String[] options = new String[]{
                "🌐 English",
                "🌐 Español",
                I18n.tr("📱 Follow phone language", "📱 Idioma del teléfono")
        };
        final String[] codes = new String[]{"en", "es", "auto"};
        String cur = I18n.getLanguageMode(act);
        int checked = "en".equals(cur) ? 0 : "es".equals(cur) ? 1 : 2;

        new AlertDialog.Builder(act, ThemeManager.dialogTheme(themeMode))
                .setTitle(I18n.tr("Language / Idioma", "Idioma / Language"))
                .setSingleChoiceItems(options, checked, (dialog, which) -> {
                    I18n.setLanguage(act, codes[which]);
                    dialog.dismiss();
                    act.recreate();
                })
                .setNegativeButton(I18n.tr("Cancel", "Cancelar"), null)
                .show();
    }

    public static void showThemeDialog(Activity act, int currentTheme, OnThemeSelected cb) {
        final String[] options = new String[]{
                I18n.tr("✨ Studio Dark (Modern)", "✨ Studio Oscuro (Moderno)"),
                I18n.tr("🌙 OLED Black (Battery saver)", "🌙 OLED Negro (Ahorro batería)"),
                I18n.tr("☀ Clean Light (Daytime)", "☀ Claro Día (Limpio)"),
                I18n.tr("🌌 Aurora (Cosmic)", "🌌 Aurora (Cósmico)")
        };

        new AlertDialog.Builder(act, ThemeManager.dialogTheme(currentTheme))
                .setTitle(I18n.tr("Choose Visual Theme", "Elegir Tema Visual"))
                .setSingleChoiceItems(options, currentTheme, (dialog, which) -> {
                    dialog.dismiss();
                    if (cb != null) cb.onSelected(which);
                })
                .setNegativeButton(I18n.tr("Cancel", "Cancelar"), null)
                .show();
    }

    public static void showManualPcConnectDialog(Activity act, int themeMode, OnPcConnected cb) {
        LinearLayout box = new LinearLayout(act);
        box.setOrientation(LinearLayout.VERTICAL);
        int pad = (int) (20 * act.getResources().getDisplayMetrics().density);
        box.setPadding(pad, pad / 2, pad, pad / 2);

        EditText etIp = new EditText(act);
        etIp.setHint(I18n.tr("PC IP address (e.g. 192.168.1.25)", "IP de tu PC (ej. 192.168.1.25)"));
        etIp.setText(TransferStore.getLastSavedPcIp(act));
        etIp.setSingleLine(true);
        box.addView(etIp);

        EditText etPin = new EditText(act);
        etPin.setHint(I18n.tr("4-digit PC PIN (optional)", "PIN de 4 dígitos de la PC (opcional)"));
        etPin.setSingleLine(true);
        box.addView(etPin);

        new AlertDialog.Builder(act, ThemeManager.dialogTheme(themeMode))
                .setTitle(I18n.tr("Connect to PC by IP", "Conectar a PC por IP"))
                .setMessage(I18n.tr(
                        "Enter the IP address shown in Phone Task Manager on your PC:",
                        "Escribe la IP que muestra MonitorTelefono en tu PC:"
                ))
                .setView(box)
                .setPositiveButton(I18n.tr("⚡ Connect", "⚡ Conectar"), (d, w) -> {
                    String raw = etIp.getText().toString().trim();
                    String ip = raw;
                    int port = TransferStore.PC_HTTP_PORT;
                    if (raw.contains(":")) {
                        String[] parts = raw.split(":", 2);
                        ip = parts[0].trim();
                        if (parts.length > 1 && !parts[1].trim().isEmpty()) {
                            try {
                                int parsed = Integer.parseInt(parts[1].trim());
                                if (parsed > 0 && parsed <= 65535) port = parsed;
                            } catch (Exception ignored) {
                            }
                        }
                    }
                    if (ip.isEmpty()) {
                        Toast.makeText(act, I18n.tr("Please enter a valid PC IP address", "Escribe una IP de PC válida"), Toast.LENGTH_SHORT).show();
                        return;
                    }
                    String pin = etPin.getText().toString().trim();
                    Toast.makeText(act, I18n.tr("⚡ Connecting to ", "⚡ Conectando a ") + ip + "...", Toast.LENGTH_SHORT).show();
                    CompanionLanServer.getInstance(act).pairWithPcAsync(ip, port, pin, "PC Windows", (ok, msg) -> {
                        if (cb != null) cb.onResult(ok, msg);
                    });
                })
                .setNegativeButton(I18n.tr("Cancel", "Cancelar"), null)
                .show();
    }

    public static void showReceiveGuideDialog(
            Activity act,
            int themeMode,
            Runnable onOpenDownloads,
            OnCopyAction onCopy
    ) {
        String ip = MonitorForegroundService.getWifiIpv4();
        boolean hasIp = ip != null && !ip.isEmpty();
        String webUrl = hasIp
                ? ("http://" + ip + ":" + TransferStore.PHONE_HTTP_PORT)
                : I18n.tr("Connect to Wi-Fi first", "Conéctate al Wi-Fi primero");

        String msg = TransferStore.isPcConnected()
                ? I18n.tr(
                        "✅ Connected to " + TransferStore.getPairedPcName()
                                + ".\n\nDrag files into Phone Task Manager on your PC and they will save directly to:\nDownloads / MonitorCompanero\n\nOr open in any PC browser:\n" + webUrl,
                        "✅ Conectado a " + TransferStore.getPairedPcName()
                                + ".\n\nArrastra archivos en MonitorTelefono en tu PC y se guardarán directo en:\nDescargas / MonitorCompanero\n\nO abre en cualquier navegador:\n" + webUrl
                )
                : I18n.tr(
                        "Your phone is ready to receive files over Wi-Fi:\n\n1. Open Phone Task Manager on your PC and click Transfer.\n2. Or open this address in any PC browser:\n" + webUrl,
                        "Tu teléfono ya está listo para recibir archivos por Wi-Fi:\n\n1. Abre MonitorTelefono en tu PC y entra en Transferir.\n2. O abre esta dirección en cualquier navegador de tu PC:\n" + webUrl
                );

        new AlertDialog.Builder(act, ThemeManager.dialogTheme(themeMode))
                .setTitle(I18n.tr("↓ Receive Files from PC", "↓ Recibir Archivos desde PC"))
                .setMessage(msg)
                .setPositiveButton(I18n.tr("📂 Open Downloads", "📂 Ver recibidos"), (d, w) -> {
                    if (onOpenDownloads != null) onOpenDownloads.run();
                })
                .setNeutralButton(I18n.tr("📋 Copy Web Link", "📋 Copiar enlace Web"), (d, w) -> {
                    if (hasIp && onCopy != null) {
                        onCopy.onCopy("Web PC", webUrl, I18n.tr("Copied: ", "Copiado: ") + webUrl);
                    } else {
                        Toast.makeText(act, webUrl, Toast.LENGTH_SHORT).show();
                    }
                })
                .setNegativeButton(I18n.tr("Close", "Cerrar"), null)
                .show();
    }

    public static void showInstalledAppsApkPickerAsync(Activity act, int themeMode, Runnable onSent) {
        Toast.makeText(act, I18n.tr("Loading installed apps...", "Cargando apps instaladas..."), Toast.LENGTH_SHORT).show();
        Handler mainHandler = new Handler(Looper.getMainLooper());
        new Thread(() -> {
            PackageManager pm = act.getPackageManager();
            List<ApplicationInfo> all;
            try {
                all = pm.getInstalledApplications(0);
            } catch (Exception e) {
                all = Collections.emptyList();
            }

            List<ApplicationInfo> userApps = new ArrayList<>();
            for (ApplicationInfo ai : all) {
                if ((ai.flags & ApplicationInfo.FLAG_SYSTEM) != 0) continue;
                if (ai.sourceDir != null && new File(ai.sourceDir).exists()) {
                    userApps.add(ai);
                }
            }
            Collections.sort(userApps, (a, b) -> {
                String la = pm.getApplicationLabel(a).toString();
                String lb = pm.getApplicationLabel(b).toString();
                return la.compareToIgnoreCase(lb);
            });

            final List<ApplicationInfo> finalApps = userApps;
            final String[] labels = new String[finalApps.size()];
            for (int i = 0; i < finalApps.size(); i++) {
                ApplicationInfo ai = finalApps.get(i);
                long sz = new File(ai.sourceDir).length();
                labels[i] = pm.getApplicationLabel(ai) + " (" + TransferStore.formatSize(sz) + ")";
            }

            mainHandler.post(() -> {
                if (act.isFinishing() || act.isDestroyed()) return;
                if (finalApps.isEmpty()) {
                    Toast.makeText(act, I18n.tr("No user apps found to share.", "No se encontraron apps de usuario para enviar."), Toast.LENGTH_SHORT).show();
                    return;
                }
                final boolean[] checked = new boolean[finalApps.size()];
                new AlertDialog.Builder(act, ThemeManager.dialogTheme(themeMode))
                        .setTitle(I18n.tr("📦 Send Installed Apps (APK)", "📦 Enviar Apps Instaladas (APK)"))
                        .setMultiChoiceItems(labels, checked, (d, which, isChecked) -> checked[which] = isChecked)
                        .setPositiveButton(I18n.tr("↑ Send to PC", "↑ Enviar a PC"), (d, w) -> {
                            List<File> files = new ArrayList<>();
                            List<String> names = new ArrayList<>();
                            for (int i = 0; i < finalApps.size(); i++) {
                                if (!checked[i]) continue;
                                ApplicationInfo ai = finalApps.get(i);
                                String safe = pm.getApplicationLabel(ai).toString().replaceAll("[^a-zA-Z0-9._-]", "_");
                                if (safe.isEmpty()) safe = ai.packageName;
                                files.add(new File(ai.sourceDir));
                                names.add(safe + ".apk");
                            }
                            if (!files.isEmpty()) {
                                CompanionLanServer.getInstance(act).sendLocalFilesToPcAsync(files, names, "APK");
                                Toast.makeText(
                                        act,
                                        String.format(
                                                Locale.getDefault(),
                                                I18n.tr("↑ Sending %d APK(s) to PC...", "↑ Enviando %d APK(s) a la PC..."),
                                                files.size()
                                        ),
                                        Toast.LENGTH_SHORT
                                ).show();
                                if (onSent != null) onSent.run();
                            }
                        })
                        .setNegativeButton(I18n.tr("Cancel", "Cancelar"), null)
                        .show();
            });
        }, "ApkListLoader").start();
    }
}
