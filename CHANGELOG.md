# Changelog

All notable changes to **Kadro** will be documented in this file.

## [1.0.0] - 2026-12-06

### Added
- **Kadro DSL (`.kdr`)**: Compact declarative design language with variables, color math functions (`alpha`, `mix`, `lighten`, `darken`, `contrast_text`, `linear`, `radial`), reusable parameterized `component`s with child `slot`s, bounded `for` loops, multi-artboard documents, JSON/YAML input, Mermaid `flowchart` importer, and GBNF constrained-decoding grammar.
- **Taffy Flexbox & Grid Layout Kernel**: Full CSS Flexbox + `minmax(0, 1fr)` CSS Grid solver paired with cached `ttf-parser` O(1) ASCII glyph metrics and embedded OFL static fonts (`IBM Plex Sans` + `JetBrains Mono`) with lazy system font fallback for CJK/Unicode.
- **Smart Obstacle-Avoiding Connector Router**: Directional anchor inference (`Bottom->Top`, `Right->Left`, etc.), Manhattan obstacle-avoiding corridor routing with rounded corners, curved Beziers, Excalidraw-style hand-drawn sketch connectors, arrowheads, diamonds, circles, and ERD crow's feet.
- **12 Deterministic Visual Craftsmanship Lint Rules + Multi-Pass Auto-Fixer**: Detects and repairs WCAG 2.1 AA/AAA contrast failures, canvas clipping, text overflow, sibling overlap, arrow-node collisions, tiny illegible fonts, cramped card padding, broken icon/node references, safe margins, and alignment jitter.
- **Pure-Rust Vector, Raster & PDF Backends**:
  - Clean strict SVG 1.1 emitter with 4-layer pure-vector soft shadows (zero Gaussian blur lag), 12 curated themes, 125+ Lucide-style vector icons, syntax-highlighted code blocks (Rust, TS/JS, Python, Go, Bash, SQL, KDR, diff), OS/device chrome frames (`mac`, `terminal`, `browser`, `phone`), styled tables, and 8 pure-vector chart types (`bar`, `hbar`, `line`, `area`, `donut`, `spark`, `radar`, `heatmap`).
  - Retina PNG rasterization (`resvg` + `tiny-skia`) at 1×/2×/3× scale with zero Chromium.
  - Multi-page Vector PDF export (`svg2pdf` + `pdf-writer`) with unique object renumbering.
  - SSIM + MAE + changed-pixel heatmap PNG + semantic layout shift diff engine (`kadro diff`).
- **Code & Design Token Exporters**: React + Tailwind v4 TSX, standalone interactive HTML viewer, W3C Design Tokens Community Group JSON, and full geometry + WCAG inspection reports.
- **Ultra-Lean 5-Tool MCP Server (`kadro mcp`)**: JSON-RPC 2.0 stdio server under ~950 schema tokens (`render`, `inspect`, `patch`, `diff`, `catalog`) with stateful transactional undo/redo/snapshots and MCP resources.
- **Embedded Live Studio (`kadro serve`)**: Local HTTP workbench with live `.kdr` editor, file hot-reload, theme/template switcher, auto-fix/bounds/lint overlays, interactive node inspector, and one-click SVG/PNG/PDF/TSX downloads.
