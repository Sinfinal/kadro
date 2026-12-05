//! Deterministic, comment-preserving canonical formatter for Kadro `.kdr` DSL files.

use kadro_core::Result;

/// Format a Kadro `.kdr` source string into canonical 2-space indented style.
///
/// Preserves `//` line comments, `/* ... */` block comments, and raw multi-line
/// triple-quoted `"""..."""` code blocks untouched, and verifies that the formatted
/// output parses cleanly.
pub fn format_kdr(src: &str) -> Result<String> {
    // Validate syntax up front so invalid DSL returns an accurate parse diagnostic.
    crate::parser::parse(src)?;

    let normalized = src.replace("\r\n", "\n").replace('\r', "\n");
    let mut out_lines: Vec<String> = Vec::new();
    let mut depth: usize = 0;
    let mut in_triple_quote = false;
    let mut in_block_comment = false;
    let mut prev_blank = false;

    for raw_line in normalized.split('\n') {
        if in_triple_quote {
            let trimmed_end = raw_line.trim_end_matches([' ', '\t']);
            if trimmed_end.trim() == "\"\"\"" {
                out_lines.push(format!("{}\"\"\"", "  ".repeat(depth)));
                in_triple_quote = false;
                prev_blank = false;
            } else {
                out_lines.push(trimmed_end.to_string());
                if contains_closing_triple_quote(trimmed_end) {
                    in_triple_quote = false;
                }
                prev_blank = false;
            }
            continue;
        }

        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            // Skip leading blanks, repeated blanks, or blanks immediately after an opener
            if !out_lines.is_empty() && !prev_blank {
                let last_opens = out_lines
                    .last()
                    .is_some_and(|l| l.ends_with('{') || l.ends_with('['));
                if !last_opens {
                    out_lines.push(String::new());
                    prev_blank = true;
                }
            }
            continue;
        }

        if in_block_comment {
            out_lines.push(format!("{}{trimmed}", "  ".repeat(depth)));
            if trimmed.contains("*/") {
                in_block_comment = false;
            }
            prev_blank = false;
            continue;
        }

        // Count leading closing braces/brackets (`}`, `]`) so closing delimiters align with opener
        let leading_closes = count_leading_closers(trimmed);
        let line_depth = depth.saturating_sub(leading_closes);

        // Remove redundant blank line immediately before a closing `}` or `]`
        if leading_closes > 0 && out_lines.last().is_some_and(String::is_empty) {
            out_lines.pop();
        }

        let clean = normalize_code_line(trimmed);
        out_lines.push(format!("{}{clean}", "  ".repeat(line_depth)));
        prev_blank = false;

        // Scan the line (ignoring strings & comments) to update depth and multiline states
        let scan = scan_line_delimiters(&clean);
        let net_after_leading =
            scan.opens as isize - (scan.closes.saturating_sub(leading_closes)) as isize;
        depth = (line_depth as isize + net_after_leading).max(0) as usize;
        if scan.ends_in_triple_quote {
            in_triple_quote = true;
        }
        if scan.ends_in_block_comment {
            in_block_comment = true;
        }
    }

    // Trim trailing blank lines
    while out_lines.last().is_some_and(String::is_empty) {
        out_lines.pop();
    }

    let mut result = out_lines.join("\n");
    if !result.is_empty() {
        result.push('\n');
    }

    // Guarantee formatted output remains 100% valid Kadro DSL
    crate::parser::parse(&result)?;
    Ok(result)
}

fn contains_closing_triple_quote(line: &str) -> bool {
    line.contains("\"\"\"")
}

fn count_leading_closers(s: &str) -> usize {
    let mut n = 0usize;
    for ch in s.chars() {
        match ch {
            '}' | ']' => n += 1,
            ' ' | '\t' => continue,
            _ => break,
        }
    }
    n
}

struct LineScan {
    opens: usize,
    closes: usize,
    ends_in_triple_quote: bool,
    ends_in_block_comment: bool,
}

fn scan_line_delimiters(line: &str) -> LineScan {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    let mut opens = 0usize;
    let mut closes = 0usize;
    let mut in_str = false;
    let mut in_triple = false;
    let mut in_block = false;

    while i < chars.len() {
        let ch = chars[i];
        if in_block {
            if ch == '*' && i + 1 < chars.len() && chars[i + 1] == '/' {
                in_block = false;
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        if in_triple {
            if ch == '"' && i + 2 < chars.len() && chars[i + 1] == '"' && chars[i + 2] == '"' {
                in_triple = false;
                i += 3;
                continue;
            }
            i += 1;
            continue;
        }
        if in_str {
            if ch == '\\' && i + 1 < chars.len() {
                i += 2;
                continue;
            }
            if ch == '"' {
                in_str = false;
            }
            i += 1;
            continue;
        }

        // Comments
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            break;
        }
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            in_block = true;
            i += 2;
            continue;
        }

        // Strings
        if ch == '"' && i + 2 < chars.len() && chars[i + 1] == '"' && chars[i + 2] == '"' {
            in_triple = true;
            i += 3;
            continue;
        }
        if ch == '"' {
            in_str = true;
            i += 1;
            continue;
        }

        match ch {
            '{' | '[' => opens += 1,
            '}' | ']' => closes += 1,
            _ => {}
        }
        i += 1;
    }

    LineScan {
        opens,
        closes,
        ends_in_triple_quote: in_triple,
        ends_in_block_comment: in_block,
    }
}

/// Lightly normalize horizontal whitespace on a trimmed code line while keeping
/// strings, comments, attribute `key=val` pairs, and punctuation crisp.
fn normalize_code_line(line: &str) -> String {
    if line.starts_with("//") || line.starts_with("/*") {
        return line.to_string();
    }

    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len() + 8);
    let mut i = 0;
    let mut in_str = false;
    let mut in_triple = false;
    let mut in_block = false;
    let mut last_was_space = false;

    while i < chars.len() {
        let ch = chars[i];

        if in_block {
            out.push(ch);
            if ch == '*' && i + 1 < chars.len() && chars[i + 1] == '/' {
                out.push('/');
                in_block = false;
                i += 2;
                last_was_space = false;
                continue;
            }
            i += 1;
            continue;
        }

        if in_triple {
            out.push(ch);
            if ch == '"' && i + 2 < chars.len() && chars[i + 1] == '"' && chars[i + 2] == '"' {
                out.push('"');
                out.push('"');
                in_triple = false;
                i += 3;
                last_was_space = false;
                continue;
            }
            i += 1;
            continue;
        }

        if in_str {
            out.push(ch);
            if ch == '\\' && i + 1 < chars.len() {
                out.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if ch == '"' {
                in_str = false;
            }
            i += 1;
            last_was_space = false;
            continue;
        }

        // Preserve trailing `// ...` comment verbatim (with a single preceding space)
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            for &c in &chars[i..] {
                out.push(c);
            }
            break;
        }

        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            in_block = true;
            out.push('/');
            out.push('*');
            i += 2;
            last_was_space = false;
            continue;
        }

        if ch == '"' && i + 2 < chars.len() && chars[i + 1] == '"' && chars[i + 2] == '"' {
            in_triple = true;
            out.push_str("\"\"\"");
            i += 3;
            last_was_space = false;
            continue;
        }

        if ch == '"' {
            in_str = true;
            out.push('"');
            i += 1;
            last_was_space = false;
            continue;
        }

        // Collapse horizontal whitespace outside strings/comments
        if ch == ' ' || ch == '\t' {
            if !last_was_space && !out.is_empty() {
                out.push(' ');
                last_was_space = true;
            }
            i += 1;
            continue;
        }

        // Ensure clean space before `{` when preceded by non-space/non-delimiter
        if ch == '{'
            && let Some(prev) = out.chars().last()
            && !matches!(prev, ' ' | '[' | '(' | '{' | '=')
        {
            out.push(' ');
        }

        // Ensure single space after `,` if followed immediately by non-space/non-closer
        if ch == ',' {
            if out.ends_with(' ') {
                out.pop();
            }
            out.push(',');
            if let Some(&next) = chars.get(i + 1)
                && !matches!(next, ' ' | '\t' | ']' | '}' | ')')
            {
                out.push(' ');
                last_was_space = true;
            } else {
                last_was_space = false;
            }
            i += 1;
            continue;
        }

        out.push(ch);
        last_was_space = false;
        i += 1;
    }

    out.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_messy_kdr_idempotently_while_preserving_comments_and_code() {
        let messy = r#"

// Top comment
theme   "obsidian"


artboard   "Demo"   size=1200x640  pad=36{
row   gap=16{
card  #a  pad=16{
text   "Hello,   World"   size=20   weight=700   // inline note
code lang="rust" """
fn main() {
    println!("keep   indent");
}
"""
}


badge "v1.7" color=#818cf8
}
connect #a -> #a style=curved
}

"#;
        let first = format_kdr(messy).unwrap();
        let second = format_kdr(&first).unwrap();
        assert_eq!(first, second, "format_kdr must be idempotent");
        assert!(first.contains("// Top comment\n"));
        assert!(first.contains("// inline note\n"));
        assert!(first.contains("    println!(\"keep   indent\");"));
        assert!(first.contains("  row gap=16 {\n"));
        assert!(first.contains("    card #a pad=16 {\n"));
        assert!(
            first.contains("      text \"Hello,   World\" size=20 weight=700 // inline note\n")
        );
    }

    #[test]
    fn formats_all_17_builtin_templates_cleanly_and_idempotently() {
        for tpl in kadro_core::TEMPLATES {
            let f1 = format_kdr(tpl.source)
                .unwrap_or_else(|e| panic!("Template `{}` failed to format: {e}", tpl.id));
            let f2 = format_kdr(&f1)
                .unwrap_or_else(|e| panic!("Template `{}` failed 2nd format pass: {e}", tpl.id));
            assert_eq!(
                f1, f2,
                "Template `{}` formatting was not idempotent",
                tpl.id
            );
        }
    }
}
