//! Parser, evaluator, canonical formatter, and diagram importers (Mermaid & Graphviz DOT) for Kadro `.kdr` DSL.
//!
//! ```rust
//! use kadro_dsl::{parse_kdr, format_kdr, dot_to_kdr};
//!
//! let src = r#"theme "obsidian"
//! artboard "Hi" 640x320 { text "Hello Kadro" size=24 }"#;
//! let doc = parse_kdr(src).unwrap();
//! assert_eq!(doc.artboards.len(), 1);
//!
//! let formatted = format_kdr(src).unwrap();
//! assert_eq!(formatted, format_kdr(&formatted).unwrap());
//!
//! let dot_kdr = dot_to_kdr("digraph G { a -> b [label=\"RPC\"]; }", "obsidian").unwrap();
//! assert!(dot_kdr.contains("connect #a -> #b"));
//! ```

pub mod ast;
pub mod dot;
pub mod eval;
pub mod fmt;
pub mod grammar;
pub mod lexer;
pub mod mermaid;
pub mod parser;

use kadro_core::{Document, KadroError, Result, ThemeOverrides};

pub use dot::dot_to_kdr;
pub use fmt::format_kdr;
pub use grammar::{KADRO_DSL_SPEC, KADRO_GBNF};
pub use mermaid::mermaid_to_kdr;

/// Parse and evaluate a Kadro `.kdr` DSL source into a resolved `Document`.
pub fn parse_kdr(src: &str) -> Result<Document> {
    let program = parser::parse(src)?;
    eval::evaluate(&program)
}

/// Parse and evaluate a Kadro `.kdr` DSL source with optional external theme & Brand Kit overrides
/// so `$accent`, `$surface`, `$muted`, etc. evaluate against the active Brand Kit.
pub fn parse_kdr_with_overrides(
    src: &str,
    theme_override: Option<&str>,
    overrides: &ThemeOverrides,
) -> Result<Document> {
    let program = parser::parse(src)?;
    eval::evaluate_with_overrides(&program, theme_override, overrides)
}

/// Auto-detect and parse `.kdr`, `.json`, `.yaml`/`.yml`, Mermaid, or Graphviz DOT into a `Document`.
pub fn parse_auto(src: &str, format_hint: Option<&str>) -> Result<Document> {
    parse_auto_with_overrides(src, format_hint, None, &ThemeOverrides::default())
}

/// Auto-detect and parse `.kdr`, `.json`, `.yaml`/`.yml`, Mermaid, or Graphviz DOT with optional
/// external theme & Brand Kit overrides applied during evaluation (propagating to `$accent` etc.).
pub fn parse_auto_with_overrides(
    src: &str,
    format_hint: Option<&str>,
    theme_override: Option<&str>,
    overrides: &ThemeOverrides,
) -> Result<Document> {
    let hint = format_hint.map(|s| s.trim().to_ascii_lowercase());
    let trimmed = src.trim_start();
    let import_theme = theme_override.unwrap_or("obsidian");
    let mut doc = match hint.as_deref() {
        Some("json") => serde_json::from_str(src)?,
        Some("yaml" | "yml") => serde_yaml_ng::from_str(src)
            .map_err(|e| KadroError::Other(format!("YAML error: {e}")))?,
        Some("mermaid" | "mmd") => {
            let kdr = mermaid_to_kdr(src, import_theme)?;
            parse_kdr_with_overrides(&kdr, theme_override, overrides)?
        }
        Some("dot" | "gv" | "graphviz") => {
            let kdr = dot_to_kdr(src, import_theme)?;
            parse_kdr_with_overrides(&kdr, theme_override, overrides)?
        }
        Some("kdr" | "dsl") => parse_kdr_with_overrides(src, theme_override, overrides)?,
        _ => {
            let lower = trimmed.to_ascii_lowercase();
            if trimmed.starts_with('{') {
                serde_json::from_str(src).map_err(KadroError::from)?
            } else if lower.starts_with("digraph ")
                || lower.starts_with("digraph{")
                || lower.starts_with("strict digraph")
                || lower.starts_with("strict graph")
                || (lower.starts_with("graph ") && trimmed.contains('{'))
            {
                let kdr = dot_to_kdr(src, import_theme)?;
                parse_kdr_with_overrides(&kdr, theme_override, overrides)?
            } else if lower.starts_with("flowchart ")
                || lower.starts_with("flowchart\n")
                || lower.starts_with("flowchart\r")
                || lower.starts_with("graph ")
                || lower.starts_with("sequencediagram")
                || lower.starts_with("erdiagram")
                || lower.starts_with("statediagram")
            {
                let kdr = mermaid_to_kdr(src, import_theme)?;
                parse_kdr_with_overrides(&kdr, theme_override, overrides)?
            } else {
                parse_kdr_with_overrides(src, theme_override, overrides)?
            }
        }
    };
    if let Some(th) = theme_override {
        doc.theme = th.to_string();
    }
    doc.theme_overrides.merge(overrides);
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_builtin_templates() {
        for tpl in kadro_core::TEMPLATES {
            let doc = parse_kdr(tpl.source)
                .unwrap_or_else(|e| panic!("Template `{}` failed to parse: {e}", tpl.id));
            assert!(
                !doc.artboards.is_empty(),
                "Template `{}` produced no artboards",
                tpl.id
            );
        }
    }

    #[test]
    fn evaluates_components_variables_and_loops() {
        let src = r#"
            theme "linear"
            $accent = #6366f1
            component pill($t, $c = $accent) {
                badge $t fill=alpha($c, 0.2) color=$c
            }
            artboard "Test" 800x400 {
                row gap=12 {
                    for $i, $name in ["Alpha", "Beta", "Gamma"] {
                        use pill("$i: $name")
                    }
                }
            }
        "#;
        let doc = parse_kdr(src).unwrap();
        assert_eq!(doc.theme, "linear");
        assert_eq!(doc.artboards.len(), 1);
        assert_eq!(doc.artboards[0].children[0].children.len(), 3);
    }

    #[test]
    fn imports_mermaid_flowchart() {
        let mmd = r#"
            flowchart LR
            A[Client App] -->|HTTPS| B(API Gateway)
            B --> C[(Postgres DB)]
            B -.->|Async| D[Worker Queue]
        "#;
        let kdr = mermaid_to_kdr(mmd, "obsidian").unwrap();
        let doc = parse_kdr(&kdr).unwrap();
        assert_eq!(doc.artboards[0].connectors.len(), 3);
    }

    #[test]
    fn imports_mermaid_erd_and_state() {
        let erd = r#"
            erDiagram
            USER {
                uuid id PK
                string email
            }
            ORDER {
                uuid id PK
                uuid user_id FK
                decimal total
            }
            USER ||--o{ ORDER : places
        "#;
        let erd_doc = parse_auto(erd, None).unwrap();
        assert_eq!(erd_doc.artboards[0].connectors.len(), 1);
        assert_eq!(
            erd_doc.artboards[0].connectors[0].arrow,
            kadro_core::ArrowKind::Crow
        );

        let st = r#"
            stateDiagram-v2
            [*] --> Idle
            Idle --> Running : start
            Running --> Done : ok
            Done --> [*]
        "#;
        let st_doc = parse_auto(st, None).unwrap();
        assert_eq!(st_doc.artboards[0].connectors.len(), 4);

        let dot = r#"
            digraph G {
                rankdir=LR;
                a [label="API Gateway"];
                b [label="Worker Pool"];
                c [label="Postgres"];
                a -> b [label="gRPC"];
                b -> c [label="SQL", style=dashed];
            }
        "#;
        let dot_doc = parse_auto(dot, None).unwrap();
        assert_eq!(dot_doc.artboards[0].connectors.len(), 2);
        assert!(dot_doc.artboards[0].connectors[1].dashed);

        let undirected = "graph Mesh { a [label=\"Node A\"]; b [label=\"Node B\"]; a -- b; }";
        let u_doc = parse_auto(undirected, None).unwrap();
        assert_eq!(u_doc.artboards[0].connectors.len(), 1);
    }

    #[test]
    fn parses_v1_1_widgets_and_trailing_commas() {
        let src = r#"
            theme "obsidian"
            artboard "Widgets" 1200x760 pad=36 gap=18 {
                row gap=16 {
                    stat label="Latency" value="2.5 ms" delta="-74x" trend=[131, 40, 12, 2.5,] color=#10b981 grow=1
                    qr "https://github.com/Sinfinal/kadro" size=96 label="GitHub"
                }
                callout type=tip title="Pure Rust" text="Zero Chromium, zero Node, zero Python."
                timeline dir=horizontal items=[
                    { date: "v1.0", title: "Core", status: "done", },
                    { date: "v1.1", title: "Widgets", status: "active", },
                ]
                tree title="kadro/" items=[
                    "crates/",
                    "  kadro-core/ # IR & Themes",
                    "Cargo.toml    # Workspace",
                ]
            }
        "#;
        let doc = parse_kdr(src).unwrap();
        assert_eq!(doc.artboards[0].children.len(), 4);
    }

    #[test]
    fn parses_brand_kit_theme_override_block_and_propagates_accent_token() {
        let src = r#"
            theme "obsidian" {
                accent = #f97316
                surface = #171311
                radius = 18
            }
            artboard "Brand" 640x320 {
                card pad=16 {
                    badge "Solar" color=$accent
                }
            }
        "#;
        let doc = parse_kdr(src).unwrap();
        let resolved = doc.resolved_theme();
        assert_eq!(resolved.accent.to_hex(), "#f97316");
        assert_eq!(resolved.surface.to_hex(), "#171311");
        assert_eq!(resolved.default_radius, 18.0);
        // Formatter preserves theme override block cleanly
        let formatted = format_kdr(src).unwrap();
        assert_eq!(formatted, format_kdr(&formatted).unwrap());
    }
}
