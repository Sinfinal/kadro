use kadro_core::*;
use kadro_dsl::parse_auto;
use kadro_layout::solve_document;
use kadro_lint::{lint_and_fix, lint_layout};
use kadro_render::{SvgOptions, render_artboard_png, render_artboard_svg};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Clone)]
pub struct FencedBlock {
    pub id: String,
    pub theme: Option<String>,
    pub source: String,
    pub end_line: usize,
}

/// Extract all fenced ```` ```kadro ```` or ```` ```kdr ```` blocks from a Markdown document.
pub fn extract_kadro_blocks(markdown: &str) -> Vec<FencedBlock> {
    let lines: Vec<&str> = markdown.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0usize;
    let mut auto_idx = 0usize;

    while i < lines.len() {
        let trimmed = lines[i].trim_start();
        if let Some(info) = trimmed.strip_prefix("```") {
            let info_trimmed = info.trim();
            let first_word = info_trimmed.split_whitespace().next().unwrap_or("");
            if first_word.eq_ignore_ascii_case("kadro") || first_word.eq_ignore_ascii_case("kdr") {
                auto_idx += 1;
                let mut id: Option<String> = None;
                let mut theme: Option<String> = None;
                for tok in info_trimmed.split_whitespace().skip(1) {
                    if let Some((k, v)) = tok.split_once('=') {
                        let val = v.trim_matches('"').trim_matches('\'');
                        match k.to_ascii_lowercase().as_str() {
                            "id" | "name" if !val.is_empty() => {
                                id = Some(slugify(val));
                            }
                            "theme" if !val.is_empty() => {
                                theme = Some(val.to_string());
                            }
                            _ => {}
                        }
                    }
                }
                let start_body = i + 1;
                let mut j = start_body;
                while j < lines.len() && !lines[j].trim_start().starts_with("```") {
                    j += 1;
                }
                if j < lines.len() {
                    let source = lines[start_body..j].join("\n");
                    blocks.push(FencedBlock {
                        id: id.unwrap_or_else(|| format!("diagram-{auto_idx}")),
                        theme,
                        source,
                        end_line: j,
                    });
                    i = j + 1;
                    continue;
                }
            }
        }
        i += 1;
    }

    blocks
}

#[allow(clippy::too_many_arguments)]
pub fn run_markdown(
    input: &Path,
    out_dir: &Path,
    emit_svg: bool,
    emit_png: bool,
    scale: f32,
    fix: bool,
    strict: bool,
    write_md: bool,
    theme_override: Option<&str>,
) -> Result<ExitCode> {
    let raw_md = std::fs::read_to_string(input)?;
    let blocks = extract_kadro_blocks(&raw_md);
    if blocks.is_empty() {
        eprintln!(
            "No ```kadro or ```kdr fenced blocks found in {}",
            input.display()
        );
        return Ok(ExitCode::SUCCESS);
    }

    let want_png = emit_png || !emit_svg;
    std::fs::create_dir_all(out_dir)?;

    let md_parent = input.parent().unwrap_or_else(|| Path::new(""));
    let mut failed = 0usize;
    let mut rendered_refs: Vec<(usize, String, String)> = Vec::new();

    for blk in &blocks {
        let mut doc = parse_auto(&blk.source, Some("kdr"))?;
        if let Some(th) = theme_override.or(blk.theme.as_deref()) {
            doc.theme = th.to_string();
        }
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
        let Some(ab) = layout.artboards.first() else {
            continue;
        };
        let opts = SvgOptions::default();

        let mut primary_path: Option<PathBuf> = None;
        if emit_svg {
            let p = out_dir.join(format!("{}.svg", blk.id));
            std::fs::write(&p, render_artboard_svg(ab, &opts).as_bytes())?;
            primary_path = Some(p);
        }
        if want_png {
            let p = out_dir.join(format!("{}.png", blk.id));
            let bytes = render_artboard_png(ab, scale, &opts, None)?;
            std::fs::write(&p, &bytes)?;
            primary_path = Some(p);
        }

        if let Some(pp) = primary_path {
            let rel = pp
                .strip_prefix(md_parent)
                .unwrap_or(&pp)
                .to_string_lossy()
                .replace('\\', "/");
            rendered_refs.push((blk.end_line, blk.id.clone(), rel));
        }

        eprintln!("  [md] #{} -> {}", blk.id, lint.format_compact());
    }

    if write_md && !rendered_refs.is_empty() {
        let updated = inject_markdown_embeds(&raw_md, &rendered_refs);
        std::fs::write(input, updated.as_bytes())?;
        eprintln!(
            "Updated {} with {} embedded Kadro diagram(s).",
            input.display(),
            rendered_refs.len()
        );
    }

    if strict && failed > 0 {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

/// Idempotently insert or update `<!-- kadro:start id=... --> ... <!-- kadro:end -->` embeds right after each fence.
pub fn inject_markdown_embeds(raw_md: &str, embeds: &[(usize, String, String)]) -> String {
    let lines: Vec<&str> = raw_md.lines().collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len() + embeds.len() * 4);
    let mut i = 0usize;

    while i < lines.len() {
        out.push(lines[i].to_string());
        if let Some((_, id, rel_path)) = embeds.iter().find(|(end_ln, _, _)| *end_ln == i) {
            let start_marker = format!("<!-- kadro:start id={id} -->");
            let end_marker = "<!-- kadro:end -->";
            let img_line = format!("![{id}]({rel_path})");

            // Check if an existing kadro embed block immediately follows (allowing 1 blank line)
            let mut look = i + 1;
            if look < lines.len() && lines[look].trim().is_empty() {
                look += 1;
            }
            if look < lines.len() && lines[look].trim() == start_marker {
                let mut end_idx = look + 1;
                while end_idx < lines.len() && lines[end_idx].trim() != end_marker {
                    end_idx += 1;
                }
                if end_idx < lines.len() {
                    out.push(String::new());
                    out.push(start_marker);
                    out.push(img_line);
                    out.push(end_marker.to_string());
                    i = end_idx + 1;
                    continue;
                }
            }
            out.push(String::new());
            out.push(start_marker);
            out.push(img_line);
            out.push(end_marker.to_string());
        }
        i += 1;
    }

    let mut joined = out.join("\n");
    if raw_md.ends_with('\n') {
        joined.push('\n');
    }
    joined
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_and_idempotently_embeds_kadro_markdown_fences() {
        let md = "# Doc\n\n```kadro id=arch theme=linear\nartboard \"A\" 600x300 { text \"Hi\" }\n```\n\nFooter.\n";
        let blocks = extract_kadro_blocks(md);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].id, "arch");
        assert_eq!(blocks[0].theme.as_deref(), Some("linear"));

        let embeds = vec![(
            blocks[0].end_line,
            "arch".to_string(),
            "assets/arch.png".to_string(),
        )];
        let once = inject_markdown_embeds(md, &embeds);
        assert!(once.contains("<!-- kadro:start id=arch -->"));
        assert!(once.contains("![arch](assets/arch.png)"));

        // Running a second time must be 100% idempotent!
        let blocks2 = extract_kadro_blocks(&once);
        let embeds2 = vec![(
            blocks2[0].end_line,
            "arch".to_string(),
            "assets/arch.png".to_string(),
        )];
        let twice = inject_markdown_embeds(&once, &embeds2);
        assert_eq!(once, twice);
    }
}
