//! Multi-theme visual contact sheet generator (`kadro themes`).
//!
//! Renders a single Kadro scene across multiple built-in themes and composes them into
//! a crisp, ID-isolated strict SVG 1.1 comparison grid (exportable as SVG or Retina PNG).

use kadro_core::*;
use kadro_layout::solve_document;
use kadro_lint::{lint_and_fix, lint_layout};
use kadro_render::{SvgOptions, render_artboard_svg};

pub struct ThemeSheetResult {
    pub svg: String,
    pub width: f32,
    pub height: f32,
    pub tiles: Vec<(String, usize, usize)>, // (theme_name, errors, warnings)
}

/// Resolve a comma-separated theme list (or `"all"` / `"dark"` / `"light"`).
pub fn resolve_theme_list(spec: &str) -> Vec<String> {
    let s = spec.trim().to_ascii_lowercase();
    if s == "all" {
        return Theme::all().into_iter().map(|t| t.name).collect();
    }
    if s == "dark" {
        return Theme::all()
            .into_iter()
            .filter(|t| t.dark)
            .map(|t| t.name)
            .collect();
    }
    if s == "light" {
        return Theme::all()
            .into_iter()
            .filter(|t| !t.dark)
            .map(|t| t.name)
            .collect();
    }
    let list: Vec<String> = spec
        .split(',')
        .map(|part| part.trim().to_ascii_lowercase())
        .filter(|part| !part.is_empty())
        .collect();
    if list.is_empty() {
        vec![
            "obsidian".into(),
            "linear".into(),
            "paper".into(),
            "blueprint".into(),
        ]
    } else {
        list
    }
}

/// Compose a pure-vector multi-theme comparison contact sheet SVG for `base_doc`.
pub fn render_theme_sheet_svg(
    base_doc: &Document,
    theme_names: &[String],
    cols_override: Option<usize>,
    auto_fix: bool,
    title_override: Option<&str>,
) -> Result<ThemeSheetResult> {
    if theme_names.is_empty() {
        return Err(KadroError::Other(
            "No themes specified for contact sheet".into(),
        ));
    }

    let mut rendered_tiles: Vec<(Theme, f32, f32, String, usize, usize)> = Vec::new();
    let mut scene_name = String::from("Scene");

    for tname in theme_names {
        let mut doc = base_doc.clone();
        let theme = Theme::by_name(tname);
        doc.theme = theme.name.clone();

        let (layout, lint) = if auto_fix {
            lint_and_fix(&mut doc, 4)?
        } else {
            let l = solve_document(&doc)?;
            let r = lint_layout(&l);
            (l, r)
        };

        let ab = layout
            .artboards
            .first()
            .ok_or_else(|| KadroError::Other("Document contains no artboards".into()))?;
        if rendered_tiles.is_empty() {
            scene_name = ab.name.clone();
        }
        let raw_svg = render_artboard_svg(ab, &SvgOptions::default());
        rendered_tiles.push((
            theme,
            ab.width,
            ab.height,
            raw_svg,
            lint.errors,
            lint.warnings,
        ));
    }

    let count = rendered_tiles.len();
    let cols = cols_override
        .unwrap_or(match count {
            1 => 1,
            2..=4 => 2,
            5..=9 => 3,
            _ => 4,
        })
        .max(1);
    let rows = count.div_ceil(cols);

    let first_w = rendered_tiles[0].1.max(1.0);
    let first_h = rendered_tiles[0].2.max(1.0);
    let tile_w: f32 = if cols >= 4 {
        440.0
    } else if cols == 3 {
        520.0
    } else {
        620.0
    };
    let tile_preview_h = (tile_w * (first_h / first_w)).round().clamp(220.0, 520.0);
    let tile_bar_h: f32 = 38.0;
    let tile_pad: f32 = 10.0;
    let cell_w = tile_w + tile_pad * 2.0;
    let cell_h = tile_preview_h + tile_bar_h + tile_pad * 2.0;

    let outer_pad: f32 = 40.0;
    let header_h: f32 = 72.0;
    let gap: f32 = 22.0;

    let total_w = outer_pad * 2.0 + cols as f32 * cell_w + (cols.saturating_sub(1)) as f32 * gap;
    let total_h =
        outer_pad * 2.0 + header_h + rows as f32 * cell_h + (rows.saturating_sub(1)) as f32 * gap;

    let title = title_override
        .map(ToString::to_string)
        .unwrap_or_else(|| format!("Theme Comparison — {scene_name}"));
    let subtitle = format!(
        "1 Kadro DSL scene rendered across {count} built-in themes with deterministic layout & WCAG auto-fix"
    );

    let font_sans = "'IBM Plex Sans', 'PingFang SC', 'Microsoft YaHei', system-ui, sans-serif";
    let font_mono = "'JetBrains Mono', ui-monospace, monospace";

    let mut out = String::with_capacity(count * 16_000 + 4096);
    out.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{total_w:.0}" height="{total_h:.0}" viewBox="0 0 {total_w:.0} {total_h:.0}">"##
    ));
    out.push('\n');

    // Sheet defs: background dot pattern + per-tile rounded clip paths
    out.push_str("<defs>\n");
    out.push_str(
        r##"  <pattern id="sheet_dots" width="22" height="22" patternUnits="userSpaceOnUse">
    <circle cx="2" cy="2" r="1" fill="#334155" fill-opacity="0.45"/>
  </pattern>
"##,
    );
    for idx in 0..count {
        let c = idx % cols;
        let r = idx / cols;
        let x = outer_pad + c as f32 * (cell_w + gap) + tile_pad;
        let y = outer_pad + header_h + r as f32 * (cell_h + gap) + tile_pad + tile_bar_h;
        out.push_str(&format!(
            r##"  <clipPath id="sheet_clip_{idx}"><rect x="{x:.1}" y="{y:.1}" width="{tile_w:.1}" height="{tile_preview_h:.1}" rx="8" ry="8"/></clipPath>"##
        ));
        out.push('\n');
    }
    out.push_str("</defs>\n");

    // Dark gallery backdrop
    out.push_str(&format!(
        r##"<rect x="0" y="0" width="{total_w:.0}" height="{total_h:.0}" fill="#070910"/>"##
    ));
    out.push('\n');
    out.push_str(&format!(
        r##"<rect x="0" y="0" width="{total_w:.0}" height="{total_h:.0}" fill="url(#sheet_dots)"/>"##
    ));
    out.push('\n');

    // Header title + subtitle + pill
    out.push_str(&format!(
        r##"<text x="{outer_pad:.0}" y="{:.0}" fill="#f8fafc" font-family="{font_sans}" font-size="26" font-weight="700">{}</text>"##,
        outer_pad + 26.0,
        esc_xml(&title)
    ));
    out.push('\n');
    out.push_str(&format!(
        r##"<text x="{outer_pad:.0}" y="{:.0}" fill="#94a3b8" font-family="{font_sans}" font-size="13.5" font-weight="400">{}</text>"##,
        outer_pad + 50.0,
        esc_xml(&subtitle)
    ));
    out.push('\n');

    let pill_w = 156.0f32;
    let pill_x = total_w - outer_pad - pill_w;
    let pill_y = outer_pad + 8.0;
    out.push_str(&format!(
        r##"<rect x="{pill_x:.1}" y="{pill_y:.1}" width="{pill_w:.0}" height="28" rx="14" fill="#6366f1" fill-opacity="0.16" stroke="#818cf8" stroke-opacity="0.45" stroke-width="1"/>"##
    ));
    out.push('\n');
    out.push_str(&format!(
        r##"<text x="{:.1}" y="{:.1}" fill="#c7d2fe" font-family="{font_mono}" font-size="11.5" font-weight="600" text-anchor="middle">kadro themes ({count})</text>"##,
        pill_x + pill_w / 2.0,
        pill_y + 18.0
    ));
    out.push('\n');

    let mut summary = Vec::with_capacity(count);
    for (idx, (th, ab_w, ab_h, raw_svg, errs, warns)) in rendered_tiles.into_iter().enumerate() {
        let c = idx % cols;
        let r = idx / cols;
        let cx = outer_pad + c as f32 * (cell_w + gap);
        let cy = outer_pad + header_h + r as f32 * (cell_h + gap);

        // Outer tile card
        out.push_str(&format!(
            r##"<rect x="{cx:.1}" y="{cy:.1}" width="{cell_w:.1}" height="{cell_h:.1}" rx="12" fill="#101422" stroke="#232d45" stroke-width="1"/>"##
        ));
        out.push('\n');

        // Accent dot + theme label + mode tag + lint status
        let bar_mid_y = cy + tile_pad + tile_bar_h * 0.5 - 2.0;
        out.push_str(&format!(
            r##"<circle cx="{:.1}" cy="{bar_mid_y:.1}" r="5.5" fill="{}"/>"##,
            cx + tile_pad + 10.0,
            th.accent.to_hex()
        ));
        out.push('\n');
        out.push_str(&format!(
            r##"<text x="{:.1}" y="{:.1}" fill="#f1f5f9" font-family="{font_mono}" font-size="13" font-weight="700">{}</text>"##,
            cx + tile_pad + 24.0,
            bar_mid_y + 4.5,
            esc_xml(&th.name.to_ascii_uppercase())
        ));
        out.push('\n');
        let mode_lbl = if th.dark { "dark" } else { "light" };
        let max_desc = if tile_w >= 580.0 {
            54
        } else if tile_w >= 500.0 {
            42
        } else {
            30
        };
        let desc_short = if th.description.chars().count() > max_desc {
            format!(
                "{}…",
                th.description
                    .chars()
                    .take(max_desc - 1)
                    .collect::<String>()
            )
        } else {
            th.description.clone()
        };
        out.push_str(&format!(
            r##"<text x="{:.1}" y="{:.1}" fill="#64748b" font-family="{font_sans}" font-size="11.5">{mode_lbl} · {}</text>"##,
            cx + tile_pad + 132.0,
            bar_mid_y + 4.0,
            esc_xml(&desc_short)
        ));
        out.push('\n');

        let status_color = if errs == 0 { "#34d399" } else { "#fb7185" };
        let status_txt = if errs == 0 {
            "✓ 0 err".to_string()
        } else {
            format!("✗ {errs} err")
        };
        out.push_str(&format!(
            r##"<text x="{:.1}" y="{:.1}" fill="{status_color}" font-family="{font_mono}" font-size="11" font-weight="600" text-anchor="end">{status_txt}</text>"##,
            cx + cell_w - tile_pad - 6.0,
            bar_mid_y + 4.0
        ));
        out.push('\n');

        // Isolate inner SVG IDs & embed inside clipped nested `<svg>`
        let prefix = format!("t{idx}_");
        let inner = extract_and_prefix_svg_inner(&raw_svg, &prefix);
        let px = cx + tile_pad;
        let py = cy + tile_pad + tile_bar_h;
        out.push_str(&format!(r##"<g clip-path="url(#sheet_clip_{idx})">"##));
        out.push('\n');
        out.push_str(&format!(
            r##"<svg x="{px:.1}" y="{py:.1}" width="{tile_w:.1}" height="{tile_preview_h:.1}" viewBox="0 0 {ab_w:.0} {ab_h:.0}" preserveAspectRatio="xMidYMid meet">"##
        ));
        out.push('\n');
        out.push_str(&inner);
        out.push_str("\n</svg>\n</g>\n");

        // Crisp subtle frame around preview
        out.push_str(&format!(
            r##"<rect x="{px:.1}" y="{py:.1}" width="{tile_w:.1}" height="{tile_preview_h:.1}" rx="8" fill="none" stroke="#334155" stroke-opacity="0.55" stroke-width="1"/>"##
        ));
        out.push('\n');

        summary.push((th.name, errs, warns));
    }

    out.push_str("</svg>\n");

    Ok(ThemeSheetResult {
        svg: out,
        width: total_w,
        height: total_h,
        tiles: summary,
    })
}

/// Extract the inner body of a rendered `<svg ...>...</svg>` and namespace every `id="..."` /
/// `url(#...)` / `href="#..."` so multiple artboards never collide inside one composite SVG.
fn extract_and_prefix_svg_inner(svg: &str, prefix: &str) -> String {
    let start = svg.find('>').map(|i| i + 1).unwrap_or(0);
    let end = svg.rfind("</svg>").unwrap_or(svg.len());
    let body = if start <= end { &svg[start..end] } else { svg };

    let mut out = body.replace("id=\"", &format!("id=\"{prefix}"));
    out = out.replace("url(#", &format!("url(#{prefix}"));
    out = out.replace("href=\"#", &format!("href=\"#{prefix}"));
    out
}

fn esc_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_4_theme_contact_sheet_with_isolated_ids_and_zero_rgba() {
        let doc = kadro_dsl::parse_kdr(TEMPLATES[0].source).unwrap();
        let themes = resolve_theme_list("obsidian,linear,paper,blueprint");
        let res = render_theme_sheet_svg(&doc, &themes, None, true, None).unwrap();
        assert!(res.svg.starts_with("<svg "));
        assert!(res.svg.contains("OBSIDIAN"));
        assert!(res.svg.contains("BLUEPRINT"));
        assert!(res.svg.contains("t0_"));
        assert!(res.svg.contains("t3_"));
        assert!(!res.svg.contains("rgba("));
        assert_eq!(res.tiles.len(), 4);
        assert!(res.tiles.iter().all(|(_, errs, _)| *errs == 0));
    }
}
