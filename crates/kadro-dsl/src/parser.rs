use crate::ast::{BinOp, Expr, Program, Stmt};
use crate::lexer::{Token, TokenKind, tokenize};
use kadro_core::{KadroError, Result, Span};

pub fn parse(src: &str) -> Result<Program> {
    let tokens = tokenize(src)?;
    let mut parser = Parser { tokens, pos: 0 };
    parser.parse_program()
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        self.tokens
            .get(self.pos)
            .unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn peek_offset(&self, offset: usize) -> &Token {
        self.tokens
            .get(self.pos + offset)
            .unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek().kind, TokenKind::Newline) {
            self.advance();
        }
    }

    fn expect(&mut self, expected: &TokenKind, msg: &str) -> Result<Token> {
        if &self.peek().kind == expected {
            Ok(self.advance())
        } else {
            let tok = self.peek();
            Err(KadroError::Parse {
                line: tok.span.line,
                col: tok.span.col,
                message: format!("{msg} (found {:?})", tok.kind),
                hint: None,
            })
        }
    }

    fn parse_program(&mut self) -> Result<Program> {
        let mut items = Vec::new();
        self.skip_newlines();
        while !matches!(self.peek().kind, TokenKind::Eof) {
            items.push(self.parse_stmt()?);
            self.skip_newlines();
        }
        Ok(Program { items })
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>> {
        self.expect(&TokenKind::LBrace, "Expected `{` to start block")?;
        let mut stmts = Vec::new();
        self.skip_newlines();
        while !matches!(self.peek().kind, TokenKind::RBrace | TokenKind::Eof) {
            stmts.push(self.parse_stmt()?);
            self.skip_newlines();
        }
        self.expect(&TokenKind::RBrace, "Expected `}` to close block")?;
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<Stmt> {
        self.skip_newlines();
        let tok = self.peek().clone();
        match &tok.kind {
            TokenKind::Var(name) => {
                let name = name.clone();
                let span = tok.span;
                self.advance();
                self.expect(&TokenKind::Eq, "Expected `=` in variable assignment")?;
                let value = self.parse_expr()?;
                Ok(Stmt::VarAssign { name, value, span })
            }
            TokenKind::Ident(kw) => match kw.as_str() {
                "theme" => self.parse_theme(),
                "component" => self.parse_component(),
                "artboard" => self.parse_artboard(),
                "use" => self.parse_use(),
                "for" => self.parse_for(),
                "connect" => self.parse_connect(),
                _ => self.parse_node(),
            },
            _ => Err(KadroError::Parse {
                line: tok.span.line,
                col: tok.span.col,
                message: format!("Unexpected token {:?} at start of statement", tok.kind),
                hint: Some(
                    "Expected `artboard`, `theme`, `component`, `$var = ...`, `connect`, or a node like `card`, `row`, `col`, `text`.".into(),
                ),
            }),
        }
    }

    fn parse_theme(&mut self) -> Result<Stmt> {
        let span = self.advance().span; // consume `theme`
        let name = self.parse_expr()?;
        let mut overrides = Vec::new();
        if matches!(self.peek().kind, TokenKind::LBrace) {
            self.advance();
            self.skip_newlines();
            while !matches!(self.peek().kind, TokenKind::RBrace | TokenKind::Eof) {
                let k_tok = self.advance();
                let key = match k_tok.kind {
                    TokenKind::Ident(s) | TokenKind::Var(s) => s,
                    other => {
                        return Err(KadroError::Parse {
                            line: k_tok.span.line,
                            col: k_tok.span.col,
                            message: format!(
                                "Expected theme override property name, found {other:?}"
                            ),
                            hint: Some(
                                "Example: `theme \"obsidian\" { accent = #f97316 radius = 16 }`"
                                    .into(),
                            ),
                        });
                    }
                };
                if matches!(self.peek().kind, TokenKind::Eq | TokenKind::Colon) {
                    self.advance();
                } else {
                    let tok = self.peek();
                    return Err(KadroError::Parse {
                        line: tok.span.line,
                        col: tok.span.col,
                        message: format!(
                            "Expected `=` or `:` after theme override `{key}`, found {:?}",
                            tok.kind
                        ),
                        hint: None,
                    });
                }
                let val = self.parse_expr()?;
                overrides.push((key, val));
                while matches!(self.peek().kind, TokenKind::Comma | TokenKind::Newline) {
                    self.advance();
                }
            }
            self.expect(
                &TokenKind::RBrace,
                "Expected `}` to close theme override block",
            )?;
        }
        Ok(Stmt::Theme {
            name,
            overrides,
            span,
        })
    }

    fn parse_component(&mut self) -> Result<Stmt> {
        let span = self.advance().span; // consume `component`
        let name = match self.advance().kind {
            TokenKind::Ident(s) => s,
            other => {
                return Err(KadroError::Parse {
                    line: span.line,
                    col: span.col,
                    message: format!("Expected component name, found {other:?}"),
                    hint: Some("Example: `component metric($label, $value) { ... }`".into()),
                });
            }
        };
        let mut params = Vec::new();
        if matches!(self.peek().kind, TokenKind::LParen) {
            self.advance();
            while !matches!(self.peek().kind, TokenKind::RParen | TokenKind::Eof) {
                self.skip_newlines();
                let p_tok = self.advance();
                let pname = match p_tok.kind {
                    TokenKind::Var(v) | TokenKind::Ident(v) => v,
                    other => {
                        return Err(KadroError::Parse {
                            line: p_tok.span.line,
                            col: p_tok.span.col,
                            message: format!("Expected parameter name `$param`, found {other:?}"),
                            hint: None,
                        });
                    }
                };
                let default = if matches!(self.peek().kind, TokenKind::Eq) {
                    self.advance();
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                params.push((pname, default));
                if matches!(self.peek().kind, TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(
                &TokenKind::RParen,
                "Expected `)` after component parameters",
            )?;
        }
        let body = self.parse_block()?;
        Ok(Stmt::ComponentDef {
            name,
            params,
            body,
            span,
        })
    }

    fn parse_artboard(&mut self) -> Result<Stmt> {
        let span = self.advance().span; // consume `artboard`
        let name = if matches!(self.peek().kind, TokenKind::String(_) | TokenKind::Var(_)) {
            self.parse_expr()?
        } else {
            Expr::String("Artboard".into())
        };
        let mut size = None;
        if let TokenKind::Size(w, h) = self.peek().kind {
            self.advance();
            size = Some((w, h));
        }
        let props = self.parse_props_until_block_or_eol()?;
        let body = if matches!(self.peek().kind, TokenKind::LBrace) {
            self.parse_block()?
        } else {
            Vec::new()
        };
        Ok(Stmt::Artboard {
            name,
            size,
            props,
            body,
            span,
        })
    }

    fn parse_use(&mut self) -> Result<Stmt> {
        let span = self.advance().span; // consume `use`
        let name = match self.advance().kind {
            TokenKind::Ident(s) => s,
            other => {
                return Err(KadroError::Parse {
                    line: span.line,
                    col: span.col,
                    message: format!("Expected component name after `use`, found {other:?}"),
                    hint: None,
                });
            }
        };
        let mut args = Vec::new();
        let mut named_args = Vec::new();
        if matches!(self.peek().kind, TokenKind::LParen) {
            self.advance();
            self.skip_newlines();
            while !matches!(self.peek().kind, TokenKind::RParen | TokenKind::Eof) {
                self.skip_newlines();
                if let TokenKind::Ident(k) = self.peek().kind.clone()
                    && matches!(self.peek_offset(1).kind, TokenKind::Eq)
                {
                    self.advance();
                    self.advance();
                    let val = self.parse_expr()?;
                    named_args.push((k, val));
                } else {
                    args.push(self.parse_expr()?);
                }
                self.skip_newlines();
                if matches!(self.peek().kind, TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.skip_newlines();
            self.expect(&TokenKind::RParen, "Expected `)` after `use` arguments")?;
        }
        let body = if matches!(self.peek().kind, TokenKind::LBrace) {
            self.parse_block()?
        } else {
            Vec::new()
        };
        Ok(Stmt::Use {
            name,
            args,
            named_args,
            body,
            span,
        })
    }

    fn parse_for(&mut self) -> Result<Stmt> {
        let span = self.advance().span; // consume `for`
        let first = match self.advance().kind {
            TokenKind::Var(v) | TokenKind::Ident(v) => v,
            other => {
                return Err(KadroError::Parse {
                    line: span.line,
                    col: span.col,
                    message: format!("Expected loop variable `$item`, found {other:?}"),
                    hint: Some("Example: `for $item in [\"A\", \"B\"] { ... }`".into()),
                });
            }
        };
        let (index_var, item_var) = if matches!(self.peek().kind, TokenKind::Comma) {
            self.advance();
            let second = match self.advance().kind {
                TokenKind::Var(v) | TokenKind::Ident(v) => v,
                other => {
                    return Err(KadroError::Parse {
                        line: span.line,
                        col: span.col,
                        message: format!("Expected item variable after `,`, found {other:?}"),
                        hint: None,
                    });
                }
            };
            (Some(first), second)
        } else {
            (None, first)
        };
        match self.advance().kind {
            TokenKind::Ident(ref s) if s == "in" => {}
            other => {
                return Err(KadroError::Parse {
                    line: span.line,
                    col: span.col,
                    message: format!("Expected `in` keyword in `for` loop, found {other:?}"),
                    hint: None,
                });
            }
        }
        let iter = self.parse_expr()?;
        let body = self.parse_block()?;
        Ok(Stmt::For {
            index_var,
            item_var,
            iter,
            body,
            span,
        })
    }

    fn parse_connect(&mut self) -> Result<Stmt> {
        let span = self.advance().span; // consume `connect`
        let from = self.parse_node_ref(span)?;
        let bidirectional = match self.advance().kind {
            TokenKind::Arrow => false,
            TokenKind::BiArrow => true,
            other => {
                return Err(KadroError::Parse {
                    line: span.line,
                    col: span.col,
                    message: format!("Expected `->` or `<->` in `connect`, found {other:?}"),
                    hint: Some("Example: `connect #api -> #db label=\"SQL\"`".into()),
                });
            }
        };
        let to = self.parse_node_ref(span)?;
        let props = self.parse_props_until_block_or_eol()?;
        Ok(Stmt::Connect {
            from,
            to,
            bidirectional,
            props,
            span,
        })
    }

    fn parse_node_ref(&mut self, span: Span) -> Result<String> {
        match self.advance().kind {
            TokenKind::Hash(id) | TokenKind::Ident(id) | TokenKind::String(id) => Ok(id),
            other => Err(KadroError::Parse {
                line: span.line,
                col: span.col,
                message: format!("Expected node `#id` in connector, found {other:?}"),
                hint: Some("Tag nodes with `#my_id`, then connect with `connect #a -> #b`".into()),
            }),
        }
    }

    fn parse_node(&mut self) -> Result<Stmt> {
        let tok = self.advance();
        let span = tok.span;
        let tag = match tok.kind {
            TokenKind::Ident(s) => s,
            _ => unreachable!(),
        };

        // Optional `#id` right after tag
        let id = if let TokenKind::Hash(h) = self.peek().kind.clone() {
            self.advance();
            Some(h)
        } else {
            None
        };

        // Positional arguments + key=value props before `{` or newline
        let mut args = Vec::new();
        let mut props = Vec::new();

        while !matches!(
            self.peek().kind,
            TokenKind::LBrace | TokenKind::Newline | TokenKind::RBrace | TokenKind::Eof
        ) {
            if let TokenKind::Ident(key) = self.peek().kind.clone()
                && matches!(self.peek_offset(1).kind, TokenKind::Eq)
            {
                self.advance(); // key
                self.advance(); // =
                let val = self.parse_prop_value()?;
                props.push((key, val));
            } else {
                args.push(self.parse_expr()?);
            }
        }

        let mut body = Vec::new();
        let mut raw_text_block = None;

        if matches!(self.peek().kind, TokenKind::LBrace) {
            // Special ergonomic form: `code lang="rust" { """...""" }`
            if tag == "code" {
                let save = self.pos;
                self.advance(); // {
                self.skip_newlines();
                if let TokenKind::String(s) = self.peek().kind.clone() {
                    self.advance();
                    self.skip_newlines();
                    if matches!(self.peek().kind, TokenKind::RBrace) {
                        self.advance();
                        raw_text_block = Some(s);
                    } else {
                        self.pos = save;
                        body = self.parse_block()?;
                    }
                } else {
                    self.pos = save;
                    body = self.parse_block()?;
                }
            } else {
                body = self.parse_block()?;
            }
        }

        Ok(Stmt::Node {
            tag,
            id,
            args,
            props,
            body,
            raw_text_block,
            span,
        })
    }

    fn parse_props_until_block_or_eol(&mut self) -> Result<Vec<(String, Expr)>> {
        let mut props = Vec::new();
        while !matches!(
            self.peek().kind,
            TokenKind::LBrace | TokenKind::Newline | TokenKind::RBrace | TokenKind::Eof
        ) {
            if let TokenKind::Ident(key) = self.peek().kind.clone()
                && matches!(self.peek_offset(1).kind, TokenKind::Eq)
            {
                self.advance();
                self.advance();
                let val = self.parse_prop_value()?;
                props.push((key, val));
            } else {
                let tok = self.peek();
                return Err(KadroError::Parse {
                    line: tok.span.line,
                    col: tok.span.col,
                    message: format!("Expected `key=value` property, found {:?}", tok.kind),
                    hint: Some("Properties use `key=value`, e.g., `pad=24 gap=16`".into()),
                });
            }
        }
        Ok(props)
    }

    /// Property values allow comma-separated shorthand tuples like `pad=12,24` or `pos=100,40`.
    fn parse_prop_value(&mut self) -> Result<Expr> {
        let first = self.parse_expr()?;
        if matches!(self.peek().kind, TokenKind::Comma) {
            let mut list = vec![first];
            while matches!(self.peek().kind, TokenKind::Comma) {
                self.advance();
                list.push(self.parse_expr()?);
            }
            Ok(Expr::List(list))
        } else {
            Ok(first)
        }
    }

    fn parse_expr(&mut self) -> Result<Expr> {
        self.parse_additive()
    }

    fn parse_additive(&mut self) -> Result<Expr> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_multiplicative()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr> {
        if matches!(self.peek().kind, TokenKind::Minus) {
            self.advance();
            let inner = self.parse_unary()?;
            return Ok(Expr::Neg(Box::new(inner)));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::String(s) => Ok(Expr::String(s)),
            TokenKind::Number(n) => Ok(Expr::Number(n)),
            TokenKind::Percent(p) => Ok(Expr::Percent(p)),
            TokenKind::Size(w, h) => Ok(Expr::Size(w, h)),
            TokenKind::Hash(h) => Ok(Expr::Hash(h)),
            TokenKind::Var(v) => Ok(Expr::Var(v)),
            TokenKind::Ident(s) => {
                if s == "true" {
                    Ok(Expr::Bool(true))
                } else if s == "false" {
                    Ok(Expr::Bool(false))
                } else if matches!(self.peek().kind, TokenKind::LParen) {
                    self.advance(); // (
                    let mut args = Vec::new();
                    self.skip_newlines();
                    while !matches!(self.peek().kind, TokenKind::RParen | TokenKind::Eof) {
                        self.skip_newlines();
                        if matches!(self.peek().kind, TokenKind::RParen | TokenKind::Eof) {
                            break;
                        }
                        args.push(self.parse_expr()?);
                        self.skip_newlines();
                        if matches!(self.peek().kind, TokenKind::Comma) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    self.skip_newlines();
                    self.expect(&TokenKind::RParen, "Expected `)` after function arguments")?;
                    Ok(Expr::Call { name: s, args })
                } else {
                    Ok(Expr::Ident(s))
                }
            }
            TokenKind::LParen => {
                let inner = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "Expected `)`")?;
                Ok(inner)
            }
            TokenKind::LBracket => {
                let mut items = Vec::new();
                self.skip_newlines();
                while !matches!(self.peek().kind, TokenKind::RBracket | TokenKind::Eof) {
                    self.skip_newlines();
                    if matches!(self.peek().kind, TokenKind::RBracket | TokenKind::Eof) {
                        break;
                    }
                    items.push(self.parse_expr()?);
                    self.skip_newlines();
                    if matches!(self.peek().kind, TokenKind::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.skip_newlines();
                self.expect(&TokenKind::RBracket, "Expected `]` to close list")?;
                Ok(Expr::List(items))
            }
            TokenKind::LBrace => {
                let mut entries = Vec::new();
                self.skip_newlines();
                while !matches!(self.peek().kind, TokenKind::RBrace | TokenKind::Eof) {
                    self.skip_newlines();
                    if matches!(self.peek().kind, TokenKind::RBrace | TokenKind::Eof) {
                        break;
                    }
                    let key_tok = self.advance();
                    let key = match key_tok.kind {
                        TokenKind::Ident(s) | TokenKind::String(s) => s,
                        other => {
                            return Err(KadroError::Parse {
                                line: key_tok.span.line,
                                col: key_tok.span.col,
                                message: format!("Expected map key, found {other:?}"),
                                hint: None,
                            });
                        }
                    };
                    if matches!(self.peek().kind, TokenKind::Colon | TokenKind::Eq) {
                        self.advance();
                    } else {
                        return Err(KadroError::Parse {
                            line: self.peek().span.line,
                            col: self.peek().span.col,
                            message: "Expected `:` or `=` in map literal".into(),
                            hint: None,
                        });
                    }
                    let val = self.parse_expr()?;
                    entries.push((key, val));
                    self.skip_newlines();
                    if matches!(self.peek().kind, TokenKind::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.skip_newlines();
                self.expect(&TokenKind::RBrace, "Expected `}` to close map")?;
                Ok(Expr::Map(entries))
            }
            other => Err(KadroError::Parse {
                line: tok.span.line,
                col: tok.span.col,
                message: format!("Expected expression, found {other:?}"),
                hint: None,
            }),
        }
    }
}
