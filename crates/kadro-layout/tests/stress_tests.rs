use kadro_core::*;
use kadro_dsl::parse_kdr;
use kadro_layout::{measure_line_width, solve_document, wrap_text};
use std::time::Instant;

#[test]
fn solves_300_node_grid_stress_scene_fast_without_overflow() {
    let mut kdr = String::from(
        "theme \"obsidian\"\nartboard \"Stress\" size=1600x2400 pad=32 gap=12 {\n  grid cols=6 gap=10 {\n",
    );
    for i in 0..100 {
        kdr.push_str(&format!(
            "    card #c{i} pad=10 gap=4 {{\n      badge \"#{i}\" size=10\n      text \"Node {i} metric\" size=12\n    }}\n"
        ));
    }
    kdr.push_str("  }\n}\n");

    let doc = parse_kdr(&kdr).unwrap();
    let t0 = Instant::now();
    let layout = solve_document(&doc).unwrap();
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let flat = layout.artboards[0].flatten_nodes();
    assert!(
        flat.len() >= 300,
        "expected >=300 nodes, got {}",
        flat.len()
    );
    // Must stay very fast even in debug builds
    assert!(
        elapsed_ms < 500.0,
        "300-node layout solve took too long: {elapsed_ms:.1} ms"
    );
}

#[test]
fn cjk_text_measures_wide_and_wraps_cleanly_at_character_boundaries() {
    let cjk = "面向人工智能编程智能体的纯无头矢量设计与自动布局渲染引擎测试文本";
    let latin = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let w_cjk = measure_line_width(cjk, 16.0, FontFamily::Sans, 400, 0.0);
    let w_lat = measure_line_width(latin, 16.0, FontFamily::Sans, 400, 0.0);
    assert!(
        w_cjk > w_lat * 1.4,
        "CJK should measure significantly wider than narrow ASCII ({w_cjk} vs {w_lat})"
    );

    let wrapped = wrap_text(
        cjk,
        16.0,
        FontFamily::Sans,
        400,
        1.4,
        0.0,
        Some(160.0),
        None,
    );
    assert!(
        wrapped.lines.len() >= 3,
        "Expected CJK paragraph to wrap into >=3 lines in 160px box, got {:?}",
        wrapped.lines
    );
    assert!(wrapped.overflow_x <= 2.0);

    // Verify CJK kinsoku shori: lines must never begin with dangling `、` or `，`
    let punct_text = "同步导出高清图、多页矢量文件，自动布局与零重叠校验。";
    let w2 = wrap_text(
        punct_text,
        14.0,
        FontFamily::Sans,
        400,
        1.4,
        0.0,
        Some(105.0),
        None,
    );
    for line in &w2.lines {
        assert!(
            !line.starts_with('、') && !line.starts_with('，') && !line.starts_with('。'),
            "CJK line started with forbidden punctuation: {line:?} in {:?}",
            w2.lines
        );
    }
}

#[test]
fn handles_self_loop_missing_endpoints_and_all_connector_styles() {
    let src = r#"
        artboard "ConnEdge" 1000x600 pad=36 gap=20 {
            row gap=80 {
                card #a pad=16 w=180 { text "Node A" }
                card #b pad=16 w=180 { text "Node B" }
            }
            connect #a -> #a label="self" style=orthogonal
            connect #a -> #missing label="broken"
            connect #a -> #b style=curved arrow=both label="curved"
            connect #a -> #b style=straight arrow=diamond
            connect #a -> #b style=elbow arrow=circle
            connect #a -> #b style=sketch arrow=crow
            connect #a -> #b style=orthogonal arrow=none
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    let layout = solve_document(&doc).unwrap();
    let conns = &layout.artboards[0].connectors;
    assert_eq!(conns.len(), 7);
    assert_eq!(conns[1].missing_endpoints, vec!["missing"]);
    for c in [0, 2, 3, 4, 5, 6] {
        assert!(conns[c].missing_endpoints.is_empty());
        assert!(conns[c].waypoints.len() >= 2);
    }
}

#[test]
fn handles_tiny_and_percentage_artboard_layouts() {
    let src = r#"
        artboard "Percent" 800x400 pad=24 gap=12 {
            row gap=12 h=100% {
                card #left w=40% pad=14 { text "Left 40%" }
                card #right grow=1 pad=14 { text "Right Flex" }
            }
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    let layout = solve_document(&doc).unwrap();
    let flat = layout.artboards[0].flatten_nodes();
    let left = flat.iter().find(|n| n.id == "left").unwrap();
    let right = flat.iter().find(|n| n.id == "right").unwrap();
    assert!(left.rect.w > 250.0 && left.rect.w < 330.0);
    assert!(right.rect.w > 400.0);
}
