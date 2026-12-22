package com.monitortelefono.companion;

import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;

import java.util.ArrayList;
import java.util.Collections;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Random;

/**
 * Estado centralizado y thread-safe de descubrimiento Wi-Fi (sin ADB),
 * conexión activa con PC y transferencias bidireccionales por Wi-Fi Directo.
 */
public final class TransferStore {

    public static final String ACTION_LAN_STATE_CHANGED = "com.monitortelefono.companion.LAN_STATE_CHANGED";
    public static final int PHONE_HTTP_PORT = 8765;
    public static final int PC_HTTP_PORT = 8766;
    public static final int DISCOVERY_UDP_PORT = 45678;

    private static final String PREF_PAIR_PIN = "lan_pair_pin";
    private static final String PREF_LAST_PC_IP = "lan_last_pc_ip";
    private static final String PREF_LAST_PC_PORT = "lan_last_pc_port";
    private static final String PREF_LAST_PC_NAME = "lan_last_pc_name";
    private static final String PREF_LAST_PC_PIN = "lan_last_pc_pin";

    public static final class DiscoveredPc {
        public final String name;
        public final String ip;
        public final int port;
        public final String pin;
        public long lastSeenMs;

        public DiscoveredPc(String name, String ip, int port, String pin, long lastSeenMs) {
            this.name = name;
            this.ip = ip;
            this.port = port;
            this.pin = pin;
            this.lastSeenMs = lastSeenMs;
        }
    }

    public static final class ActiveTransfer {
        public final boolean active;
        public final String direction; // "TX" (Móvil->PC) o "RX" (PC->Móvil)
        public final String fileName;
        public final long bytesDone;
        public final long bytesTotal;
        public final double speedMbps;
        public final int queueIndex;
        public final int queueTotal;

        public ActiveTransfer(
                boolean active,
                String direction,
                String fileName,
                long bytesDone,
                long bytesTotal,
                double speedMbps,
                int queueIndex,
                int queueTotal
        ) {
            this.active = active;
            this.direction = direction;
            this.fileName = fileName;
            this.bytesDone = bytesDone;
            this.bytesTotal = bytesTotal;
            this.speedMbps = speedMbps;
            this.queueIndex = queueIndex;
            this.queueTotal = queueTotal;
        }

        public static ActiveTransfer idle() {
            return new ActiveTransfer(false, "", "", 0, 0, 0.0, 0, 0);
        }

        public int progressPct() {
            if (bytesTotal <= 0) return active ? 0 : 0;
            return (int) Math.max(0, Math.min(100, (bytesDone * 100L) / bytesTotal));
        }
    }

    public static final class TransferRecord {
        public final long id;
        public final String direction; // "TX" o "RX"
        public final String fileName;
        public final long sizeBytes;
        public final double speedMbps;
        public final long timestampMs;
        public final String savedUri;
        public final String savedPath;
        public final boolean ok;
        public final String note;

        public TransferRecord(
                long id,
                String direction,
                String fileName,
                long sizeBytes,
                double speedMbps,
                long timestampMs,
                String savedUri,
                String savedPath,
                boolean ok,
                String note
        ) {
            this.id = id;
            this.direction = direction;
            this.fileName = fileName;
            this.sizeBytes = sizeBytes;
            this.speedMbps = speedMbps;
            this.timestampMs = timestampMs;
            this.savedUri = savedUri;
            this.savedPath = savedPath;
            this.ok = ok;
            this.note = note;
        }
    }

    public static final class SharedItem {
        public final String id;
        public final String name;
        public final long size;
        public final String category;
        public final String mime;
        public final String uriString;
        public final String filePath;
        public final long modifiedMs;

        public SharedItem(
                String id,
                String name,
                long size,
                String category,
                String mime,
                String uriString,
                String filePath,
                long modifiedMs
        ) {
            this.id = id;
            this.name = name;
            this.size = size;
            this.category = category;
            this.mime = mime;
            this.uriString = uriString;
            this.filePath = filePath;
            this.modifiedMs = modifiedMs;
        }
    }

    private static final Object LOCK = new Object();
    private static String localPin = null;
    private static boolean serverRunning = false;

    private static boolean pcConnected = false;
    private static String pairedPcName = "";
    private static String pairedPcIp = "";
    private static int pairedPcPort = PC_HTTP_PORT;
    private static String pairedPcPin = "";
    private static long lastPcActivityMs = 0L;

    private static final Map<String, DiscoveredPc> discoveredPcs = new LinkedHashMap<>();
    private static ActiveTransfer activeTransfer = ActiveTransfer.idle();
    private static final List<TransferRecord> history = new ArrayList<>();
    private static final Map<String, SharedItem> stagedShared = new LinkedHashMap<>();
    private static long nextRecordId = 1L;

    private TransferStore() {}

    public static String getOrCreatePin(Context ctx) {
        synchronized (LOCK) {
            if (localPin != null && localPin.length() == 4) {
                return localPin;
            }
            if (ctx != null) {
                SharedPreferences prefs = ctx.getSharedPreferences(MainActivity.PREFS_NAME, Context.MODE_PRIVATE);
                String saved = prefs.getString(PREF_PAIR_PIN, "");
                if (saved != null && saved.length() == 4) {
                    localPin = saved;
                    return localPin;
                }
                int code = 1000 + new Random().nextInt(9000);
                localPin = String.format(Locale.US, "%04d", code);
                prefs.edit().putString(PREF_PAIR_PIN, localPin).apply();
                return localPin;
            }
            localPin = String.format(Locale.US, "%04d", 1000 + new Random().nextInt(9000));
            return localPin;
        }
    }

    public static void setServerRunning(boolean running) {
        synchronized (LOCK) {
            serverRunning = running;
        }
    }

    public static boolean isServerRunning() {
        synchronized (LOCK) {
            return serverRunning;
        }
    }

    public static void setPairedPc(Context ctx, String name, String ip, int port, String pin) {
        long now = System.currentTimeMillis();
        synchronized (LOCK) {
            pcConnected = true;
            pairedPcName = (name == null || name.trim().isEmpty()) ? "PC MonitorTelefono" : name.trim();
            pairedPcIp = (ip == null) ? "" : ip.trim();
            pairedPcPort = (port > 0) ? port : PC_HTTP_PORT;
            pairedPcPin = (pin == null) ? "" : pin.trim();
            lastPcActivityMs = now;
        }
        if (ctx != null) {
            SharedPreferences prefs = ctx.getSharedPreferences(MainActivity.PREFS_NAME, Context.MODE_PRIVATE);
            prefs.edit()
                    .putString(PREF_LAST_PC_IP, pairedPcIp)
                    .putInt(PREF_LAST_PC_PORT, pairedPcPort)
                    .putString(PREF_LAST_PC_NAME, pairedPcName)
                    .putString(PREF_LAST_PC_PIN, pairedPcPin)
                    .putLong("last_hb_ms", now)
                    .putString("last_pc_name", pairedPcName)
                    .putString("last_pc_via", "Wi-Fi Directo")
                    .apply();
            notifyStateChanged(ctx);
        }
    }

    public static void touchPcActivity(Context ctx) {
        long now = System.currentTimeMillis();
        String name;
        synchronized (LOCK) {
            if (!pcConnected) return;
            lastPcActivityMs = now;
            name = pairedPcName;
        }
        if (ctx != null) {
            SharedPreferences prefs = ctx.getSharedPreferences(MainActivity.PREFS_NAME, Context.MODE_PRIVATE);
            prefs.edit()
                    .putLong("last_hb_ms", now)
                    .putString("last_pc_name", name)
                    .putString("last_pc_via", "Wi-Fi Directo")
                    .apply();
        }
    }

    public static void disconnectPc(Context ctx) {
        synchronized (LOCK) {
            pcConnected = false;
            lastPcActivityMs = 0L;
        }
        notifyStateChanged(ctx);
    }

    public static boolean isPcConnected() {
        synchronized (LOCK) {
            if (!pcConnected) return false;
            if (activeTransfer.active) return true;
            if (lastPcActivityMs > 0 && (System.currentTimeMillis() - lastPcActivityMs) > 45_000L) {
                pcConnected = false;
                return false;
            }
            return true;
        }
    }

    public static String getPairedPcName() {
        synchronized (LOCK) { return pairedPcName; }
    }

    public static String getPairedPcIp() {
        synchronized (LOCK) { return pairedPcIp; }
    }

    public static int getPairedPcPort() {
        synchronized (LOCK) { return pairedPcPort; }
    }

    public static String getPairedPcPin() {
        synchronized (LOCK) { return pairedPcPin; }
    }

    public static String getLastSavedPcIp(Context ctx) {
        if (ctx == null) return "";
        return ctx.getSharedPreferences(MainActivity.PREFS_NAME, Context.MODE_PRIVATE)
                .getString(PREF_LAST_PC_IP, "");
    }

    public static void recordDiscoveredPc(Context ctx, String name, String ip, int port, String pin) {
        if (ip == null || ip.trim().isEmpty()) return;
        String cleanIp = ip.trim();
        long now = System.currentTimeMillis();
        boolean isNew;
        synchronized (LOCK) {
            isNew = !discoveredPcs.containsKey(cleanIp);
            discoveredPcs.put(cleanIp, new DiscoveredPc(
                    (name == null || name.trim().isEmpty()) ? "PC Windows" : name.trim(),
                    cleanIp,
                    port > 0 ? port : PC_HTTP_PORT,
                    pin == null ? "" : pin.trim(),
                    now
            ));
        }
        if (isNew && ctx != null) {
            notifyStateChanged(ctx);
        }
    }

    public static List<DiscoveredPc> getDiscoveredPcs() {
        long now = System.currentTimeMillis();
        synchronized (LOCK) {
            Iterator<Map.Entry<String, DiscoveredPc>> it = discoveredPcs.entrySet().iterator();
            while (it.hasNext()) {
                if (now - it.next().getValue().lastSeenMs > 14_000L) {
                    it.remove();
                }
            }
            return new ArrayList<>(discoveredPcs.values());
        }
    }

    public static void setActiveTransfer(Context ctx, ActiveTransfer t) {
        synchronized (LOCK) {
            activeTransfer = (t != null) ? t : ActiveTransfer.idle();
        }
        notifyStateChanged(ctx);
    }

    public static ActiveTransfer getActiveTransfer() {
        synchronized (LOCK) {
            return activeTransfer;
        }
    }

    public static void addHistory(
            Context ctx,
            String direction,
            String fileName,
            long sizeBytes,
            double speedMbps,
            String savedUri,
            String savedPath,
            boolean ok,
            String note
    ) {
        synchronized (LOCK) {
            TransferRecord rec = new TransferRecord(
                    nextRecordId++,
                    direction,
                    fileName,
                    sizeBytes,
                    speedMbps,
                    System.currentTimeMillis(),
                    savedUri == null ? "" : savedUri,
                    savedPath == null ? "" : savedPath,
                    ok,
                    note == null ? "" : note
            );
            history.add(0, rec);
            while (history.size() > 60) {
                history.remove(history.size() - 1);
            }
        }
        notifyStateChanged(ctx);
    }

    public static List<TransferRecord> getHistory() {
        synchronized (LOCK) {
            return Collections.unmodifiableList(new ArrayList<>(history));
        }
    }

    public static void clearHistory(Context ctx) {
        synchronized (LOCK) {
            history.clear();
        }
        notifyStateChanged(ctx);
    }

    public static void putStagedItem(SharedItem item) {
        if (item == null) return;
        synchronized (LOCK) {
            stagedShared.put(item.id, item);
        }
    }

    public static List<SharedItem> getStagedItems() {
        synchronized (LOCK) {
            return new ArrayList<>(stagedShared.values());
        }
    }

    public static SharedItem findStagedItem(String id) {
        synchronized (LOCK) {
            return stagedShared.get(id);
        }
    }

    public static void notifyStateChanged(Context ctx) {
        if (ctx == null) return;
        try {
            ctx.sendBroadcast(new Intent(ACTION_LAN_STATE_CHANGED).setPackage(ctx.getPackageName()));
        } catch (Exception ignored) {
        }
    }

    public static String formatSize(long bytes) {
        if (bytes < 1024L) return bytes + " B";
        if (bytes < 1024L * 1024L) return String.format(Locale.US, "%.1f KB", bytes / 1024.0);
        if (bytes < 1024L * 1024L * 1024L) return String.format(Locale.US, "%.2f MB", bytes / (1024.0 * 1024.0));
        return String.format(Locale.US, "%.2f GB", bytes / (1024.0 * 1024.0 * 1024.0));
    }
}
