use kadro_dsl::parse_kdr;
use kadro_export::{
    build_inspect_report, export_react_tsx, export_standalone_html, export_w3c_tokens,
};
use kadro_layout::solve_document;
use kadro_render::SvgOptions;

#[test]
fn exports_tsx_html_tokens_and_inspect() {
    let src = r#"
        theme "obsidian"
        $brand = #6366f1
        artboard "Hero Card" 800x400 pad=24 {
            card #c1 pad=16 {
                text #h1 "Ship Fast" size=28 weight=700 color=#ffffff
                badge "v1.0" color=#a5b4fc
            }
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    let layout = solve_document(&doc).unwrap();

    let tsx = export_react_tsx(&layout.artboards[0], None);
    assert!(tsx.contains("export function HeroCard()"));
    assert!(tsx.contains("Ship Fast"));

    let html = export_standalone_html(&layout, &SvgOptions::default());
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("<svg"));

    let tokens = export_w3c_tokens(&doc);
    assert_eq!(tokens["custom"]["brand"]["$value"], "#6366f1");
    assert_eq!(tokens["theme"]["name"]["$value"], "obsidian");

    let inspect = build_inspect_report(&layout);
    assert!(inspect.lint.passed);
    let h1 = inspect.artboards[0]
        .nodes
        .iter()
        .find(|n| n.id == "h1")
        .unwrap();
    assert!(h1.contrast_ratio.unwrap() > 10.0);
}
