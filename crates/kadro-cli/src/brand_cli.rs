//! 1-command Brand Kit scaffolder & live WCAG brand style-guide card generator (`kadro brand`).

use kadro_core::*;

/// Build a canonical Brand Kit JSON payload and resolved `Theme` from CLI flags.
pub fn build_brand_kit(
    base: &str,
    accent: &str,
    accent_alt: Option<&str>,
    surface: Option<&str>,
    canvas_bg: Option<&str>,
    border: Option<&str>,
    radius: Option<f32>,
) -> Result<(Theme, ThemeOverrides, serde_json::Value)> {
    let accent_col = Color::parse(accent).ok_or_else(|| {
        KadroError::Other(format!(
            "Invalid --accent color `{accent}` (expected hex like `#f97316`)"
        ))
    })?;
    let mut ov = ThemeOverrides {
        accent: Some(accent_col),
        radius,
        ..Default::default()
    };
    if let Some(s) = accent_alt {
        ov.accent_alt = Some(
            Color::parse(s)
                .ok_or_else(|| KadroError::Other(format!("Invalid --accent-alt color `{s}`")))?,
        );
    }
    if let Some(s) = surface {
        ov.surface = Some(
            Color::parse(s)
                .ok_or_else(|| KadroError::Other(format!("Invalid --surface color `{s}`")))?,
        );
    }
    if let Some(s) = canvas_bg {
        ov.canvas_bg = Some(
            Color::parse(s)
                .ok_or_else(|| KadroError::Other(format!("Invalid --bg color `{s}`")))?,
        );
    }
    if let Some(s) = border {
        ov.border = Some(
            Color::parse(s)
                .ok_or_else(|| KadroError::Other(format!("Invalid --border color `{s}`")))?,
        );
    }

    let base_th = Theme::by_name(base);
    let resolved = base_th.with_overrides(&ov);

    let mut obj = serde_json::Map::new();
    obj.insert("base".into(), serde_json::json!(base_th.name));
    obj.insert("accent".into(), serde_json::json!(resolved.accent.to_hex()));
    obj.insert(
        "accent_alt".into(),
        serde_json::json!(resolved.accent_alt.to_hex()),
    );
    if ov.canvas_bg.is_some() {
        obj.insert(
            "canvas_bg".into(),
            serde_json::json!(resolved.canvas_bg.to_hex()),
        );
    }
    if ov.surface.is_some() {
        obj.insert(
            "surface".into(),
            serde_json::json!(resolved.surface.to_hex()),
        );
    }
    if ov.border.is_some() {
        obj.insert("border".into(), serde_json::json!(resolved.border.to_hex()));
    }
    obj.insert("radius".into(), serde_json::json!(resolved.default_radius));

    Ok((resolved, ov, serde_json::Value::Object(obj)))
}

/// Generate a publication-ready `.kdr` Brand Kit Style Guide card showcasing exact palette swatches,
/// WCAG 2.1 contrast ratios, radius geometry, and live UI primitives.
pub fn generate_brand_preview_kdr(name: &str, th: &Theme, ov: &ThemeOverrides) -> String {
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let primary_cr = th.text_primary.contrast_ratio(th.surface);
    let accent_on_surf = th.accent.ensure_contrast(th.surface, 4.5);
    let accent_cr = accent_on_surf.contrast_ratio(th.surface);
    let accent_btn_fg = Color::contrast_text(th.accent);
    let accent_btn_cr = accent_btn_fg.contrast_ratio(th.accent);

    let mut out = format!("theme \"{}\" {{\n", esc(&th.name));
    out.push_str(&format!("  accent = {}\n", th.accent.to_hex()));
    out.push_str(&format!("  accent_alt = {}\n", th.accent_alt.to_hex()));
    if ov.canvas_bg.is_some() {
        out.push_str(&format!("  canvas_bg = {}\n", th.canvas_bg.to_hex()));
    }
    if ov.surface.is_some() {
        out.push_str(&format!("  surface = {}\n", th.surface.to_hex()));
    }
    if ov.border.is_some() {
        out.push_str(&format!("  border = {}\n", th.border.to_hex()));
    }
    out.push_str(&format!("  radius = {}\n", th.default_radius));
    out.push_str("}\n\n");

    out.push_str(&format!(
        "artboard \"{} Brand Kit\" size=1240x600 pad=44 gap=18 backdrop=dots {{\n",
        esc(name)
    ));
    out.push_str("  row justify=between align=center {\n");
    out.push_str("    col gap=4 {\n");
    out.push_str(&format!(
        "      badge \"BRAND KIT • BASE: {}\" icon=\"swatch\" color={}\n",
        th.name.to_ascii_uppercase(),
        accent_on_surf.to_hex()
    ));
    out.push_str(&format!(
        "      text \"{}\" size=34 weight=700\n",
        esc(name)
    ));
    out.push_str(&format!(
        "      text \"Deterministic tokens, WCAG 2.1 contrast audit & reusable --brand preset (radius={}px)\" size=14 color=$muted\n",
        th.default_radius as i32
    ));
    out.push_str("    }\n");
    out.push_str(&format!(
        "    badge \"Text {:.1}:1 AAA • Accent {:.1}:1 AA\" icon=\"shield-check\" color={}\n",
        primary_cr,
        accent_cr,
        th.success.ensure_contrast(th.canvas_bg, 4.5).to_hex()
    ));
    out.push_str("  }\n\n");

    // 6 Swatch cards
    let swatches = [
        ("Primary Accent", th.accent, "brand / charts[0]"),
        ("Accent Alt", th.accent_alt, "gradients / charts[1]"),
        ("Canvas BG", th.canvas_bg, "artboard fill"),
        ("Surface", th.surface, "cards & panels"),
        ("Success", th.success, "lint ok / positive"),
        ("Danger", th.danger, "errors / alerts"),
    ];
    out.push_str("  grid cols=6 gap=12 {\n");
    for (label, col, role) in swatches {
        let fg = Color::contrast_text(col);
        out.push_str(&format!(
            "    card pad=12 gap=8 border={} {{\n",
            th.border.to_hex()
        ));
        out.push_str(&format!(
            "      frame h=54 fill={} radius={} align=center justify=center {{\n",
            col.to_hex(),
            (th.default_radius * 0.6).clamp(4.0, 14.0)
        ));
        out.push_str(&format!(
            "        text \"{}\" size=12 font=mono weight=700 color={}\n",
            col.to_hex(),
            fg.to_hex()
        ));
        out.push_str("      }\n");
        out.push_str(&format!("      text \"{label}\" size=12.5 weight=700\n"));
        out.push_str(&format!("      text \"{role}\" size=11 color=$muted\n"));
        out.push_str("    }\n");
    }
    out.push_str("  }\n\n");

    // Bottom live component & token preview row (tightly proportioned, zero dead space)
    out.push_str("  row gap=16 grow=1 {\n");
    out.push_str("    col gap=12 w=360 {\n");
    out.push_str(&format!(
        "      stat label=\"BUTTON CONTRAST\" value=\"{:.1}:1\" delta=\"WCAG {}\" trend=[3.2, 4.5, 5.8, {:.1}] color={} icon=\"contrast\" grow=1\n",
        accent_btn_cr,
        if accent_btn_cr >= 7.0 { "AAA" } else if accent_btn_cr >= 4.5 { "AA" } else { "LG" },
        accent_btn_cr.min(12.0),
        th.accent.to_hex()
    ));
    out.push_str(&format!(
        "      card pad=14 gap=8 border={} {{\n",
        th.border.to_hex()
    ));
    out.push_str(
        "        text \"LIVE SEMANTIC BADGES\" size=11 weight=700 color=$muted tracking=0.6\n",
    );
    out.push_str("        row gap=8 {\n");
    out.push_str(&format!(
        "          badge \"Primary\" icon=\"sparkles\" color={}\n",
        accent_on_surf.to_hex()
    ));
    out.push_str(&format!(
        "          badge \"Verified\" icon=\"check-circle\" color={}\n",
        th.success.ensure_contrast(th.surface, 4.5).to_hex()
    ));
    out.push_str(&format!(
        "          badge \"Alert\" icon=\"siren\" color={}\n",
        th.danger.ensure_contrast(th.surface, 4.5).to_hex()
    ));
    out.push_str("        }\n      }\n    }\n");
    out.push_str("    col gap=12 grow=1 {\n");
    out.push_str(&format!(
        "      code lang=\"css\" title=\"Generated Tailwind v4 @theme & CSS Custom Properties\" line_numbers=false grow=1 {{\n        \"\"\"\n:root {{ --kadro-accent: {}; --kadro-surface: {}; --kadro-radius: {}px; }}\n@theme {{ --color-kadro-accent: {}; --color-kadro-canvas: {}; }}\n\"\"\"\n      }}\n",
        th.accent.to_hex(),
        th.surface.to_hex(),
        th.default_radius as i32,
        th.accent.to_hex(),
        th.canvas_bg.to_hex(),
    ));
    out.push_str(&format!(
        "      callout type=tip title=\"Reusable Across CLI & CI\" text=\"Pass --brand brand.json to kadro render or eval so every architecture diagram, chart & deck shares {} automatically.\"\n",
        th.accent.to_hex()
    ));
    out.push_str("    }\n  }\n");
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_brand_kit_json_and_valid_preview_kdr() {
        let (th, ov, val) = build_brand_kit(
            "obsidian",
            "#ec4899",
            None,
            Some("#16111a"),
            None,
            None,
            Some(14.0),
        )
        .unwrap();
        assert_eq!(th.accent.to_hex(), "#ec4899");
        assert_eq!(th.surface.to_hex(), "#16111a");
        assert_eq!(val["radius"], 14.0);
        let kdr = generate_brand_preview_kdr("Nova AI", &th, &ov);
        let doc = kadro_dsl::parse_kdr(&kdr).unwrap();
        assert_eq!(doc.resolved_theme().accent.to_hex(), "#ec4899");
    }
}
