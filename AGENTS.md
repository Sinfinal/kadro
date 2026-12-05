# AGENTS.md — Kadro Repository Guide

## Mission
**Kadro** is a pure-Rust headless 2D design, Flexbox/Grid auto-layout, diagram, chart, deterministic visual-lint, WASM playground, and multi-format export engine built for AI agents and developers.

## Architecture (10-Crate Workspace)
1. `crates/kadro-core` — Scene IR (`Document`, `Artboard`, `Node`, `Connector`), sRGB/HSL/WCAG 2.1 math, 12 curated themes + custom Brand Kit `ThemeOverrides`, 175 embedded vector icons, 20 starter templates.
2. `crates/kadro-dsl` — Hand-written lexer & recursive-descent parser for `.kdr` (variables, arithmetic, color functions, components, bounded loops), canonical formatter (`format_kdr`), JSON/YAML/Mermaid (4 kinds)/Graphviz DOT importers, GBNF grammar.
3. `crates/kadro-layout` — `taffy` 0.16 Flexbox/Grid layout engine, cached O(1) embedded OFL `ttf-parser` glyph width measurement & CJK kinsoku shori wrapping, obstacle-avoiding orthogonal connector router with global label pill de-overlapping, effective alpha-blended background tracking.
4. `crates/kadro-lint` — 12 deterministic visual craftsmanship rules + multi-pass auto-fixer.
5. `crates/kadro-render` — Strict SVG 1.1 emitter, 8-type vector chart engine, pure-Rust QR/callout/timeline/tree/stat/kanban/steps/quote widgets, built-in syntax highlighter, seeded Excalidraw-style sketch generator, WASM-safe semantic layout diff, optional `raster` feature (`resvg`/`tiny-skia` PNG, `svg2pdf`/`pdf-writer` multi-page vector PDF, SSIM pixel diff).
6. `crates/kadro-export` — React + Tailwind v4 TSX, Fullscreen Presenter standalone HTML viewer, W3C Design Tokens JSON, CSS & Tailwind v4 `@theme` tokens, structured layout/WCAG inspector.
7. `crates/kadro-mcp` — 5-tool JSON-RPC 2.0 MCP server (`render`, `inspect`, `patch`, `diff`, `catalog`) over stdio and Streamable HTTP (`--http`) with transactional undo/redo/snapshots.
8. `crates/kadro-studio` — Embedded zero-dep Live Studio 2.1 HTTP workbench (hot reload, pan/zoom, Theme Swatch Dots, live Brand Accent picker, A11y toggle, line-jump inspector, SSIM visual diff heatmap, Mermaid & DOT importers, DSL formatter).
9. `crates/kadro-wasm` — Zero-glue `wasm32-unknown-unknown` engine powering the live GitHub Pages Playground 2.0 (`web/index.html` → `https://sinfinal.github.io/kadro/`).
10. `crates/kadro-cli` — Unified `kadro` binary (`render`, `eval`, `fmt`, `themes`, `brand`, `og`, `chart`, `md`, `watch`, `batch`, `lint`, `inspect`, `diff`, `import`, `init`, `catalog`, `spec`, `serve`, `mcp`, `doctor`, `completions`, `bench`).

## Invariants
- **Zero external runtime dependencies**: never shell out to Chromium, Node, Python, ImageMagick, or external font downloaders.
- **Strict SVG 1.1 compatibility**: emit hex colors + explicit `*-opacity` attributes (never `rgba()` inside SVG attributes) so `usvg`, `resvg`, `svg2pdf`, browsers, and Figma render identically.
- **WASM parity**: `kadro-render --no-default-features` and `kadro-wasm` (`wasm32-unknown-unknown`) must always compile cleanly with zero OS/filesystem coupling.
- **Bounded evaluation**: loops cap at 1,000 iterations and component calls cap at depth 32 to prevent DoS on untrusted agent inputs.
- **Zero-token clean lint**: clean builds emit a single line (`LINT OK`).
- **Verify visually**: when modifying layout, themes, charts, or SVG rendering, render showcase PNGs and verify with `kadro lint --strict` and visual inspection.
