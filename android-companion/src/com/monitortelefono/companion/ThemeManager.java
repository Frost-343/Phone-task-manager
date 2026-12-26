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
 * Centralized 4-theme Studio visual system matching the PC Phone Task Manager Studio UI.
 * Palettes mirror PAL_STUDIO_DARK, PAL_STUDIO_AURORA, PAL_STUDIO_LIGHT + mobile OLED Carbon.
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
        public final int borderHi;
        public final int heroBorder;
        public final int inputBg;
        public final int divider;
        public final int chartBg;
        public final int chartGrid;
        public final int selectedTileBg;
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
                String border, String borderHi, String heroBorder, String inputBg, String divider,
                String chartBg, String chartGrid, String selectedTileBg,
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
            this.borderHi = Color.parseColor(borderHi);
            this.heroBorder = Color.parseColor(heroBorder);
            this.inputBg = Color.parseColor(inputBg);
            this.divider = Color.parseColor(divider);
            this.chartBg = Color.parseColor(chartBg);
            this.chartGrid = Color.parseColor(chartGrid);
            this.selectedTileBg = Color.parseColor(selectedTileBg);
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

    // 1. Studio Dark (exact PC PAL_STUDIO_DARK)
    private static final Palette STUDIO = new Palette(
            THEME_STUDIO, false,
            "#090C12", "#0F131D", "#141A26", "#111927",
            "#222B3E", "#33425E", "#22C55E", "#0D111A", "#1B2435",
            "#0A0E16", "#1B2435", "#1D273F",
            "#F3F6FC", "#8D9BB5",
            "#5B7CFA", "#22C55E", "#A855F7",
            "#F59E0B", "#F43F5E", "#0EA5E9",
            "#1B2333", "#E8EEF9"
    );

    // 2. OLED Carbon (AMOLED pure black + Studio accents)
    private static final Palette OLED = new Palette(
            THEME_OLED, false,
            "#000000", "#08090C", "#0F1117", "#11151E",
            "#222633", "#343B4F", "#22C55E", "#080A0F", "#1A1E29",
            "#05070B", "#181C26", "#172033",
            "#FAFAFA", "#9CA3AF",
            "#5B7CFA", "#22C55E", "#A855F7",
            "#F59E0B", "#FB7185", "#0EA5E9",
            "#181B24", "#F4F4F5"
    );

    // 3. Studio Light (exact PC PAL_STUDIO_LIGHT)
    private static final Palette LIGHT = new Palette(
            THEME_LIGHT, true,
            "#F3F5FA", "#FAFBFE", "#FFFFFF", "#F8FAFF",
            "#D8E0EE", "#B4C2D8", "#059669", "#EEF2F9", "#E2E8F0",
            "#F8FAFD", "#E2E8F0", "#E0E7FF",
            "#0F172A", "#52627A",
            "#4F46E5", "#059669", "#7C3AED",
            "#D97706", "#E11D48", "#0284C7",
            "#E8EDF7", "#1E293B"
    );

    // 4. Studio Aurora (exact PC PAL_STUDIO_AURORA)
    private static final Palette AURORA = new Palette(
            THEME_AURORA, false,
            "#060D12", "#0B151C", "#101E27", "#0E2028",
            "#1D3442", "#2A4D60", "#34D399", "#091218", "#162934",
            "#071015", "#162934", "#132F38",
            "#ECFEFF", "#84A9B8",
            "#14B8A6", "#34D399", "#8B5CF6",
            "#FBBF24", "#FB7185", "#0284C7",
            "#162733", "#ECFEFF"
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

    public static int withAlpha(int color, int alpha) {
        return Color.argb(Math.max(0, Math.min(255, alpha)), Color.red(color), Color.green(color), Color.blue(color));
    }

    public static int blendColor(int base, int tint, float ratio) {
        float inv = 1.0f - ratio;
        int r = Math.round(Color.red(base) * inv + Color.red(tint) * ratio);
        int g = Math.round(Color.green(base) * inv + Color.green(tint) * ratio);
        int b = Math.round(Color.blue(base) * inv + Color.blue(tint) * ratio);
        return Color.rgb(r, g, b);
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

    /**
     * PC Studio Bento card: card surface with subtle accent-tinted 1dp border.
     */
    public static GradientDrawable makeBentoCard(Context ctx, Palette p, int accentColor, int radiusDp) {
        int stroke = p.isLight
                ? blendColor(p.border, accentColor, 0.45f)
                : blendColor(p.border, accentColor, 0.58f);
        return makeRounded(ctx, p.cardBg, stroke, radiusDp);
    }

    /**
     * Studio pill badge: translucent accent background + matching accent stroke.
     */
    public static GradientDrawable makeAccentPill(Context ctx, Palette p, int accentColor, int radiusDp) {
        int fill = p.isLight
                ? blendColor(Color.WHITE, accentColor, 0.14f)
                : blendColor(p.cardBg, accentColor, 0.20f);
        int stroke = p.isLight
                ? blendColor(Color.WHITE, accentColor, 0.40f)
                : blendColor(p.cardBg, accentColor, 0.55f);
        return makeRounded(ctx, fill, stroke, radiusDp);
    }

    public static GradientDrawable makeRoundedFill(Context ctx, int fillColor, int radiusDp) {
        float density = ctx.getResources().getDisplayMetrics().density;
        GradientDrawable gd = new GradientDrawable();
        gd.setShape(GradientDrawable.RECTANGLE);
        gd.setCornerRadius(radiusDp * density);
        gd.setColor(fillColor);
        return gd;
    }

    public static Drawable makeGradientRippleButton(Context ctx, int startColor, int endColor, int radiusDp) {
        float density = ctx.getResources().getDisplayMetrics().density;
        GradientDrawable gd = new GradientDrawable(
                GradientDrawable.Orientation.LEFT_RIGHT,
                new int[]{startColor, endColor}
        );
        gd.setCornerRadius(radiusDp * density);
        return new RippleDrawable(ColorStateList.valueOf(0x33FFFFFF), gd, null);
    }

    public static Drawable makeRippleButton(Context ctx, int fillColor, int strokeColor, int radiusDp, boolean lightRipple) {
        GradientDrawable content = makeRounded(ctx, fillColor, strokeColor, radiusDp);
        int rippleColor = lightRipple ? 0x33FFFFFF : 0x22000000;
        return new RippleDrawable(ColorStateList.valueOf(rippleColor), content, null);
    }
}
