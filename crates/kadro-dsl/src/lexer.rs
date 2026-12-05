use kadro_core::{KadroError, Result, Span};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    Var(String),    // $name
    Hash(String),   // #6366f1 or #node_id
    String(String), // "..." or """..."""
    Number(f64),    // 42 or 3.14
    Percent(f64),   // 100%
    Size(f64, f64), // 1280x640
    Arrow,          // ->
    BiArrow,        // <->
    LBrace,         // {
    RBrace,         // }
    LParen,         // (
    RParen,         // )
    LBracket,       // [
    RBracket,       // ]
    Eq,             // =
    Comma,          // ,
    Colon,          // :
    Plus,           // +
    Minus,          // -
    Star,           // *
    Slash,          // /
    Newline,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

pub fn tokenize(src: &str) -> Result<Vec<Token>> {
    let chars: Vec<char> = src.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut col = 1usize;

    let advance = |i: &mut usize, line: &mut usize, col: &mut usize| -> Option<char> {
        if *i >= chars.len() {
            return None;
        }
        let ch = chars[*i];
        *i += 1;
        if ch == '\n' {
            *line += 1;
            *col = 1;
        } else {
            *col += 1;
        }
        Some(ch)
    };

    while i < chars.len() {
        let ch = chars[i];
        let start_line = line;
        let start_col = col;

        // Horizontal whitespace
        if ch == ' ' || ch == '\t' || ch == '\r' {
            advance(&mut i, &mut line, &mut col);
            continue;
        }

        // Newline (meaningful as statement terminator outside delimiters)
        if ch == '\n' {
            advance(&mut i, &mut line, &mut col);
            if !matches!(
                tokens.last().map(|t: &Token| &t.kind),
                Some(TokenKind::Newline) | None
            ) {
                tokens.push(Token {
                    kind: TokenKind::Newline,
                    span: Span::new(start_line, start_col, 1),
                });
            }
            continue;
        }

        // Line comments: // ...
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                advance(&mut i, &mut line, &mut col);
            }
            continue;
        }

        // Block comments: /* ... */
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            advance(&mut i, &mut line, &mut col);
            advance(&mut i, &mut line, &mut col);
            let mut closed = false;
            while i + 1 < chars.len() {
                if chars[i] == '*' && chars[i + 1] == '/' {
                    advance(&mut i, &mut line, &mut col);
                    advance(&mut i, &mut line, &mut col);
                    closed = true;
                    break;
                }
                advance(&mut i, &mut line, &mut col);
            }
            if !closed {
                return Err(KadroError::Parse {
                    line: start_line,
                    col: start_col,
                    message: "Unterminated block comment".into(),
                    hint: Some("Close block comment with `*/`".into()),
                });
            }
            continue;
        }

        // Triple-quoted multiline string: """..."""
        if ch == '"' && i + 2 < chars.len() && chars[i + 1] == '"' && chars[i + 2] == '"' {
            advance(&mut i, &mut line, &mut col);
            advance(&mut i, &mut line, &mut col);
            advance(&mut i, &mut line, &mut col);
            let mut raw = String::new();
            let mut closed = false;
            while i < chars.len() {
                if i + 2 < chars.len()
                    && chars[i] == '"'
                    && chars[i + 1] == '"'
                    && chars[i + 2] == '"'
                {
                    advance(&mut i, &mut line, &mut col);
                    advance(&mut i, &mut line, &mut col);
                    advance(&mut i, &mut line, &mut col);
                    closed = true;
                    break;
                }
                raw.push(advance(&mut i, &mut line, &mut col).unwrap());
            }
            if !closed {
                return Err(KadroError::Parse {
                    line: start_line,
                    col: start_col,
                    message: "Unterminated triple-quoted string".into(),
                    hint: Some("Close with `\"\"\"`".into()),
                });
            }
            tokens.push(Token {
                kind: TokenKind::String(dedent_multiline(&raw)),
                span: Span::new(start_line, start_col, raw.len() + 6),
            });
            continue;
        }

        // Regular string: "..."
        if ch == '"' {
            advance(&mut i, &mut line, &mut col);
            let mut s = String::new();
            let mut closed = false;
            while let Some(c) = advance(&mut i, &mut line, &mut col) {
                if c == '"' {
                    closed = true;
                    break;
                }
                if c == '\\' {
                    if let Some(esc) = advance(&mut i, &mut line, &mut col) {
                        match esc {
                            'n' => s.push('\n'),
                            'r' => s.push('\r'),
                            't' => s.push('\t'),
                            '"' => s.push('"'),
                            '\\' => s.push('\\'),
                            other => {
                                s.push('\\');
                                s.push(other);
                            }
                        }
                    }
                } else {
                    s.push(c);
                }
            }
            if !closed {
                return Err(KadroError::Parse {
                    line: start_line,
                    col: start_col,
                    message: "Unterminated string literal".into(),
                    hint: Some("Add a closing `\"`".into()),
                });
            }
            tokens.push(Token {
                kind: TokenKind::String(s.clone()),
                span: Span::new(start_line, start_col, s.len() + 2),
            });
            continue;
        }

        // Variable: $name
        if ch == '$' {
            advance(&mut i, &mut line, &mut col);
            let mut name = String::new();
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                name.push(advance(&mut i, &mut line, &mut col).unwrap());
            }
            if name.is_empty() {
                return Err(KadroError::Parse {
                    line: start_line,
                    col: start_col,
                    message: "Expected variable name after `$`".into(),
                    hint: Some("Example: `$accent = #6366f1`".into()),
                });
            }
            tokens.push(Token {
                kind: TokenKind::Var(name.clone()),
                span: Span::new(start_line, start_col, name.len() + 1),
            });
            continue;
        }

        // Hash literal: #hex_color or #node_id
        if ch == '#' {
            advance(&mut i, &mut line, &mut col);
            let mut body = String::new();
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '-')
            {
                body.push(advance(&mut i, &mut line, &mut col).unwrap());
            }
            if body.is_empty() {
                return Err(KadroError::Parse {
                    line: start_line,
                    col: start_col,
                    message: "Expected hex color or node id after `#`".into(),
                    hint: Some("Example: `#6366f1` or `#api_gw`".into()),
                });
            }
            tokens.push(Token {
                kind: TokenKind::Hash(body.clone()),
                span: Span::new(start_line, start_col, body.len() + 1),
            });
            continue;
        }

        // Bidirectional arrow <->
        if ch == '<' && i + 2 < chars.len() && chars[i + 1] == '-' && chars[i + 2] == '>' {
            advance(&mut i, &mut line, &mut col);
            advance(&mut i, &mut line, &mut col);
            advance(&mut i, &mut line, &mut col);
            tokens.push(Token {
                kind: TokenKind::BiArrow,
                span: Span::new(start_line, start_col, 3),
            });
            continue;
        }

        // Arrow ->
        if ch == '-' && i + 1 < chars.len() && chars[i + 1] == '>' {
            advance(&mut i, &mut line, &mut col);
            advance(&mut i, &mut line, &mut col);
            tokens.push(Token {
                kind: TokenKind::Arrow,
                span: Span::new(start_line, start_col, 2),
            });
            continue;
        }

        // Numbers, percentages (100%), or sizes (1280x640)
        if ch.is_ascii_digit() {
            let mut num = String::new();
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                num.push(advance(&mut i, &mut line, &mut col).unwrap());
            }
            // Check for WxH size literal (e.g., 1280x640)
            if i + 1 < chars.len()
                && (chars[i] == 'x' || chars[i] == 'X')
                && chars[i + 1].is_ascii_digit()
            {
                advance(&mut i, &mut line, &mut col); // consume 'x'
                let mut h_str = String::new();
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    h_str.push(advance(&mut i, &mut line, &mut col).unwrap());
                }
                let w = num.parse::<f64>().map_err(|_| KadroError::Parse {
                    line: start_line,
                    col: start_col,
                    message: format!("Invalid width in size `{num}x{h_str}`"),
                    hint: None,
                })?;
                let h = h_str.parse::<f64>().map_err(|_| KadroError::Parse {
                    line: start_line,
                    col: start_col,
                    message: format!("Invalid height in size `{num}x{h_str}`"),
                    hint: None,
                })?;
                tokens.push(Token {
                    kind: TokenKind::Size(w, h),
                    span: Span::new(start_line, start_col, num.len() + 1 + h_str.len()),
                });
                continue;
            }
            // Check for percent suffix
            if i < chars.len() && chars[i] == '%' {
                advance(&mut i, &mut line, &mut col);
                let val = num.parse::<f64>().map_err(|_| KadroError::Parse {
                    line: start_line,
                    col: start_col,
                    message: format!("Invalid percentage `{num}%`"),
                    hint: None,
                })?;
                tokens.push(Token {
                    kind: TokenKind::Percent(val),
                    span: Span::new(start_line, start_col, num.len() + 1),
                });
                continue;
            }
            // Optional `px` suffix ignored gracefully
            if i + 1 < chars.len() && chars[i] == 'p' && chars[i + 1] == 'x' {
                advance(&mut i, &mut line, &mut col);
                advance(&mut i, &mut line, &mut col);
            }
            let val = num.parse::<f64>().map_err(|_| KadroError::Parse {
                line: start_line,
                col: start_col,
                message: format!("Invalid number `{num}`"),
                hint: None,
            })?;
            tokens.push(Token {
                kind: TokenKind::Number(val),
                span: Span::new(start_line, start_col, num.len()),
            });
            continue;
        }

        // Identifiers / keywords
        if ch.is_ascii_alphabetic() || ch == '_' {
            let mut ident = String::new();
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '-')
            {
                // Don't swallow `->`
                if chars[i] == '-' && i + 1 < chars.len() && chars[i + 1] == '>' {
                    break;
                }
                ident.push(advance(&mut i, &mut line, &mut col).unwrap());
            }
            tokens.push(Token {
                kind: TokenKind::Ident(ident.clone()),
                span: Span::new(start_line, start_col, ident.len()),
            });
            continue;
        }

        // Single-char punctuation
        let kind = match ch {
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            '=' => TokenKind::Eq,
            ',' => TokenKind::Comma,
            ':' => TokenKind::Colon,
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            ';' => {
                advance(&mut i, &mut line, &mut col);
                tokens.push(Token {
                    kind: TokenKind::Newline,
                    span: Span::new(start_line, start_col, 1),
                });
                continue;
            }
            other => {
                return Err(KadroError::Parse {
                    line: start_line,
                    col: start_col,
                    message: format!("Unexpected character `{other}`"),
                    hint: Some("Strings must be quoted with `\"...\"`".into()),
                });
            }
        };
        advance(&mut i, &mut line, &mut col);
        tokens.push(Token {
            kind,
            span: Span::new(start_line, start_col, 1),
        });
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span::new(line, col, 0),
    });
    Ok(tokens)
}

fn dedent_multiline(raw: &str) -> String {
    let trimmed = raw
        .strip_prefix("\r\n")
        .or_else(|| raw.strip_prefix('\n'))
        .unwrap_or(raw);
    let trimmed = trimmed.trim_end_matches([' ', '\t']);
    let trimmed = trimmed
        .strip_suffix("\r\n")
        .or_else(|| trimmed.strip_suffix('\n'))
        .unwrap_or(trimmed);

    let lines: Vec<&str> = trimmed.lines().collect();
    let min_indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.chars().take_while(|c| *c == ' ' || *c == '\t').count())
        .min()
        .unwrap_or(0);

    lines
        .into_iter()
        .map(|l| {
            if l.len() >= min_indent {
                &l[min_indent..]
            } else {
                l.trim_start()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
