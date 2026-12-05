# AGENTS.md — Kadro Repository Guide

## Mission
**Kadro** is a pure-Rust headless 2D design, Flexbox/Grid auto-layout, diagram, chart, deterministic visual-lint, and multi-format export engine built for AI agents and developers.

## Architecture (9-Crate Workspace)
1. `crates/kadro-core` — Scene IR (`Document`, `Artboard`, `Node`, `Connector`), sRGB/HSL/WCAG 2.1 math, 12 curated themes, 125+ embedded vector icons, starter templates.
2. `crates/kadro-dsl` — Hand-written lexer & recursive-descent parser for `.kdr` (variables, arithmetic, color functions, components, bounded loops), JSON/YAML/Mermaid importers, GBNF grammar.
3. `crates/kadro-layout` — `taffy` 0.16 Flexbox/Grid layout engine, embedded OFL `ttf-parser` glyph width measurement & word wrapping, obstacle-avoiding orthogonal connector router, effective alpha-blended background tracking.
4. `crates/kadro-lint` — 12 deterministic visual craftsmanship rules + multi-pass auto-fixer.
5. `crates/kadro-render` — Strict SVG 1.1 emitter, 8-type vector chart engine, built-in syntax highlighter, seeded Excalidraw-style sketch generator, `resvg`/`tiny-skia` PNG rasterizer, `svg2pdf`/`pdf-writer` multi-page vector PDF writer, SSIM pixel + semantic layout diff engine.
6. `crates/kadro-export` — React + Tailwind v4 TSX, standalone interactive HTML viewer, W3C Design Tokens JSON, structured layout inspector.
7. `crates/kadro-mcp` — 5-tool JSON-RPC 2.0 MCP server (`render`, `inspect`, `patch`, `diff`, `catalog`) with transactional undo/redo/snapshots.
8. `crates/kadro-studio` — Embedded zero-dep live preview HTTP workbench.
9. `crates/kadro-cli` — Unified `kadro` binary.

## Invariants
- **Zero external runtime dependencies**: never shell out to Chromium, Node, Python, ImageMagick, or external font downloaders.
- **Strict SVG 1.1 compatibility**: emit hex colors + explicit `*-opacity` attributes (never `rgba()` inside SVG attributes) so `usvg`, `resvg`, `svg2pdf`, browsers, and Figma render identically.
- **Bounded evaluation**: loops cap at 1,000 iterations and component calls cap at depth 32 to prevent DoS on untrusted agent inputs.
- **Zero-token clean lint**: clean builds emit a single line (`LINT OK`).
- **Verify visually**: when modifying layout, themes, charts, or SVG rendering, render showcase PNGs and verify with `kadro lint --strict` and visual inspection.
