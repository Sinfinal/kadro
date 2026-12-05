<p align="center">
  <img src="assets/showcase/readme-hero.png" alt="Kadro — Headless Figma & Diagram Engine for AI Agents" width="100%" />
</p>

<h1 align="center">Kadro</h1>

<p align="center">
  <strong>A pure-Rust headless Figma, auto-layout, diagram, chart, and deterministic visual-lint engine built for AI agents — CLI, Live Studio, and 5-tool MCP server.</strong>
</p>

<p align="center">
  <a href="https://sinfinal.github.io/kadro/"><img src="https://img.shields.io/badge/▶_Live_Playground-Pure_Rust_WASM-6366f1?style=for-the-badge" alt="Try Live WASM Playground" /></a>
</p>

<p align="center">
  <a href="https://github.com/Sinfinal/kadro/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Sinfinal/kadro/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
  <a href="https://github.com/Sinfinal/kadro/releases"><img src="https://img.shields.io/github/v/release/Sinfinal/kadro?style=flat-square&color=6366f1" alt="Release" /></a>
  <a href="https://sinfinal.github.io/kadro/"><img src="https://img.shields.io/badge/Playground-WASM_Live-10b981?style=flat-square" alt="Playground" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-10b981?style=flat-square" alt="License" /></a>
  <img src="https://img.shields.io/badge/Rust-1.85%2B-f97316?style=flat-square&logo=rust" alt="Rust" />
  <img src="https://img.shields.io/badge/MCP-5%20tools%20%3C950%20tok-38bdf8?style=flat-square" alt="MCP" />
</p>

<p align="center">
  <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a> · <a href="https://sinfinal.github.io/kadro/">Live WASM Playground</a> · <a href="docs/dsl-reference.md">DSL Reference</a> · <a href="docs/lint-rules.md">12 Lint Rules</a> · <a href="docs/mcp-guide.md">MCP Guide</a> · <a href="docs/benchmarks.md">Benchmarks</a>
</p>

---

AI coding agents (Claude Code, Codex, OpenCode, Cursor, Antigravity, Gemini CLI) generate architecture diagrams, README banners, OG cards, dashboards, charts, UI mockups, and slide decks every day—yet they are stuck between **brittle hand-coded `<svg>`** (overlapping text, clipped boxes, broken contrast), **480 MB headless Chromium/Puppeteer stacks**, or **GUI-bound Figma Desktop bridges**.

**Kadro** replaces all of them with **one zero-dependency pure-Rust binary** (plus a **zero-install client-side WASM Playground**):
- **Declarative `.kdr` DSL** (`4×–25.8×` more compact than raw SVG) with **Custom Brand Kits** (`theme "obsidian" { accent = #f97316 radius = 16 }` & `--brand brand.json`), canonical `kadro fmt` formatter + JSON, YAML, **Mermaid** (`flowchart`, `sequenceDiagram`, `erDiagram`, `stateDiagram-v2`), and **Graphviz DOT** (`.dot`) import
- **Real Flexbox & CSS Grid Auto-Layout** (`taffy`) + **O(1) cached embedded OFL typography** (`IBM Plex Sans` + `JetBrains Mono`) + CJK Kinsoku Shori wrapping so text wraps accurately and never collides across Windows, macOS, and Linux CI
- **Obstacle-Avoiding Diagram Connectors** (`orthogonal`, `curved`, `straight`, `elbow`, hand-drawn `sketch` + automatic connector label de-overlapping + arrowheads, diamonds, circles, and ERD crow's feet)
- **8 Pure-Vector Chart Types** (`bar`, `hbar`, `line`, `area`, `donut`, `spark`, `radar`, `heatmap`), **175 built-in vector icons**, pure-Rust vector `qr` codes, `callout` alert boxes, `timeline` roadmaps, `tree` repo explorers, `stat` KPI sparkline cards, `kanban` sprint boards, `steps` steppers, `quote` cards, syntax-highlighted `code` blocks, OS/device `window` frames (`mac`, `terminal`, `browser`, `phone`), and `table`s
- **12 Deterministic Visual Craftsmanship Lint Rules + `--fix` Auto-Repair** (WCAG 2.1 AA contrast solver, overlap, canvas clip, text overflow, arrow collision, cramped padding, tiny fonts, broken refs — in `< 2 ms`, zero ML weights)
- **Multi-Format Export:** Strict SVG 1.1 (plus `--interactive` W3C ARIA & native hover tooltips), Retina PNG (`1×`/`2×`/`3×` via `resvg`/`tiny-skia`), **Multi-Page Vector PDF** (`svg2pdf`), **React + Tailwind v4 TSX**, Fullscreen Presenter HTML, **W3C Design Tokens JSON**, and **CSS / Tailwind v4 `@theme` tokens**
- **1-Command Power CLIs:** `kadro og` (social cards), `kadro chart` (CSV/JSON charts), `kadro themes` (multi-theme comparison sheets), `kadro md` (Markdown fenced diagram embedder), `kadro fmt` (canonical formatter), and `kadro diff` (SSIM + semantic layout shifts)
- **Ultra-Lean 5-Tool MCP Server (`kadro mcp`, stdio & `--http` Streamable HTTP, `< 950` schema tokens)** with stateful transactional `patch` / `undo` / `redo` / `snapshot`
- **Live Studio 2.0 (`kadro serve`) & Live Browser WASM Playground 2.0 ([sinfinal.github.io/kadro](https://sinfinal.github.io/kadro/))** — edit & format `.kdr`, preview themes in 1 click, inspect WCAG/geometry, jump to DSL line, import Mermaid/DOT, run in-browser semantic diff, and export with zero install

> **Every single image in this README was rendered directly by `kadro` itself with zero browser or GUI tools.**

---

## Benchmarks vs Browser & Manual Stacks

Reproducible via `kadro bench --iterations 15` (see full 20-template breakdown in [`docs/benchmarks.md`](docs/benchmarks.md)):

| Metric | Raw LLM SVG | Headless Chrome / Puppeteer | Figma Desktop MCP | **Kadro (Pure Rust)** |
|---|---|---|---|---|
| **Install / Runtime Footprint** | 0 MB | ~480 MB + Node | Desktop GUI App | **8.5 MB single binary** *(incl. 5 OFL fonts)* |
| **Parse + Layout + Lint + SVG** | Manual coords | ~1,400 ms | ~800 ms + GUI | **0.5 – 2.5 ms** |
| **Cold-Start 1× PNG Render** | Needs browser | ~1,400 ms | API rate-limited | **31 – 102 ms** *(53.2 ms cold)* |
| **Multi-Page Vector PDF** | Unsupported | ~1,600 ms | Manual export | **10 – 46 ms** |
| **Source Compactness vs SVG** | 1.0× | ~1.5× | N/A | **4.1× – 25.8× smaller** |
| **Deterministic Visual Lint** | None | Vision LLM ($$$) | None | **12 rules + `--fix` (< 2 ms)** |
| **MCP Schema Budget** | — | 3k–12k tokens | 4k–15k tokens | **< 950 tokens (5 fused tools)** |

---

## Visual Showcase *(100% Rendered by Kadro)*

<table>
  <tr>
    <td width="50%"><img src="assets/showcase/architecture.png" alt="Architecture Diagram" /><br/><sub><b>Architecture Diagrams</b> — obstacle-avoiding orthogonal routing &amp; pill labels</sub></td>
    <td width="50%"><img src="assets/showcase/bento-grid.png" alt="Bento Grid" /><br/><sub><b>Bento Feature Grids</b> — responsive <code>minmax(0, 1fr)</code> CSS Grid + charts</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/dashboard.png" alt="Analytics Dashboard" /><br/><sub><b>SaaS Dashboards</b> — KPIs, glowing area trend, donut chart &amp; zebra tables</sub></td>
    <td width="50%"><img src="assets/showcase/chart-gallery.png" alt="8 Vector Chart Types" /><br/><sub><b>8 Pure-Vector Charts</b> — Bar, HBar, Line, Area, Donut, Radar, Heatmap, Spark</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/browser-api-spec.png" alt="Browser UI Spec" /><br/><sub><b>Browser &amp; API Mockups</b> — glass theme, syntax-highlighted JSON &amp; window chrome</sub></td>
    <td width="50%"><img src="assets/showcase/mobile-ui.png" alt="Mobile UI Mockup" /><br/><sub><b>Mobile Device Frames</b> — Dynamic Island bezel, progress bars &amp; avatars</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/sketch-whiteboard.png" alt="Excalidraw Sketch Mode" /><br/><sub><b>Whiteboard Sketch Mode</b> — seeded deterministic hand-drawn strokes (<code>sketch=true</code>)</sub></td>
    <td width="50%"><img src="assets/showcase/code-card.png" alt="Syntax Code Card" /><br/><sub><b>Code Cards</b> — JetBrains Mono ligatures, line highlights &amp; macOS chrome</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/erd-schema.png" alt="Blueprint ERD Schema" /><br/><sub><b>Blueprint ERDs</b> — crow's-foot connectors &amp; CAD blueprint grid</sub></td>
    <td width="50%"><img src="assets/showcase/pricing.png" alt="Light Pricing Cards" /><br/><sub><b>Light / Print Cards &amp; Decks</b> — crisp Paper theme &amp; multi-page vector PDF</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/roadmap-timeline.png" alt="Product Roadmap with Timeline, Stat Sparklines, Callout & QR" /><br/><sub><b>Roadmaps &amp; QR Posters</b> — <code>timeline</code>, KPI <code>stat</code> sparklines, <code>callout</code> &amp; pure-Rust vector <code>qr</code></sub></td>
    <td width="50%"><img src="assets/showcase/repo-overview.png" alt="Developer Repo Architecture Tree" /><br/><sub><b>Developer Repo Trees</b> — crisp <code>tree</code> guide lines, aligned comments &amp; alert callouts</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/mermaid-erd.png" alt="Imported Mermaid erDiagram" /><br/><sub><b>Mermaid <code>erDiagram</code> Import</b> — PK/FK badges &amp; crow's-foot connectors automatically</sub></td>
    <td width="50%"><img src="assets/showcase/og-cli-card.png" alt="1-Command OpenGraph Social Card" /><br/><sub><b>1-Command <code>kadro og</code> Cards</b> — zero-DSL OpenGraph cards with KPI stats &amp; QR codes</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/kanban-sprint.png" alt="Engineering Kanban Sprint Board" /><br/><sub><b>Kanban Boards &amp; Editorial Quotes</b> — multi-column <code>kanban</code> sprint boards &amp; <code>quote</code> cards</sub></td>
    <td width="50%"><img src="assets/showcase/onboarding-flow.png" alt="Numbered Stepper & Workflow" /><br/><sub><b>Workflow Steppers &amp; Presenter Decks</b> — horizontal/vertical <code>steps</code> &amp; fullscreen HTML presenter</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/graphviz-upgrade.png" alt="Graphviz DOT Upgraded by Kadro" /><br/><sub><b>Graphviz DOT Upgrade</b> — <code>kadro import --from dot</code> turns legacy <code>.dot</code> into themed diagrams</sub></td>
    <td width="50%"><img src="assets/showcase/csv-chart-cli.png" alt="CSV to Chart CLI" /><br/><sub><b>1-Command CSV/JSON Charts</b> — <code>kadro chart data.csv --type bar --png</code> (zero Python/Matplotlib)</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/incident-postmortem.png" alt="SRE Incident Postmortem Report" /><br/><sub><b>SRE Incident Postmortems</b> — danger callout, MTTR sparklines, timeline &amp; git <code>diff</code> block</sub></td>
    <td width="50%"><img src="assets/showcase/microservices-mesh.png" alt="Cloud Microservices Topology" /><br/><sub><b>Cloud Microservices Topology</b> — zero-crossing blueprint orthogonal routing &amp; SLA pills</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/brand-kit-v2.png" alt="Kadro v2.0 Custom Brand Kits" /><br/><sub><b>Custom Brand Kits (<code>v2.0</code>)</b> — inline <code>theme "obsidian" { accent = #f97316 }</code> &amp; <code>--brand brand.json</code></sub></td>
    <td width="50%"><img src="assets/showcase/brand-styleguide.png" alt="1-Command Brand Style Guide" /><br/><sub><b>1-Command Brand Style Guides (<code>kadro brand</code>)</b> — swatches, WCAG ratios &amp; Tailwind v4 tokens</sub></td>
  </tr>
</table>

---

## Deterministic Visual Lint, `--fix` Auto-Repair & SSIM Diff

Kadro checks **12 craftsmanship rules** against exact solved bounding boxes, real TTF glyph metrics, and alpha-composited WCAG 2.1 luminance — then repairs defects deterministically with `--fix`:

<table>
  <tr>
    <td width="33%"><img src="assets/showcase/lint-before.png" alt="Before Auto-Fix with Debug Overlay" /><br/><sub><b>1. Before (<code>--debug</code>)</b>: flags 3 WCAG contrast failures (1.41:1), cramped 4px padding &amp; 8px text</sub></td>
    <td width="33%"><img src="assets/showcase/lint-after.png" alt="After Auto-Fix" /><br/><sub><b>2. After (<code>--fix --strict</code>)</b>: HSL binary search restores AA contrast, expands padding &amp; bumps text</sub></td>
    <td width="33%"><img src="assets/showcase/lint-diff.png" alt="SSIM Diff Heatmap" /><br/><sub><b>3. <code>kadro diff</code></b>: SSIM + MAE + changed-pixel heatmap PNG + semantic Δx/Δy shifts</sub></td>
  </tr>
</table>

---

## Quickstart

### Install Prebuilt Binary (No Rust Required)

**macOS & Linux** (SHA256-verified):
```bash
curl -fsSL https://raw.githubusercontent.com/Sinfinal/kadro/main/scripts/install.sh | sh
```

**Windows (PowerShell)**:
```powershell
irm https://raw.githubusercontent.com/Sinfinal/kadro/main/scripts/install.ps1 | iex
```

### Or Build from Source (Rust 1.85+)

```bash
git clone https://github.com/Sinfinal/kadro.git
cd kadro
cargo install --path crates/kadro-cli --locked
```

Or download a prebuilt binary directly from [GitHub Releases](https://github.com/Sinfinal/kadro/releases).

### 1. Inline Pipe Evaluation (`kadro eval`)

```bash
kadro eval --fix --strict --svg hero.svg --png hero.png <<'EOF'
theme "obsidian"
artboard "Hello" size=960x420 pad=44 gap=20 backdrop=dots {
  badge "PURE RUST" icon="sparkles"
  text "Design Deterministically." size=48 weight=700
  row gap=16 {
    card #a pad=18 grow=1 border=#6366f1 { text "Kadro DSL" size=18 weight=700 }
    card #b pad=18 grow=1 border=#10b981 { text "Verified PNG + PDF" size=18 weight=700 }
  }
  connect #a -> #b label="2.5 ms" style=orthogonal color=#38bdf8
}
EOF
```

### 2. Scaffold From 20 Built-In Templates, 1-Command `kadro og`, or Multi-Theme Contact Sheet (`kadro themes`)

```bash
kadro catalog templates
kadro init roadmap --out plan.kdr
kadro fmt plan.kdr --write
kadro render plan.kdr --fix --strict --svg plan.svg --png plan.png --pdf plan.pdf --html deck.html --tsx Plan.tsx --css-tokens tokens.css

# Compare your scene side-by-side across 4 (or all 12) built-in themes in 1 command
kadro themes plan.kdr --themes obsidian,paper,blueprint,sketch --png theme-comparison.png

# Zero-DSL OpenGraph / Social Card generator (great for CI & release notes)
kadro og \
  --title "Kadro v1.7" \
  --subtitle "Pure-Rust headless Figma, charts, QR codes & visual-lint engine." \
  --stat "Layout=1.7 ms" --stat "Binary=7.8 MB" --stat "Deps=Zero" \
  --qr "https://sinfinal.github.io/kadro/" \
  --png og.png
```

<p align="center">
  <img src="assets/showcase/theme-comparison.png" alt="1 Kadro Scene Rendered Across 4 Built-in Themes" width="100%" />
  <br/><sub><b>1-Command Multi-Theme Contact Sheet (<code>kadro themes</code>)</b> — 1 <code>.kdr</code> scene rendered across <code>obsidian</code>, <code>paper</code>, <code>blueprint</code>, and <code>sketch</code> with automatic WCAG contrast repair</sub>
</p>

### 3. Upgrade Existing Mermaid (`flowchart`, `sequenceDiagram`, `erDiagram`, `stateDiagram-v2`) or Graphviz DOT (`.dot`) & Plot CSV/JSON Data

```bash
# Upgrade Mermaid or Graphviz DOT diagrams directly into themed Kadro scenes
kadro import examples/mermaid-erd.mmd --theme obsidian --out erd.kdr
kadro import examples/graphviz-upgrade.dot --from dot --theme obsidian --out graph.kdr
kadro render examples/graphviz-upgrade.dot --fix --png graph.png

# 1-command CSV / JSON -> publication-grade vector chart (zero Python/Matplotlib)
kadro chart examples/benchmark-data.csv --type bar --title "Pipeline Latency" --unit "ms" --png chart.png
```

<p align="center">
  <img src="assets/showcase/mermaid-state.png" alt="Mermaid State Machine Upgraded by Kadro" width="100%" />
</p>

### 4. Launch Embedded Live Preview Studio 2.1

```bash
kadro serve plan.kdr --port 7744
```
Opens a zero-dependency local web studio with live `.kdr` editing, file hot-reload, quick theme swatch dots, live Brand Accent picker, `A11y` interactive SVG toggle, 1-click `.kdr` formatter, template switcher, Ctrl+scroll zoom & drag-pan, click-to-jump-to-DSL-line inspector, built-in **Visual Diff (SSIM heatmap vs pinned baseline)**, Mermaid + Graphviz DOT importer modal, and one-click SVG/PNG/PDF/TSX/CSS-token exports.

### 5. Markdown Auto-Embedder (`kadro md`), Watch Mode, GitHub Action & Editor Support

```bash
# Render & idempotently embed all ```kadro / ```kdr fenced blocks directly inside Markdown docs
kadro md docs/architecture.md --out-dir docs/assets/ --png --fix --strict --write

# Watch a file or directory and re-render on save
kadro watch docs/diagrams/ --out-dir docs/assets/ --svg --png --fix

# Render an entire docs folder in one pass and fail CI on any visual lint error
kadro batch examples/ --out-dir dist/ --svg --png --fix --strict

# Visual regression check (fail if SSIM < 0.995)
kadro diff baseline.png candidate.png --out diff-heatmap.png --threshold 0.995
```

- **VS Code / Cursor / Windsurf / Antigravity Syntax Extension**: Ready-to-install TextMate grammar + 14 `.kdr` snippets in [`editors/vscode-kadro/`](editors/vscode-kadro/README.md).
- **Reusable GitHub Action**: Drop directly into `.github/workflows/diagrams.yml`:

```yaml
- uses: Sinfinal/kadro@v2.1.1
  with:
    input: docs/diagrams/
    out-dir: docs/assets/
    brand: brand.json       # optional shared Brand Kit
    svg: true
    png: true
    interactive: true
    strict: true
```

---

## For AI Coding Agents (MCP, Skills & GBNF)

Paste this into **Claude Code, Codex, Cursor, OpenCode, Gemini CLI, or Antigravity** for automatic setup:
```text
Read https://raw.githubusercontent.com/Sinfinal/kadro/main/docs/agent-setup.md and set up Kadro CLI, MCP server, and SKILL.md for me.
```

### MCP Server Configuration (`kadro mcp`)

5 fused tools (`render`, `inspect`, `patch`, `diff`, `catalog`) under **950 schema tokens** total:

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

<p align="center">
  <img src="assets/showcase/sequence-flow.png" alt="Kadro MCP Multi-Turn Session Lifecycle" width="100%" />
</p>

- **Agent Skill:** [`SKILL.md`](SKILL.md)
- **Setup Runbook:** [`docs/agent-setup.md`](docs/agent-setup.md)
- **Machine Index:** [`llms.txt`](llms.txt)
- **Constrained Decoding Grammar:** [`grammar/kadro.gbnf`](grammar/kadro.gbnf) (`kadro spec --gbnf`)

---

## 12 Handcrafted Themes & 10-Crate Architecture

<p align="center">
  <img src="assets/showcase/theme-gallery.png" alt="12 Curated Themes" width="100%" />
</p>

<p align="center">
  <img src="assets/showcase/engine-stack.png" alt="Kadro 10-Crate Pure-Rust Architecture" width="100%" />
</p>

---

## CLI Command Reference

| Command | Description |
|---|---|
| `kadro render <file>` | Render `.kdr`/`.json`/`.yaml`/`.mmd`/`.dot` with `--brand`, `--interactive`, `--svg`, `--png`, `--pdf`, `--html`, `--tsx`, `--tokens`, `--css-tokens` |
| `kadro eval` | Pipe `.kdr` from stdin or `-e "..."` directly to files or SVG stdout |
| `kadro fmt <files>` | Canonical 2-space `.kdr` formatter preserving comments & triple-quoted blocks (`--write`, `--check`) |
| `kadro themes <file>` | Render one scene side-by-side across chosen (or `all` 12) themes into a vector/PNG comparison grid |
| `kadro brand` | Scaffold a reusable `brand.json`, Tailwind v4 CSS tokens, and a live WCAG Brand Style Guide card |
| `kadro og` | Generate 1200×630 OpenGraph / social cards with KPI stats & vector QR codes in 1 command |
| `kadro chart <data>` | Plot single- or multi-series vector charts (`bar`/`line`/`area`/`donut`/`radar`/etc.) from CSV or JSON |
| `kadro md <file.md>` | Extract, render, lint, and idempotently embed ```` ```kadro ```` blocks directly inside Markdown docs |
| `kadro watch <path>` | Watch a file or directory and re-render on save (`--brand`, `--interactive`, `--once` for CI) |
| `kadro batch <dir>` | Render an entire folder of `.kdr`/`.mmd`/`.dot`/Scene IR `.json` files in one pass (`--brand`, `--interactive`, `--strict`) |
| `kadro lint <file>` | Run all 12 deterministic visual craftsmanship checks (`--fix`, `--strict`, `--json`) |
| `kadro inspect <file>` | Output exact bounding boxes, effective composited backgrounds, and WCAG ratios |
| `kadro diff <a> <b>` | Compute SSIM, MAE, changed-pixel heatmap PNG, and semantic layout shift diff |
| `kadro serve [file]` | Start embedded Live Studio 2.1 with hot-reload, Brand Accent picker, A11y toggle, visual diff, and exports |
| `kadro mcp [--http]` | Run ultra-lean 5-tool JSON-RPC 2.0 MCP server over stdio or Streamable HTTP |
| `kadro import <file>` | Convert Mermaid (`flowchart`/`sequence`/`erDiagram`/`state`) or Graphviz DOT (`.dot`) to themed `.kdr` |
| `kadro init [template]` | Scaffold a `.kdr` scene from 20 built-in templates |
| `kadro catalog` | Browse `themes` (12), `icons` (175 searchable), and `templates` (20) |
| `kadro spec` | Print compact DSL reference, `--gbnf` constrained-decoding grammar, or `--schema` JSON Schema |
| `kadro doctor` | Verify binary, embedded OFL fonts, catalog counts, and end-to-end SVG/PNG/PDF self-test |
| `kadro completions <sh>` | Generate zero-dep shell tab-completion scripts (`bash`, `zsh`, `fish`, `powershell`) |
| `kadro bench` | Run reproducible parse, layout, SVG, PNG, PDF, and compression benchmarks |

---

## License & Attribution

Licensed under the [MIT License](LICENSE).  
Bundles static OFL-1.1 fonts: **IBM Plex Sans** ([OFL](assets/fonts/OFL-IBMPlex.txt)) and **JetBrains Mono** ([OFL](assets/fonts/OFL-JetBrainsMono.txt)).
