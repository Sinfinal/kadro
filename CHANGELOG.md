# Changelog

All notable changes to **Kadro** will be documented in this file.

## [2.1.1] - 2026-12-06

### Fixed
- **Smart Scene IR JSON Detection in `kadro batch` and `kadro watch`**: Directory scans now verify `.json` files match the Scene IR schema (`theme` + `artboards`) before rendering, cleanly skipping co-located Brand Kit JSONs (`brand-*.json`), `package.json`, or W3C Design Token files instead of failing with a parse error.
- **Full DSL Token Propagation for `--brand` & Playground Accent Overrides (`parse_auto_with_overrides`)**: External Brand Kit / `--theme` / Playground Brand Accent overrides are now injected before `.kdr` expression evaluation, so explicit `$accent`, `$surface`, `$muted`, `lighten($accent, ...)`, etc. inside scenes resolve against the active Brand Kit everywhere (CLI, Live Studio 2.1, and WASM Playground).

### Added
- **`--brand <brand.json>` & `--interactive` for `kadro batch`, `kadro watch`, and `action.yml`**: Teams can now batch-render or continuously watch an entire diagrams directory with a single shared Brand Kit and accessible/interactive SVG output — both locally and via the reusable GitHub Action (`Sinfinal/kadro@v2.1.1`).
- **Shell Completions `--base` Theme Support**: `kadro completions` (`bash`, `zsh`, `powershell`) now tab-completes all 12 built-in themes after `kadro brand --base`.

## [2.1.0] - 2026-12-06

### Added
- **1-Command Brand Kit & Style-Guide Generator (`kadro brand`)**: Scaffolds a reusable `brand.json`, exports `:root` + Tailwind v4 `@theme` CSS tokens (`--css`), and renders a publication-grade WCAG 2.1 Brand Style Guide swatch card (`--preview` / `--svg`) with exact contrast ratios and live semantic badge previews.
- **Local Live Studio 2.1 Parity Overhaul (`crates/kadro-studio`)**: Upgraded `kadro serve` HTML UI & APIs to full parity with Playground 2.0 — clean single-row header, quick Theme Swatch Dots, live Brand Accent color picker (`brand_accent`), `A11y` interactive SVG toggle (`interactive`), 1-click `Format` button (`/api/format`), unified Mermaid + Graphviz DOT import modal (`/api/import/mermaid` & `/api/import/dot`), compact `Export ▾` menu, and built-in SSIM visual diff heatmap overlay.

### Improved
- **Single-Row Canvas Toolbar at 1440×900 (`web/index.html`)**: Tightened artboard tab truncation (`max-width: 152px`) and theme swatch sizing (`11px`) so both `<header>` and `.canvas-bar` remain cleanly on a single row at 1440×900 even with Brand Accent reset active.

## [2.0.0] - 2026-12-06

### Added
- **Custom Brand Kits & Theme Inheritance (`theme "obsidian" { ... }` & `--brand brand.json`)**:
  - Override any theme token inline in `.kdr` (`accent`, `accent_alt`, `canvas_bg`, `surface`, `border`, `text_primary`, `text_muted`, `success`, `warning`, `danger`, `code_bg`, `radius`, `dark`) or share a reusable Brand Kit / W3C Design Tokens JSON file across CI via `--brand brand.json`.
  - Brand overrides automatically derive harmonious `accent_alt` / `surface_alt` / `border_strong` tones and propagate through `$accent` DSL tokens, charts, badges, 12 lint rules, CSS/Tailwind v4 `@theme` exports, and W3C Design Tokens JSON.
- **16 New DevOps, SRE, Brand & AI Vector Icons (175 Built-In Vector Icons Total)**: Added `trophy`, `megaphone`, `kanban`, `repeat`, `cloud-upload`, `cloud-download`, `file-json`, `binary`, `circuit`, `scale`, `milestone`, `siren`, `heart-pulse`, `qr-code`, `folder-tree`, and `swatch`.
- **Playground 2.0 Live Brand Accent Picker, `A11y` Interactive Mode & Markdown Fence Copy (`web/index.html`, `crates/kadro-wasm`)**:
  - Live client-side color swatch picker re-skins any template in 2 ms WASM (`brand_accent` request field).
  - Toggleable `A11y` interactive SVG preview/export (`interactive: true`) + 1-click **Copy Markdown Fence** (` ```kadro `) inside the Export menu.
- **Schema & Grammar Sync**: Added `theme_overrides` to `schema/kadro-scene.schema.json` and optional theme override block to `grammar/kadro.gbnf`.

## [1.9.0] - 2026-12-06

### Added
- **Accessible & Interactive SVG Mode (`--interactive` / `SvgOptions::interactive`)**: Emits W3C ARIA `role="img"` + `<title>`/`<desc>` accessibility tags, zero-JS pure-CSS hover highlight states, and native per-element `<title>` hover tooltips across cards, stats, badges, callouts, QR codes, charts, tables, code blocks, windows, timelines, steppers, Kanban boards, and quotes — automatically enabled in `--html` Slide Presenter exports while remaining 100% strict SVG 1.1 (zero `rgba()`) and `resvg`/`svg2pdf` compatible.
- **Zero-Dependency Shell Completions (`kadro completions bash|zsh|fish|powershell`)**: Dynamically generates tab-completion scripts for all 21 subcommands, all 12 built-in themes, and all 20 starter templates with zero extra Cargo dependencies.
- **Executable Rust Library Doc-Tests & `Node::text` Ergonomics**: Added crate-level rustdoc guides and executable doc-tests across `kadro-core`, `kadro-dsl`, `kadro-layout`, `kadro-lint`, `kadro-render`, `kadro-export`, and `kadro-wasm`, guarded by `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` in CI.

### Improved
- **Updated Hero & 10-Crate Architecture Showcase Visuals**: Refreshed `examples/readme-hero.kdr` / `assets/showcase/readme-hero.png` and `examples/engine-stack.kdr` / `assets/showcase/engine-stack.png` to reflect the 10-crate workspace (including `kadro-wasm`), 20 templates, 159 icons, and measured `v1.8+` benchmarks.
- **Full Examples Formatting & Repository Integrity Audit**: Canonically formatted all 17 `.kdr` files in `examples/` (`kadro fmt examples/ --check` green), verified all 21 example files (`.kdr`/`.mmd`/`.dot`) batch-render to SVG + PNG with `--fix --strict` (0 errors), validated `scripts/install.ps1` AST, all 5 JSON configs/schemas, and all 68 relative links across 11 Markdown docs.

## [1.8.0] - 2026-12-06

### Added
- **Runtime Self-Diagnostics (`kadro doctor`)**: Verifies executable footprint, all 5 embedded OFL font faces (`1,142 KB`), catalog counts (12 themes, 159 icons, 20 templates, 12 lint rules), and executes a live parse → layout → lint → SVG 1.1 → PNG → Vector PDF end-to-end self-test with `--json` output.
- **3 New Starter Templates (`incident-postmortem`, `microservices-mesh`, `release-poster` — 20 Built-In Templates Total)**:
  - `incident-postmortem`: SRE incident report with severity callout, 4 MTTR/impact KPI sparklines, timeline progression, and syntax-highlighted git `diff` root-cause fix.
  - `microservices-mesh`: Zero-edge-crossing multi-AZ cloud topology on the `blueprint` CAD grid.
  - `release-poster`: Launch announcement poster with 3-column feature cards, numbered upgrade stepper, install snippet, and scannable QR code.

### Improved
- **Graphviz DOT Connector Breathing Room**: Widened horizontal labeled edge corridor minimum gap (`98–160px`) so DOT edge pills sit cleanly centered without grazing neighboring cards.
- **Playground 2.0 Single-Row Canvas Bar**: Truncates overly long artboard tab titles cleanly (`max-width: 210px; text-overflow: ellipsis`) so canvas controls stay on one crisp line.
- **Complete Docs & Benchmarks Sync**: Refreshed `docs/benchmarks.md` across all 20 templates (53.2 ms cold-start PNG, 0.46–2.4 ms parse+layout+SVG), synced `grammar/kadro.gbnf` & `KADRO_DSL_SPEC` for all 28 elements, and updated `docs/agent-setup.md`, `docs/dsl-reference.md`, and `docs/mcp-guide.md`.

## [1.7.0] - 2026-12-06

### Added
- **Canonical `.kdr` DSL Formatter (`kadro fmt` & WASM `op: "format"`)**: Deterministic, comment-preserving 2-space formatter (`crates/kadro-dsl/src/fmt.rs`) that preserves `//` line comments, `/* ... */` block comments, and raw triple-quoted `"""..."""` code blocks untouched, with `--write` and CI-friendly `--check` exit codes.
- **Multi-Theme Visual Contact Sheet Generator (`kadro themes`)**: Renders any scene side-by-side across chosen built-in themes (`obsidian,paper,blueprint,sketch`, `dark`, `light`, or `all` 12 themes) into a single ID-isolated strict SVG 1.1 or Retina PNG comparison grid with per-tile WCAG auto-fix and lint badges.
- **Playground 2.0 & Pure-Rust WASM Expansions (`crates/kadro-wasm`, `web/index.html`)**:
  - Unlocked `diff_layouts` without the `raster` feature so live **Semantic Layout Diff (`Pin Diff`)** runs 100% client-side in WebAssembly.
  - Added unified **Mermaid + Graphviz DOT** tabbed importer modal (`op: "import_dot"`), 1-click **Format (`Alt+Shift+F`)**, **Download Slide Presenter HTML** (`op: "export_html"`), quick **Theme Swatch Dots**, compact **Export ▾** dropdown menu, and keyboard shortcuts (`Ctrl+S`, `Alt+Shift+F`, `Ctrl+0`).
  - Redesigned top header & canvas toolbar to eliminate desktop/narrow header wrap/clipping and increase default canvas viewport scale.
- **Local Studio Parity Endpoints**: Added `POST /api/import/dot` and `POST /api/format` to `kadro-studio`.

### Fixed
- **Windows Debug Stack Usage in `kadro-cli`**: Boxed large subcommand argument structs and isolated `#[inline(never)]` command handlers so Windows debug builds stay well within the 1 MB default stack.
- **Undirected Graphviz DOT Auto-Detection**: `parse_auto` and `kadro import --from auto` now distinguish undirected Graphviz `graph Name { ... }` from Mermaid `graph LR`.

## [1.6.0] - 2026-12-06

### Added
- **Graphviz DOT Importer (`kadro import --from dot` / auto-detect `.dot`)**: Converts Graphviz `digraph`/`graph` definitions (including `rankdir`, multi-line labels, edge chains, and dashed styles) into clean themed Kadro `.kdr` diagrams.
- **1-Command CSV / JSON Data-to-Chart CLI (`kadro chart`)**: Render single- or multi-series publication-grade vector charts (`bar`, `hbar`, `line`, `area`, `donut`, `spark`, `radar`, `heatmap`) directly from `.csv` or `.json` files (or stdin) with zero Python or Matplotlib.
- **Official Scene IR JSON Schema (`schema/kadro-scene.schema.json` + `kadro spec --schema`)**: Draft 2020-12 JSON Schema for validating JSON/YAML Kadro documents and structured LLM outputs.

### Improved
- **Chart Y-Axis Scaling & Dense Bar Labels**: Upgraded `nice_max` with intermediate `3`, `4`, `6`, `8` tick ceilings so charts fill 75–92% of the plot vertically, and smartly compacted dense multi-series bar value labels to eliminate label grazing.

## [1.5.0] - 2026-12-06

### Added
- **Markdown Fenced Diagram Auto-Embedder (`kadro md`)**: Scans any Markdown file for ```` ```kadro ```` / ```` ```kdr ```` fenced blocks (with `id=...` and `theme=...` metadata), renders verified SVG/PNG assets, enforces `--strict` visual lint, and idempotently inserts or updates `<!-- kadro:start id=... -->` image embeds when `--write` is enabled.
- **VS Code / Cursor / Windsurf / Antigravity Extension (`editors/vscode-kadro/`)**: Complete TextMate syntax highlighting grammar (`syntaxes/kadro.tmLanguage.json`), bracket/comment configuration, and 14 `.kdr` productivity snippets (`snippets/kadro.json`).

## [1.4.0] - 2026-12-06

### Added
- **3 New Product & Editorial Widgets**:
  - `kanban`: Multi-column engineering Kanban / sprint board with colored headers, count badges, priority accent bars, tags, and meta labels.
  - `steps`: Numbered horizontal or vertical process stepper / onboarding flow with completed checkmarks and active highlight halo.
  - `quote`: Editorial pull-quote / testimonial card with decorative opening quote glyph, attribution, role, and gradient avatar.
- **Reusable GitHub Action (`action.yml`)**: Drop `uses: Sinfinal/kadro@v1.4.0` into any CI pipeline to render `.kdr`/`.mmd` diagrams and gate PRs with `--strict` visual lint.
- **1-Line SHA256-Verified Installers (`scripts/install.sh` & `scripts/install.ps1`)**: Zero-Rust installation for Linux, macOS (arm64 & x86_64), and Windows with automatic `SHA256SUMS.txt` verification.
- **Headless Live File Watcher (`kadro watch`)**: Polls file/directory mtimes and incrementally re-renders modified `.kdr`/`.mmd` files to SVG/PNG/PDF/HTML on save (`--once` for CI).
- **Fullscreen Slide Presenter Mode (`--html`)**: Standalone HTML exports now include auto-fit viewport scaling, fullscreen presentation mode (`F`), slide overview grid (`G`), progress bar, and full keyboard slide controls (`←`/`→`/`Space`/`Home`/`End`).
- **2 New Built-in Templates (`kanban-sprint`, `onboarding-flow`)**: Expanding built-in templates to 17.

## [1.3.0] - 2026-12-06

### Added
- **Streamable HTTP MCP Transport (`kadro mcp --http 127.0.0.1:7755`)**: Zero-new-dependency JSON-RPC 2.0 HTTP endpoint (`POST /mcp` single + batch requests, `GET /health`, CORS preflight) alongside stdio MCP, plus `out.css_tokens` export inside `render`.
- **First-Class CJK Typography & Kinsoku Shori Wrapping**: Upgraded font fallback stacks with `'PingFang SC'`, `'Microsoft YaHei'`, `'Noto Sans CJK SC'`, and `'Hiragino Sans'`, implemented CJK forbidden line-start punctuation binding (`，`, `。`, `、`, `；`, `：`, etc.), and added a bilingual Chinese showcase (`examples/zh-cn-architecture.kdr` / `assets/showcase/zh-cn-architecture.png`).
- **Comprehensive Hardening Test Suite (57 workspace tests)**:
  - Adversarial DSL parser tests + 300-iteration deterministic mutation fuzzer confirming zero panics.
  - 300-node CSS Grid stress benchmark, CJK kinsoku wrapping tests, self-loop & 7-arrowhead connector routing tests.
  - Automated verification of all 12 visual lint rules, all 15 built-in templates, and WCAG contrast convergence across 12 themes × 10 adversarial colors.
  - Chart NaN/Inf sanitization hardening, XML/XSS escaping audit across all widgets, CJK PNG rendering verification, MCP multi-session isolation & HTTP batch tests, and CLI strict-failure/batch tests.

## [1.2.0] - 2026-12-06

### Added
- **Pure-Rust WebAssembly Engine (`crates/kadro-wasm`)**: Compiles Kadro's DSL parser, Taffy Flexbox/Grid solver, embedded OFL font metrics, 12 visual-lint rules + auto-fixer, SVG/chart/QR/timeline/tree renderer, Mermaid importer, and React TSX / CSS / W3C token exporters into a standalone zero-glue `wasm32-unknown-unknown` binary with zero `wasm-bindgen` or server dependencies.
- **Zero-Install Live Interactive Web Playground (`web/index.html` → GitHub Pages)**: Instant client-side Rust WASM rendering in the browser with all 15 templates, 12 themes, 159 searchable vector icons, Auto-Fix/Bounds/Lint overlays, click-to-jump-to-DSL-line node inspector, Mermaid importer modal, URL `#kdr=` sharing, client-side Retina 2× PNG download, SVG/TSX/CSS-token export, and automatic deployment via `.github/workflows/pages.yml`.
- **WASM CI Verification**: Added `wasm32-unknown-unknown` build and Node.js WebAssembly end-to-end execution verification to `.github/workflows/ci.yml`.

## [1.1.0] - 2026-12-06

### Added
- **5 New Pure-Rust Vector Widgets**:
  - `qr`: Crisp pure-Rust vector QR code (`qrcode`) with rounded modules, quiet zone, custom colors, and optional caption label.
  - `callout`: GitHub/Mintlify-style left-accent alert box (`info`, `tip`, `warning`, `danger`, `note`) with semantic icons and automatic WCAG-safe header contrast.
  - `timeline`: Horizontal and vertical release roadmap / milestone track with glowing active halo, completed checkmarks, and auto-wrapped cards.
  - `tree`: Developer repository file/directory tree card with nested elbow guide lines, extension-coded vector icons, and aligned inline `# comment` annotations.
  - `stat`: Unified KPI metric card with uppercase label, auto-scaled value, color-coded delta pill, and optional bottom gradient sparkline.
- **Universal Mermaid Importer Expansion**: Added native `erDiagram` (typed entity tables, PK/FK badges, crow's-foot connectors) and `stateDiagram-v2` (ranked state machines with start/end indicators) alongside `flowchart`, `graph`, and `sequenceDiagram`.
- **1-Command OpenGraph Generator (`kadro og`)**: Generate publication-ready 1200×630 social preview cards with KPI stats and QR codes in one CLI command (`--emit-kdr` to customize).
- **CSS & Tailwind v4 Design Token Exporter (`--css-tokens`)**: Exports `:root { --kadro-... }` custom properties plus Tailwind CSS v4 `@theme` blocks.
- **Live Studio 2.0 (`kadro serve`)**: Added Ctrl+scroll zoom & drag-pan, click-node-to-jump-to-DSL-line inspector, built-in **Visual Diff mode** (`POST /api/diff` SSIM + heatmap PNG vs pinned baseline), Mermaid import modal (`POST /api/import/mermaid`), live DSL-to-SVG compression ratio pill, and HTTP dispatcher tests.
- **2 New Built-in Templates (`roadmap`, `repo-overview`)**: Expanding built-in templates to 15.
- **WASM-Ready Feature Gating**: `kadro-render` now supports `--no-default-features` (pure vector SVG + charts + QR with zero raster/OS deps).

### Fixed
- **Connector Label Pill De-Overlapping**: Added multi-segment candidate scoring + global label pill de-overlap pass in `kadro-layout::router` so forked orthogonal connectors never produce colliding edge labels.
- **Trailing Commas in DSL**: Parser now gracefully accepts trailing commas in multi-line lists, maps, and function/component calls.
- **macOS Intel Release Pipeline**: Switched `x86_64-apple-darwin` release builds to cross-compile cleanly on `macos-latest` and upgraded GitHub Actions to Node 24 versions.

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
