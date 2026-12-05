# Kadro Reproducible Benchmarks

All measurements below were collected directly via `kadro bench --iterations 12` using the release binary (`cargo build --release`) on Windows 11 (`x86_64-pc-windows-msvc`, Rust 1.92.0, `opt-level = 3`, `lto = "thin"`).

Reproduce locally at any time:
```bash
cargo run --release -- bench --iterations 15
```

---

## Pipeline Latency & Token Economy (15 Built-In Templates)

| Template | Size | DSL Bytes | Generated SVG Bytes | DSL Compression | Parse | Taffy Layout | SVG Emit | 1× PNG (`resvg`) | Vector PDF |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `og-card` | 1280×640 | 1,630 | 9,510 | **5.8×** | 0.65 ms | 0.98 ms | 0.60 ms | 107.5 ms | 38.8 ms |
| `architecture` | 1280×720 | 3,069 | 17,348 | **5.7×** | 1.21 ms | 2.36 ms | 0.95 ms | 105.0 ms | 32.4 ms |
| `bento-grid` | 1280×760 | 2,259 | 14,676 | **6.5×** | 0.75 ms | 1.80 ms | 0.70 ms | 188.2 ms | 35.0 ms |
| `dashboard` | 1280×760 | 1,976 | 26,880 | **13.6×** | 1.06 ms | 1.31 ms | 1.09 ms | 151.1 ms | 39.2 ms |
| `pitch-deck` (3 slides) | 1280×720 | 2,870 | 3,291 *(p1)* | — | 0.87 ms | 2.05 ms | 0.17 ms | 67.3 ms | 47.5 ms |
| `sketch-whiteboard` | 1200×680 | 1,528 | 9,701 | **6.3×** | 0.50 ms | 0.85 ms | 0.52 ms | 55.6 ms | 18.6 ms |
| `mobile-ui` | 1200×760 | 2,017 | 9,927 | **4.9×** | 0.90 ms | 1.72 ms | 0.45 ms | 149.0 ms | 21.5 ms |
| `comparison-table` | 1200×620 | 1,030 | 11,175 | **10.8×** | 0.45 ms | 0.42 ms | 0.52 ms | 116.2 ms | 30.5 ms |
| `code-card` | 1100×620 | 789 | 10,120 | **12.8×** | 0.22 ms | 0.14 ms | 0.80 ms | 224.4 ms | 83.2 ms |
| `changelog-card` | 1200×675 | 1,740 | 7,145 | **4.1×** | 0.81 ms | 2.02 ms | 0.40 ms | 97.2 ms | 26.2 ms |
| `erd-schema` | 1200×680 | 2,167 | 10,512 | **4.9×** | 1.06 ms | 2.02 ms | 0.72 ms | 106.2 ms | 34.7 ms |
| `pricing` | 1200×680 | 1,861 | 10,346 | **5.6×** | 1.00 ms | 3.13 ms | 0.55 ms | 149.1 ms | 33.8 ms |
| `resume` (A4) | 794×1123 | 3,445 | 12,517 | **3.6×** | 1.21 ms | 3.33 ms | 0.55 ms | 130.6 ms | 51.8 ms |
| `roadmap` | 1280×720 | 1,730 | 44,690 | **25.8×** | 0.47 ms | 0.62 ms | 4.69 ms | 110.8 ms | 58.8 ms |
| `repo-overview` | 1280×760 | 1,948 | 19,672 | **10.1×** | 0.42 ms | 0.56 ms | 0.64 ms | 116.8 ms | 53.3 ms |

- **Cold-start PNG (first frame, embedded OFL fonts loaded):** **121.4 ms**
- **Browser / Node.js WASM (`kadro-wasm`):** **10.55 ms** average warm parse + layout + lint + auto-fix + SVG across all 15 templates (`3.10 MB` raw / `~1.1 MB` gzipped, zero JS glue)
- **Self-contained release binary footprint:** **~8.0 MB** (includes 5 embedded static OFL fonts: IBM Plex Sans Regular/SemiBold/Bold + JetBrains Mono Regular/Bold, 159 vector icons, 12 themes, 15 templates, QR generator, Taffy layout solver, `resvg`/`tiny-skia` rasterizer, `svg2pdf` vector PDF engine, stdio + HTTP MCP server, and Live Studio 2.0)
- **MCP Tool Schema Budget:** **5 tools, < 950 estimated tokens total** (enforced by automated test in `crates/kadro-mcp/tests/mcp_tests.rs`).

---

## Key Architectural Optimizations

1. **O(1) Cached Embedded TTF Metrics:** Parsed `ttf-parser` faces and precomputed ASCII advance tables cut layout time from `131 ms` down to `0.11–2.67 ms` (**~74× speedup**).
2. **Pure-Vector 4-Layer Soft Shadows:** Replaces slow CPU `<feGaussianBlur>` filters with smooth 4-layer concentric vector shadow primitives — cutting PNG rasterization on shadowed bento/dashboard scenes by **23×–30×** while keeping PDF output 100% crisp vector.
3. **Embedded-First Lazy `fontdb`:** Loads embedded OFL fonts in < 2 ms without scanning OS font directories unless non-Latin/CJK/emoji codepoints are present.
