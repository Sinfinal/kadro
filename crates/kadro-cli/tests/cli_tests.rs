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
