use kadro_core::*;
use kadro_dsl::parse_kdr;
use kadro_layout::solve_document;
use kadro_render::{SvgOptions, render_artboard_png, render_artboard_svg};

#[test]
fn charts_sanitize_nan_inf_empty_and_negative_values_with_zero_nan_in_svg() {
    let kinds = [
        ChartKind::Bar,
        ChartKind::HBar,
        ChartKind::Line,
        ChartKind::Area,
        ChartKind::Donut,
        ChartKind::Spark,
        ChartKind::Radar,
        ChartKind::Heatmap,
    ];
    for kind in kinds {
        let mut ab = Artboard::new("ChartEdge", 600.0, 360.0);
        ab.children.push(Node::new(
            "ch",
            NodeKind::Chart(ChartSpec {
                kind,
                title: Some("Adversarial <Data> & 'Edge'".into()),
                labels: vec!["A".into(), "B".into(), "C".into()],
                series: vec![ChartSeries {
                    name: "S1".into(),
                    values: vec![f64::NAN, f64::INFINITY, -42.5, f64::NEG_INFINITY, 0.0],
                    color: None,
                }],
                unit: Some("%".into()),
                show_values: true,
                show_grid: true,
                show_legend: true,
                colors: Vec::new(),
            }),
        ));
        let doc = Document {
            theme: "obsidian".into(),
            tokens: Default::default(),
            artboards: vec![ab],
        };
        let layout = solve_document(&doc).unwrap();
        let svg = render_artboard_svg(&layout.artboards[0], &SvgOptions::default());
        assert!(
            !svg.contains("NaN") && !svg.contains("inf"),
            "Chart {kind:?} emitted NaN/inf in SVG!"
        );
        assert!(svg.contains("&lt;Data&gt; &amp;"));
    }
}

#[test]
fn xml_escapes_special_characters_across_all_widgets() {
    let src = r#"
        theme "obsidian"
        artboard "XSS & Escape" size=1200x900 pad=36 gap=14 {
            text "<script>alert('xss')</script> & \"safe\"" size=18
            badge "<tag>&ok" icon="sparkles"
            stat label="<KPI>" value="100% & >0" delta="+5%" trend=[1, 2, 3]
            qr "https://example.com/?a=1&b=2" label="<scan>&go"
            callout type=warning title="<Warn> & Test" text="Body <img src=x> & safe"
            timeline items=[{ date: "v1&2", title: "<Title>", desc: "a < b & c > d", status: "done" }]
            tree title="<root>/" items=["src/ # <dir> & safe", "  main.rs # 1 < 2"]
            table headers=["<Col>"] rows=[["a & b < c"]]
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    let layout = solve_document(&doc).unwrap();
    let svg = render_artboard_svg(&layout.artboards[0], &SvgOptions::default());
    assert!(!svg.contains("<script>"));
    assert!(!svg.contains("<img "));
    assert!(svg.contains("&lt;script&gt;"));
    // Must parse cleanly through strict XML parser (`usvg`) when rasterizing!
    let png = render_artboard_png(&layout.artboards[0], 1.0, &SvgOptions::default(), None).unwrap();
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
}

#[test]
fn all_12_themes_and_all_6_backdrops_emit_strict_svg11_without_rgba() {
    let backdrops = ["dots", "grid", "blueprint", "cross", "radial_glow", "paper"];
    for (ti, theme) in Theme::all().iter().enumerate() {
        let bd = backdrops[ti % backdrops.len()];
        let src = format!(
            r#"theme "{}"
            artboard "T" size=800x500 pad=32 gap=14 backdrop={bd} {{
                stat label="Theme" value="{}" delta="OK" trend=[1,3,2,5]
                callout type=tip title="Strict SVG" text="Pure hex and opacity attributes everywhere."
                qr "https://github.com/Sinfinal/kadro" size=84
            }}"#,
            theme.name, theme.name
        );
        let doc = parse_kdr(&src).unwrap();
        let layout = solve_document(&doc).unwrap();
        let svg = render_artboard_svg(&layout.artboards[0], &SvgOptions::default());
        assert!(
            !svg.contains("rgba("),
            "Theme `{}` + backdrop `{bd}` emitted non-SVG-1.1 rgba() attribute!",
            theme.name
        );
    }
}

#[test]
fn renders_cjk_chinese_png_via_lazy_system_font_fallback() {
    let src = r#"
        theme "obsidian"
        artboard "中文渲染测试" size=800x400 pad=36 gap=16 backdrop=dots {
            badge "纯 Rust 引擎" icon="sparkles" color=#a5b4fc
            text "无头矢量设计与自动布局引擎" size=28 weight=700
            callout type=tip title="中英文混排支持" text="自动按需加载系统 CJK 字体，离线零外部依赖。"
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    let layout = solve_document(&doc).unwrap();
    let png = render_artboard_png(&layout.artboards[0], 1.0, &SvgOptions::default(), None).unwrap();
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert!(
        png.len() > 8_000,
        "CJK PNG appears unexpectedly small: {} bytes",
        png.len()
    );
}
