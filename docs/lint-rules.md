# Deterministic Visual Craftsmanship Lint & Auto-Fix (`kadro lint`)

Unlike vision-LLM critique loops that cost thousands of tokens and behave non-deterministically, **Kadro Lint** inspects exact post-layout geometry, real embedded TTF glyph metrics, and alpha-composited WCAG 2.1 luminance in **< 0.5 ms** with zero ML weights.

On clean scenes, `kadro lint` emits a single line (`LINT OK (0 errors, 0 warnings)`) — **0 wasted agent tokens**.

---

## The 12 Rules

| # | Rule ID | Severity | What It Detects | Deterministic `--fix` Action |
|---|---|---|---|---|
| 1 | `TEXT_OVERFLOW` | `error` | Wrapped text exceeds allocated container width or height by `> 2.5px` | Expands constraining container / canvas bounds |
| 2 | `CANVAS_CLIP` | `error` | Non-overlay node extends past `[0..width, 0..height]` by `> 2px` | Cleanly expands artboard width/height to preserve margins |
| 3 | `SIBLING_OVERLAP` | `error` | Two non-overlay siblings intersect by `> 6 px²` outside a `stack` | Reports exact overlap area & node pair |
| 4 | `CONTRAST_FAIL` | `error` | WCAG 2.1 contrast ratio `< 4.5:1` (or `< 3.0:1` for large text) against alpha-composited effective background | Binary-searches HSL lightness preserving hue until exact WCAG AA compliance (`>= 4.5:1`) |
| 5 | `ARROW_COLLISION` | `warning` | Routed diagram connector crosses through an unrelated obstacle box | Upgrades connector to obstacle-avoiding `orthogonal` routing |
| 6 | `BROKEN_REF` | `error` | Connector targets unknown `#id` or `icon` uses unknown name | Emits Levenshtein `"Did you mean ...?"` icon suggestions |
| 7 | `FONT_TOO_SMALL` | `warning` | Body text `< 10px` or badge text `< 9px` | Bumps font size to legible `11px` |
| 8 | `CRAMPED_PADDING` | `warning` | Styled `card` explicitly sets padding `< 8px` around children | Expands card padding to `>= 12px` |
| 9 | `LOW_SAFE_MARGIN` | `info` | Content touches within `< 8px` of artboard edges | Recommends `pad >= 20` on artboard |
| 10 | `EMPTY_OR_ZERO_SIZE` | `warning` | Visible element collapsed to `<= 0.5px` width or height | Reports exact collapsed node ID |
| 11 | `VISUAL_DENSITY` | `info` | Canvas coverage `< 5%` (nearly empty artboard) | Suggests resizing canvas or scaling content |
| 12 | `NEAR_MISALIGNMENT` | `info` | Manually positioned (`pos=x,y`) siblings misaligned by `1.5–4.5px` | Suggests exact integer snap coordinate |

---

## Usage

```bash
# Audit and fail CI on errors
kadro lint architecture.kdr --strict

# Render with multi-pass deterministic auto-repair
kadro render draft.kdr --fix --strict --png verified.png

# Render visual debug overlay showing bounding boxes & red/amber lint tags
kadro render draft.kdr --debug --png debug-overlay.png
```
