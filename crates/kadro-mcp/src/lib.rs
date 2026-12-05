//! Ultra-lean 5-tool Model Context Protocol (MCP) server over JSON-RPC 2.0 stdio.
//! Total tool schema stays under ~950 tokens while providing fused render/lint/export,
//! deterministic geometry inspection, stateful transactional patching (undo/redo/snapshots),
//! SSIM visual+layout diffing, and searchable theme/icon/template/grammar catalog.

use base64::Engine;
use kadro_core::*;
use kadro_dsl::{KADRO_DSL_SPEC, KADRO_GBNF, parse_auto};
use kadro_export::{
    build_inspect_report, export_css_tokens, export_react_tsx, export_standalone_html,
    export_w3c_tokens,
};
use kadro_layout::solve_document;
use kadro_lint::{lint_and_fix, lint_layout};
use kadro_render::{
    SvgOptions, diff_layouts, diff_png_bytes, render_artboard_png, render_artboard_svg,
    render_document_pdf,
};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::time::Instant;

struct Session {
    doc: Document,
    undo_stack: Vec<Document>,
    redo_stack: Vec<Document>,
    snapshots: HashMap<String, Document>,
}

pub struct McpServer {
    sessions: HashMap<String, Session>,
}

impl Default for McpServer {
    fn default() -> Self {
        Self::new()
    }
}

impl McpServer {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }

    /// Run blocking newline-delimited JSON-RPC 2.0 MCP loop on stdin/stdout.
    pub fn run_stdio(&mut self) -> io::Result<()> {
        let stdin = io::stdin();
        let mut stdout = io::stdout();
        for line in stdin.lock().lines() {
            let line = line?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Ok(req) = serde_json::from_str::<Value>(trimmed) else {
                let err = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": "Parse error" }
                });
                writeln!(stdout, "{err}")?;
                stdout.flush()?;
                continue;
            };
            if let Some(resp) = self.handle_request(&req) {
                writeln!(stdout, "{resp}")?;
                stdout.flush()?;
            }
        }
        Ok(())
    }

    /// Run a Streamable HTTP JSON-RPC 2.0 MCP server (single + batch requests + `/health` + CORS).
    pub fn run_http(&mut self, addr: &str) -> Result<()> {
        let server = tiny_http::Server::http(addr)
            .map_err(|e| KadroError::Other(format!("Failed to bind MCP HTTP at {addr}: {e}")))?;
        eprintln!("Kadro MCP Streamable HTTP server listening on http://{addr}/mcp");
        eprintln!("Health endpoint: http://{addr}/health");
        for mut req in server.incoming_requests() {
            let method = req.method().clone();
            let url = req.url().to_string();
            let cors_origin =
                tiny_http::Header::from_bytes("Access-Control-Allow-Origin", "*").unwrap();
            let cors_methods =
                tiny_http::Header::from_bytes("Access-Control-Allow-Methods", "POST, GET, OPTIONS")
                    .unwrap();
            let cors_headers = tiny_http::Header::from_bytes(
                "Access-Control-Allow-Headers",
                "Content-Type, Accept, Mcp-Session-Id",
            )
            .unwrap();

            if method == tiny_http::Method::Options {
                let resp = tiny_http::Response::from_string("")
                    .with_status_code(204)
                    .with_header(cors_origin)
                    .with_header(cors_methods)
                    .with_header(cors_headers);
                let _ = req.respond(resp);
                continue;
            }

            if method == tiny_http::Method::Get && (url == "/health" || url == "/") {
                let payload = json!({
                    "ok": true,
                    "server": "kadro",
                    "version": env!("CARGO_PKG_VERSION"),
                    "transport": "streamable-http",
                    "tools": 5
                })
                .to_string();
                let resp = tiny_http::Response::from_string(payload)
                    .with_header(
                        tiny_http::Header::from_bytes("Content-Type", "application/json").unwrap(),
                    )
                    .with_header(cors_origin);
                let _ = req.respond(resp);
                continue;
            }

            if method == tiny_http::Method::Post && (url == "/mcp" || url == "/") {
                let mut body = String::new();
                let _ = req.as_reader().read_to_string(&mut body);
                let (status, resp_body) = self.handle_http_post(&body);
                let resp = tiny_http::Response::from_string(resp_body)
                    .with_status_code(status)
                    .with_header(
                        tiny_http::Header::from_bytes("Content-Type", "application/json").unwrap(),
                    )
                    .with_header(cors_origin)
                    .with_header(cors_methods)
                    .with_header(cors_headers);
                let _ = req.respond(resp);
                continue;
            }

            let resp = tiny_http::Response::from_string(
                json!({ "error": "Not found; POST JSON-RPC 2.0 to /mcp" }).to_string(),
            )
            .with_status_code(404)
            .with_header(
                tiny_http::Header::from_bytes("Content-Type", "application/json").unwrap(),
            );
            let _ = req.respond(resp);
        }
        Ok(())
    }

    /// Process a raw HTTP POST JSON-RPC 2.0 body (single object or batch array) for Streamable HTTP MCP.
    pub fn handle_http_post(&mut self, body: &str) -> (u16, String) {
        let parsed: Value = match serde_json::from_str(body) {
            Ok(v) => v,
            Err(_) => {
                return (
                    400,
                    json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": { "code": -32700, "message": "Parse error" }
                    })
                    .to_string(),
                );
            }
        };
        match parsed {
            Value::Array(items) => {
                let mut responses = Vec::new();
                for item in &items {
                    if let Some(r) = self.handle_request(item) {
                        responses.push(r);
                    }
                }
                if responses.is_empty() {
                    (202, String::new())
                } else {
                    (200, Value::Array(responses).to_string())
                }
            }
            obj @ Value::Object(_) => match self.handle_request(&obj) {
                Some(r) => (200, r.to_string()),
                None => (202, String::new()),
            },
            _ => (
                400,
                json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32600, "message": "Invalid Request" }
                })
                .to_string(),
            ),
        }
    }

    /// Handle a single JSON-RPC request (also directly unit-testable without stdio pipes!).
    pub fn handle_request(&mut self, req: &Value) -> Option<Value> {
        let id = req.get("id").cloned();
        let method = req.get("method").and_then(Value::as_str).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or(Value::Null);

        // Notifications without `id` return no response
        if id.is_none() && method.starts_with("notifications/") {
            return None;
        }
        let id_val = id.unwrap_or(Value::Null);

        let result = match method {
            "initialize" => Ok(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": { "listChanged": false },
                    "resources": { "subscribe": false, "listChanged": false }
                },
                "serverInfo": {
                    "name": "kadro",
                    "version": env!("CARGO_PKG_VERSION")
                }
            })),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({ "tools": Self::tool_schemas() })),
            "resources/list" => Ok(json!({
                "resources": [
                    { "uri": "kadro://spec", "name": "Kadro DSL Quick Reference", "mimeType": "text/markdown" },
                    { "uri": "kadro://gbnf", "name": "Kadro DSL GBNF Grammar", "mimeType": "text/plain" },
                    { "uri": "kadro://themes", "name": "Built-in Themes (12)", "mimeType": "application/json" },
                    { "uri": "kadro://templates", "name": "Starter Templates", "mimeType": "application/json" }
                ]
            })),
            "resources/read" => self.handle_resource_read(&params),
            "tools/call" => self.handle_tool_call(&params),
            _ => Err((-32601, format!("Method not found: {method}"))),
        };

        Some(match result {
            Ok(res) => json!({ "jsonrpc": "2.0", "id": id_val, "result": res }),
            Err((code, msg)) => json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "error": { "code": code, "message": msg }
            }),
        })
    }

    pub fn tool_schemas() -> Value {
        json!([
            {
                "name": "render",
                "description": "Evaluate Kadro DSL/JSON/Mermaid (or active session), run 12 visual lint checks (+ optional auto_fix), and export SVG/PNG/PDF/HTML/TSX/tokens in one turn.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "source": { "type": "string", "description": "Kadro .kdr, JSON, or Mermaid source (omit to render existing session)" },
                        "session": { "type": "string", "description": "Optional session name to store/reuse state" },
                        "theme": { "type": "string", "description": "Override theme name" },
                        "auto_fix": { "type": "boolean", "description": "Auto-fix WCAG contrast, clipping, tiny fonts, padding & arrow collisions" },
                        "scale": { "type": "number", "description": "PNG retina scale (1, 2, or 3; default 2)" },
                        "debug": { "type": "boolean", "description": "Overlay bounding boxes and lint annotations" },
                        "preview_png": { "type": "boolean", "description": "Return inline base64 PNG image content for vision verification" },
                        "out": {
                            "type": "object",
                            "description": "Output file paths: {svg, png, pdf, html, tsx, tokens}",
                            "properties": {
                                "svg": { "type": "string" },
                                "png": { "type": "string" },
                                "pdf": { "type": "string" },
                                "html": { "type": "string" },
                                "tsx": { "type": "string" },
                                "tokens": { "type": "string" },
                                "css_tokens": { "type": "string" }
                            }
                        }
                    }
                }
            },
            {
                "name": "inspect",
                "description": "Inspect solved bounding boxes, WCAG contrast ratios, effective backgrounds, and visual lint diagnostics without exporting files.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "source": { "type": "string" },
                        "session": { "type": "string" },
                        "compact": { "type": "boolean", "description": "Return compact text summary instead of full node JSON" }
                    }
                }
            },
            {
                "name": "patch",
                "description": "Apply surgical stateful edits to a named session with transactional undo/redo/snapshot support.",
                "inputSchema": {
                    "type": "object",
                    "required": ["session", "op"],
                    "properties": {
                        "session": { "type": "string" },
                        "op": { "type": "string", "enum": ["set_theme", "resize", "update_text", "update_color", "delete_node", "snapshot", "restore", "undo", "redo"] },
                        "node_id": { "type": "string" },
                        "value": { "type": "string" },
                        "width": { "type": "number" },
                        "height": { "type": "number" },
                        "name": { "type": "string", "description": "Snapshot name for snapshot/restore" }
                    }
                }
            },
            {
                "name": "diff",
                "description": "Compute visual SSIM pixel diff + semantic layout shift diff between two Kadro sources, two PNG paths, or a session snapshot vs current.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "a_source": { "type": "string" },
                        "b_source": { "type": "string" },
                        "a_png": { "type": "string" },
                        "b_png": { "type": "string" },
                        "session": { "type": "string" },
                        "snapshot": { "type": "string" },
                        "out_png": { "type": "string", "description": "Optional path to write highlighted diff heatmap PNG" }
                    }
                }
            },
            {
                "name": "catalog",
                "description": "Discover Kadro themes (12), vector icons (125+), starter templates, or DSL syntax/GBNF grammar.",
                "inputSchema": {
                    "type": "object",
                    "required": ["kind"],
                    "properties": {
                        "kind": { "type": "string", "enum": ["themes", "icons", "templates", "template", "spec", "gbnf"] },
                        "query": { "type": "string", "description": "Search filter for icons or template id" }
                    }
                }
            }
        ])
    }

    fn handle_resource_read(&self, params: &Value) -> std::result::Result<Value, (i32, String)> {
        let uri = params.get("uri").and_then(Value::as_str).unwrap_or("");
        let (mime, text) = match uri {
            "kadro://spec" => ("text/markdown", KADRO_DSL_SPEC.to_string()),
            "kadro://gbnf" => ("text/plain", KADRO_GBNF.to_string()),
            "kadro://themes" => (
                "application/json",
                serde_json::to_string_pretty(&Theme::all()).unwrap_or_default(),
            ),
            "kadro://templates" => {
                let list: Vec<Value> = TEMPLATES
                    .iter()
                    .map(|t| json!({"id": t.id, "category": t.category, "size": t.size, "description": t.description}))
                    .collect();
                (
                    "application/json",
                    serde_json::to_string_pretty(&list).unwrap_or_default(),
                )
            }
            _ => return Err((-32602, format!("Unknown resource URI: {uri}"))),
        };
        Ok(json!({
            "contents": [{ "uri": uri, "mimeType": mime, "text": text }]
        }))
    }

    fn handle_tool_call(&mut self, params: &Value) -> std::result::Result<Value, (i32, String)> {
        let name = params.get("name").and_then(Value::as_str).unwrap_or("");
        let args = params.get("arguments").cloned().unwrap_or(json!({}));

        let res = match name {
            "render" => self.tool_render(&args),
            "inspect" => self.tool_inspect(&args),
            "patch" => self.tool_patch(&args),
            "diff" => self.tool_diff(&args),
            "catalog" => self.tool_catalog(&args),
            _ => return Err((-32602, format!("Unknown tool: {name}"))),
        };

        match res {
            Ok(v) => Ok(v),
            Err(e) => Ok(json!({
                "isError": true,
                "content": [{ "type": "text", "text": e.to_string() }]
            })),
        }
    }

    fn resolve_doc(&mut self, args: &Value) -> Result<Document> {
        let session_name = args.get("session").and_then(Value::as_str);
        if let Some(src) = args.get("source").and_then(Value::as_str) {
            let mut doc = parse_auto(src, None)?;
            if let Some(th) = args.get("theme").and_then(Value::as_str) {
                doc.theme = th.to_string();
            }
            if let Some(sname) = session_name {
                self.sessions.insert(
                    sname.to_string(),
                    Session {
                        doc: doc.clone(),
                        undo_stack: Vec::new(),
                        redo_stack: Vec::new(),
                        snapshots: HashMap::new(),
                    },
                );
            }
            Ok(doc)
        } else if let Some(sname) = session_name {
            let sess = self.sessions.get(sname).ok_or_else(|| {
                KadroError::Other(format!("Session `{sname}` not found; pass `source` first"))
            })?;
            let mut doc = sess.doc.clone();
            if let Some(th) = args.get("theme").and_then(Value::as_str) {
                doc.theme = th.to_string();
            }
            Ok(doc)
        } else {
            Err(KadroError::Other(
                "Provide either `source` or an existing `session` name".into(),
            ))
        }
    }

    fn tool_render(&mut self, args: &Value) -> Result<Value> {
        let t0 = Instant::now();
        let mut doc = self.resolve_doc(args)?;
        let auto_fix = args
            .get("auto_fix")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let debug = args.get("debug").and_then(Value::as_bool).unwrap_or(false);
        let scale = args.get("scale").and_then(Value::as_f64).unwrap_or(2.0) as f32;
        let preview_png = args
            .get("preview_png")
            .and_then(Value::as_bool)
            .unwrap_or(false);

        let (layout, lint) = if auto_fix {
            lint_and_fix(&mut doc, 4)?
        } else {
            let l = solve_document(&doc)?;
            let r = lint_layout(&l);
            (l, r)
        };

        // Persist fixed doc back to session if session active
        if let Some(sname) = args.get("session").and_then(Value::as_str)
            && let Some(sess) = self.sessions.get_mut(sname)
        {
            sess.doc = doc.clone();
        }

        let opts = SvgOptions {
            debug_bounds: debug,
            lint_overlay: if debug {
                lint.issues.clone()
            } else {
                Vec::new()
            },
            interactive: args
                .get("interactive")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        };

        let mut written = Vec::new();
        let mut first_png_bytes: Option<Vec<u8>> = None;

        if let Some(out_obj) = args.get("out").and_then(Value::as_object) {
            if let Some(p) = out_obj.get("svg").and_then(Value::as_str)
                && let Some(ab) = layout.artboards.first()
            {
                let svg = render_artboard_svg(ab, &opts);
                write_with_parents(Path::new(p), svg.as_bytes())?;
                written.push(format!("svg:{p}"));
            }
            if let Some(p) = out_obj.get("png").and_then(Value::as_str)
                && let Some(ab) = layout.artboards.first()
            {
                let png = render_artboard_png(ab, scale, &opts, None)?;
                write_with_parents(Path::new(p), &png)?;
                first_png_bytes = Some(png);
                written.push(format!("png:{p}"));
            }
            if let Some(p) = out_obj.get("pdf").and_then(Value::as_str) {
                let pdf = render_document_pdf(&layout, &opts, None)?;
                write_with_parents(Path::new(p), &pdf)?;
                written.push(format!("pdf:{p}"));
            }
            if let Some(p) = out_obj.get("html").and_then(Value::as_str) {
                let html = export_standalone_html(&layout, &opts);
                write_with_parents(Path::new(p), html.as_bytes())?;
                written.push(format!("html:{p}"));
            }
            if let Some(p) = out_obj.get("tsx").and_then(Value::as_str)
                && let Some(ab) = layout.artboards.first()
            {
                let tsx = export_react_tsx(ab, None);
                write_with_parents(Path::new(p), tsx.as_bytes())?;
                written.push(format!("tsx:{p}"));
            }
            if let Some(p) = out_obj.get("tokens").and_then(Value::as_str) {
                let tok = serde_json::to_string_pretty(&export_w3c_tokens(&doc))?;
                write_with_parents(Path::new(p), tok.as_bytes())?;
                written.push(format!("tokens:{p}"));
            }
            if let Some(p) = out_obj.get("css_tokens").and_then(Value::as_str) {
                let css = export_css_tokens(&doc);
                write_with_parents(Path::new(p), css.as_bytes())?;
                written.push(format!("css_tokens:{p}"));
            }
        }

        let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let node_total: usize = layout
            .artboards
            .iter()
            .map(|a| a.flatten_nodes().len())
            .sum();
        let summary = format!(
            "Rendered {} artboard(s), {} node(s) in {:.1} ms\n{}\n{}",
            layout.artboards.len(),
            node_total,
            elapsed_ms,
            lint.format_compact(),
            if written.is_empty() {
                "No output files requested.".into()
            } else {
                format!("Written: {}", written.join(", "))
            }
        );

        let mut content = vec![json!({ "type": "text", "text": summary })];
        if preview_png {
            let png = match first_png_bytes {
                Some(b) => Some(b),
                None => layout
                    .artboards
                    .first()
                    .map(|ab| render_artboard_png(ab, 1.0, &opts, None))
                    .transpose()?,
            };
            if let Some(bytes) = png {
                let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
                content.push(json!({
                    "type": "image",
                    "data": b64,
                    "mimeType": "image/png"
                }));
            }
        }

        Ok(json!({ "content": content }))
    }

    fn tool_inspect(&mut self, args: &Value) -> Result<Value> {
        let doc = self.resolve_doc(args)?;
        let layout = solve_document(&doc)?;
        let report = build_inspect_report(&layout);
        let compact = args
            .get("compact")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let text = if compact {
            format!(
                "Theme: {} | Artboards: {}\n{}",
                report.theme,
                report.artboards.len(),
                report.lint.format_compact()
            )
        } else {
            serde_json::to_string_pretty(&report)?
        };
        Ok(json!({ "content": [{ "type": "text", "text": text }] }))
    }

    fn tool_patch(&mut self, args: &Value) -> Result<Value> {
        let sname = args
            .get("session")
            .and_then(Value::as_str)
            .ok_or_else(|| KadroError::Other("`session` is required".into()))?;
        let op = args
            .get("op")
            .and_then(Value::as_str)
            .ok_or_else(|| KadroError::Other("`op` is required".into()))?;

        let sess = self
            .sessions
            .get_mut(sname)
            .ok_or_else(|| KadroError::Other(format!("Session `{sname}` not found")))?;

        let msg = match op {
            "undo" => {
                if let Some(prev) = sess.undo_stack.pop() {
                    sess.redo_stack.push(sess.doc.clone());
                    sess.doc = prev;
                    "Undid last change".into()
                } else {
                    "Nothing to undo".into()
                }
            }
            "redo" => {
                if let Some(next) = sess.redo_stack.pop() {
                    sess.undo_stack.push(sess.doc.clone());
                    sess.doc = next;
                    "Redid change".into()
                } else {
                    "Nothing to redo".into()
                }
            }
            "snapshot" => {
                let name = args
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("default")
                    .to_string();
                sess.snapshots.insert(name.clone(), sess.doc.clone());
                format!("Saved snapshot `{name}`")
            }
            "restore" => {
                let name = args
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("default");
                let snap = sess
                    .snapshots
                    .get(name)
                    .cloned()
                    .ok_or_else(|| KadroError::Other(format!("Snapshot `{name}` not found")))?;
                sess.undo_stack.push(sess.doc.clone());
                sess.redo_stack.clear();
                sess.doc = snap;
                format!("Restored snapshot `{name}`")
            }
            "set_theme" => {
                let val = args
                    .get("value")
                    .and_then(Value::as_str)
                    .unwrap_or("obsidian");
                sess.undo_stack.push(sess.doc.clone());
                sess.redo_stack.clear();
                sess.doc.theme = val.to_string();
                format!("Switched theme to `{val}`")
            }
            "resize" => {
                let w = args.get("width").and_then(Value::as_f64);
                let h = args.get("height").and_then(Value::as_f64);
                sess.undo_stack.push(sess.doc.clone());
                sess.redo_stack.clear();
                if let Some(ab) = sess.doc.artboards.first_mut() {
                    if let Some(wv) = w {
                        ab.width = wv as f32;
                    }
                    if let Some(hv) = h {
                        ab.height = hv as f32;
                    }
                    format!("Resized artboard to {}×{}", ab.width, ab.height)
                } else {
                    "No artboard to resize".into()
                }
            }
            "update_text" => {
                let nid = args.get("node_id").and_then(Value::as_str).unwrap_or("");
                let val = args.get("value").and_then(Value::as_str).unwrap_or("");
                sess.undo_stack.push(sess.doc.clone());
                sess.redo_stack.clear();
                let mut found = false;
                for ab in &mut sess.doc.artboards {
                    if update_node_text(&mut ab.children, nid, val) {
                        found = true;
                        break;
                    }
                }
                if found {
                    format!("Updated text on `#{nid}`")
                } else {
                    return Err(KadroError::Other(format!("Node `#{nid}` not found")));
                }
            }
            "update_color" => {
                let nid = args.get("node_id").and_then(Value::as_str).unwrap_or("");
                let val = args
                    .get("value")
                    .and_then(Value::as_str)
                    .unwrap_or("#6366f1");
                let col = Color::parse(val)
                    .ok_or_else(|| KadroError::Other(format!("Invalid color `{val}`")))?;
                sess.undo_stack.push(sess.doc.clone());
                sess.redo_stack.clear();
                let mut found = false;
                for ab in &mut sess.doc.artboards {
                    if update_node_color(&mut ab.children, nid, col) {
                        found = true;
                        break;
                    }
                }
                if found {
                    format!("Updated color on `#{nid}` to {val}")
                } else {
                    return Err(KadroError::Other(format!("Node `#{nid}` not found")));
                }
            }
            "delete_node" => {
                let nid = args.get("node_id").and_then(Value::as_str).unwrap_or("");
                sess.undo_stack.push(sess.doc.clone());
                sess.redo_stack.clear();
                let mut found = false;
                for ab in &mut sess.doc.artboards {
                    if delete_node_by_id(&mut ab.children, nid) {
                        found = true;
                        break;
                    }
                }
                if found {
                    format!("Deleted node `#{nid}`")
                } else {
                    return Err(KadroError::Other(format!("Node `#{nid}` not found")));
                }
            }
            other => return Err(KadroError::Other(format!("Unsupported patch op `{other}`"))),
        };

        let layout = solve_document(&sess.doc)?;
        let lint = lint_layout(&layout);
        Ok(json!({
            "content": [{ "type": "text", "text": format!("{msg}\n{}", lint.format_compact()) }]
        }))
    }

    fn tool_diff(&mut self, args: &Value) -> Result<Value> {
        let (a_png, b_png, sem_diff) = if let (Some(ap), Some(bp)) = (
            args.get("a_png").and_then(Value::as_str),
            args.get("b_png").and_then(Value::as_str),
        ) {
            (std::fs::read(ap)?, std::fs::read(bp)?, None)
        } else if let (Some(sname), Some(snap)) = (
            args.get("session").and_then(Value::as_str),
            args.get("snapshot").and_then(Value::as_str),
        ) {
            let sess = self
                .sessions
                .get(sname)
                .ok_or_else(|| KadroError::Other(format!("Session `{sname}` not found")))?;
            let doc_a = sess
                .snapshots
                .get(snap)
                .ok_or_else(|| KadroError::Other(format!("Snapshot `{snap}` not found")))?;
            let la = solve_document(doc_a)?;
            let lb = solve_document(&sess.doc)?;
            let pa = render_artboard_png(&la.artboards[0], 1.0, &SvgOptions::default(), None)?;
            let pb = render_artboard_png(&lb.artboards[0], 1.0, &SvgOptions::default(), None)?;
            let sd = diff_layouts(&la.artboards[0], &lb.artboards[0]);
            (pa, pb, Some(sd))
        } else if let (Some(sa), Some(sb)) = (
            args.get("a_source").and_then(Value::as_str),
            args.get("b_source").and_then(Value::as_str),
        ) {
            let la = solve_document(&parse_auto(sa, None)?)?;
            let lb = solve_document(&parse_auto(sb, None)?)?;
            let pa = render_artboard_png(&la.artboards[0], 1.0, &SvgOptions::default(), None)?;
            let pb = render_artboard_png(&lb.artboards[0], 1.0, &SvgOptions::default(), None)?;
            let sd = diff_layouts(&la.artboards[0], &lb.artboards[0]);
            (pa, pb, Some(sd))
        } else {
            return Err(KadroError::Other(
                "Provide (a_source, b_source), (a_png, b_png), or (session, snapshot)".into(),
            ));
        };

        let (px_report, diff_img) = diff_png_bytes(&a_png, &b_png)?;
        if let Some(out_p) = args.get("out_png").and_then(Value::as_str) {
            write_with_parents(Path::new(out_p), &diff_img)?;
        }
        let payload = json!({
            "pixel": px_report,
            "semantic": sem_diff
        });
        Ok(json!({
            "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload)? }]
        }))
    }

    fn tool_catalog(&self, args: &Value) -> Result<Value> {
        let kind = args.get("kind").and_then(Value::as_str).unwrap_or("themes");
        let query = args.get("query").and_then(Value::as_str).unwrap_or("");
        let q = query.to_ascii_lowercase();

        let text = match kind {
            "themes" => serde_json::to_string_pretty(
                &Theme::all()
                    .into_iter()
                    .map(|t| json!({"name": t.name, "dark": t.dark, "accent": t.accent.to_hex(), "description": t.description}))
                    .collect::<Vec<_>>(),
            )?,
            "icons" => {
                let list: Vec<&str> = ICONS
                    .iter()
                    .filter(|i| q.is_empty() || i.name.contains(&q) || i.category.contains(&q))
                    .map(|i| i.name)
                    .collect();
                format!("{} icons: {}", list.len(), list.join(", "))
            }
            "templates" => serde_json::to_string_pretty(
                &TEMPLATES
                    .iter()
                    .map(|t| json!({"id": t.id, "category": t.category, "size": t.size, "description": t.description}))
                    .collect::<Vec<_>>(),
            )?,
            "template" => find_template(query)
                .map(|t| t.source.to_string())
                .ok_or_else(|| KadroError::Other(format!("Template `{query}` not found")))?,
            "spec" => KADRO_DSL_SPEC.to_string(),
            "gbnf" => KADRO_GBNF.to_string(),
            other => return Err(KadroError::Other(format!("Unknown catalog kind `{other}`"))),
        };
        Ok(json!({ "content": [{ "type": "text", "text": text }] }))
    }
}

fn write_with_parents(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, bytes)?;
    Ok(())
}

fn update_node_text(nodes: &mut [Node], id: &str, new_text: &str) -> bool {
    for n in nodes {
        if n.id == id {
            match &mut n.kind {
                NodeKind::Text { content, .. } => {
                    *content = new_text.to_string();
                    return true;
                }
                NodeKind::Badge { label, .. } => {
                    *label = new_text.to_string();
                    return true;
                }
                NodeKind::Window { title, .. } => {
                    *title = new_text.to_string();
                    return true;
                }
                _ => {}
            }
        }
        if update_node_text(&mut n.children, id, new_text) {
            return true;
        }
    }
    false
}

fn update_node_color(nodes: &mut [Node], id: &str, color: Color) -> bool {
    for n in nodes {
        if n.id == id {
            match &mut n.kind {
                NodeKind::Text { typo, .. } => typo.color = Some(color),
                NodeKind::Badge { color: c, .. } | NodeKind::Icon { color: c, .. } => {
                    *c = Some(color)
                }
                _ => n.style.fill = Paint::solid(color),
            }
            return true;
        }
        if update_node_color(&mut n.children, id, color) {
            return true;
        }
    }
    false
}

fn delete_node_by_id(nodes: &mut Vec<Node>, id: &str) -> bool {
    let orig = nodes.len();
    nodes.retain(|n| n.id != id);
    if nodes.len() < orig {
        return true;
    }
    for n in nodes {
        if delete_node_by_id(&mut n.children, id) {
            return true;
        }
    }
    false
}
