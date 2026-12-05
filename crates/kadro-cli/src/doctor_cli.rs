//! Self-diagnostic & runtime environment verification (`kadro doctor`).

use kadro_core::*;
use kadro_dsl::parse_auto;
use kadro_layout::{embedded_font_blobs, solve_document};
use kadro_lint::lint_layout;
use kadro_render::{SvgOptions, render_artboard_png, render_artboard_svg, render_document_pdf};
use std::process::ExitCode;
use std::time::Instant;

const PROBE_DSL: &str = r#"theme "obsidian"
artboard "Doctor Probe" size=640x320 pad=28 gap=14 backdrop=dots {
  badge "DIAGNOSTIC" icon="shield-check" color=#34d399
  text "Kadro Pure-Rust Self-Test" size=24 weight=700
  row gap=12 {
    card #a pad=14 grow=1 border=#6366f1 { text "Layout + Lint" size=14 weight=600 }
    card #b pad=14 grow=1 border=#10b981 { text "SVG + PNG + PDF" size=14 weight=600 }
  }
  connect #a -> #b style=orthogonal color=#38bdf8 label="OK"
}
"#;

pub fn run_doctor(json_out: bool) -> Result<ExitCode> {
    let exe_path = std::env::current_exe().ok();
    let binary_bytes = exe_path
        .as_ref()
        .and_then(|p| std::fs::metadata(p).ok())
        .map(|m| m.len())
        .unwrap_or(0);

    let font_blobs = embedded_font_blobs();
    let font_bytes: usize = font_blobs.iter().map(|b| b.len()).sum();

    let t0 = Instant::now();
    let doc = parse_auto(PROBE_DSL, Some("kdr"))?;
    let parse_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t1 = Instant::now();
    let layout = solve_document(&doc)?;
    let layout_ms = t1.elapsed().as_secs_f64() * 1000.0;

    let t2 = Instant::now();
    let lint = lint_layout(&layout);
    let lint_ms = t2.elapsed().as_secs_f64() * 1000.0;

    let t3 = Instant::now();
    let svg = render_artboard_svg(&layout.artboards[0], &SvgOptions::default());
    let svg_ms = t3.elapsed().as_secs_f64() * 1000.0;
    let svg_strict_ok = svg.starts_with("<svg ") && !svg.contains("rgba(");

    let t4 = Instant::now();
    let png = render_artboard_png(&layout.artboards[0], 1.0, &SvgOptions::default(), None)?;
    let png_ms = t4.elapsed().as_secs_f64() * 1000.0;
    let png_ok = png.starts_with(&[137, 80, 78, 71]);

    let t5 = Instant::now();
    let pdf = render_document_pdf(&layout, &SvgOptions::default(), None)?;
    let pdf_ms = t5.elapsed().as_secs_f64() * 1000.0;
    let pdf_ok = pdf.starts_with(b"%PDF-");

    let all_ok = font_blobs.len() == 5 && lint.passed && svg_strict_ok && png_ok && pdf_ok;

    if json_out {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "ok": all_ok,
                "version": env!("CARGO_PKG_VERSION"),
                "target": format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS),
                "binary_path": exe_path.as_ref().map(|p| p.display().to_string()),
                "binary_mb": ((binary_bytes as f64 / (1024.0 * 1024.0)) * 100.0).round() / 100.0,
                "embedded_fonts": {
                    "count": font_blobs.len(),
                    "total_kb": (font_bytes as f64 / 1024.0).round(),
                },
                "catalog": {
                    "themes": Theme::all().len(),
                    "icons": ICONS.len(),
                    "templates": TEMPLATES.len(),
                    "lint_rules": 12,
                },
                "self_test": {
                    "parse_ms": (parse_ms * 100.0).round() / 100.0,
                    "layout_ms": (layout_ms * 100.0).round() / 100.0,
                    "lint_ms": (lint_ms * 100.0).round() / 100.0,
                    "svg_ms": (svg_ms * 100.0).round() / 100.0,
                    "png_ms": (png_ms * 100.0).round() / 100.0,
                    "pdf_ms": (pdf_ms * 100.0).round() / 100.0,
                    "lint_passed": lint.passed,
                    "svg_strict_1_1": svg_strict_ok,
                    "png_bytes": png.len(),
                    "pdf_bytes": pdf.len(),
                }
            }))?
        );
    } else {
        println!(
            "Kadro Doctor v{} ({}-{})",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::ARCH,
            std::env::consts::OS
        );
        if let Some(p) = &exe_path {
            println!(
                "  Binary         : {} ({:.2} MB, zero runtime deps)",
                p.display(),
                binary_bytes as f64 / (1024.0 * 1024.0)
            );
        }
        println!(
            "  Embedded Fonts : {} OFL faces ({:.0} KB — IBM Plex Sans + JetBrains Mono)",
            font_blobs.len(),
            font_bytes as f64 / 1024.0
        );
        println!(
            "  Built-in Assets: {} themes · {} icons · {} templates · 12 visual lint rules",
            Theme::all().len(),
            ICONS.len(),
            TEMPLATES.len()
        );
        println!(
            "  Self-Test      : parse {:.2}ms | layout {:.2}ms | lint {:.2}ms | svg {:.2}ms | png {:.1}ms | pdf {:.1}ms",
            parse_ms, layout_ms, lint_ms, svg_ms, png_ms, pdf_ms
        );
        println!(
            "  Outputs        : SVG 1.1 {} ({} B) · PNG {} ({} B) · Vector PDF {} ({} B)",
            if svg_strict_ok { "OK" } else { "FAIL" },
            svg.len(),
            if png_ok { "OK" } else { "FAIL" },
            png.len(),
            if pdf_ok { "OK" } else { "FAIL" },
            pdf.len()
        );
        println!(
            "Status           : {}",
            if all_ok {
                "ALL CHECKS PASSED"
            } else {
                "DEGRADED"
            }
        );
    }

    Ok(if all_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}
