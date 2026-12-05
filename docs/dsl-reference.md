# Kadro DSL (`.kdr`) Reference

Kadro DSL is a compact, deterministic declarative language designed for **both human readability and AI agent token economy** (3×–6× fewer tokens than hand-written SVG or HTML/CSS).

---

## 1. Document Structure

```kdr
// 1. Optional global theme (supports inline Brand Kit overrides)
theme "obsidian" {
  accent = #6366f1
  radius = 14
}

// 2. Design tokens & variables
$accent = #6366f1
$surface = #141927

// 3. Reusable parameterized components
component metric($label, $value, $color = $accent) {
  card pad=18 gap=6 grow=1 {
    text $label size=13 color=#94a3b8
    text $value size=28 weight=700 color=$color
  }
}

// 4. One or more artboards (exported as separate SVG/PNGs or a multi-page PDF)
artboard "Overview" size=1280x640 pad=40 gap=24 backdrop=dots {
  row gap=16 {
    use metric("Cold Start", "9 ms", #10b981)
    use metric("Lint Rules", "12", #6366f1)
  }
}
```

> **Shorthand mode:** If you omit `artboard { ... }`, Kadro wraps top-level elements inside a default `1200x700` artboard automatically.

---

## 2. Built-In Functions & Expressions

| Function | Example | Output |
|---|---|---|
| `rgb(r, g, b)` | `rgb(99, 102, 241)` | Solid color |
| `rgba(r, g, b, a)` | `rgba(99, 102, 241, 0.2)` | Translucent color |
| `hsl(h, s, l)` | `hsl(239, 84%, 67%)` | Solid color |
| `alpha(c, a)` | `alpha($accent, 0.16)` | Adjust alpha (`0.0..1.0`) |
| `mix(c1, c2, t)` | `mix(#6366f1, #10b981, 0.5)` | Linear RGBA interpolation |
| `lighten(c, amt)` | `lighten($accent, 0.12)` | Increase HSL lightness |
| `darken(c, amt)` | `darken($accent, 0.12)` | Decrease HSL lightness |
| `contrast_text(bg)` | `contrast_text($accent)` | Auto-selects dark or light text with max WCAG contrast |
| `linear(angle, c1, c2, ...)` | `linear(135, #090b12, #1e1b4b)` | Multi-stop linear gradient paint |
| `radial(c1, c2, ...)` | `radial(#6366f1, #090b12)` | Radial gradient paint |

- **Arithmetic & string concatenation:** `$w = 400 + 20 * 2`, `"Slide " + $idx`
- **String interpolation:** `"Item $i: ${name}"`
- **Bounded loops:** `for $item in ["A", "B", "C"] { ... }` or `for $i, $item in [...] { ... }` (capped at 1,000 iterations)
- **Component slots:** use `slot` inside a `component` body to inject children passed to `use comp(...) { ... }`.

---

## 3. Elements

### Layout Containers
- `artboard "Name" size=1280x720 pad=40 gap=20 bg=... backdrop=dots|grid|blueprint|cross|radial_glow|paper|none sketch=false`
- `row` / `hstack` — Horizontal Flexbox container
- `col` / `vstack` — Vertical Flexbox container
- `grid cols=3 rows=2 gap=16` — CSS Grid container (children support `col_span=2`, `row_span=2`)
- `stack` / `zstack` — Layered overlay stack
- `card` — Elevated surface container (inherits theme surface, border, radius, default padding 16px, supports `accent_bar=#color`, `shadow=sm|md|lg|xl|glow`)
- `frame` — Generic Figma frame (`dir=row|col`, `clip=true`, `pos=x,y`)
- `window style=mac|terminal|browser|phone title="..." url="..."` — Crisp OS/device chrome frame
- `spacer`, `divider vertical=false`

### Typography & UI Widgets
- `text "Content" size=18 weight=700 color=#fff align=left|center|right leading=1.4 font=sans|mono|serif max_lines=3 italic=false underline=false uppercase=false`
- Heading shorthands: `h1 "..."`, `h2 "..."`, `h3 "..."`
- `badge "NEW" icon="sparkles" fill=... color=... size=12`
- `kbd "⌘K"`
- `icon "shield-check" size=24 color=#10b981 stroke=1.8` (175 built-in icons; run `kadro catalog icons`)
- `avatar "SF" size=36 color=#6366f1 status=#10b981`
- `progress value=78 max=100 label="Coverage" color=#10b981 ring=false`
- `qr "https://github.com/Sinfinal/kadro" size=104 color=#0f172a bg=#ffffff label="Scan"` — Pure-Rust vector QR code
- `callout type=info|tip|warning|danger|note title="Heads Up" text="..."` — Left-accent alert box container (also accepts child `{ ... }` blocks)
- `stat label="Latency" value="1.7 ms" delta="-74x" trend=[131, 40, 12, 1.7] color=#34d399 icon="zap"` — Unified KPI card with delta pill & inline trend sparkline

### Technical & Data Elements
- `code lang="rust" title="lib.rs" line_numbers=true highlight="2,4-6" size=13 { """...""" }`
- `tree title="kadro/" items=["crates/", "  kadro-core/ # Scene IR", "Cargo.toml # Workspace"]` — Vector repository file tree with nested guide lines & aligned comments
- `timeline dir=horizontal|vertical items=[{date:"v1.0", title:"Core", desc:"...", status:"done"}, {date:"v1.1", title:"Widgets", status:"active"}]` — Product release roadmap track
- `steps dir=horizontal|vertical active=2 items=[{title:"Install", desc:"..."}, {title:"Ship", desc:"..."}]` — Numbered onboarding / workflow stepper
- `kanban columns=[{title:"In Progress", color:#818cf8, cards:[{title:"Task", tag:"CLI", meta:"3 pts"}]}]` — Multi-column engineering sprint board
- `quote "Testimonial..." author="Elena" role="Staff Engineer" avatar="EV" color=#818cf8` — Editorial pull-quote card
- `table headers=["A","B"] rows=[["1","2"]] zebra=true compact=false`
- `chart type=bar|hbar|line|area|donut|spark|radar|heatmap title="..." labels=[...] values=[...] unit="ms" show_values=true show_grid=true show_legend=false`
  - Multi-series charts: `series=[{name:"v1", values:[10,20], color:#6366f1}, {name:"v2", values:[14,28], color:#10b981}]`

### Vector Shapes & Media
- `rect`, `circle`, `ellipse`, `polygon sides=6`, `star points=5 inner=0.45`, `line x1=0 y1=0 x2=100 y2=0`, `path d="M..." viewbox=24x24`
- `image src="logo.png" fit=cover|contain|fill radius=12`

### Smart Diagram Connectors
Tag any node with `#id` (`card #api { ... }`), then link them:
```kdr
connect #api -> #db label="SQL / TLS" style=orthogonal arrow=end color=#38bdf8
connect #users -> #orders label="1 : N" style=orthogonal arrow=crow
connect #client <-> #gateway label="WebSocket" style=curved dashed=true
```
- `style`: `orthogonal` (obstacle-avoiding Manhattan router with rounded corners), `curved` (cubic Bezier), `straight`, `elbow`, `sketch`
- `arrow`: `end`, `start`, `both`, `none`, `diamond`, `circle`, `crow`
- `from` / `to`: `auto`, `top`, `right`, `bottom`, `left`, `center`

---

## 4. Layout & Style Properties

| Category | Properties |
|---|---|
| Sizing | `w`/`width`, `h`/`height`, `size=WxH`, `min_w`, `min_h`, `max_w`, `max_h`, `aspect` |
| Spacing | `pad`/`padding` (`16`, `12,24`, or `t,r,b,l`), `margin`, `gap`, `row_gap`, `col_gap` |
| Flex/Grid | `dir`/`direction`, `justify` (`start\|center\|end\|between\|around\|evenly`), `align` (`start\|center\|end\|stretch\|baseline`), `align_self`, `grow`/`flex`, `shrink`, `wrap`, `col_span`, `row_span` |
| Positioning | `pos=x,y`, `x`, `y`, `right`, `bottom`, `clip=true`, `overlay=true` |
| Surface | `fill`/`bg`, `border`/`stroke`, `border_w`/`stroke_width`, `dash`, `radius`/`r`, `opacity`, `shadow` (`sm\|md\|lg\|xl\|glow`), `rotate`, `accent_bar`, `sketch` |
