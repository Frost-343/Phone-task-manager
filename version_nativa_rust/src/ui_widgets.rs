use super::*;

pub(super) fn apply_theme_visuals(ctx: &egui::Context, theme: AppTheme) {
    ACTIVE_THEME.store(theme.to_code(), Ordering::Relaxed);
    let p = pal();
    let rnd = Rounding::same(8.0);

    let mut style = (*ctx.style()).clone();
    style.spacing.button_padding = Vec2::new(11.0, 6.0);
    style.spacing.item_spacing = Vec2::new(7.0, 6.0);

    let mut visuals = if p.is_light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.window_fill = p.bg;
    visuals.panel_fill = p.bg;
    visuals.window_rounding = Rounding::same(12.0);
    visuals.menu_rounding = Rounding::same(10.0);
    visuals.extreme_bg_color = if p.is_light {
        Color32::WHITE
    } else {
        p.card_alt
    };
    visuals.faint_bg_color = p.faint_stripe_bg;
    visuals.widgets.noninteractive.bg_fill = p.card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.noninteractive.rounding = rnd;
    visuals.widgets.inactive.bg_fill = p.neutral_btn_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_hi);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.inactive.rounding = rnd;
    visuals.widgets.hovered.bg_fill = p.hovered_widget_bg;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.win_blue);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.hovered.rounding = rnd;
    visuals.widgets.active.bg_fill = p.win_blue;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.rounding = rnd;
    visuals.selection.bg_fill = p.selection_bg;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.text);
    style.visuals = visuals;
    ctx.set_style(style);
}

pub(super) fn load_windows_fonts(ctx: &egui::Context) {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".to_string());
    let fonts_dir = PathBuf::from(windir).join("Fonts");
    let mut defs = egui::FontDefinitions::default();
    let mut loaded_names: Vec<String> = Vec::new();

    for (name, file) in [
        ("segoe_ui", "segoeui.ttf"),
        ("segoe_sym", "seguisym.ttf"),
        ("segoe_emj", "seguiemj.ttf"),
    ] {
        let p = fonts_dir.join(file);
        if let Ok(bytes) = std::fs::read(p) {
            defs.font_data
                .insert(name.to_string(), egui::FontData::from_owned(bytes));
            loaded_names.push(name.to_string());
        }
    }

    if !loaded_names.is_empty() {
        if let Some(prop) = defs.families.get_mut(&egui::FontFamily::Proportional) {
            for (idx, name) in loaded_names.iter().enumerate() {
                prop.insert(idx, name.clone());
            }
        }
        if let Some(mono) = defs.families.get_mut(&egui::FontFamily::Monospace) {
            for name in loaded_names.iter().filter(|n| n.as_str() != "segoe_ui") {
                mono.push(name.clone());
            }
        }
        ctx.set_fonts(defs);
    }
}

pub(super) fn pill_badge(ui: &mut egui::Ui, text: &str, bg: Color32, border: Color32, fg: Color32) {
    Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .rounding(Rounding::same(4.0))
        .inner_margin(Margin::symmetric(8.0, 3.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(fg));
        });
}

pub(super) fn win10_btn(text: &str, fill: Color32) -> egui::Button<'_> {
    let p = pal();
    let is_neutral = fill == p.neutral_btn_bg;
    let fg = if is_neutral {
        p.neutral_btn_fg
    } else {
        Color32::WHITE
    };
    let border = if is_neutral {
        p.border_hi
    } else if fill == p.win_blue {
        if p.is_light {
            Color32::from_rgb(0x00, 0x50, 0x99)
        } else {
            Color32::from_rgb(0x68, 0xB4, 0xF5)
        }
    } else if fill == p.win_teal {
        if p.is_light {
            Color32::from_rgb(0x0B, 0x5E, 0x58)
        } else {
            Color32::from_rgb(0x14, 0xB8, 0xA6)
        }
    } else if fill == p.win_purple {
        if p.is_light {
            Color32::from_rgb(0x5B, 0x21, 0xB6)
        } else {
            Color32::from_rgb(0xA7, 0x8B, 0xFA)
        }
    } else if fill == p.danger_btn {
        if p.is_light {
            Color32::from_rgb(0xB9, 0x1C, 0x1C)
        } else {
            Color32::from_rgb(0xE8, 0x4A, 0x64)
        }
    } else {
        p.border_hi
    };
    egui::Button::new(RichText::new(text).size(12.0).strong().color(fg))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .rounding(Rounding::same(4.0))
        .min_size(Vec2::new(0.0, 26.0))
}

pub(super) fn paint_metric_bar_cell(
    ui: &mut egui::Ui,
    bar_pct: f64,
    bar_col: Color32,
    text: String,
) {
    let p = pal();
    let rect = ui.available_rect_before_wrap().shrink2(Vec2::new(3.0, 4.0));
    if rect.width() > 8.0 && rect.height() > 6.0 {
        let base_bg = if bar_pct >= 35.0 {
            p.heat_high
        } else if bar_pct >= 16.0 {
            p.heat_med
        } else if bar_pct >= 5.0 {
            p.heat_low
        } else {
            p.card_alt
        };
        ui.painter().rect_filled(rect, 3.0, base_bg);
        let fill_w = (rect.width() * (bar_pct.clamp(0.0, 100.0) as f32 / 100.0)).max(0.0);
        if fill_w >= 1.5 {
            let fill_rect = Rect::from_min_size(rect.min, Vec2::new(fill_w, rect.height()));
            let alpha = if p.is_light { 62 } else { 85 };
            let tint =
                Color32::from_rgba_unmultiplied(bar_col.r(), bar_col.g(), bar_col.b(), alpha);
            ui.painter().rect_filled(fill_rect, 3.0, tint);
        }
    }
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.add_space(6.0);
        ui.label(RichText::new(text).size(11.5).strong().color(p.text));
    });
}

pub(super) fn friendly_process_display(raw_name: &str, stoppable: bool) -> (&'static str, String) {
    let base = raw_name.split(':').next().unwrap_or(raw_name).trim();
    let low = base.to_ascii_lowercase();

    let known: &[(&str, &str, &str)] = &[
        ("com.whatsapp", "💬", "WhatsApp"),
        ("com.spotify.music", "🎵", "Spotify"),
        ("com.google.android.youtube", "▶", "YouTube"),
        ("com.zhiliaoapp.musically", "🎬", "TikTok"),
        ("com.ss.android.ugc.trill", "🎬", "TikTok"),
        ("com.instagram.android", "📸", "Instagram"),
        ("com.facebook.katana", "🌐", "Facebook"),
        ("com.facebook.orca", "💬", "Messenger"),
        ("org.telegram.messenger", "✈", "Telegram"),
        ("com.discord", "🎧", "Discord"),
        ("com.android.chrome", "🌐", "Google Chrome"),
        ("com.google.android.gm", "✉", "Gmail"),
        ("com.google.android.apps.maps", "🗺", "Google Maps"),
        ("com.google.android.apps.photos", "🖼", "Google Fotos"),
        ("com.android.vending", "🛍", "Google Play Store"),
        (
            "com.google.android.gms",
            "🛡",
            tr("Google Play Services", "Servicios de Google Play"),
        ),
        ("com.netflix.mediaclient", "🍿", "Netflix"),
        ("com.dts.freefireth", "🎮", "Free Fire"),
        ("com.dts.freefiremax", "🎮", "Free Fire MAX"),
        (
            "com.activision.callofduty.shooter",
            "🎮",
            "Call of Duty Mobile",
        ),
        ("com.roblox.client", "🎮", "Roblox"),
        ("com.mojang.minecraftpe", "🎮", "Minecraft"),
        ("com.miui.videoplayer", "🎬", "Mi Video"),
        ("com.miui.player", "🎵", "Mi Música"),
        ("com.miui.gallery", "🖼", tr("Gallery", "Galería")),
        ("com.miui.home", "🏠", "Launcher MIUI / HyperOS"),
        (
            "com.miui.securitycenter",
            "🛡",
            tr("Xiaomi Security", "Seguridad Xiaomi"),
        ),
        (
            "com.miui.miwallpaper",
            "🎨",
            tr("Animated Wallpapers", "Fondos animados"),
        ),
        // Honor (MagicOS) y Huawei (EMUI)
        (
            "com.hihonor.android.launcher",
            "🏠",
            "Launcher Honor MagicOS",
        ),
        (
            "com.hihonor.systemmanager",
            "🛡",
            tr("System Manager Honor", "Gestor del Sistema Honor"),
        ),
        ("com.hihonor.appmarket", "🛍", "Honor App Market"),
        ("com.hihonor.health", "❤", tr("Honor Health", "Honor Salud")),
        (
            "com.hihonor.photos",
            "🖼",
            tr("Honor Gallery", "Galería Honor"),
        ),
        (
            "com.hihonor.camera",
            "📷",
            tr("Honor Camera", "Cámara Honor"),
        ),
        (
            "com.hihonor.hiboard",
            "✨",
            tr(
                "YOYO Assistant / Suggestions",
                "Asistente YOYO / Sugerencias",
            ),
        ),
        (
            "com.huawei.android.launcher",
            "🏠",
            tr("Huawei Launcher", "Launcher Huawei"),
        ),
        (
            "com.huawei.systemmanager",
            "🛡",
            tr("Huawei Optimizer", "Optimizador Huawei"),
        ),
        ("com.huawei.appmarket", "🛍", "Huawei AppGallery"),
        // Tecno / Infinix / Itel (Transsion HiOS / XOS)
        ("com.transsion.hilauncher", "🏠", "Tecno HiOS Launcher"),
        ("com.transsion.xoslauncher", "🏠", "Infinix XOS Launcher"),
        ("com.transsion.itel.launcher", "🏠", "Itel Launcher"),
        (
            "com.transsion.phonemaster",
            "🛡",
            tr("Phone Master (Optimizer)", "Phone Master (Optimizador)"),
        ),
        (
            "com.afmobi.boomplayer",
            "🎵",
            tr("Boomplay Music", "Boomplay Música"),
        ),
        ("com.transsnet.store", "🛍", "Palm Store"),
        (
            "com.transsion.carlcare",
            "🔧",
            tr("Carlcare Support", "Carlcare Soporte"),
        ),
        ("com.transsion.smartpanel", "⚡", "Smart Panel"),
        (
            "com.transsion.camera",
            "📷",
            tr("AI Camera Tecno/Infinix", "Cámara AI Tecno/Infinix"),
        ),
        ("com.gallery20", "🖼", tr("AI Gallery", "Galería AI")),
        // Samsung / OPPO / Realme / Vivo / Motorola / Nothing
        ("com.sec.android.app.launcher", "🏠", "Samsung One UI Home"),
        (
            "com.oplus.launcher",
            "🏠",
            tr("ColorOS / Realme Launcher", "Launcher ColorOS / Realme"),
        ),
        (
            "com.bbk.launcher2",
            "🏠",
            tr("Vivo Launcher", "Launcher Vivo"),
        ),
        (
            "com.motorola.launcher3",
            "🏠",
            tr("Motorola Launcher", "Launcher Motorola"),
        ),
        ("com.nothing.launcher", "🏠", "Nothing Launcher"),
        (
            "com.android.systemui",
            "🖥",
            tr("System Interface", "Interfaz del Sistema"),
        ),
        ("com.android.settings", "⚙", tr("Settings", "Ajustes")),
        ("com.android.camera", "📷", tr("Camera", "Cámara")),
        (
            "com.monitortelefono.companion",
            "📱",
            tr("Companion Monitor", "Monitor Compañero"),
        ),
        (
            "system_server",
            "🛡",
            tr("Android Server", "Servidor de Android"),
        ),
        (
            "surfaceflinger",
            "🖥",
            tr("Graphics Compositor", "Compositor Gráfico"),
        ),
        (
            "mediaserver",
            "🎵",
            tr("Multimedia Server", "Servidor Multimedia"),
        ),
        ("logd", "📋", tr("System Log", "Registro del Sistema")),
    ];

    for (pat, ic, title) in known {
        if low == *pat {
            return (ic, (*title).to_string());
        }
    }

    if raw_name.starts_with('[') && raw_name.ends_with(']') {
        return ("⚙", raw_name.to_string());
    }
    if low.starts_with("android.hardware.") {
        let short = base.trim_start_matches("android.hardware.");
        return ("🔌", format!("Hardware · {short}"));
    }
    if stoppable && base.contains('.') {
        if let Some(last) = base.rsplit('.').next().filter(|s| s.len() >= 2) {
            let mut chars = last.chars();
            if let Some(first) = chars.next() {
                let cap = format!("{}{}", first.to_uppercase(), chars.as_str());
                return ("📱", cap);
            }
        }
        return ("📱", raw_name.to_string());
    }
    if stoppable {
        ("📱", raw_name.to_string())
    } else {
        ("🛡", raw_name.to_string())
    }
}

pub(super) fn health_accent_color(score: i32) -> Color32 {
    if score >= 80 {
        pal().win_green
    } else if score >= 58 {
        pal().win_amber
    } else {
        pal().win_red
    }
}

pub(super) fn thermal_accent_color(temp_c: f64) -> Color32 {
    if temp_c >= 43.0 {
        pal().win_red
    } else if temp_c >= 37.5 {
        pal().win_amber
    } else {
        pal().win_green
    }
}

pub(super) fn nice_rate_ceiling_kbps(peak: f64) -> f64 {
    for step in [
        64.0, 128.0, 256.0, 512.0, 1024.0, 2048.0, 5120.0, 10_240.0, 25_600.0, 51_200.0, 102_400.0,
    ] {
        if peak <= step * 0.92 {
            return step;
        }
    }
    ((peak / 10_240.0).ceil() * 10_240.0).max(64.0)
}

pub(super) fn nice_watts_ceiling(peak_w: f64) -> f64 {
    for step in [10.0, 20.0, 35.0, 50.0, 70.0, 100.0, 130.0, 160.0] {
        if peak_w <= step * 0.90 {
            return step;
        }
    }
    ((peak_w / 20.0).ceil() * 20.0).max(10.0)
}

pub(super) fn gradient_fill(
    p: &egui::Painter,
    pts: &[Pos2],
    base_y: f32,
    color: Color32,
    top_alpha: u8,
) {
    if pts.len() < 2 {
        return;
    }
    let top = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), top_alpha);
    let mut mesh = egui::epaint::Mesh::default();
    for pt in pts {
        mesh.colored_vertex(*pt, top);
        mesh.colored_vertex(Pos2::new(pt.x, base_y.max(pt.y)), Color32::TRANSPARENT);
    }
    for i in 0..(pts.len() as u32 - 1) {
        let a = i * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    p.add(egui::Shape::mesh(mesh));
}

pub(super) fn smooth_pts(pts: &[Pos2]) -> Vec<Pos2> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let mut out = Vec::with_capacity(pts.len());
    out.push(pts[0]);
    for i in 1..pts.len() - 1 {
        out.push(Pos2::new(
            pts[i].x,
            pts[i - 1].y * 0.25 + pts[i].y * 0.5 + pts[i + 1].y * 0.25,
        ));
    }
    out.push(pts[pts.len() - 1]);
    out
}

/// Sparkline con autoescala, relleno degradado, línea suavizada y punto vivo con halo.
pub(super) fn paint_spark_auto(
    p: &egui::Painter,
    rect: Rect,
    data: &VecDeque<f32>,
    color: Color32,
    min_span: f32,
) {
    p.rect_filled(rect, 8.0, pal().chart_bg);
    for i in 1..4 {
        let y = rect.top() + rect.height() * i as f32 / 4.0;
        p.line_segment(
            [
                Pos2::new(rect.left() + 6.0, y),
                Pos2::new(rect.right() - 6.0, y),
            ],
            Stroke::new(1.0_f32, pal().chart_grid),
        );
    }
    if data.len() < 2 {
        return;
    }
    let lo = data.iter().cloned().fold(f32::MAX, f32::min);
    let hi = data.iter().cloned().fold(f32::MIN, f32::max);
    let span = (hi - lo).max(min_span);
    let mid = (hi + lo) * 0.5;
    let (lo, hi) = ((mid - span * 0.6).max(0.0_f32.min(lo)), mid + span * 0.6);
    let inner = rect.shrink2(Vec2::new(6.0, 7.0));
    let raw: Vec<Pos2> = data
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = inner.left() + (i as f32 / (data.len() - 1) as f32) * inner.width();
            let t = ((*v - lo) / (hi - lo)).clamp(0.0, 1.0);
            Pos2::new(x, inner.bottom() - t * inner.height())
        })
        .collect();
    let pts = smooth_pts(&smooth_pts(&raw));
    gradient_fill(p, &pts, rect.bottom() - 1.0, color, 90);
    p.add(egui::Shape::line(pts.clone(), Stroke::new(2.0_f32, color)));
    if let Some(last) = pts.last() {
        p.circle_filled(
            *last,
            6.5,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 50),
        );
        p.circle_filled(*last, 3.2, color);
    }
}

pub(super) fn paint_spark_area(
    p: &egui::Painter,
    rect: Rect,
    data: &VecDeque<f32>,
    color: Color32,
    fill_alpha: u8,
) {
    if data.len() < 2 {
        return;
    }
    let pts: Vec<Pos2> = data
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = rect.left() + 2.0 + (i as f32 / (data.len() - 1) as f32) * (rect.width() - 4.0);
            let y = rect.bottom() - 2.0 - (v.clamp(0.0, 100.0) / 100.0) * (rect.height() - 4.0);
            Pos2::new(x, y)
        })
        .collect();
    if fill_alpha > 0 {
        gradient_fill(
            p,
            &pts,
            rect.bottom() - 2.0,
            color,
            fill_alpha.saturating_add(30),
        );
    }
    p.add(egui::Shape::line(pts, Stroke::new(1.6_f32, color)));
}

pub(super) fn clip_text_to_px(
    p: &egui::Painter,
    text: &str,
    font_size: f32,
    max_px: f32,
) -> String {
    if max_px <= 12.0 || text.is_empty() {
        return String::new();
    }
    let font = FontId::proportional(font_size);
    if p.layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE)
        .size()
        .x
        <= max_px
    {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    let mut best = 0usize;
    while lo <= hi {
        let mid = (lo + hi) / 2;
        let cand: String = chars[..mid].iter().chain(std::iter::once(&'…')).collect();
        let w = p
            .layout_no_wrap(cand, font.clone(), Color32::WHITE)
            .size()
            .x;
        if w <= max_px {
            best = mid;
            lo = mid + 1;
        } else if mid == 0 {
            break;
        } else {
            hi = mid - 1;
        }
    }
    chars[..best].iter().chain(std::iter::once(&'…')).collect()
}

pub(super) fn compact_seg_btn(
    ui: &mut egui::Ui,
    label: &str,
    active: bool,
    accent: Color32,
    min_w: f32,
) -> bool {
    let (fill, fg, stroke) = if active {
        (accent, Color32::WHITE, Stroke::new(1.0_f32, accent))
    } else {
        (
            pal().card_alt,
            pal().muted,
            Stroke::new(1.0_f32, pal().border),
        )
    };
    ui.add(
        egui::Button::new(RichText::new(label).size(10.8).strong().color(fg))
            .fill(fill)
            .stroke(stroke)
            .rounding(Rounding::same(4.0))
            .min_size(Vec2::new(min_w, 22.0)),
    )
    .clicked()
}

#[allow(dead_code)]
pub(super) fn paint_sidebar_thumb(
    p: &egui::Painter,
    rect: Rect,
    thumb: SidebarThumb<'_>,
    color: Color32,
) {
    p.rect_filled(rect, 3.0, pal().chart_bg);
    p.rect_stroke(rect, 3.0, Stroke::new(1.0_f32, color.gamma_multiply(0.55)));

    match thumb {
        SidebarThumb::Spark { data, red_marker } => {
            let mid_y = rect.center().y;
            p.line_segment(
                [
                    Pos2::new(rect.left() + 2.0, mid_y),
                    Pos2::new(rect.right() - 2.0, mid_y),
                ],
                Stroke::new(1.0_f32, pal().chart_grid),
            );
            paint_spark_area(p, rect, data, color, 40);
            if let Some(pct) = red_marker {
                let y =
                    rect.bottom() - 2.0 - (pct.clamp(0.0, 100.0) / 100.0) * (rect.height() - 4.0);
                let red_col = if pal().is_light {
                    Color32::from_rgb(0xDC, 0x26, 0x26)
                } else {
                    Color32::from_rgb(0xFF, 0x35, 0x48)
                };
                p.line_segment(
                    [
                        Pos2::new(rect.left() + 2.0, y),
                        Pos2::new(rect.right() - 2.0, y),
                    ],
                    Stroke::new(1.5_f32, red_col),
                );
            }
        }
        SidebarThumb::Overview { cpu, ram, bat, sto } => {
            let vals = [
                (cpu, pal().win_blue),
                (ram, pal().win_purple),
                (bat, pal().win_green),
                (sto, pal().win_teal),
            ];
            let pad = 4.5;
            let gap = 3.0;
            let bw = ((rect.width() - pad * 2.0 - gap * 3.0) / 4.0).max(3.5);
            let max_h = rect.height() - 8.0;
            for (i, (v, c)) in vals.iter().enumerate() {
                let x = rect.left() + pad + i as f32 * (bw + gap);
                let bh = ((v.clamp(5.0, 100.0) / 100.0) * max_h).max(3.0);
                let br = Rect::from_min_max(
                    Pos2::new(x, rect.bottom() - 4.0 - bh),
                    Pos2::new(x + bw, rect.bottom() - 4.0),
                );
                p.rect_filled(br, 1.5, *c);
            }
        }
        SidebarThumb::Gauge { pct } => {
            let clamped = pct.clamp(0.0, 100.0);
            let bar_r = Rect::from_min_max(
                Pos2::new(rect.left() + 4.0, rect.bottom() - 9.0),
                Pos2::new(rect.right() - 4.0, rect.bottom() - 4.5),
            );
            p.rect_filled(bar_r, 2.0, pal().chart_grid);
            let fw = bar_r.width() * (clamped / 100.0);
            if fw > 0.5 {
                p.rect_filled(
                    Rect::from_min_size(bar_r.min, Vec2::new(fw, bar_r.height())),
                    2.0,
                    color,
                );
            }
            p.text(
                Pos2::new(rect.center().x, rect.top() + 11.0),
                egui::Align2::CENTER_CENTER,
                format!("{clamped:.0}%"),
                FontId::proportional(10.0),
                pal().text,
            );
        }
        SidebarThumb::MultiSpark {
            s1,
            c1,
            s2,
            c2,
            s3,
            c3,
        } => {
            paint_spark_area(p, rect, s1, c1, 0);
            paint_spark_area(p, rect, s2, c2, 0);
            paint_spark_area(p, rect, s3, c3, 0);
        }
    }
}

#[allow(dead_code, clippy::too_many_arguments)]
pub(super) fn draw_bento_metric_card(
    ui: &mut egui::Ui,
    size: Vec2,
    title: &str,
    big_value: &str,
    line1: &str,
    line2: &str,
    accent: Color32,
    spark: Option<&VecDeque<f32>>,
    bar_pct: f32,
    red_marker: Option<f32>,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let p = ui.painter_at(rect);
    let bg = if hovered {
        pal().selected_tile_bg
    } else {
        pal().card_alt
    };
    let border = if hovered {
        Stroke::new(1.5_f32, accent)
    } else {
        Stroke::new(1.0_f32, pal().border)
    };
    p.rect_filled(rect, 6.0, bg);
    p.rect_stroke(rect, 6.0, border);

    let top_accent = Rect::from_min_max(
        Pos2::new(rect.left() + 8.0, rect.top() + 1.5),
        Pos2::new(rect.right() - 8.0, rect.top() + 3.5),
    );
    p.rect_filled(
        top_accent,
        1.5,
        accent.gamma_multiply(if hovered { 0.95 } else { 0.55 }),
    );

    let val_gal = p.layout_no_wrap(big_value.to_string(), FontId::proportional(15.5), accent);
    let val_w = val_gal.size().x;
    p.galley(
        Pos2::new(
            (rect.right() - 10.0 - val_w).max(rect.left() + 10.0),
            rect.top() + 8.0,
        ),
        val_gal,
        accent,
    );

    let title_max_px = (rect.width() - 24.0 - val_w - 8.0).max(30.0);
    p.text(
        Pos2::new(rect.left() + 10.0, rect.top() + 9.5),
        egui::Align2::LEFT_TOP,
        clip_text_to_px(&p, title, 12.2, title_max_px),
        FontId::proportional(12.2),
        pal().text,
    );

    let inner_text_px = (rect.width() - 20.0).max(30.0);
    p.text(
        Pos2::new(rect.left() + 10.0, rect.top() + 29.0),
        egui::Align2::LEFT_TOP,
        clip_text_to_px(&p, line1, 10.8, inner_text_px),
        FontId::proportional(10.8),
        pal().text.gamma_multiply(0.88),
    );
    p.text(
        Pos2::new(rect.left() + 10.0, rect.top() + 44.5),
        egui::Align2::LEFT_TOP,
        clip_text_to_px(&p, line2, 10.2, inner_text_px),
        FontId::proportional(10.2),
        pal().muted,
    );

    let graph_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 9.0, rect.top() + 62.0),
        Pos2::new(rect.right() - 9.0, rect.bottom() - 8.0),
    );
    if graph_rect.height() >= 20.0 {
        p.rect_filled(graph_rect, 4.0, pal().chart_bg);
        p.rect_stroke(
            graph_rect,
            4.0,
            Stroke::new(1.0_f32, accent.gamma_multiply(0.35)),
        );
        if let Some(sp) = spark {
            for pct_g in [25.0_f32, 50.0, 75.0] {
                let gy = graph_rect.bottom() - (pct_g / 100.0) * graph_rect.height();
                p.line_segment(
                    [
                        Pos2::new(graph_rect.left() + 2.0, gy),
                        Pos2::new(graph_rect.right() - 2.0, gy),
                    ],
                    Stroke::new(1.0_f32, pal().chart_grid),
                );
            }
            paint_spark_area(&p, graph_rect, sp, accent, 44);
            if let Some(rm) = red_marker {
                let ry = graph_rect.bottom()
                    - 2.0
                    - (rm.clamp(0.0, 100.0) / 100.0) * (graph_rect.height() - 4.0);
                let red_col = if pal().is_light {
                    Color32::from_rgb(0xDC, 0x26, 0x26)
                } else {
                    Color32::from_rgb(0xFF, 0x35, 0x48)
                };
                p.line_segment(
                    [
                        Pos2::new(graph_rect.left() + 2.0, ry),
                        Pos2::new(graph_rect.right() - 2.0, ry),
                    ],
                    Stroke::new(1.5_f32, red_col),
                );
            }
        } else {
            let clamped = bar_pct.clamp(0.0, 100.0);
            let b_rect = Rect::from_min_max(
                Pos2::new(graph_rect.left() + 12.0, graph_rect.center().y - 10.0),
                Pos2::new(graph_rect.right() - 12.0, graph_rect.center().y + 8.0),
            );
            p.rect_filled(b_rect, 4.0, pal().chart_grid);
            let fw = b_rect.width() * (clamped / 100.0);
            if fw > 1.0 {
                p.rect_filled(
                    Rect::from_min_size(b_rect.min, Vec2::new(fw, b_rect.height())),
                    4.0,
                    accent,
                );
            }
            for tick in [0.25_f32, 0.50, 0.75] {
                let tx = b_rect.left() + b_rect.width() * tick;
                p.line_segment(
                    [Pos2::new(tx, b_rect.top()), Pos2::new(tx, b_rect.bottom())],
                    Stroke::new(1.0_f32, pal().chart_bg.gamma_multiply(0.55)),
                );
            }
            p.text(
                b_rect.center(),
                egui::Align2::CENTER_CENTER,
                if is_en() {
                    format!(
                        "{clamped:.0}% used · {:.0}% free",
                        (100.0 - clamped).max(0.0)
                    )
                } else {
                    format!(
                        "{clamped:.0}% ocupado · {:.0}% libre",
                        (100.0 - clamped).max(0.0)
                    )
                },
                FontId::proportional(10.2),
                if clamped > 45.0 && !pal().is_light {
                    Color32::WHITE
                } else {
                    pal().text
                },
            );
            let hint_fit = clip_text_to_px(
                &p,
                tr(
                    "Click to open /sdcard and cache inspector →",
                    "Clic para abrir inspector de /sdcard y caché →",
                ),
                9.8,
                (graph_rect.width() - 16.0).max(20.0),
            );
            p.text(
                Pos2::new(graph_rect.center().x, graph_rect.bottom() - 5.0),
                egui::Align2::CENTER_BOTTOM,
                hint_fit,
                FontId::proportional(9.8),
                pal().muted,
            );
        }
    }

    resp.clicked()
}

pub(super) struct PerfChartSeries<'a> {
    pub(super) label: &'a str,
    pub(super) color: Color32,
    pub(super) values: &'a [f64],
    pub(super) fill_alpha: u8,
    pub(super) unit_suffix: &'a str,
    pub(super) decimals: usize,
}

pub(super) struct PerfChartRefLine {
    pub(super) value: f64,
    pub(super) color: Color32,
    pub(super) tag: Option<String>,
    pub(super) prominent: bool,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_interactive_perf_chart(
    ui: &mut egui::Ui,
    chart_h: f32,
    samples: &[HistorySample],
    y_min: f64,
    y_max: f64,
    border_accent: Color32,
    y_label_fmt: &dyn Fn(f64) -> String,
    series: &[PerfChartSeries<'_>],
    ref_lines: &[PerfChartRefLine],
    extra_hover: Option<&dyn Fn(&HistorySample) -> String>,
) {
    let chart_w = ui.available_width().max(220.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(chart_w, chart_h), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 5.0, pal().chart_bg);
    p.rect_stroke(
        rect,
        5.0,
        Stroke::new(1.0_f32, border_accent.gamma_multiply(0.55)),
    );

    let top_sample_lbl = y_label_fmt(y_max);
    let pad_l = if top_sample_lbl.len() > 5 { 58.0 } else { 44.0 };
    let pad_r = 16.0;
    let pad_t = 22.0;
    let pad_b = 22.0;
    let pw = (rect.width() - pad_l - pad_r).max(40.0);
    let ph = (rect.height() - pad_t - pad_b).max(40.0);
    let plot_rect = Rect::from_min_size(
        Pos2::new(rect.left() + pad_l, rect.top() + pad_t),
        Vec2::new(pw, ph),
    );
    let span_y = (y_max - y_min).max(0.001);

    // 1. Cuadrícula vertical y horizontal estilo Task Manager
    let grid_col = pal().chart_grid;
    for i in 0..=10 {
        let x = plot_rect.left() + (i as f32 / 10.0) * pw;
        p.line_segment(
            [
                Pos2::new(x, plot_rect.top()),
                Pos2::new(x, plot_rect.bottom()),
            ],
            Stroke::new(1.0_f32, grid_col),
        );
    }
    for step in 0..=4 {
        let frac = step as f64 / 4.0;
        let val = y_min + frac * span_y;
        let y = plot_rect.bottom() - (frac as f32) * ph;
        p.line_segment(
            [
                Pos2::new(plot_rect.left(), y),
                Pos2::new(plot_rect.right(), y),
            ],
            Stroke::new(1.0_f32, grid_col),
        );
        p.text(
            Pos2::new(plot_rect.left() - 6.0, y),
            egui::Align2::RIGHT_CENTER,
            y_label_fmt(val),
            FontId::proportional(10.0),
            pal().muted,
        );
    }

    // 2. Leyenda compacta en esquina superior derecha del lienzo
    if !series.is_empty() {
        let mut lx = plot_rect.right();
        for s in series.iter().rev() {
            let last_v = s.values.last().copied().unwrap_or(0.0);
            let txt = if s.unit_suffix == " KB/s" {
                format!("{} ({})", s.label, format_rate_kbps(last_v))
            } else {
                format!("{} ({:.*}{})", s.label, s.decimals, last_v, s.unit_suffix)
            };
            let gal = p.layout_no_wrap(txt, FontId::proportional(10.5), pal().text);
            let item_w = gal.size().x + 14.0;
            lx -= item_w;
            if lx >= plot_rect.left() {
                p.circle_filled(Pos2::new(lx + 4.0, rect.top() + 11.0), 3.5, s.color);
                p.galley(Pos2::new(lx + 11.0, rect.top() + 4.0), gal, pal().text);
                lx -= 10.0;
            }
        }
    }

    // 3. Curvas + relleno translúcido + punto vivo final
    if samples.len() >= 2 {
        let n = samples.len();
        for s in series {
            if s.values.len() < 2 {
                continue;
            }
            let pts: Vec<Pos2> = s
                .values
                .iter()
                .enumerate()
                .map(|(i, &v)| {
                    let x = plot_rect.left() + (i as f32 / (n - 1) as f32) * pw;
                    let norm = ((v - y_min) / span_y).clamp(0.0, 1.0) as f32;
                    let y = plot_rect.bottom() - norm * ph;
                    Pos2::new(x, y)
                })
                .collect();

            if s.fill_alpha > 0 {
                gradient_fill(
                    &p,
                    &pts,
                    plot_rect.bottom(),
                    s.color,
                    s.fill_alpha.saturating_add(55),
                );
            }
            let pts = smooth_pts(&pts);
            p.add(egui::Shape::line(
                pts.clone(),
                Stroke::new(2.2_f32, s.color),
            ));
            if let Some(&last_pt) = pts.last() {
                p.circle_filled(last_pt, 7.0, s.color.gamma_multiply(0.22));
                p.circle_filled(last_pt, 3.4, s.color);
            }
        }

        // Marcas temporales en eje X (inicio, mitad y actual)
        p.text(
            Pos2::new(plot_rect.left(), rect.bottom() - 5.0),
            egui::Align2::LEFT_BOTTOM,
            &samples.first().unwrap().time_str,
            FontId::proportional(10.0),
            pal().muted,
        );
        if samples.len() >= 6 {
            let mid_s = &samples[samples.len() / 2];
            p.text(
                Pos2::new(plot_rect.center().x, rect.bottom() - 5.0),
                egui::Align2::CENTER_BOTTOM,
                &mid_s.time_str,
                FontId::proportional(10.0),
                pal().muted.gamma_multiply(0.8),
            );
        }
        p.text(
            Pos2::new(plot_rect.right(), rect.bottom() - 5.0),
            egui::Align2::RIGHT_BOTTOM,
            &samples.last().unwrap().time_str,
            FontId::proportional(10.0),
            pal().muted,
        );
    } else {
        p.text(
            plot_rect.center(),
            egui::Align2::CENTER_CENTER,
            tr(
                "Collecting real-time samples...",
                "Recopilando muestras en tiempo real...",
            ),
            FontId::proportional(13.0),
            pal().muted,
        );
    }

    // 4. Líneas de referencia (ej. línea roja de nivel actual en Batería o umbrales térmicos)
    for rl in ref_lines {
        if rl.value < y_min || rl.value > y_max {
            continue;
        }
        let norm = ((rl.value - y_min) / span_y).clamp(0.0, 1.0) as f32;
        let y_ref = plot_rect.bottom() - norm * ph;
        if rl.prominent {
            p.line_segment(
                [
                    Pos2::new(plot_rect.left(), y_ref),
                    Pos2::new(plot_rect.right(), y_ref),
                ],
                Stroke::new(5.0_f32, rl.color.gamma_multiply(0.18)),
            );
            p.line_segment(
                [
                    Pos2::new(plot_rect.left(), y_ref),
                    Pos2::new(plot_rect.right(), y_ref),
                ],
                Stroke::new(2.0_f32, rl.color),
            );
            p.circle_filled(Pos2::new(plot_rect.right(), y_ref), 4.0, rl.color);
            p.circle_stroke(
                Pos2::new(plot_rect.right(), y_ref),
                4.0,
                Stroke::new(1.0_f32, Color32::WHITE),
            );
        } else {
            p.line_segment(
                [
                    Pos2::new(plot_rect.left(), y_ref),
                    Pos2::new(plot_rect.right(), y_ref),
                ],
                Stroke::new(1.2_f32, rl.color),
            );
        }

        if let Some(tag_txt) = &rl.tag {
            let fg = if rl.prominent {
                Color32::WHITE
            } else {
                pal().text
            };
            let bg = if rl.prominent {
                rl.color
            } else {
                pal().card_alt
            };
            let galley = p.layout_no_wrap(tag_txt.clone(), FontId::proportional(10.5), fg);
            let tag_w = galley.size().x + 10.0;
            let tag_h = galley.size().y + 4.0;
            let tag_y = if y_ref - tag_h - 4.0 >= plot_rect.top() {
                y_ref - tag_h - 4.0
            } else {
                y_ref + 4.0
            };
            let tag_x = if rl.prominent {
                (plot_rect.right() - tag_w - 6.0).max(plot_rect.left() + 4.0)
            } else {
                plot_rect.left() + 6.0
            };
            let tag_rect = Rect::from_min_size(Pos2::new(tag_x, tag_y), Vec2::new(tag_w, tag_h));
            p.rect_filled(tag_rect, 3.0, bg);
            if !rl.prominent {
                p.rect_stroke(tag_rect, 3.0, Stroke::new(1.0_f32, rl.color));
            }
            p.galley(
                Pos2::new(tag_rect.left() + 5.0, tag_rect.top() + 2.0),
                galley,
                fg,
            );
        }
    }

    // 5. Mirilla interactiva (Crosshair + HUD Tooltip al pasar el cursor)
    if samples.len() >= 2 {
        if let Some(hpos) = resp.hover_pos() {
            if plot_rect.contains(hpos) {
                let n = samples.len();
                let rel_x = ((hpos.x - plot_rect.left()) / pw).clamp(0.0, 1.0);
                let idx = ((rel_x * (n - 1) as f32).round() as usize).min(n - 1);
                let sx = plot_rect.left() + (idx as f32 / (n - 1) as f32) * pw;
                let samp = &samples[idx];
                let age_s = (samples.last().unwrap().epoch_sec - samp.epoch_sec).max(0.0) as i64;

                // Línea vertical guía
                p.line_segment(
                    [
                        Pos2::new(sx, plot_rect.top()),
                        Pos2::new(sx, plot_rect.bottom()),
                    ],
                    Stroke::new(1.2_f32, pal().text.gamma_multiply(0.45)),
                );

                let mut lines: Vec<(Color32, String)> = Vec::with_capacity(series.len() + 2);
                lines.push((
                    pal().text,
                    if age_s > 0 {
                        if is_en() {
                            format!("🕒 {} (ago {age_s}s)", samp.time_str)
                        } else {
                            format!("🕒 {} (hace {age_s}s)", samp.time_str)
                        }
                    } else {
                        if is_en() {
                            format!("🕒 {} (current)", samp.time_str)
                        } else {
                            format!("🕒 {} (actual)", samp.time_str)
                        }
                    },
                ));

                for s in series {
                    if let Some(&val) = s.values.get(idx) {
                        let norm = ((val - y_min) / span_y).clamp(0.0, 1.0) as f32;
                        let sy = plot_rect.bottom() - norm * ph;
                        p.circle_filled(Pos2::new(sx, sy), 4.5, s.color);
                        p.circle_stroke(
                            Pos2::new(sx, sy),
                            4.5,
                            Stroke::new(1.5_f32, pal().chart_bg),
                        );
                        let formatted = if s.unit_suffix == " KB/s" {
                            format!("{}: {}", s.label, format_rate_kbps(val))
                        } else {
                            format!("{}: {:.*}{}", s.label, s.decimals, val, s.unit_suffix)
                        };
                        lines.push((s.color, formatted));
                    }
                }

                if let Some(extra_fn) = extra_hover {
                    let ext = extra_fn(samp);
                    if !ext.is_empty() {
                        lines.push((pal().muted, ext));
                    }
                }

                // Medimos ancho/alto del HUD flotante
                let mut max_w = 120.0_f32;
                let line_h = 16.0_f32;
                let mut galleys = Vec::with_capacity(lines.len());
                for (i, (c, txt)) in lines.into_iter().enumerate() {
                    let font = FontId::proportional(if i == 0 { 11.0 } else { 10.8 });
                    let gal = p.layout_no_wrap(txt, font, c);
                    max_w = max_w.max(gal.size().x + 18.0);
                    galleys.push((c, gal));
                }
                let box_h = galleys.len() as f32 * line_h + 10.0;
                let box_x = if sx + 12.0 + max_w <= plot_rect.right() {
                    sx + 12.0
                } else {
                    (sx - 12.0 - max_w).max(plot_rect.left() + 4.0)
                };
                let box_y = (hpos.y - box_h * 0.5).clamp(
                    plot_rect.top() + 4.0,
                    (plot_rect.bottom() - box_h - 4.0).max(plot_rect.top() + 4.0),
                );
                let tip_rect =
                    Rect::from_min_size(Pos2::new(box_x, box_y), Vec2::new(max_w, box_h));

                p.rect_filled(
                    tip_rect.translate(Vec2::new(2.0, 2.0)),
                    5.0,
                    Color32::from_black_alpha(70),
                );
                p.rect_filled(tip_rect, 5.0, pal().card_bg);
                p.rect_stroke(tip_rect, 5.0, Stroke::new(1.0_f32, pal().border_hi));
                for (i, (c, gal)) in galleys.into_iter().enumerate() {
                    p.galley(
                        Pos2::new(
                            tip_rect.left() + 9.0,
                            tip_rect.top() + 5.0 + i as f32 * line_h,
                        ),
                        gal,
                        c,
                    );
                }
            }
        }
    }
}

pub(super) fn render_cpu_cores_mini_strip(ui: &mut egui::Ui, stats: &PhoneStats, height: f32) {
    let full_w = ui.available_width().max(180.0);
    let (outer, _) = ui.allocate_exact_size(Vec2::new(full_w, height), Sense::hover());
    let p = ui.painter_at(outer);
    p.rect_filled(outer, 4.0, pal().card_alt);
    p.rect_stroke(outer, 4.0, Stroke::new(1.0_f32, pal().border));

    let rect = outer.shrink2(Vec2::new(7.0, 5.0));
    let n = stats.cpu_cores_live.len().max(1);
    let gap = 5.0;
    let item_w = ((rect.width() - gap * (n as f32 - 1.0)) / n as f32).max(24.0);

    for (i, core) in stats.cpu_cores_live.iter().enumerate() {
        let x = rect.left() + i as f32 * (item_w + gap);
        let ir = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(item_w, rect.height()));
        p.rect_filled(ir, 3.0, pal().card_bg);
        let pct = core.effective_pct() as f32;
        let col = if pct >= 85.0 {
            pal().rust_orange
        } else if pct >= 55.0 {
            pal().win_amber
        } else {
            pal().win_blue
        };
        let bar_r = Rect::from_min_max(
            Pos2::new(ir.left() + 3.0, ir.bottom() - 6.5),
            Pos2::new(ir.right() - 3.0, ir.bottom() - 2.5),
        );
        p.rect_filled(bar_r, 1.5, pal().chart_grid);
        let fw = bar_r.width() * (pct / 100.0).clamp(0.0, 1.0);
        if fw > 0.5 {
            p.rect_filled(
                Rect::from_min_size(bar_r.min, Vec2::new(fw, bar_r.height())),
                1.5,
                col,
            );
        }
        let lbl = if item_w >= 72.0 && core.cur_mhz > 0 {
            format!("C{} {:.1}G", core.index, core.cur_mhz as f64 / 1000.0)
        } else {
            format!("C{} {pct:.0}%", core.index)
        };
        p.text(
            Pos2::new(ir.center().x, ir.top() + 2.5),
            egui::Align2::CENTER_TOP,
            clip_text_to_px(&p, &lbl, 9.6, (item_w - 4.0).max(16.0)),
            FontId::proportional(9.6),
            pal().text,
        );
    }
}

pub(super) fn render_memory_composition_bar(ui: &mut egui::Ui, stats: &PhoneStats, height: f32) {
    let full_w = ui.available_width().max(200.0);
    let (outer, resp) = ui.allocate_exact_size(Vec2::new(full_w, height), Sense::hover());
    let p = ui.painter_at(outer);
    p.rect_filled(outer, 4.0, pal().card_alt);
    p.rect_stroke(outer, 4.0, Stroke::new(1.0_f32, pal().border));

    let total = stats.ram_total_mb.max(1) as f32;
    let in_use_f = (stats.ram_in_use_mb.max(0) as f32 / total).clamp(0.0, 1.0);
    let cache_f = (stats.ram_cached_mb.max(0) as f32 / total).clamp(0.0, 1.0 - in_use_f);

    let left_txt = if is_en() {
        format!(
            "Breakdown:  ■ Used {} MB   ·   ■ Cache {} MB   ·   ■ Free {} MB",
            stats.ram_in_use_mb, stats.ram_cached_mb, stats.ram_strict_free_mb
        )
    } else {
        format!(
            "Composición:  ■ En uso {} MB   ·   ■ Caché {} MB   ·   ■ Libre {} MB",
            stats.ram_in_use_mb, stats.ram_cached_mb, stats.ram_strict_free_mb
        )
    };
    let swap_txt = if stats.swap_total_mb > 0 {
        let sw_pct =
            ((stats.swap_used_mb as f64 / stats.swap_total_mb as f64) * 100.0).clamp(0.0, 100.0);
        format!(
            "ZRAM: {}/{} MB ({sw_pct:.0}%)",
            stats.swap_used_mb, stats.swap_total_mb
        )
    } else {
        String::new()
    };

    let mut swap_w = 0.0;
    if !swap_txt.is_empty() {
        let sg = p.layout_no_wrap(swap_txt, FontId::proportional(10.2), pal().win_amber);
        swap_w = sg.size().x + 12.0;
        p.galley(
            Pos2::new(outer.right() - 9.0 - sg.size().x, outer.top() + 6.0),
            sg,
            pal().win_amber,
        );
    }

    let left_max = (outer.width() - 18.0 - swap_w).max(60.0);
    p.text(
        Pos2::new(outer.left() + 9.0, outer.top() + 6.0),
        egui::Align2::LEFT_TOP,
        clip_text_to_px(&p, &left_txt, 10.2, left_max),
        FontId::proportional(10.2),
        pal().text,
    );

    let bar_r = Rect::from_min_max(
        Pos2::new(outer.left() + 9.0, outer.bottom() - 17.0),
        Pos2::new(outer.right() - 9.0, outer.bottom() - 6.0),
    );
    p.rect_filled(bar_r, 3.0, pal().chart_bg);

    let w_use = bar_r.width() * in_use_f;
    let w_cache = bar_r.width() * cache_f;
    if w_use > 0.5 {
        p.rect_filled(
            Rect::from_min_size(bar_r.min, Vec2::new(w_use, bar_r.height())),
            2.5,
            pal().win_purple,
        );
    }
    if w_cache > 0.5 {
        p.rect_filled(
            Rect::from_min_size(
                Pos2::new(bar_r.left() + w_use, bar_r.top()),
                Vec2::new(w_cache, bar_r.height()),
            ),
            0.0,
            pal().win_blue.gamma_multiply(0.75),
        );
    }
    p.rect_stroke(bar_r, 3.0, Stroke::new(1.0_f32, pal().border_hi));
    let hover_txt = if is_en() {
        format!(
            "Physical Memory ({} MB)\n• Active in use (Apps + System): {} MB\n• Reclaimable cache (MemAvailable - MemFree): {} MB\n• Unallocated free: {} MB",
            stats.ram_total_mb, stats.ram_in_use_mb, stats.ram_cached_mb, stats.ram_strict_free_mb
        )
    } else {
        format!(
            "Memoria Física ({} MB)\n• En uso activo (Apps + Sistema): {} MB\n• En caché reclamable (MemAvailable - MemFree): {} MB\n• Libre sin asignar: {} MB",
            stats.ram_total_mb, stats.ram_in_use_mb, stats.ram_cached_mb, stats.ram_strict_free_mb
        )
    };
    resp.on_hover_text(hover_txt);
}

#[allow(dead_code)]
pub(super) fn draw_kpi_stat_card(
    ui: &mut egui::Ui,
    size: Vec2,
    label: &str,
    value: &str,
    sub: &str,
    accent: Color32,
) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 5.0, pal().card_alt);
    p.rect_stroke(rect, 5.0, Stroke::new(1.0_f32, pal().border));
    let left_bar = Rect::from_min_max(
        Pos2::new(rect.left() + 1.5, rect.top() + 6.0),
        Pos2::new(rect.left() + 4.5, rect.bottom() - 6.0),
    );
    p.rect_filled(left_bar, 1.5, accent);

    let max_px = (rect.width() - 18.0).max(24.0);
    p.text(
        Pos2::new(rect.left() + 10.0, rect.top() + 6.5),
        egui::Align2::LEFT_TOP,
        clip_text_to_px(&p, label, 10.2, max_px),
        FontId::proportional(10.2),
        pal().muted,
    );
    p.text(
        Pos2::new(rect.left() + 10.0, rect.top() + 23.0),
        egui::Align2::LEFT_TOP,
        clip_text_to_px(&p, value, 13.5, max_px),
        FontId::proportional(13.5),
        pal().text,
    );
    p.text(
        Pos2::new(rect.left() + 10.0, rect.bottom() - 6.5),
        egui::Align2::LEFT_BOTTOM,
        clip_text_to_px(&p, sub, 9.8, max_px),
        FontId::proportional(9.8),
        pal().muted,
    );
}

#[allow(dead_code, clippy::too_many_arguments)]
pub(super) fn draw_kpi_action_card<F: FnOnce()>(
    ui: &mut egui::Ui,
    size: Vec2,
    label: &str,
    btn_text: &str,
    sub: &str,
    accent: Color32,
    enabled: bool,
    on_click: F,
) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 5.0, pal().card_alt);
    p.rect_stroke(rect, 5.0, Stroke::new(1.0_f32, pal().border));
    let left_bar = Rect::from_min_max(
        Pos2::new(rect.left() + 1.5, rect.top() + 6.0),
        Pos2::new(rect.left() + 4.5, rect.bottom() - 6.0),
    );
    p.rect_filled(left_bar, 1.5, accent);

    let max_px = (rect.width() - 18.0).max(24.0);
    p.text(
        Pos2::new(rect.left() + 10.0, rect.top() + 5.5),
        egui::Align2::LEFT_TOP,
        clip_text_to_px(&p, label, 10.0, max_px),
        FontId::proportional(10.0),
        pal().muted,
    );
    p.text(
        Pos2::new(rect.left() + 10.0, rect.bottom() - 5.0),
        egui::Align2::LEFT_BOTTOM,
        clip_text_to_px(&p, sub, 9.5, max_px),
        FontId::proportional(9.5),
        pal().muted,
    );

    let btn_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 10.0, rect.top() + 21.0),
        Pos2::new(rect.right() - 8.0, rect.bottom() - 18.0),
    );
    let widget = if enabled {
        win10_btn(btn_text, accent).min_size(btn_rect.size())
    } else {
        egui::Button::new(RichText::new(btn_text).size(11.0).color(pal().muted))
            .fill(pal().neutral_btn_bg)
            .stroke(Stroke::new(1.0_f32, pal().border))
            .rounding(Rounding::same(3.0))
            .sense(Sense::hover())
            .min_size(btn_rect.size())
    };
    if ui.put(btn_rect, widget).clicked() && enabled {
        on_click();
    }
}

#[allow(dead_code)]
pub(super) fn sync_col_widths(
    widths: &mut [f32],
    mins: &[f32],
    flex_idx: usize,
    usable_w: f32,
    last_w: &mut f32,
) {
    if (*last_w - usable_w).abs() <= 1.0 {
        return;
    }
    let others_sum: f32 = widths
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != flex_idx)
        .map(|(_, w)| *w)
        .sum();
    if usable_w >= others_sum + mins[flex_idx] {
        widths[flex_idx] = usable_w - others_sum;
    } else {
        let total: f32 = widths.iter().sum::<f32>().max(1.0);
        let factor = usable_w / total;
        for (i, w) in widths.iter_mut().enumerate() {
            *w = (*w * factor).max(mins[i]);
        }
        let new_sum: f32 = widths.iter().sum();
        if new_sum > usable_w {
            let excess = new_sum - usable_w;
            widths[flex_idx] = (widths[flex_idx] - excess).max(mins[flex_idx]);
        }
    }
    *last_w = usable_w;
}

#[allow(dead_code)]
pub(super) fn col_resize_divider(
    ui: &mut egui::Ui,
    widths: &mut [f32],
    mins: &[f32],
    left_idx: usize,
    height: f32,
) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(7.0, height), Sense::drag());
    let active = resp.hovered() || resp.dragged();
    let line_col = if active {
        pal().win_blue
    } else {
        pal().border_hi
    };
    let x = rect.center().x;
    ui.painter().line_segment(
        [
            Pos2::new(x, rect.top() + 5.0),
            Pos2::new(x, rect.bottom() - 5.0),
        ],
        Stroke::new(if active { 2.0_f32 } else { 1.0_f32 }, line_col),
    );
    if active {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    if resp.dragged() && left_idx + 1 < widths.len() {
        let dx = resp.drag_delta().x;
        let pair = widths[left_idx] + widths[left_idx + 1];
        let max_a = (pair - mins[left_idx + 1]).max(mins[left_idx]);
        let next_a = (widths[left_idx] + dx).clamp(mins[left_idx], max_a);
        widths[left_idx] = next_a;
        widths[left_idx + 1] = (pair - next_a).max(mins[left_idx + 1]);
    }
}

pub(super) fn push_spark(buf: &mut VecDeque<f32>, val: f32) {
    if buf.len() >= 60 {
        buf.pop_front();
    }
    buf.push_back(val);
}

pub(super) fn is_onedrive_path(path: &std::path::Path) -> bool {
    let has_od_segment = |s: &str| -> bool {
        s.split(['\\', '/'])
            .any(|seg| seg.trim().to_ascii_lowercase().starts_with("onedrive"))
    };
    if has_od_segment(&path.to_string_lossy()) {
        return true;
    }
    for env_key in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        if let Ok(od) = std::env::var(env_key) {
            let od_clean = od.trim().trim_end_matches(['\\', '/']).to_lowercase();
            if !od_clean.is_empty() {
                let p_clean = path
                    .to_string_lossy()
                    .trim_end_matches(['\\', '/'])
                    .to_lowercase();
                if p_clean == od_clean || p_clean.starts_with(&format!("{od_clean}\\")) {
                    return true;
                }
            }
        }
    }
    if let Ok(canon) = std::fs::canonicalize(path) {
        if has_od_segment(&canon.to_string_lossy()) {
            return true;
        }
    }
    false
}

pub(super) fn dirs_captures() -> PathBuf {
    if let Ok(home) = std::env::var("USERPROFILE") {
        let hp = PathBuf::from(&home);
        for sub in ["Pictures", tr("Images", "Imágenes")] {
            let p = hp.join(sub);
            if p.is_dir() && !is_onedrive_path(&p) {
                return p.join("MonitorTelefono");
            }
        }
        let default_pics = hp.join("Pictures");
        if !default_pics.exists() && !is_onedrive_path(&default_pics) {
            return default_pics.join("MonitorTelefono");
        }
        if !is_onedrive_path(&hp) {
            return hp.join("Capturas_MonitorTelefono");
        }
    }
    if let Some(local_app) = std::env::var_os("LOCALAPPDATA") {
        let lp = PathBuf::from(local_app);
        if !is_onedrive_path(&lp) {
            return lp.join("MonitorTelefonoRust").join("Capturas");
        }
    }
    PathBuf::from(r"C:\MonitorTelefono\Capturas")
}

pub(super) fn dirs_recordings() -> PathBuf {
    if let Ok(home) = std::env::var("USERPROFILE") {
        let hp = PathBuf::from(&home);
        for sub in ["Videos", tr("Videos", "Vídeos")] {
            let p = hp.join(sub);
            if p.is_dir() && !is_onedrive_path(&p) {
                return p.join("MonitorTelefono");
            }
        }
        let default_vids = hp.join("Videos");
        if !default_vids.exists() && !is_onedrive_path(&default_vids) {
            return default_vids.join("MonitorTelefono");
        }
        if !is_onedrive_path(&hp) {
            return hp.join("Grabaciones_MonitorTelefono");
        }
    }
    if let Some(local_app) = std::env::var_os("LOCALAPPDATA") {
        let lp = PathBuf::from(local_app);
        if !is_onedrive_path(&lp) {
            return lp.join("MonitorTelefonoRust").join("Grabaciones");
        }
    }
    PathBuf::from(r"C:\MonitorTelefono\Grabaciones")
}

pub(super) fn open_in_explorer(target: &str) -> std::io::Result<()> {
    let clean = target.trim().replace('/', "\\");
    let mut cmd = std::process::Command::new("explorer.exe");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if std::path::Path::new(&clean).is_dir() {
            cmd.raw_arg(format!("\"{clean}\""));
        } else {
            cmd.raw_arg(format!("/select,\"{clean}\""));
        }
    }
    #[cfg(not(windows))]
    {
        cmd.arg(&clean);
    }
    cmd.spawn()?;
    Ok(())
}
