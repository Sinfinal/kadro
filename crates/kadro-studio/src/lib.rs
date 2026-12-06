use base64::Engine;
use kadro_core::*;
use kadro_dsl::{dot_to_kdr, format_kdr, mermaid_to_kdr, parse_auto_with_overrides};
use kadro_export::{build_inspect_report, export_css_tokens, export_react_tsx};
use kadro_layout::solve_document;
use kadro_lint::{lint_and_fix, lint_layout};
use kadro_render::{
    SvgOptions, diff_layouts, diff_png_bytes, render_artboard_png, render_artboard_svg,
    render_document_pdf,
};
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;
use std::time::{Instant, UNIX_EPOCH};
use tiny_http::{Header, Method, Response, Server};

#[derive(Debug, Deserialize)]
struct RenderReq {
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
    #[serde(default)]
    artboard_index: usize,
    #[serde(default = "default_scale")]
    scale: f32,
}

#[derive(Debug, Deserialize)]
struct DiffReq {
    before_source: String,
    after_source: String,
    #[serde(default)]
    theme: Option<String>,
    #[serde(default)]
    auto_fix: bool,
    #[serde(default)]
    artboard_index: usize,
}

#[derive(Debug, Deserialize)]
struct MermaidReq {
    mermaid: String,
    #[serde(default = "default_theme")]
    theme: String,
}

#[derive(Debug, Deserialize)]
struct DotReq {
    dot: String,
    #[serde(default = "default_theme")]
    theme: String,
}

#[derive(Debug, Deserialize)]
struct FormatReq {
    source: String,
}

fn default_scale() -> f32 {
    2.0
}
fn default_theme() -> String {
    "paper".to_string()
}

/// Start Kadro's embedded local Live Studio HTTP server.
pub fn run_studio(file: Option<PathBuf>, port: u16) -> Result<()> {
    let addr = format!("127.0.0.1:{port}");
    let server = Server::http(&addr)
        .map_err(|e| KadroError::Other(format!("Failed to bind studio at {addr}: {e}")))?;

    let initial_source = match &file {
        Some(p) if p.exists() => std::fs::read_to_string(p)?,
        _ => TEMPLATES
            .iter()
            .find(|t| t.id == "architecture")
            .unwrap_or(&TEMPLATES[0])
            .source
            .to_string(),
    };

    eprintln!("Kadro Studio running at http://{addr}");
    if let Some(ref p) = file {
        eprintln!("Watching file: {}", p.display());
    }
    eprintln!("Press Ctrl+C to stop.");

    for mut req in server.incoming_requests() {
        let url = req.url().to_string();
        let method = req.method().clone();
        let mut body = String::new();
        if method == Method::Post {
            let _ = req.as_reader().read_to_string(&mut body);
        }
        let resp = dispatch_request(&method, &url, &body, &initial_source, file.as_ref());
        let _ = req.respond(resp);
    }

    Ok(())
}

/// Pure request dispatcher for Live Studio (also exercised directly by integration tests).
pub fn dispatch_request(
    method: &Method,
    url: &str,
    body: &str,
    initial_source: &str,
    file: Option<&PathBuf>,
) -> Response<std::io::Cursor<Vec<u8>>> {
    if *method == Method::Get && (url == "/" || url.starts_with("/?")) {
        let html = build_studio_html(initial_source, file.is_some());
        return Response::from_string(html)
            .with_header(Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap());
    }

    if *method == Method::Get && url == "/api/meta" {
        let themes: Vec<serde_json::Value> = Theme::all()
            .into_iter()
            .map(|t| json!({"name": t.name, "dark": t.dark, "accent": t.accent.to_hex()}))
            .collect();
        let templates: Vec<serde_json::Value> = TEMPLATES
            .iter()
            .map(|t| {
                json!({
                    "id": t.id,
                    "category": t.category,
                    "size": t.size,
                    "source": t.source
                })
            })
            .collect();
        let payload = serde_json::to_string(&json!({
            "version": env!("CARGO_PKG_VERSION"),
            "themes": themes,
            "templates": templates,
            "watching": file.map(|p| p.display().to_string()),
        }))
        .unwrap_or_else(|_| "{}".into());
        return Response::from_string(payload)
            .with_header(Header::from_bytes("Content-Type", "application/json").unwrap());
    }

    if *method == Method::Get && url == "/api/file" {
        let payload = if let Some(p) = file {
            let mtime = std::fs::metadata(p)
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            let content = std::fs::read_to_string(p).ok();
            json!({ "watching": true, "mtime": mtime, "source": content })
        } else {
            json!({ "watching": false, "mtime": 0 })
        };
        return Response::from_string(payload.to_string())
            .with_header(Header::from_bytes("Content-Type", "application/json").unwrap());
    }

    if *method == Method::Post && url == "/api/render" {
        return match serde_json::from_str::<RenderReq>(body) {
            Ok(r) => handle_render_api(r),
            Err(e) => json_error(400, &format!("Invalid request: {e}")),
        };
    }

    if *method == Method::Post && url == "/api/diff" {
        return match serde_json::from_str::<DiffReq>(body) {
            Ok(r) => handle_diff_api(r),
            Err(e) => json_error(400, &format!("Invalid diff request: {e}")),
        };
    }

    if *method == Method::Post && url == "/api/import/mermaid" {
        return match serde_json::from_str::<MermaidReq>(body) {
            Ok(r) => match mermaid_to_kdr(&r.mermaid, &r.theme) {
                Ok(kdr) => Response::from_string(json!({ "ok": true, "kdr": kdr }).to_string())
                    .with_header(Header::from_bytes("Content-Type", "application/json").unwrap()),
                Err(e) => json_error(200, &e.to_string()),
            },
            Err(e) => json_error(400, &format!("Invalid Mermaid import request: {e}")),
        };
    }

    if *method == Method::Post && url == "/api/import/dot" {
        return match serde_json::from_str::<DotReq>(body) {
            Ok(r) => match dot_to_kdr(&r.dot, &r.theme) {
                Ok(kdr) => Response::from_string(json!({ "ok": true, "kdr": kdr }).to_string())
                    .with_header(Header::from_bytes("Content-Type", "application/json").unwrap()),
                Err(e) => json_error(200, &e.to_string()),
            },
            Err(e) => json_error(400, &format!("Invalid Graphviz DOT import request: {e}")),
        };
    }

    if *method == Method::Post && url == "/api/format" {
        return match serde_json::from_str::<FormatReq>(body) {
            Ok(r) => match format_kdr(&r.source) {
                Ok(kdr) => Response::from_string(json!({ "ok": true, "kdr": kdr }).to_string())
                    .with_header(Header::from_bytes("Content-Type", "application/json").unwrap()),
                Err(e) => json_error(200, &e.to_string()),
            },
            Err(e) => json_error(400, &format!("Invalid format request: {e}")),
        };
    }

    if *method == Method::Post && url == "/api/export/png" {
        return match serde_json::from_str::<RenderReq>(body) {
            Ok(r) => match export_png_api(r) {
                Ok(bytes) => Response::from_data(bytes)
                    .with_header(Header::from_bytes("Content-Type", "image/png").unwrap()),
                Err(e) => json_error(400, &e.to_string()),
            },
            Err(e) => json_error(400, &e.to_string()),
        };
    }

    if *method == Method::Post && url == "/api/export/pdf" {
        return match serde_json::from_str::<RenderReq>(body) {
            Ok(r) => match export_pdf_api(r) {
                Ok(bytes) => Response::from_data(bytes)
                    .with_header(Header::from_bytes("Content-Type", "application/pdf").unwrap()),
                Err(e) => json_error(400, &e.to_string()),
            },
            Err(e) => json_error(400, &e.to_string()),
        };
    }

    if *method == Method::Post && url == "/api/export/tsx" {
        return match serde_json::from_str::<RenderReq>(body) {
            Ok(r) => match export_tsx_api(r) {
                Ok(tsx) => Response::from_string(tsx).with_header(
                    Header::from_bytes("Content-Type", "text/plain; charset=utf-8").unwrap(),
                ),
                Err(e) => json_error(400, &e.to_string()),
            },
            Err(e) => json_error(400, &e.to_string()),
        };
    }

    if *method == Method::Post && url == "/api/export/css-tokens" {
        return match serde_json::from_str::<RenderReq>(body) {
            Ok(r) => match export_css_tokens_api(r) {
                Ok(css) => Response::from_string(css).with_header(
                    Header::from_bytes("Content-Type", "text/css; charset=utf-8").unwrap(),
                ),
                Err(e) => json_error(400, &e.to_string()),
            },
            Err(e) => json_error(400, &e.to_string()),
        };
    }

    Response::from_string("Not found").with_status_code(404)
}

fn eval_req(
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
    let (layout, report) = if auto_fix {
        lint_and_fix(&mut doc, 4)?
    } else {
        let l = solve_document(&doc)?;
        let r = lint_layout(&l);
        (l, r)
    };
    Ok((doc, layout, report))
}

fn handle_render_api(r: RenderReq) -> Response<std::io::Cursor<Vec<u8>>> {
    let t0 = Instant::now();
    match eval_req(
        &r.source,
        r.theme.as_deref(),
        r.brand_accent.as_deref(),
        r.auto_fix,
    ) {
        Ok((_, layout, lint)) => {
            let opts = SvgOptions {
                debug_bounds: r.debug_bounds,
                lint_overlay: if r.lint_overlay {
                    lint.issues.clone()
                } else {
                    Vec::new()
                },
                interactive: r.interactive,
            };
            let mut total_svg_bytes = 0usize;
            let artboards: Vec<serde_json::Value> = layout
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
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            let dsl_bytes = r.source.len().max(1);
            let ratio = ((total_svg_bytes as f64 / dsl_bytes as f64) * 10.0).round() / 10.0;
            let body = serde_json::to_string(&json!({
                "ok": true,
                "elapsed_ms": (ms * 10.0).round() / 10.0,
                "dsl_bytes": r.source.len(),
                "svg_bytes": total_svg_bytes,
                "compression_ratio": ratio,
                "artboards": artboards,
                "lint": lint,
                "inspect": inspect,
            }))
            .unwrap_or_else(|_| "{}".into());
            Response::from_string(body)
                .with_header(Header::from_bytes("Content-Type", "application/json").unwrap())
        }
        Err(e) => json_error(200, &e.to_string()),
    }
}

fn handle_diff_api(r: DiffReq) -> Response<std::io::Cursor<Vec<u8>>> {
    let run = || -> Result<serde_json::Value> {
        let (_, la, _) = eval_req(&r.before_source, r.theme.as_deref(), None, r.auto_fix)?;
        let (_, lb, _) = eval_req(&r.after_source, r.theme.as_deref(), None, r.auto_fix)?;
        let ab_a = la
            .artboards
            .get(r.artboard_index)
            .or_else(|| la.artboards.first())
            .ok_or_else(|| KadroError::Export("Baseline has no artboards".into()))?;
        let ab_b = lb
            .artboards
            .get(r.artboard_index)
            .or_else(|| lb.artboards.first())
            .ok_or_else(|| KadroError::Export("Current scene has no artboards".into()))?;
        let png_a = render_artboard_png(ab_a, 1.0, &SvgOptions::default(), None)?;
        let png_b = render_artboard_png(ab_b, 1.0, &SvgOptions::default(), None)?;
        let (pixel, heatmap) = diff_png_bytes(&png_a, &png_b)?;
        let semantic = diff_layouts(ab_a, ab_b);
        let b64 = base64::engine::general_purpose::STANDARD.encode(heatmap);
        Ok(json!({
            "ok": true,
            "pixel": pixel,
            "semantic": semantic,
            "diff_png_data_url": format!("data:image/png;base64,{b64}"),
        }))
    };
    match run() {
        Ok(val) => Response::from_string(val.to_string())
            .with_header(Header::from_bytes("Content-Type", "application/json").unwrap()),
        Err(e) => json_error(200, &e.to_string()),
    }
}

fn export_png_api(r: RenderReq) -> Result<Vec<u8>> {
    let (_, layout, lint) = eval_req(
        &r.source,
        r.theme.as_deref(),
        r.brand_accent.as_deref(),
        r.auto_fix,
    )?;
    let ab = layout
        .artboards
        .get(r.artboard_index)
        .or_else(|| layout.artboards.first())
        .ok_or_else(|| KadroError::Export("No artboards".into()))?;
    let opts = SvgOptions {
        debug_bounds: r.debug_bounds,
        lint_overlay: if r.lint_overlay {
            lint.issues
        } else {
            Vec::new()
        },
        interactive: false,
    };
    render_artboard_png(ab, r.scale, &opts, None)
}

fn export_pdf_api(r: RenderReq) -> Result<Vec<u8>> {
    let (_, layout, _) = eval_req(
        &r.source,
        r.theme.as_deref(),
        r.brand_accent.as_deref(),
        r.auto_fix,
    )?;
    render_document_pdf(&layout, &SvgOptions::default(), None)
}

fn export_tsx_api(r: RenderReq) -> Result<String> {
    let (_, layout, _) = eval_req(
        &r.source,
        r.theme.as_deref(),
        r.brand_accent.as_deref(),
        r.auto_fix,
    )?;
    let ab = layout
        .artboards
        .get(r.artboard_index)
        .or_else(|| layout.artboards.first())
        .ok_or_else(|| KadroError::Export("No artboards".into()))?;
    Ok(export_react_tsx(ab, None))
}

fn export_css_tokens_api(r: RenderReq) -> Result<String> {
    let (doc, _, _) = eval_req(
        &r.source,
        r.theme.as_deref(),
        r.brand_accent.as_deref(),
        r.auto_fix,
    )?;
    Ok(export_css_tokens(&doc))
}

fn json_error(status: u16, msg: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    let body = json!({ "ok": false, "error": msg }).to_string();
    Response::from_string(body)
        .with_status_code(status)
        .with_header(Header::from_bytes("Content-Type", "application/json").unwrap())
}

const STUDIO_HTML: &str = include_str!("studio.html");

fn build_studio_html(initial_source: &str, watching: bool) -> String {
    let escaped_src = serde_json::to_string(initial_source).unwrap_or_else(|_| "\"\"".into());
    STUDIO_HTML
        .replace("__INITIAL_SOURCE__", &escaped_src)
        .replace("__WATCH_LABEL__", if watching { " · live" } else { "" })
        .replace("__WATCHING_JS__", if watching { "true" } else { "false" })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_body(resp: Response<std::io::Cursor<Vec<u8>>>) -> (u16, String) {
        let code = resp.status_code().0;
        let bytes = resp.into_reader().into_inner();
        (code, String::from_utf8_lossy(&bytes).to_string())
    }

    #[test]
    fn studio_renders_meta_html_diff_and_mermaid_endpoints() {
        let initial = TEMPLATES[0].source;
        let (code, html) = read_body(dispatch_request(&Method::Get, "/", "", initial, None));
        assert_eq!(code, 200);
        assert!(html.contains("<title>Kadro Studio</title>"));

        let (code, meta) = read_body(dispatch_request(
            &Method::Get,
            "/api/meta",
            "",
            initial,
            None,
        ));
        assert_eq!(code, 200);
        assert!(meta.contains("obsidian"));

        let req = serde_json::json!({ "source": initial, "theme": "obsidian" }).to_string();
        let (code, rendered) = read_body(dispatch_request(
            &Method::Post,
            "/api/render",
            &req,
            initial,
            None,
        ));
        assert_eq!(code, 200);
        let v: serde_json::Value = serde_json::from_str(&rendered).unwrap();
        assert_eq!(v["ok"], true);
        assert!(v["compression_ratio"].as_f64().unwrap() > 1.0);

        let diff_req = serde_json::json!({
            "before_source": initial,
            "after_source": initial,
        })
        .to_string();
        let (code, diff_res) = read_body(dispatch_request(
            &Method::Post,
            "/api/diff",
            &diff_req,
            initial,
            None,
        ));
        assert_eq!(code, 200);
        let dv: serde_json::Value = serde_json::from_str(&diff_res).unwrap();
        assert_eq!(dv["ok"], true);
        assert!((dv["pixel"]["ssim"].as_f64().unwrap() - 1.0).abs() < 1e-4);

        let mmd_req = serde_json::json!({
            "mermaid": "erDiagram\nUSER { uuid id PK }\nORDER { uuid id PK }\nUSER ||--o{ ORDER : places",
            "theme": "linear"
        })
        .to_string();
        let (code, mmd_res) = read_body(dispatch_request(
            &Method::Post,
            "/api/import/mermaid",
            &mmd_req,
            initial,
            None,
        ));
        assert_eq!(code, 200);
        let mv: serde_json::Value = serde_json::from_str(&mmd_res).unwrap();
        assert_eq!(mv["ok"], true);
        assert!(mv["kdr"].as_str().unwrap().contains("arrow=crow"));

        let (code, css) = read_body(dispatch_request(
            &Method::Post,
            "/api/export/css-tokens",
            &req,
            initial,
            None,
        ));
        assert_eq!(code, 200);
        assert!(css.contains("--kadro-accent:"));
        assert!(css.contains("@theme"));

        let dot_req = serde_json::json!({
            "dot": "digraph G { a -> b [label=\"RPC\"]; }",
            "theme": "obsidian"
        })
        .to_string();
        let (code, dot_res) = read_body(dispatch_request(
            &Method::Post,
            "/api/import/dot",
            &dot_req,
            initial,
            None,
        ));
        assert_eq!(code, 200);
        let dv2: serde_json::Value = serde_json::from_str(&dot_res).unwrap();
        assert_eq!(dv2["ok"], true);
        assert!(dv2["kdr"].as_str().unwrap().contains("connect #a -> #b"));

        let fmt_req =
            serde_json::json!({ "source": "artboard \"A\" 400x200{\ntext \"Hi\"\n}" }).to_string();
        let (code, fmt_res) = read_body(dispatch_request(
            &Method::Post,
            "/api/format",
            &fmt_req,
            initial,
            None,
        ));
        assert_eq!(code, 200);
        let fv: serde_json::Value = serde_json::from_str(&fmt_res).unwrap();
        assert_eq!(fv["ok"], true);
        assert!(fv["kdr"].as_str().unwrap().contains("  text \"Hi\""));
    }
}
