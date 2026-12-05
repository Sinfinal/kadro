use crate::ast::{BinOp, Expr, Program, Stmt};
use kadro_core::*;
use std::collections::HashMap;

const MAX_LOOP_ITERATIONS: usize = 1000;
const MAX_CALL_DEPTH: usize = 32;

#[derive(Debug, Clone)]
enum Value {
    String(String),
    Number(f64),
    Percent(f64),
    Size(f64, f64),
    Bool(bool),
    Color(Color),
    Paint(Paint),
    List(Vec<Value>),
    Map(HashMap<String, Value>),
}

impl Value {
    fn as_string(&self) -> String {
        match self {
            Self::String(s) => s.clone(),
            Self::Number(n) => {
                if (n.fract()).abs() < 1e-9 {
                    format!("{}", *n as i64)
                } else {
                    format!("{n:.2}")
                }
            }
            Self::Percent(p) => format!("{p}%"),
            Self::Size(w, h) => format!("{w}x{h}"),
            Self::Bool(b) => b.to_string(),
            Self::Color(c) => c.to_hex(),
            Self::Paint(Paint::Solid { color }) => color.to_hex(),
            _ => String::new(),
        }
    }

    fn as_f32(&self) -> Option<f32> {
        match self {
            Self::Number(n) => Some(*n as f32),
            Self::String(s) => s.trim().trim_end_matches("px").parse::<f32>().ok(),
            _ => None,
        }
    }

    fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            Self::String(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        }
    }

    fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            Self::String(s) => match s.to_ascii_lowercase().as_str() {
                "true" | "yes" | "1" => Some(true),
                "false" | "no" | "0" => Some(false),
                _ => None,
            },
            _ => None,
        }
    }

    fn as_color(&self) -> Option<Color> {
        match self {
            Self::Color(c) => Some(*c),
            Self::Paint(Paint::Solid { color }) => Some(*color),
            Self::String(s) => Color::parse(s),
            _ => None,
        }
    }

    fn as_paint(&self) -> Option<Paint> {
        match self {
            Self::Paint(p) => Some(p.clone()),
            Self::Color(c) => Some(Paint::solid(*c)),
            Self::String(s) => {
                if s.eq_ignore_ascii_case("none") || s.eq_ignore_ascii_case("transparent") {
                    Some(Paint::None)
                } else {
                    Color::parse(s).map(Paint::solid)
                }
            }
            _ => None,
        }
    }

    fn as_dimension(&self) -> DimensionValue {
        match self {
            Self::Number(n) => DimensionValue::Px(*n as f32),
            Self::Percent(p) => DimensionValue::Percent(*p as f32),
            Self::String(s) => {
                let t = s.trim();
                if t.eq_ignore_ascii_case("auto") {
                    DimensionValue::Auto
                } else if let Some(p) = t.strip_suffix('%') {
                    p.parse::<f32>()
                        .map(DimensionValue::Percent)
                        .unwrap_or(DimensionValue::Auto)
                } else {
                    t.trim_end_matches("px")
                        .parse::<f32>()
                        .map(DimensionValue::Px)
                        .unwrap_or(DimensionValue::Auto)
                }
            }
            _ => DimensionValue::Auto,
        }
    }

    fn as_edges(&self) -> Option<Edges> {
        match self {
            Self::Number(n) => Some(Edges::all(*n as f32)),
            Self::List(items) => {
                let nums: Vec<f32> = items.iter().filter_map(Value::as_f32).collect();
                match nums.as_slice() {
                    [a] => Some(Edges::all(*a)),
                    [y, x] => Some(Edges::xy(*x, *y)),
                    [t, x, b] => Some(Edges {
                        top: *t,
                        right: *x,
                        bottom: *b,
                        left: *x,
                    }),
                    [t, r, b, l, ..] => Some(Edges {
                        top: *t,
                        right: *r,
                        bottom: *b,
                        left: *l,
                    }),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
struct ComponentDef {
    params: Vec<(String, Option<Expr>)>,
    body: Vec<Stmt>,
}

pub fn evaluate(program: &Program) -> Result<Document> {
    evaluate_with_overrides(program, None, &ThemeOverrides::default())
}

/// Evaluate a parsed `.kdr` AST with optional external theme & Brand Kit overrides (e.g. from CLI
/// `--theme` / `--brand` or Playground brand accent picker) so `$accent`, `$surface`, `$muted`,
/// etc. inside the DSL resolve immediately against the active Brand Kit.
pub fn evaluate_with_overrides(
    program: &Program,
    forced_theme: Option<&str>,
    forced_overrides: &ThemeOverrides,
) -> Result<Document> {
    let mut ctx = EvalCtx {
        scopes: vec![HashMap::new()],
        components: HashMap::new(),
        id_counter: 0,
        call_depth: 0,
        theme_name: forced_theme.unwrap_or("obsidian").to_string(),
        theme_overrides: forced_overrides.clone(),
        tokens: std::collections::BTreeMap::new(),
    };

    let mut artboards = Vec::new();
    let mut loose_nodes = Vec::new();
    let mut loose_connectors = Vec::new();

    for stmt in &program.items {
        match stmt {
            Stmt::Theme {
                name, overrides, ..
            } => {
                let v = ctx.eval_expr(name)?;
                if forced_theme.is_none() {
                    ctx.theme_name = v.as_string();
                }
                let mut ov = ThemeOverrides::default();
                for (k, expr) in overrides {
                    let val = ctx.eval_expr(expr)?;
                    match k.trim().to_ascii_lowercase().as_str() {
                        "dark" => ov.dark = val.as_bool(),
                        "bg" | "canvas" | "canvas_bg" | "background" => {
                            ov.canvas_bg = val.as_color();
                        }
                        "bg_alt" | "canvas_bg_alt" => ov.canvas_bg_alt = val.as_color(),
                        "surface" | "card" => ov.surface = val.as_color(),
                        "surface_alt" => ov.surface_alt = val.as_color(),
                        "border" => ov.border = val.as_color(),
                        "text" | "text_primary" | "fg" => ov.text_primary = val.as_color(),
                        "text_secondary" => ov.text_secondary = val.as_color(),
                        "muted" | "text_muted" => ov.text_muted = val.as_color(),
                        "accent" | "primary" => ov.accent = val.as_color(),
                        "accent_alt" | "secondary" => ov.accent_alt = val.as_color(),
                        "success" => ov.success = val.as_color(),
                        "warning" => ov.warning = val.as_color(),
                        "danger" | "error" => ov.danger = val.as_color(),
                        "code_bg" => ov.code_bg = val.as_color(),
                        "radius" | "default_radius" => ov.radius = val.as_f32(),
                        _ => {}
                    }
                }
                ctx.theme_overrides.merge(&ov);
                ctx.theme_overrides.merge(forced_overrides);
            }
            Stmt::VarAssign { name, value, .. } => {
                let v = ctx.eval_expr(value)?;
                ctx.tokens.insert(name.clone(), v.as_string());
                ctx.set_var(name.clone(), v);
            }
            Stmt::ComponentDef {
                name, params, body, ..
            } => {
                ctx.components.insert(
                    name.clone(),
                    ComponentDef {
                        params: params.clone(),
                        body: body.clone(),
                    },
                );
            }
            Stmt::Artboard {
                name,
                size,
                props,
                body,
                span,
            } => {
                let ab = ctx.eval_artboard(name, *size, props, body, *span)?;
                artboards.push(ab);
            }
            other => {
                ctx.eval_child_stmt(other, &mut loose_nodes, &mut loose_connectors, None)?;
            }
        }
    }

    // Ergonomic shorthand: if user omitted `artboard`, wrap loose nodes in a default 1200x700 artboard.
    if !loose_nodes.is_empty() || !loose_connectors.is_empty() {
        let mut ab = Artboard::new("Canvas", 1200.0, 700.0);
        ab.children = loose_nodes;
        ab.connectors = loose_connectors;
        artboards.push(ab);
    }

    Ok(Document {
        theme: ctx.theme_name,
        theme_overrides: ctx.theme_overrides,
        tokens: ctx.tokens,
        artboards,
    })
}

struct EvalCtx {
    scopes: Vec<HashMap<String, Value>>,
    components: HashMap<String, ComponentDef>,
    id_counter: usize,
    call_depth: usize,
    theme_name: String,
    theme_overrides: ThemeOverrides,
    tokens: std::collections::BTreeMap<String, String>,
}

impl EvalCtx {
    fn active_theme(&self) -> Theme {
        Theme::by_name(&self.theme_name).with_overrides(&self.theme_overrides)
    }

    fn next_id(&mut self, prefix: &str) -> String {
        self.id_counter += 1;
        format!("{prefix}_{}", self.id_counter)
    }

    fn set_var(&mut self, name: String, value: Value) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, value);
        }
    }

    fn get_var(&self, name: &str) -> Option<Value> {
        for scope in self.scopes.iter().rev() {
            if let Some(v) = scope.get(name) {
                return Some(v.clone());
            }
        }
        // Built-in theme color tokens via $accent, $surface, etc. when not explicitly shadowed
        let th = self.active_theme();
        match name {
            "bg" | "canvas" => Some(Value::Color(th.canvas_bg)),
            "surface" => Some(Value::Color(th.surface)),
            "surface_alt" => Some(Value::Color(th.surface_alt)),
            "border" => Some(Value::Color(th.border)),
            "text" | "fg" => Some(Value::Color(th.text_primary)),
            "muted" => Some(Value::Color(th.text_muted)),
            "accent" | "primary" => Some(Value::Color(th.accent)),
            "accent_alt" | "secondary" => Some(Value::Color(th.accent_alt)),
            "success" => Some(Value::Color(th.success)),
            "warning" => Some(Value::Color(th.warning)),
            "danger" => Some(Value::Color(th.danger)),
            "info" => Some(Value::Color(th.info)),
            _ => None,
        }
    }

    fn interpolate_string(&self, raw: &str) -> String {
        if !raw.contains('$') {
            return raw.to_string();
        }
        let chars: Vec<char> = raw.chars().collect();
        let mut out = String::with_capacity(raw.len());
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '$' && i + 1 < chars.len() {
                if chars[i + 1] == '{' {
                    let mut j = i + 2;
                    let mut name = String::new();
                    while j < chars.len() && chars[j] != '}' {
                        name.push(chars[j]);
                        j += 1;
                    }
                    if j < chars.len() && chars[j] == '}' {
                        if let Some(v) = self.get_var(&name) {
                            out.push_str(&v.as_string());
                        } else {
                            out.push('$');
                            out.push('{');
                            out.push_str(&name);
                            out.push('}');
                        }
                        i = j + 1;
                        continue;
                    }
                } else if chars[i + 1].is_ascii_alphabetic() || chars[i + 1] == '_' {
                    let mut j = i + 1;
                    let mut name = String::new();
                    while j < chars.len() && (chars[j].is_ascii_alphanumeric() || chars[j] == '_') {
                        name.push(chars[j]);
                        j += 1;
                    }
                    if let Some(v) = self.get_var(&name) {
                        out.push_str(&v.as_string());
                        i = j;
                        continue;
                    }
                }
            }
            out.push(chars[i]);
            i += 1;
        }
        out
    }

    fn eval_expr(&self, expr: &Expr) -> Result<Value> {
        match expr {
            Expr::String(s) => Ok(Value::String(self.interpolate_string(s))),
            Expr::Number(n) => Ok(Value::Number(*n)),
            Expr::Percent(p) => Ok(Value::Percent(*p)),
            Expr::Size(w, h) => Ok(Value::Size(*w, *h)),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Ident(s) => {
                if let Some(c) = Color::from_named(&s.to_ascii_lowercase()) {
                    Ok(Value::Color(c))
                } else {
                    Ok(Value::String(s.clone()))
                }
            }
            Expr::Hash(h) => {
                if let Some(c) = Color::from_hex(h) {
                    Ok(Value::Color(c))
                } else {
                    Ok(Value::String(format!("#{h}")))
                }
            }
            Expr::Var(name) => self
                .get_var(name)
                .ok_or_else(|| KadroError::Eval(format!("Undefined variable `${name}`"))),
            Expr::List(items) => {
                let mut out = Vec::with_capacity(items.len());
                for item in items {
                    out.push(self.eval_expr(item)?);
                }
                Ok(Value::List(out))
            }
            Expr::Map(entries) => {
                let mut map = HashMap::new();
                for (k, v) in entries {
                    map.insert(k.clone(), self.eval_expr(v)?);
                }
                Ok(Value::Map(map))
            }
            Expr::Neg(inner) => match self.eval_expr(inner)? {
                Value::Number(n) => Ok(Value::Number(-n)),
                Value::Percent(p) => Ok(Value::Percent(-p)),
                _ => Err(KadroError::Eval(
                    "Cannot negate non-numeric expression".into(),
                )),
            },
            Expr::Binary { op, left, right } => {
                let l = self.eval_expr(left)?;
                let r = self.eval_expr(right)?;
                match (*op, &l, &r) {
                    (BinOp::Add, Value::String(a), b) => {
                        Ok(Value::String(format!("{a}{}", b.as_string())))
                    }
                    (BinOp::Add, a, Value::String(b)) => {
                        Ok(Value::String(format!("{}{b}", a.as_string())))
                    }
                    (BinOp::Add, Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
                    (BinOp::Sub, Value::Number(a), Value::Number(b)) => Ok(Value::Number(a - b)),
                    (BinOp::Mul, Value::Number(a), Value::Number(b)) => Ok(Value::Number(a * b)),
                    (BinOp::Div, Value::Number(a), Value::Number(b)) => {
                        if b.abs() < 1e-12 {
                            Err(KadroError::Eval("Division by zero".into()))
                        } else {
                            Ok(Value::Number(a / b))
                        }
                    }
                    _ => Err(KadroError::Eval(format!(
                        "Unsupported binary operation {op:?} on `{}` and `{}`",
                        l.as_string(),
                        r.as_string()
                    ))),
                }
            }
            Expr::Call { name, args } => {
                let mut evaled = Vec::with_capacity(args.len());
                for a in args {
                    evaled.push(self.eval_expr(a)?);
                }
                self.eval_builtin_fn(name, &evaled)
            }
        }
    }

    fn eval_builtin_fn(&self, name: &str, args: &[Value]) -> Result<Value> {
        match name.to_ascii_lowercase().as_str() {
            "rgb" => {
                if args.len() != 3 {
                    return Err(KadroError::Eval("rgb(r, g, b) expects 3 arguments".into()));
                }
                let r = args[0].as_f32().unwrap_or(0.0).clamp(0.0, 255.0) as u8;
                let g = args[1].as_f32().unwrap_or(0.0).clamp(0.0, 255.0) as u8;
                let b = args[2].as_f32().unwrap_or(0.0).clamp(0.0, 255.0) as u8;
                Ok(Value::Color(Color::rgb(r, g, b)))
            }
            "rgba" => {
                if args.len() != 4 {
                    return Err(KadroError::Eval(
                        "rgba(r, g, b, a) expects 4 arguments".into(),
                    ));
                }
                let r = args[0].as_f32().unwrap_or(0.0).clamp(0.0, 255.0) as u8;
                let g = args[1].as_f32().unwrap_or(0.0).clamp(0.0, 255.0) as u8;
                let b = args[2].as_f32().unwrap_or(0.0).clamp(0.0, 255.0) as u8;
                let a = args[3].as_f32().unwrap_or(1.0);
                let a_u8 = if a <= 1.0 {
                    (a.clamp(0.0, 1.0) * 255.0).round() as u8
                } else {
                    a.clamp(0.0, 255.0).round() as u8
                };
                Ok(Value::Color(Color::rgba(r, g, b, a_u8)))
            }
            "hsl" => {
                if args.len() != 3 {
                    return Err(KadroError::Eval("hsl(h, s, l) expects 3 arguments".into()));
                }
                let h = args[0].as_f32().unwrap_or(0.0);
                let s = match args[1] {
                    Value::Percent(p) => p as f32 / 100.0,
                    _ => {
                        let v = args[1].as_f32().unwrap_or(0.5);
                        if v > 1.0 { v / 100.0 } else { v }
                    }
                };
                let l = match args[2] {
                    Value::Percent(p) => p as f32 / 100.0,
                    _ => {
                        let v = args[2].as_f32().unwrap_or(0.5);
                        if v > 1.0 { v / 100.0 } else { v }
                    }
                };
                Ok(Value::Color(Color::from_hsl(h, s, l, 1.0)))
            }
            "alpha" => {
                if args.len() != 2 {
                    return Err(KadroError::Eval(
                        "alpha(color, amount) expects 2 arguments".into(),
                    ));
                }
                let c = args[0]
                    .as_color()
                    .ok_or_else(|| KadroError::Eval("alpha(): first arg must be a color".into()))?;
                let a = args[1].as_f32().unwrap_or(1.0);
                Ok(Value::Color(c.with_alpha(a)))
            }
            "mix" => {
                if args.len() < 2 {
                    return Err(KadroError::Eval(
                        "mix(c1, c2, t?) expects 2 or 3 arguments".into(),
                    ));
                }
                let c1 = args[0]
                    .as_color()
                    .ok_or_else(|| KadroError::Eval("mix(): first arg must be a color".into()))?;
                let c2 = args[1]
                    .as_color()
                    .ok_or_else(|| KadroError::Eval("mix(): second arg must be a color".into()))?;
                let t = args.get(2).and_then(Value::as_f32).unwrap_or(0.5);
                Ok(Value::Color(c1.mix(c2, t)))
            }
            "lighten" => {
                if args.len() != 2 {
                    return Err(KadroError::Eval(
                        "lighten(color, amount) expects 2 arguments".into(),
                    ));
                }
                let c = args[0].as_color().ok_or_else(|| {
                    KadroError::Eval("lighten(): first arg must be a color".into())
                })?;
                let amt = args[1].as_f32().unwrap_or(0.1);
                Ok(Value::Color(c.lighten(amt)))
            }
            "darken" => {
                if args.len() != 2 {
                    return Err(KadroError::Eval(
                        "darken(color, amount) expects 2 arguments".into(),
                    ));
                }
                let c = args[0].as_color().ok_or_else(|| {
                    KadroError::Eval("darken(): first arg must be a color".into())
                })?;
                let amt = args[1].as_f32().unwrap_or(0.1);
                Ok(Value::Color(c.darken(amt)))
            }
            "contrast_text" => {
                if args.len() != 1 {
                    return Err(KadroError::Eval(
                        "contrast_text(bg_color) expects 1 argument".into(),
                    ));
                }
                let c = args[0].as_color().ok_or_else(|| {
                    KadroError::Eval("contrast_text(): arg must be a color".into())
                })?;
                Ok(Value::Color(c.contrast_text()))
            }
            "linear" => {
                if args.len() < 2 {
                    return Err(KadroError::Eval(
                        "linear(angle, c1, c2, ...) requires at least 2 colors".into(),
                    ));
                }
                let (angle, color_args) = if let Some(a) = args[0].as_f32() {
                    (a, &args[1..])
                } else {
                    (135.0, args)
                };
                let colors: Vec<Color> = color_args.iter().filter_map(Value::as_color).collect();
                if colors.len() < 2 {
                    return Err(KadroError::Eval(
                        "linear() requires at least 2 valid colors".into(),
                    ));
                }
                let last = (colors.len() - 1) as f32;
                let stops = colors
                    .into_iter()
                    .enumerate()
                    .map(|(i, color)| GradientStop {
                        offset: i as f32 / last,
                        color,
                    })
                    .collect();
                Ok(Value::Paint(Paint::LinearGradient { angle, stops }))
            }
            "radial" => {
                let colors: Vec<Color> = args.iter().filter_map(Value::as_color).collect();
                if colors.len() < 2 {
                    return Err(KadroError::Eval(
                        "radial(c1, c2, ...) requires at least 2 valid colors".into(),
                    ));
                }
                let last = (colors.len() - 1) as f32;
                let stops = colors
                    .into_iter()
                    .enumerate()
                    .map(|(i, color)| GradientStop {
                        offset: i as f32 / last,
                        color,
                    })
                    .collect();
                Ok(Value::Paint(Paint::RadialGradient {
                    cx: 0.5,
                    cy: 0.5,
                    r: 0.7,
                    stops,
                }))
            }
            other => Err(KadroError::Eval(format!("Unknown function `{other}()`"))),
        }
    }

    fn eval_artboard(
        &mut self,
        name_expr: &Expr,
        size: Option<(f64, f64)>,
        props: &[(String, Expr)],
        body: &[Stmt],
        span: Span,
    ) -> Result<Artboard> {
        let name = self.eval_expr(name_expr)?.as_string();
        let (w, h) = size.unwrap_or((1200.0, 700.0));
        let mut ab = Artboard::new(name, w as f32, h as f32);
        ab.span = Some(span);

        for (k, v_expr) in props {
            let v = self.eval_expr(v_expr)?;
            match k.as_str() {
                "id" => ab.id = v.as_string(),
                "size" => {
                    if let Value::Size(sw, sh) = v {
                        ab.width = sw as f32;
                        ab.height = sh as f32;
                    }
                }
                "w" | "width" => {
                    if let Some(n) = v.as_f32() {
                        ab.width = n;
                    }
                }
                "h" | "height" => {
                    if let Some(n) = v.as_f32() {
                        ab.height = n;
                    }
                }
                "bg" | "fill" | "background" => {
                    if let Some(p) = v.as_paint() {
                        ab.background = p;
                    }
                }
                "pad" | "padding" => {
                    if let Some(e) = v.as_edges() {
                        ab.padding = e;
                    }
                }
                "gap" => {
                    if let Some(g) = v.as_f32() {
                        ab.gap = g;
                    }
                }
                "dir" | "direction" => {
                    ab.direction = match v.as_string().to_ascii_lowercase().as_str() {
                        "row" | "horizontal" => FlexDirection::Row,
                        _ => FlexDirection::Column,
                    };
                }
                "justify" => {
                    ab.justify = parse_justify(&v.as_string());
                }
                "align" => {
                    ab.align = parse_align(&v.as_string());
                }
                "theme" => {
                    ab.theme = Some(v.as_string());
                }
                "sketch" => {
                    if let Some(b) = v.as_bool() {
                        ab.sketch = b;
                    }
                }
                "backdrop" | "grid_bg" => {
                    ab.backdrop = match v.as_string().to_ascii_lowercase().as_str() {
                        "dots" | "dot" => BackdropStyle::Dots,
                        "grid" => BackdropStyle::Grid,
                        "blueprint" => BackdropStyle::Blueprint,
                        "cross" => BackdropStyle::Cross,
                        "radial_glow" | "glow" | "aurora" => BackdropStyle::RadialGlow,
                        "paper" => BackdropStyle::Paper,
                        _ => BackdropStyle::None,
                    };
                }
                _ => {}
            }
        }

        for stmt in body {
            self.eval_child_stmt(stmt, &mut ab.children, &mut ab.connectors, None)?;
        }

        Ok(ab)
    }

    fn eval_child_stmt(
        &mut self,
        stmt: &Stmt,
        out_nodes: &mut Vec<Node>,
        out_connectors: &mut Vec<Connector>,
        slot_children: Option<&[Node]>,
    ) -> Result<()> {
        match stmt {
            Stmt::VarAssign { name, value, .. } => {
                let v = self.eval_expr(value)?;
                self.set_var(name.clone(), v);
            }
            Stmt::Theme { name, .. } => {
                self.theme_name = self.eval_expr(name)?.as_string();
            }
            Stmt::ComponentDef {
                name, params, body, ..
            } => {
                self.components.insert(
                    name.clone(),
                    ComponentDef {
                        params: params.clone(),
                        body: body.clone(),
                    },
                );
            }
            Stmt::For {
                index_var,
                item_var,
                iter,
                body,
                ..
            } => {
                let items = match self.eval_expr(iter)? {
                    Value::List(l) => l,
                    other => vec![other],
                };
                if items.len() > MAX_LOOP_ITERATIONS {
                    return Err(KadroError::Eval(format!(
                        "`for` loop exceeds safety limit of {MAX_LOOP_ITERATIONS} iterations"
                    )));
                }
                for (idx, item) in items.into_iter().enumerate() {
                    self.scopes.push(HashMap::new());
                    if let Some(iv) = index_var {
                        self.set_var(iv.clone(), Value::Number(idx as f64));
                    }
                    self.set_var(item_var.clone(), item);
                    for s in body {
                        self.eval_child_stmt(s, out_nodes, out_connectors, slot_children)?;
                    }
                    self.scopes.pop();
                }
            }
            Stmt::Use {
                name,
                args,
                named_args,
                body,
                ..
            } => {
                if self.call_depth >= MAX_CALL_DEPTH {
                    return Err(KadroError::Eval(format!(
                        "Component recursion limit ({MAX_CALL_DEPTH}) exceeded in `{name}`"
                    )));
                }
                let def = self
                    .components
                    .get(name)
                    .cloned()
                    .ok_or_else(|| KadroError::Eval(format!("Unknown component `{name}`")))?;

                // Evaluate slot children first in caller scope
                let mut evaluated_slot = Vec::new();
                for s in body {
                    self.eval_child_stmt(s, &mut evaluated_slot, out_connectors, slot_children)?;
                }

                let mut eval_pos = Vec::with_capacity(args.len());
                for a in args {
                    eval_pos.push(self.eval_expr(a)?);
                }
                let mut eval_named = HashMap::new();
                for (k, v) in named_args {
                    eval_named.insert(k.clone(), self.eval_expr(v)?);
                }

                self.scopes.push(HashMap::new());
                self.call_depth += 1;
                for (idx, (pname, default_expr)) in def.params.iter().enumerate() {
                    let val = if let Some(nv) = eval_named.get(pname) {
                        nv.clone()
                    } else if let Some(pv) = eval_pos.get(idx) {
                        pv.clone()
                    } else if let Some(de) = default_expr {
                        self.eval_expr(de)?
                    } else {
                        return Err(KadroError::Eval(format!(
                            "Component `{name}` missing required parameter `${pname}`"
                        )));
                    };
                    self.set_var(pname.clone(), val);
                }
                for s in &def.body {
                    self.eval_child_stmt(s, out_nodes, out_connectors, Some(&evaluated_slot))?;
                }
                self.call_depth -= 1;
                self.scopes.pop();
            }
            Stmt::Connect {
                from,
                to,
                bidirectional,
                props,
                span,
            } => {
                let mut conn = Connector {
                    id: self.next_id("conn"),
                    from: from.clone(),
                    to: to.clone(),
                    label: None,
                    style: ConnectorStyle::Orthogonal,
                    arrow: if *bidirectional {
                        ArrowKind::Both
                    } else {
                        ArrowKind::End
                    },
                    from_side: AnchorSide::Auto,
                    to_side: AnchorSide::Auto,
                    color: None,
                    stroke_width: 2.0,
                    dashed: false,
                    curve_radius: 10.0,
                    span: Some(*span),
                };
                for (k, v_expr) in props {
                    let v = self.eval_expr(v_expr)?;
                    match k.as_str() {
                        "id" => conn.id = v.as_string(),
                        "label" | "text" => conn.label = Some(v.as_string()),
                        "style" => {
                            conn.style = match v.as_string().to_ascii_lowercase().as_str() {
                                "curved" | "bezier" => ConnectorStyle::Curved,
                                "straight" | "line" => ConnectorStyle::Straight,
                                "elbow" => ConnectorStyle::Elbow,
                                "sketch" => ConnectorStyle::Sketch,
                                _ => ConnectorStyle::Orthogonal,
                            };
                        }
                        "arrow" => {
                            conn.arrow = match v.as_string().to_ascii_lowercase().as_str() {
                                "start" => ArrowKind::Start,
                                "both" => ArrowKind::Both,
                                "none" => ArrowKind::None,
                                "diamond" => ArrowKind::Diamond,
                                "circle" | "dot" => ArrowKind::Circle,
                                "crow" | "many" | "erd" => ArrowKind::Crow,
                                _ => ArrowKind::End,
                            };
                        }
                        "from" | "from_side" => conn.from_side = parse_anchor(&v.as_string()),
                        "to" | "to_side" => conn.to_side = parse_anchor(&v.as_string()),
                        "color" | "stroke" => conn.color = v.as_color(),
                        "stroke_width" | "width" => {
                            if let Some(w) = v.as_f32() {
                                conn.stroke_width = w;
                            }
                        }
                        "dashed" => {
                            if let Some(b) = v.as_bool() {
                                conn.dashed = b;
                            }
                        }
                        "curve" | "curve_radius" | "radius" => {
                            if let Some(r) = v.as_f32() {
                                conn.curve_radius = r;
                            }
                        }
                        _ => {}
                    }
                }
                out_connectors.push(conn);
            }
            Stmt::Node {
                tag,
                id,
                args,
                props,
                body,
                raw_text_block,
                span,
            } => {
                if tag == "slot" || tag == "children" {
                    if let Some(slot) = slot_children {
                        out_nodes.extend(slot.iter().cloned());
                    }
                    return Ok(());
                }
                let node = self.eval_node(
                    tag,
                    id.as_deref(),
                    args,
                    props,
                    body,
                    raw_text_block.as_deref(),
                    *span,
                    out_connectors,
                    slot_children,
                )?;
                out_nodes.push(node);
            }
            Stmt::Artboard { .. } => {
                return Err(KadroError::Eval(
                    "Nested `artboard` inside another container is not supported".into(),
                ));
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn eval_node(
        &mut self,
        tag: &str,
        explicit_id: Option<&str>,
        args: &[Expr],
        props: &[(String, Expr)],
        body: &[Stmt],
        raw_text_block: Option<&str>,
        span: Span,
        out_connectors: &mut Vec<Connector>,
        slot_children: Option<&[Node]>,
    ) -> Result<Node> {
        let mut eval_args = Vec::with_capacity(args.len());
        for a in args {
            eval_args.push(self.eval_expr(a)?);
        }
        let mut eval_props = HashMap::new();
        for (k, ve) in props {
            eval_props.insert(k.clone(), self.eval_expr(ve)?);
        }

        let id = explicit_id
            .map(ToString::to_string)
            .or_else(|| eval_props.get("id").map(Value::as_string))
            .unwrap_or_else(|| self.next_id(tag));

        let kind = match tag {
            "row" | "hstack" => NodeKind::Row,
            "col" | "column" | "vstack" => NodeKind::Col,
            "grid" => {
                let cols = eval_props
                    .get("cols")
                    .and_then(Value::as_f32)
                    .or_else(|| eval_args.first().and_then(Value::as_f32))
                    .unwrap_or(2.0)
                    .max(1.0) as u16;
                let rows = eval_props
                    .get("rows")
                    .and_then(Value::as_f32)
                    .map(|r| r.max(1.0) as u16);
                NodeKind::Grid { cols, rows }
            }
            "stack" | "zstack" => NodeKind::Stack,
            "card" | "box" => NodeKind::Card,
            "frame" | "group" => NodeKind::Frame,
            "spacer" => NodeKind::Spacer,
            "divider" | "hr" => {
                let vertical = eval_props
                    .get("vertical")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                NodeKind::Divider { vertical }
            }
            "text" | "h1" | "h2" | "h3" | "p" | "label" => {
                let content = eval_args
                    .first()
                    .map(Value::as_string)
                    .or_else(|| eval_props.get("value").map(Value::as_string))
                    .or_else(|| eval_props.get("text").map(Value::as_string))
                    .unwrap_or_default();
                let mut typo = Typography::default();
                match tag {
                    "h1" => {
                        typo.size = 36.0;
                        typo.weight = 700;
                        typo.line_height = 1.15;
                    }
                    "h2" => {
                        typo.size = 24.0;
                        typo.weight = 700;
                        typo.line_height = 1.25;
                    }
                    "h3" => {
                        typo.size = 18.0;
                        typo.weight = 600;
                        typo.line_height = 1.3;
                    }
                    _ => {}
                }
                apply_typography(&mut typo, &eval_props);
                NodeKind::Text { content, typo }
            }
            "badge" | "pill" | "tag" => {
                let label = eval_args
                    .first()
                    .map(Value::as_string)
                    .or_else(|| eval_props.get("label").map(Value::as_string))
                    .unwrap_or_default();
                let icon = eval_props.get("icon").map(Value::as_string);
                let color = eval_props.get("color").and_then(Value::as_color);
                let size = eval_props
                    .get("size")
                    .and_then(Value::as_f32)
                    .unwrap_or(12.0);
                NodeKind::Badge {
                    label,
                    icon,
                    color,
                    size,
                }
            }
            "kbd" => {
                let keys = eval_args
                    .first()
                    .map(Value::as_string)
                    .or_else(|| eval_props.get("keys").map(Value::as_string))
                    .unwrap_or_else(|| "⌘K".into());
                NodeKind::Kbd { keys }
            }
            "icon" => {
                let name = eval_args
                    .first()
                    .map(Value::as_string)
                    .or_else(|| eval_props.get("name").map(Value::as_string))
                    .unwrap_or_else(|| "sparkles".into());
                let color = eval_props.get("color").and_then(Value::as_color);
                let size = eval_props
                    .get("size")
                    .and_then(Value::as_f32)
                    .unwrap_or(20.0);
                let stroke_width = eval_props
                    .get("stroke_width")
                    .or_else(|| eval_props.get("stroke"))
                    .and_then(Value::as_f32)
                    .unwrap_or(1.8);
                NodeKind::Icon {
                    name,
                    color,
                    size,
                    stroke_width,
                }
            }
            "avatar" => {
                let initials = eval_args
                    .first()
                    .map(Value::as_string)
                    .or_else(|| eval_props.get("initials").map(Value::as_string))
                    .unwrap_or_else(|| "AI".into());
                let size = eval_props
                    .get("size")
                    .and_then(Value::as_f32)
                    .unwrap_or(36.0);
                let color = eval_props
                    .get("color")
                    .or_else(|| eval_props.get("bg"))
                    .and_then(Value::as_color);
                let status = eval_props.get("status").and_then(Value::as_color);
                NodeKind::Avatar {
                    initials,
                    size,
                    color,
                    status,
                }
            }
            "progress" => {
                let value = eval_props
                    .get("value")
                    .and_then(Value::as_f32)
                    .or_else(|| eval_args.first().and_then(Value::as_f32))
                    .unwrap_or(50.0);
                let max = eval_props
                    .get("max")
                    .and_then(Value::as_f32)
                    .unwrap_or(100.0);
                let label = eval_props.get("label").map(Value::as_string);
                let color = eval_props.get("color").and_then(Value::as_color);
                let ring = eval_props
                    .get("ring")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                NodeKind::Progress {
                    value,
                    max,
                    label,
                    color,
                    ring,
                }
            }
            "code" => {
                let language = eval_props
                    .get("lang")
                    .or_else(|| eval_props.get("language"))
                    .map(Value::as_string)
                    .or_else(|| {
                        if eval_args.len() >= 2 {
                            Some(eval_args[0].as_string())
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| "text".into());
                let code = raw_text_block
                    .map(ToString::to_string)
                    .or_else(|| {
                        if eval_args.len() >= 2 {
                            Some(eval_args[1].as_string())
                        } else {
                            eval_args.first().map(Value::as_string)
                        }
                    })
                    .or_else(|| eval_props.get("source").map(Value::as_string))
                    .unwrap_or_default();
                let title = eval_props.get("title").map(Value::as_string);
                let line_numbers = eval_props
                    .get("line_numbers")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                let font_size = eval_props
                    .get("size")
                    .or_else(|| eval_props.get("font_size"))
                    .and_then(Value::as_f32)
                    .unwrap_or(13.0);
                let highlight_lines = parse_line_list(eval_props.get("highlight"));
                NodeKind::Code {
                    language,
                    code,
                    title,
                    line_numbers,
                    highlight_lines,
                    font_size,
                }
            }
            "window" => {
                let style = eval_props
                    .get("style")
                    .map(|v| match v.as_string().to_ascii_lowercase().as_str() {
                        "terminal" | "term" => WindowStyle::Terminal,
                        "browser" | "web" => WindowStyle::Browser,
                        "phone" | "iphone" | "mobile" => WindowStyle::Phone,
                        _ => WindowStyle::Mac,
                    })
                    .unwrap_or(WindowStyle::Mac);
                let title = eval_props
                    .get("title")
                    .map(Value::as_string)
                    .or_else(|| eval_args.first().map(Value::as_string))
                    .unwrap_or_default();
                let url = eval_props.get("url").map(Value::as_string);
                NodeKind::Window { style, title, url }
            }
            "table" => {
                let headers = match eval_props.get("headers") {
                    Some(Value::List(l)) => l.iter().map(Value::as_string).collect(),
                    _ => Vec::new(),
                };
                let rows = match eval_props.get("rows") {
                    Some(Value::List(l)) => l
                        .iter()
                        .map(|r| match r {
                            Value::List(cells) => cells.iter().map(Value::as_string).collect(),
                            other => vec![other.as_string()],
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                let zebra = eval_props
                    .get("zebra")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                let compact = eval_props
                    .get("compact")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                NodeKind::Table {
                    headers,
                    rows,
                    zebra,
                    compact,
                }
            }
            "chart" => NodeKind::Chart(parse_chart(&eval_args, &eval_props)),
            "rect" => NodeKind::Shape(ShapeKind::Rect),
            "circle" => NodeKind::Shape(ShapeKind::Circle),
            "ellipse" => NodeKind::Shape(ShapeKind::Ellipse),
            "polygon" => {
                let sides = eval_props
                    .get("sides")
                    .and_then(Value::as_f32)
                    .unwrap_or(6.0)
                    .max(3.0) as u32;
                NodeKind::Shape(ShapeKind::Polygon { sides })
            }
            "star" => {
                let points = eval_props
                    .get("points")
                    .and_then(Value::as_f32)
                    .unwrap_or(5.0)
                    .max(3.0) as u32;
                let inner_ratio = eval_props
                    .get("inner")
                    .and_then(Value::as_f32)
                    .unwrap_or(0.45);
                NodeKind::Shape(ShapeKind::Star {
                    points,
                    inner_ratio,
                })
            }
            "line" => {
                let x1 = eval_props.get("x1").and_then(Value::as_f32).unwrap_or(0.0);
                let y1 = eval_props.get("y1").and_then(Value::as_f32).unwrap_or(0.0);
                let x2 = eval_props
                    .get("x2")
                    .and_then(Value::as_f32)
                    .unwrap_or(100.0);
                let y2 = eval_props.get("y2").and_then(Value::as_f32).unwrap_or(0.0);
                NodeKind::Shape(ShapeKind::Line { x1, y1, x2, y2 })
            }
            "path" => {
                let d = eval_props
                    .get("d")
                    .map(Value::as_string)
                    .or_else(|| eval_args.first().map(Value::as_string))
                    .unwrap_or_default();
                let viewbox = eval_props.get("viewbox").and_then(|v| match v {
                    Value::Size(w, h) => Some((*w as f32, *h as f32)),
                    _ => None,
                });
                NodeKind::Shape(ShapeKind::Path { d, viewbox })
            }
            "image" | "img" => {
                let src = eval_props
                    .get("src")
                    .map(Value::as_string)
                    .or_else(|| eval_args.first().map(Value::as_string))
                    .unwrap_or_default();
                let fit = eval_props
                    .get("fit")
                    .map(|v| match v.as_string().to_ascii_lowercase().as_str() {
                        "contain" => ImageFit::Contain,
                        "fill" => ImageFit::Fill,
                        _ => ImageFit::Cover,
                    })
                    .unwrap_or(ImageFit::Cover);
                NodeKind::Image { src, fit }
            }
            "qr" | "qrcode" => {
                let data = eval_args
                    .first()
                    .map(Value::as_string)
                    .or_else(|| eval_props.get("data").map(Value::as_string))
                    .or_else(|| eval_props.get("url").map(Value::as_string))
                    .unwrap_or_else(|| "https://github.com/Sinfinal/kadro".into());
                let size = eval_props
                    .get("size")
                    .and_then(Value::as_f32)
                    .unwrap_or(104.0)
                    .clamp(48.0, 512.0);
                let fg = eval_props
                    .get("color")
                    .or_else(|| eval_props.get("fg"))
                    .and_then(Value::as_color);
                let bg = eval_props
                    .get("bg")
                    .or_else(|| eval_props.get("fill"))
                    .and_then(Value::as_color);
                let label = eval_props.get("label").map(Value::as_string);
                NodeKind::Qr {
                    data,
                    size,
                    fg,
                    bg,
                    label,
                }
            }
            "callout" | "alert" | "admonition" => {
                let kind_str = eval_props
                    .get("type")
                    .or_else(|| eval_props.get("kind"))
                    .or_else(|| eval_props.get("variant"))
                    .map(Value::as_string)
                    .unwrap_or_else(|| "info".into());
                let variant = match kind_str.to_ascii_lowercase().as_str() {
                    "tip" | "success" | "ok" => CalloutKind::Tip,
                    "warning" | "warn" | "caution" => CalloutKind::Warning,
                    "danger" | "error" | "critical" => CalloutKind::Danger,
                    "note" | "neutral" => CalloutKind::Note,
                    _ => CalloutKind::Info,
                };
                let title = eval_props
                    .get("title")
                    .map(Value::as_string)
                    .or_else(|| eval_args.first().map(Value::as_string));
                let icon = eval_props.get("icon").map(Value::as_string);
                let color = eval_props.get("color").and_then(Value::as_color);
                NodeKind::Callout {
                    variant,
                    title,
                    icon,
                    color,
                }
            }
            "timeline" | "roadmap" => {
                let horizontal = eval_props
                    .get("dir")
                    .or_else(|| eval_props.get("direction"))
                    .map(|v| {
                        !matches!(
                            v.as_string().to_ascii_lowercase().as_str(),
                            "col" | "vertical" | "v"
                        )
                    })
                    .unwrap_or(true);
                let mut items = Vec::new();
                if let Some(Value::List(raw)) =
                    eval_props.get("items").or_else(|| eval_props.get("steps"))
                {
                    for entry in raw {
                        match entry {
                            Value::Map(m) => {
                                let date = m
                                    .get("date")
                                    .or_else(|| m.get("phase"))
                                    .map(Value::as_string)
                                    .unwrap_or_default();
                                let title = m
                                    .get("title")
                                    .or_else(|| m.get("label"))
                                    .map(Value::as_string)
                                    .unwrap_or_default();
                                let desc = m
                                    .get("desc")
                                    .or_else(|| m.get("description"))
                                    .map(Value::as_string);
                                let status = match m
                                    .get("status")
                                    .map(Value::as_string)
                                    .unwrap_or_default()
                                    .to_ascii_lowercase()
                                    .as_str()
                                {
                                    "done" | "complete" | "shipped" => TimelineStatus::Done,
                                    "planned" | "upcoming" | "todo" | "next" => {
                                        TimelineStatus::Planned
                                    }
                                    _ => TimelineStatus::Active,
                                };
                                let color = m.get("color").and_then(Value::as_color);
                                items.push(TimelineItem {
                                    date,
                                    title,
                                    desc,
                                    status,
                                    color,
                                });
                            }
                            other => {
                                items.push(TimelineItem {
                                    date: String::new(),
                                    title: other.as_string(),
                                    desc: None,
                                    status: TimelineStatus::Active,
                                    color: None,
                                });
                            }
                        }
                    }
                }
                NodeKind::Timeline { items, horizontal }
            }
            "tree" | "filetree" => {
                let title = eval_props
                    .get("title")
                    .map(Value::as_string)
                    .or_else(|| eval_args.first().map(Value::as_string));
                let items = match eval_props.get("items").or_else(|| eval_props.get("lines")) {
                    Some(Value::List(l)) => l.iter().map(Value::as_string).collect(),
                    _ => raw_text_block
                        .map(|raw| raw.lines().map(ToString::to_string).collect())
                        .unwrap_or_default(),
                };
                let font_size = eval_props
                    .get("size")
                    .or_else(|| eval_props.get("font_size"))
                    .and_then(Value::as_f32)
                    .unwrap_or(13.0);
                NodeKind::Tree {
                    title,
                    items,
                    font_size,
                }
            }
            "stat" | "kpi" | "metric" => {
                let label = eval_props
                    .get("label")
                    .or_else(|| eval_props.get("title"))
                    .map(Value::as_string)
                    .or_else(|| eval_args.first().map(Value::as_string))
                    .unwrap_or_else(|| "Metric".into());
                let value = eval_props
                    .get("value")
                    .map(Value::as_string)
                    .or_else(|| eval_args.get(1).map(Value::as_string))
                    .unwrap_or_else(|| "0".into());
                let delta = eval_props
                    .get("delta")
                    .or_else(|| eval_props.get("change"))
                    .map(Value::as_string);
                let trend = match eval_props.get("trend").or_else(|| eval_props.get("spark")) {
                    Some(Value::List(l)) => l.iter().filter_map(Value::as_f64).collect(),
                    _ => Vec::new(),
                };
                let color = eval_props.get("color").and_then(Value::as_color);
                let icon = eval_props.get("icon").map(Value::as_string);
                NodeKind::Stat {
                    label,
                    value,
                    delta,
                    trend,
                    color,
                    icon,
                }
            }
            "quote" | "testimonial" => {
                let text = eval_args
                    .first()
                    .map(Value::as_string)
                    .or_else(|| eval_props.get("text").map(Value::as_string))
                    .unwrap_or_default();
                let author = eval_props.get("author").map(Value::as_string);
                let role = eval_props
                    .get("role")
                    .or_else(|| eval_props.get("title"))
                    .map(Value::as_string);
                let avatar = eval_props.get("avatar").map(Value::as_string);
                let color = eval_props.get("color").and_then(Value::as_color);
                NodeKind::Quote {
                    text,
                    author,
                    role,
                    avatar,
                    color,
                }
            }
            "steps" | "stepper" => {
                let horizontal = eval_props
                    .get("dir")
                    .or_else(|| eval_props.get("direction"))
                    .map(|v| {
                        !matches!(
                            v.as_string().to_ascii_lowercase().as_str(),
                            "col" | "vertical" | "v"
                        )
                    })
                    .unwrap_or(true);
                let active = eval_props
                    .get("active")
                    .and_then(Value::as_f32)
                    .map(|n| n.max(1.0) as usize);
                let color = eval_props.get("color").and_then(Value::as_color);
                let mut items = Vec::new();
                if let Some(Value::List(raw)) =
                    eval_props.get("items").or_else(|| eval_props.get("steps"))
                {
                    for entry in raw {
                        match entry {
                            Value::Map(m) => {
                                let title = m
                                    .get("title")
                                    .or_else(|| m.get("label"))
                                    .map(Value::as_string)
                                    .unwrap_or_default();
                                let desc = m
                                    .get("desc")
                                    .or_else(|| m.get("description"))
                                    .map(Value::as_string);
                                let icon = m.get("icon").map(Value::as_string);
                                items.push(StepItem { title, desc, icon });
                            }
                            other => items.push(StepItem {
                                title: other.as_string(),
                                desc: None,
                                icon: None,
                            }),
                        }
                    }
                }
                NodeKind::Steps {
                    items,
                    active,
                    horizontal,
                    color,
                }
            }
            "kanban" | "board" => {
                let mut columns = Vec::new();
                if let Some(Value::List(raw_cols)) =
                    eval_props.get("columns").or_else(|| eval_props.get("cols"))
                {
                    for col_v in raw_cols {
                        if let Value::Map(cm) = col_v {
                            let title = cm
                                .get("title")
                                .or_else(|| cm.get("name"))
                                .map(Value::as_string)
                                .unwrap_or_else(|| "Column".into());
                            let color = cm.get("color").and_then(Value::as_color);
                            let mut cards = Vec::new();
                            if let Some(Value::List(raw_cards)) =
                                cm.get("cards").or_else(|| cm.get("items"))
                            {
                                for cv in raw_cards {
                                    match cv {
                                        Value::Map(m) => {
                                            cards.push(KanbanCard {
                                                title: m
                                                    .get("title")
                                                    .or_else(|| m.get("label"))
                                                    .map(Value::as_string)
                                                    .unwrap_or_default(),
                                                tag: m
                                                    .get("tag")
                                                    .or_else(|| m.get("badge"))
                                                    .map(Value::as_string),
                                                meta: m
                                                    .get("meta")
                                                    .or_else(|| m.get("owner"))
                                                    .map(Value::as_string),
                                                color: m.get("color").and_then(Value::as_color),
                                            });
                                        }
                                        other => cards.push(KanbanCard {
                                            title: other.as_string(),
                                            tag: None,
                                            meta: None,
                                            color: None,
                                        }),
                                    }
                                }
                            }
                            columns.push(KanbanColumn {
                                title,
                                color,
                                cards,
                            });
                        }
                    }
                }
                NodeKind::Kanban { columns }
            }
            other => {
                return Err(KadroError::Eval(format!(
                    "Unknown element `{other}` at {}:{} (try `card`, `row`, `col`, `grid`, `text`, `badge`, `icon`, `chart`, `code`, `window`, `table`, `qr`, `callout`, `timeline`, `tree`, `stat`, `quote`, `steps`, `kanban`)",
                    span.line, span.col
                )));
            }
        };

        let mut node = Node::new(id, kind);
        node.span = Some(span);
        apply_layout_and_style(&mut node, &eval_props, &self.theme_name);

        // Ergonomic shorthand: `callout type=tip title="..." text="..."` injects a child text node
        if matches!(node.kind, NodeKind::Callout { .. })
            && body.is_empty()
            && let Some(msg) = eval_props.get("text").or_else(|| eval_props.get("message"))
        {
            let th = self.active_theme();
            let mut tnode = Node::new(
                self.next_id("callout_text"),
                NodeKind::Text {
                    content: msg.as_string(),
                    typo: Typography {
                        size: 13.5,
                        weight: 400,
                        color: Some(th.text_secondary),
                        line_height: 1.45,
                        ..Default::default()
                    },
                },
            );
            tnode.span = Some(span);
            node.children.push(tnode);
        }

        for stmt in body {
            self.eval_child_stmt(stmt, &mut node.children, out_connectors, slot_children)?;
        }

        Ok(node)
    }
}

fn parse_justify(s: &str) -> JustifyContent {
    match s.to_ascii_lowercase().as_str() {
        "center" => JustifyContent::Center,
        "end" | "right" | "bottom" => JustifyContent::End,
        "between" | "space-between" => JustifyContent::Between,
        "around" | "space-around" => JustifyContent::Around,
        "evenly" | "space-evenly" => JustifyContent::Evenly,
        _ => JustifyContent::Start,
    }
}

fn parse_align(s: &str) -> AlignItems {
    match s.to_ascii_lowercase().as_str() {
        "start" | "top" | "left" => AlignItems::Start,
        "center" | "middle" => AlignItems::Center,
        "end" | "bottom" | "right" => AlignItems::End,
        "baseline" => AlignItems::Baseline,
        _ => AlignItems::Stretch,
    }
}

fn parse_anchor(s: &str) -> AnchorSide {
    match s.to_ascii_lowercase().as_str() {
        "top" | "n" => AnchorSide::Top,
        "right" | "e" => AnchorSide::Right,
        "bottom" | "s" => AnchorSide::Bottom,
        "left" | "w" => AnchorSide::Left,
        "center" => AnchorSide::Center,
        _ => AnchorSide::Auto,
    }
}

fn apply_typography(typo: &mut Typography, props: &HashMap<String, Value>) {
    if let Some(s) = props.get("size").and_then(Value::as_f32) {
        typo.size = s;
    }
    if let Some(w) = props.get("weight") {
        typo.weight = match w {
            Value::Number(n) => (*n as u16).clamp(100, 900),
            _ => match w.as_string().to_ascii_lowercase().as_str() {
                "thin" => 300,
                "normal" | "regular" => 400,
                "medium" => 500,
                "semibold" => 600,
                "bold" => 700,
                "extrabold" | "black" => 800,
                _ => 400,
            },
        };
    }
    if props.get("bold").and_then(Value::as_bool) == Some(true) {
        typo.weight = 700;
    }
    if let Some(c) = props.get("color").and_then(Value::as_color) {
        typo.color = Some(c);
    }
    if let Some(f) = props.get("font").or_else(|| props.get("family")) {
        typo.family = match f.as_string().to_ascii_lowercase().as_str() {
            "mono" | "code" | "monospace" => FontFamily::Mono,
            "serif" => FontFamily::Serif,
            _ => FontFamily::Sans,
        };
    }
    if let Some(a) = props.get("align") {
        typo.align = match a.as_string().to_ascii_lowercase().as_str() {
            "center" => TextAlign::Center,
            "right" | "end" => TextAlign::Right,
            _ => TextAlign::Left,
        };
    }
    if let Some(lh) = props
        .get("leading")
        .or_else(|| props.get("line_height"))
        .and_then(Value::as_f32)
    {
        typo.line_height = lh;
    }
    if let Some(ls) = props
        .get("tracking")
        .or_else(|| props.get("letter_spacing"))
        .and_then(Value::as_f32)
    {
        typo.letter_spacing = ls;
    }
    if let Some(ml) = props.get("max_lines").and_then(Value::as_f32) {
        typo.max_lines = Some(ml.max(1.0) as usize);
    }
    if let Some(b) = props.get("italic").and_then(Value::as_bool) {
        typo.italic = b;
    }
    if let Some(b) = props.get("underline").and_then(Value::as_bool) {
        typo.underline = b;
    }
    if let Some(b) = props.get("uppercase").and_then(Value::as_bool) {
        typo.uppercase = b;
    }
}

fn parse_line_list(val: Option<&Value>) -> Vec<usize> {
    match val {
        Some(Value::List(items)) => items
            .iter()
            .filter_map(Value::as_f32)
            .map(|n| n.max(1.0) as usize)
            .collect(),
        Some(Value::String(s)) => {
            let mut lines = Vec::new();
            for part in s.split(',') {
                let p = part.trim();
                if let Some((a, b)) = p.split_once('-') {
                    if let (Ok(start), Ok(end)) =
                        (a.trim().parse::<usize>(), b.trim().parse::<usize>())
                    {
                        for l in start..=end {
                            lines.push(l);
                        }
                    }
                } else if let Ok(n) = p.parse::<usize>() {
                    lines.push(n);
                }
            }
            lines
        }
        Some(Value::Number(n)) => vec![(*n).max(1.0) as usize],
        _ => Vec::new(),
    }
}

fn parse_chart(args: &[Value], props: &HashMap<String, Value>) -> ChartSpec {
    let kind_str = props
        .get("type")
        .or_else(|| props.get("kind"))
        .map(Value::as_string)
        .or_else(|| args.first().map(Value::as_string))
        .unwrap_or_else(|| "bar".into());
    let kind = match kind_str.to_ascii_lowercase().as_str() {
        "hbar" | "horizontal" | "horizontal_bar" => ChartKind::HBar,
        "line" => ChartKind::Line,
        "area" => ChartKind::Area,
        "donut" | "pie" | "ring" => ChartKind::Donut,
        "spark" | "sparkline" => ChartKind::Spark,
        "radar" | "spider" => ChartKind::Radar,
        "heatmap" | "heat" => ChartKind::Heatmap,
        _ => ChartKind::Bar,
    };
    let title = props.get("title").map(Value::as_string);
    let unit = props.get("unit").map(Value::as_string);
    let labels = match props.get("labels") {
        Some(Value::List(l)) => l.iter().map(Value::as_string).collect(),
        _ => Vec::new(),
    };
    let colors = match props.get("colors") {
        Some(Value::List(l)) => l.iter().filter_map(Value::as_color).collect(),
        _ => Vec::new(),
    };
    let show_values = props
        .get("show_values")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let show_grid = props
        .get("show_grid")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let show_legend = props
        .get("show_legend")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let mut series = Vec::new();
    if let Some(Value::List(raw_series)) = props.get("series") {
        for (idx, item) in raw_series.iter().enumerate() {
            match item {
                Value::Map(m) => {
                    let name = m
                        .get("name")
                        .map(Value::as_string)
                        .unwrap_or_else(|| format!("Series {}", idx + 1));
                    let values = match m.get("values") {
                        Some(Value::List(vs)) => vs.iter().filter_map(Value::as_f64).collect(),
                        _ => Vec::new(),
                    };
                    let color = m.get("color").and_then(Value::as_color);
                    series.push(ChartSeries {
                        name,
                        values,
                        color,
                    });
                }
                Value::List(row) => {
                    if let Some(first) = row.first() {
                        if first.as_f64().is_none() {
                            let name = first.as_string();
                            let values = row[1..].iter().filter_map(Value::as_f64).collect();
                            series.push(ChartSeries {
                                name,
                                values,
                                color: None,
                            });
                        } else {
                            let values = row.iter().filter_map(Value::as_f64).collect();
                            series.push(ChartSeries {
                                name: format!("Series {}", idx + 1),
                                values,
                                color: None,
                            });
                        }
                    }
                }
                _ => {}
            }
        }
    } else if let Some(Value::List(vals)) = props.get("values").or_else(|| props.get("data")) {
        let values: Vec<f64> = vals.iter().filter_map(Value::as_f64).collect();
        series.push(ChartSeries {
            name: title.clone().unwrap_or_else(|| "Value".into()),
            values,
            color: colors.first().copied(),
        });
    }

    ChartSpec {
        kind,
        title,
        labels,
        series,
        unit,
        show_values,
        show_grid,
        show_legend,
        colors,
    }
}

fn apply_layout_and_style(node: &mut Node, props: &HashMap<String, Value>, theme_name: &str) {
    let th = Theme::by_name(theme_name);
    if let Some(Value::Size(w, h)) = props.get("size") {
        node.layout.width = DimensionValue::Px(*w as f32);
        node.layout.height = DimensionValue::Px(*h as f32);
    }
    if let Some(v) = props.get("w").or_else(|| props.get("width")) {
        node.layout.width = v.as_dimension();
    }
    if let Some(v) = props.get("h").or_else(|| props.get("height")) {
        node.layout.height = v.as_dimension();
    }
    if let Some(v) = props.get("min_w").or_else(|| props.get("min_width")) {
        node.layout.min_width = v.as_dimension();
    }
    if let Some(v) = props.get("min_h").or_else(|| props.get("min_height")) {
        node.layout.min_height = v.as_dimension();
    }
    if let Some(v) = props.get("max_w").or_else(|| props.get("max_width")) {
        node.layout.max_width = v.as_dimension();
    }
    if let Some(v) = props.get("max_h").or_else(|| props.get("max_height")) {
        node.layout.max_height = v.as_dimension();
    }
    if let Some(e) = props
        .get("pad")
        .or_else(|| props.get("padding"))
        .and_then(Value::as_edges)
    {
        node.layout.padding = e;
    }
    if let Some(e) = props.get("margin").and_then(Value::as_edges) {
        node.layout.margin = e;
    }
    if let Some(g) = props.get("gap").and_then(Value::as_f32) {
        node.layout.gap = Some(g);
    }
    if let Some(g) = props.get("row_gap").and_then(Value::as_f32) {
        node.layout.row_gap = Some(g);
    }
    if let Some(g) = props.get("col_gap").and_then(Value::as_f32) {
        node.layout.col_gap = Some(g);
    }
    if let Some(d) = props.get("dir").or_else(|| props.get("direction")) {
        node.layout.direction = Some(match d.as_string().to_ascii_lowercase().as_str() {
            "row" | "horizontal" => FlexDirection::Row,
            _ => FlexDirection::Column,
        });
    }
    if let Some(b) = props.get("wrap").and_then(Value::as_bool) {
        node.layout.wrap = b;
    }
    if let Some(j) = props.get("justify") {
        node.layout.justify = Some(parse_justify(&j.as_string()));
    }
    if let Some(a) = props.get("align")
        && !matches!(node.kind, NodeKind::Text { .. })
    {
        node.layout.align = Some(parse_align(&a.as_string()));
    }
    if let Some(a) = props.get("align_self") {
        node.layout.align_self = Some(parse_align(&a.as_string()));
    }
    if let Some(g) = props
        .get("grow")
        .or_else(|| props.get("flex"))
        .and_then(Value::as_f32)
    {
        node.layout.grow = g;
    }
    if let Some(s) = props.get("shrink").and_then(Value::as_f32) {
        node.layout.shrink = Some(s);
    }
    if let Some(cs) = props.get("col_span").and_then(Value::as_f32) {
        node.layout.col_span = Some(cs.max(1.0) as u16);
    }
    if let Some(rs) = props.get("row_span").and_then(Value::as_f32) {
        node.layout.row_span = Some(rs.max(1.0) as u16);
    }
    if let Some(Value::List(coords)) = props.get("pos")
        && coords.len() >= 2
    {
        node.layout.absolute = true;
        node.layout.x = coords[0].as_f32();
        node.layout.y = coords[1].as_f32();
    }
    if let Some(x) = props.get("x").and_then(Value::as_f32) {
        node.layout.absolute = true;
        node.layout.x = Some(x);
    }
    if let Some(y) = props.get("y").and_then(Value::as_f32) {
        node.layout.absolute = true;
        node.layout.y = Some(y);
    }
    if let Some(r) = props.get("right").and_then(Value::as_f32) {
        node.layout.absolute = true;
        node.layout.right = Some(r);
    }
    if let Some(b) = props.get("bottom").and_then(Value::as_f32) {
        node.layout.absolute = true;
        node.layout.bottom = Some(b);
    }
    if let Some(ar) = props.get("aspect").and_then(Value::as_f32) {
        node.layout.aspect_ratio = Some(ar);
    }
    if let Some(c) = props.get("clip").and_then(Value::as_bool) {
        node.layout.clip = c;
    }
    if let Some(o) = props.get("overlay").and_then(Value::as_bool) {
        node.layout.overlay = o;
    }

    // Visual properties
    if let Some(p) = props
        .get("fill")
        .or_else(|| props.get("bg"))
        .and_then(Value::as_paint)
    {
        node.style.fill = p;
    }
    if let Some(c) = props
        .get("border")
        .or_else(|| props.get("stroke"))
        .and_then(Value::as_color)
    {
        node.style.stroke = Some(c);
        if node.style.stroke_width == 0.0 {
            node.style.stroke_width = 1.25;
        }
    }
    if let Some(sw) = props
        .get("border_w")
        .or_else(|| props.get("stroke_width"))
        .and_then(Value::as_f32)
    {
        node.style.stroke_width = sw;
    }
    if let Some(d) = props.get("dash").or_else(|| props.get("stroke_dash")) {
        node.style.stroke_dash = Some(d.as_string());
    }
    if let Some(r) = props
        .get("radius")
        .or_else(|| props.get("r"))
        .and_then(Value::as_f32)
    {
        node.style.radius = r;
    }
    if let Some(o) = props.get("opacity").and_then(Value::as_f32) {
        node.style.opacity = o.clamp(0.0, 1.0);
    }
    if let Some(sh) = props.get("shadow") {
        let name = sh.as_string();
        node.style.shadow = Shadow::preset(&name, th.dark);
        node.style.shadow_preset = Some(name);
    }
    if let Some(rot) = props.get("rotate").and_then(Value::as_f32) {
        node.style.rotation = rot;
    }
    if let Some(blur) = props.get("blur").and_then(Value::as_f32) {
        node.style.blur = blur;
    }
    if let Some(sk) = props.get("sketch").and_then(Value::as_bool) {
        node.style.sketch = Some(sk);
    }
    if let Some(ab) = props.get("accent_bar").and_then(Value::as_color) {
        node.style.accent_bar = Some(ab);
    }
}
