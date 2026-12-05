mod brand_cli;
mod chart_cli;
mod completions;
mod doctor_cli;
mod md;
mod themes_cli;

use clap::{Args, Parser, Subcommand};
use kadro_core::*;
use kadro_dsl::{
    KADRO_DSL_SPEC, KADRO_GBNF, dot_to_kdr, format_kdr, mermaid_to_kdr, parse_auto,
    parse_auto_with_overrides,
};
use kadro_export::{
    build_inspect_report, export_css_tokens, export_react_tsx, export_standalone_html,
    export_w3c_tokens,
};
use kadro_layout::solve_document;
use kadro_lint::{lint_and_fix, lint_layout};
use kadro_mcp::McpServer;
use kadro_render::{
    SvgOptions, diff_layouts, diff_png_bytes, render_artboard_png, render_artboard_svg,
    render_document_pdf, svg_to_png_bytes,
};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

#[derive(Parser)]
#[command(
    name = "kadro",
    version,
    about = "Pure-Rust headless Figma, auto-layout, diagram, chart, and visual-lint engine built for AI agents."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Args)]
struct RenderArgs {
    /// Input scene file (.kdr, .json, .yaml, .mmd, .dot). Use `-` to read from stdin.
    input: String,
    #[arg(long)]
    svg: Option<PathBuf>,
    #[arg(long)]
    png: Option<PathBuf>,
    #[arg(long)]
    pdf: Option<PathBuf>,
    #[arg(long)]
    html: Option<PathBuf>,
    #[arg(long)]
    tsx: Option<PathBuf>,
    #[arg(long)]
    tokens: Option<PathBuf>,
    /// Export CSS Custom Properties (:root) + Tailwind CSS v4 @theme tokens.
    #[arg(long)]
    css_tokens: Option<PathBuf>,
    /// Retina pixel scale for PNG export (1, 2, or 3).
    #[arg(long, default_value_t = 2.0)]
    scale: f32,
    /// Override document theme.
    #[arg(long)]
    theme: Option<String>,
    /// Apply a Brand Kit or W3C Design Tokens JSON file (`--brand brand.json`).
    #[arg(long)]
    brand: Option<PathBuf>,
    /// Run deterministic visual auto-fixer before exporting.
    #[arg(long)]
    fix: bool,
    /// Exit non-zero if visual lint reports any errors.
    #[arg(long)]
    strict: bool,
    /// Overlay bounding boxes and lint annotations on output.
    #[arg(long)]
    debug: bool,
    /// Emit W3C ARIA accessibility metadata, pure-CSS hover focus, and native SVG hover tooltips.
    #[arg(long)]
    interactive: bool,
    /// Optional custom font directory (.ttf/.otf).
    #[arg(long)]
    font_dir: Option<PathBuf>,
    /// Output machine-readable JSON summary.
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct EvalArgs {
    /// Inline Kadro DSL string (reads stdin if omitted).
    #[arg(short = 'e', long)]
    expr: Option<String>,
    #[arg(long)]
    svg: Option<PathBuf>,
    #[arg(long)]
    png: Option<PathBuf>,
    #[arg(long)]
    pdf: Option<PathBuf>,
    #[arg(long)]
    html: Option<PathBuf>,
    #[arg(long)]
    tsx: Option<PathBuf>,
    #[arg(long, default_value_t = 2.0)]
    scale: f32,
    #[arg(long)]
    theme: Option<String>,
    /// Apply a Brand Kit or W3C Design Tokens JSON file (`--brand brand.json`).
    #[arg(long)]
    brand: Option<PathBuf>,
    #[arg(long)]
    fix: bool,
    #[arg(long)]
    strict: bool,
    #[arg(long)]
    debug: bool,
    /// Emit W3C ARIA accessibility metadata, pure-CSS hover focus, and native SVG hover tooltips.
    #[arg(long)]
    interactive: bool,
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct BatchArgs {
    /// Input directory containing .kdr / .mmd / .dot / Scene IR .json files.
    input_dir: PathBuf,
    /// Output directory for rendered files.
    #[arg(short, long, default_value = "dist")]
    out_dir: PathBuf,
    #[arg(long)]
    svg: bool,
    #[arg(long)]
    png: bool,
    #[arg(long)]
    pdf: bool,
    #[arg(long, default_value_t = 2.0)]
    scale: f32,
    #[arg(long)]
    fix: bool,
    #[arg(long)]
    strict: bool,
    #[arg(long)]
    theme: Option<String>,
    /// Optional Brand Kit JSON file applied to every scene in the batch.
    #[arg(long)]
    brand: Option<PathBuf>,
    /// Emit accessible/interactive SVGs (ARIA labels, hover states, native tooltips).
    #[arg(long)]
    interactive: bool,
}

#[derive(Args)]
struct OgArgs {
    #[arg(long)]
    title: String,
    #[arg(long)]
    subtitle: Option<String>,
    #[arg(long)]
    badge: Option<String>,
    /// Repeatable KPI stats in `Label=Value` format (e.g. `--stat "Latency=1.7ms"`).
    #[arg(long = "stat")]
    stats: Vec<String>,
    /// Optional URL encoded as a crisp vector QR code in the card corner.
    #[arg(long)]
    qr: Option<String>,
    /// Optional bottom footer label (e.g. `github.com/org/repo`).
    #[arg(long)]
    footer: Option<String>,
    #[arg(long, default_value = "obsidian")]
    theme: String,
    #[arg(long, default_value = "1200x630")]
    size: String,
    #[arg(long)]
    svg: Option<PathBuf>,
    #[arg(long)]
    png: Option<PathBuf>,
    #[arg(long)]
    pdf: Option<PathBuf>,
    /// Save the generated .kdr DSL source so you can customize it further.
    #[arg(long)]
    emit_kdr: Option<PathBuf>,
    #[arg(long, default_value_t = 2.0)]
    scale: f32,
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct WatchArgs {
    /// File or directory to watch.
    input: PathBuf,
    /// Output directory for rendered files.
    #[arg(short, long, default_value = "dist")]
    out_dir: PathBuf,
    #[arg(long)]
    svg: bool,
    #[arg(long)]
    png: bool,
    #[arg(long)]
    pdf: bool,
    #[arg(long)]
    html: bool,
    #[arg(long, default_value_t = 2.0)]
    scale: f32,
    #[arg(long)]
    fix: bool,
    #[arg(long)]
    strict: bool,
    #[arg(long)]
    theme: Option<String>,
    /// Optional Brand Kit JSON file applied to watched scenes.
    #[arg(long)]
    brand: Option<PathBuf>,
    /// Emit accessible/interactive SVGs (ARIA labels, hover states, native tooltips).
    #[arg(long)]
    interactive: bool,
    /// Poll interval in milliseconds.
    #[arg(long, default_value_t = 400)]
    interval: u64,
    /// Run one watch pass and exit (useful for CI/scripts).
    #[arg(long)]
    once: bool,
}

#[derive(Args)]
struct MdArgs {
    /// Markdown file containing ```kadro or ```kdr fenced blocks.
    input: PathBuf,
    /// Directory where rendered diagram SVG/PNGs are written.
    #[arg(short, long, default_value = "assets/diagrams")]
    out_dir: PathBuf,
    #[arg(long)]
    svg: bool,
    #[arg(long)]
    png: bool,
    #[arg(long, default_value_t = 2.0)]
    scale: f32,
    #[arg(long)]
    fix: bool,
    #[arg(long)]
    strict: bool,
    /// Idempotently insert or update `<!-- kadro:start ... -->` image links below each code fence.
    #[arg(long)]
    write: bool,
    #[arg(long)]
    theme: Option<String>,
}

#[derive(Args)]
struct ChartArgs {
    /// Input .csv or .json data file (`-` for stdin).
    input: String,
    /// Chart type: bar, hbar, line, area, donut, spark, radar, heatmap.
    #[arg(short = 't', long = "type", default_value = "bar")]
    chart_type: String,
    #[arg(long, default_value = "Data Overview")]
    title: String,
    #[arg(long)]
    subtitle: Option<String>,
    #[arg(long)]
    unit: Option<String>,
    #[arg(long, default_value = "obsidian")]
    theme: String,
    #[arg(long, default_value = "1200x640")]
    size: String,
    #[arg(long)]
    svg: Option<PathBuf>,
    #[arg(long)]
    png: Option<PathBuf>,
    #[arg(long)]
    pdf: Option<PathBuf>,
    /// Save the generated .kdr DSL source.
    #[arg(long)]
    emit_kdr: Option<PathBuf>,
    #[arg(long, default_value_t = 2.0)]
    scale: f32,
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct ThemesArgs {
    /// Input scene file (.kdr, .json, .yaml, .mmd, .dot). Use `-` for stdin.
    input: String,
    /// Comma-separated theme names, or `all` / `dark` / `light`.
    #[arg(long, default_value = "obsidian,linear,paper,blueprint")]
    themes: String,
    /// Optional column count override for the comparison grid.
    #[arg(long)]
    cols: Option<usize>,
    /// Optional custom contact-sheet heading title.
    #[arg(long)]
    title: Option<String>,
    /// Skip visual auto-fixer when rendering theme tiles.
    #[arg(long)]
    no_fix: bool,
    #[arg(long)]
    svg: Option<PathBuf>,
    #[arg(long)]
    png: Option<PathBuf>,
    #[arg(long, default_value_t = 1.5)]
    scale: f32,
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct BrandArgs {
    /// Brand display name for the generated style-guide card.
    #[arg(long, default_value = "My Brand")]
    name: String,
    /// Base Kadro theme to inherit from (`obsidian`, `paper`, `linear`, `blueprint`, etc.).
    #[arg(long, default_value = "obsidian")]
    base: String,
    /// Primary brand accent hex color (e.g. `#f97316`).
    #[arg(long, default_value = "#6366f1")]
    accent: String,
    /// Optional secondary accent hex color.
    #[arg(long)]
    accent_alt: Option<String>,
    /// Optional card surface hex color.
    #[arg(long)]
    surface: Option<String>,
    /// Optional canvas background hex color.
    #[arg(long)]
    bg: Option<String>,
    /// Optional border hairline hex color.
    #[arg(long)]
    border: Option<String>,
    /// Optional default card corner radius (px).
    #[arg(long)]
    radius: Option<f32>,
    /// Output path for reusable `brand.json` (pass to `kadro render --brand`).
    #[arg(short, long)]
    out: Option<PathBuf>,
    /// Optional output path for `:root` + Tailwind v4 `@theme` CSS tokens.
    #[arg(long)]
    css: Option<PathBuf>,
    /// Optional output path for Brand Style Guide preview PNG.
    #[arg(long)]
    preview: Option<PathBuf>,
    /// Optional output path for Brand Style Guide preview SVG.
    #[arg(long)]
    svg: Option<PathBuf>,
    #[arg(long, default_value_t = 1.5)]
    scale: f32,
}

#[derive(Subcommand)]
enum Commands {
    /// Render a .kdr / .json / .yaml / Mermaid / DOT file to SVG, Retina PNG, PDF, HTML, TSX, or W3C tokens.
    Render(Box<RenderArgs>),
    /// Evaluate inline or stdin Kadro DSL directly (pipe-friendly for AI coding agents).
    Eval(Box<EvalArgs>),
    /// Run all 12 deterministic visual craftsmanship checks (and optional auto-fix).
    Lint {
        input: String,
        #[arg(long)]
        fix: bool,
        #[arg(long)]
        strict: bool,
        #[arg(long)]
        json: bool,
    },
    /// Inspect solved node bounding boxes, WCAG contrast ratios, and geometry.
    Inspect {
        input: String,
        #[arg(long)]
        json: bool,
    },
    /// Visual SSIM pixel diff + semantic layout diff between two scenes (.kdr) or two PNGs.
    Diff {
        a: PathBuf,
        b: PathBuf,
        /// Optional output path for the highlighted diff heatmap PNG.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Fail (exit 1) if SSIM falls below threshold (e.g. 0.99).
        #[arg(long)]
        threshold: Option<f64>,
        #[arg(long)]
        json: bool,
    },
    /// Start embedded local Live Studio with live editor, overlays, hot reload, and exports.
    Serve {
        /// Optional .kdr file to watch and live-reload.
        file: Option<PathBuf>,
        #[arg(long, default_value_t = 7744)]
        port: u16,
    },
    /// Start ultra-lean 5-tool MCP server over stdio or Streamable HTTP (for Claude Code, Codex, Cursor, OpenCode, Antigravity).
    Mcp {
        /// Optional bind address for Streamable HTTP MCP transport (e.g. `127.0.0.1:7755`). Uses stdio if omitted.
        #[arg(long)]
        http: Option<String>,
    },
    /// Import a Mermaid (.mmd) or Graphviz DOT (.dot) diagram into clean themed Kadro DSL (.kdr).
    Import {
        input: PathBuf,
        /// Source format (`auto`, `mermaid`, or `dot`).
        #[arg(long, default_value = "auto")]
        from: String,
        #[arg(long, default_value = "obsidian")]
        theme: String,
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Scaffold a new .kdr scene from a built-in starter template.
    Init {
        #[arg(default_value = "og-card")]
        template: String,
        #[arg(short, long, default_value = "scene.kdr")]
        out: PathBuf,
    },
    /// Browse built-in themes (12), vector icons (175), and starter templates (20).
    Catalog {
        #[arg(default_value = "templates")]
        kind: String,
        #[arg(short, long)]
        query: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Print Kadro DSL specification, GBNF constrained-decoding grammar, or Scene IR JSON Schema.
    Spec {
        #[arg(long)]
        gbnf: bool,
        #[arg(long)]
        schema: bool,
    },
    /// Render all .kdr / .mmd / .dot scenes in a directory in one fast pass (great for docs & CI).
    Batch(Box<BatchArgs>),
    /// Run reproducible parse/layout/lint/SVG/PNG/PDF latency & token-economy benchmarks.
    Bench {
        #[arg(long, default_value_t = 15)]
        iterations: usize,
        #[arg(long)]
        json: bool,
    },
    /// Generate a crisp 1200x630 OpenGraph / social preview card in 1 command (zero DSL required).
    Og(Box<OgArgs>),
    /// Watch a .kdr/.mmd/.dot file or directory and re-render automatically on every save.
    Watch(Box<WatchArgs>),
    /// Extract, render, visual-lint, and optionally embed ```kadro / ```kdr fenced blocks inside a Markdown file.
    Md(Box<MdArgs>),
    /// Render a publication-grade vector chart card directly from a CSV or JSON file (zero Python/Matplotlib).
    Chart(Box<ChartArgs>),
    /// Format one or more .kdr DSL files into canonical 2-space style (preserves comments & code blocks).
    Fmt {
        /// Input .kdr files or directories (`-` for stdin).
        #[arg(required = true)]
        inputs: Vec<String>,
        /// Overwrite files in place.
        #[arg(short, long)]
        write: bool,
        /// Check formatting without writing; exit non-zero if any file needs formatting (CI-friendly).
        #[arg(long)]
        check: bool,
    },
    /// Render a scene side-by-side across multiple themes into a single comparison contact sheet (SVG/PNG).
    Themes(Box<ThemesArgs>),
    /// Run pure-Rust runtime diagnostics and end-to-end parse/layout/lint/SVG/PNG/PDF self-test.
    Doctor {
        /// Output machine-readable JSON diagnostics.
        #[arg(long)]
        json: bool,
    },
    /// Generate shell tab-completion scripts (`bash`, `zsh`, `fish`, or `powershell`).
    Completions {
        /// Target shell (`bash`, `zsh`, `fish`, `powershell`).
        shell: String,
    },
    /// Scaffold a reusable `brand.json` Brand Kit, CSS/Tailwind v4 tokens, and a live WCAG swatch style-guide card.
    Brand(Box<BrandArgs>),
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    match cli.command {
        Commands::Render(a) => cmd_render(*a),
        Commands::Eval(a) => cmd_eval(*a),
        Commands::Lint {
            input,
            fix,
            strict,
            json,
        } => cmd_lint(&input, fix, strict, json),
        Commands::Inspect { input, json } => cmd_inspect(&input, json),
        Commands::Diff {
            a,
            b,
            out,
            threshold,
            json,
        } => cmd_diff(&a, &b, out.as_deref(), threshold, json),
        Commands::Serve { file, port } => {
            kadro_studio::run_studio(file, port)?;
            Ok(ExitCode::SUCCESS)
        }
        Commands::Mcp { http } => cmd_mcp(http),
        Commands::Import {
            input,
            from,
            theme,
            out,
        } => cmd_import(&input, &from, &theme, out.as_deref()),
        Commands::Init { template, out } => cmd_init(&template, &out),
        Commands::Catalog { kind, query, json } => cmd_catalog(&kind, query.as_deref(), json),
        Commands::Spec { gbnf, schema } => cmd_spec(gbnf, schema),
        Commands::Batch(a) => run_batch(
            &a.input_dir,
            &a.out_dir,
            a.svg,
            a.png,
            a.pdf,
            a.scale,
            a.fix,
            a.strict,
            a.theme.as_deref(),
            a.brand.as_deref(),
            a.interactive,
        ),
        Commands::Bench { iterations, json } => run_bench(iterations, json),
        Commands::Og(a) => cmd_og(*a),
        Commands::Watch(a) => run_watch(
            &a.input,
            &a.out_dir,
            a.svg,
            a.png,
            a.pdf,
            a.html,
            a.scale,
            a.fix,
            a.strict,
            a.theme.as_deref(),
            a.brand.as_deref(),
            a.interactive,
            a.interval,
            a.once,
        ),
        Commands::Md(a) => md::run_markdown(
            &a.input,
            &a.out_dir,
            a.svg,
            a.png,
            a.scale,
            a.fix,
            a.strict,
            a.write,
            a.theme.as_deref(),
        ),
        Commands::Chart(a) => cmd_chart(*a),
        Commands::Fmt {
            inputs,
            write,
            check,
        } => run_fmt(&inputs, write, check),
        Commands::Themes(a) => cmd_themes(*a),
        Commands::Doctor { json } => doctor_cli::run_doctor(json),
        Commands::Completions { shell } => match completions::generate_completions(&shell) {
            Ok(script) => {
                print!("{script}");
                Ok(ExitCode::SUCCESS)
            }
            Err(msg) => Err(KadroError::Other(msg)),
        },
        Commands::Brand(a) => cmd_brand(*a),
    }
}

#[inline(never)]
fn cmd_brand(a: BrandArgs) -> Result<ExitCode> {
    let (resolved, ov, json_val) = brand_cli::build_brand_kit(
        &a.base,
        &a.accent,
        a.accent_alt.as_deref(),
        a.surface.as_deref(),
        a.bg.as_deref(),
        a.border.as_deref(),
        a.radius,
    )?;

    let pretty_json = serde_json::to_string_pretty(&json_val)?;
    if let Some(ref p) = a.out {
        write_file(p, pretty_json.as_bytes())?;
        eprintln!("Wrote Brand Kit -> {}", p.display());
    } else if a.css.is_none() && a.preview.is_none() && a.svg.is_none() {
        println!("{pretty_json}");
        return Ok(ExitCode::SUCCESS);
    }

    if let Some(ref p) = a.css {
        let doc = Document {
            theme: resolved.name.clone(),
            theme_overrides: ov.clone(),
            ..Document::default()
        };
        write_file(p, export_css_tokens(&doc).as_bytes())?;
        eprintln!("Wrote CSS / Tailwind v4 tokens -> {}", p.display());
    }

    if a.preview.is_some() || a.svg.is_some() {
        let kdr = brand_cli::generate_brand_preview_kdr(&a.name, &resolved, &ov);
        return run_render_pipeline(
            &kdr,
            Some("kdr"),
            a.svg,
            a.preview,
            None,
            None,
            None,
            None,
            None,
            a.scale,
            None,
            None,
            true,
            false,
            false,
            false,
            None,
            false,
        );
    }

    Ok(ExitCode::SUCCESS)
}

#[inline(never)]
fn cmd_render(a: RenderArgs) -> Result<ExitCode> {
    let (src, hint) = read_input(&a.input)?;
    run_render_pipeline(
        &src,
        hint.as_deref(),
        a.svg,
        a.png,
        a.pdf,
        a.html,
        a.tsx,
        a.tokens,
        a.css_tokens,
        a.scale,
        a.theme,
        a.brand.as_deref(),
        a.fix,
        a.strict,
        a.debug,
        a.interactive,
        a.font_dir.as_deref(),
        a.json,
    )
}

#[inline(never)]
fn cmd_eval(a: EvalArgs) -> Result<ExitCode> {
    let src = match a.expr {
        Some(e) => e,
        None => {
            let mut buf = String::new();
            std::io::stdin().read_to_string(&mut buf)?;
            buf
        }
    };
    run_render_pipeline(
        &src,
        Some("kdr"),
        a.svg,
        a.png,
        a.pdf,
        a.html,
        a.tsx,
        None,
        None,
        a.scale,
        a.theme,
        a.brand.as_deref(),
        a.fix,
        a.strict,
        a.debug,
        a.interactive,
        None,
        a.json,
    )
}

#[inline(never)]
fn cmd_lint(input: &str, fix: bool, strict: bool, json: bool) -> Result<ExitCode> {
    let (src, hint) = read_input(input)?;
    let mut doc = parse_auto(&src, hint.as_deref())?;
    let (_, report) = if fix {
        lint_and_fix(&mut doc, 4)?
    } else {
        let layout = solve_document(&doc)?;
        let rep = lint_layout(&layout);
        (layout, rep)
    };
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("{}", report.format_compact());
        for fx in &report.fixes_applied {
            println!(
                "  [FIX pass {}] {} #{} — {}",
                fx.pass, fx.rule, fx.node_id, fx.description
            );
        }
    }
    if strict && !report.passed {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

#[inline(never)]
fn cmd_inspect(input: &str, json: bool) -> Result<ExitCode> {
    let (src, hint) = read_input(input)?;
    let doc = parse_auto(&src, hint.as_deref())?;
    let layout = solve_document(&doc)?;
    let report = build_inspect_report(&layout);
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "Theme: {} | Artboards: {}",
            report.theme,
            report.artboards.len()
        );
        for ab in &report.artboards {
            println!(
                "\nArtboard `{}` ({}×{}, {} nodes, {} connectors):",
                ab.name, ab.width, ab.height, ab.node_count, ab.connector_count
            );
            for n in &ab.nodes {
                let cr = n
                    .contrast_ratio
                    .map(|r| format!("  WCAG={r:.2}:1"))
                    .unwrap_or_default();
                println!(
                    "  #{:<18} {:<8} ({:>6.1}, {:>6.1}) {:>6.1}×{:<6.1} bg={}{cr}",
                    n.id, n.kind, n.rect.x, n.rect.y, n.rect.w, n.rect.h, n.effective_bg
                );
            }
        }
        println!("\n{}", report.lint.format_compact());
    }
    Ok(ExitCode::SUCCESS)
}

#[inline(never)]
fn cmd_diff(
    a: &Path,
    b: &Path,
    out: Option<&Path>,
    threshold: Option<f64>,
    json: bool,
) -> Result<ExitCode> {
    let is_png = a
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("png"));
    let (a_png, b_png, sem) = if is_png {
        (std::fs::read(a)?, std::fs::read(b)?, None)
    } else {
        let sa = std::fs::read_to_string(a)?;
        let sb = std::fs::read_to_string(b)?;
        let la = solve_document(&parse_auto(&sa, None)?)?;
        let lb = solve_document(&parse_auto(&sb, None)?)?;
        let pa = render_artboard_png(&la.artboards[0], 1.0, &SvgOptions::default(), None)?;
        let pb = render_artboard_png(&lb.artboards[0], 1.0, &SvgOptions::default(), None)?;
        let sd = diff_layouts(&la.artboards[0], &lb.artboards[0]);
        (pa, pb, Some(sd))
    };
    let (px, diff_img) = diff_png_bytes(&a_png, &b_png)?;
    if let Some(p) = out {
        write_file(p, &diff_img)?;
    }
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "pixel": px,
                "semantic": sem,
            }))?
        );
    } else {
        println!(
            "SSIM: {:.5} | MAE: {:.3} | Changed: {:.2}% ({}/{}) px",
            px.ssim, px.mae, px.changed_percent, px.changed_pixels, px.total_pixels
        );
        if let Some(ref sd) = sem {
            println!("Semantic layout changes: {}", sd.changes.len());
            for c in &sd.changes {
                println!("  [{}] #{} — {}", c.change, c.node_id, c.detail);
            }
        }
        if let Some(p) = out {
            println!("Diff heatmap written to {}", p.display());
        }
    }
    if let Some(th) = threshold
        && px.ssim < th
    {
        return Ok(ExitCode::from(1));
    }
    Ok(ExitCode::SUCCESS)
}

#[inline(never)]
fn cmd_mcp(http: Option<String>) -> Result<ExitCode> {
    let mut server = McpServer::new();
    if let Some(addr) = http {
        server.run_http(&addr)?;
    } else {
        server.run_stdio()?;
    }
    Ok(ExitCode::SUCCESS)
}

#[inline(never)]
fn cmd_import(input: &Path, from: &str, theme: &str, out: Option<&Path>) -> Result<ExitCode> {
    let src = std::fs::read_to_string(input)?;
    let detected = if from.eq_ignore_ascii_case("auto") {
        let ext = input
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let lower = src.trim_start().to_ascii_lowercase();
        if matches!(ext.as_str(), "dot" | "gv")
            || lower.starts_with("digraph")
            || lower.starts_with("strict digraph")
            || (lower.starts_with("graph ") && src.contains('{'))
        {
            "dot"
        } else {
            "mermaid"
        }
    } else {
        from
    };
    let kdr = match detected.to_ascii_lowercase().as_str() {
        "mermaid" | "mmd" => mermaid_to_kdr(&src, theme)?,
        "dot" | "gv" | "graphviz" => dot_to_kdr(&src, theme)?,
        other => {
            return Err(KadroError::Other(format!(
                "Unsupported import source `{other}` (supported: `mermaid`, `dot`, `auto`)"
            )));
        }
    };
    if let Some(p) = out {
        write_file(p, kdr.as_bytes())?;
        println!("Imported {detected} -> {}", p.display());
    } else {
        print!("{kdr}");
    }
    Ok(ExitCode::SUCCESS)
}

#[inline(never)]
fn cmd_init(template: &str, out: &Path) -> Result<ExitCode> {
    let tpl = find_template(template).ok_or_else(|| {
        let ids: Vec<&str> = TEMPLATES.iter().map(|t| t.id).collect();
        KadroError::Other(format!(
            "Unknown template `{template}`. Available: {}",
            ids.join(", ")
        ))
    })?;
    write_file(out, tpl.source.as_bytes())?;
    println!(
        "Created {} from template `{}` ({})",
        out.display(),
        tpl.id,
        tpl.size
    );
    Ok(ExitCode::SUCCESS)
}

#[inline(never)]
fn cmd_catalog(kind: &str, query: Option<&str>, json: bool) -> Result<ExitCode> {
    let q = query.unwrap_or_default().to_ascii_lowercase();
    match kind.to_ascii_lowercase().as_str() {
        "themes" => {
            let all = Theme::all();
            if json {
                println!("{}", serde_json::to_string_pretty(&all)?);
            } else {
                for t in all {
                    println!(
                        "{:<12} {:<6} accent={}  {}",
                        t.name,
                        if t.dark { "dark" } else { "light" },
                        t.accent.to_hex(),
                        t.description
                    );
                }
            }
        }
        "icons" => {
            let matched: Vec<&IconDef> = ICONS
                .iter()
                .filter(|i| q.is_empty() || i.name.contains(&q) || i.category.contains(&q))
                .collect();
            if json {
                let list: Vec<_> = matched
                    .iter()
                    .map(|i| serde_json::json!({"name": i.name, "category": i.category}))
                    .collect();
                println!("{}", serde_json::to_string_pretty(&list)?);
            } else {
                println!("{} built-in icons:", matched.len());
                for i in matched {
                    println!("  {:<20} [{}]", i.name, i.category);
                }
            }
        }
        _ => {
            if json {
                let list: Vec<_> = TEMPLATES
                    .iter()
                    .map(|t| serde_json::json!({"id": t.id, "category": t.category, "size": t.size, "description": t.description}))
                    .collect();
                println!("{}", serde_json::to_string_pretty(&list)?);
            } else {
                for t in TEMPLATES {
                    println!(
                        "{:<20} {:<10} {:<10} {}",
                        t.id, t.size, t.category, t.description
                    );
                }
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

#[inline(never)]
fn cmd_spec(gbnf: bool, schema: bool) -> Result<ExitCode> {
    if schema {
        print!(
            "{}",
            include_str!("../../../schema/kadro-scene.schema.json")
        );
    } else if gbnf {
        print!("{KADRO_GBNF}");
    } else {
        print!("{KADRO_DSL_SPEC}");
    }
    Ok(ExitCode::SUCCESS)
}

#[inline(never)]
fn cmd_og(a: OgArgs) -> Result<ExitCode> {
    let kdr = generate_og_kdr(
        &a.title,
        a.subtitle.as_deref(),
        a.badge.as_deref(),
        &a.stats,
        a.qr.as_deref(),
        a.footer.as_deref(),
        &a.theme,
        &a.size,
    );
    if let Some(ref p) = a.emit_kdr {
        write_file(p, kdr.as_bytes())?;
    }
    run_render_pipeline(
        &kdr,
        Some("kdr"),
        a.svg,
        a.png,
        a.pdf,
        None,
        None,
        None,
        None,
        a.scale,
        Some(a.theme),
        None,
        true,
        false,
        false,
        false,
        None,
        a.json,
    )
}

#[inline(never)]
fn cmd_chart(a: ChartArgs) -> Result<ExitCode> {
    let (raw, hint) = read_input(&a.input)?;
    let is_json = hint.as_deref() == Some("json");
    let parsed = chart_cli::parse_chart_data(&raw, is_json)?;
    let kdr = chart_cli::generate_chart_kdr(
        &parsed,
        &a.chart_type,
        &a.title,
        a.subtitle.as_deref(),
        a.unit.as_deref(),
        &a.theme,
        &a.size,
    );
    if let Some(ref p) = a.emit_kdr {
        write_file(p, kdr.as_bytes())?;
    }
    run_render_pipeline(
        &kdr,
        Some("kdr"),
        a.svg,
        a.png,
        a.pdf,
        None,
        None,
        None,
        None,
        a.scale,
        Some(a.theme),
        None,
        true,
        false,
        false,
        false,
        None,
        a.json,
    )
}

#[inline(never)]
fn cmd_themes(a: ThemesArgs) -> Result<ExitCode> {
    let t0 = Instant::now();
    let (src, hint) = read_input(&a.input)?;
    let doc = parse_auto(&src, hint.as_deref())?;
    let theme_list = themes_cli::resolve_theme_list(&a.themes);
    let sheet = themes_cli::render_theme_sheet_svg(
        &doc,
        &theme_list,
        a.cols,
        !a.no_fix,
        a.title.as_deref(),
    )?;

    let mut outputs = Vec::new();
    if let Some(ref p) = a.svg {
        write_file(p, sheet.svg.as_bytes())?;
        outputs.push(p.display().to_string());
    }
    if let Some(ref p) = a.png {
        let bytes = svg_to_png_bytes(&sheet.svg, a.scale, None)?;
        write_file(p, &bytes)?;
        outputs.push(p.display().to_string());
    }
    if outputs.is_empty() && !a.json {
        print!("{}", sheet.svg);
        return Ok(ExitCode::SUCCESS);
    }
    let total_ms = t0.elapsed().as_secs_f64() * 1000.0;
    if a.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "ok": true,
                "width": sheet.width,
                "height": sheet.height,
                "themes": sheet.tiles.iter().map(|(n, e, w)| serde_json::json!({"theme": n, "errors": e, "warnings": w})).collect::<Vec<_>>(),
                "outputs": outputs,
                "total_ms": (total_ms * 10.0).round() / 10.0,
            }))?
        );
    } else {
        eprintln!(
            "Rendered {}-theme comparison sheet ({:.0}x{:.0}) in {:.1} ms",
            sheet.tiles.len(),
            sheet.width,
            sheet.height,
            total_ms
        );
        for o in &outputs {
            eprintln!("  -> {o}");
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn run_fmt(inputs: &[String], write: bool, check: bool) -> Result<ExitCode> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut read_stdin = false;
    for inp in inputs {
        if inp == "-" {
            read_stdin = true;
            continue;
        }
        let p = PathBuf::from(inp);
        if p.is_dir() {
            let mut dir_files: Vec<PathBuf> = std::fs::read_dir(&p)?
                .filter_map(std::result::Result::ok)
                .map(|e| e.path())
                .filter(|f| {
                    f.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("kdr"))
                })
                .collect();
            dir_files.sort();
            files.extend(dir_files);
        } else {
            files.push(p);
        }
    }

    if read_stdin {
        let mut buf = String::new();
        std::io::stdin().read_to_string(&mut buf)?;
        let formatted = format_kdr(&buf)?;
        if check {
            return Ok(if formatted == buf {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            });
        }
        print!("{formatted}");
        return Ok(ExitCode::SUCCESS);
    }

    let mut unformatted = 0usize;
    let mut updated = 0usize;
    for path in &files {
        let raw = std::fs::read_to_string(path)?;
        let formatted = format_kdr(&raw)?;
        let normalized_raw = raw.replace("\r\n", "\n");
        let changed = formatted != normalized_raw;
        if check {
            if changed {
                unformatted += 1;
                eprintln!("Needs formatting: {}", path.display());
            }
        } else if write {
            if changed {
                std::fs::write(path, formatted.as_bytes())?;
                updated += 1;
                eprintln!("Formatted {}", path.display());
            }
        } else {
            print!("{formatted}");
        }
    }

    if check {
        if unformatted > 0 {
            eprintln!("{unformatted} file(s) need formatting (run `kadro fmt --write`).");
            return Ok(ExitCode::from(1));
        }
        eprintln!("All {} file(s) are properly formatted.", files.len());
    } else if write {
        eprintln!("Formatted {updated} of {} file(s).", files.len());
    }
    Ok(ExitCode::SUCCESS)
}

/// Return `true` when `path` is a Kadro scene source file (`.kdr`, `.mmd`, `.dot`, `.gv`, or
/// a Kadro Scene IR `.json` containing an `"artboards"` array). Non-scene JSON files living in the
/// same folder — such as Brand Kit `brand-*.json`, `package.json`, or W3C token files — are skipped.
fn is_scene_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    match ext.to_ascii_lowercase().as_str() {
        "kdr" | "mmd" | "dot" | "gv" => true,
        "json" => std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .is_some_and(|v| {
                v.get("artboards").is_some_and(serde_json::Value::is_array)
                    && v.get("theme").is_some_and(serde_json::Value::is_string)
            }),
        _ => false,
    }
}

fn load_brand_overrides(
    brand_path: Option<&Path>,
    cli_theme: Option<&str>,
) -> Result<(Option<String>, ThemeOverrides)> {
    let mut base = None;
    let mut ov = ThemeOverrides::default();
    if let Some(bp) = brand_path {
        let raw_brand = std::fs::read_to_string(bp)?;
        let (b, loaded) = ThemeOverrides::from_json_str(&raw_brand)?;
        base = b;
        ov.merge(&loaded);
    }
    if let Some(th) = cli_theme {
        base = Some(th.to_string());
    }
    Ok((base, ov))
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn run_watch(
    input: &Path,
    out_dir: &Path,
    emit_svg: bool,
    emit_png: bool,
    emit_pdf: bool,
    emit_html: bool,
    scale: f32,
    fix: bool,
    strict: bool,
    theme: Option<&str>,
    brand_path: Option<&Path>,
    interactive: bool,
    interval_ms: u64,
    once: bool,
) -> Result<ExitCode> {
    use std::collections::HashMap;
    use std::time::{Duration, SystemTime};

    let want_svg = emit_svg || (!emit_png && !emit_pdf && !emit_html);
    std::fs::create_dir_all(out_dir)?;
    let mut mtimes: HashMap<PathBuf, SystemTime> = HashMap::new();

    if !once {
        eprintln!(
            "Watching {} -> {} (poll {}ms; Ctrl+C to stop)",
            input.display(),
            out_dir.display(),
            interval_ms
        );
    }

    let mut had_error = false;
    loop {
        let targets: Vec<PathBuf> = if input.is_dir() {
            let mut list: Vec<PathBuf> = std::fs::read_dir(input)?
                .filter_map(std::result::Result::ok)
                .map(|e| e.path())
                .filter(|p| is_scene_file(p))
                .collect();
            list.sort();
            list
        } else {
            vec![input.to_path_buf()]
        };

        for path in targets {
            let Ok(meta) = std::fs::metadata(&path) else {
                continue;
            };
            let Ok(mtime) = meta.modified() else {
                continue;
            };
            if mtimes.get(&path) == Some(&mtime) {
                continue;
            }
            mtimes.insert(path.clone(), mtime);

            let t0 = Instant::now();
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("scene");
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase());
            let render_one = || -> Result<kadro_lint::LintReport> {
                let src = std::fs::read_to_string(&path)?;
                let (forced_th, brand_ov) = load_brand_overrides(brand_path, theme)?;
                let mut doc = parse_auto_with_overrides(
                    &src,
                    ext.as_deref(),
                    forced_th.as_deref(),
                    &brand_ov,
                )?;
                let (layout, lint) = if fix {
                    lint_and_fix(&mut doc, 4)?
                } else {
                    let l = solve_document(&doc)?;
                    let r = lint_layout(&l);
                    (l, r)
                };

                let opts = SvgOptions {
                    interactive,
                    ..SvgOptions::default()
                };
                let multi = layout.artboards.len() > 1;
                if want_svg {
                    for (i, ab) in layout.artboards.iter().enumerate() {
                        let p =
                            indexed_path(&out_dir.join(format!("{stem}.svg")), i, &ab.id, multi);
                        write_file(&p, render_artboard_svg(ab, &opts).as_bytes())?;
                    }
                }
                if emit_png {
                    for (i, ab) in layout.artboards.iter().enumerate() {
                        let p =
                            indexed_path(&out_dir.join(format!("{stem}.png")), i, &ab.id, multi);
                        let bytes = render_artboard_png(ab, scale, &opts, None)?;
                        write_file(&p, &bytes)?;
                    }
                }
                if emit_pdf {
                    let p = out_dir.join(format!("{stem}.pdf"));
                    let bytes = render_document_pdf(&layout, &opts, None)?;
                    write_file(&p, &bytes)?;
                }
                if emit_html {
                    let p = out_dir.join(format!("{stem}.html"));
                    let html_doc = export_standalone_html(&layout, &opts);
                    write_file(&p, html_doc.as_bytes())?;
                }
                Ok(lint)
            };
            match render_one() {
                Ok(lint) => {
                    if !lint.passed {
                        had_error = true;
                    }
                    eprintln!(
                        "[watch] {} ({:.1} ms) -> {}",
                        path.file_name().and_then(|s| s.to_str()).unwrap_or(stem),
                        t0.elapsed().as_secs_f64() * 1000.0,
                        lint.format_compact()
                    );
                }
                Err(e) => {
                    had_error = true;
                    eprintln!("[watch] error rendering {}: {e}", path.display());
                }
            }
        }

        if once {
            break;
        }
        std::thread::sleep(Duration::from_millis(interval_ms.max(50)));
    }

    if strict && had_error {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

#[allow(clippy::too_many_arguments)]
fn generate_og_kdr(
    title: &str,
    subtitle: Option<&str>,
    badge: Option<&str>,
    stats: &[String],
    qr: Option<&str>,
    footer: Option<&str>,
    theme: &str,
    size: &str,
) -> String {
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let th = Theme::by_name(theme);
    let badge_bg = th.accent.with_alpha(0.16).over(th.canvas_bg);
    let badge_col = th.accent.ensure_contrast(badge_bg, 5.0).to_hex();
    let mut kdr = format!("theme \"{}\"\n\n", esc(theme));
    kdr.push_str(&format!(
        "artboard \"OpenGraph Card\" size={size} pad=56 gap=26 backdrop=radial_glow {{\n"
    ));

    // Top row: badge + optional footer tag
    kdr.push_str("  row justify=between align=center {\n");
    let badge_lbl = badge.unwrap_or("OPEN SOURCE • KADRO");
    kdr.push_str(&format!(
        "    badge \"{}\" icon=\"sparkles\" size=13 color={badge_col}\n",
        esc(badge_lbl)
    ));
    if let Some(ft) = footer {
        kdr.push_str(&format!(
            "    text \"{}\" size=14 font=mono color=$muted\n",
            esc(ft)
        ));
    }
    kdr.push_str("  }\n\n");

    // Main body: Title + Subtitle on left, optional QR code on right
    kdr.push_str("  row gap=36 align=center grow=1 {\n");
    kdr.push_str("    col gap=16 grow=1 justify=center {\n");
    let title_sz = if title.chars().count() > 42 {
        44
    } else if title.chars().count() > 26 {
        52
    } else {
        60
    };
    kdr.push_str(&format!(
        "      text \"{}\" size={title_sz} weight=700 leading=1.1\n",
        esc(title)
    ));
    if let Some(sub) = subtitle {
        kdr.push_str(&format!(
            "      text \"{}\" size=20 color=$muted leading=1.45\n",
            esc(sub)
        ));
    }
    kdr.push_str("    }\n");
    if let Some(url) = qr {
        kdr.push_str(&format!(
            "    qr \"{}\" size=142 shadow=lg label=\"Scan to open\"\n",
            esc(url)
        ));
    }
    kdr.push_str("  }\n\n");

    // Optional stats strip across bottom
    if !stats.is_empty() {
        let cols = stats.len().clamp(1, 4);
        kdr.push_str(&format!("  grid cols={cols} gap=16 {{\n"));
        for item in stats.iter().take(4) {
            let (lbl, val) = if let Some((a, b)) = item.split_once('=') {
                (a.trim(), b.trim())
            } else if let Some((a, b)) = item.split_once(':') {
                (a.trim(), b.trim())
            } else {
                ("Metric", item.trim())
            };
            kdr.push_str(&format!(
                "    stat label=\"{}\" value=\"{}\" shadow=sm\n",
                esc(lbl),
                esc(val)
            ));
        }
        kdr.push_str("  }\n");
    }

    kdr.push_str("}\n");
    kdr
}

#[allow(clippy::too_many_arguments)]
fn run_render_pipeline(
    src: &str,
    hint: Option<&str>,
    svg: Option<PathBuf>,
    png: Option<PathBuf>,
    pdf: Option<PathBuf>,
    html: Option<PathBuf>,
    tsx: Option<PathBuf>,
    tokens: Option<PathBuf>,
    css_tokens: Option<PathBuf>,
    scale: f32,
    theme: Option<String>,
    brand_path: Option<&Path>,
    fix: bool,
    strict: bool,
    debug: bool,
    interactive: bool,
    font_dir: Option<&Path>,
    json_out: bool,
) -> Result<ExitCode> {
    let t0 = Instant::now();
    let (forced_th, brand_ov) = load_brand_overrides(brand_path, theme.as_deref())?;
    let mut doc = parse_auto_with_overrides(src, hint, forced_th.as_deref(), &brand_ov)?;
    let t_parse = t0.elapsed();

    let (layout, lint) = if fix {
        lint_and_fix(&mut doc, 4)?
    } else {
        let l = solve_document(&doc)?;
        let r = lint_layout(&l);
        (l, r)
    };
    let t_layout_lint = t0.elapsed() - t_parse;

    let opts = SvgOptions {
        debug_bounds: debug,
        lint_overlay: if debug {
            lint.issues.clone()
        } else {
            Vec::new()
        },
        interactive,
    };

    let mut outputs = Vec::new();
    let multi = layout.artboards.len() > 1;

    if let Some(ref p) = svg {
        for (i, ab) in layout.artboards.iter().enumerate() {
            let out_p = indexed_path(p, i, &ab.id, multi);
            let s = render_artboard_svg(ab, &opts);
            write_file(&out_p, s.as_bytes())?;
            outputs.push(out_p.display().to_string());
        }
    }
    if let Some(ref p) = png {
        for (i, ab) in layout.artboards.iter().enumerate() {
            let out_p = indexed_path(p, i, &ab.id, multi);
            let bytes = render_artboard_png(ab, scale, &opts, font_dir)?;
            write_file(&out_p, &bytes)?;
            outputs.push(out_p.display().to_string());
        }
    }
    if let Some(ref p) = pdf {
        let bytes = render_document_pdf(&layout, &opts, font_dir)?;
        write_file(p, &bytes)?;
        outputs.push(p.display().to_string());
    }
    if let Some(ref p) = html {
        let h = export_standalone_html(&layout, &opts);
        write_file(p, h.as_bytes())?;
        outputs.push(p.display().to_string());
    }
    if let Some(ref p) = tsx
        && let Some(ab) = layout.artboards.first()
    {
        let code = export_react_tsx(ab, None);
        write_file(p, code.as_bytes())?;
        outputs.push(p.display().to_string());
    }
    if let Some(ref p) = tokens {
        let tok = serde_json::to_string_pretty(&export_w3c_tokens(&doc))?;
        write_file(p, tok.as_bytes())?;
        outputs.push(p.display().to_string());
    }
    if let Some(ref p) = css_tokens {
        let css = export_css_tokens(&doc);
        write_file(p, css.as_bytes())?;
        outputs.push(p.display().to_string());
    }

    // If no output path specified on `eval`/`render`, emit first SVG to stdout
    if outputs.is_empty() && !json_out {
        if let Some(ab) = layout.artboards.first() {
            print!("{}", render_artboard_svg(ab, &opts));
        }
        return Ok(if strict && !lint.passed {
            ExitCode::from(1)
        } else {
            ExitCode::SUCCESS
        });
    }

    let total_ms = t0.elapsed().as_secs_f64() * 1000.0;
    if json_out {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "ok": !strict || lint.passed,
                "artboards": layout.artboards.len(),
                "parse_ms": (t_parse.as_secs_f64() * 10000.0).round() / 10.0,
                "layout_lint_ms": (t_layout_lint.as_secs_f64() * 10000.0).round() / 10.0,
                "total_ms": (total_ms * 10.0).round() / 10.0,
                "outputs": outputs,
                "lint": lint,
            }))?
        );
    } else {
        eprintln!(
            "Rendered {} artboard(s) in {:.1} ms (parse {:.2} ms, layout+lint {:.2} ms)",
            layout.artboards.len(),
            total_ms,
            t_parse.as_secs_f64() * 1000.0,
            t_layout_lint.as_secs_f64() * 1000.0
        );
        eprintln!("{}", lint.format_compact());
        for o in outputs {
            eprintln!("  -> {o}");
        }
    }

    if strict && !lint.passed {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn run_batch(
    input_dir: &Path,
    out_dir: &Path,
    emit_svg: bool,
    emit_png: bool,
    emit_pdf: bool,
    scale: f32,
    fix: bool,
    strict: bool,
    theme: Option<&str>,
    brand_path: Option<&Path>,
    interactive: bool,
) -> Result<ExitCode> {
    let want_svg = emit_svg || (!emit_png && !emit_pdf);
    let mut files: Vec<PathBuf> = std::fs::read_dir(input_dir)?
        .filter_map(std::result::Result::ok)
        .map(|e| e.path())
        .filter(|p| is_scene_file(p))
        .collect();
    files.sort();

    if files.is_empty() {
        return Err(KadroError::Other(format!(
            "No .kdr/.mmd/.dot/Scene IR .json files found in {}",
            input_dir.display()
        )));
    }

    let (forced_th, brand_ov) = load_brand_overrides(brand_path, theme)?;

    std::fs::create_dir_all(out_dir)?;
    let t0 = Instant::now();
    let mut failed = 0usize;

    for path in &files {
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("scene");
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase());
        let src = std::fs::read_to_string(path)?;
        let mut doc =
            parse_auto_with_overrides(&src, ext.as_deref(), forced_th.as_deref(), &brand_ov)?;
        let (layout, lint) = if fix {
            lint_and_fix(&mut doc, 4)?
        } else {
            let l = solve_document(&doc)?;
            let r = lint_layout(&l);
            (l, r)
        };
        if !lint.passed {
            failed += 1;
        }
        let opts = SvgOptions {
            interactive,
            ..SvgOptions::default()
        };
        let multi = layout.artboards.len() > 1;
        if want_svg {
            for (i, ab) in layout.artboards.iter().enumerate() {
                let p = indexed_path(&out_dir.join(format!("{stem}.svg")), i, &ab.id, multi);
                write_file(&p, render_artboard_svg(ab, &opts).as_bytes())?;
            }
        }
        if emit_png {
            for (i, ab) in layout.artboards.iter().enumerate() {
                let p = indexed_path(&out_dir.join(format!("{stem}.png")), i, &ab.id, multi);
                write_file(&p, &render_artboard_png(ab, scale, &opts, None)?)?;
            }
        }
        if emit_pdf {
            let p = out_dir.join(format!("{stem}.pdf"));
            write_file(&p, &render_document_pdf(&layout, &opts, None)?)?;
        }
        eprintln!(
            "  {} -> {}",
            path.file_name().and_then(|s| s.to_str()).unwrap_or(stem),
            lint.format_compact()
        );
    }

    eprintln!(
        "Batch rendered {} file(s) to {} in {:.1} ms ({failed} with lint errors)",
        files.len(),
        out_dir.display(),
        t0.elapsed().as_secs_f64() * 1000.0
    );
    if strict && failed > 0 {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn run_bench(iterations: usize, json_out: bool) -> Result<ExitCode> {
    let iters = iterations.max(1);
    let mut rows = Vec::new();

    // Warm fontdb once before timing hot-path + report first-call cold PNG separately
    let cold_t0 = Instant::now();
    let cold_doc = parse_auto(TEMPLATES[0].source, Some("kdr"))?;
    let cold_layout = solve_document(&cold_doc)?;
    let _cold_png =
        render_artboard_png(&cold_layout.artboards[0], 1.0, &SvgOptions::default(), None)?;
    let cold_png_ms = cold_t0.elapsed().as_secs_f64() * 1000.0;

    for tpl in TEMPLATES {
        let mut parse_ms = 0.0;
        let mut layout_ms = 0.0;
        let mut lint_ms = 0.0;
        let mut svg_ms = 0.0;
        let mut png_ms = 0.0;
        let mut pdf_ms = 0.0;
        let mut svg_bytes = 0usize;
        let mut png_bytes = 0usize;
        let mut pdf_bytes = 0usize;
        let dsl_bytes = tpl.source.len();

        for _ in 0..iters {
            let t0 = Instant::now();
            let doc = parse_auto(tpl.source, Some("kdr"))?;
            parse_ms += t0.elapsed().as_secs_f64() * 1000.0;

            let t1 = Instant::now();
            let layout = solve_document(&doc)?;
            layout_ms += t1.elapsed().as_secs_f64() * 1000.0;

            let t2 = Instant::now();
            let _lint = lint_layout(&layout);
            lint_ms += t2.elapsed().as_secs_f64() * 1000.0;

            let t3 = Instant::now();
            let svg = render_artboard_svg(&layout.artboards[0], &SvgOptions::default());
            svg_ms += t3.elapsed().as_secs_f64() * 1000.0;
            svg_bytes = svg.len();

            let t4 = Instant::now();
            let png = render_artboard_png(&layout.artboards[0], 1.0, &SvgOptions::default(), None)?;
            png_ms += t4.elapsed().as_secs_f64() * 1000.0;
            png_bytes = png.len();

            let t5 = Instant::now();
            let pdf = render_document_pdf(&layout, &SvgOptions::default(), None)?;
            pdf_ms += t5.elapsed().as_secs_f64() * 1000.0;
            pdf_bytes = pdf.len();
        }

        let n = iters as f64;
        rows.push(serde_json::json!({
            "template": tpl.id,
            "size": tpl.size,
            "dsl_bytes": dsl_bytes,
            "svg_bytes": svg_bytes,
            "compression_ratio": ((svg_bytes as f64 / dsl_bytes.max(1) as f64) * 10.0).round() / 10.0,
            "parse_ms": ((parse_ms / n) * 100.0).round() / 100.0,
            "layout_ms": ((layout_ms / n) * 100.0).round() / 100.0,
            "lint_ms": ((lint_ms / n) * 100.0).round() / 100.0,
            "svg_ms": ((svg_ms / n) * 100.0).round() / 100.0,
            "png_1x_ms": ((png_ms / n) * 100.0).round() / 100.0,
            "pdf_ms": ((pdf_ms / n) * 100.0).round() / 100.0,
            "png_kb": ((png_bytes as f64 / 1024.0) * 10.0).round() / 10.0,
            "pdf_kb": ((pdf_bytes as f64 / 1024.0) * 10.0).round() / 10.0,
        }));
    }

    if json_out {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "cold_start_png_ms": (cold_png_ms * 10.0).round() / 10.0,
                "iterations": iters,
                "benchmarks": rows,
            }))?
        );
    } else {
        println!(
            "Kadro Pure-Rust Benchmark Suite ({iters} iterations/template, cold-start PNG={cold_png_ms:.1} ms)\n"
        );
        println!(
            "{:<18} {:>7} {:>7} {:>6} {:>7} {:>8} {:>7} {:>8} {:>7}",
            "Template", "DSL B", "SVG B", "Ratio", "Parse", "Layout", "SVG", "PNG 1x", "PDF"
        );
        println!("{}", "-".repeat(86));
        for r in &rows {
            println!(
                "{:<18} {:>7} {:>7} {:>5.1}x {:>6.2}ms {:>6.2}ms {:>5.2}ms {:>6.1}ms {:>5.1}ms",
                r["template"].as_str().unwrap_or(""),
                r["dsl_bytes"].as_u64().unwrap_or(0),
                r["svg_bytes"].as_u64().unwrap_or(0),
                r["compression_ratio"].as_f64().unwrap_or(0.0),
                r["parse_ms"].as_f64().unwrap_or(0.0),
                r["layout_ms"].as_f64().unwrap_or(0.0),
                r["svg_ms"].as_f64().unwrap_or(0.0),
                r["png_1x_ms"].as_f64().unwrap_or(0.0),
                r["pdf_ms"].as_f64().unwrap_or(0.0),
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn read_input(input: &str) -> Result<(String, Option<String>)> {
    if input == "-" {
        let mut buf = String::new();
        std::io::stdin().read_to_string(&mut buf)?;
        Ok((buf, None))
    } else {
        let p = Path::new(input);
        let hint = p
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase());
        Ok((std::fs::read_to_string(p)?, hint))
    }
}

fn indexed_path(base: &Path, idx: usize, slug: &str, multi: bool) -> PathBuf {
    if !multi {
        return base.to_path_buf();
    }
    let stem = base
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("artboard");
    let ext = base.extension().and_then(|s| s.to_str()).unwrap_or("svg");
    let parent = base.parent().unwrap_or_else(|| Path::new(""));
    parent.join(format!("{stem}-{}-{slug}.{ext}", idx + 1))
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, bytes)?;
    Ok(())
}
