use kadro_dsl::parse_kdr;
use kadro_layout::solve_document;
use kadro_lint::{lint_and_fix, lint_layout};

#[test]
fn detects_contrast_tiny_font_cramped_padding_and_auto_fixes_to_zero_errors() {
    let src = r#"
        theme "obsidian"
        artboard "Broken" 600x360 pad=24 gap=16 {
            card #c1 pad=3 fill=#1e293b {
                text #t1 "Hard to read" size=8 color=#293548
                badge #b1 "Low" fill=#1e293b color=#334155 size=8
            }
        }
    "#;
    let mut doc = parse_kdr(src).unwrap();
    let before = lint_layout(&solve_document(&doc).unwrap());
    assert!(!before.passed);
    assert!(before.issues.iter().any(|i| i.rule == "CONTRAST_FAIL"));
    assert!(before.issues.iter().any(|i| i.rule == "FONT_TOO_SMALL"));
    assert!(before.issues.iter().any(|i| i.rule == "CRAMPED_PADDING"));

    let (_, after) = lint_and_fix(&mut doc, 4).unwrap();
    assert!(
        after.passed && after.warnings == 0,
        "Expected auto-fix to clear all errors/warnings, remaining: {:?}",
        after.issues
    );
    assert!(!after.fixes_applied.is_empty());
}

#[test]
fn detects_broken_refs_overlap_clipping_and_misalignment() {
    let src = r#"
        theme "obsidian"
        artboard "Issues" 500x300 pad=20 {
            card #a pos=20,20 w=200 h=100 {
                icon "nonexistent_icon_xyz" size=20
            }
            card #b pos=120,23 w=200 h=100 {
                text "Overlapping & slightly misaligned" size=14
            }
            card #clip pos=420,240 w=200 h=120 {
                text "Clipped outside canvas" size=14
            }
            connect #a -> #ghost_node
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    let report = lint_layout(&solve_document(&doc).unwrap());
    let rules: Vec<&str> = report.issues.iter().map(|i| i.rule.as_str()).collect();
    assert!(
        rules.contains(&"BROKEN_REF"),
        "missing BROKEN_REF in {rules:?}"
    );
    assert!(
        rules.contains(&"SIBLING_OVERLAP"),
        "missing SIBLING_OVERLAP in {rules:?}"
    );
    assert!(
        rules.contains(&"CANVAS_CLIP"),
        "missing CANVAS_CLIP in {rules:?}"
    );
    assert!(
        rules.contains(&"NEAR_MISALIGNMENT"),
        "missing NEAR_MISALIGNMENT in {rules:?}"
    );
}

#[test]
fn auto_fix_expands_clipped_artboard_cleanly() {
    let src = r#"
        artboard "Small" 300x120 pad=20 {
            card w=420 h=200 pad=16 {
                text "Wide card overflows artboard" size=16
            }
        }
    "#;
    let mut doc = parse_kdr(src).unwrap();
    let (layout, report) = lint_and_fix(&mut doc, 3).unwrap();
    assert!(report.passed, "Remaining issues: {:?}", report.issues);
    assert!(layout.artboards[0].width >= 440.0);
    assert!(layout.artboards[0].height >= 220.0);
}
