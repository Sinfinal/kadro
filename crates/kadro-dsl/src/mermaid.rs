use kadro_core::*;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

/// Convert a Mermaid `flowchart`, `graph`, `sequenceDiagram`, `erDiagram`, or `stateDiagram-v2`
/// into a clean, themed Kadro `.kdr` source string.
pub fn mermaid_to_kdr(src: &str, theme_name: &str) -> Result<String> {
    let first_meaningful = src
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("%%"))
        .unwrap_or("");
    let lower = first_meaningful.to_ascii_lowercase();
    if lower.starts_with("sequencediagram") {
        return sequence_to_kdr(src, theme_name);
    }
    if lower.starts_with("erdiagram") {
        return erd_to_kdr(src, theme_name);
    }
    if lower.starts_with("statediagram") {
        return state_to_kdr(src, theme_name);
    }
    flowchart_to_kdr(src, theme_name)
}

fn erd_to_kdr(src: &str, theme_name: &str) -> Result<String> {
    struct EntityField {
        ty: String,
        name: String,
        key: Option<String>,
    }
    let mut entities: BTreeMap<String, Vec<EntityField>> = BTreeMap::new();
    let mut entity_order: Vec<String> = Vec::new();
    // (from, to, label, is_many, dashed)
    let mut relations: Vec<(String, String, String, bool, bool)> = Vec::new();
    let mut cur_entity: Option<String> = None;

    for raw in src.lines() {
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with("%%")
            || line.to_ascii_lowercase().starts_with("erdiagram")
        {
            continue;
        }
        if let Some(ref ent) = cur_entity.clone() {
            if line == "}" {
                cur_entity = None;
                continue;
            }
            // Field syntax: `type name [PK|FK|UK] ["comment"]`
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                let ty = parts[0].to_string();
                let name = parts[1].to_string();
                let key = parts
                    .get(2)
                    .map(|k| k.trim_matches(',').to_ascii_uppercase())
                    .filter(|k| matches!(k.as_str(), "PK" | "FK" | "UK"));
                entities
                    .entry(ent.clone())
                    .or_default()
                    .push(EntityField { ty, name, key });
            }
            continue;
        }

        if let Some(ent_raw) = line.strip_suffix('{') {
            let ent = ent_raw.trim().trim_matches('"').to_string();
            if !ent.is_empty() {
                if !entities.contains_key(&ent) {
                    entity_order.push(ent.clone());
                    entities.insert(ent.clone(), Vec::new());
                }
                cur_entity = Some(ent);
            }
            continue;
        }

        // Relationship line: `A ||--o{ B : label`
        if let Some((lhs, rhs, label, is_many, dashed)) = parse_erd_relation(line) {
            for e in [&lhs, &rhs] {
                if !entities.contains_key(e) {
                    entity_order.push(e.clone());
                    entities.insert(e.clone(), Vec::new());
                }
            }
            relations.push((lhs, rhs, label, is_many, dashed));
        }
    }

    if entities.is_empty() {
        return Err(KadroError::Other(
            "No entities or relationships found in Mermaid erDiagram".into(),
        ));
    }

    let palette = [
        "#818cf8", "#34d399", "#38bdf8", "#fbbf24", "#f472b6", "#c084fc",
    ];
    let cols = if entities.len() <= 2 {
        entities.len().max(1)
    } else if entities.len() <= 4 {
        2
    } else {
        3
    };
    let rows = entities.len().div_ceil(cols);
    let max_fields = entities.values().map(Vec::len).max().unwrap_or(2).max(2);
    let card_h_est = 62 + max_fields * 28;
    let w = (cols * 380 + 140).clamp(960, 1680);
    let h = (rows * (card_h_est + 92) + 170).clamp(580, 1400);

    let mut out = format!("theme \"{theme_name}\"\n\n");
    out.push_str(&format!(
        "artboard \"Entity Relationship Diagram\" size={w}x{h} pad=42 gap=24 backdrop=dots {{\n"
    ));
    out.push_str("  row justify=between align=center {\n");
    out.push_str("    text \"Imported Entity Relationship Diagram\" size=26 weight=700\n");
    out.push_str(&format!(
        "    badge \"{} entities • {} relations\" icon=\"database\" color=#a5b4fc\n",
        entities.len(),
        relations.len()
    ));
    out.push_str("  }\n\n");

    out.push_str(&format!(
        "  grid cols={cols} col_gap=110 row_gap=92 grow=1 align=start {{\n"
    ));
    for (idx, ent) in entity_order.iter().enumerate() {
        let fields = &entities[ent];
        let sid = slugify(ent);
        let col = palette[idx % palette.len()];
        let esc_name = ent.replace('"', "\\\"");
        out.push_str(&format!(
            "    card #{sid} pad=16 gap=10 border={col} accent_bar={col} shadow=md {{\n"
        ));
        out.push_str("      row justify=between align=center {\n");
        out.push_str(&format!(
            "        text \"{esc_name}\" size=15 weight=700 font=mono\n"
        ));
        out.push_str(&format!(
            "        badge \"{} cols\" size=11 color={col}\n",
            fields.len()
        ));
        out.push_str("      }\n");
        out.push_str("      divider\n");
        if fields.is_empty() {
            out.push_str("      text \"(no fields specified)\" size=12 color=#94a3b8\n");
        } else {
            for f in fields {
                let fn_esc = f.name.replace('"', "\\\"");
                let ft_esc = f.ty.replace('"', "\\\"");
                out.push_str("      row justify=between align=center gap=8 {\n");
                out.push_str("        row gap=6 align=center {\n");
                if let Some(ref k) = f.key {
                    let kc = if k == "PK" { "#fbbf24" } else { "#38bdf8" };
                    out.push_str(&format!("          badge \"{k}\" size=10 color={kc}\n"));
                }
                out.push_str(&format!(
                    "          text \"{fn_esc}\" size=12.5 font=mono weight=600\n"
                ));
                out.push_str("        }\n");
                out.push_str(&format!(
                    "        text \"{ft_esc}\" size=12 font=mono color=#94a3b8\n"
                ));
                out.push_str("      }\n");
            }
        }
        out.push_str("    }\n");
    }
    out.push_str("  }\n\n");

    for (idx, (from, to, label, is_many, dashed)) in relations.iter().enumerate() {
        let sf = slugify(from);
        let st = slugify(to);
        let col = palette[idx % palette.len()];
        let arrow = if *is_many { "crow" } else { "end" };
        out.push_str(&format!(
            "  connect #{sf} -> #{st} style=orthogonal arrow={arrow} color={col}"
        ));
        if !label.is_empty() {
            out.push_str(&format!(" label=\"{}\"", label.replace('"', "\\\"")));
        }
        if *dashed {
            out.push_str(" dashed=true");
        }
        out.push('\n');
    }

    out.push_str("}\n");
    Ok(out)
}

fn parse_erd_relation(line: &str) -> Option<(String, String, String, bool, bool)> {
    let ops = [
        ("||--o{", true, false),
        ("||--|{", true, false),
        ("|o--o{", true, false),
        ("|o--|{", true, false),
        ("}o--||", false, false),
        ("}|--||", false, false),
        ("}o--o{", true, false),
        ("}|--|{", true, false),
        ("||--||", false, false),
        ("||--o|", false, false),
        ("||..o{", true, true),
        ("||..|{", true, true),
        ("}o..||", false, true),
        ("}|..||", false, true),
        ("||..||", false, true),
    ];
    for (op, is_many, dashed) in ops {
        if let Some(idx) = line.find(op) {
            let lhs = line[..idx].trim().trim_matches('"').to_string();
            let rest = line[idx + op.len()..].trim();
            let (rhs, label) = if let Some((r, l)) = rest.split_once(':') {
                (
                    r.trim().trim_matches('"').to_string(),
                    l.trim().trim_matches('"').to_string(),
                )
            } else {
                (rest.trim_matches('"').to_string(), String::new())
            };
            if !lhs.is_empty() && !rhs.is_empty() {
                return Some((lhs, rhs, label, is_many, dashed));
            }
        }
    }
    None
}

fn state_to_kdr(src: &str, theme_name: &str) -> Result<String> {
    let mut labels: BTreeMap<String, String> = BTreeMap::new();
    let mut descs: HashMap<String, String> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    let mut edges: Vec<(String, String, Option<String>)> = Vec::new();
    let mut has_start = false;
    let mut has_end = false;

    let mut ensure_state = |id: &str, label: Option<String>| {
        if !labels.contains_key(id) {
            order.push(id.to_string());
            labels.insert(id.to_string(), label.unwrap_or_else(|| id.to_string()));
        } else if let Some(l) = label {
            labels.insert(id.to_string(), l);
        }
    };

    for raw in src.lines() {
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with("%%")
            || line.to_ascii_lowercase().starts_with("statediagram")
            || line.to_ascii_lowercase().starts_with("direction ")
        {
            continue;
        }
        // `state "Label" as Id`
        if let Some(rest) = line.strip_prefix("state ") {
            if let Some((lbl_part, id_part)) = rest.split_once(" as ") {
                let id = id_part.trim().to_string();
                let lbl = lbl_part.trim().trim_matches('"').to_string();
                if !id.is_empty() {
                    ensure_state(&id, Some(lbl));
                }
            }
            continue;
        }
        if let Some(idx) = line.find("-->") {
            let lhs_raw = line[..idx].trim();
            let rhs_all = line[idx + 3..].trim();
            let (rhs_raw, lbl) = if let Some((r, l)) = rhs_all.split_once(':') {
                (
                    r.trim(),
                    Some(l.trim().to_string()).filter(|s| !s.is_empty()),
                )
            } else {
                (rhs_all, None)
            };
            let from = if lhs_raw == "[*]" {
                has_start = true;
                "start".to_string()
            } else {
                lhs_raw.to_string()
            };
            let to = if rhs_raw == "[*]" {
                has_end = true;
                "end".to_string()
            } else {
                rhs_raw.to_string()
            };
            if !from.is_empty() && !to.is_empty() {
                if from == "start" {
                    ensure_state("start", Some("Start".into()));
                } else {
                    ensure_state(&from, None);
                }
                if to == "end" {
                    ensure_state("end", Some("Complete".into()));
                } else {
                    ensure_state(&to, None);
                }
                edges.push((from, to, lbl));
            }
            continue;
        }
        // `StateId : description`
        if let Some((st, d)) = line.split_once(':') {
            let id = st.trim();
            let desc = d.trim();
            if !id.is_empty() && !desc.is_empty() && !id.contains(' ') {
                ensure_state(id, None);
                descs.insert(id.to_string(), desc.to_string());
            }
        }
    }

    if order.is_empty() {
        return Err(KadroError::Other(
            "No states or transitions found in Mermaid stateDiagram".into(),
        ));
    }

    // BFS topological rank from `start` or 0-indegree nodes
    let mut indeg: HashMap<String, usize> = order.iter().map(|s| (s.clone(), 0)).collect();
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for (u, v, _) in &edges {
        if u != v {
            *indeg.entry(v.clone()).or_insert(0) += 1;
            adj.entry(u.clone()).or_default().push(v.clone());
        }
    }
    let mut rank: HashMap<String, usize> = HashMap::new();
    let mut q: VecDeque<String> = VecDeque::new();
    for id in &order {
        if id == "start" || indeg.get(id).copied().unwrap_or(0) == 0 {
            rank.insert(id.clone(), 0);
            q.push_back(id.clone());
        }
    }
    let mut seen: HashSet<String> = q.iter().cloned().collect();
    while let Some(u) = q.pop_front() {
        let ru = rank.get(&u).copied().unwrap_or(0);
        if let Some(nbrs) = adj.get(&u) {
            for v in nbrs {
                if seen.insert(v.clone()) {
                    rank.insert(v.clone(), (ru + 1).min(8));
                    q.push_back(v.clone());
                }
            }
        }
    }
    let max_rank = rank.values().copied().max().unwrap_or(0);
    if has_end {
        rank.insert("end".into(), max_rank);
    }
    let mut layers: Vec<Vec<String>> = vec![Vec::new(); max_rank + 1];
    for id in &order {
        let r = rank.get(id).copied().unwrap_or(0);
        layers[r].push(id.clone());
    }

    let max_per_layer = layers.iter().map(Vec::len).max().unwrap_or(1);
    let max_lbl = edges
        .iter()
        .filter_map(|(_, _, l)| l.as_ref().map(|s| s.chars().count()))
        .max()
        .unwrap_or(0);
    let outer_gap = if max_lbl > 0 {
        (max_lbl * 8 + 40).clamp(84, 138)
    } else {
        60
    };
    let w =
        (layers.len() * 185 + layers.len().saturating_sub(1) * outer_gap + 120).clamp(1080, 1680);
    let h = (max_per_layer * 145 + 260).clamp(580, 1080);

    let palette = [
        "#34d399", "#818cf8", "#38bdf8", "#fbbf24", "#f472b6", "#c084fc",
    ];
    let mut out = format!("theme \"{theme_name}\"\n\n");
    out.push_str(&format!(
        "artboard \"State Machine\" size={w}x{h} pad=44 gap=24 backdrop=dots {{\n"
    ));
    out.push_str("  row justify=between align=center {\n");
    out.push_str("    text \"Imported State Machine\" size=26 weight=700\n");
    out.push_str(&format!(
        "    badge \"{} states • {} transitions\" icon=\"git-branch\" color=#a5b4fc\n",
        order.len(),
        edges.len()
    ));
    out.push_str("  }\n\n");

    out.push_str(&format!(
        "  row gap={outer_gap} grow=1 align=center justify=center {{\n"
    ));
    for (li, layer) in layers.iter().enumerate() {
        if layer.is_empty() {
            continue;
        }
        let col = palette[li % palette.len()];
        out.push_str("    col gap=26 grow=1 justify=center {\n");
        for id in layer {
            let sid = slugify(id);
            let lbl = labels.get(id).cloned().unwrap_or_else(|| id.clone());
            let esc_lbl = lbl.replace('"', "\\\"");
            let is_terminal = (id == "start" && has_start) || (id == "end" && has_end);
            let border = if id == "start" {
                "#34d399"
            } else if id == "end" {
                "#f43f5e"
            } else {
                col
            };
            let radius = if is_terminal { 999 } else { 14 };
            out.push_str(&format!(
                "      card #{sid} pad=16 gap=6 radius={radius} border={border} shadow=md {{\n"
            ));
            out.push_str(&format!(
                "        text \"{esc_lbl}\" size=14.5 weight=700 align=center\n"
            ));
            if let Some(d) = descs.get(id) {
                out.push_str(&format!(
                    "        text \"{}\" size=12 color=#94a3b8 align=center\n",
                    d.replace('"', "\\\"")
                ));
            }
            out.push_str("      }\n");
        }
        out.push_str("    }\n");
    }
    out.push_str("  }\n\n");

    for (idx, (u, v, lbl)) in edges.iter().enumerate() {
        let su = slugify(u);
        let sv = slugify(v);
        let col = palette[idx % palette.len()];
        out.push_str(&format!(
            "  connect #{su} -> #{sv} style=orthogonal color={col}"
        ));
        if let Some(l) = lbl {
            out.push_str(&format!(" label=\"{}\"", l.replace('"', "\\\"")));
        }
        out.push('\n');
    }
    out.push_str("}\n");
    Ok(out)
}

fn sequence_to_kdr(src: &str, theme_name: &str) -> Result<String> {
    let mut actors: Vec<String> = Vec::new();
    let mut actor_labels: HashMap<String, String> = HashMap::new();
    let mut steps: Vec<(String, String, String, bool)> = Vec::new();

    for raw in src.lines() {
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with("%%")
            || line.to_ascii_lowercase().starts_with("sequencediagram")
        {
            continue;
        }
        if let Some(rest) = line
            .strip_prefix("participant ")
            .or_else(|| line.strip_prefix("actor "))
        {
            let (id, label) = if let Some((a, b)) = rest.split_once(" as ") {
                (a.trim().to_string(), b.trim().to_string())
            } else {
                (rest.trim().to_string(), rest.trim().to_string())
            };
            if !actors.contains(&id) {
                actors.push(id.clone());
            }
            actor_labels.insert(id, label);
            continue;
        }

        for (op, dashed) in [("-->>", true), ("->>", false), ("-->", true), ("->", false)] {
            if let Some(idx) = line.find(op) {
                let from = line[..idx].trim().to_string();
                let rhs = &line[idx + op.len()..];
                let (to, msg) = if let Some((t, m)) = rhs.split_once(':') {
                    (t.trim().to_string(), m.trim().to_string())
                } else {
                    (rhs.trim().to_string(), String::new())
                };
                if !from.is_empty() && !to.is_empty() {
                    if !actors.contains(&from) {
                        actors.push(from.clone());
                        actor_labels
                            .entry(from.clone())
                            .or_insert_with(|| from.clone());
                    }
                    if !actors.contains(&to) {
                        actors.push(to.clone());
                        actor_labels.entry(to.clone()).or_insert_with(|| to.clone());
                    }
                    steps.push((from, to, msg, dashed));
                }
                break;
            }
        }
    }

    if actors.is_empty() {
        return Err(KadroError::Other(
            "No participants or messages found in Mermaid sequenceDiagram".into(),
        ));
    }

    let palette = ["#6366f1", "#38bdf8", "#10b981", "#f59e0b", "#ec4899"];
    let w = (actors.len() * 340 + 120).clamp(1000, 1600);
    let h = ((steps.len() + 1) * 110 + 190).clamp(580, 1200);
    let mut out = format!("theme \"{theme_name}\"\n\n");
    out.push_str(&format!(
        "artboard \"Sequence Flow\" size={w}x{h} pad=42 gap=24 backdrop=dots {{\n"
    ));
    out.push_str("  row justify=between align=center {\n");
    out.push_str("    text \"Imported Sequence Diagram\" size=26 weight=700\n");
    out.push_str(&format!(
        "    badge \"{} actors • {} calls\" icon=\"workflow\"\n",
        actors.len(),
        steps.len()
    ));
    out.push_str("  }\n\n");

    // Header lane row
    out.push_str("  row gap=56 {\n");
    for (ai, a) in actors.iter().enumerate() {
        let lbl = actor_labels.get(a).cloned().unwrap_or_else(|| a.clone());
        let col = palette[ai % palette.len()];
        let sid = slugify(a);
        out.push_str(&format!(
            "    card #hdr_{sid} pad=14 grow=1 border={col} accent_bar={col} {{\n      text \"{}\" size=15 weight=700\n    }}\n",
            lbl.replace('"', "\\\"")
        ));
    }
    out.push_str("  }\n\n");

    // Step rows
    out.push_str("  col gap=18 grow=1 {\n");
    for (si, (from, to, msg, _)) in steps.iter().enumerate() {
        out.push_str("    row gap=56 {\n");
        for a in &actors {
            let sid = slugify(a);
            if a == from {
                out.push_str(&format!(
                    "      card #s{si}_{sid} pad=12 grow=1 border=#6366f1 {{\n        text \"Step {}: send\" size=12 font=mono color=#a5b4fc\n      }}\n",
                    si + 1
                ));
            } else if a == to {
                out.push_str(&format!(
                    "      card #s{si}_{sid} pad=12 grow=1 border=#10b981 {{\n        text \"{}\" size=12.5 weight=600\n      }}\n",
                    if msg.is_empty() { "receive".into() } else { msg.replace('"', "\\\"") }
                ));
            } else {
                out.push_str("      spacer grow=1\n");
            }
        }
        out.push_str("    }\n");
    }
    out.push_str("  }\n\n");

    for (si, (from, to, msg, dashed)) in steps.iter().enumerate() {
        let sf = slugify(from);
        let st = slugify(to);
        let col = palette[si % palette.len()];
        out.push_str(&format!(
            "  connect #s{si}_{sf} -> #s{si}_{st} style=orthogonal color={col}"
        ));
        if !msg.is_empty() && msg.len() <= 18 {
            out.push_str(&format!(" label=\"{}\"", msg.replace('"', "\\\"")));
        }
        if *dashed {
            out.push_str(" dashed=true");
        }
        out.push('\n');
    }

    out.push_str("}\n");
    Ok(out)
}

fn flowchart_to_kdr(src: &str, theme_name: &str) -> Result<String> {
    let mut horizontal = true;
    let mut nodes: BTreeMap<String, String> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    let mut edges: Vec<(String, String, Option<String>, bool)> = Vec::new();

    for raw_line in src.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("%%") {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("flowchart") || lower.starts_with("graph") {
            horizontal = !(lower.contains(" td") || lower.contains(" tb"));
            continue;
        }
        if lower.starts_with("subgraph")
            || lower == "end"
            || lower.starts_with("style ")
            || lower.starts_with("classdef")
        {
            continue;
        }

        if let Some((lhs, rhs, label, dashed)) = split_mermaid_edge(line) {
            let (id_a, label_a) = parse_mermaid_node(lhs);
            let (id_b, label_b) = parse_mermaid_node(rhs);
            if !id_a.is_empty() && !id_b.is_empty() {
                if !nodes.contains_key(&id_a) {
                    order.push(id_a.clone());
                }
                nodes
                    .entry(id_a.clone())
                    .and_modify(|l| {
                        if let Some(ref nl) = label_a {
                            *l = nl.clone();
                        }
                    })
                    .or_insert_with(|| label_a.unwrap_or_else(|| id_a.clone()));

                if !nodes.contains_key(&id_b) {
                    order.push(id_b.clone());
                }
                nodes
                    .entry(id_b.clone())
                    .and_modify(|l| {
                        if let Some(ref nl) = label_b {
                            *l = nl.clone();
                        }
                    })
                    .or_insert_with(|| label_b.unwrap_or_else(|| id_b.clone()));

                edges.push((id_a, id_b, label, dashed));
            }
        } else {
            let (id, label) = parse_mermaid_node(line);
            if !id.is_empty() {
                if !nodes.contains_key(&id) {
                    order.push(id.clone());
                }
                nodes.insert(id.clone(), label.unwrap_or(id));
            }
        }
    }

    if nodes.is_empty() {
        return Err(KadroError::Other(
            "No Mermaid nodes or edges found (supported: `flowchart LR/TD`, `graph LR/TD`, `sequenceDiagram`)".into(),
        ));
    }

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
                let next_r = ru + 1;
                let entry = rank.entry(v.clone()).or_insert(0);
                if next_r > *entry && next_r < 12 {
                    *entry = next_r;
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
        let r = rank.get(id).copied().unwrap_or(0);
        layers[r].push(id.clone());
    }

    let max_lbl_chars = edges
        .iter()
        .filter_map(|(_, _, l, _)| l.as_ref().map(|s| s.chars().count()))
        .max()
        .unwrap_or(0);
    let max_per_layer = layers.iter().map(Vec::len).max().unwrap_or(1);

    let palette = [
        "#818cf8", "#34d399", "#38bdf8", "#fbbf24", "#f472b6", "#c084fc",
    ];
    let mut out = String::new();
    out.push_str(&format!("theme \"{}\"\n\n", theme_name));

    let (w, h, outer_gap) = if horizontal {
        let gap = if max_lbl_chars > 0 {
            (max_lbl_chars * 8 + 40).clamp(84, 150)
        } else {
            52
        };
        let card_w = 195;
        let width =
            (layers.len() * card_w + layers.len().saturating_sub(1) * gap + 120).clamp(1080, 2100);
        let height = (max_per_layer * 130 + 260).clamp(560, 1100);
        (width, height, gap)
    } else {
        let gap = if max_lbl_chars > 0 { 68 } else { 44 };
        let width = (max_per_layer * 280 + 160).clamp(960, 1600);
        let height = (layers.len() * (100 + gap) + 200).clamp(640, 1600);
        (width, height, gap)
    };

    out.push_str(&format!(
        "artboard \"Mermaid Diagram\" size={}x{} pad=44 gap=24 backdrop=dots {{\n",
        w, h
    ));
    out.push_str("  row justify=between align=center {\n");
    out.push_str("    text \"Imported Architecture Flow\" size=26 weight=700\n");
    out.push_str(&format!(
        "    badge \"{} nodes • {} edges\" icon=\"workflow\" color=#a5b4fc\n",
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
            let label = nodes.get(id).cloned().unwrap_or_else(|| id.clone());
            let clean_id = slugify(id);
            let escaped = label.replace('"', "\\\"");
            out.push_str(&format!(
                "      card #{clean_id} pad=16 gap=6 border={col_hex} accent_bar={col_hex} shadow=md {{\n"
            ));
            out.push_str(&format!("        text \"{escaped}\" size=14 weight=600\n"));
            out.push_str("      }\n");
        }
        out.push_str("    }\n");
    }
    out.push_str("  }\n\n");

    for (u, v, label, dashed) in edges {
        let su = slugify(&u);
        let sv = slugify(&v);
        out.push_str(&format!(
            "  connect #{su} -> #{sv} style=orthogonal color=#818cf8"
        ));
        if let Some(l) = label {
            let esc = l.replace('"', "\\\"");
            out.push_str(&format!(" label=\"{esc}\""));
        }
        if dashed {
            out.push_str(" dashed=true");
        }
        out.push('\n');
    }
    out.push_str("}\n");

    Ok(out)
}

fn split_mermaid_edge(line: &str) -> Option<(&str, &str, Option<String>, bool)> {
    for (arrow, dashed) in [("-.->", true), ("==>", false), ("-->", false)] {
        if let Some(idx) = line.find(arrow) {
            let lhs = line[..idx].trim();
            let rest = line[idx + arrow.len()..].trim();
            if let Some(stripped) = rest.strip_prefix('|')
                && let Some(end_pipe) = stripped.find('|')
            {
                let label = stripped[..end_pipe].trim().to_string();
                let rhs = stripped[end_pipe + 1..].trim();
                return Some((lhs, rhs, Some(label), dashed));
            }
            return Some((lhs, rest, None, dashed));
        }
    }
    if let Some(idx1) = line.find(" -- ") {
        let after = &line[idx1 + 4..];
        if let Some(idx2) = after.find(" --> ") {
            let lhs = line[..idx1].trim();
            let label = after[..idx2].trim().to_string();
            let rhs = after[idx2 + 5..].trim();
            return Some((lhs, rhs, Some(label), false));
        }
    }
    None
}

fn parse_mermaid_node(raw: &str) -> (String, Option<String>) {
    let s = raw.trim().trim_end_matches(';');
    for (open, close) in [
        ("([", "])"),
        ("[(", ")]"),
        ("[[", "]]"),
        ("((", "))"),
        ("{{", "}}"),
        ("[", "]"),
        ("(", ")"),
        ("{", "}"),
    ] {
        if let Some(start) = s.find(open)
            && let Some(end) = s.rfind(close)
            && end > start
        {
            let id = s[..start].trim().to_string();
            let label = s[start + open.len()..end]
                .trim()
                .trim_matches('"')
                .to_string();
            return (id, Some(label));
        }
    }
    let id = s
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    (id, None)
}
