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
    "obsidian".to_string()
}

/// Start Kadro's embedded local Live Studio 2.0 HTTP server.
pub fn run_studio(file: Option<PathBuf>, port: u16) -> Result<()> {
    let addr = format!("127.0.0.1:{port}");
    let server = Server::http(&addr)
        .map_err(|e| KadroError::Other(format!("Failed to bind studio at {addr}: {e}")))?;

    let initial_source = match &file {
        Some(p) if p.exists() => std::fs::read_to_string(p)?,
        _ => TEMPLATES[0].source.to_string(),
    };

    eprintln!("Kadro Live Studio 2.0 running at http://{addr}");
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

/// Pure request dispatcher for Live Studio 2.0 (also exercised directly by integration tests).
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

fn build_studio_html(initial_source: &str, watching: bool) -> String {
    let escaped_src = serde_json::to_string(initial_source).unwrap_or_else(|_| "\"\"".into());
    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>Kadro Live Studio 2.0</title>
<style>
  :root {{ --bg:#080a10; --panel:#101420; --panel2:#161c2e; --border:#232d45; --border-hi:#3a4a70; --text:#e2e8f0; --muted:#94a3b8; --dim:#64748b; --accent:#6366f1; --accent-hi:#818cf8; --ok:#10b981; --warn:#f59e0b; --err:#f43f5e; }}
  * {{ box-sizing:border-box; margin:0; padding:0; }}
  body {{ background:var(--bg); color:var(--text); font-family:system-ui,-apple-system,sans-serif; height:100vh; display:flex; flex-direction:column; overflow:hidden; }}
  header {{ min-height:50px; background:var(--panel); border-bottom:1px solid var(--border); padding:6px 14px; display:flex; align-items:center; justify-content:space-between; gap:10px; flex-shrink:0; flex-wrap:wrap; }}
  .brand {{ display:flex; align-items:center; gap:8px; font-weight:700; font-size:14.5px; white-space:nowrap; }}
  .logo {{ width:24px; height:24px; border-radius:6px; background:linear-gradient(135deg,#6366f1,#38bdf8); display:grid; place-items:center; font-size:13px; color:#fff; }}
  .pill {{ background:rgba(99,102,241,0.16); color:#a5b4fc; border:1px solid rgba(99,102,241,0.35); border-radius:999px; padding:2px 8px; font-size:11px; font-weight:600; font-family:monospace; white-space:nowrap; }}
  .controls {{ display:flex; align-items:center; gap:6px; flex-wrap:wrap; }}
  select, button {{ background:var(--panel2); color:var(--text); border:1px solid var(--border); border-radius:7px; padding:5px 9px; font-size:12px; cursor:pointer; white-space:nowrap; }}
  button.sm {{ padding:3px 8px; font-size:11.5px; border-radius:6px; }}
  button:hover, select:hover {{ border-color:var(--border-hi); }}
  button.on {{ background:rgba(99,102,241,0.24); border-color:var(--accent); color:#c7d2fe; }}
  button.primary {{ background:var(--accent); border-color:var(--accent-hi); color:#fff; font-weight:600; }}
  .dropdown {{ position:relative; }}
  .dropdown-menu {{ position:absolute; right:0; top:calc(100% + 6px); min-width:210px; background:var(--panel); border:1px solid var(--border-hi); border-radius:10px; padding:6px; box-shadow:0 18px 48px rgba(0,0,0,0.65); display:none; flex-direction:column; gap:3px; z-index:40; }}
  .dropdown-menu.open {{ display:flex; }}
  .dropdown-menu button {{ width:100%; display:flex; justify-content:space-between; background:transparent; border-color:transparent; padding:7px 10px; }}
  .dropdown-menu button:hover {{ background:var(--panel2); border-color:var(--border); }}
  .workspace {{ flex:1; display:grid; grid-template-columns:minmax(320px,380px) 1fr 276px; min-height:0; }}
  .editor-pane {{ display:flex; flex-direction:column; border-right:1px solid var(--border); background:#0b0e18; min-height:0; }}
  .pane-hdr {{ height:36px; padding:0 10px; border-bottom:1px solid var(--border); display:flex; align-items:center; justify-content:space-between; gap:8px; font-size:11px; color:var(--muted); font-weight:600; text-transform:uppercase; letter-spacing:0.04em; }}
  textarea {{ flex:1; width:100%; background:#0b0e18; color:#e2e8f0; border:0; outline:0; padding:12px; font-family:'JetBrains Mono',Consolas,monospace; font-size:12.2px; line-height:1.56; resize:none; tab-size:2; }}
  .canvas-pane {{ display:flex; flex-direction:column; min-height:0; position:relative; }}
  .canvas-bar {{ min-height:36px; background:var(--panel); border-bottom:1px solid var(--border); padding:4px 10px; display:flex; align-items:center; justify-content:space-between; gap:8px; flex-wrap:wrap; }}
  .bar-group {{ display:flex; align-items:center; gap:5px; flex-wrap:wrap; }}
  #tabs button {{ max-width:152px; overflow:hidden; text-overflow:ellipsis; display:inline-block; }}
  .theme-dots {{ display:inline-flex; align-items:center; gap:3px; padding:2px 5px; border-radius:999px; background:var(--panel2); border:1px solid var(--border); }}
  .tdot {{ width:11px; height:11px; border-radius:50%; border:1.5px solid rgba(255,255,255,0.28); padding:0; cursor:pointer; }}
  .tdot.active {{ border-color:#fff; box-shadow:0 0 0 2px rgba(129,140,248,0.55); }}
  .brand-pick {{ width:18px; height:18px; padding:0; border:1px solid var(--border-hi); border-radius:50%; background:transparent; cursor:pointer; }}
  .stage-wrap {{ flex:1; overflow:hidden; display:grid; place-items:center; padding:16px; background-image:radial-gradient(#232d45 1px, transparent 1px); background-size:20px 20px; cursor:grab; }}
  .stage-wrap.panning {{ cursor:grabbing; }}
  #stage {{ transform-origin:center center; transition:transform 60ms ease; box-shadow:0 24px 70px rgba(0,0,0,0.6); border-radius:6px; overflow:hidden; }}
  .right-pane {{ border-left:1px solid var(--border); background:var(--panel); display:flex; flex-direction:column; min-height:0; overflow:auto; }}
  .section {{ padding:11px 12px; border-bottom:1px solid var(--border); }}
  .issue {{ padding:8px; border-radius:7px; margin-top:7px; font-size:11.5px; line-height:1.4; border:1px solid var(--border); background:var(--panel2); }}
  .issue.error {{ border-color:rgba(244,63,94,0.5); }}
  .issue.warning {{ border-color:rgba(245,158,11,0.5); }}
  .status-ok {{ color:var(--ok); font-weight:600; font-size:12px; }}
  .status-err {{ color:var(--err); font-weight:600; font-size:12px; }}
  .kv {{ display:flex; justify-content:space-between; font-size:11.8px; margin-top:5px; color:var(--muted); }}
  .kv strong {{ color:var(--text); font-family:monospace; }}
  dialog {{ margin:auto; background:var(--panel); color:var(--text); border:1px solid var(--border-hi); border-radius:12px; padding:16px; width:580px; max-width:92vw; }}
  dialog::backdrop {{ background:rgba(0,0,0,0.68); }}
  .toast {{ position:fixed; bottom:16px; right:16px; background:#1e293b; color:#f8fafc; border:1px solid var(--accent); padding:8px 13px; border-radius:9px; font-size:12px; opacity:0; transition:opacity 150ms; pointer-events:none; z-index:99; }}
  .toast.show {{ opacity:1; }}
</style>
</head>
<body>
<header>
  <div class="brand">
    <div class="logo">K</div>
    <span>Kadro Studio</span>
    <span class="pill" id="latency">— ms</span>
    <span class="pill" id="lintBadge">Ready</span>
  </div>
  <div class="controls">
    <select id="tplSel" onchange="loadTemplate(this.value)"><option value="">Templates…</option></select>
    <select id="themeSel" onchange="onThemeSelect()"><option value="auto">Theme: Source</option></select>
    <button onclick="openImport()">Import</button>
    <button id="btnPin" onclick="pinBaseline()">Pin Baseline</button>
    <button id="btnDiff" onclick="toggleDiff()">SSIM Diff</button>
    <div class="dropdown">
      <button class="primary" onclick="toggleExportMenu(event)">Export ▾</button>
      <div class="dropdown-menu" id="exportMenu">
        <button onclick="downloadSvg(); closeMenus()"><span>Download Vector SVG</span><span>.svg</span></button>
        <button onclick="downloadBin('/api/export/png','kadro.png'); closeMenus()"><span>Download Retina PNG</span><span>2×</span></button>
        <button onclick="downloadBin('/api/export/pdf','kadro.pdf'); closeMenus()"><span>Download Vector PDF</span><span>.pdf</span></button>
        <button onclick="copyEndpoint('/api/export/tsx','React TSX'); closeMenus()"><span>Copy React TSX</span><span>.tsx</span></button>
        <button onclick="copyEndpoint('/api/export/css-tokens','CSS/Tailwind v4 tokens'); closeMenus()"><span>Copy CSS / Tailwind v4</span><span>.css</span></button>
      </div>
    </div>
  </div>
</header>
<div class="workspace">
  <div class="editor-pane">
    <div class="pane-hdr">
      <span>Kadro DSL · <span id="watchTag" style="color:#6ee7b7;">{watch_label}</span></span>
      <div style="display:flex;gap:6px;align-items:center;">
        <span id="ratioPill" style="font-family:monospace;font-size:10.5px;color:#6ee7b7;text-transform:none;">—</span>
        <button class="sm" onclick="formatSource()">Format</button>
      </div>
    </div>
    <textarea id="editor" spellcheck="false"></textarea>
  </div>
  <div class="canvas-pane">
    <div class="canvas-bar">
      <div class="bar-group">
        <div id="tabs" style="display:flex;gap:5px;"></div>
        <div class="theme-dots" id="themeDots"></div>
        <input type="color" id="brandPick" class="brand-pick" value="#6366f1" title="Live Brand Accent Override" oninput="onBrandPick(this.value)" />
        <button class="sm" id="btnBrandReset" style="display:none;" onclick="resetBrandAccent()" title="Reset Brand Accent">↺</button>
      </div>
      <div class="bar-group">
        <button class="sm" id="btnFix" onclick="toggle('auto_fix','btnFix')">Auto-Fix</button>
        <button class="sm" id="btnInter" onclick="toggle('interactive','btnInter')">A11y</button>
        <button class="sm" id="btnBounds" onclick="toggle('debug_bounds','btnBounds')">Bounds</button>
        <button class="sm" id="btnLint" onclick="toggle('lint_overlay','btnLint')">Lint</button>
        <button class="sm" onclick="setZoom(zoom-0.1)">−</button>
        <span id="zoomLbl" style="font-size:11px;color:#94a3b8;min-width:34px;text-align:center;font-family:monospace;">65%</span>
        <button class="sm" onclick="setZoom(zoom+0.1)">+</button>
        <button class="sm" onclick="fitZoom()">Fit</button>
      </div>
    </div>
    <div class="stage-wrap" id="stageWrap"><div id="stage"></div></div>
  </div>
  <div class="right-pane">
    <div class="pane-hdr"><span>Visual Lint, Diff & Inspector</span></div>
    <div class="section" id="lintPanel"><span class="status-ok">Waiting for first render…</span></div>
    <div class="section" id="diffPanel" style="display:none;"></div>
    <div class="section" id="nodePanel"><div style="font-size:12px;color:#94a3b8;">Click any element on canvas to inspect geometry, WCAG ratio, and jump to its DSL line.</div></div>
  </div>
</div>

<dialog id="importDialog">
  <div style="font-weight:700;margin-bottom:8px;">Import Diagram into Kadro DSL</div>
  <div style="display:flex;gap:6px;margin-bottom:8px;">
    <button class="sm on" id="tabMermaid" onclick="setImportTab('mermaid')">Mermaid</button>
    <button class="sm" id="tabDot" onclick="setImportTab('dot')">Graphviz DOT</button>
  </div>
  <textarea id="importInput" style="height:220px;border:1px solid var(--border);border-radius:8px;" placeholder="flowchart LR&#10;  A[Client] -->|HTTPS| B(API Gateway)&#10;  B --> C[(Postgres)]"></textarea>
  <div style="display:flex;justify-content:flex-end;gap:8px;margin-top:10px;">
    <button onclick="document.getElementById('importDialog').close()">Cancel</button>
    <button class="primary" onclick="runImport()">Convert to .kdr</button>
  </div>
</dialog>
<div class="toast" id="toast"></div>

<script>
const state = {{ auto_fix:true, debug_bounds:false, lint_overlay:false, interactive:false, brand_accent:null, artboard_index:0, diff_mode:false, importTab:'mermaid' }};
let templates = [], allThemes = [], lastRender = null, baselineSource = null, zoom = 0.65, panX = 0, panY = 0, timer = null, lastMtime = 0;
const ed = document.getElementById('editor');
const stage = document.getElementById('stage');
const wrap = document.getElementById('stageWrap');
ed.value = {escaped_src};
document.getElementById('btnFix').classList.add('on');

function toast(msg) {{ const el = document.getElementById('toast'); el.textContent = msg; el.classList.add('show'); clearTimeout(el._t); el._t = setTimeout(() => el.classList.remove('show'), 2200); }}
function toggleExportMenu(e) {{ e.stopPropagation(); document.getElementById('exportMenu').classList.toggle('open'); }}
function closeMenus() {{ document.getElementById('exportMenu').classList.remove('open'); }}
window.addEventListener('click', closeMenus);

function applyTransform() {{
  stage.style.transform = `translate(${{panX}}px, ${{panY}}px) scale(${{zoom}})`;
  document.getElementById('zoomLbl').textContent = Math.round(zoom*100)+'%';
}}
function toggle(key, btnId) {{
  state[key] = !state[key];
  document.getElementById(btnId).classList.toggle('on', state[key]);
  renderNow();
}}
function setZoom(z) {{ zoom = Math.max(0.2, Math.min(3.0, z)); applyTransform(); }}
function fitZoom() {{
  panX = 0; panY = 0;
  if (!lastRender || !lastRender.artboards[state.artboard_index]) return;
  const ab = lastRender.artboards[state.artboard_index];
  const z = Math.min((wrap.clientWidth - 32) / ab.width, (wrap.clientHeight - 32) / ab.height, 1.1);
  setZoom(z);
}}
wrap.addEventListener('wheel', e => {{
  if (e.ctrlKey || e.metaKey) {{ e.preventDefault(); setZoom(zoom + (e.deltaY < 0 ? 0.08 : -0.08)); }}
}}, {{ passive: false }});
let dragging = false, startX = 0, startY = 0;
wrap.addEventListener('mousedown', e => {{
  if (e.target.closest('[data-id]') && !e.shiftKey) return;
  dragging = true; startX = e.clientX - panX; startY = e.clientY - panY;
  wrap.classList.add('panning');
}});
window.addEventListener('mousemove', e => {{ if (!dragging) return; panX = e.clientX - startX; panY = e.clientY - startY; applyTransform(); }});
window.addEventListener('mouseup', () => {{ dragging = false; wrap.classList.remove('panning'); }});

function scheduleRender() {{ clearTimeout(timer); timer = setTimeout(renderNow, 140); }}
ed.addEventListener('input', scheduleRender);

function onThemeSelect() {{ syncThemeDots(); renderNow(); }}
function quickTheme(name) {{ const sel = document.getElementById('themeSel'); sel.value = sel.value === name ? 'auto' : name; syncThemeDots(); renderNow(); }}
function syncThemeDots() {{ const cur = document.getElementById('themeSel').value; document.querySelectorAll('.tdot').forEach(b => b.classList.toggle('active', b.dataset.theme === cur)); }}
function renderThemeDots() {{
  const featured = ['obsidian','linear','paper','blueprint','nord','catppuccin','terminal','sketch'];
  document.getElementById('themeDots').innerHTML = featured.map(n => {{
    const th = allThemes.find(t => t.name === n);
    return th ? `<button class="tdot" data-theme="${{th.name}}" title="${{th.name}}" style="background:${{th.accent}};" onclick="quickTheme('${{th.name}}')"></button>` : '';
  }}).join('');
  syncThemeDots();
}}
function onBrandPick(hex) {{ state.brand_accent = hex; document.getElementById('btnBrandReset').style.display = 'inline-flex'; renderNow(); }}
function resetBrandAccent() {{ state.brand_accent = null; document.getElementById('btnBrandReset').style.display = 'none'; renderNow(); toast('Reset brand accent'); }}

async function formatSource() {{
  const res = await fetch('/api/format', {{ method:'POST', body: JSON.stringify({{ source: ed.value }}) }});
  const d = await res.json();
  if (!d.ok) {{ toast('Format error: ' + d.error); return; }}
  ed.value = d.kdr;
  renderNow();
  toast('Formatted .kdr DSL');
}}

function pinBaseline() {{
  baselineSource = ed.value;
  document.getElementById('btnPin').classList.add('on');
  document.getElementById('btnPin').textContent = 'Baseline Pinned ✓';
  if (state.diff_mode) runDiff();
  toast('Pinned baseline for SSIM visual diff');
}}
function toggleDiff() {{
  if (!baselineSource) baselineSource = ed.value;
  state.diff_mode = !state.diff_mode;
  document.getElementById('btnDiff').classList.toggle('on', state.diff_mode);
  document.getElementById('diffPanel').style.display = state.diff_mode ? 'block' : 'none';
  if (state.diff_mode) runDiff(); else showArtboard(state.artboard_index);
}}
async function runDiff() {{
  const res = await fetch('/api/diff', {{ method:'POST', body: JSON.stringify({{
    before_source: baselineSource, after_source: ed.value,
    theme: document.getElementById('themeSel').value, auto_fix: state.auto_fix, artboard_index: state.artboard_index
  }}) }});
  const d = await res.json();
  if (!d.ok) {{ document.getElementById('diffPanel').innerHTML = `<div class="issue error">${{d.error}}</div>`; return; }}
  const px = d.pixel;
  stage.innerHTML = `<img src="${{d.diff_png_data_url}}" style="display:block;max-width:none;" />`;
  let html = `<div style="font-weight:700;font-size:12.5px;margin-bottom:4px;">SSIM Visual Diff vs Baseline</div>
    <div class="kv"><span>SSIM</span><strong>${{px.ssim.toFixed(5)}}</strong></div>
    <div class="kv"><span>Changed Pixels</span><strong>${{px.changed_percent.toFixed(2)}}%</strong></div>
    <div class="kv"><span>Layout Shifts</span><strong>${{d.semantic.changes.length}}</strong></div>`;
  for (const c of d.semantic.changes.slice(0, 8)) {{
    html += `<div class="issue"><strong>[${{c.change}}]</strong> <code>#${{c.node_id}}</code><br>${{c.detail}}</div>`;
  }}
  document.getElementById('diffPanel').innerHTML = html;
}}

async function renderNow() {{
  const payload = {{
    source: ed.value,
    theme: document.getElementById('themeSel').value,
    brand_accent: state.brand_accent,
    auto_fix: state.auto_fix,
    debug_bounds: state.debug_bounds,
    lint_overlay: state.lint_overlay,
    interactive: state.interactive,
    artboard_index: state.artboard_index,
  }};
  const res = await fetch('/api/render', {{ method:'POST', body: JSON.stringify(payload) }});
  const data = await res.json();
  if (!data.ok) {{
    document.getElementById('lintBadge').textContent = 'Parse Error';
    document.getElementById('lintPanel').innerHTML = `<div class="issue error"><strong>Error</strong><br>${{data.error}}</div>`;
    return;
  }}
  lastRender = data;
  document.getElementById('latency').textContent = data.elapsed_ms + ' ms';
  document.getElementById('ratioPill').textContent = `${{(data.dsl_bytes/1024).toFixed(1)}}KB → ${{(data.svg_bytes/1024).toFixed(1)}}KB (${{data.compression_ratio}}×)`;
  const l = data.lint;
  const badge = document.getElementById('lintBadge');
  badge.textContent = l.errors === 0 ? `✓ 0 err` : `✗ ${{l.errors}} err`;
  badge.style.color = l.errors === 0 ? '#6ee7b7' : '#fda4af';

  if (state.artboard_index >= data.artboards.length) state.artboard_index = 0;
  if (state.diff_mode) runDiff(); else showArtboard(state.artboard_index);
  renderLintPanel(l);
}}

function showArtboard(i) {{
  state.artboard_index = i;
  if (!lastRender || !lastRender.artboards[i]) return;
  const ab = lastRender.artboards[i];
  stage.innerHTML = ab.svg;
  document.getElementById('tabs').innerHTML = lastRender.artboards.map((a, idx) =>
    `<button class="sm ${{idx===i?'on':''}}" onclick="showArtboard(${{idx}})">${{a.name}} (${{a.width}}×${{a.height}})</button>`
  ).join('');
  document.querySelectorAll('#stage [data-id]').forEach(el => {{
    el.style.cursor = 'pointer';
    el.addEventListener('click', e => {{ e.stopPropagation(); inspectNode(el.getAttribute('data-id')); }});
  }});
}}

function jumpToLine(lineNo) {{
  if (!lineNo || lineNo < 1) return;
  const lines = ed.value.split('\n');
  let pos = 0;
  for (let i = 0; i < Math.min(lineNo - 1, lines.length); i++) pos += lines[i].length + 1;
  const end = pos + (lines[lineNo - 1] ? lines[lineNo - 1].length : 0);
  ed.focus();
  ed.setSelectionRange(pos, end);
  ed.scrollTop = Math.max(0, (lineNo - 8) * 19.0);
}}

function inspectNode(id) {{
  if (!lastRender) return;
  const ab = lastRender.inspect.artboards[state.artboard_index];
  const node = ab && ab.nodes.find(n => n.id === id);
  if (!node) return;
  if (node.line) jumpToLine(node.line);
  document.getElementById('nodePanel').innerHTML = `
    <div style="font-weight:700;font-size:13px;margin-bottom:6px;">#${{node.id}} <span style="color:#818cf8;">(${{node.kind}})</span></div>
    ${{node.line ? `<div class="kv"><span>Source Line</span><strong>Line ${{node.line}}</strong></div>` : ''}}
    <div class="kv"><span>Position</span><strong>${{node.rect.x.toFixed(1)}}, ${{node.rect.y.toFixed(1)}}</strong></div>
    <div class="kv"><span>Size</span><strong>${{node.rect.w.toFixed(1)}} × ${{node.rect.h.toFixed(1)}}</strong></div>
    <div class="kv"><span>Effective BG</span><strong>${{node.effective_bg}}</strong></div>
    ${{node.contrast_ratio ? `<div class="kv"><span>WCAG Ratio</span><strong>${{node.contrast_ratio}}:1</strong></div>` : ''}}
  `;
}}

function renderLintPanel(l) {{
  let html = l.errors === 0
    ? `<div class="status-ok">✓ Passed all visual checks (${{l.warnings}} warn, ${{l.infos}} info)</div>`
    : `<div class="status-err">✗ ${{l.errors}} error(s), ${{l.warnings}} warning(s)</div>`;
  if (l.fixes_applied && l.fixes_applied.length) {{
    html += `<div style="margin-top:6px;font-size:11.5px;color:#6ee7b7;">Auto-fixed ${{l.fixes_applied.length}} issue(s)</div>`;
  }}
  for (const iss of l.issues) {{
    html += `<div class="issue ${{iss.severity}}"><strong>${{iss.rule}}</strong> <code>#${{iss.node_id}}</code><br>${{iss.message}}<div style="color:#94a3b8;margin-top:3px;">→ ${{iss.suggestion}}</div></div>`;
  }}
  document.getElementById('lintPanel').innerHTML = html;
}}

function setImportTab(tab) {{
  state.importTab = tab;
  document.getElementById('tabMermaid').classList.toggle('on', tab === 'mermaid');
  document.getElementById('tabDot').classList.toggle('on', tab === 'dot');
}}
function openImport() {{ document.getElementById('importDialog').showModal(); }}
async function runImport() {{
  const raw = document.getElementById('importInput').value;
  const th = document.getElementById('themeSel').value;
  const theme = th === 'auto' ? 'obsidian' : th;
  const url = state.importTab === 'dot' ? '/api/import/dot' : '/api/import/mermaid';
  const body = state.importTab === 'dot' ? {{ dot: raw, theme }} : {{ mermaid: raw, theme }};
  const res = await fetch(url, {{ method:'POST', body: JSON.stringify(body) }});
  const d = await res.json();
  if (!d.ok) {{ toast('Import error: ' + d.error); return; }}
  ed.value = d.kdr;
  document.getElementById('importDialog').close();
  renderNow().then(fitZoom);
  toast('Imported into Kadro DSL');
}}

function loadTemplate(id) {{
  const t = templates.find(x => x.id === id);
  if (t) {{ ed.value = t.source; renderNow().then(fitZoom); }}
}}
function downloadSvg() {{
  if (!lastRender) return;
  const ab = lastRender.artboards[state.artboard_index];
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([ab.svg], {{ type:'image/svg+xml' }}));
  a.download = ab.id + '.svg'; a.click();
}}
async function downloadBin(url, fname) {{
  const res = await fetch(url, {{ method:'POST', body: JSON.stringify({{
    source: ed.value, theme: document.getElementById('themeSel').value, brand_accent: state.brand_accent,
    auto_fix: state.auto_fix, artboard_index: state.artboard_index, scale: 2
  }}) }});
  const blob = await res.blob();
  const a = document.createElement('a'); a.href = URL.createObjectURL(blob); a.download = fname; a.click();
}}
async function copyEndpoint(url, label) {{
  const res = await fetch(url, {{ method:'POST', body: JSON.stringify({{
    source: ed.value, theme: document.getElementById('themeSel').value, brand_accent: state.brand_accent,
    auto_fix: state.auto_fix, artboard_index: state.artboard_index
  }}) }});
  const txt = await res.text();
  await navigator.clipboard.writeText(txt);
  toast(`Copied ${{label}} to clipboard!`);
}}

async function init() {{
  const meta = await (await fetch('/api/meta')).json();
  templates = meta.templates || [];
  allThemes = meta.themes || [];
  const tplSel = document.getElementById('tplSel');
  for (const t of templates) {{
    const o = document.createElement('option'); o.value = t.id; o.textContent = `${{t.id}} (${{t.size}})`; tplSel.appendChild(o);
  }}
  const thSel = document.getElementById('themeSel');
  for (const th of allThemes) {{
    const o = document.createElement('option'); o.value = th.name; o.textContent = `Theme: ${{th.name}}`; thSel.appendChild(o);
  }}
  renderThemeDots();
  await renderNow();
  fitZoom();
  if ({watching_js}) {{
    setInterval(async () => {{
      try {{
        const f = await (await fetch('/api/file')).json();
        if (f.watching && f.mtime && f.mtime !== lastMtime && f.source) {{
          if (lastMtime !== 0 && f.source !== ed.value) {{ ed.value = f.source; renderNow(); }}
          lastMtime = f.mtime;
        }}
      }} catch {{}}
    }}, 700);
  }}
}}
init();
</script>
</body>
</html>"##,
        watch_label = if watching {
            "Hot-Reload Active"
        } else {
            "Scratchpad"
        },
        watching_js = if watching { "true" } else { "false" }
    )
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
        assert!(html.contains("Kadro Live Studio 2.0"));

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
