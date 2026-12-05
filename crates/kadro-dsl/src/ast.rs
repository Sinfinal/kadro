use kadro_core::Span;

#[derive(Debug, Clone)]
pub struct Program {
    pub items: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Theme {
        name: Expr,
        overrides: Vec<(String, Expr)>,
        span: Span,
    },
    VarAssign {
        name: String,
        value: Expr,
        span: Span,
    },
    ComponentDef {
        name: String,
        params: Vec<(String, Option<Expr>)>,
        body: Vec<Stmt>,
        span: Span,
    },
    Artboard {
        name: Expr,
        size: Option<(f64, f64)>,
        props: Vec<(String, Expr)>,
        body: Vec<Stmt>,
        span: Span,
    },
    Node {
        tag: String,
        id: Option<String>,
        args: Vec<Expr>,
        props: Vec<(String, Expr)>,
        body: Vec<Stmt>,
        raw_text_block: Option<String>,
        span: Span,
    },
    Use {
        name: String,
        args: Vec<Expr>,
        named_args: Vec<(String, Expr)>,
        body: Vec<Stmt>,
        span: Span,
    },
    For {
        index_var: Option<String>,
        item_var: String,
        iter: Expr,
        body: Vec<Stmt>,
        span: Span,
    },
    Connect {
        from: String,
        to: String,
        bidirectional: bool,
        props: Vec<(String, Expr)>,
        span: Span,
    },
}

#[derive(Debug, Clone)]
pub enum Expr {
    String(String),
    Number(f64),
    Percent(f64),
    Size(f64, f64),
    Bool(bool),
    Ident(String),
    Hash(String),
    Var(String),
    List(Vec<Expr>),
    Map(Vec<(String, Expr)>),
    Call {
        name: String,
        args: Vec<Expr>,
    },
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Neg(Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}
