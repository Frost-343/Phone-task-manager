package com.monitortelefono.companion;

import android.Manifest;
import android.app.ActivityManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.content.pm.ServiceInfo;
import android.graphics.Color;
import android.os.BatteryManager;
import android.os.Build;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;

import java.net.Inet4Address;
import java.net.InetAddress;
import java.net.NetworkInterface;
import java.util.Collections;
import java.util.Locale;

public class MonitorForegroundService extends Service {

    public static final String ACTION_STOP_SERVICE = "com.monitortelefono.companion.STOP_BG_SERVICE";
    public static final String ACTION_PC_HEARTBEAT = "com.monitortelefono.companion.PC_HEARTBEAT";
    public static final String ACTION_STATE_UPDATED = "com.monitortelefono.companion.BG_STATE_UPDATED";

    public static final String CHANNEL_ONGOING = "monitor_ongoing_telemetry";
    public static final String CHANNEL_ALERTS = "pc_connection_alerts";
    public static final String CHANNEL_BATTERY_GUARD = "battery_guard_alerts";

    public static final int NOTIF_ID_ONGOING = 1100;
    public static final int NOTIF_ID_PC_ALERT = 1001;
    public static final int NOTIF_ID_BAT_ALERT = 1002;

    private static final long HEARTBEAT_TIMEOUT_MS = 7500L;

    private final Handler handler = new Handler(Looper.getMainLooper());
    private SharedPreferences prefs;
    private long lastHeartbeatMs = 0L;
    private String lastPcName = "";
    private String lastPcTransport = "";
    private boolean pcConnected = false;
    private long lastBatAlertMs = 0L;
    private long lastTempAlertMs = 0L;

    private final BroadcastReceiver heartbeatReceiver = new BroadcastReceiver() {
        @Override
        public void onReceive(Context context, Intent intent) {
            if (!ACTION_PC_HEARTBEAT.equals(intent.getAction())) {
                return;
            }
            lastHeartbeatMs = System.currentTimeMillis();
            String pc = intent.getStringExtra("pc");
            String via = intent.getStringExtra("transport");
            lastPcName = (pc != null && !pc.isEmpty()) ? pc : "PC";
            lastPcTransport = (via != null && !via.isEmpty()) ? via : "ADB";

            prefs.edit()
                    .putLong("last_hb_ms", lastHeartbeatMs)
                    .putString("last_pc_name", lastPcName)
                    .putString("last_pc_via", lastPcTransport)
                    .apply();

            if (!pcConnected) {
                pcConnected = true;
                sendAlertNotification(
                        NOTIF_ID_PC_ALERT,
                        CHANNEL_ALERTS,
                        I18n.tr("PC connected", "PC conectada"),
                        String.format(Locale.getDefault(), I18n.tr("Connected to %s (%s)", "Conectado a %s (%s)"), lastPcName, lastPcTransport),
                        "#2EE59D"
                );
            }
            updateOngoingNotification();
            MonitorAppWidget.updateAllWidgets(context);
        }
    };

    private final Runnable ticker = new Runnable() {
        @Override
        public void run() {
            checkHeartbeatTimeout();
            updateOngoingNotification();
            handler.postDelayed(this, 4000L);
        }
    };

    @Override
    public void onCreate() {
        super.onCreate();
        prefs = getSharedPreferences(MainActivity.PREFS_NAME, MODE_PRIVATE);
        lastHeartbeatMs = prefs.getLong("last_hb_ms", 0L);
        lastPcName = prefs.getString("last_pc_name", "");
        lastPcTransport = prefs.getString("last_pc_via", "");
        pcConnected = lastHeartbeatMs > 0 && (System.currentTimeMillis() - lastHeartbeatMs) <= HEARTBEAT_TIMEOUT_MS;

        ensureChannels();
        Notification initial = buildOngoingNotification(I18n.tr("Starting telemetry in the background...", "Iniciando telemetría en segundo plano..."));
        try {
            if (Build.VERSION.SDK_INT >= 34) {
                startForeground(NOTIF_ID_ONGOING, initial, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE);
            } else {
                startForeground(NOTIF_ID_ONGOING, initial);
            }
        } catch (Exception ignored) {
        }

        IntentFilter filter = new IntentFilter(ACTION_PC_HEARTBEAT);
        if (Build.VERSION.SDK_INT >= 33) {
            registerReceiver(heartbeatReceiver, filter, Context.RECEIVER_EXPORTED);
        } else {
            registerReceiver(heartbeatReceiver, filter);
        }
        CompanionLanServer.getInstance(this).ensureStarted();
        handler.post(ticker);
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        if (intent != null && ACTION_STOP_SERVICE.equals(intent.getAction())) {
            prefs.edit().putBoolean(MainActivity.PREF_BG_SERVICE, false).apply();
            sendBroadcast(new Intent(ACTION_STATE_UPDATED).setPackage(getPackageName()));
            stopForeground(true);
            stopSelf();
            return START_NOT_STICKY;
        }
        updateOngoingNotification();
        return START_STICKY;
    }

    @Override
    public void onDestroy() {
        super.onDestroy();
        handler.removeCallbacks(ticker);
        try {
            unregisterReceiver(heartbeatReceiver);
        } catch (Exception ignored) {
        }
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }

    private void checkHeartbeatTimeout() {
        if (pcConnected && (System.currentTimeMillis() - lastHeartbeatMs) > HEARTBEAT_TIMEOUT_MS) {
            pcConnected = false;
            sendAlertNotification(
                    NOTIF_ID_PC_ALERT,
                    CHANNEL_ALERTS,
                    I18n.tr("PC disconnected", "PC desconectada"),
                    String.format(Locale.getDefault(), I18n.tr("Lost connection with %s", "Se perdió la conexión con %s"), lastPcName.isEmpty() ? "PC" : lastPcName),
                    "#FF5C7C"
            );
            MonitorAppWidget.updateAllWidgets(this);
        }
    }

    private void updateOngoingNotification() {
        int pct = 0;
        float tempC = 0.0f;
        int voltageMv = 4000;
        boolean charging = false;

        Intent bat = registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
        if (bat != null) {
            int lvl = bat.getIntExtra(BatteryManager.EXTRA_LEVEL, 0);
            int sc = bat.getIntExtra(BatteryManager.EXTRA_SCALE, 100);
            pct = sc > 0 ? (lvl * 100) / sc : 0;
            tempC = bat.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0) / 10.0f;
            voltageMv = bat.getIntExtra(BatteryManager.EXTRA_VOLTAGE, 4000);
            int st = bat.getIntExtra(BatteryManager.EXTRA_STATUS, -1);
            int plugged = bat.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0);
            charging = (st == BatteryManager.BATTERY_STATUS_CHARGING
                    || (st == BatteryManager.BATTERY_STATUS_FULL && plugged != 0));
        }

        long curRaw = 0L;
        long counterUah = 0L;
        BatteryManager bm = (BatteryManager) getSystemService(BATTERY_SERVICE);
        if (bm != null) {
            curRaw = bm.getLongProperty(BatteryManager.BATTERY_PROPERTY_CURRENT_NOW);
            counterUah = bm.getLongProperty(BatteryManager.BATTERY_PROPERTY_CHARGE_COUNTER);
        }

        String[] pParts = NativeCore.safeComputeBatteryPowerSummary(curRaw, voltageMv, charging, counterUah, pct, 0).split("\\|", -1);
        String wattsTxt = pParts.length > 0 ? pParts[0] : "0.0 W";

        TelemetryHistoryStore.recordSample(pct, tempC, wattsTxt, charging);
        checkBatteryAndThermalGuards(pct, charging, tempC);
        MonitorAppWidget.updateAllWidgets(this);

        long availMb = 0L;
        ActivityManager am = (ActivityManager) getSystemService(ACTIVITY_SERVICE);
        if (am != null) {
            ActivityManager.MemoryInfo mi = new ActivityManager.MemoryInfo();
            am.getMemoryInfo(mi);
            availMb = mi.availMem / (1024L * 1024L);
        }

        String ip = getWifiIpv4();
        String ipPart = ip.isEmpty() ? I18n.tr("No Wi-Fi", "Sin Wi-Fi") : ip;
        String summary = String.format(
                Locale.getDefault(),
                I18n.tr("🔋 %d%% (%s · %.1f °C) · RAM %d MB free · %s", "🔋 %d%% (%s · %.1f °C) · RAM %d MB libres · %s"),
                pct,
                wattsTxt,
                tempC,
                availMb,
                ipPart
        );

        NotificationManager nm = (NotificationManager) getSystemService(NOTIFICATION_SERVICE);
        if (nm != null && canPostNotifications()) {
            nm.notify(NOTIF_ID_ONGOING, buildOngoingNotification(summary));
        }
    }

    private void checkBatteryAndThermalGuards(int pct, boolean charging, float tempC) {
        long now = System.currentTimeMillis();
        int targetPct = prefs.getInt(MainActivity.PREF_BAT_LIMIT_PCT, 0);
        if (charging && targetPct > 0 && pct >= targetPct && (now - lastBatAlertMs) > 600_000L) {
            lastBatAlertMs = now;
            sendAlertNotification(
                    NOTIF_ID_BAT_ALERT,
                    CHANNEL_BATTERY_GUARD,
                    I18n.tr("Battery limit reached (", "Límite de carga alcanzado (") + pct + "%)",
                    I18n.tr(
                            "Your battery reached your target of " + targetPct + "%. You can unplug the charger.",
                            "Tu batería llegó al objetivo configurado de " + targetPct + "%. Puedes desconectar el cargador."
                    ),
                    "#2EE59D"
            );
        }

        boolean tempGuard = prefs.getBoolean(MainActivity.PREF_TEMP_ALERT, true);
        if (tempGuard && tempC >= 42.0f && (now - lastTempAlertMs) > 600_000L) {
            lastTempAlertMs = now;
            sendAlertNotification(
                    NOTIF_ID_BAT_ALERT + 1,
                    CHANNEL_BATTERY_GUARD,
                    I18n.tr("High temperature (", "Temperatura elevada (") + String.format(Locale.getDefault(), "%.1f °C", tempC) + ")",
                    I18n.tr("The phone exceeded 42 °C. Avoid intensive fast charging or close heavy apps.", "El teléfono superó los 42 °C. Evita carga rápida intensiva o cierra apps pesadas."),
                    "#FFB84D"
            );
        }
    }

    private Notification buildOngoingNotification(String contentText) {
        Intent openIntent = new Intent(this, MainActivity.class);
        openIntent.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        PendingIntent piOpen = PendingIntent.getActivity(
                this,
                10,
                openIntent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
        );

        Intent stopIntent = new Intent(this, MonitorForegroundService.class);
        stopIntent.setAction(ACTION_STOP_SERVICE);
        PendingIntent piStop = PendingIntent.getService(
                this,
                11,
                stopIntent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
        );

        boolean lanLinked = TransferStore.isPcConnected();
        boolean anyConnected = pcConnected || lanLinked;
        String activePcName = lanLinked ? TransferStore.getPairedPcName() : lastPcName;
        String activeTransport = lanLinked ? I18n.tr("Wi-Fi Direct", "Wi-Fi Directo") : lastPcTransport;
        String title = anyConnected
                ? String.format(Locale.getDefault(), I18n.tr("● PC Connected (%s · %s)", "● PC Conectada (%s · %s)"), activePcName, activeTransport)
                : "Phone Task Manager Companion · Beta 0.5.0";

        Notification.Action stopAction = new Notification.Action.Builder(
                R.drawable.ic_stat_monitor,
                I18n.tr("Stop monitor", "Detener monitor"),
                piStop
        ).build();

        return new Notification.Builder(this, CHANNEL_ONGOING)
                .setSmallIcon(R.drawable.ic_stat_monitor)
                .setContentTitle(title)
                .setContentText(contentText)
                .setStyle(new Notification.BigTextStyle().bigText(contentText))
                .setColor(Color.parseColor(anyConnected ? "#00D084" : "#3898EC"))
                .setOngoing(true)
                .setOnlyAlertOnce(true)
                .setContentIntent(piOpen)
                .addAction(stopAction)
                .build();
    }

    private void sendAlertNotification(int id, String channelId, String title, String body, String hexColor) {
        if (!prefs.getBoolean(MainActivity.PREF_ALERTS_ENABLED, true) || !canPostNotifications()) {
            return;
        }
        NotificationManager nm = (NotificationManager) getSystemService(NOTIFICATION_SERVICE);
        if (nm == null) {
            return;
        }
        Intent openIntent = new Intent(this, MainActivity.class);
        openIntent.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        PendingIntent pi = PendingIntent.getActivity(
                this,
                id,
                openIntent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
        );
        Notification n = new Notification.Builder(this, channelId)
                .setSmallIcon(R.drawable.ic_stat_monitor)
                .setContentTitle(title)
                .setContentText(body)
                .setColor(Color.parseColor(hexColor))
                .setContentIntent(pi)
                .setAutoCancel(true)
                .setShowWhen(true)
                .setWhen(System.currentTimeMillis())
                .build();
        nm.notify(id, n);
    }

    private boolean canPostNotifications() {
        if (Build.VERSION.SDK_INT < 33) {
            return true;
        }
        return checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED;
    }

    private void ensureChannels() {
        NotificationManager nm = (NotificationManager) getSystemService(NOTIFICATION_SERVICE);
        if (nm == null) {
            return;
        }
        NotificationChannel chOngoing = new NotificationChannel(
                CHANNEL_ONGOING,
                I18n.tr("Fixed telemetry bar", "Telemetría fija en barra"),
                NotificationManager.IMPORTANCE_LOW
        );
        chOngoing.setDescription(I18n.tr("Displays battery, watts, temperature, RAM, and IP in the background.", "Muestra batería, Watts, temperatura, RAM e IP en segundo plano."));
        nm.createNotificationChannel(chOngoing);

        NotificationChannel chAlerts = new NotificationChannel(
                CHANNEL_ALERTS,
                I18n.tr("PC Connection", "Conexión con la PC"),
                NotificationManager.IMPORTANCE_HIGH
        );
        nm.createNotificationChannel(chAlerts);

        NotificationChannel chBat = new NotificationChannel(
                CHANNEL_BATTERY_GUARD,
                I18n.tr("Battery and Temperature Alerts", "Alertas de batería y temperatura"),
                NotificationManager.IMPORTANCE_HIGH
        );
        nm.createNotificationChannel(chBat);
        PcClipboardReceiver.ensureChannel(this);
    }

    public static String getWifiIpv4() {
        try {
            for (NetworkInterface intf : Collections.list(NetworkInterface.getNetworkInterfaces())) {
                if (!intf.isUp() || intf.isLoopback()) continue;
                String name = intf.getName().toLowerCase(Locale.US);
                if (!name.contains("wlan") && !name.contains("wifi")) continue;
                for (InetAddress addr : Collections.list(intf.getInetAddresses())) {
                    if (!addr.isLoopbackAddress() && addr instanceof Inet4Address) {
                        return addr.getHostAddress();
                    }
                }
            }
        } catch (Exception ignored) {
        }
        return "";
    }
}
