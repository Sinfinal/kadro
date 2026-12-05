//! GBNF constrained-decoding grammar and compact LLM reference specification for Kadro DSL (.kdr).

pub const KADRO_GBNF: &str = r####"# Kadro DSL (.kdr) GBNF Grammar for Constrained Decoding
root        ::= ws (stmt ws)*

stmt        ::= theme-stmt
              | var-stmt
              | comp-stmt
              | artboard-stmt
              | use-stmt
              | for-stmt
              | connect-stmt
              | node-stmt

theme-stmt  ::= "theme" ws expr (ws block)? nl
var-stmt    ::= var ws "=" ws expr nl
comp-stmt   ::= "component" ws ident ("(" ws param-list? ws ")")? ws block
param-list  ::= param (ws "," ws param)*
param       ::= var (ws "=" ws expr)?

artboard-stmt ::= "artboard" ws string (ws size-lit)? (ws prop)* ws block
use-stmt    ::= "use" ws ident ("(" ws arg-list? ws ")")? (ws block)?
for-stmt    ::= "for" ws var (ws "," ws var)? ws "in" ws expr ws block
connect-stmt ::= "connect" ws node-ref ws ("->" | "<->") ws node-ref (ws prop)* nl
node-ref    ::= "#" ident | ident

node-stmt   ::= node-tag (ws "#" ident)? (ws pos-arg)* (ws prop)* (ws block)? nl?
node-tag    ::= "row" | "col" | "grid" | "stack" | "card" | "frame" | "spacer" | "divider"
              | "text" | "h1" | "h2" | "h3" | "badge" | "kbd" | "icon" | "avatar" | "progress"
              | "code" | "window" | "table" | "chart" | "qr" | "callout" | "timeline" | "tree" | "stat"
              | "quote" | "steps" | "kanban" | "rect" | "circle" | "ellipse" | "polygon" | "star" | "line" | "path" | "image" | "slot"

block       ::= "{" ws (stmt ws)* "}"
pos-arg     ::= string | number | var
prop        ::= ident "=" prop-val
prop-val    ::= expr ("," expr)*
arg-list    ::= (ident "=" expr | expr) (ws "," ws (ident "=" expr | expr))*

expr        ::= term (ws ("+" | "-") ws term)*
term        ::= primary (ws ("*" | "/") ws primary)*
primary     ::= string | size-lit | percent | number | bool | hex-color | var | fn-call | list | map | ident
fn-call     ::= ident "(" ws (expr (ws "," ws expr)*)? ws ")"
list        ::= "[" ws (expr (ws "," ws expr)*)? ws "]"
map         ::= "{" ws (ident ws ":" ws expr (ws "," ws ident ws ":" ws expr)*)? ws "}"

var         ::= "$" [a-zA-Z_][a-zA-Z0-9_]*
ident       ::= [a-zA-Z_][a-zA-Z0-9_-]*
hex-color   ::= "#" [0-9a-fA-F]{3,8}
size-lit    ::= [0-9]+ "x" [0-9]+
percent     ::= [0-9]+ ("." [0-9]+)? "%"
number      ::= "-"? [0-9]+ ("." [0-9]+)?
bool        ::= "true" | "false"
string      ::= "\"" ([^"\\] | "\\" .)* "\""
ws          ::= [ \t\r\n]*
nl          ::= [ \t]* ("\r"? "\n" | ";")?
"####;

pub const KADRO_DSL_SPEC: &str = r#"# Kadro DSL (.kdr) Quick Reference

## Structure
- `theme "obsidian"` (themes: obsidian, linear, vercel, paper, blueprint, nord, catppuccin, solarized, terminal, editorial, glass, sketch)
- `$var = #6366f1` (variables; built-in color fns: `alpha(c, a)`, `mix(c1, c2, t)`, `lighten(c, a)`, `darken(c, a)`, `contrast_text(bg)`, `linear(angle, c1, c2, ...)`, `radial(c1, c2)`)
- `component name($p1, $p2=default) { ... }` + `use name(v1, v2)`
- `for $item in ["A", "B"] { ... }`
- `artboard "Title" size=1280x720 pad=40 gap=20 backdrop=dots|grid|blueprint|radial_glow|paper|none { ... }`

## Elements
- Containers: `row`, `col`, `grid cols=3`, `stack`, `card`, `frame`, `callout type=info|tip|warning|danger|note title="..."`, `window style=mac|terminal|browser|phone title="..."`
- Content: `text "..." size=18 weight=700 color=#fff align=left|center|right leading=1.4 font=sans|mono|serif max_lines=3`
- Widgets: `badge "Label" icon="zap" fill=... color=...`, `kbd "⌘K"`, `icon "layers" size=24 color=...`, `avatar "SF" size=36 status=#10b981`, `progress value=75 max=100 ring=false`, `qr "https://..." size=104 label="Scan"`, `stat label="Latency" value="1.7 ms" delta="-74x" trend=[10,5,2]`, `quote "Text" author="Name" role="Role" avatar="NM"`, `divider`, `spacer`
- Code & Data: `code lang="rust" line_numbers=true highlight="2-4" { """...""" }`, `tree title="src/" items=["crates/", "  core/ # IR"]`, `timeline dir=horizontal|vertical items=[{date:"v1.0", title:"Core", desc:"...", status:"done"}]`, `steps dir=horizontal|vertical active=2 items=[{title:"Step", desc:"..."}]`, `kanban columns=[{title:"Todo", color:#818cf8, cards:[{title:"Task", tag:"CLI", meta:"2 pts"}]}]`, `table headers=[...] rows=[[...]]`, `chart type=bar|hbar|line|area|donut|spark|radar|heatmap labels=[...] values=[...] unit="ms"`
- Shapes: `rect`, `circle`, `ellipse`, `polygon sides=6`, `star points=5`, `line`, `path d="..."`, `image src="..."`
- Diagrams: tag nodes with `#id` (`card #api { ... }`), then `connect #api -> #db label="SQL" style=orthogonal|curved|straight|elbow|sketch arrow=end|both|none|diamond|circle|crow dashed=false color=#38bdf8`

## Common Layout & Visual Props
`w`, `h`, `min_w`, `max_w`, `pad` (e.g. `16` or `12,24`), `margin`, `gap`, `justify` (start|center|end|between|around|evenly), `align` (start|center|end|stretch|baseline), `grow`, `wrap`, `col_span`, `row_span`, `pos=x,y`, `fill`/`bg`, `border`/`stroke`, `border_w`, `radius`, `shadow` (sm|md|lg|xl|glow), `opacity`, `accent_bar`, `sketch`
"#;
