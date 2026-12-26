package com.monitortelefono.companion;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.Shader;
import android.util.AttributeSet;
import android.view.View;

/**
 * Lightweight PC-Studio-style Bento area chart with smooth gradient fill,
 * subtle gridlines, anti-aliased stroke, and glowing endpoint dot.
 */
public class BentoAreaChartView extends View {

    private static final int MAX_SAMPLES = 48;

    private final float[] samples = new float[MAX_SAMPLES];
    private int sampleCount = 0;

    private int accentColor = 0xFF5B7CFA;
    private int bgColor = 0xFF0A0E16;
    private int gridColor = 0xFF1B2435;

    private float minVal = 0f;
    private float maxVal = 100f;
    private boolean autoScale = false;

    private final Paint bgPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint gridPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint fillPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint linePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint dotPaint = new Paint(Paint.ANTI_ALIAS_FLAG);

    private final Path linePath = new Path();
    private final Path fillPath = new Path();
    private final RectF bgRect = new RectF();

    private LinearGradient cachedGradient;
    private int cachedHeight = -1;
    private int cachedAccent = 0;
    private float density = 1f;

    public BentoAreaChartView(Context context) {
        super(context);
        init(context);
    }

    public BentoAreaChartView(Context context, AttributeSet attrs) {
        super(context, attrs);
        init(context);
    }

    public BentoAreaChartView(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs, defStyleAttr);
        init(context);
    }

    private void init(Context context) {
        density = context.getResources().getDisplayMetrics().density;

        bgPaint.setStyle(Paint.Style.FILL);
        gridPaint.setStyle(Paint.Style.STROKE);
        gridPaint.setStrokeWidth(Math.max(1f, 0.75f * density));

        fillPaint.setStyle(Paint.Style.FILL);

        linePaint.setStyle(Paint.Style.STROKE);
        linePaint.setStrokeWidth(2.0f * density);
        linePaint.setStrokeCap(Paint.Cap.ROUND);
        linePaint.setStrokeJoin(Paint.Join.ROUND);

        dotPaint.setStyle(Paint.Style.FILL);
    }

    public void setColors(int accentColor, int bgColor, int gridColor) {
        this.accentColor = accentColor;
        this.bgColor = bgColor;
        this.gridColor = gridColor;
        this.cachedAccent = 0;
        invalidate();
    }

    public void setRange(float minVal, float maxVal, boolean autoScale) {
        this.minVal = minVal;
        this.maxVal = maxVal;
        this.autoScale = autoScale;
        invalidate();
    }

    public void pushSample(float value) {
        if (Float.isNaN(value) || Float.isInfinite(value)) return;
        if (sampleCount < MAX_SAMPLES) {
            samples[sampleCount++] = value;
        } else {
            System.arraycopy(samples, 1, samples, 0, MAX_SAMPLES - 1);
            samples[MAX_SAMPLES - 1] = value;
        }
        invalidate();
    }

    public void setSamples(float[] values, int count) {
        if (values == null || count <= 0) {
            sampleCount = 0;
            invalidate();
            return;
        }
        int copyCount = Math.min(count, Math.min(values.length, MAX_SAMPLES));
        int srcOffset = Math.max(0, Math.min(count, values.length) - copyCount);
        System.arraycopy(values, srcOffset, samples, 0, copyCount);
        sampleCount = copyCount;
        invalidate();
    }

    public void clearSamples() {
        sampleCount = 0;
        invalidate();
    }

    private void ensureGradient(int height) {
        if (cachedGradient != null && cachedHeight == height && cachedAccent == accentColor) {
            return;
        }
        int topColor = Color.argb(120, Color.red(accentColor), Color.green(accentColor), Color.blue(accentColor));
        int midColor = Color.argb(46, Color.red(accentColor), Color.green(accentColor), Color.blue(accentColor));
        int botColor = Color.argb(8, Color.red(accentColor), Color.green(accentColor), Color.blue(accentColor));
        cachedGradient = new LinearGradient(
                0f, 0f, 0f, Math.max(1f, height),
                new int[]{topColor, midColor, botColor},
                new float[]{0f, 0.55f, 1f},
                Shader.TileMode.CLAMP
        );
        cachedHeight = height;
        cachedAccent = accentColor;
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        int w = getWidth();
        int h = getHeight();
        if (w <= 0 || h <= 0) return;

        float radius = 10f * density;
        bgRect.set(0f, 0f, w, h);
        bgPaint.setColor(bgColor);
        canvas.drawRoundRect(bgRect, radius, radius, bgPaint);

        // Clip to rounded chart bounds
        int saveCount = canvas.save();
        linePath.reset();
        linePath.addRoundRect(bgRect, radius, radius, Path.Direction.CW);
        canvas.clipPath(linePath);

        // Subtle horizontal gridlines
        if (gridColor != Color.TRANSPARENT) {
            gridPaint.setColor(gridColor);
            for (int i = 1; i <= 3; i++) {
                float gy = (h * i) / 4.0f;
                canvas.drawLine(0f, gy, w, gy, gridPaint);
            }
        }

        float padTop = 8f * density;
        float padBot = 6f * density;
        float padRight = 8f * density;
        float padLeft = 2f * density;
        float plotW = Math.max(1f, w - padLeft - padRight);
        float plotH = Math.max(1f, h - padTop - padBot);

        if (sampleCount <= 0) {
            // Subtle flat baseline when waiting for first sample
            linePaint.setColor(Color.argb(90, Color.red(accentColor), Color.green(accentColor), Color.blue(accentColor)));
            float midY = padTop + plotH * 0.72f;
            canvas.drawLine(padLeft, midY, w - padRight, midY, linePaint);
            canvas.restoreToCount(saveCount);
            return;
        }

        float lo = minVal;
        float hi = maxVal;
        if (autoScale) {
            lo = Float.MAX_VALUE;
            hi = -Float.MAX_VALUE;
            for (int i = 0; i < sampleCount; i++) {
                if (samples[i] < lo) lo = samples[i];
                if (samples[i] > hi) hi = samples[i];
            }
            float span = hi - lo;
            if (span < 1.0f) {
                lo = Math.max(0f, lo - 2.0f);
                hi = hi + 2.0f;
            } else {
                lo = Math.max(0f, lo - span * 0.12f);
                hi = hi + span * 0.15f;
            }
        }
        float range = Math.max(0.001f, hi - lo);

        linePath.reset();
        fillPath.reset();

        float lastX = padLeft;
        float lastY = padTop + plotH;

        if (sampleCount == 1) {
            float norm = clamp01((samples[0] - lo) / range);
            float y = padTop + (1f - norm) * plotH;
            linePath.moveTo(padLeft, y);
            linePath.lineTo(padLeft + plotW, y);
            fillPath.moveTo(padLeft, h);
            fillPath.lineTo(padLeft, y);
            fillPath.lineTo(padLeft + plotW, y);
            fillPath.lineTo(padLeft + plotW, h);
            fillPath.close();
            lastX = padLeft + plotW;
            lastY = y;
        } else {
            float stepX = plotW / (sampleCount - 1);
            float prevX = padLeft;
            float prevY = padTop + (1f - clamp01((samples[0] - lo) / range)) * plotH;
            linePath.moveTo(prevX, prevY);
            fillPath.moveTo(prevX, h);
            fillPath.lineTo(prevX, prevY);

            for (int i = 1; i < sampleCount; i++) {
                float cx = padLeft + i * stepX;
                float cy = padTop + (1f - clamp01((samples[i] - lo) / range)) * plotH;
                float midX = (prevX + cx) * 0.5f;
                linePath.cubicTo(midX, prevY, midX, cy, cx, cy);
                fillPath.cubicTo(midX, prevY, midX, cy, cx, cy);
                prevX = cx;
                prevY = cy;
            }
            lastX = prevX;
            lastY = prevY;
            fillPath.lineTo(lastX, h);
            fillPath.close();
        }

        ensureGradient(h);
        fillPaint.setShader(cachedGradient);
        canvas.drawPath(fillPath, fillPaint);

        linePaint.setColor(accentColor);
        canvas.drawPath(linePath, linePaint);

        // Glowing endpoint dot
        dotPaint.setColor(Color.argb(75, Color.red(accentColor), Color.green(accentColor), Color.blue(accentColor)));
        canvas.drawCircle(lastX, lastY, 5.5f * density, dotPaint);
        dotPaint.setColor(accentColor);
        canvas.drawCircle(lastX, lastY, 2.8f * density, dotPaint);

        canvas.restoreToCount(saveCount);
    }

    private static float clamp01(float v) {
        return v < 0f ? 0f : (v > 1f ? 1f : v);
    }
}
