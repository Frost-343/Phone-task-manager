package com.monitortelefono.companion;

import android.content.Context;
import android.content.SharedPreferences;
import android.content.res.Configuration;
import android.content.res.Resources;
import java.util.Locale;

/**
 * Lightweight runtime EN/ES localization helper for Monitor Companion.
 * Supports explicit "en" / "es" selection or "auto" (follows Android system locale),
 * updating both Android XML @string resources (via wrapContext) and Java I18n.tr() calls.
 */
public final class I18n {
    private static final String PREF_NAME = "monitor_prefs";
    private static final String KEY_LANG = "app_lang";

    private static volatile String cachedOverride = null;

    private I18n() {}

    public static void init(Context ctx) {
        if (ctx == null) return;
        SharedPreferences sp = ctx.getApplicationContext() != null
                ? ctx.getApplicationContext().getSharedPreferences(PREF_NAME, Context.MODE_PRIVATE)
                : ctx.getSharedPreferences(PREF_NAME, Context.MODE_PRIVATE);
        cachedOverride = sp.getString(KEY_LANG, "auto");
    }

    public static void setLanguage(Context ctx, String mode) {
        String normalized = ("es".equalsIgnoreCase(mode) || "en".equalsIgnoreCase(mode))
                ? mode.toLowerCase(Locale.ROOT)
                : "auto";
        cachedOverride = normalized;
        if (ctx != null) {
            Context app = ctx.getApplicationContext() != null ? ctx.getApplicationContext() : ctx;
            app.getSharedPreferences(PREF_NAME, Context.MODE_PRIVATE)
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

    public static Context wrapContext(Context base) {
        if (base == null) return null;
        init(base);
        String ov = cachedOverride;
        Locale target;
        if ("es".equals(ov)) {
            target = new Locale("es");
        } else if ("en".equals(ov)) {
            target = Locale.ENGLISH;
        } else {
            // System locale
            target = Resources.getSystem().getConfiguration().getLocales().get(0);
            if (target == null) target = Locale.getDefault();
        }
        Locale.setDefault(target);
        Configuration config = new Configuration(base.getResources().getConfiguration());
        config.setLocale(target);
        return base.createConfigurationContext(config);
    }

    public static boolean isSpanish() {
        String ov = cachedOverride;
        if ("es".equals(ov)) return true;
        if ("en".equals(ov)) return false;
        Locale sys = Resources.getSystem().getConfiguration().getLocales().get(0);
        String lang = (sys != null ? sys : Locale.getDefault()).getLanguage();
        return lang != null && lang.toLowerCase(Locale.ROOT).startsWith("es");
    }

    public static boolean isSpanish(Context ctx) {
        if (cachedOverride == null && ctx != null) {
            init(ctx);
        }
        return isSpanish();
    }

    public static String shortLabel() {
        return isSpanish() ? "🌐 ES" : "🌐 EN";
    }

    public static String tr(String en, String es) {
        return isSpanish() ? es : en;
    }

    public static String tr(Context ctx, String en, String es) {
        return isSpanish(ctx) ? es : en;
    }
}
