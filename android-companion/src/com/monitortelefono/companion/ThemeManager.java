package com.monitortelefono.companion;

import android.app.Activity;
import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.os.Build;
import android.view.View;
import android.view.Window;
import android.view.WindowInsetsController;

/**
 * Centralized 4-theme visual system for Monitor Companion Beta 0.5.0.
 * Handles system bar colors, light/dark status bar icons, and tactile ripple buttons.
 */
public final class ThemeManager {

    public static final int THEME_STUDIO = 0;
    public static final int THEME_OLED = 1;
    public static final int THEME_LIGHT = 2;
    public static final int THEME_AURORA = 3;

    public static final class Palette {
        public final int mode;
        public final boolean isLight;
        public final int bg;
        public final int headerBg;
        public final int cardBg;
        public final int heroBg;
        public final int border;
        public final int heroBorder;
        public final int inputBg;
        public final int divider;
        public final int textPrimary;
        public final int textMuted;
        public final int accentBlue;
        public final int accentGreen;
        public final int accentPurple;
        public final int accentAmber;
        public final int accentRed;
        public final int accentTeal;
        public final int neutralBtnBg;
        public final int neutralBtnFg;

        Palette(
                int mode, boolean isLight,
                String bg, String headerBg, String cardBg, String heroBg,
                String border, String heroBorder, String inputBg, String divider,
                String textPrimary, String textMuted,
                String accentBlue, String accentGreen, String accentPurple,
                String accentAmber, String accentRed, String accentTeal,
                String neutralBtnBg, String neutralBtnFg
        ) {
            this.mode = mode;
            this.isLight = isLight;
            this.bg = Color.parseColor(bg);
            this.headerBg = Color.parseColor(headerBg);
            this.cardBg = Color.parseColor(cardBg);
            this.heroBg = Color.parseColor(heroBg);
            this.border = Color.parseColor(border);
            this.heroBorder = Color.parseColor(heroBorder);
            this.inputBg = Color.parseColor(inputBg);
            this.divider = Color.parseColor(divider);
            this.textPrimary = Color.parseColor(textPrimary);
            this.textMuted = Color.parseColor(textMuted);
            this.accentBlue = Color.parseColor(accentBlue);
            this.accentGreen = Color.parseColor(accentGreen);
            this.accentPurple = Color.parseColor(accentPurple);
            this.accentAmber = Color.parseColor(accentAmber);
            this.accentRed = Color.parseColor(accentRed);
            this.accentTeal = Color.parseColor(accentTeal);
            this.neutralBtnBg = Color.parseColor(neutralBtnBg);
            this.neutralBtnFg = Color.parseColor(neutralBtnFg);
        }
    }

    private static final Palette STUDIO = new Palette(
            THEME_STUDIO, false,
            "#0B1120", "#0F172A", "#151F33", "#172542",
            "#24324D", "#38BDF8", "#0D1526", "#1E293B",
            "#F8FAFC", "#94A3B8",
            "#38BDF8", "#10B981", "#8B5CF6",
            "#F59E0B", "#EF4444", "#0D9488",
            "#1E293B", "#E2E8F0"
    );

    private static final Palette OLED = new Palette(
            THEME_OLED, false,
            "#000000", "#09090B", "#121216", "#16161D",
            "#27272A", "#38BDF8", "#0A0A0D", "#1F1F24",
            "#FAFAFA", "#A1A1AA",
            "#38BDF8", "#10B981", "#A78BFA",
            "#FBBF24", "#F87171", "#0D9488",
            "#1F1F26", "#F4F4F5"
    );

    private static final Palette LIGHT = new Palette(
            THEME_LIGHT, true,
            "#F1F5F9", "#FFFFFF", "#FFFFFF", "#F8FAFF",
            "#CBD5E1", "#0284C7", "#F1F5F9", "#E2E8F0",
            "#0F172A", "#475569",
            "#0284C7", "#059669", "#7C3AED",
            "#D97706", "#DC2626", "#0F766E",
            "#E2E8F0", "#0F172A"
    );

    private static final Palette AURORA = new Palette(
            THEME_AURORA, false,
            "#070A18", "#0E122B", "#131938", "#192148",
            "#293466", "#00D4A0", "#0B1026", "#1F2854",
            "#F1F5FF", "#94A3D4",
            "#38BDF8", "#00D4A0", "#A855F7",
            "#FBBF24", "#FB7185", "#0D9488",
            "#1E2652", "#E6ECFF"
    );

    private ThemeManager() {}

    public static Palette get(int mode) {
        switch (mode) {
            case THEME_OLED:
                return OLED;
            case THEME_LIGHT:
                return LIGHT;
            case THEME_AURORA:
                return AURORA;
            case THEME_STUDIO:
            default:
                return STUDIO;
        }
    }

    public static String shortName(int mode) {
        switch (mode) {
            case THEME_OLED:
                return "🌙 OLED";
            case THEME_LIGHT:
                return I18n.tr("☀ Light", "☀ Claro");
            case THEME_AURORA:
                return "🌌 Aurora";
            case THEME_STUDIO:
            default:
                return "✨ Studio";
        }
    }

    public static int dialogTheme(int mode) {
        return mode == THEME_LIGHT
                ? android.R.style.Theme_Material_Light_Dialog_Alert
                : android.R.style.Theme_Material_Dialog_Alert;
    }

    @SuppressWarnings("deprecation")
    public static void applySystemBars(Activity activity, Palette p) {
        if (activity == null || p == null) return;
        Window w = activity.getWindow();
        if (w == null) return;

        w.setStatusBarColor(p.headerBg);
        w.setNavigationBarColor(p.headerBg);

        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController ctrl = w.getInsetsController();
            if (ctrl != null) {
                int mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                        | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                ctrl.setSystemBarsAppearance(p.isLight ? mask : 0, mask);
            }
        } else {
            View decor = w.getDecorView();
            if (decor != null) {
                int flags = decor.getSystemUiVisibility();
                int lightMask = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
                        | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
                if (p.isLight) {
                    flags |= lightMask;
                } else {
                    flags &= ~lightMask;
                }
                decor.setSystemUiVisibility(flags);
            }
        }
    }

    public static GradientDrawable makeRounded(Context ctx, int fillColor, int strokeColor, int radiusDp) {
        float density = ctx.getResources().getDisplayMetrics().density;
        GradientDrawable gd = new GradientDrawable();
        gd.setShape(GradientDrawable.RECTANGLE);
        gd.setCornerRadius(radiusDp * density);
        gd.setColor(fillColor);
        gd.setStroke(Math.max(1, Math.round(1.0f * density)), strokeColor);
        return gd;
    }

    public static GradientDrawable makeRoundedFill(Context ctx, int fillColor, int radiusDp) {
        float density = ctx.getResources().getDisplayMetrics().density;
        GradientDrawable gd = new GradientDrawable();
        gd.setShape(GradientDrawable.RECTANGLE);
        gd.setCornerRadius(radiusDp * density);
        gd.setColor(fillColor);
        return gd;
    }

    public static Drawable makeRippleButton(Context ctx, int fillColor, int strokeColor, int radiusDp, boolean lightRipple) {
        GradientDrawable content = makeRounded(ctx, fillColor, strokeColor, radiusDp);
        int rippleColor = lightRipple ? 0x33FFFFFF : 0x22000000;
        return new RippleDrawable(ColorStateList.valueOf(rippleColor), content, null);
    }
}
