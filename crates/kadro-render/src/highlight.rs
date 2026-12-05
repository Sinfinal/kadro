use kadro_core::{Color, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SynToken {
    Plain,
    Keyword,
    Type,
    String,
    Number,
    Comment,
    Function,
    Operator,
    Variable,
    DiffAdd,
    DiffDel,
}

#[derive(Debug, Clone)]
pub struct SpanToken {
    pub text: String,
    pub kind: SynToken,
}

pub fn token_color(kind: SynToken, theme: &Theme) -> Color {
    if theme.dark {
        match kind {
            SynToken::Plain => Color::rgb(226, 232, 240),
            SynToken::Keyword => Color::rgb(192, 132, 252),
            SynToken::Type => Color::rgb(56, 189, 248),
            SynToken::String => Color::rgb(110, 231, 183),
            SynToken::Number => Color::rgb(251, 191, 36),
            SynToken::Comment => Color::rgb(100, 116, 139),
            SynToken::Function => Color::rgb(129, 140, 248),
            SynToken::Operator => Color::rgb(148, 163, 184),
            SynToken::Variable => Color::rgb(244, 114, 182),
            SynToken::DiffAdd => Color::rgb(74, 222, 128),
            SynToken::DiffDel => Color::rgb(251, 113, 133),
        }
    } else {
        match kind {
            SynToken::Plain => Color::rgb(30, 41, 59),
            SynToken::Keyword => Color::rgb(124, 58, 237),
            SynToken::Type => Color::rgb(2, 132, 199),
            SynToken::String => Color::rgb(5, 150, 105),
            SynToken::Number => Color::rgb(180, 83, 9),
            SynToken::Comment => Color::rgb(100, 116, 139),
            SynToken::Function => Color::rgb(79, 70, 229),
            SynToken::Operator => Color::rgb(71, 85, 105),
            SynToken::Variable => Color::rgb(190, 24, 93),
            SynToken::DiffAdd => Color::rgb(21, 128, 61),
            SynToken::DiffDel => Color::rgb(185, 28, 28),
        }
    }
}

pub fn highlight_line(line: &str, lang: &str) -> Vec<SpanToken> {
    let lang = lang.trim().to_ascii_lowercase();

    // Terminal / shell prompt and success lines
    if matches!(lang.as_str(), "bash" | "sh" | "zsh" | "shell" | "terminal") {
        let trimmed = line.trim_start();
        if trimmed.starts_with("✓") || trimmed.starts_with("✔") || trimmed.starts_with("PASS") {
            return vec![SpanToken {
                text: line.to_string(),
                kind: SynToken::DiffAdd,
            }];
        }
        if trimmed.starts_with("✗") || trimmed.starts_with("ERR") || trimmed.starts_with("FAIL") {
            return vec![SpanToken {
                text: line.to_string(),
                kind: SynToken::DiffDel,
            }];
        }
        if trimmed.starts_with('#') {
            return vec![SpanToken {
                text: line.to_string(),
                kind: SynToken::Comment,
            }];
        }
    }

    if lang == "diff" {
        if line.starts_with('+') {
            return vec![SpanToken {
                text: line.to_string(),
                kind: SynToken::DiffAdd,
            }];
        }
        if line.starts_with('-') {
            return vec![SpanToken {
                text: line.to_string(),
                kind: SynToken::DiffDel,
            }];
        }
    }

    let keywords: &[&str] = match lang.as_str() {
        "rust" | "rs" => &[
            "fn", "pub", "let", "mut", "struct", "enum", "impl", "trait", "for", "in", "if",
            "else", "match", "return", "break", "continue", "use", "mod", "const", "async",
            "await", "where", "type", "self", "Self", "true", "false", "loop", "while",
        ],
        "ts" | "tsx" | "typescript" | "js" | "jsx" | "javascript" => &[
            "const",
            "let",
            "var",
            "function",
            "return",
            "export",
            "import",
            "from",
            "type",
            "interface",
            "async",
            "await",
            "if",
            "else",
            "for",
            "of",
            "in",
            "class",
            "new",
            "true",
            "false",
            "null",
            "undefined",
        ],
        "py" | "python" => &[
            "def", "class", "return", "import", "from", "as", "if", "elif", "else", "for", "in",
            "while", "with", "async", "await", "True", "False", "None", "yield", "try", "except",
        ],
        "go" | "golang" => &[
            "func",
            "package",
            "import",
            "type",
            "struct",
            "interface",
            "return",
            "if",
            "else",
            "for",
            "range",
            "go",
            "defer",
            "chan",
            "select",
            "var",
            "const",
            "nil",
            "true",
            "false",
        ],
        "kdr" | "kadro" => &[
            "theme",
            "artboard",
            "component",
            "use",
            "for",
            "in",
            "connect",
            "row",
            "col",
            "grid",
            "stack",
            "card",
            "frame",
            "text",
            "badge",
            "icon",
            "chart",
            "code",
            "window",
            "table",
            "progress",
            "avatar",
            "kbd",
            "divider",
            "spacer",
            "true",
            "false",
        ],
        "sql" => &[
            "SELECT",
            "FROM",
            "WHERE",
            "JOIN",
            "ON",
            "GROUP",
            "BY",
            "ORDER",
            "INSERT",
            "INTO",
            "VALUES",
            "UPDATE",
            "SET",
            "CREATE",
            "TABLE",
            "INDEX",
            "PRIMARY",
            "KEY",
            "NOT",
            "NULL",
            "DEFAULT",
            "UNIQUE",
            "REFERENCES",
        ],
        "bash" | "sh" | "zsh" | "shell" => &[
            "kadro", "cargo", "npx", "curl", "git", "gh", "cd", "export", "echo",
        ],
        _ => &[],
    };

    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];

        // Comments: // or # (for python/yaml/kdr/shell) or -- (for sql)
        if (ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/')
            || (ch == '#' && matches!(lang.as_str(), "py" | "python" | "yaml" | "yml" | "toml"))
            || (ch == '-' && i + 1 < chars.len() && chars[i + 1] == '-' && lang == "sql")
        {
            let rest: String = chars[i..].iter().collect();
            out.push(SpanToken {
                text: rest,
                kind: SynToken::Comment,
            });
            break;
        }

        // Strings
        if ch == '"' || ch == '\'' || ch == '`' {
            let quote = ch;
            let mut s = String::new();
            s.push(ch);
            i += 1;
            while i < chars.len() {
                let c = chars[i];
                s.push(c);
                i += 1;
                if c == '\\' && i < chars.len() {
                    s.push(chars[i]);
                    i += 1;
                } else if c == quote {
                    break;
                }
            }
            out.push(SpanToken {
                text: s,
                kind: SynToken::String,
            });
            continue;
        }

        // $variables or --flags
        if ch == '$' {
            let mut s = String::from("$");
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                s.push(chars[i]);
                i += 1;
            }
            out.push(SpanToken {
                text: s,
                kind: SynToken::Variable,
            });
            continue;
        }

        // CLI flags --foo
        if ch == '-'
            && i + 1 < chars.len()
            && chars[i + 1] == '-'
            && matches!(lang.as_str(), "bash" | "sh" | "zsh" | "shell")
        {
            let mut s = String::new();
            while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '=' {
                s.push(chars[i]);
                i += 1;
            }
            out.push(SpanToken {
                text: s,
                kind: SynToken::Type,
            });
            continue;
        }

        // Hex color literal #6366f1
        if ch == '#' && i + 1 < chars.len() && chars[i + 1].is_ascii_alphanumeric() {
            let mut s = String::from("#");
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '-')
            {
                s.push(chars[i]);
                i += 1;
            }
            out.push(SpanToken {
                text: s,
                kind: SynToken::Number,
            });
            continue;
        }

        // Numbers
        if ch.is_ascii_digit() {
            let mut s = String::new();
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || chars[i] == '.'
                    || chars[i] == '_'
                    || chars[i] == '%')
            {
                s.push(chars[i]);
                i += 1;
            }
            out.push(SpanToken {
                text: s,
                kind: SynToken::Number,
            });
            continue;
        }

        // Identifiers / keywords / types / functions
        if ch.is_ascii_alphabetic() || ch == '_' {
            let mut s = String::new();
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                s.push(chars[i]);
                i += 1;
            }
            let next_is_paren = i < chars.len() && chars[i] == '(';
            let kind = if keywords.contains(&s.as_str()) {
                SynToken::Keyword
            } else if next_is_paren {
                SynToken::Function
            } else if s.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                SynToken::Type
            } else {
                SynToken::Plain
            };
            out.push(SpanToken { text: s, kind });
            continue;
        }

        // Punctuation / whitespace
        let mut s = String::new();
        let is_ws = ch.is_whitespace();
        while i < chars.len() {
            let c = chars[i];
            if is_ws {
                if !c.is_whitespace() {
                    break;
                }
            } else if c.is_whitespace()
                || c.is_ascii_alphanumeric()
                || matches!(c, '_' | '"' | '\'' | '`' | '$' | '#' | '/')
            {
                break;
            }
            s.push(c);
            i += 1;
        }
        if s.is_empty() {
            s.push(chars[i]);
            i += 1;
        }
        out.push(SpanToken {
            text: s,
            kind: if is_ws {
                SynToken::Plain
            } else {
                SynToken::Operator
            },
        });
    }

    out
}
