package com.monitortelefono.companion;

public final class NativeCore {

    private static final boolean LOADED;

    static {
        boolean ok;
        try {
            System.loadLibrary("monitor_core");
            ok = true;
        } catch (UnsatisfiedLinkError e) {
            ok = false;
        }
        LOADED = ok;
    }

    private NativeCore() {
    }

    public static boolean isLoaded() {
        return LOADED;
    }

    public static String safeEngineInfo() {
        if (!LOADED) {
            return "BETA 0.3.0 · Java";
        }
        String info = getNativeEngineInfo();
        return info != null ? info.replace("0.2.9", "0.3.0") : "BETA 0.3.0 · Rust";
    }

    public static int safeEvaluateThermalState(float tempC) {
        if (!LOADED) {
            if (tempC >= 42.0f) return 2;
            if (tempC >= 38.0f) return 1;
            return 0;
        }
        return evaluateThermalState(tempC);
    }

    public static String safeFormatPcSummary(boolean connected, String pcName, String transport, long ageSecs) {
        String safePc = pcName == null ? "" : pcName;
        String safeTransport = transport == null ? "" : transport;
        if (!LOADED) {
            return connected
                    ? I18n.tr("Active link with ", "Enlace activo con ") + safePc + I18n.tr(" via ", " vía ") + safeTransport
                    : I18n.tr("Waiting for MonitorTelefono signal on the PC", "Esperando señal de MonitorTelefono en la PC");
        }
        return formatPcStatusSummary(connected, safePc, safeTransport, ageSecs);
    }

    public static String safeReadCpuSnapshot() {
        if (!LOADED) {
            return "-- GHz|-- GHz|" + Runtime.getRuntime().availableProcessors() + "|schedutil|--|--";
        }
        return readCpuSnapshot();
    }

    public static String safeComputeBatteryPowerSummary(
            long currentRaw,
            int voltageMv,
            boolean charging,
            long counterUah,
            int levelPct,
            int fallbackDesignMah
    ) {
        if (!LOADED) {
            return (charging ? I18n.tr("⚡ Loading", "⚡ Cargando") : "0.0 W") + "|-- mA|-- mAh|"
                    + (fallbackDesignMah > 0 ? fallbackDesignMah + " mAh" : "-- mAh");
        }
        return computeBatteryPowerSummary(
                currentRaw,
                voltageMv,
                charging,
                counterUah,
                levelPct,
                fallbackDesignMah
        );
    }

    public static String safeReadKernelAndUptime() {
        if (!LOADED) {
            return System.getProperty("os.version", "Linux") + "|--";
        }
        return readKernelAndUptime();
    }

    private static native String getNativeEngineInfo();

    private static native int evaluateThermalState(float tempC);

    private static native String formatPcStatusSummary(
            boolean connected,
            String pcName,
            String transport,
            long ageSecs
    );

    private static native String readCpuSnapshot();

    private static native String computeBatteryPowerSummary(
            long currentRaw,
            int voltageMv,
            boolean charging,
            long counterUah,
            int levelPct,
            int fallbackDesignMah
    );

    private static native String readKernelAndUptime();
}
