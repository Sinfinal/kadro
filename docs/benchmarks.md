# Kadro Reproducible Benchmarks

All measurements below were collected directly via `kadro bench --iterations 15` using the `v1.8.0` release binary (`cargo build --release`) on Windows 11 (`x86_64-pc-windows-msvc`, Rust `opt-level = 3`, `lto = "thin"`).

Reproduce locally at any time:
```bash
kadro bench --iterations 15
kadro doctor
```

---

## Pipeline Latency & Token Economy (All 20 Built-In Templates)

| Template | Size | DSL Bytes | Generated SVG Bytes | DSL Compression | Parse | Taffy Layout | SVG Emit | 1× PNG (`resvg`) | Vector PDF |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `og-card` | 1280×640 | 1,630 | 9,510 | **5.8×** | 0.35 ms | 0.56 ms | 0.34 ms | 58.0 ms | 22.4 ms |
| `architecture` | 1280×720 | 3,069 | 17,348 | **5.7×** | 0.63 ms | 1.21 ms | 0.48 ms | 56.4 ms | 16.8 ms |
| `bento-grid` | 1280×760 | 2,259 | 14,676 | **6.5×** | 0.47 ms | 1.06 ms | 0.41 ms | 95.0 ms | 17.9 ms |
| `dashboard` | 1280×760 | 1,976 | 26,876 | **13.6×** | 0.57 ms | 0.69 ms | 0.53 ms | 79.4 ms | 22.1 ms |
| `pitch-deck` (3 slides) | 1280×720 | 2,870 | 3,291 *(p1)* | — | 0.52 ms | 1.22 ms | 0.09 ms | 34.6 ms | 25.1 ms |
| `sketch-whiteboard` | 1200×680 | 1,528 | 9,701 | **6.3×** | 0.32 ms | 0.52 ms | 0.28 ms | 30.8 ms | 10.0 ms |
| `mobile-ui` | 1200×760 | 2,017 | 9,927 | **4.9×** | 0.42 ms | 0.82 ms | 0.24 ms | 69.1 ms | 10.6 ms |
| `comparison-table` | 1200×620 | 1,030 | 11,175 | **10.8×** | 0.19 ms | 0.22 ms | 0.22 ms | 50.0 ms | 13.0 ms |
| `code-card` | 1100×620 | 789 | 10,120 | **12.8×** | 0.10 ms | 0.06 ms | 0.30 ms | 79.2 ms | 29.8 ms |
| `changelog-card` | 1200×675 | 1,740 | 7,145 | **4.1×** | 0.34 ms | 0.91 ms | 0.16 ms | 40.9 ms | 11.3 ms |
| `erd-schema` | 1200×680 | 2,167 | 10,512 | **4.9×** | 0.40 ms | 0.77 ms | 0.28 ms | 36.3 ms | 12.8 ms |
| `pricing` | 1200×680 | 1,861 | 10,346 | **5.6×** | 0.36 ms | 1.26 ms | 0.24 ms | 60.5 ms | 13.0 ms |
| `resume` (A4) | 794×1123 | 3,445 | 12,517 | **3.6×** | 1.08 ms | 3.33 ms | 0.55 ms | 102.7 ms | 40.2 ms |
| `roadmap` | 1280×720 | 1,730 | 44,690 | **25.8×** | 0.40 ms | 0.54 ms | 3.81 ms | 95.4 ms | 46.2 ms |
| `repo-overview` | 1280×760 | 1,948 | 19,672 | **10.1×** | 0.35 ms | 0.48 ms | 0.56 ms | 100.3 ms | 44.7 ms |
| `kanban-sprint` | 1280×720 | 1,596 | 14,407 | **9.0×** | 0.24 ms | 0.29 ms | 0.48 ms | 61.4 ms | 19.5 ms |
| `onboarding-flow` | 1280×680 | 1,660 | 41,847 | **25.2×** | 0.23 ms | 0.54 ms | 2.48 ms | 101.2 ms | 46.1 ms |
| `incident-postmortem` | 1280×760 | 2,353 | 20,472 | **8.7×** | 0.31 ms | 0.56 ms | 0.47 ms | 66.2 ms | 26.1 ms |
| `microservices-mesh` | 1280×720 | 3,215 | 21,453 | **6.7×** | 0.61 ms | 1.23 ms | 0.56 ms | 68.3 ms | 20.1 ms |
| `release-poster` | 1280×720 | 2,160 | 43,093 | **20.0×** | 0.97 ms | 2.25 ms | 7.13 ms | 247.7 ms | 137.3 ms |

- **Cold-start PNG (first frame, embedded OFL fonts loaded):** **53.2 ms**
- **Browser / Node.js WASM (`kadro-wasm`):** **17.37 ms** average warm parse + layout + lint + auto-fix + SVG across all 20 templates (`3.31 MiB` raw / `~1.2 MB` gzipped, zero JS glue, 0 lint errors across all 20 templates)
- **Self-contained release binary footprint:** **8.6 MB** (includes 5 embedded static OFL fonts — `1,142 KB` of IBM Plex Sans Regular/SemiBold/Bold + JetBrains Mono Regular/Bold — plus 175 vector icons, 12 themes + Custom Brand Kits, 20 templates, QR generator, Taffy layout solver, `resvg`/`tiny-skia` rasterizer, `svg2pdf` vector PDF engine, stdio + HTTP MCP server, and Live Studio 2.0)
- **MCP Tool Schema Budget:** **5 tools, < 950 estimated tokens total** (enforced by automated test in `crates/kadro-mcp/tests/mcp_tests.rs`).

---

## Key Architectural Optimizations

1. **O(1) Cached Embedded TTF Metrics:** Parsed `ttf-parser` faces and precomputed ASCII advance tables cut layout time from `131 ms` down to `0.06–3.33 ms` (**~74× speedup**).
2. **Pure-Vector 4-Layer Soft Shadows:** Replaces slow CPU `<feGaussianBlur>` filters with smooth 4-layer concentric vector shadow primitives — cutting PNG rasterization on shadowed bento/dashboard scenes by **23×–30×** while keeping PDF output 100% crisp vector.
3. **Embedded-First Lazy `fontdb`:** Loads embedded OFL fonts in < 2 ms without scanning OS font directories unless non-Latin/CJK/emoji codepoints are present.
