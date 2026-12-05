use kadro_core::*;
use kadro_dsl::parse_auto;
use kadro_export::{build_inspect_report, export_react_tsx};
use kadro_layout::solve_document;
use kadro_lint::{lint_and_fix, lint_layout};
use kadro_render::{SvgOptions, render_artboard_png, render_artboard_svg, render_document_pdf};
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
    auto_fix: bool,
    #[serde(default)]
    debug_bounds: bool,
    #[serde(default)]
    lint_overlay: bool,
    #[serde(default)]
    artboard_index: usize,
    #[serde(default = "default_scale")]
    scale: f32,
}

fn default_scale() -> f32 {
    2.0
}

/// Start Kadro's embedded local live preview studio HTTP server.
pub fn run_studio(file: Option<PathBuf>, port: u16) -> Result<()> {
    let addr = format!("127.0.0.1:{port}");
    let server = Server::http(&addr)
        .map_err(|e| KadroError::Other(format!("Failed to bind studio at {addr}: {e}")))?;

    let initial_source = match &file {
        Some(p) if p.exists() => std::fs::read_to_string(p)?,
        _ => TEMPLATES[0].source.to_string(),
    };

    eprintln!("Kadro Live Studio running at http://{addr}");
    if let Some(ref p) = file {
        eprintln!("Watching file: {}", p.display());
    }
    eprintln!("Press Ctrl+C to stop.");

    for mut req in server.incoming_requests() {
        let url = req.url().to_string();
        let method = req.method().clone();

        if method == Method::Get && (url == "/" || url.starts_with("/?")) {
            let html = build_studio_html(&initial_source, file.is_some());
            let resp = Response::from_string(html).with_header(
                Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap(),
            );
            let _ = req.respond(resp);
            continue;
        }

        if method == Method::Get && url == "/api/meta" {
            let themes: Vec<serde_json::Value> = Theme::all()
                .into_iter()
                .map(|t| json!({"name": t.name, "dark": t.dark, "accent": t.accent.to_hex()}))
                .collect();
            let templates: Vec<serde_json::Value> = TEMPLATES
                .iter()
                .map(|t| json!({"id": t.id, "category": t.category, "size": t.size, "source": t.source}))
                .collect();
            let body = serde_json::to_string(&json!({
                "themes": themes,
                "templates": templates,
                "watching": file.as_ref().map(|p| p.display().to_string()),
            }))
            .unwrap_or_else(|_| "{}".into());
            let resp = Response::from_string(body)
                .with_header(Header::from_bytes("Content-Type", "application/json").unwrap());
            let _ = req.respond(resp);
            continue;
        }

        if method == Method::Get && url == "/api/file" {
            let payload = if let Some(ref p) = file {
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
            let resp = Response::from_string(payload.to_string())
                .with_header(Header::from_bytes("Content-Type", "application/json").unwrap());
            let _ = req.respond(resp);
            continue;
        }

        if method == Method::Post && url == "/api/render" {
            let mut body = String::new();
            let _ = req.as_reader().read_to_string(&mut body);
            let resp = match serde_json::from_str::<RenderReq>(&body) {
                Ok(r) => handle_render_api(r),
                Err(e) => json_error(400, &format!("Invalid request: {e}")),
            };
            let _ = req.respond(resp);
            continue;
        }

        if method == Method::Post && url == "/api/export/png" {
            let mut body = String::new();
            let _ = req.as_reader().read_to_string(&mut body);
            let resp = match serde_json::from_str::<RenderReq>(&body) {
                Ok(r) => match export_png_api(r) {
                    Ok(bytes) => Response::from_data(bytes)
                        .with_header(Header::from_bytes("Content-Type", "image/png").unwrap()),
                    Err(e) => json_error(400, &e.to_string()),
                },
                Err(e) => json_error(400, &e.to_string()),
            };
            let _ = req.respond(resp);
            continue;
        }

        if method == Method::Post && url == "/api/export/pdf" {
            let mut body = String::new();
            let _ = req.as_reader().read_to_string(&mut body);
            let resp = match serde_json::from_str::<RenderReq>(&body) {
                Ok(r) => match export_pdf_api(r) {
                    Ok(bytes) => Response::from_data(bytes).with_header(
                        Header::from_bytes("Content-Type", "application/pdf").unwrap(),
                    ),
                    Err(e) => json_error(400, &e.to_string()),
                },
                Err(e) => json_error(400, &e.to_string()),
            };
            let _ = req.respond(resp);
            continue;
        }

        if method == Method::Post && url == "/api/export/tsx" {
            let mut body = String::new();
            let _ = req.as_reader().read_to_string(&mut body);
            let resp = match serde_json::from_str::<RenderReq>(&body) {
                Ok(r) => match export_tsx_api(r) {
                    Ok(tsx) => Response::from_string(tsx).with_header(
                        Header::from_bytes("Content-Type", "text/plain; charset=utf-8").unwrap(),
                    ),
                    Err(e) => json_error(400, &e.to_string()),
                },
                Err(e) => json_error(400, &e.to_string()),
            };
            let _ = req.respond(resp);
            continue;
        }

        let _ = req.respond(Response::from_string("Not found").with_status_code(404));
    }

    Ok(())
}

fn eval_req(r: &RenderReq) -> Result<(kadro_layout::LayoutDocument, kadro_lint::LintReport)> {
    let mut doc = parse_auto(&r.source, None)?;
    if let Some(ref th) = r.theme
        && !th.is_empty()
        && th != "auto"
    {
        doc.theme = th.clone();
    }
    if r.auto_fix {
        lint_and_fix(&mut doc, 4)
    } else {
        let layout = solve_document(&doc)?;
        let report = lint_layout(&layout);
        Ok((layout, report))
    }
}

fn handle_render_api(r: RenderReq) -> Response<std::io::Cursor<Vec<u8>>> {
    let t0 = Instant::now();
    match eval_req(&r) {
        Ok((layout, lint)) => {
            let opts = SvgOptions {
                debug_bounds: r.debug_bounds,
                lint_overlay: if r.lint_overlay {
                    lint.issues.clone()
                } else {
                    Vec::new()
                },
            };
            let artboards: Vec<serde_json::Value> = layout
                .artboards
                .iter()
                .map(|ab| {
                    json!({
                        "id": ab.id,
                        "name": ab.name,
                        "width": ab.width,
                        "height": ab.height,
                        "svg": render_artboard_svg(ab, &opts),
                    })
                })
                .collect();
            let inspect = build_inspect_report(&layout);
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            let body = serde_json::to_string(&json!({
                "ok": true,
                "elapsed_ms": (ms * 10.0).round() / 10.0,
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

fn export_png_api(r: RenderReq) -> Result<Vec<u8>> {
    let (layout, lint) = eval_req(&r)?;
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
    };
    render_artboard_png(ab, r.scale, &opts, None)
}

fn export_pdf_api(r: RenderReq) -> Result<Vec<u8>> {
    let (layout, _) = eval_req(&r)?;
    render_document_pdf(&layout, &SvgOptions::default(), None)
}

fn export_tsx_api(r: RenderReq) -> Result<String> {
    let (layout, _) = eval_req(&r)?;
    let ab = layout
        .artboards
        .get(r.artboard_index)
        .or_else(|| layout.artboards.first())
        .ok_or_else(|| KadroError::Export("No artboards".into()))?;
    Ok(export_react_tsx(ab, None))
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
<title>Kadro Live Studio</title>
<style>
  :root {{ --bg:#090b12; --panel:#111522; --panel2:#171d2f; --border:#242e47; --text:#e2e8f0; --muted:#94a3b8; --accent:#6366f1; --ok:#10b981; --warn:#f59e0b; --err:#f43f5e; }}
  * {{ box-sizing:border-box; margin:0; padding:0; }}
  body {{ background:var(--bg); color:var(--text); font-family:system-ui,-apple-system,sans-serif; height:100vh; display:flex; flex-direction:column; overflow:hidden; }}
  header {{ height:50px; background:var(--panel); border-bottom:1px solid var(--border); padding:0 14px; display:flex; align-items:center; justify-content:space-between; gap:10px; }}
  .brand {{ display:flex; align-items:center; gap:10px; font-weight:700; font-size:15px; }}
  .pill {{ background:rgba(99,102,241,0.18); color:#a5b4fc; border:1px solid rgba(99,102,241,0.35); border-radius:999px; padding:2px 9px; font-size:11px; font-weight:600; }}
  .controls {{ display:flex; align-items:center; gap:7px; flex-wrap:wrap; }}
  select, button {{ background:var(--panel2); color:var(--text); border:1px solid var(--border); border-radius:7px; padding:5px 10px; font-size:12px; cursor:pointer; }}
  button:hover, select:hover {{ border-color:#475569; }}
  button.on {{ background:rgba(99,102,241,0.25); border-color:var(--accent); color:#c7d2fe; }}
  button.primary {{ background:var(--accent); border-color:#818cf8; color:#fff; font-weight:600; }}
  .workspace {{ flex:1; display:grid; grid-template-columns:420px 1fr 290px; min-height:0; }}
  .editor-pane {{ display:flex; flex-direction:column; border-right:1px solid var(--border); background:#0c101b; min-height:0; }}
  .pane-hdr {{ height:34px; padding:0 12px; border-bottom:1px solid var(--border); display:flex; align-items:center; justify-content:space-between; font-size:11.5px; color:var(--muted); font-weight:600; text-transform:uppercase; letter-spacing:0.04em; }}
  textarea {{ flex:1; width:100%; background:#0c101b; color:#e2e8f0; border:0; outline:0; padding:14px; font-family:'JetBrains Mono',Consolas,monospace; font-size:12.5px; line-height:1.55; resize:none; tab-size:2; }}
  .canvas-pane {{ display:flex; flex-direction:column; min-height:0; position:relative; }}
  .artboard-tabs {{ height:34px; background:var(--panel); border-bottom:1px solid var(--border); padding:0 12px; display:flex; align-items:center; justify-content:space-between; gap:8px; }}
  .stage-wrap {{ flex:1; overflow:auto; display:grid; place-items:center; padding:28px; background-image:radial-gradient(#232d45 1px, transparent 1px); background-size:20px 20px; }}
  #stage {{ transform-origin:center center; transition:transform 90ms ease; box-shadow:0 24px 70px rgba(0,0,0,0.6); border-radius:6px; overflow:hidden; }}
  .right-pane {{ border-left:1px solid var(--border); background:var(--panel); display:flex; flex-direction:column; min-height:0; overflow:auto; }}
  .section {{ padding:12px; border-bottom:1px solid var(--border); }}
  .issue {{ padding:8px; border-radius:7px; margin-top:7px; font-size:11.5px; line-height:1.4; border:1px solid var(--border); background:var(--panel2); }}
  .issue.error {{ border-color:rgba(244,63,94,0.5); }}
  .issue.warning {{ border-color:rgba(245,158,11,0.5); }}
  .status-ok {{ color:var(--ok); font-weight:600; }}
  .status-err {{ color:var(--err); font-weight:600; }}
  .kv {{ display:flex; justify-content:space-between; font-size:12px; margin-top:5px; color:var(--muted); }}
  .kv strong {{ color:var(--text); font-family:monospace; }}
</style>
</head>
<body>
<header>
  <div class="brand">
    <span>Kadro Studio</span>
    <span class="pill" id="latency">— ms</span>
    <span class="pill" id="lintBadge">Ready</span>
  </div>
  <div class="controls">
    <select id="tplSel" onchange="loadTemplate(this.value)"><option value="">Templates…</option></select>
    <select id="themeSel" onchange="scheduleRender()"><option value="auto">Theme: Source</option></select>
    <button id="btnFix" onclick="toggle('auto_fix','btnFix')">Auto-Fix</button>
    <button id="btnBounds" onclick="toggle('debug_bounds','btnBounds')">Bounds</button>
    <button id="btnLint" onclick="toggle('lint_overlay','btnLint')">Lint Overlay</button>
    <button onclick="downloadSvg()">SVG</button>
    <button class="primary" onclick="downloadBin('/api/export/png','kadro.png')">PNG 2×</button>
    <button onclick="downloadBin('/api/export/pdf','kadro.pdf')">PDF</button>
    <button onclick="copyTsx()">Copy TSX</button>
  </div>
</header>
<div class="workspace">
  <div class="editor-pane">
    <div class="pane-hdr"><span>Kadro DSL (.kdr)</span><span id="watchTag">{watch_label}</span></div>
    <textarea id="editor" spellcheck="false"></textarea>
  </div>
  <div class="canvas-pane">
    <div class="artboard-tabs">
      <div id="tabs" style="display:flex;gap:6px;"></div>
      <div style="display:flex;gap:5px;align-items:center;">
        <button onclick="setZoom(zoom-0.1)">−</button>
        <span id="zoomLbl" style="font-size:11.5px;color:#94a3b8;min-width:38px;text-align:center;">75%</span>
        <button onclick="setZoom(zoom+0.1)">+</button>
        <button onclick="fitZoom()">Fit</button>
      </div>
    </div>
    <div class="stage-wrap" id="stageWrap"><div id="stage"></div></div>
  </div>
  <div class="right-pane">
    <div class="pane-hdr"><span>Visual Lint & Inspector</span></div>
    <div class="section" id="lintPanel"><span class="status-ok">Waiting for first render…</span></div>
    <div class="section" id="nodePanel"><div style="font-size:12px;color:#94a3b8;">Click any element on canvas to inspect geometry & WCAG contrast.</div></div>
  </div>
</div>
<script>
const state = {{ auto_fix:false, debug_bounds:false, lint_overlay:false, artboard_index:0 }};
let templates = [], lastRender = null, zoom = 0.72, timer = null, lastMtime = 0;
const ed = document.getElementById('editor');
ed.value = {escaped_src};

function toggle(key, btnId) {{
  state[key] = !state[key];
  document.getElementById(btnId).classList.toggle('on', state[key]);
  renderNow();
}}
function setZoom(z) {{
  zoom = Math.max(0.2, Math.min(2.5, z));
  document.getElementById('stage').style.transform = `scale(${{zoom}})`;
  document.getElementById('zoomLbl').textContent = Math.round(zoom*100)+'%';
}}
function fitZoom() {{
  if (!lastRender || !lastRender.artboards[state.artboard_index]) return;
  const ab = lastRender.artboards[state.artboard_index];
  const wrap = document.getElementById('stageWrap');
  const z = Math.min((wrap.clientWidth - 64) / ab.width, (wrap.clientHeight - 64) / ab.height, 1.0);
  setZoom(z);
}}
function scheduleRender() {{ clearTimeout(timer); timer = setTimeout(renderNow, 180); }}
ed.addEventListener('input', scheduleRender);

async function renderNow() {{
  const payload = {{
    source: ed.value,
    theme: document.getElementById('themeSel').value,
    auto_fix: state.auto_fix,
    debug_bounds: state.debug_bounds,
    lint_overlay: state.lint_overlay,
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
  const l = data.lint;
  const badge = document.getElementById('lintBadge');
  badge.textContent = l.errors === 0 ? `✓ 0 err / ${{l.warnings}} warn` : `✗ ${{l.errors}} err / ${{l.warnings}} warn`;
  badge.style.color = l.errors === 0 ? '#6ee7b7' : '#fda4af';

  if (state.artboard_index >= data.artboards.length) state.artboard_index = 0;
  showArtboard(state.artboard_index);
  renderLintPanel(l);
}}

function showArtboard(i) {{
  state.artboard_index = i;
  if (!lastRender || !lastRender.artboards[i]) return;
  const ab = lastRender.artboards[i];
  document.getElementById('stage').innerHTML = ab.svg;
  document.getElementById('tabs').innerHTML = lastRender.artboards.map((a, idx) =>
    `<button class="${{idx===i?'on':''}}" onclick="showArtboard(${{idx}})">${{a.name}} (${{a.width}}×${{a.height}})</button>`
  ).join('');
  document.querySelectorAll('#stage [data-id]').forEach(el => {{
    el.style.cursor = 'pointer';
    el.addEventListener('click', e => {{
      e.stopPropagation();
      inspectNode(el.getAttribute('data-id'));
    }});
  }});
}}

function inspectNode(id) {{
  if (!lastRender) return;
  const ab = lastRender.inspect.artboards[state.artboard_index];
  const node = ab && ab.nodes.find(n => n.id === id);
  if (!node) return;
  document.getElementById('nodePanel').innerHTML = `
    <div style="font-weight:700;font-size:13px;margin-bottom:6px;">#${{node.id}} <span style="color:#818cf8;">(${{node.kind}})</span></div>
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
    source: ed.value, theme: document.getElementById('themeSel').value,
    auto_fix: state.auto_fix, artboard_index: state.artboard_index, scale: 2
  }}) }});
  const blob = await res.blob();
  const a = document.createElement('a'); a.href = URL.createObjectURL(blob); a.download = fname; a.click();
}}
async function copyTsx() {{
  const res = await fetch('/api/export/tsx', {{ method:'POST', body: JSON.stringify({{
    source: ed.value, theme: document.getElementById('themeSel').value,
    auto_fix: state.auto_fix, artboard_index: state.artboard_index
  }}) }});
  const txt = await res.text();
  await navigator.clipboard.writeText(txt);
  alert('Copied React + Tailwind TSX to clipboard!');
}}

async function init() {{
  const meta = await (await fetch('/api/meta')).json();
  templates = meta.templates || [];
  const tplSel = document.getElementById('tplSel');
  for (const t of templates) {{
    const o = document.createElement('option'); o.value = t.id; o.textContent = `${{t.id}} (${{t.size}})`; tplSel.appendChild(o);
  }}
  const thSel = document.getElementById('themeSel');
  for (const th of (meta.themes || [])) {{
    const o = document.createElement('option'); o.value = th.name; o.textContent = `Theme: ${{th.name}}`; thSel.appendChild(o);
  }}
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
