use kadro_core::*;
use kadro_dsl::parse_kdr;
use kadro_layout::{measure_line_width, solve_document, wrap_text};

#[test]
fn font_metrics_and_wrapping_are_accurate() {
    let w_short = measure_line_width("Hi", 16.0, FontFamily::Sans, 400, 0.0);
    let w_long = measure_line_width("Hello Kadro Engine", 16.0, FontFamily::Sans, 400, 0.0);
    assert!(w_short > 10.0 && w_long > w_short * 4.0);

    let wrapped = wrap_text(
        "Pure-Rust Flexbox and Grid auto-layout with embedded IBM Plex Sans typography",
        16.0,
        FontFamily::Sans,
        400,
        1.4,
        0.0,
        Some(180.0),
        Some(2),
    );
    assert_eq!(wrapped.lines.len(), 2);
    assert!(wrapped.truncated);
    assert!(wrapped.lines[1].ends_with('…'));
}

#[test]
fn css_grid_respects_artboard_width_with_col_span() {
    let src = r#"
        artboard "Grid" 1200x700 pad=40 gap=16 {
            grid cols=3 gap=16 grow=1 {
                card #wide col_span=2 pad=20 {
                    text "A very long headline inside a two-column spanning bento card that must wrap cleanly inside 2fr" size=22 weight=700
                }
                card #side pad=20 {
                    text "Third column card stays strictly inside 1200px bounds" size=15
                }
            }
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    let layout = solve_document(&doc).unwrap();
    let flat = layout.artboards[0].flatten_nodes();
    let side = flat.iter().find(|n| n.id == "side").unwrap();
    assert!(
        side.rect.right() <= 1162.0,
        "Grid child overflowed artboard: right={}",
        side.rect.right()
    );
}

#[test]
fn vertical_stack_connectors_choose_bottom_to_top_sides() {
    let src = r#"
        artboard "StackConn" 800x600 pad=40 gap=40 {
            card #top pad=20 { text "Top Service" size=18 }
            card #bot pad=20 { text "Bottom DB" size=18 }
            connect #top -> #bot label="SQL" style=orthogonal
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    let layout = solve_document(&doc).unwrap();
    let rc = &layout.artboards[0].connectors[0];
    assert_eq!(rc.from_side, AnchorSide::Bottom);
    assert_eq!(rc.to_side, AnchorSide::Top);
    assert!(rc.colliding_nodes.is_empty());
}

#[test]
fn obstacle_avoiding_orthogonal_router_bypasses_middle_card() {
    let src = r#"
        artboard "Obs" 1000x500 pad=40 {
            card #a pos=40,180 w=160 h=100 { text "A" }
            card #blocker pos=360,160 w=200 h=140 { text "Middle Obstacle" }
            card #b pos=720,180 w=160 h=100 { text "B" }
            connect #a -> #b style=orthogonal
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    let layout = solve_document(&doc).unwrap();
    let rc = &layout.artboards[0].connectors[0];
    assert!(
        rc.colliding_nodes.is_empty(),
        "Orthogonal router failed to avoid obstacle: {:?}",
        rc.colliding_nodes
    );
}

#[test]
fn fork_connector_labels_never_overlap() {
    let src = r#"
        artboard "Fork" 1200x600 pad=40 {
            row gap=120 grow=1 align=center justify=center {
                card #src pad=20 w=180 { text "Linting" size=16 }
                col gap=36 {
                    card #top pad=20 w=180 { text "AutoFixing" size=16 }
                    card #bot pad=20 w=180 { text "Exporting" size=16 }
                }
            }
            connect #src -> #top label="errors found" style=orthogonal
            connect #src -> #bot label="0 errors" style=orthogonal
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    let layout = solve_document(&doc).unwrap();
    let p0 = layout.artboards[0].connectors[0].label_pos.unwrap();
    let p1 = layout.artboards[0].connectors[1].label_pos.unwrap();
    let dist = (p0.0 - p1.0).hypot(p0.1 - p1.1);
    assert!(
        dist >= 24.0,
        "Forked connector labels overlapped: p0={p0:?}, p1={p1:?}, dist={dist}"
    );
}
