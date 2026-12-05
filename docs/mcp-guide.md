# Kadro MCP Server Guide

Kadro ships with a native JSON-RPC 2.0 **Model Context Protocol (MCP)** server (`kadro mcp`) designed specifically for **low token overhead**: all 5 tools together consume **under ~950 schema tokens**.

---

## Setup

### Claude Code
```bash
claude mcp add kadro -- kadro mcp
```

### Codex CLI (`~/.codex/config.toml`)
```toml
[mcp_servers.kadro]
command = "kadro"
args = ["mcp"]
```

### Cursor / Windsurf / Antigravity / OpenCode (`mcp.json`)
```json
{
  "mcpServers": {
    "kadro": {
      "command": "kadro",
      "args": ["mcp"]
    }
  }
}
```

### Streamable HTTP MCP Transport (Remote / Multi-Client Agents)
```bash
kadro mcp --http 127.0.0.1:7755
# POST http://127.0.0.1:7755/mcp   (single or batch JSON-RPC 2.0 + CORS)
# GET  http://127.0.0.1:7755/health
```

---

## The 5 Fused Tools

### 1. `render`
Evaluate `.kdr`, JSON, YAML, or Mermaid source (or an existing named `session`), optionally run `--fix` auto-repair, export any combination of `{svg, png, pdf, html, tsx, tokens, css_tokens}` in a single turn, and optionally return an inline base64 PNG image (`preview_png: true`).

```json
{
  "source": "theme \"obsidian\"\nartboard \"Card\" 1200x630 { text \"Hello Kadro\" size=48 weight=700 }",
  "session": "hero",
  "auto_fix": true,
  "scale": 2,
  "preview_png": true,
  "out": { "svg": "hero.svg", "png": "hero.png" }
}
```

### 2. `inspect`
Return exact solved bounding boxes `(x, y, w, h)`, effective composited background hex, WCAG 2.1 contrast ratio for every text/badge node, and visual lint diagnostics.

### 3. `patch`
Mutate an active named session surgically without resending full DSL source. Supports transactional `undo`, `redo`, `snapshot`, `restore`, `set_theme`, `resize`, `update_text`, `update_color`, and `delete_node`.

```json
{ "session": "hero", "op": "snapshot", "name": "v1" }
{ "session": "hero", "op": "set_theme", "value": "blueprint" }
{ "session": "hero", "op": "undo" }
```

### 4. `diff`
Compute SSIM structural similarity (`0..1`), MAE, changed pixel %, changed bounding box, semantic layout shifts (`added`/`removed`/`moved`/`resized`), and export a magenta-highlighted visual diff heatmap PNG.

### 5. `catalog`
Query built-in `themes` (12), searchable `icons` (159), `templates` (20), specific `template` source, compact DSL `spec`, or `gbnf` constrained-decoding grammar.

---

## Built-In MCP Resources
- `kadro://spec` — Compact Kadro DSL reference
- `kadro://gbnf` — GBNF grammar
- `kadro://themes` — Full JSON theme catalog
- `kadro://templates` — Starter template catalog
