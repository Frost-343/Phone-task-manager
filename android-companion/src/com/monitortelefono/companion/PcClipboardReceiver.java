package com.monitortelefono.companion;

import android.Manifest;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.net.Uri;
import android.os.Build;

import java.util.Locale;

public class PcClipboardReceiver extends BroadcastReceiver {

    public static final String ACTION_PC_CLIPBOARD = "com.monitortelefono.companion.PC_CLIPBOARD";
    public static final String ACTION_PC_OPEN_URL = "com.monitortelefono.companion.PC_OPEN_URL";
    public static final String ACTION_PC_SEND = "com.monitortelefono.companion.PC_SEND";
    public static final String ACTION_CLIP_UPDATED = "com.monitortelefono.companion.CLIP_UPDATED";

    public static final String CHANNEL_CLIPBOARD = "pc_clipboard_sync";
    public static final int NOTIF_ID_CLIPBOARD = 1005;

    public static final String PREF_CLIP_NOTIFY = "pc_clip_notify_enabled";
    public static final String PREF_CLIP_AUTO_OPEN = "pc_clip_auto_open_url";
    public static final String PREF_LAST_CLIP_TEXT = "last_pc_clip_text";
    public static final String PREF_LAST_CLIP_TIME = "last_pc_clip_time_ms";
    public static final String PREF_LAST_CLIP_URL = "last_pc_clip_is_url";

    @Override
    public void onReceive(Context context, Intent intent) {
        if (context == null || intent == null || intent.getAction() == null) {
            return;
        }
        String action = intent.getAction();
        if (!ACTION_PC_CLIPBOARD.equals(action)
                && !ACTION_PC_OPEN_URL.equals(action)
                && !ACTION_PC_SEND.equals(action)) {
            return;
        }

        String rawPayload = extractPayload(intent);
        if (rawPayload == null || rawPayload.trim().isEmpty()) {
            return;
        }
        String payload = rawPayload.trim();
        String normalizedUrl = normalizeUrlOrNull(payload);
        boolean isUrl = (normalizedUrl != null);

        SharedPreferences prefs = context.getSharedPreferences(MainActivity.PREFS_NAME, Context.MODE_PRIVATE);
        long now = System.currentTimeMillis();

        SharedPreferences.Editor editor = prefs.edit()
                .putString(PREF_LAST_CLIP_TEXT, isUrl ? normalizedUrl : payload)
                .putLong(PREF_LAST_CLIP_TIME, now)
                .putBoolean(PREF_LAST_CLIP_URL, isUrl);

        String pcName = intent.getStringExtra("pc");
        if (pcName != null && !pcName.trim().isEmpty()) {
            editor.putLong("last_hb_ms", now)
                    .putString("last_pc_name", pcName.trim());
            String via = intent.getStringExtra("transport");
            if (via != null && !via.trim().isEmpty()) {
                editor.putString("last_pc_via", via.trim());
            }
        }
        editor.apply();

        boolean shouldCopy = intent.getBooleanExtra("copy", true);
        if (shouldCopy) {
            copyTextSafe(context, isUrl ? normalizedUrl : payload);
        }

        context.sendBroadcast(new Intent(ACTION_CLIP_UPDATED).setPackage(context.getPackageName()));
        MonitorAppWidget.updateAllWidgets(context);

        boolean defaultAutoOpen = prefs.getBoolean(PREF_CLIP_AUTO_OPEN, false);
        boolean shouldOpen = ACTION_PC_OPEN_URL.equals(action)
                || intent.getBooleanExtra("open", defaultAutoOpen);

        if (isUrl && shouldOpen) {
            openUrlSafe(context, normalizedUrl);
        }

        boolean defaultNotify = prefs.getBoolean(PREF_CLIP_NOTIFY, true);
        boolean shouldNotify = intent.getBooleanExtra("notify", defaultNotify);
        if (shouldNotify) {
            postClipboardNotification(context, isUrl ? normalizedUrl : payload, normalizedUrl, shouldCopy);
        }
    }

    private static String extractPayload(Intent intent) {
        String[] keys = new String[]{"text", "url", "content", "clip", "value"};
        for (String key : keys) {
            String val = intent.getStringExtra(key);
            if (val != null && !val.trim().isEmpty()) {
                return val;
            }
        }
        CharSequence extraText = intent.getCharSequenceExtra(Intent.EXTRA_TEXT);
        if (extraText != null && extraText.length() > 0) {
            return extraText.toString();
        }
        return intent.getDataString();
    }

    public static String normalizeUrlOrNull(String raw) {
        if (raw == null) {
            return null;
        }
        String s = raw.trim();
        if (s.isEmpty() || s.contains(" ") || s.contains("\n") || s.contains("\t")) {
            return null;
        }
        String lower = s.toLowerCase(Locale.US);
        if (lower.startsWith("http://") || lower.startsWith("https://")) {
            return s.length() > 8 ? s : null;
        }
        if (lower.startsWith("www.") && s.length() > 5 && s.indexOf('.', 4) > 4) {
            return "https://" + s;
        }
        return null;
    }

    public static boolean copyTextSafe(Context context, String text) {
        try {
            ClipboardManager cm = (ClipboardManager) context.getSystemService(Context.CLIPBOARD_SERVICE);
            if (cm != null) {
                cm.setPrimaryClip(ClipData.newPlainText(I18n.tr("MonitorPhone PC", "MonitorTelefono PC"), text));
                return true;
            }
        } catch (Exception ignored) {
        }
        return false;
    }

    public static boolean openUrlSafe(Context context, String url) {
        String normalized = normalizeUrlOrNull(url);
        if (normalized == null) {
            return false;
        }
        try {
            Intent viewIntent = new Intent(Intent.ACTION_VIEW, Uri.parse(normalized));
            viewIntent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            context.startActivity(viewIntent);
            return true;
        } catch (Exception ignored) {
            return false;
        }
    }

    public static void ensureChannel(Context context) {
        NotificationManager nm = (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm == null) {
            return;
        }
        NotificationChannel ch = new NotificationChannel(
                CHANNEL_CLIPBOARD,
                I18n.tr("Clipboard and links from PC", "Portapapeles y enlaces desde PC"),
                NotificationManager.IMPORTANCE_HIGH
        );
        ch.setDescription(I18n.tr("Notify when MonitorTelefono sends text or links to the phone.", "Notifica cuando MonitorTelefono envía texto o enlaces al teléfono."));
        nm.createNotificationChannel(ch);
    }

    private static void postClipboardNotification(
            Context context,
            String displayPayload,
            String normalizedUrl,
            boolean copied
    ) {
        if (Build.VERSION.SDK_INT >= 33
                && context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
            return;
        }
        NotificationManager nm = (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm == null) {
            return;
        }
        ensureChannel(context);

        Intent appIntent = new Intent(context, MainActivity.class);
        appIntent.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        PendingIntent piApp = PendingIntent.getActivity(
                context,
                NOTIF_ID_CLIPBOARD,
                appIntent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
        );

        boolean isUrl = (normalizedUrl != null);
        String title = isUrl
                ? (copied ? I18n.tr("Link received and copied from PC", "Enlace recibido y copiado desde PC") : I18n.tr("Link received from PC", "Enlace recibido desde PC"))
                : (copied ? I18n.tr("Text copied from PC", "Texto copiado desde PC") : I18n.tr("Text received from PC", "Texto recibido desde PC"));
        String preview = displayPayload.length() > 140
                ? displayPayload.substring(0, 137) + "..."
                : displayPayload;

        Notification.Builder builder = new Notification.Builder(context, CHANNEL_CLIPBOARD)
                .setSmallIcon(R.drawable.ic_stat_monitor)
                .setContentTitle(title)
                .setContentText(preview)
                .setStyle(new Notification.BigTextStyle().bigText(displayPayload))
                .setColor(Color.parseColor("#3898EC"))
                .setContentIntent(piApp)
                .setAutoCancel(true)
                .setShowWhen(true)
                .setWhen(System.currentTimeMillis());

        if (isUrl) {
            Intent browserIntent = new Intent(Intent.ACTION_VIEW, Uri.parse(normalizedUrl));
            browserIntent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            PendingIntent piBrowser = PendingIntent.getActivity(
                    context,
                    NOTIF_ID_CLIPBOARD + 1,
                    browserIntent,
                    PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
            );
            Notification.Action openAction = new Notification.Action.Builder(
                    R.drawable.ic_stat_monitor,
                    I18n.tr("Open link", "Abrir enlace"),
                    piBrowser
            ).build();
            builder.addAction(openAction);
        }

        nm.notify(NOTIF_ID_CLIPBOARD, builder.build());
    }
}
