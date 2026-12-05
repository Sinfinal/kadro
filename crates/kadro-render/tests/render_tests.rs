use kadro_core::TEMPLATES;
use kadro_dsl::parse_kdr;
use kadro_layout::solve_document;
use kadro_render::{
    SvgOptions, diff_layouts, diff_png_bytes, render_artboard_png, render_artboard_svg,
    render_document_pdf,
};

#[test]
fn svg_is_strict_svg11_without_rgba_attributes() {
    for tpl in TEMPLATES {
        let doc = parse_kdr(tpl.source).unwrap();
        let layout = solve_document(&doc).unwrap();
        for ab in &layout.artboards {
            let svg = render_artboard_svg(ab, &SvgOptions::default());
            assert!(svg.starts_with("<svg "));
            assert!(svg.ends_with("</svg>"));
            assert!(
                !svg.contains("fill=\"rgba(") && !svg.contains("stroke=\"rgba("),
                "Template `{}` emitted non-SVG1.1 rgba() attribute!",
                tpl.id
            );
        }
    }
}

#[test]
fn sketch_mode_is_100_percent_deterministic() {
    let src = kadro_core::find_template("sketch-whiteboard")
        .unwrap()
        .source;
    let l1 = solve_document(&parse_kdr(src).unwrap()).unwrap();
    let l2 = solve_document(&parse_kdr(src).unwrap()).unwrap();
    let s1 = render_artboard_svg(&l1.artboards[0], &SvgOptions::default());
    let s2 = render_artboard_svg(&l2.artboards[0], &SvgOptions::default());
    assert_eq!(s1, s2);
}

#[test]
fn renders_valid_png_at_2x_and_multipage_vector_pdf() {
    let src = kadro_core::find_template("pitch-deck").unwrap().source;
    let doc = parse_kdr(src).unwrap();
    let layout = solve_document(&doc).unwrap();
    assert_eq!(layout.artboards.len(), 3);

    // 2x Retina PNG check
    let png = render_artboard_png(&layout.artboards[0], 2.0, &SvgOptions::default(), None).unwrap();
    assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]); // PNG signature
    let width = u32::from_be_bytes([png[16], png[17], png[18], png[19]]);
    let height = u32::from_be_bytes([png[20], png[21], png[22], png[23]]);
    assert_eq!(width, 2560);
    assert_eq!(height, 1440);

    // Multi-page PDF check (3 pages!)
    let pdf = render_document_pdf(&layout, &SvgOptions::default(), None).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let pdf_str = String::from_utf8_lossy(&pdf);
    assert!(pdf_str.contains("/Count 3"), "Expected 3-page PDF!");
}

#[test]
fn ssim_pixel_and_semantic_diff_detect_changes() {
    let a = r#"artboard "D" 400x200 pad=24 { text #title "Hello" size=28 color=#ffffff }"#;
    let b = r#"artboard "D" 400x200 pad=24 { text #title "Hello" size=28 color=#10b981; badge #new "Added" }"#;
    let la = solve_document(&parse_kdr(a).unwrap()).unwrap();
    let lb = solve_document(&parse_kdr(b).unwrap()).unwrap();
    let pa = render_artboard_png(&la.artboards[0], 1.0, &SvgOptions::default(), None).unwrap();
    let pb = render_artboard_png(&lb.artboards[0], 1.0, &SvgOptions::default(), None).unwrap();

    let (same, _) = diff_png_bytes(&pa, &pa).unwrap();
    assert!((same.ssim - 1.0).abs() < 1e-6);
    assert_eq!(same.changed_pixels, 0);

    let (diff, heatmap) = diff_png_bytes(&pa, &pb).unwrap();
    assert!(diff.ssim < 0.999);
    assert!(diff.changed_pixels > 100);
    assert_eq!(&heatmap[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);

    let sem = diff_layouts(&la.artboards[0], &lb.artboards[0]);
    assert!(!sem.identical);
    assert!(
        sem.changes
            .iter()
            .any(|c| c.node_id == "new" && c.change == "added")
    );
}

#[test]
fn renders_all_8_chart_types_including_edge_cases() {
    let src = r#"
        artboard "Charts" 1000x800 pad=24 {
            grid cols=2 gap=16 grow=1 {
                chart type=bar labels=["A","B"] values=[10,20]
                chart type=hbar labels=["X","Y"] values=[100,10] unit="ms"
                chart type=line labels=["1","2","3"] series=[{name:"S1",values:[1,5,3]},{name:"S2",values:[4,2,6]}]
                chart type=area labels=["1","2","3"] values=[2,8,5]
                chart type=donut labels=["Rust","Go"] values=[70,30]
                chart type=spark values=[5,3,6,2,8]
                chart type=radar labels=["A","B","C","D"] values=[80,60,90,70]
                chart type=heatmap series=[{name:"R1",values:[1,2,3]},{name:"R2",values:[3,2,1]}]
            }
        }
    "#;
    let layout = solve_document(&parse_kdr(src).unwrap()).unwrap();
    let svg = render_artboard_svg(&layout.artboards[0], &SvgOptions::default());
    assert!(svg.contains("<polygon"));
    let png = render_artboard_png(&layout.artboards[0], 1.0, &SvgOptions::default(), None).unwrap();
    assert!(png.len() > 2000);
}

#[test]
fn interactive_svg_emits_aria_tooltips_zero_rgba_and_rasterizes_cleanly() {
    let doc = parse_kdr(kadro_core::TEMPLATES[0].source).unwrap();
    let layout = solve_document(&doc).unwrap();
    let opts = SvgOptions {
        interactive: true,
        ..Default::default()
    };
    let svg = render_artboard_svg(&layout.artboards[0], &opts);
    assert!(svg.contains(r#"role="img""#));
    assert!(svg.contains("<title>"));
    assert!(svg.contains("<desc>"));
    assert!(svg.contains(r#"data-kadro-hover="1""#));
    assert!(
        !svg.contains("rgba("),
        "interactive SVG must stay strict SVG 1.1"
    );

    let png = render_artboard_png(&layout.artboards[0], 1.0, &opts, None).unwrap();
    assert!(png.starts_with(&[137, 80, 78, 71]));
    let pdf = render_document_pdf(&layout, &opts, None).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
}
