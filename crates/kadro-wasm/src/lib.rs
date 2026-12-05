//! Zero-glue WebAssembly (`wasm32-unknown-unknown`) bridge exposing Kadro's pure-Rust parser,
//! formatter, Taffy layout engine, 12 visual-lint rules, Mermaid/DOT importers, semantic layout diff,
//! and SVG/TSX/HTML/CSS/W3C exporters over a 4-function linear-memory JSON ABI.
//!
//! ```rust
//! use kadro_wasm::dispatch_json;
//!
//! let meta: serde_json::Value =
//!     serde_json::from_str(&dispatch_json(r#"{"op":"meta"}"#)).unwrap();
//! assert_eq!(meta["ok"], true);
//! assert_eq!(meta["templates"].as_array().unwrap().len(), 20);
//! ```

use kadro_core::*;
use kadro_dsl::{dot_to_kdr, format_kdr, mermaid_to_kdr, parse_auto_with_overrides};
use kadro_export::{
    build_inspect_report, export_css_tokens, export_react_tsx, export_standalone_html,
    export_w3c_tokens,
};
use kadro_layout::solve_document;
use kadro_lint::{lint_and_fix, lint_layout};
use kadro_render::{SvgOptions, diff_layouts, render_artboard_svg};
use serde::Deserialize;
use serde_json::json;
use std::cell::RefCell;

thread_local! {
    static RESULT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum WasmRequest {
    Meta,
    CatalogIcons {
        #[serde(default)]
        query: String,
    },
    Render {
        source: String,
        #[serde(default)]
        theme: Option<String>,
        #[serde(default)]
        brand_accent: Option<String>,
        #[serde(default)]
        auto_fix: bool,
        #[serde(default)]
        debug_bounds: bool,
        #[serde(default)]
        lint_overlay: bool,
        #[serde(default)]
        interactive: bool,
    },
    Format {
        source: String,
    },
    ImportMermaid {
        mermaid: String,
        #[serde(default = "default_theme")]
        theme: String,
    },
    ImportDot {
        dot: String,
        #[serde(default = "default_theme")]
        theme: String,
    },
    SemanticDiff {
        before_source: String,
        after_source: String,
        #[serde(default)]
        theme: Option<String>,
        #[serde(default)]
        auto_fix: bool,
        #[serde(default)]
        artboard_index: usize,
    },
    ExportTsx {
        source: String,
        #[serde(default)]
        theme: Option<String>,
        #[serde(default)]
        auto_fix: bool,
        #[serde(default)]
        artboard_index: usize,
    },
    ExportHtml {
        source: String,
        #[serde(default)]
        theme: Option<String>,
        #[serde(default)]
        auto_fix: bool,
    },
    ExportCssTokens {
        source: String,
        #[serde(default)]
        theme: Option<String>,
        #[serde(default)]
        auto_fix: bool,
    },
    ExportW3cTokens {
        source: String,
        #[serde(default)]
        theme: Option<String>,
        #[serde(default)]
        auto_fix: bool,
    },
}

fn default_theme() -> String {
    "obsidian".to_string()
}

fn eval_doc(
    source: &str,
    theme: Option<&str>,
    brand_accent: Option<&str>,
    auto_fix: bool,
) -> Result<(
    Document,
    kadro_layout::LayoutDocument,
    kadro_lint::LintReport,
)> {
    let forced_theme = theme.filter(|th| !th.is_empty() && *th != "auto");
    let mut ov = ThemeOverrides::default();
    if let Some(hex) = brand_accent
        && !hex.trim().is_empty()
        && let Some(c) = Color::parse(hex)
    {
        ov.accent = Some(c);
    }
    let mut doc = parse_auto_with_overrides(source, None, forced_theme, &ov)?;
    let (layout, lint) = if auto_fix {
        lint_and_fix(&mut doc, 4)?
    } else {
        let l = solve_document(&doc)?;
        let r = lint_layout(&l);
        (l, r)
    };
    Ok((doc, layout, lint))
}

/// Dispatch a JSON request string through the Kadro engine and return a JSON response string.
pub fn dispatch_json(req_json: &str) -> String {
    let req: WasmRequest = match serde_json::from_str(req_json) {
        Ok(r) => r,
        Err(e) => {
            return json!({ "ok": false, "error": format!("Invalid request: {e}") }).to_string();
        }
    };

    let res: Result<serde_json::Value> = match req {
        WasmRequest::Meta => {
            let themes: Vec<_> = Theme::all()
                .into_iter()
                .map(|t| {
                    json!({
                        "name": t.name,
                        "dark": t.dark,
                        "accent": t.accent.to_hex(),
                        "description": t.description,
                    })
                })
                .collect();
            let templates: Vec<_> = TEMPLATES
                .iter()
                .map(|t| {
                    json!({
                        "id": t.id,
                        "category": t.category,
                        "size": t.size,
                        "description": t.description,
                        "source": t.source,
                    })
                })
                .collect();
            Ok(json!({
                "ok": true,
                "version": env!("CARGO_PKG_VERSION"),
                "themes": themes,
                "templates": templates,
                "icons_count": ICONS.len(),
            }))
        }
        WasmRequest::CatalogIcons { query } => {
            let q = query.trim().to_ascii_lowercase();
            let icons: Vec<_> = ICONS
                .iter()
                .filter(|i| q.is_empty() || i.name.contains(&q) || i.category.contains(&q))
                .map(|i| json!({ "name": i.name, "category": i.category }))
                .collect();
            Ok(json!({ "ok": true, "icons": icons }))
        }
        WasmRequest::Render {
            source,
            theme,
            brand_accent,
            auto_fix,
            debug_bounds,
            lint_overlay,
            interactive,
        } => eval_doc(&source, theme.as_deref(), brand_accent.as_deref(), auto_fix).map(
            |(_, layout, lint)| {
                let opts = SvgOptions {
                    debug_bounds,
                    lint_overlay: if lint_overlay {
                        lint.issues.clone()
                    } else {
                        Vec::new()
                    },
                    interactive,
                };
                let mut total_svg_bytes = 0usize;
                let artboards: Vec<_> = layout
                    .artboards
                    .iter()
                    .map(|ab| {
                        let svg = render_artboard_svg(ab, &opts);
                        total_svg_bytes += svg.len();
                        json!({
                            "id": ab.id,
                            "name": ab.name,
                            "width": ab.width,
                            "height": ab.height,
                            "svg_bytes": svg.len(),
                            "svg": svg,
                        })
                    })
                    .collect();
                let inspect = build_inspect_report(&layout);
                let dsl_bytes = source.len().max(1);
                let ratio = ((total_svg_bytes as f64 / dsl_bytes as f64) * 10.0).round() / 10.0;
                json!({
                    "ok": true,
                    "dsl_bytes": source.len(),
                    "svg_bytes": total_svg_bytes,
                    "compression_ratio": ratio,
                    "artboards": artboards,
                    "lint": lint,
                    "inspect": inspect,
                })
            },
        ),
        WasmRequest::Format { source } => {
            format_kdr(&source).map(|kdr| json!({ "ok": true, "kdr": kdr }))
        }
        WasmRequest::ImportMermaid { mermaid, theme } => {
            mermaid_to_kdr(&mermaid, &theme).map(|kdr| json!({ "ok": true, "kdr": kdr }))
        }
        WasmRequest::ImportDot { dot, theme } => {
            dot_to_kdr(&dot, &theme).map(|kdr| json!({ "ok": true, "kdr": kdr }))
        }
        WasmRequest::SemanticDiff {
            before_source,
            after_source,
            theme,
            auto_fix,
            artboard_index,
        } => {
            let (_, layout_a, _) = match eval_doc(&before_source, theme.as_deref(), None, auto_fix)
            {
                Ok(v) => v,
                Err(e) => return json!({ "ok": false, "error": e.to_string() }).to_string(),
            };
            let (_, layout_b, _) = match eval_doc(&after_source, theme.as_deref(), None, auto_fix) {
                Ok(v) => v,
                Err(e) => return json!({ "ok": false, "error": e.to_string() }).to_string(),
            };
            let ab_a = layout_a
                .artboards
                .get(artboard_index)
                .or_else(|| layout_a.artboards.first());
            let ab_b = layout_b
                .artboards
                .get(artboard_index)
                .or_else(|| layout_b.artboards.first());
            match (ab_a, ab_b) {
                (Some(a), Some(b)) => {
                    let report = diff_layouts(a, b);
                    Ok(json!({ "ok": true, "diff": report }))
                }
                _ => Err(KadroError::Other("Missing artboard to compare".into())),
            }
        }
        WasmRequest::ExportTsx {
            source,
            theme,
            auto_fix,
            artboard_index,
        } => eval_doc(&source, theme.as_deref(), None, auto_fix).and_then(|(_, layout, _)| {
            let ab = layout
                .artboards
                .get(artboard_index)
                .or_else(|| layout.artboards.first())
                .ok_or_else(|| KadroError::Export("No artboards in document".into()))?;
            Ok(json!({ "ok": true, "tsx": export_react_tsx(ab, None) }))
        }),
        WasmRequest::ExportHtml {
            source,
            theme,
            auto_fix,
        } => eval_doc(&source, theme.as_deref(), None, auto_fix).map(|(_, layout, _)| {
            let html = export_standalone_html(&layout, &SvgOptions::default());
            json!({ "ok": true, "html": html })
        }),
        WasmRequest::ExportCssTokens {
            source,
            theme,
            auto_fix,
        } => eval_doc(&source, theme.as_deref(), None, auto_fix)
            .map(|(doc, _, _)| json!({ "ok": true, "css": export_css_tokens(&doc) })),
        WasmRequest::ExportW3cTokens {
            source,
            theme,
            auto_fix,
        } => eval_doc(&source, theme.as_deref(), None, auto_fix)
            .map(|(doc, _, _)| json!({ "ok": true, "tokens": export_w3c_tokens(&doc) })),
    };

    match res {
        Ok(v) => v.to_string(),
        Err(e) => json!({ "ok": false, "error": e.to_string() }).to_string(),
    }
}

/// Allocate `len` bytes in WASM linear memory so the JS host can copy UTF-8 JSON into it.
#[unsafe(no_mangle)]
pub extern "C" fn kadro_alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len.max(1));
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Free a buffer previously allocated with `kadro_alloc`.
///
/// # Safety
/// `ptr` must have been returned by `kadro_alloc(len)` and not already freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kadro_dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        let cap = len.max(1);
        drop(unsafe { Vec::from_raw_parts(ptr, 0, cap) });
    }
}

/// Execute a JSON request buffer and store the UTF-8 JSON response in the internal result buffer.
/// Returns the byte length of the response; read bytes from `kadro_result_ptr()`.
///
/// # Safety
/// `ptr` must point to `len` valid readable bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kadro_call(ptr: *const u8, len: usize) -> usize {
    let slice = if ptr.is_null() || len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    let input = std::str::from_utf8(slice).unwrap_or("{}");
    let response = dispatch_json(input);
    let bytes = response.into_bytes();
    let out_len = bytes.len();
    RESULT_BUF.with(|cell| {
        *cell.borrow_mut() = bytes;
    });
    out_len
}

/// Pointer to the latest UTF-8 JSON response buffer produced by `kadro_call`.
#[unsafe(no_mangle)]
pub extern "C" fn kadro_result_ptr() -> *const u8 {
    RESULT_BUF.with(|cell| cell.borrow().as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_dispatch_handles_meta_render_mermaid_and_exports() {
        let meta: serde_json::Value =
            serde_json::from_str(&dispatch_json(r#"{"op":"meta"}"#)).unwrap();
        assert_eq!(meta["ok"], true);
        assert_eq!(meta["themes"].as_array().unwrap().len(), 12);
        assert!(meta["templates"].as_array().unwrap().len() >= 15);

        let src = TEMPLATES[0].source;
        let render_req = json!({
            "op": "render",
            "source": src,
            "auto_fix": true,
            "lint_overlay": true,
        })
        .to_string();
        let rendered: serde_json::Value =
            serde_json::from_str(&dispatch_json(&render_req)).unwrap();
        assert_eq!(rendered["ok"], true);
        assert!(
            rendered["artboards"][0]["svg"]
                .as_str()
                .unwrap()
                .starts_with("<svg ")
        );

        let mmd_req = json!({
            "op": "import_mermaid",
            "mermaid": "flowchart LR\nA[Web] --> B[WASM]",
            "theme": "obsidian"
        })
        .to_string();
        let mmd: serde_json::Value = serde_json::from_str(&dispatch_json(&mmd_req)).unwrap();
        assert_eq!(mmd["ok"], true);
        assert!(mmd["kdr"].as_str().unwrap().contains("connect #a -> #b"));

        let tsx_req = json!({ "op": "export_tsx", "source": src }).to_string();
        let tsx: serde_json::Value = serde_json::from_str(&dispatch_json(&tsx_req)).unwrap();
        assert_eq!(tsx["ok"], true);
        assert!(tsx["tsx"].as_str().unwrap().contains("export function"));

        let css_req = json!({ "op": "export_css_tokens", "source": src }).to_string();
        let css: serde_json::Value = serde_json::from_str(&dispatch_json(&css_req)).unwrap();
        assert_eq!(css["ok"], true);
        assert!(css["css"].as_str().unwrap().contains("@theme"));

        let dot_req = json!({
            "op": "import_dot",
            "dot": "digraph G { a -> b [label=\"gRPC\"]; }",
            "theme": "linear"
        })
        .to_string();
        let dot: serde_json::Value = serde_json::from_str(&dispatch_json(&dot_req)).unwrap();
        assert_eq!(dot["ok"], true);
        assert!(dot["kdr"].as_str().unwrap().contains("connect #a -> #b"));

        let fmt_req =
            json!({ "op": "format", "source": "artboard \"Hi\" 400x200{\ntext \"Yo\"\n}" })
                .to_string();
        let fmt: serde_json::Value = serde_json::from_str(&dispatch_json(&fmt_req)).unwrap();
        assert_eq!(fmt["ok"], true);
        assert!(fmt["kdr"].as_str().unwrap().contains("  text \"Yo\""));

        let diff_req = json!({
            "op": "semantic_diff",
            "before_source": "artboard \"A\" 600x300 { text #t \"One\" size=18 }",
            "after_source": "artboard \"A\" 600x300 { text #t \"One\" size=32\n badge #b \"New\" }",
        })
        .to_string();
        let diff: serde_json::Value = serde_json::from_str(&dispatch_json(&diff_req)).unwrap();
        assert_eq!(diff["ok"], true);
        assert_eq!(diff["diff"]["identical"], false);
        assert!(!diff["diff"]["changes"].as_array().unwrap().is_empty());

        let html_req = json!({ "op": "export_html", "source": src }).to_string();
        let html: serde_json::Value = serde_json::from_str(&dispatch_json(&html_req)).unwrap();
        assert_eq!(html["ok"], true);
        assert!(html["html"].as_str().unwrap().contains("Kadro Presenter"));

        let brand_req = json!({
            "op": "render",
            "source": "theme \"obsidian\"\nartboard \"B\" 600x240 { badge \"Hi\" }",
            "brand_accent": "#f97316",
            "interactive": true,
            "auto_fix": true
        })
        .to_string();
        let brand: serde_json::Value = serde_json::from_str(&dispatch_json(&brand_req)).unwrap();
        assert_eq!(brand["ok"], true);
        let bsvg = brand["artboards"][0]["svg"].as_str().unwrap();
        assert!(bsvg.contains(r#"role="img""#) && bsvg.contains("<title>Badge: Hi</title>"));
        assert!(meta["icons_count"].as_u64().unwrap() >= 175);
    }
}
