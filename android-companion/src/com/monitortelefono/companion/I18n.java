package com.monitortelefono.companion;

import android.content.Context;
import android.content.SharedPreferences;
import java.util.Locale;

/**
 * Lightweight runtime EN/ES localization helper for Monitor Companion.
 * Defaults to the Android system language (Spanish if locale starts with "es",
 * English otherwise), with optional SharedPreferences override ("en" / "es" / "auto").
 */
public final class I18n {
    private static final String PREF_NAME = "monitor_prefs";
    private static final String KEY_LANG = "app_lang";

    private static volatile String cachedOverride = null;

    private I18n() {}

    public static void init(Context ctx) {
        if (ctx == null) return;
        SharedPreferences sp = ctx.getApplicationContext().getSharedPreferences(PREF_NAME, Context.MODE_PRIVATE);
        cachedOverride = sp.getString(KEY_LANG, "auto");
    }

    public static void setLanguage(Context ctx, String mode) {
        String normalized = ("es".equalsIgnoreCase(mode) || "en".equalsIgnoreCase(mode))
                ? mode.toLowerCase(Locale.ROOT)
                : "auto";
        cachedOverride = normalized;
        if (ctx != null) {
            ctx.getApplicationContext()
                    .getSharedPreferences(PREF_NAME, Context.MODE_PRIVATE)
                    .edit()
                    .putString(KEY_LANG, normalized)
                    .apply();
        }
    }

    public static String getLanguageMode(Context ctx) {
        if (cachedOverride == null && ctx != null) {
            init(ctx);
        }
        return cachedOverride == null ? "auto" : cachedOverride;
    }

    public static boolean isSpanish() {
        String ov = cachedOverride;
        if ("es".equals(ov)) return true;
        if ("en".equals(ov)) return false;
        String lang = Locale.getDefault().getLanguage();
        return lang != null && lang.toLowerCase(Locale.ROOT).startsWith("es");
    }

    public static boolean isSpanish(Context ctx) {
        if (cachedOverride == null && ctx != null) {
            init(ctx);
        }
        return isSpanish();
    }

    public static String tr(String en, String es) {
        return isSpanish() ? es : en;
    }

    public static String tr(Context ctx, String en, String es) {
        return isSpanish(ctx) ? es : en;
    }
}
