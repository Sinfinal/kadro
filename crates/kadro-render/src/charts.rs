//! Pure-vector SVG chart rendering engine supporting 8 publication-grade chart types:
//! Bar, HBar, Line, Area, Donut, Spark, Radar, and Heatmap.

use kadro_core::{ChartKind, ChartSpec, Color, FontFamily, Theme};
use kadro_layout::{Rect, css_font_family};
use std::f32::consts::PI;

pub fn render_chart_svg(
    spec: &ChartSpec,
    rect: Rect,
    theme: &Theme,
    id_prefix: &str,
    defs: &mut String,
) -> String {
    // Sanitize any NaN / ±Inf values up front so emitted SVG never contains invalid coordinates.
    let mut clean_spec = spec.clone();
    for s in &mut clean_spec.series {
        for v in &mut s.values {
            if !v.is_finite() {
                *v = 0.0;
            }
        }
    }
    let spec = &clean_spec;
    let mut out = String::new();
    let palette: Vec<Color> = if !spec.colors.is_empty() {
        spec.colors.clone()
    } else {
        theme.chart_palette.to_vec()
    };

    let mut content_y = rect.y;
    if let Some(ref title) = spec.title {
        out.push_str(&format!(
            r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="14" font-weight="600" fill="{}">{}</text>"#,
            rect.x,
            rect.y + 14.0,
            css_font_family(FontFamily::Sans),
            theme.text_primary.to_css(),
            escape_xml(title)
        ));
        content_y += 26.0;
    }

    // Automatic crisp horizontal legend when multiple series exist (for Bar/Line/Area/Radar)
    let auto_legend = matches!(
        spec.kind,
        ChartKind::Bar | ChartKind::Line | ChartKind::Area | ChartKind::Radar
    ) && (spec.series.len() > 1 || spec.show_legend);
    if auto_legend && !spec.series.is_empty() {
        let mut lx = rect.right();
        let ly = content_y + 8.0;
        for (si, s) in spec.series.iter().enumerate().rev() {
            let col = s.color.unwrap_or(palette[si % palette.len()]);
            let name_w = (s.name.chars().count() as f32 * 6.8).max(24.0);
            lx -= name_w;
            out.push_str(&format!(
                r#"<text x="{lx:.1}" y="{:.1}" font-family="{}" font-size="11.5" font-weight="500" fill="{}">{}</text>"#,
                ly + 3.5,
                css_font_family(FontFamily::Sans),
                theme.text_secondary.to_css(),
                escape_xml(&s.name)
            ));
            lx -= 14.0;
            out.push_str(&format!(
                r#"<circle cx="{:.1}" cy="{ly:.1}" r="4.2" fill="{}"/>"#,
                lx + 4.0,
                col.to_css()
            ));
            lx -= 14.0;
        }
        content_y += 22.0;
    }

    let plot = Rect::new(
        rect.x,
        content_y,
        rect.w.max(40.0),
        (rect.bottom() - content_y).max(40.0),
    );

    match spec.kind {
        ChartKind::Bar => render_bar(spec, plot, theme, &palette, id_prefix, defs, &mut out),
        ChartKind::HBar => render_hbar(spec, plot, theme, &palette, id_prefix, defs, &mut out),
        ChartKind::Line => render_line_area(
            spec, plot, theme, &palette, false, id_prefix, defs, &mut out,
        ),
        ChartKind::Area => {
            render_line_area(spec, plot, theme, &palette, true, id_prefix, defs, &mut out)
        }
        ChartKind::Donut => render_donut(spec, plot, theme, &palette, &mut out),
        ChartKind::Spark => render_spark(spec, plot, theme, &palette, id_prefix, defs, &mut out),
        ChartKind::Radar => render_radar(spec, plot, theme, &palette, &mut out),
        ChartKind::Heatmap => render_heatmap(spec, plot, theme, &palette, &mut out),
    }

    out
}

fn format_val(v: f64, unit: Option<&str>) -> String {
    let num = if (v.fract()).abs() < 0.05 {
        format!("{:.0}", v)
    } else {
        format!("{:.1}", v)
    };
    match unit {
        Some(u) if !u.is_empty() => format!("{num} {u}"),
        _ => num,
    }
}

fn nice_max(max_v: f64) -> f64 {
    if max_v <= 0.0 {
        return 10.0;
    }
    let exp = max_v.log10().floor();
    let base = 10f64.powf(exp);
    let frac = max_v / base;
    let nice = if frac <= 1.0 {
        1.0
    } else if frac <= 1.5 {
        1.5
    } else if frac <= 2.0 {
        2.0
    } else if frac <= 2.5 {
        2.5
    } else if frac <= 3.0 {
        3.0
    } else if frac <= 4.0 {
        4.0
    } else if frac <= 5.0 {
        5.0
    } else if frac <= 6.0 {
        6.0
    } else if frac <= 8.0 {
        8.0
    } else {
        10.0
    };
    nice * base
}

fn render_bar(
    spec: &ChartSpec,
    plot: Rect,
    theme: &Theme,
    palette: &[Color],
    id_prefix: &str,
    defs: &mut String,
    out: &mut String,
) {
    let Some(first) = spec.series.first() else {
        return;
    };
    let n = first.values.len().max(1);
    let s_count = spec.series.len().max(1);
    let max_val = spec
        .series
        .iter()
        .flat_map(|s| s.values.iter().copied())
        .fold(0.0f64, f64::max);
    let ceil = nice_max(max_val * 1.12);

    let left_pad = 46.0;
    let right_pad = 12.0;
    let top_pad = 22.0;
    let bot_pad = 30.0;
    let cw = (plot.w - left_pad - right_pad).max(40.0);
    let ch = (plot.h - top_pad - bot_pad).max(30.0);
    let ox = plot.x + left_pad;
    let oy = plot.y + top_pad;

    // Horizontal gridlines & Y ticks
    if spec.show_grid {
        for step in 0..=4 {
            let frac = step as f32 / 4.0;
            let y = oy + ch * (1.0 - frac);
            let tick_val = ceil * frac as f64;
            out.push_str(&format!(
                r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1" stroke-dasharray="3,4" opacity="0.55"/>"#,
                ox, y, ox + cw, y, theme.border.to_css()
            ));
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="{}" font-size="11" fill="{}">{}</text>"#,
                ox - 8.0,
                y + 4.0,
                css_font_family(FontFamily::Mono),
                theme.text_muted.to_css(),
                format_val(tick_val, None)
            ));
        }
    }

    let group_w = cw / n as f32;
    let bar_gap = 6.0f32;
    let inner_w = (group_w * 0.68).max(12.0);
    let single_bar_w = ((inner_w - bar_gap * (s_count - 1) as f32) / s_count as f32).max(8.0);

    for i in 0..n {
        let gx = ox + i as f32 * group_w + (group_w - inner_w) * 0.5;
        for (si, series) in spec.series.iter().enumerate() {
            let v = series.values.get(i).copied().unwrap_or(0.0).max(0.0);
            let bh = ((v / ceil) as f32 * ch).max(2.0);
            let bx = gx + si as f32 * (single_bar_w + bar_gap);
            let by = oy + ch - bh;
            let color = if s_count == 1 {
                palette[i % palette.len()]
            } else {
                series.color.unwrap_or(palette[si % palette.len()])
            };
            let gid = format!("{id_prefix}_bar_{si}_{i}");
            defs.push_str(&format!(
                r#"<linearGradient id="{gid}" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="{}"/><stop offset="100%" stop-color="{}"/></linearGradient>"#,
                color.lighten(0.08).to_css(),
                color.darken(0.06).to_css()
            ));
            let r = (single_bar_w * 0.2).clamp(3.0, 7.0);
            out.push_str(&format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" fill="url(#{gid})"/>"#,
                bx, by, single_bar_w, bh, r
            ));
            if spec.show_values {
                let lbl_unit = if s_count > 1 && single_bar_w < 54.0 {
                    None
                } else {
                    spec.unit.as_deref()
                };
                let lbl_fs = if s_count > 1 && single_bar_w < 44.0 {
                    10.0
                } else {
                    11.0
                };
                out.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{lbl_fs:.0}" font-weight="600" fill="{}">{}</text>"#,
                    bx + single_bar_w * 0.5,
                    (by - 6.0).max(plot.y + 11.0),
                    css_font_family(FontFamily::Mono),
                    theme.text_primary.to_css(),
                    escape_xml(&format_val(v, lbl_unit))
                ));
            }
        }
        if let Some(lbl) = spec.labels.get(i) {
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="12" fill="{}">{}</text>"#,
                ox + (i as f32 + 0.5) * group_w,
                oy + ch + 20.0,
                css_font_family(FontFamily::Sans),
                theme.text_secondary.to_css(),
                escape_xml(lbl)
            ));
        }
    }
}

fn render_hbar(
    spec: &ChartSpec,
    plot: Rect,
    theme: &Theme,
    palette: &[Color],
    id_prefix: &str,
    defs: &mut String,
    out: &mut String,
) {
    let Some(series) = spec.series.first() else {
        return;
    };
    let n = series.values.len().max(1);
    let max_val = series
        .values
        .iter()
        .copied()
        .fold(0.0f64, f64::max)
        .max(1.0);

    let max_lbl_chars = spec
        .labels
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(8);
    let label_col = ((max_lbl_chars as f32 * 7.6) + 16.0).clamp(90.0, plot.w * 0.36);
    let val_col = 78.0f32;
    let bar_max_w = (plot.w - label_col - val_col).max(60.0);
    let row_h = (plot.h / n as f32).clamp(26.0, 48.0);
    let bar_h = (row_h * 0.48).clamp(12.0, 22.0);

    for (i, &val) in series.values.iter().enumerate() {
        let ry = plot.y + i as f32 * row_h;
        let cy = ry + row_h * 0.5;
        let lbl = spec.labels.get(i).map(String::as_str).unwrap_or("");
        let is_best = (val - series.values.iter().copied().fold(f64::INFINITY, f64::min)).abs()
            < 1e-6
            && series.values.len() > 1;
        let color = if is_best {
            theme.success
        } else {
            palette[i % palette.len()]
        };

        out.push_str(&format!(
            r#"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="{}" font-size="13" font-weight="{}" fill="{}">{}</text>"#,
            plot.x + label_col - 14.0,
            cy + 4.5,
            css_font_family(FontFamily::Sans),
            if is_best { "700" } else { "500" },
            if is_best { theme.text_primary.to_css() } else { theme.text_secondary.to_css() },
            escape_xml(lbl)
        ));

        // Subtle track background
        let bx = plot.x + label_col;
        let by = cy - bar_h * 0.5;
        out.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" fill="{}" opacity="0.45"/>"#,
            bx, by, bar_max_w, bar_h, bar_h * 0.35, theme.surface_alt.to_css()
        ));

        let bw = ((val.max(0.0) / max_val) as f32 * bar_max_w).max(6.0);
        let gid = format!("{id_prefix}_hb_{i}");
        defs.push_str(&format!(
            r#"<linearGradient id="{gid}" x1="0" y1="0" x2="1" y2="0"><stop offset="0%" stop-color="{}"/><stop offset="100%" stop-color="{}"/></linearGradient>"#,
            color.darken(0.05).to_css(),
            color.lighten(0.10).to_css()
        ));
        out.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" fill="url(#{gid})"/>"#,
            bx, by, bw, bar_h, bar_h * 0.35
        ));

        if spec.show_values {
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="12" font-weight="600" fill="{}">{}</text>"#,
                bx + bar_max_w + 10.0,
                cy + 4.5,
                css_font_family(FontFamily::Mono),
                if is_best { theme.success.to_css() } else { theme.text_primary.to_css() },
                escape_xml(&format_val(val, spec.unit.as_deref()))
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_line_area(
    spec: &ChartSpec,
    plot: Rect,
    theme: &Theme,
    palette: &[Color],
    fill_area: bool,
    id_prefix: &str,
    defs: &mut String,
    out: &mut String,
) {
    let Some(first) = spec.series.first() else {
        return;
    };
    let n = first.values.len();
    if n < 2 {
        return;
    }
    let max_val = spec
        .series
        .iter()
        .flat_map(|s| s.values.iter().copied())
        .fold(0.0f64, f64::max);
    let ceil = nice_max(max_val * 1.12);

    let left_pad = 44.0;
    let right_pad = 16.0;
    let top_pad = 18.0;
    let bot_pad = 28.0;
    let cw = (plot.w - left_pad - right_pad).max(40.0);
    let ch = (plot.h - top_pad - bot_pad).max(30.0);
    let ox = plot.x + left_pad;
    let oy = plot.y + top_pad;

    if spec.show_grid {
        for step in 0..=4 {
            let frac = step as f32 / 4.0;
            let y = oy + ch * (1.0 - frac);
            out.push_str(&format!(
                r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1" stroke-dasharray="3,4" opacity="0.5"/>"#,
                ox, y, ox + cw, y, theme.border.to_css()
            ));
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="{}" font-size="11" fill="{}">{}</text>"#,
                ox - 8.0,
                y + 4.0,
                css_font_family(FontFamily::Mono),
                theme.text_muted.to_css(),
                format_val(ceil * frac as f64, None)
            ));
        }
    }

    let step_x = cw / (n - 1) as f32;

    for (si, series) in spec.series.iter().enumerate() {
        let color = series.color.unwrap_or(palette[si % palette.len()]);
        let pts: Vec<(f32, f32)> = series
            .values
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let x = ox + i as f32 * step_x;
                let y = oy + ch - ((v.max(0.0) / ceil) as f32 * ch);
                (x, y)
            })
            .collect();

        let curve = smooth_cubic_path(&pts);
        if fill_area {
            let gid = format!("{id_prefix}_area_{si}");
            defs.push_str(&format!(
                r#"<linearGradient id="{gid}" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="{}" stop-opacity="0.38"/><stop offset="100%" stop-color="{}" stop-opacity="0.02"/></linearGradient>"#,
                color.to_hex(),
                color.to_hex()
            ));
            let area_d = format!(
                "{curve} L {:.1} {:.1} L {:.1} {:.1} Z",
                pts.last().unwrap().0,
                oy + ch,
                pts[0].0,
                oy + ch
            );
            out.push_str(&format!(r#"<path d="{area_d}" fill="url(#{gid})"/>"#));
        }

        out.push_str(&format!(
            r#"<path d="{curve}" fill="none" stroke="{}" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
            color.to_css()
        ));

        for (i, &(x, y)) in pts.iter().enumerate() {
            out.push_str(&format!(
                r#"<circle cx="{:.1}" cy="{:.1}" r="4.2" fill="{}" stroke="{}" stroke-width="2"/>"#,
                x,
                y,
                theme.surface.to_css(),
                color.to_css()
            ));
            if spec.show_values && si == 0 {
                let v = series.values[i];
                out.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="10.5" font-weight="600" fill="{}">{}</text>"#,
                    x,
                    (y - 10.0).max(plot.y + 10.0),
                    css_font_family(FontFamily::Mono),
                    theme.text_primary.to_css(),
                    escape_xml(&format_val(v, spec.unit.as_deref()))
                ));
            }
        }
    }

    for (i, lbl) in spec.labels.iter().enumerate() {
        let x = ox + i as f32 * step_x;
        out.push_str(&format!(
            r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="11.5" fill="{}">{}</text>"#,
            x,
            oy + ch + 19.0,
            css_font_family(FontFamily::Sans),
            theme.text_secondary.to_css(),
            escape_xml(lbl)
        ));
    }
}

fn render_donut(spec: &ChartSpec, plot: Rect, theme: &Theme, palette: &[Color], out: &mut String) {
    let Some(series) = spec.series.first() else {
        return;
    };
    let total: f64 = series.values.iter().map(|v| v.max(0.0)).sum();
    if total <= 0.0 {
        return;
    }

    let legend_w = if spec.show_legend || !spec.labels.is_empty() {
        (plot.w * 0.42).clamp(95.0, 155.0)
    } else {
        0.0
    };
    let ring_area_w = (plot.w - legend_w).max(80.0);
    let r_outer = (ring_area_w.min(plot.h) * 0.42).max(28.0);
    let stroke_w = (r_outer * 0.30).clamp(12.0, 26.0);
    let r = r_outer - stroke_w * 0.5;
    let cx = plot.x + ring_area_w * 0.5;
    let cy = plot.y + plot.h * 0.5;
    let circ = 2.0 * PI * r;

    let mut offset = 0.0f32;
    for (i, &v) in series.values.iter().enumerate() {
        let frac = (v.max(0.0) / total) as f32;
        let seg = (frac * circ - 3.0).max(1.0);
        let color = palette[i % palette.len()];
        out.push_str(&format!(
            r#"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="none" stroke="{}" stroke-width="{:.1}" stroke-dasharray="{:.2} {:.2}" stroke-dashoffset="{:.2}" transform="rotate(-90 {:.1} {:.1})"/>"#,
            cx, cy, r, color.to_css(), stroke_w, seg, circ, -offset, cx, cy
        ));
        offset += frac * circ;
    }

    // Center total readout
    out.push_str(&format!(
        r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="20" font-weight="700" fill="{}">{}</text>"#,
        cx, cy + 4.0, css_font_family(FontFamily::Sans), theme.text_primary.to_css(),
        escape_xml(&format_val(total, spec.unit.as_deref()))
    ));
    out.push_str(&format!(
        r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="11" fill="{}">Total</text>"#,
        cx, cy + 20.0, css_font_family(FontFamily::Sans), theme.text_muted.to_css()
    ));

    // Clean vertical legend on right
    if legend_w > 0.0 {
        let lx = plot.x + ring_area_w + 10.0;
        let row_h = 24.0f32;
        let start_y = cy - (series.values.len() as f32 * row_h) * 0.5 + 10.0;
        for (i, &v) in series.values.iter().enumerate() {
            let y = start_y + i as f32 * row_h;
            let color = palette[i % palette.len()];
            let pct = (v / total * 100.0).round() as i64;
            let lbl = spec.labels.get(i).map(String::as_str).unwrap_or("Item");
            out.push_str(&format!(
                r#"<circle cx="{:.1}" cy="{:.1}" r="5" fill="{}"/>"#,
                lx + 5.0,
                y,
                color.to_css()
            ));
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="12" fill="{}">{}</text>"#,
                lx + 16.0,
                y + 4.0,
                css_font_family(FontFamily::Sans),
                theme.text_secondary.to_css(),
                escape_xml(lbl)
            ));
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="{}" font-size="12" font-weight="600" fill="{}">{pct}%</text>"#,
                plot.right() - 4.0, y + 4.0, css_font_family(FontFamily::Mono), theme.text_primary.to_css()
            ));
        }
    }
}

fn render_spark(
    spec: &ChartSpec,
    plot: Rect,
    _theme: &Theme,
    palette: &[Color],
    id_prefix: &str,
    defs: &mut String,
    out: &mut String,
) {
    let Some(series) = spec.series.first() else {
        return;
    };
    if series.values.len() < 2 {
        return;
    }
    let min_v = series.values.iter().copied().fold(f64::INFINITY, f64::min);
    let max_v = series
        .values
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    let span = (max_v - min_v).max(1e-6);
    let color = series.color.unwrap_or(palette[0]);

    let pad = 4.0f32;
    let cw = (plot.w - pad * 2.0).max(10.0);
    let ch = (plot.h - pad * 2.0).max(10.0);
    let step_x = cw / (series.values.len() - 1) as f32;

    let pts: Vec<(f32, f32)> = series
        .values
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let x = plot.x + pad + i as f32 * step_x;
            let y = plot.y + pad + ch - ((v - min_v) / span) as f32 * ch;
            (x, y)
        })
        .collect();

    let d = smooth_cubic_path(&pts);
    let gid = format!("{id_prefix}_spark");
    defs.push_str(&format!(
        r#"<linearGradient id="{gid}" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="{}" stop-opacity="0.32"/><stop offset="100%" stop-color="{}" stop-opacity="0.0"/></linearGradient>"#,
        color.to_hex(),
        color.to_hex()
    ));
    let area = format!(
        "{d} L {:.1} {:.1} L {:.1} {:.1} Z",
        pts.last().unwrap().0,
        plot.bottom() - pad,
        pts[0].0,
        plot.bottom() - pad
    );
    out.push_str(&format!(r#"<path d="{area}" fill="url(#{gid})"/>"#));
    out.push_str(&format!(
        r#"<path d="{d}" fill="none" stroke="{}" stroke-width="2.2" stroke-linecap="round"/>"#,
        color.to_css()
    ));
    if let Some(&(lx, ly)) = pts.last() {
        out.push_str(&format!(
            r#"<circle cx="{:.1}" cy="{:.1}" r="3.5" fill="{}"/>"#,
            lx,
            ly,
            color.to_css()
        ));
    }
}

fn render_radar(spec: &ChartSpec, plot: Rect, theme: &Theme, palette: &[Color], out: &mut String) {
    let Some(first) = spec.series.first() else {
        return;
    };
    let n = first.values.len().max(3);
    let max_v = spec
        .series
        .iter()
        .flat_map(|s| s.values.iter().copied())
        .fold(1.0f64, f64::max);
    let cx = plot.cx();
    let cy = plot.cy();
    let r = (plot.w.min(plot.h) * 0.36).max(24.0);

    // Concentric rings
    for ring in 1..=4 {
        let rr = r * (ring as f32 / 4.0);
        let mut pts = Vec::new();
        for i in 0..n {
            let ang = -PI * 0.5 + 2.0 * PI * (i as f32 / n as f32);
            pts.push(format!(
                "{:.1},{:.1}",
                cx + rr * ang.cos(),
                cy + rr * ang.sin()
            ));
        }
        out.push_str(&format!(
            r#"<polygon points="{}" fill="none" stroke="{}" stroke-width="1" opacity="0.5"/>"#,
            pts.join(" "),
            theme.border.to_css()
        ));
    }

    // Spokes & axis labels
    for i in 0..n {
        let ang = -PI * 0.5 + 2.0 * PI * (i as f32 / n as f32);
        let x2 = cx + r * ang.cos();
        let y2 = cy + r * ang.sin();
        out.push_str(&format!(
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1" opacity="0.45"/>"#,
            cx, cy, x2, y2, theme.border.to_css()
        ));
        if let Some(lbl) = spec.labels.get(i) {
            let lx = cx + (r + 16.0) * ang.cos();
            let ly = cy + (r + 16.0) * ang.sin() + 4.0;
            out.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="11" fill="{}">{}</text>"#,
                lx, ly, css_font_family(FontFamily::Sans), theme.text_secondary.to_css(), escape_xml(lbl)
            ));
        }
    }

    // Series polygons
    for (si, series) in spec.series.iter().enumerate() {
        let color = series.color.unwrap_or(palette[si % palette.len()]);
        let mut pts = Vec::new();
        for i in 0..n {
            let v = series.values.get(i).copied().unwrap_or(0.0).max(0.0);
            let frac = (v / max_v) as f32;
            let ang = -PI * 0.5 + 2.0 * PI * (i as f32 / n as f32);
            pts.push(format!(
                "{:.1},{:.1}",
                cx + r * frac * ang.cos(),
                cy + r * frac * ang.sin()
            ));
        }
        out.push_str(&format!(
            r#"<polygon points="{}" fill="{}" stroke="{}" stroke-width="2.2"/>"#,
            pts.join(" "),
            color.with_alpha(0.24).to_css(),
            color.to_css()
        ));
    }
}

fn render_heatmap(
    spec: &ChartSpec,
    plot: Rect,
    theme: &Theme,
    palette: &[Color],
    out: &mut String,
) {
    if spec.series.is_empty() {
        return;
    }
    let rows = spec.series.len();
    let cols = spec
        .series
        .iter()
        .map(|s| s.values.len())
        .max()
        .unwrap_or(1)
        .max(1);
    let max_v = spec
        .series
        .iter()
        .flat_map(|s| s.values.iter().copied())
        .fold(1.0f64, f64::max);

    let base_color = palette[0];
    let gap = 4.0f32;
    let cell_w = ((plot.w - gap * (cols - 1) as f32) / cols as f32).max(8.0);
    let cell_h = ((plot.h - gap * (rows - 1) as f32) / rows as f32).max(8.0);

    for (r, s) in spec.series.iter().enumerate() {
        for (c, &v) in s.values.iter().enumerate() {
            let t = (v.max(0.0) / max_v).clamp(0.0, 1.0) as f32;
            let fill = theme.surface_alt.mix(base_color, 0.15 + t * 0.85);
            let x = plot.x + c as f32 * (cell_w + gap);
            let y = plot.y + r as f32 * (cell_h + gap);
            out.push_str(&format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="4" fill="{}"/>"#,
                x,
                y,
                cell_w,
                cell_h,
                fill.to_css()
            ));
        }
    }
}

fn smooth_cubic_path(pts: &[(f32, f32)]) -> String {
    if pts.is_empty() {
        return String::new();
    }
    let mut d = format!("M {:.1} {:.1}", pts[0].0, pts[0].1);
    if pts.len() == 2 {
        d.push_str(&format!(" L {:.1} {:.1}", pts[1].0, pts[1].1));
        return d;
    }
    for i in 0..(pts.len() - 1) {
        let p0 = if i == 0 { pts[0] } else { pts[i - 1] };
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let p3 = if i + 2 < pts.len() { pts[i + 2] } else { p2 };
        let c1x = p1.0 + (p2.0 - p0.0) / 6.0;
        let c1y = p1.1 + (p2.1 - p0.1) / 6.0;
        let c2x = p2.0 - (p3.0 - p1.0) / 6.0;
        let c2y = p2.1 - (p3.1 - p1.1) / 6.0;
        d.push_str(&format!(
            " C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
            c1x, c1y, c2x, c2y, p2.0, p2.1
        ));
    }
    d
}

pub fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}
