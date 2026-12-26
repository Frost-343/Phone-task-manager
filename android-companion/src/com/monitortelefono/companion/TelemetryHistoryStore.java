package com.monitortelefono.companion;

import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;

/**
 * Circular in-memory telemetry buffer shared between MonitorForegroundService and MainActivity
 * to track session thermal peaks, thermal curve, and average/peak charging speed.
 */
public final class TelemetryHistoryStore {

    public static final int CAPACITY = 240; // ~16 min circular window at 4s sampling
    private static final long MIN_SAMPLE_INTERVAL_MS = 3500L;
    private static final String SPARK_BLOCKS = "▁▂▃▄▅▆▇█";

    private static final float[] TEMP_RING = new float[CAPACITY];
    private static final float[] WATTS_RING = new float[CAPACITY];
    private static final int[] PCT_RING = new int[CAPACITY];
    private static final boolean[] CHARGING_RING = new boolean[CAPACITY];
    private static final long[] TS_RING = new long[CAPACITY];

    private static int head = 0;
    private static int size = 0;
    private static long lastSampleAtMs = 0L;
    private static long sessionStartMs = 0L;

    // Full-session accumulators
    private static int totalSamples = 0;
    private static double sumTempC = 0.0;
    private static float minTempC = Float.MAX_VALUE;
    private static float maxTempC = -Float.MAX_VALUE;
    private static long maxTempAtMs = 0L;

    private static int chargingSamples = 0;
    private static double sumChargeWatts = 0.0;
    private static float peakChargeWatts = 0.0f;
    private static int firstChargePct = -1;
    private static long firstChargeAtMs = 0L;
    private static int lastChargePct = -1;
    private static long lastChargeAtMs = 0L;

    private TelemetryHistoryStore() {
    }

    public static synchronized void recordSample(int batteryPct, float tempC, String wattsLabel, boolean charging) {
        if (tempC <= 1.0f || tempC > 95.0f) {
            return;
        }
        long now = System.currentTimeMillis();
        if (lastSampleAtMs > 0L && (now - lastSampleAtMs) < MIN_SAMPLE_INTERVAL_MS) {
            return;
        }
        if (sessionStartMs == 0L) {
            sessionStartMs = now;
        }
        lastSampleAtMs = now;

        float watts = Math.abs(parseWattsFromLabel(wattsLabel));

        TEMP_RING[head] = tempC;
        WATTS_RING[head] = charging ? watts : 0.0f;
        PCT_RING[head] = batteryPct;
        CHARGING_RING[head] = charging;
        TS_RING[head] = now;

        head = (head + 1) % CAPACITY;
        if (size < CAPACITY) {
            size++;
        }

        totalSamples++;
        sumTempC += tempC;
        if (tempC < minTempC) {
            minTempC = tempC;
        }
        if (tempC >= maxTempC) {
            maxTempC = tempC;
            maxTempAtMs = now;
        }

        if (charging && watts > 0.05f) {
            chargingSamples++;
            sumChargeWatts += watts;
            if (watts > peakChargeWatts) {
                peakChargeWatts = watts;
            }
            if (firstChargePct < 0) {
                firstChargePct = batteryPct;
                firstChargeAtMs = now;
            }
            lastChargePct = batteryPct;
            lastChargeAtMs = now;
        } else if (!charging) {
            firstChargePct = -1;
            firstChargeAtMs = 0L;
        }
    }

    public static synchronized void resetSession() {
        head = 0;
        size = 0;
        lastSampleAtMs = 0L;
        sessionStartMs = 0L;
        totalSamples = 0;
        sumTempC = 0.0;
        minTempC = Float.MAX_VALUE;
        maxTempC = -Float.MAX_VALUE;
        maxTempAtMs = 0L;
        chargingSamples = 0;
        sumChargeWatts = 0.0;
        peakChargeWatts = 0.0f;
        firstChargePct = -1;
        firstChargeAtMs = 0L;
        lastChargePct = -1;
        lastChargeAtMs = 0L;
    }

    public static synchronized Snapshot getSnapshot() {
        if (totalSamples == 0 || size == 0) {
            return new Snapshot(
                    0,
                    0L,
                    0.0f,
                    0.0f,
                    0.0f,
                    "--:--",
                    0,
                    0.0f,
                    0.0f,
                    0.0f,
                    "--",
                    "--",
                    new float[0],
                    new float[0]
            );
        }

        float avgTemp = (float) (sumTempC / totalSamples);
        float avgChargeW = chargingSamples > 0 ? (float) (sumChargeWatts / chargingSamples) : 0.0f;

        float pctPerHour = 0.0f;
        if (firstChargePct >= 0 && lastChargeAtMs > firstChargeAtMs) {
            long elapsedChargeMs = lastChargeAtMs - firstChargeAtMs;
            int deltaPct = lastChargePct - firstChargePct;
            if (elapsedChargeMs >= 60_000L && deltaPct > 0) {
                pctPerHour = (deltaPct * 3_600_000.0f) / elapsedChargeMs;
            }
        }

        int sparkCount = Math.min(20, size);
        float[] recentTemps = new float[sparkCount];
        float[] recentWatts = new float[sparkCount];
        int step = Math.max(1, size / sparkCount);
        int oldestIdx = (head - size + CAPACITY) % CAPACITY;

        for (int i = 0; i < sparkCount; i++) {
            int offset = Math.min(size - 1, i * step + (size - 1 - (sparkCount - 1) * step));
            int idx = (oldestIdx + Math.max(0, offset)) % CAPACITY;
            recentTemps[i] = TEMP_RING[idx];
            recentWatts[i] = WATTS_RING[idx];
        }

        String peakTimeStr = maxTempAtMs > 0L
                ? new SimpleDateFormat("HH:mm:ss", Locale.getDefault()).format(new Date(maxTempAtMs))
                : "--:--";

        long durationSecs = sessionStartMs > 0L
                ? Math.max(1L, (System.currentTimeMillis() - sessionStartMs) / 1000L)
                : 0L;

        return new Snapshot(
                totalSamples,
                durationSecs,
                minTempC,
                avgTemp,
                maxTempC,
                peakTimeStr,
                chargingSamples,
                avgChargeW,
                peakChargeWatts,
                pctPerHour,
                buildSparkline(recentTemps, sparkCount),
                buildSparkline(recentWatts, sparkCount),
                recentTemps,
                recentWatts
        );
    }

    public static float parseWattsFromLabel(String wattsTxt) {
        if (wattsTxt == null || wattsTxt.isEmpty()) {
            return 0.0f;
        }
        StringBuilder sb = new StringBuilder(12);
        boolean started = false;
        boolean hasDot = false;
        for (int i = 0; i < wattsTxt.length(); i++) {
            char c = wattsTxt.charAt(i);
            if (!started && (c == '-' || c == '+')) {
                sb.append(c);
                started = true;
            } else if (c >= '0' && c <= '9') {
                sb.append(c);
                started = true;
            } else if (started && !hasDot && (c == '.' || c == ',')) {
                sb.append('.');
                hasDot = true;
            } else if (started) {
                break;
            }
        }
        if (sb.length() == 0 || "-".equals(sb.toString()) || "+".equals(sb.toString())) {
            return 0.0f;
        }
        try {
            return Float.parseFloat(sb.toString());
        } catch (NumberFormatException e) {
            return 0.0f;
        }
    }

    public static String buildSparkline(float[] values, int count) {
        if (values == null || count <= 0) {
            return "--";
        }
        float min = Float.MAX_VALUE;
        float max = -Float.MAX_VALUE;
        for (int i = 0; i < count; i++) {
            float v = values[i];
            if (v < min) min = v;
            if (v > max) max = v;
        }
        StringBuilder sb = new StringBuilder(count);
        float range = max - min;
        if (range < 0.08f) {
            char flat = (max <= 0.05f) ? '▁' : '▄';
            for (int i = 0; i < count; i++) {
                sb.append(flat);
            }
            return sb.toString();
        }
        for (int i = 0; i < count; i++) {
            int idx = Math.round(((values[i] - min) / range) * 7.0f);
            if (idx < 0) idx = 0;
            if (idx > 7) idx = 7;
            sb.append(SPARK_BLOCKS.charAt(idx));
        }
        return sb.toString();
    }

    public static final class Snapshot {
        public final int totalSamples;
        public final long durationSecs;
        public final float minTempC;
        public final float avgTempC;
        public final float maxTempC;
        public final String peakTempTime;
        public final int chargingSamples;
        public final float avgChargeWatts;
        public final float peakChargeWatts;
        public final float chargePctPerHour;
        public final String tempSparkline;
        public final String wattsSparkline;
        public final float[] recentTemps;
        public final float[] recentWatts;

        public Snapshot(
                int totalSamples,
                long durationSecs,
                float minTempC,
                float avgTempC,
                float maxTempC,
                String peakTempTime,
                int chargingSamples,
                float avgChargeWatts,
                float peakChargeWatts,
                float chargePctPerHour,
                String tempSparkline,
                String wattsSparkline,
                float[] recentTemps,
                float[] recentWatts
        ) {
            this.totalSamples = totalSamples;
            this.durationSecs = durationSecs;
            this.minTempC = minTempC;
            this.avgTempC = avgTempC;
            this.maxTempC = maxTempC;
            this.peakTempTime = peakTempTime;
            this.chargingSamples = chargingSamples;
            this.avgChargeWatts = avgChargeWatts;
            this.peakChargeWatts = peakChargeWatts;
            this.chargePctPerHour = chargePctPerHour;
            this.tempSparkline = tempSparkline;
            this.wattsSparkline = wattsSparkline;
            this.recentTemps = recentTemps != null ? recentTemps : new float[0];
            this.recentWatts = recentWatts != null ? recentWatts : new float[0];
        }

        public String formatDuration() {
            long mins = durationSecs / 60L;
            long secs = durationSecs % 60L;
            if (mins >= 60L) {
                return String.format(Locale.getDefault(), "%dh %02dm", mins / 60L, mins % 60L);
            }
            return String.format(Locale.getDefault(), "%dm %02ds", mins, secs);
        }
    }
}
