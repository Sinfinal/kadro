use kadro_core::*;
use kadro_dsl::parse_kdr;
use kadro_layout::solve_document;
use kadro_lint::{lint_and_fix, lint_layout};

#[test]
fn all_15_builtin_templates_pass_lint_and_fix_with_zero_errors() {
    for tpl in TEMPLATES {
        let mut doc = parse_kdr(tpl.source)
            .unwrap_or_else(|e| panic!("Template `{}` failed to parse: {e}", tpl.id));
        let (_, report) = lint_and_fix(&mut doc, 4)
            .unwrap_or_else(|e| panic!("Template `{}` failed lint_and_fix: {e}", tpl.id));
        assert_eq!(
            report.errors,
            0,
            "Template `{}` still had lint errors after auto-fix:\n{}",
            tpl.id,
            report.format_compact()
        );
    }
}

#[test]
fn contrast_auto_fix_converges_across_all_12_themes_and_adversarial_colors() {
    let bad_colors = [
        "#111111", "#222233", "#555555", "#777777", "#999999", "#cccccc", "#eeeeee", "#3b2f63",
        "#1e3a5f", "#8a7f6d",
    ];
    for theme in Theme::all() {
        for hex in bad_colors {
            let src = format!(
                "theme \"{}\"\nartboard \"C\" 600x240 pad=28 {{\n  card pad=16 {{\n    text \"Contrast test\" size=14 color={hex}\n    badge \"Tag\" color={hex}\n  }}\n}}",
                theme.name
            );
            let mut doc = parse_kdr(&src).unwrap();
            let (_, report) = lint_and_fix(&mut doc, 4).unwrap();
            let contrast_errs: Vec<_> = report
                .issues
                .iter()
                .filter(|i| i.rule == "CONTRAST_FAIL")
                .collect();
            assert!(
                contrast_errs.is_empty(),
                "Theme `{}` with color `{hex}` failed to converge contrast: {contrast_errs:?}",
                theme.name
            );
        }
    }
}

#[test]
fn every_one_of_the_12_lint_rules_triggers_accurately() {
    // 1. TEXT_OVERFLOW (multi-line text forced into fixed tiny height box)
    let overflow_doc = parse_kdr(
        r#"artboard "O" 400x200 pad=20 {
            text "Line one\nLine two\nLine three\nLine four" w=160 h=20 size=18
        }"#,
    )
    .unwrap();
    let r = lint_layout(&solve_document(&overflow_doc).unwrap());
    assert!(
        r.issues.iter().any(|i| i.rule == "TEXT_OVERFLOW"),
        "expected TEXT_OVERFLOW, got: {}",
        r.format_compact()
    );

    // 2. CANVAS_CLIP
    let clip_doc =
        parse_kdr(r#"artboard "C" 200x120 pad=20 { card w=300 h=200 { text "Big" } }"#).unwrap();
    let r = lint_layout(&solve_document(&clip_doc).unwrap());
    assert!(r.issues.iter().any(|i| i.rule == "CANVAS_CLIP"));

    // 3. SIBLING_OVERLAP + 12. NEAR_MISALIGNMENT
    let ov_doc = parse_kdr(
        r#"artboard "S" 600x400 pad=20 {
            card #a pos=40,40 w=140 h=100 { text "A" }
            card #b pos=43,80 w=140 h=100 { text "B" }
        }"#,
    )
    .unwrap();
    let r = lint_layout(&solve_document(&ov_doc).unwrap());
    assert!(r.issues.iter().any(|i| i.rule == "SIBLING_OVERLAP"));
    assert!(r.issues.iter().any(|i| i.rule == "NEAR_MISALIGNMENT"));

    // 4. CONTRAST_FAIL + 7. FONT_TOO_SMALL + 8. CRAMPED_PADDING + 9. LOW_SAFE_MARGIN
    let style_doc = parse_kdr(
        r##"theme "obsidian"
        artboard "St" 500x300 pad=2 {
            card pad=3 {
                text "Tiny low contrast" size=8 color=#161b2a
            }
        }"##,
    )
    .unwrap();
    let r = lint_layout(&solve_document(&style_doc).unwrap());
    assert!(r.issues.iter().any(|i| i.rule == "CONTRAST_FAIL"));
    assert!(r.issues.iter().any(|i| i.rule == "FONT_TOO_SMALL"));
    assert!(r.issues.iter().any(|i| i.rule == "CRAMPED_PADDING"));
    assert!(r.issues.iter().any(|i| i.rule == "LOW_SAFE_MARGIN"));

    // 5. ARROW_COLLISION + 6. BROKEN_REF
    let arrow_doc = parse_kdr(
        r#"artboard "A" 900x400 pad=20 {
            card #a pos=40,140 w=140 h=90 { text "A" }
            card #mid pos=320,130 w=200 h=120 { text "Mid" }
            card #b pos=680,140 w=140 h=90 { text "B" }
            icon "does-not-exist-xyz"
            connect #a -> #b style=straight
            connect #a -> #ghost
        }"#,
    )
    .unwrap();
    let r = lint_layout(&solve_document(&arrow_doc).unwrap());
    assert!(r.issues.iter().any(|i| i.rule == "ARROW_COLLISION"));
    assert!(r.issues.iter().filter(|i| i.rule == "BROKEN_REF").count() >= 2);

    // 10. EMPTY_OR_ZERO_SIZE + 11. VISUAL_DENSITY
    let sparse_doc = parse_kdr(
        r#"artboard "Sp" 1400x1000 pad=40 {
            rect #zero w=0 h=0
            badge "Tiny"
        }"#,
    )
    .unwrap();
    let r = lint_layout(&solve_document(&sparse_doc).unwrap());
    assert!(r.issues.iter().any(|i| i.rule == "EMPTY_OR_ZERO_SIZE"));
    assert!(r.issues.iter().any(|i| i.rule == "VISUAL_DENSITY"));
}
