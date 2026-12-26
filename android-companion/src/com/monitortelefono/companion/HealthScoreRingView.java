package com.monitortelefono.companion;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.util.AttributeSet;
import android.view.View;

/**
 * Compact circular Health Score ring matching the PC Studio sidebar device score badge.
 */
public class HealthScoreRingView extends View {

    private final Paint fillPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint trackPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint progressPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint textPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final RectF arcRect = new RectF();

    private int ringColor = 0xFF22C55E;
    private int trackColor = 0xFF1F2D3D;
    private int fillColor = 0xFF10241B;
    private int textColor = 0xFF22C55E;
    private int score = 85;
    private float density = 1f;

    public HealthScoreRingView(Context context) {
        super(context);
        init(context);
    }

    public HealthScoreRingView(Context context, AttributeSet attrs) {
        super(context, attrs);
        init(context);
    }

    public HealthScoreRingView(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs, defStyleAttr);
        init(context);
    }

    private void init(Context context) {
        density = context.getResources().getDisplayMetrics().density;

        fillPaint.setStyle(Paint.Style.FILL);

        trackPaint.setStyle(Paint.Style.STROKE);
        trackPaint.setStrokeWidth(3.0f * density);

        progressPaint.setStyle(Paint.Style.STROKE);
        progressPaint.setStrokeWidth(3.2f * density);
        progressPaint.setStrokeCap(Paint.Cap.ROUND);

        textPaint.setTextAlign(Paint.Align.CENTER);
        textPaint.setTypeface(Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD));
        textPaint.setTextSize(13.5f * density);
    }

    public void setScore(int score) {
        int clamped = Math.max(0, Math.min(100, score));
        if (this.score != clamped) {
            this.score = clamped;
            invalidate();
        }
    }

    public void setColors(int ringColor, int trackColor, int fillColor, int textColor) {
        this.ringColor = ringColor;
        this.trackColor = trackColor;
        this.fillColor = fillColor;
        this.textColor = textColor;
        invalidate();
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        int w = getWidth();
        int h = getHeight();
        if (w <= 0 || h <= 0) return;

        float cx = w * 0.5f;
        float cy = h * 0.5f;
        float stroke = 3.2f * density;
        float radius = (Math.min(w, h) * 0.5f) - stroke * 0.65f;
        if (radius <= 0f) return;

        fillPaint.setColor(fillColor);
        canvas.drawCircle(cx, cy, radius, fillPaint);

        arcRect.set(cx - radius, cy - radius, cx + radius, cy + radius);

        trackPaint.setColor(trackColor);
        canvas.drawArc(arcRect, -90f, 360f, false, trackPaint);

        progressPaint.setColor(ringColor);
        canvas.drawArc(arcRect, -90f, (score / 100f) * 360f, false, progressPaint);

        textPaint.setColor(textColor);
        Paint.FontMetrics fm = textPaint.getFontMetrics();
        float textY = cy - (fm.ascent + fm.descent) * 0.5f;
        canvas.drawText(String.valueOf(score), cx, textY, textPaint);
    }
}
