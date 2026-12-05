use kadro_core::*;

#[test]
fn parses_all_color_formats() {
    assert_eq!(Color::parse("#0f8"), Some(Color::rgb(0, 255, 136)));
    assert_eq!(Color::parse("#0f88"), Some(Color::rgba(0, 255, 136, 136)));
    assert_eq!(Color::parse("#10b981"), Some(Color::rgb(16, 185, 129)));
    assert_eq!(
        Color::parse("#10b98180"),
        Some(Color::rgba(16, 185, 129, 128))
    );
    assert_eq!(
        Color::parse("rgb(10, 20, 30)"),
        Some(Color::rgb(10, 20, 30))
    );
    assert_eq!(
        Color::parse("rgba(10, 20, 30, 0.5)"),
        Some(Color::rgba(10, 20, 30, 128))
    );
    assert!(Color::parse("hsl(240, 80%, 60%)").is_some());
    assert_eq!(Color::parse("emerald"), Some(Color::rgb(16, 185, 129)));
    assert_eq!(Color::parse("not-a-color"), None);
}

#[test]
fn wcag_ensure_contrast_converges_for_dark_and_light_bgs() {
    let backgrounds = [
        Color::rgb(9, 11, 18),
        Color::rgb(30, 41, 59),
        Color::rgb(250, 251, 253),
        Color::rgb(253, 246, 227),
        Color::rgb(10, 25, 47),
    ];
    let foregrounds = [
        Color::rgb(51, 65, 85),
        Color::rgb(99, 102, 241),
        Color::rgb(148, 163, 184),
        Color::rgb(200, 200, 200),
        Color::rgb(16, 185, 129),
    ];
    for bg in backgrounds {
        for fg in foregrounds {
            let fixed = fg.ensure_contrast(bg, 4.5);
            assert!(
                fixed.contrast_ratio(bg) >= 4.49,
                "Failed WCAG AA for fg={fg} on bg={bg}: got {:.2}",
                fixed.contrast_ratio(bg)
            );
        }
    }
}

#[test]
fn alpha_compositing_over_background() {
    let overlay = Color::rgba(255, 255, 255, 128);
    let bg = Color::rgb(0, 0, 0);
    let blended = overlay.over(bg);
    assert!((blended.r as i32 - 128).abs() <= 1);
    assert_eq!(blended.a, 255);
}

#[test]
fn all_12_themes_have_high_primary_contrast() {
    assert_eq!(Theme::all_names().len(), 12);
    for th in Theme::all() {
        let ratio = th.text_primary.contrast_ratio(th.canvas_bg);
        assert!(
            ratio >= 7.0,
            "Theme `{}` primary text contrast on canvas too low: {ratio:.2}",
            th.name
        );
        let eff_surface = th.surface.over(th.canvas_bg);
        let surf_ratio = th.text_primary.contrast_ratio(eff_surface);
        assert!(
            surf_ratio >= 7.0,
            "Theme `{}` primary text contrast on surface too low: {surf_ratio:.2}",
            th.name
        );
    }
}

#[test]
fn icon_library_has_100_plus_icons_and_fuzzy_suggestions() {
    assert!(ICONS.len() >= 100);
    for ic in ICONS {
        assert!(!ic.name.is_empty());
        assert!(ic.svg.contains('<') && ic.svg.contains('>'));
    }
    assert_eq!(find_icon("ai").map(|i| i.name), Some("sparkles"));
    assert_eq!(find_icon("db").map(|i| i.name), Some("database"));
    assert_eq!(
        find_icon("shield_check").map(|i| i.name),
        Some("shield-check")
    );
    let suggestions = suggest_icons("shild", 3);
    assert!(suggestions.iter().any(|s| s.contains("shield")));
}
