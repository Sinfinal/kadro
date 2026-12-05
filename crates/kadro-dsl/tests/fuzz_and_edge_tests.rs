use kadro_dsl::{mermaid_to_kdr, parse_auto, parse_kdr};

#[test]
fn handles_empty_and_comment_only_inputs_gracefully() {
    for src in [
        "",
        "   \n\t\r\n  ",
        "// just a comment\n// second comment",
        "/* block comment */",
        "theme \"obsidian\"",
    ] {
        let doc = parse_kdr(src).unwrap();
        assert!(doc.artboards.is_empty());
    }
}

#[test]
fn rejects_malformed_dsl_with_clean_errors_never_panicking() {
    let cases = [
        "artboard \"Unclosed\" { text \"hi",
        "artboard \"Missing brace\" 800x600 { card { text \"hi\"",
        "artboard \"Extra brace\" 800x600 { } } }",
        "artboard \"UnknownTag\" 800x600 { spaceship \"Mars\" }",
        "$x = 1 / 0\nartboard \"Div0\" 800x400 { text \"$x\" }",
        "artboard \"Undef\" 800x400 { text $not_defined }",
        "artboard \"BadFn\" 800x400 { card fill=nope(1, 2) {} }",
        "artboard \"BadColor\" 800x400 { card fill=alpha(123, 0.5) {} }",
        "artboard \"BadConnect\" 800x400 { connect #a #b }",
        "component a() { use a() }\nartboard \"Rec\" 400x400 { use a() }",
        "artboard \"Nest\" 400x400 { artboard \"Inner\" 200x200 {} }",
        "\"\"\"unclosed triple quote",
        "code lang=\"rust\" { \"\"\"unterminated",
        "artboard \"NegOp\" 400x400 { $x = -\"hello\" }",
        "artboard \"MapErr\" 400x400 { chart series=[{123: 456}] }",
        "\0\0\0\x01\x02invalid binary bytes",
    ];
    for c in cases {
        let _ = parse_auto(c, None);
    }
}

#[test]
fn enforces_for_loop_safety_cap() {
    let items: Vec<String> = (0..1005).map(|i| i.to_string()).collect();
    let src = format!(
        "artboard \"Cap\" 400x400 {{ for $i in [{}] {{ text \"$i\" }} }}",
        items.join(",")
    );
    let err = parse_kdr(&src).unwrap_err().to_string();
    assert!(err.contains("safety limit"), "unexpected error: {err}");
}

#[test]
fn handles_unicode_cjk_emoji_and_escape_sequences() {
    let src = r#"
        theme "obsidian"
        artboard "中文架构图 🚀" size=1200x600 pad=36 gap=16 {
            text "纯 Rust 无头矢量引擎 — \"零依赖\" \\ 100% 确定性\n第二行测试 日本語 한국어" size=20
            badge "支持 CJK & Emoji ✨" icon="sparkles"
            callout type=tip title="提示：自动换行" text="这是一段包含中英文混排（Flexbox + CSS Grid）以及数字 12345 的长文本。"
        }
    "#;
    let doc = parse_kdr(src).unwrap();
    assert_eq!(doc.artboards.len(), 1);
    assert_eq!(doc.artboards[0].children.len(), 3);
}

#[test]
fn handles_mermaid_edge_cases_cycles_self_loops_and_empty() {
    // Empty mermaid -> clean error
    assert!(mermaid_to_kdr("flowchart LR\n%% only comment", "obsidian").is_err());
    assert!(mermaid_to_kdr("sequenceDiagram\n%% empty", "obsidian").is_err());
    assert!(mermaid_to_kdr("erDiagram\n%% empty", "obsidian").is_err());
    assert!(mermaid_to_kdr("stateDiagram-v2\n%% empty", "obsidian").is_err());

    // Cyclic flowchart + self-loop -> must terminate and parse cleanly!
    let cyclic = r#"
        flowchart TD
        A[Start] --> B[Process]
        B --> C[Retry]
        C --> A
        B --> B
    "#;
    let kdr = mermaid_to_kdr(cyclic, "linear").unwrap();
    let doc = parse_kdr(&kdr).unwrap();
    assert_eq!(doc.artboards[0].connectors.len(), 4);

    // Cyclic stateDiagram-v2
    let st_cycle = r#"
        stateDiagram-v2
        [*] --> Ready
        Ready --> Busy : work
        Busy --> Ready : done
        Busy --> [*] : abort
    "#;
    let doc2 = parse_auto(st_cycle, None).unwrap();
    assert_eq!(doc2.artboards[0].connectors.len(), 4);
}

#[test]
fn deterministic_mutation_fuzzer_never_panics_over_300_inputs() {
    let seeds = [
        kadro_core::TEMPLATES[0].source,
        kadro_core::TEMPLATES[1].source,
        kadro_core::TEMPLATES[13].source,
        kadro_core::TEMPLATES[14].source,
    ];
    let alphabet = b"abcdefghijklmnopqrstuvwxyz0123456789#\"{}[](),:=-+*/$ \n\t.";
    let mut rng: u64 = 0xDEAD_BEEF_CAFE_BABEu64;
    let mut next_u64 = || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };

    for iter in 0..300 {
        let base = seeds[iter % seeds.len()];
        let mut bytes = base.as_bytes().to_vec();
        let ops = (next_u64() % 8) + 1;
        for _ in 0..ops {
            if bytes.is_empty() {
                break;
            }
            let pos = (next_u64() as usize) % bytes.len();
            match next_u64() % 4 {
                0 => {
                    // Replace random byte
                    bytes[pos] = alphabet[(next_u64() as usize) % alphabet.len()];
                }
                1 => {
                    // Truncate at random point
                    bytes.truncate(pos);
                }
                2 => {
                    // Insert random token char
                    bytes.insert(pos, alphabet[(next_u64() as usize) % alphabet.len()]);
                }
                _ => {
                    // Delete slice
                    let end = (pos + ((next_u64() % 16) as usize)).min(bytes.len());
                    bytes.drain(pos..end);
                }
            }
        }
        let mutated = String::from_utf8_lossy(&bytes);
        let _ = parse_auto(&mutated, None);
    }
}
