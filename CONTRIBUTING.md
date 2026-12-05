# Contributing to Kadro

Thank you for your interest in contributing to **Kadro**!

## Workspace Architecture

Kadro is organized as a clean 9-crate Rust workspace:

| Crate | Responsibility |
|---|---|
| `kadro-core` | Scene IR, WCAG 2.1 color math, 12 curated themes, 125+ vector icons, starter templates |
| `kadro-dsl` | Hand-written lexer, recursive-descent parser, evaluator, Mermaid importer, GBNF grammar |
| `kadro-layout` | Taffy Flexbox/Grid layout solver, embedded TTF glyph measurement & word wrapping, obstacle-avoiding connector router |
| `kadro-lint` | 12 deterministic visual craftsmanship rules and multi-pass auto-fixer |
| `kadro-render` | SVG 1.1 emitter, 8-type vector chart engine, syntax highlighter, sketch renderer, `resvg` PNG rasterizer, multi-page vector PDF writer, SSIM pixel+layout diff engine |
| `kadro-export` | React + Tailwind v4 TSX, standalone HTML viewer, W3C Design Tokens JSON, layout inspector |
| `kadro-mcp` | Ultra-lean 5-tool JSON-RPC 2.0 MCP server with transactional session patching |
| `kadro-studio` | Embedded zero-dependency live studio HTTP server with hot reload & overlays |
| `kadro-cli` | Unified `kadro` binary |

## Local Development

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run --release -- bench
```

## Pull Request Checklist

1. Add unit or integration tests for new DSL syntax, layout behaviors, lint rules, or chart types.
2. Run `cargo test --workspace` and `cargo clippy --workspace --all-targets`.
3. For visual rendering changes, verify affected showcase renders using `kadro diff` and `kadro lint --strict`.
