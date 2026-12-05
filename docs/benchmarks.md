# Kadro Reproducible Benchmarks

All measurements below were collected directly via `kadro bench --iterations 12` using the release binary (`cargo build --release`) on Windows 11 (`x86_64-pc-windows-msvc`, Rust 1.92.0, `opt-level = 3`, `lto = "thin"`).

Reproduce locally at any time:
```bash
cargo run --release -- bench --iterations 15
```

---

## Pipeline Latency & Token Economy (13 Built-In Templates)

| Template | Size | DSL Bytes | Generated SVG Bytes | DSL Compression | Parse | Taffy Layout | SVG Emit | 1× PNG (`resvg`) | Vector PDF |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `og-card` | 1280×640 | 1,630 | 8,599 | **5.3×** | 0.54 ms | 0.86 ms | 0.53 ms | 101.3 ms | 38.9 ms |
| `architecture` | 1280×720 | 3,069 | 15,616 | **5.1×** | 1.09 ms | 2.09 ms | 0.93 ms | 101.6 ms | 28.8 ms |
| `bento-grid` | 1280×760 | 2,259 | 12,873 | **5.7×** | 0.79 ms | 1.70 ms | 0.65 ms | 181.3 ms | 34.3 ms |
| `dashboard` | 1280×760 | 1,976 | 22,681 | **11.5×** | 1.08 ms | 1.33 ms | 1.05 ms | 150.3 ms | 40.1 ms |
| `pitch-deck` (3 slides) | 1280×720 | 2,870 | 2,723 *(p1)* | — | 0.95 ms | 2.16 ms | 0.17 ms | 66.0 ms | 45.1 ms |
| `sketch-whiteboard` | 1200×680 | 1,528 | 8,713 | **5.7×** | 0.48 ms | 0.80 ms | 0.49 ms | 55.5 ms | 17.7 ms |
| `mobile-ui` | 1200×760 | 2,017 | 8,365 | **4.1×** | 0.67 ms | 1.35 ms | 0.42 ms | 131.6 ms | 18.4 ms |
| `comparison-table` | 1200×620 | 1,030 | 8,477 | **8.2×** | 0.29 ms | 0.32 ms | 0.36 ms | 94.0 ms | 24.3 ms |
| `code-card` | 1100×620 | 789 | 9,338 | **11.8×** | 0.18 ms | 0.11 ms | 0.63 ms | 159.7 ms | 57.5 ms |
| `changelog-card` | 1200×675 | 1,740 | 6,151 | **3.5×** | 0.52 ms | 1.40 ms | 0.27 ms | 74.3 ms | 18.7 ms |
| `erd-schema` | 1200×680 | 2,167 | 9,329 | **4.3×** | 0.71 ms | 1.32 ms | 0.48 ms | 75.9 ms | 23.7 ms |
| `pricing` | 1200×680 | 1,861 | 8,571 | **4.6×** | 0.62 ms | 1.80 ms | 0.38 ms | 109.4 ms | 23.1 ms |
| `resume` (A4) | 794×1123 | 3,445 | 10,180 | **3.0×** | 0.95 ms | 2.67 ms | 0.43 ms | 108.5 ms | 40.2 ms |

- **Cold-start PNG (first frame, embedded OFL fonts loaded):** **113.8 ms**
- **Batch throughput (`kadro batch examples/ --png --svg --scale 1.5 --fix --strict`):** **10 full scenes (both SVG + 1.5× Retina PNG + visual lint) in 2.23 seconds** (~223 ms/scene)
- **Self-contained release binary footprint:** **~7.6 MB** (includes 5 embedded static OFL fonts: IBM Plex Sans Regular/SemiBold/Bold + JetBrains Mono Regular/Bold, 125+ vector icons, 12 themes, Taffy layout solver, `resvg`/`tiny-skia` rasterizer, `svg2pdf` vector PDF engine, MCP server, and embedded Live Studio)
- **MCP Tool Schema Budget:** **5 tools, < 950 estimated tokens total** (enforced by automated test in `crates/kadro-mcp/tests/mcp_tests.rs`).

---

## Key Architectural Optimizations

1. **O(1) Cached Embedded TTF Metrics:** Parsed `ttf-parser` faces and precomputed ASCII advance tables cut layout time from `131 ms` down to `0.11–2.67 ms` (**~74× speedup**).
2. **Pure-Vector 4-Layer Soft Shadows:** Replaces slow CPU `<feGaussianBlur>` filters with smooth 4-layer concentric vector shadow primitives — cutting PNG rasterization on shadowed bento/dashboard scenes by **23×–30×** while keeping PDF output 100% crisp vector.
3. **Embedded-First Lazy `fontdb`:** Loads embedded OFL fonts in < 2 ms without scanning OS font directories unless non-Latin/CJK/emoji codepoints are present.
