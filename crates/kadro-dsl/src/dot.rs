use kadro_core::*;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

/// Convert a Graphviz DOT (`digraph` or `graph`) document into a clean, themed Kadro `.kdr` scene.
pub fn dot_to_kdr(src: &str, theme_name: &str) -> Result<String> {
    let mut nodes: BTreeMap<String, String> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    let mut edges: Vec<(String, String, Option<String>, bool)> = Vec::new();
    let mut horizontal = true;
    let mut graph_title: Option<String> = None;

    // Strip C-style /* ... */ comments and // line comments
    let cleaned = strip_dot_comments(src);

    let mut ensure_node = |id: &str, lbl: Option<String>| {
        if !nodes.contains_key(id) {
            order.push(id.to_string());
            nodes.insert(id.to_string(), lbl.unwrap_or_else(|| id.to_string()));
        } else if let Some(l) = lbl {
            nodes.insert(id.to_string(), l);
        }
    };

    for raw_stmt in split_dot_statements(&cleaned) {
        let stmt = raw_stmt.trim();
        if stmt.is_empty() {
            continue;
        }
        let lower = stmt.to_ascii_lowercase();
        if lower.starts_with("digraph")
            || lower.starts_with("strict digraph")
            || lower.starts_with("graph ")
            || lower.starts_with("strict graph")
            || lower.starts_with("subgraph")
            || stmt == "{"
            || stmt == "}"
        {
            continue;
        }
        if lower.starts_with("rankdir") {
            horizontal = !(lower.contains("tb") || lower.contains("td") || lower.contains("bt"));
            continue;
        }
        if lower.starts_with("label")
            && stmt.contains('=')
            && !stmt.contains("->")
            && !stmt.contains("--")
        {
            if let Some((_, rhs)) = stmt.split_once('=') {
                let t = unquote(rhs.trim());
                if !t.is_empty() {
                    graph_title = Some(t);
                }
            }
            continue;
        }
        if lower.starts_with("node ")
            || lower.starts_with("node[")
            || lower.starts_with("edge ")
            || lower.starts_with("edge[")
            || lower.starts_with("graph[")
        {
            continue;
        }

        // Split off trailing `[attr=val, ...]` block if present
        let (head, attrs) = split_dot_attrs(stmt);
        let attr_map = parse_dot_attrs(attrs);
        let dashed = attr_map.get("style").is_some_and(|s| {
            s.to_ascii_lowercase().contains("dash") || s.to_ascii_lowercase().contains("dot")
        });
        let attr_label = attr_map.get("label").cloned();

        // Check for edge (`->` or `--`)
        if head.contains("->") || head.contains("--") {
            let sep = if head.contains("->") { "->" } else { "--" };
            let chain: Vec<String> = head
                .split(sep)
                .map(clean_dot_id)
                .filter(|s| !s.is_empty())
                .collect();
            for w in chain.windows(2) {
                let u = &w[0];
                let v = &w[1];
                ensure_node(u, None);
                ensure_node(v, None);
                edges.push((u.clone(), v.clone(), attr_label.clone(), dashed));
            }
        } else {
            let id = clean_dot_id(head);
            if !id.is_empty() && !id.contains('=') {
                ensure_node(&id, attr_label);
            }
        }
    }

    if nodes.is_empty() {
        return Err(KadroError::Other(
            "No Graphviz DOT nodes or edges found (expected `digraph G { A -> B; }`)".into(),
        ));
    }

    // Topological BFS layering
    let mut indeg: HashMap<String, usize> = order.iter().map(|id| (id.clone(), 0)).collect();
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for (u, v, _, _) in &edges {
        if u != v {
            *indeg.entry(v.clone()).or_insert(0) += 1;
            adj.entry(u.clone()).or_default().push(v.clone());
        }
    }
    let mut rank: HashMap<String, usize> = HashMap::new();
    let mut q: VecDeque<String> = VecDeque::new();
    for id in &order {
        if indeg.get(id).copied().unwrap_or(0) == 0 {
            rank.insert(id.clone(), 0);
            q.push_back(id.clone());
        }
    }
    let mut visited: HashSet<String> = q.iter().cloned().collect();
    while let Some(u) = q.pop_front() {
        let ru = rank.get(&u).copied().unwrap_or(0);
        if let Some(nbrs) = adj.get(&u) {
            for v in nbrs {
                let nr = (ru + 1).min(10);
                let e = rank.entry(v.clone()).or_insert(0);
                if nr > *e {
                    *e = nr;
                }
                if let Some(d) = indeg.get_mut(v) {
                    *d = d.saturating_sub(1);
                    if *d == 0 && visited.insert(v.clone()) {
                        q.push_back(v.clone());
                    }
                }
            }
        }
    }
    for id in &order {
        rank.entry(id.clone()).or_insert(0);
    }

    let max_rank = rank.values().copied().max().unwrap_or(0);
    let mut layers: Vec<Vec<String>> = vec![Vec::new(); max_rank + 1];
    for id in &order {
        layers[rank.get(id).copied().unwrap_or(0)].push(id.clone());
    }

    let max_per_layer = layers.iter().map(Vec::len).max().unwrap_or(1);
    let max_lbl = edges
        .iter()
        .filter_map(|(_, _, l, _)| l.as_ref().map(|s| s.chars().count()))
        .max()
        .unwrap_or(0);

    let (w, h, outer_gap) = if horizontal {
        let gap = if max_lbl > 0 {
            (max_lbl * 8 + 42).clamp(84, 148)
        } else {
            58
        };
        let width =
            (layers.len() * 195 + layers.len().saturating_sub(1) * gap + 120).clamp(1080, 1800);
        let height = (max_per_layer * 130 + 240).clamp(560, 1100);
        (width, height, gap)
    } else {
        let gap = if max_lbl > 0 { 68 } else { 48 };
        let width = (max_per_layer * 270 + 140).clamp(960, 1600);
        let height = (layers.len() * (100 + gap) + 210).clamp(620, 1500);
        (width, height, gap)
    };

    let palette = [
        "#818cf8", "#34d399", "#38bdf8", "#fbbf24", "#f472b6", "#c084fc",
    ];
    let title = graph_title.unwrap_or_else(|| "Imported Graphviz Diagram".into());
    let esc_title = title.replace('"', "\\\"");

    let mut out = format!("theme \"{theme_name}\"\n\n");
    out.push_str(&format!(
        "artboard \"{esc_title}\" size={w}x{h} pad=44 gap=24 backdrop=dots {{\n"
    ));
    out.push_str("  row justify=between align=center {\n");
    out.push_str(&format!("    text \"{esc_title}\" size=26 weight=700\n"));
    out.push_str(&format!(
        "    badge \"{} nodes • {} edges (DOT)\" icon=\"git-branch\" color=#a5b4fc\n",
        nodes.len(),
        edges.len()
    ));
    out.push_str("  }\n\n");

    let outer = if horizontal { "row" } else { "col" };
    let inner = if horizontal { "col" } else { "row" };
    out.push_str(&format!(
        "  {outer} gap={outer_gap} grow=1 align=center justify=center {{\n"
    ));
    for (li, layer) in layers.iter().enumerate() {
        if layer.is_empty() {
            continue;
        }
        let col_hex = palette[li % palette.len()];
        out.push_str(&format!("    {inner} gap=24 grow=1 justify=center {{\n"));
        for id in layer {
            let sid = slugify(id);
            let lbl = nodes.get(id).cloned().unwrap_or_else(|| id.clone());
            let esc = lbl.replace("\\n", "\n").replace('"', "\\\"");
            out.push_str(&format!(
                "      card #{sid} pad=16 gap=6 border={col_hex} accent_bar={col_hex} shadow=md {{\n"
            ));
            out.push_str(&format!(
                "        text \"{}\" size=14 weight=600\n",
                esc.replace('\n', "\\n")
            ));
            out.push_str("      }\n");
        }
        out.push_str("    }\n");
    }
    out.push_str("  }\n\n");

    for (idx, (u, v, lbl, dashed)) in edges.iter().enumerate() {
        let su = slugify(u);
        let sv = slugify(v);
        let col = palette[idx % palette.len()];
        out.push_str(&format!(
            "  connect #{su} -> #{sv} style=orthogonal color={col}"
        ));
        if let Some(l) = lbl {
            out.push_str(&format!(" label=\"{}\"", l.replace('"', "\\\"")));
        }
        if *dashed {
            out.push_str(" dashed=true");
        }
        out.push('\n');
    }

    out.push_str("}\n");
    Ok(out)
}

fn strip_dot_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut in_str = false;
    while i < chars.len() {
        if chars[i] == '"' && (i == 0 || chars[i - 1] != '\\') {
            in_str = !in_str;
            out.push(chars[i]);
            i += 1;
            continue;
        }
        if !in_str {
            if i + 1 < chars.len() && chars[i] == '/' && chars[i + 1] == '/' {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            if i + 1 < chars.len() && chars[i] == '/' && chars[i + 1] == '*' {
                i += 2;
                while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                    i += 1;
                }
                i += 2;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn split_dot_statements(src: &str) -> Vec<String> {
    let mut stmts = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut bracket_depth = 0usize;
    let mut prev = '\0';
    for ch in src.chars() {
        if ch == '"' && prev != '\\' {
            in_str = !in_str;
        }
        if !in_str {
            if ch == '[' {
                bracket_depth += 1;
            } else if ch == ']' {
                bracket_depth = bracket_depth.saturating_sub(1);
            }
            if (ch == ';' || ch == '\n' || ch == '{' || ch == '}') && bracket_depth == 0 {
                let trimmed = cur.trim();
                if !trimmed.is_empty() {
                    stmts.push(trimmed.to_string());
                }
                cur.clear();
                prev = ch;
                continue;
            }
        }
        cur.push(ch);
        prev = ch;
    }
    if !cur.trim().is_empty() {
        stmts.push(cur.trim().to_string());
    }
    stmts
}

fn split_dot_attrs(stmt: &str) -> (&str, &str) {
    if let Some(start) = stmt.find('[')
        && let Some(end) = stmt.rfind(']')
        && end > start
    {
        return (stmt[..start].trim(), &stmt[start + 1..end]);
    }
    (stmt.trim(), "")
}

fn parse_dot_attrs(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut prev = '\0';
    for ch in raw.chars() {
        if ch == '"' && prev != '\\' {
            in_str = !in_str;
        }
        if !in_str && (ch == ',' || ch == ';') {
            parts.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
        prev = ch;
    }
    if !cur.trim().is_empty() {
        parts.push(cur);
    }
    for p in parts {
        if let Some((k, v)) = p.split_once('=') {
            map.insert(k.trim().to_ascii_lowercase(), unquote(v.trim()));
        }
    }
    map
}

fn clean_dot_id(raw: &str) -> String {
    let base = raw.trim().split(':').next().unwrap_or("").trim();
    unquote(base)
}

fn unquote(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        t[1..t.len() - 1].replace("\\\"", "\"")
    } else {
        t.to_string()
    }
}
