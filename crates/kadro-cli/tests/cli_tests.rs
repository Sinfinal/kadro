use std::io::Write;
use std::process::{Command, Stdio};

fn kadro_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_kadro"))
}

#[test]
fn cli_eval_stdin_to_svg_stdout() {
    let mut child = kadro_bin()
        .args(["eval", "--fix", "--strict"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"theme \"obsidian\"\nartboard \"Pipe\" 600x300 { text \"Hello CLI\" size=28 }")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let svg = String::from_utf8_lossy(&out.stdout);
    assert!(svg.starts_with("<svg ") && svg.contains("Hello CLI"));
}

#[test]
fn cli_catalog_and_spec_subcommands() {
    let themes = kadro_bin()
        .args(["catalog", "themes", "--json"])
        .output()
        .unwrap();
    assert!(themes.status.success());
    let arr: serde_json::Value = serde_json::from_slice(&themes.stdout).unwrap();
    assert_eq!(arr.as_array().unwrap().len(), 12);

    let gbnf = kadro_bin().args(["spec", "--gbnf"]).output().unwrap();
    assert!(gbnf.status.success());
    assert!(String::from_utf8_lossy(&gbnf.stdout).contains("artboard-stmt"));
}

#[test]
fn cli_mcp_stdio_roundtrip() {
    let mut child = kadro_bin()
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let reqs = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"catalog","arguments":{"kind":"themes"}}}"#,
        "\n"
    );
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(reqs.as_bytes())
        .unwrap();
    drop(child.stdin.take());

    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[0].contains("\"kadro\""));
    assert!(lines[1].contains("\"render\""));
    assert!(lines[2].contains("obsidian"));
}

#[test]
fn cli_init_render_lint_inspect_diff_workflow() {
    let dir = std::env::temp_dir().join(format!("kadro_cli_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let kdr_a = dir.join("a.kdr");
    let kdr_b = dir.join("b.kdr");
    let png_a = dir.join("a.png");
    let pdf_a = dir.join("a.pdf");
    let tsx_a = dir.join("A.tsx");
    let html_a = dir.join("a.html");
    let tok_a = dir.join("tokens.json");
    let diff_png = dir.join("diff.png");

    // init
    let st = kadro_bin()
        .args(["init", "og-card", "--out", kdr_a.to_str().unwrap()])
        .status()
        .unwrap();
    assert!(st.success());

    // render multi-format
    let st = kadro_bin()
        .args([
            "render",
            kdr_a.to_str().unwrap(),
            "--strict",
            "--scale",
            "1",
            "--png",
            png_a.to_str().unwrap(),
            "--pdf",
            pdf_a.to_str().unwrap(),
            "--tsx",
            tsx_a.to_str().unwrap(),
            "--html",
            html_a.to_str().unwrap(),
            "--tokens",
            tok_a.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(st.success());
    assert!(
        png_a.exists() && pdf_a.exists() && tsx_a.exists() && html_a.exists() && tok_a.exists()
    );

    // inspect --json
    let insp = kadro_bin()
        .args(["inspect", kdr_a.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(insp.status.success());
    let val: serde_json::Value = serde_json::from_slice(&insp.stdout).unwrap();
    assert_eq!(val["lint"]["passed"], true);

    // diff identical -> SSIM == 1.0 passes threshold 0.999
    std::fs::copy(&kdr_a, &kdr_b).unwrap();
    let diff_ok = kadro_bin()
        .args([
            "diff",
            kdr_a.to_str().unwrap(),
            kdr_b.to_str().unwrap(),
            "--out",
            diff_png.to_str().unwrap(),
            "--threshold",
            "0.999",
        ])
        .status()
        .unwrap();
    assert!(diff_ok.success());
    assert!(diff_png.exists());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_og_and_css_tokens_and_mermaid_import() {
    let dir = std::env::temp_dir().join(format!("kadro_cli_v11_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let og_svg = dir.join("og.svg");
    let og_kdr = dir.join("og.kdr");
    let css_tok = dir.join("tokens.css");

    let st = kadro_bin()
        .args([
            "og",
            "--title",
            "Kadro CLI Test",
            "--subtitle",
            "Pure-Rust headless Figma",
            "--stat",
            "Latency=1.7ms",
            "--qr",
            "https://github.com/Sinfinal/kadro",
            "--svg",
            og_svg.to_str().unwrap(),
            "--emit-kdr",
            og_kdr.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(st.success());
    let svg_txt = std::fs::read_to_string(&og_svg).unwrap();
    assert!(svg_txt.contains("Kadro CLI Test") && svg_txt.contains("1.7ms"));
    assert!(og_kdr.exists());

    let st2 = kadro_bin()
        .args([
            "render",
            og_kdr.to_str().unwrap(),
            "--css-tokens",
            css_tok.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(st2.success());
    let css = std::fs::read_to_string(&css_tok).unwrap();
    assert!(css.contains("--kadro-accent:") && css.contains("@theme"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_strict_lint_failure_diff_threshold_failure_and_batch() {
    let dir = std::env::temp_dir().join(format!("kadro_cli_v13_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let in_dir = dir.join("in");
    let out_dir = dir.join("out");
    std::fs::create_dir_all(&in_dir).unwrap();

    // 1. Intentionally broken contrast scene must fail `lint --strict` with non-zero exit
    let broken = dir.join("broken.kdr");
    std::fs::write(
        &broken,
        "theme \"obsidian\"\nartboard \"Bad\" 500x200 pad=24 { card { text \"Unreadable\" size=14 color=#161b2a } }",
    )
    .unwrap();
    let bad_st = kadro_bin()
        .args(["lint", broken.to_str().unwrap(), "--strict"])
        .status()
        .unwrap();
    assert!(
        !bad_st.success(),
        "`lint --strict` should exit non-zero on contrast error"
    );

    // With --fix --strict it must succeed
    let fixed_st = kadro_bin()
        .args(["lint", broken.to_str().unwrap(), "--fix", "--strict"])
        .status()
        .unwrap();
    assert!(
        fixed_st.success(),
        "`lint --fix --strict` should repair contrast error"
    );

    // 2. Visually distinct scenes must fail `diff --threshold 0.999`
    let s1 = in_dir.join("scene1.kdr");
    let s2 = in_dir.join("scene2.kdr");
    std::fs::write(
        &s1,
        "theme \"obsidian\"\nartboard \"S\" 400x200 pad=24 { text \"Alpha\" size=32 }",
    )
    .unwrap();
    std::fs::write(&s2, "theme \"paper\"\nartboard \"S\" 400x200 pad=24 { text \"Beta Completely Different\" size=32 }").unwrap();
    let diff_fail = kadro_bin()
        .args([
            "diff",
            s1.to_str().unwrap(),
            s2.to_str().unwrap(),
            "--threshold",
            "0.999",
        ])
        .status()
        .unwrap();
    assert!(
        !diff_fail.success(),
        "`diff --threshold 0.999` should fail on distinct themes"
    );

    // 3. `batch` renders all scenes in directory
    let batch_st = kadro_bin()
        .args([
            "batch",
            in_dir.to_str().unwrap(),
            "--out-dir",
            out_dir.to_str().unwrap(),
            "--svg",
            "--fix",
            "--strict",
        ])
        .status()
        .unwrap();
    assert!(batch_st.success());
    assert!(out_dir.join("scene1.svg").exists() && out_dir.join("scene2.svg").exists());

    // 4. `watch --once` renders single file + HTML presenter deck cleanly
    let watch_out = dir.join("watch_out");
    let watch_st = kadro_bin()
        .args([
            "watch",
            s1.to_str().unwrap(),
            "--out-dir",
            watch_out.to_str().unwrap(),
            "--svg",
            "--html",
            "--fix",
            "--strict",
            "--once",
        ])
        .status()
        .unwrap();
    assert!(watch_st.success());
    let html_txt = std::fs::read_to_string(watch_out.join("scene1.html")).unwrap();
    assert!(html_txt.contains("Kadro Presenter") && html_txt.contains("toggleGrid"));

    // 5. `kadro md --write --strict` extracts fenced ```kadro blocks, renders SVG, and embeds idempotently
    let md_path = dir.join("GUIDE.md");
    let md_assets = dir.join("diagrams");
    std::fs::write(
        &md_path,
        "# Guide\n\n```kadro id=flow\ntheme \"obsidian\"\nartboard \"Flow\" 600x240 pad=24 {\n  text \"Markdown Embedded!\" size=24 weight=700\n}\n```\n",
    )
    .unwrap();
    let md_st = kadro_bin()
        .args([
            "md",
            md_path.to_str().unwrap(),
            "--out-dir",
            md_assets.to_str().unwrap(),
            "--svg",
            "--fix",
            "--strict",
            "--write",
        ])
        .status()
        .unwrap();
    assert!(md_st.success());
    assert!(md_assets.join("flow.svg").exists());
    let updated_md = std::fs::read_to_string(&md_path).unwrap();
    assert!(updated_md.contains("<!-- kadro:start id=flow -->"));
    assert!(updated_md.contains("![flow](diagrams/flow.svg)"));

    // 6. `kadro chart` CSV -> SVG + `kadro import --from dot` + `kadro spec --schema`
    let csv_path = dir.join("metrics.csv");
    let chart_svg = dir.join("chart.svg");
    std::fs::write(
        &csv_path,
        "Quarter,ARR,Target\nQ1,120,100\nQ2,185,160\nQ3,260,220\n",
    )
    .unwrap();
    let chart_st = kadro_bin()
        .args([
            "chart",
            csv_path.to_str().unwrap(),
            "--type",
            "bar",
            "--title",
            "Quarterly ARR",
            "--unit",
            "k$",
            "--svg",
            chart_svg.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(chart_st.success());
    let ch_txt = std::fs::read_to_string(&chart_svg).unwrap();
    assert!(ch_txt.contains("Quarterly ARR") && ch_txt.contains("Q3"));

    let dot_path = dir.join("deps.dot");
    let dot_kdr = dir.join("deps.kdr");
    std::fs::write(
        &dot_path,
        "digraph D { a [label=\"App\"]; b [label=\"DB\"]; a -> b [label=\"TCP\"]; }",
    )
    .unwrap();
    let dot_st = kadro_bin()
        .args([
            "import",
            dot_path.to_str().unwrap(),
            "--from",
            "dot",
            "--out",
            dot_kdr.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(dot_st.success());
    assert!(
        std::fs::read_to_string(&dot_kdr)
            .unwrap()
            .contains("connect #a -> #b")
    );

    let schema_out = kadro_bin().args(["spec", "--schema"]).output().unwrap();
    assert!(schema_out.status.success());
    let schema_val: serde_json::Value = serde_json::from_slice(&schema_out.stdout).unwrap();
    assert_eq!(schema_val["title"], "Kadro Scene Document");

    // 7. `kadro fmt --check` -> `--write` -> `--check` roundtrip
    let messy = dir.join("messy.kdr");
    std::fs::write(
        &messy,
        "theme \"obsidian\"\nartboard \"Fmt\" 400x200{\ntext \"Hi\" size=18\n}\n",
    )
    .unwrap();
    let chk_fail = kadro_bin()
        .args(["fmt", messy.to_str().unwrap(), "--check"])
        .status()
        .unwrap();
    assert!(
        !chk_fail.success(),
        "`fmt --check` should fail on unformatted file"
    );
    let fmt_ok = kadro_bin()
        .args(["fmt", messy.to_str().unwrap(), "--write"])
        .status()
        .unwrap();
    assert!(fmt_ok.success());
    let chk_pass = kadro_bin()
        .args(["fmt", messy.to_str().unwrap(), "--check"])
        .status()
        .unwrap();
    assert!(
        chk_pass.success(),
        "`fmt --check` should succeed after `--write`"
    );

    // 8. `kadro themes` multi-theme comparison contact sheet (SVG + JSON)
    let sheet_svg = dir.join("sheet.svg");
    let themes_out = kadro_bin()
        .args([
            "themes",
            messy.to_str().unwrap(),
            "--themes",
            "obsidian,paper",
            "--svg",
            sheet_svg.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(themes_out.status.success());
    let tv: serde_json::Value = serde_json::from_slice(&themes_out.stdout).unwrap();
    assert_eq!(tv["ok"], true);
    assert_eq!(tv["themes"].as_array().unwrap().len(), 2);
    let sheet_txt = std::fs::read_to_string(&sheet_svg).unwrap();
    assert!(sheet_txt.contains("OBSIDIAN") && sheet_txt.contains("PAPER"));

    // 9. `kadro doctor --json` runtime health self-test
    let doc_out = kadro_bin().args(["doctor", "--json"]).output().unwrap();
    assert!(doc_out.status.success());
    let doc_v: serde_json::Value = serde_json::from_slice(&doc_out.stdout).unwrap();
    assert_eq!(doc_v["ok"], true);
    assert_eq!(doc_v["catalog"]["templates"], 20);
    assert_eq!(doc_v["embedded_fonts"]["count"], 5);

    // 10. `kadro completions` + `kadro eval --interactive`
    for sh in ["bash", "zsh", "fish", "powershell"] {
        let comp = kadro_bin().args(["completions", sh]).output().unwrap();
        assert!(comp.status.success(), "completions {sh} failed");
        let txt = String::from_utf8(comp.stdout).unwrap();
        assert!(txt.contains("kadro") && txt.contains("doctor"));
    }
    let inter = kadro_bin()
        .args([
            "eval",
            "-e",
            "artboard \"A11y\" 600x240 { card #c pad=16 { badge \"Live\" } }",
            "--interactive",
        ])
        .output()
        .unwrap();
    assert!(inter.status.success());
    let inter_svg = String::from_utf8(inter.stdout).unwrap();
    assert!(
        inter_svg.contains(r#"role="img""#) && inter_svg.contains("<title>Badge: Live</title>")
    );

    // 11. `--brand brand.json` custom Brand Kit override + CSS token propagation
    let brand_json = dir.join("brand.json");
    let brand_css = dir.join("brand.css");
    std::fs::write(
        &brand_json,
        r##"{"base":"obsidian","accent":"#f97316","radius":18}"##,
    )
    .unwrap();
    let brand_st = kadro_bin()
        .args([
            "render",
            messy.to_str().unwrap(),
            "--brand",
            brand_json.to_str().unwrap(),
            "--css-tokens",
            brand_css.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(brand_st.success());
    let bcss = std::fs::read_to_string(&brand_css).unwrap();
    assert!(bcss.contains("--kadro-accent: #f97316;") && bcss.contains("--kadro-radius: 18px;"));

    // 12. `kadro brand` 1-command Brand Kit scaffolder + CSS + WCAG preview SVG
    let gen_brand = dir.join("acme.json");
    let gen_css = dir.join("acme.css");
    let gen_svg = dir.join("acme-guide.svg");
    let brand_gen_st = kadro_bin()
        .args([
            "brand",
            "--name",
            "Acme Cloud",
            "--base",
            "obsidian",
            "--accent",
            "#ec4899",
            "--radius",
            "16",
            "--out",
            gen_brand.to_str().unwrap(),
            "--css",
            gen_css.to_str().unwrap(),
            "--svg",
            gen_svg.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(brand_gen_st.success());
    assert!(
        std::fs::read_to_string(&gen_brand)
            .unwrap()
            .contains("#ec4899")
    );
    assert!(
        std::fs::read_to_string(&gen_css)
            .unwrap()
            .contains("--kadro-accent: #ec4899;")
    );
    assert!(
        std::fs::read_to_string(&gen_svg)
            .unwrap()
            .contains("Acme Cloud")
    );

    // 13. `kadro batch` skips non-scene JSONs (like brand.json / package.json) and supports `--brand` + `--interactive`
    let batch_in = dir.join("batch_in");
    let batch_out = dir.join("batch_out");
    std::fs::create_dir_all(&batch_in).unwrap();
    std::fs::write(
        batch_in.join("scene.kdr"),
        "theme \"obsidian\"\nartboard \"BatchCard\" 600x260 {\n  card #c pad=16 { badge \"Tagged\" color=$accent }\n}\n",
    )
    .unwrap();
    // Non-scene JSONs living alongside .kdr scenes must be cleanly skipped
    std::fs::write(
        batch_in.join("brand-kit.json"),
        r##"{"base":"obsidian","accent":"#14b8a6","radius":14}"##,
    )
    .unwrap();
    std::fs::write(batch_in.join("package.json"), r#"{"name":"docs-site"}"#).unwrap();
    // Valid Scene IR JSON must still be rendered
    let ir_doc = kadro_dsl::parse_kdr(
        "theme \"obsidian\"\nartboard \"IR\" 480x220 {\n  text \"From IR\" size=20\n}\n",
    )
    .unwrap();
    std::fs::write(
        batch_in.join("ir-scene.json"),
        serde_json::to_string_pretty(&ir_doc).unwrap(),
    )
    .unwrap();
    let batch_st = kadro_bin()
        .args([
            "batch",
            batch_in.to_str().unwrap(),
            "--out-dir",
            batch_out.to_str().unwrap(),
            "--brand",
            batch_in.join("brand-kit.json").to_str().unwrap(),
            "--svg",
            "--interactive",
            "--fix",
            "--strict",
        ])
        .status()
        .unwrap();
    assert!(
        batch_st.success(),
        "`kadro batch` should skip non-scene JSONs and render scenes with --brand"
    );
    let batch_scene_svg = std::fs::read_to_string(batch_out.join("scene.svg")).unwrap();
    assert!(
        batch_scene_svg.contains("#14b8a6"),
        "expected Brand Kit accent #14b8a6 in batch SVG"
    );
    assert!(
        batch_scene_svg.contains("role=\"img\""),
        "expected interactive ARIA role in batch SVG"
    );
    assert!(batch_out.join("ir-scene.svg").exists());
    assert!(!batch_out.join("brand-kit.svg").exists());
    assert!(!batch_out.join("package.svg").exists());

    // 14. `kadro watch --once` also skips non-scene JSONs and applies `--brand`
    let watch_out = dir.join("watch_out");
    let watch_st = kadro_bin()
        .args([
            "watch",
            batch_in.to_str().unwrap(),
            "--out-dir",
            watch_out.to_str().unwrap(),
            "--brand",
            batch_in.join("brand-kit.json").to_str().unwrap(),
            "--svg",
            "--fix",
            "--strict",
            "--once",
        ])
        .status()
        .unwrap();
    assert!(watch_st.success());
    assert!(watch_out.join("scene.svg").exists());
    assert!(!watch_out.join("brand-kit.svg").exists());

    let _ = std::fs::remove_dir_all(&dir);
}
