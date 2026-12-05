---
name: kadro
description: Deterministic pure-Rust 2D vector design, Flexbox/Grid auto-layout, architecture diagram, chart, slide deck, and visual-lint engine for AI coding agents. Use when creating architecture diagrams, README banners, OG cards, dashboards, charts, UI mockups, code cards, comparison tables, or PDF decks without Chromium or Figma Desktop.
---

# Kadro Agent Skill

**Kadro** replaces hand-coded brittle SVGs, 450 MB headless Chromium/Puppeteer stacks, and GUI Figma bridges with a single pure-Rust engine (`kadro` CLI + 5-tool MCP server).

## When to Use Kadro

Use Kadro whenever you need to generate, verify, or diff visual artifacts:
- System architecture diagrams, ERDs, sequence/pipeline flows (with obstacle-avoiding orthogonal connectors)
- GitHub README hero banners, Open Graph (`1280x640`) social preview cards, changelog/release cards
- Publication-grade vector charts (`bar`, `hbar`, `line`, `area`, `donut`, `spark`, `radar`, `heatmap`)
- Developer & product visuals: `qr` vector QR codes, `callout` alert boxes, `timeline` roadmaps, `tree` repo directory explorers, `stat` KPI sparkline cards, `kanban` sprint boards, `steps` onboarding steppers, `quote` cards, 1-command `kadro og` social cards, and 1-command `kadro chart` CSV/JSON charts
- Multi-slide presentation decks or resumes exported to multi-page vector **PDF** or fullscreen keyboard presenter **HTML**
- Mobile/browser/terminal UI mockups and syntax-highlighted code cards
- Hand-drawn whiteboard sketches (`theme "sketch"` / `sketch=true`)
- Upgrading Mermaid (`flowchart`, `sequenceDiagram`, `erDiagram`, `stateDiagram-v2`) and Graphviz DOT (`.dot`) into themed diagrams (`kadro import`), formatting `.kdr` (`kadro fmt`), comparing scenes across themes (`kadro themes`), and Markdown fenced-block auto-embedding (`kadro md --write`)

## Recommended Workflow (1–2 Turns)

1. **Discover or start from a template** (saves tokens & ensures great layout hierarchy):
   - MCP: `catalog({ kind: "templates" })` or `catalog({ kind: "template", query: "architecture" })`
   - CLI: `kadro catalog templates` / `kadro init architecture --out arch.kdr`
2. **Author concise `.kdr` DSL** using Flexbox (`row`, `col`), CSS Grid (`grid cols=3`), reusable `component`s, and `#id` tags for connectors.
3. **Render + Verify + Auto-Fix in ONE call**:
   - MCP: `render({ source, session: "main", auto_fix: true, preview_png: true, out: { svg: "out.svg", png: "out.png" } })`
   - CLI: `kadro render scene.kdr --fix --strict --svg out.svg --png out.png`
4. **Iterate surgically** without resending the whole file:
   - MCP: `patch({ session: "main", op: "update_text", node_id: "title", value: "New Title" })`
   - MCP: `diff({ session: "main", snapshot: "v1", out_png: "diff.png" })`

## Golden Rules for Clean Visuals

- **Prefer auto-layout (`row`, `col`, `grid`) over manual `pos=x,y`** — zero overlap, exact TTF glyph wrapping.
- **Always run with `--fix` / `auto_fix: true`** — automatically solves WCAG 2.1 AA contrast (`>= 4.5:1`), expands clipped canvases, fixes cramped card padding, and reroutes colliding connectors.
- **Use `#id` tags on diagram nodes** (`card #api { ... }`) and connect with `connect #api -> #db label="SQL" style=orthogonal`.
- **Keep artboard padding >= 32px** and typography `>= 12px` body / `>= 24px` headings.
- **Choose cohesive themes**: `obsidian`, `linear`, `vercel`, `paper`, `blueprint`, `nord`, `catppuccin`, `solarized`, `terminal`, `editorial`, `glass`, `sketch`.
