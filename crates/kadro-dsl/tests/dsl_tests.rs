use kadro_core::*;
use kadro_dsl::{KADRO_DSL_SPEC, KADRO_GBNF, mermaid_to_kdr, parse_auto, parse_kdr};

#[test]
fn parses_shorthand_without_artboard() {
    let doc = parse_kdr(r#"text "Hello World" size=32 weight=700"#).unwrap();
    assert_eq!(doc.artboards.len(), 1);
    assert_eq!(doc.artboards[0].children.len(), 1);
}

#[test]
fn supports_color_functions_arithmetic_and_interpolation() {
    let src = r#"
        $base = #6366f1
        $w = 400 + 50 * 2
        $mixed = mix($base, #10b981, 0.5)
        $txt = contrast_text($base)
        artboard "Expr" size=800x400 bg=linear(135, darken($base, 0.3), lighten($base, 0.1)) {
            card w=$w fill=alpha($mixed, 0.2) {
                text "Width=${w}px" color=$txt
            }
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    let card = &doc.artboards[0].children[0];
    assert_eq!(card.layout.width, DimensionValue::Px(500.0));
    match &card.children[0].kind {
        NodeKind::Text { content, .. } => assert_eq!(content, "Width=500px"),
        other => panic!("Expected text, got {other:?}"),
    }
}

#[test]
fn supports_component_slots_and_named_args() {
    let src = r#"
        component panel($title, $accent = #6366f1) {
            card border=$accent pad=20 {
                text $title size=18 weight=700
                slot
            }
        }
        artboard "Slots" 800x400 {
            use panel(accent=#10b981, title="Injected") {
                badge "Inside Slot"
            }
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    let card = &doc.artboards[0].children[0];
    assert_eq!(card.children.len(), 2);
    assert_eq!(card.style.stroke, Some(Color::rgb(16, 185, 129)));
}

#[test]
fn enforces_component_recursion_and_error_spans() {
    let rec = r#"
        component boom($x) { use boom($x) }
        artboard "Rec" 400x400 { use boom(1) }
    "#;
    assert!(parse_kdr(rec).is_err());

    let bad_syntax = "artboard \"Broken\" 400x400 {\n  text \"unterminated\n}";
    let err = parse_kdr(bad_syntax).unwrap_err();
    assert!(err.to_string().contains("2:"));
}

#[test]
fn parses_json_yaml_and_mermaid_sequence() {
    let doc = parse_kdr(r#"artboard "RT" 640x360 { text "Hello" size=24 }"#).unwrap();
    let json_s = serde_json::to_string(&doc).unwrap();
    let back_json = parse_auto(&json_s, Some("json")).unwrap();
    assert_eq!(back_json.artboards[0].width, 640.0);

    let seq = r#"
        sequenceDiagram
        participant C as Client
        participant S as Server
        C->>S: POST /render
        S-->>C: 200 SVG+PNG
    "#;
    let kdr = mermaid_to_kdr(seq, "obsidian").unwrap();
    let seq_doc = parse_kdr(&kdr).unwrap();
    assert_eq!(seq_doc.artboards[0].connectors.len(), 2);

    assert!(KADRO_GBNF.contains("artboard-stmt"));
    assert!(KADRO_DSL_SPEC.contains("connect"));
}
