package com.monitortelefono.companion;

import android.app.PendingIntent;
import android.appwidget.AppWidgetManager;
import android.appwidget.AppWidgetProvider;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.os.BatteryManager;
import android.provider.Settings;
import android.widget.RemoteViews;

import java.util.Locale;

public class MonitorAppWidget extends AppWidgetProvider {

    public static final String ACTION_WIDGET_REFRESH = "com.monitortelefono.companion.WIDGET_REFRESH";
    private static final long HEARTBEAT_TIMEOUT_MS = 8500L;

    @Override
    public void onUpdate(Context context, AppWidgetManager appWidgetManager, int[] appWidgetIds) {
        if (context == null || appWidgetManager == null || appWidgetIds == null) {
            return;
        }
        RemoteViews views = buildRemoteViews(context);
        for (int widgetId : appWidgetIds) {
            appWidgetManager.updateAppWidget(widgetId, views);
        }
    }

    @Override
    public void onReceive(Context context, Intent intent) {
        super.onReceive(context, intent);
        if (context != null && intent != null && ACTION_WIDGET_REFRESH.equals(intent.getAction())) {
            updateAllWidgets(context);
        }
    }

    public static void updateAllWidgets(Context context) {
        if (context == null) {
            return;
        }
        try {
            AppWidgetManager mgr = AppWidgetManager.getInstance(context);
            if (mgr == null) {
                return;
            }
            ComponentName cn = new ComponentName(context, MonitorAppWidget.class);
            int[] ids = mgr.getAppWidgetIds(cn);
            if (ids == null || ids.length == 0) {
                return;
            }
            RemoteViews views = buildRemoteViews(context);
            mgr.updateAppWidget(ids, views);
        } catch (Exception ignored) {
        }
    }

    private static RemoteViews buildRemoteViews(Context context) {
        RemoteViews views = new RemoteViews(context.getPackageName(), R.layout.widget_monitor);

        // 1. Click actions: root opens app, refresh button triggers live refresh
        Intent openIntent = new Intent(context, MainActivity.class);
        openIntent.setFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        PendingIntent piOpen = PendingIntent.getActivity(
                context,
                70,
                openIntent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
        );
        views.setOnClickPendingIntent(R.id.widgetRoot, piOpen);

        Intent refreshIntent = new Intent(context, MonitorAppWidget.class);
        refreshIntent.setAction(ACTION_WIDGET_REFRESH);
        PendingIntent piRefresh = PendingIntent.getBroadcast(
                context,
                71,
                refreshIntent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
        );
        views.setOnClickPendingIntent(R.id.btnWidgetRefresh, piRefresh);

        // 2. Wi-Fi IP + ADB state
        String ip = MonitorForegroundService.getWifiIpv4();
        boolean hasWifi = !ip.isEmpty();
        views.setTextViewText(R.id.tvWidgetIp, hasWifi ? ip : I18n.tr("No Wi-Fi", "Sin Wi-Fi"));
        views.setTextColor(R.id.tvWidgetIp, Color.parseColor(hasWifi ? "#2EE59D" : "#8D9BC2"));

        int adb = Settings.Global.getInt(context.getContentResolver(), Settings.Global.ADB_ENABLED, 0);
        views.setTextViewText(R.id.tvWidgetAdb, adb == 1 ? I18n.tr("ADB Active", "ADB Activo") : "ADB Off");
        views.setTextColor(R.id.tvWidgetAdb, Color.parseColor(adb == 1 ? "#3898EC" : "#8D9BC2"));

        // 3. PC Link state (Wi-Fi Direct or ADB)
        SharedPreferences prefs = context.getSharedPreferences(MainActivity.PREFS_NAME, Context.MODE_PRIVATE);
        long lastHb = prefs.getLong("last_hb_ms", 0L);
        String pcName = prefs.getString("last_pc_name", "PC");
        boolean lanConnected = TransferStore.isPcConnected();
        boolean pcConnected = lanConnected || (lastHb > 0L && (System.currentTimeMillis() - lastHb) <= HEARTBEAT_TIMEOUT_MS);

        if (pcConnected) {
            String rawPc = lanConnected ? TransferStore.getPairedPcName() : pcName;
            String shortPc = (rawPc == null || rawPc.isEmpty()) ? "PC" : rawPc;
            if (shortPc.length() > 12) {
                shortPc = shortPc.substring(0, 12);
            }
            views.setTextViewText(R.id.tvWidgetLinkBadge, "● " + shortPc);
            views.setTextColor(R.id.tvWidgetLinkBadge, Color.parseColor("#10B981"));
            views.setInt(R.id.tvWidgetLinkBadge, "setBackgroundResource", R.drawable.bg_pill_connected);
        } else if (hasWifi) {
            views.setTextViewText(R.id.tvWidgetLinkBadge, I18n.tr("● Wi-Fi Ready", "● Wi-Fi Listo"));
            views.setTextColor(R.id.tvWidgetLinkBadge, Color.parseColor("#38BDF8"));
            views.setInt(R.id.tvWidgetLinkBadge, "setBackgroundResource", R.drawable.bg_pill_waiting);
        } else if (adb == 1) {
            views.setTextViewText(R.id.tvWidgetLinkBadge, I18n.tr("● ADB ready", "● ADB listo"));
            views.setTextColor(R.id.tvWidgetLinkBadge, Color.parseColor("#FBBF24"));
            views.setInt(R.id.tvWidgetLinkBadge, "setBackgroundResource", R.drawable.bg_pill_waiting);
        } else {
            views.setTextViewText(R.id.tvWidgetLinkBadge, I18n.tr("○ Offline", "○ Sin red"));
            views.setTextColor(R.id.tvWidgetLinkBadge, Color.parseColor("#94A3B8"));
            views.setInt(R.id.tvWidgetLinkBadge, "setBackgroundResource", R.drawable.bg_pill_neutral);
        }

        // 4. Battery %, Watts, and Temperature
        int pct = 0;
        float tempC = 0.0f;
        int voltageMv = 4000;
        boolean charging = false;

        Intent bat = context.getApplicationContext().registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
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
        BatteryManager bm = (BatteryManager) context.getSystemService(Context.BATTERY_SERVICE);
        if (bm != null) {
            curRaw = bm.getLongProperty(BatteryManager.BATTERY_PROPERTY_CURRENT_NOW);
            counterUah = bm.getLongProperty(BatteryManager.BATTERY_PROPERTY_CHARGE_COUNTER);
        }

        String[] pParts = NativeCore.safeComputeBatteryPowerSummary(
                curRaw, voltageMv, charging, counterUah, pct, 0
        ).split("\\|", -1);
        String wattsTxt = pParts.length > 0 ? pParts[0] : "0.0 W";

        String batSummary = String.format(
                Locale.getDefault(),
                "%s %d%% · %s",
                charging ? "⚡" : "🔋",
                pct,
                wattsTxt
        );
        views.setTextViewText(R.id.tvWidgetBattery, batSummary);

        views.setTextViewText(R.id.tvWidgetTemp, String.format(Locale.getDefault(), "🌡 %.1f °C", tempC));
        int thermal = NativeCore.safeEvaluateThermalState(tempC);
        String tempColor = thermal >= 2 ? "#FF5C7C" : (thermal == 1 ? "#FFB84D" : "#2EE59D");
        views.setTextColor(R.id.tvWidgetTemp, Color.parseColor(tempColor));

        return views;
    }
}
