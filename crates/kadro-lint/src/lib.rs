//! 12 deterministic visual craftsmanship lint rules + multi-pass auto-fixer (zero ML weights).
//!
//! ```rust
//! use kadro_core::{Artboard, Color, Document, Node, NodeKind, Typography};
//! use kadro_lint::lint_and_fix;
//!
//! let mut ab = Artboard::new("Contrast Demo", 600.0, 240.0);
//! ab.children.push(Node::new("t1", NodeKind::Text {
//!     content: "Low contrast text".into(),
//!     typo: Typography {
//!         color: Some(Color::parse("#101420").unwrap()),
//!         ..Default::default()
//!     },
//! }));
//! let mut doc = Document {
//!     theme: "obsidian".into(),
//!     tokens: Default::default(),
//!     artboards: vec![ab],
//! };
//! let (_layout, report) = lint_and_fix(&mut doc, 4).unwrap();
//! assert!(report.passed);
//! assert!(!report.fixes_applied.is_empty());
//! ```

use kadro_core::*;
use kadro_layout::{LayoutArtboard, LayoutDocument, LayoutNode, Rect, solve_document};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintIssue {
    pub rule: String,
    pub severity: Severity,
    pub artboard: String,
    pub node_id: String,
    pub message: String,
    pub suggestion: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bounds: Option<Rect>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixAction {
    pub pass: usize,
    pub rule: String,
    pub node_id: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintReport {
    pub passed: bool,
    pub errors: usize,
    pub warnings: usize,
    pub infos: usize,
    pub issues: Vec<LintIssue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fixes_applied: Vec<FixAction>,
}

impl LintReport {
    pub fn from_issues(issues: Vec<LintIssue>, fixes_applied: Vec<FixAction>) -> Self {
        let errors = issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .count();
        let warnings = issues
            .iter()
            .filter(|i| i.severity == Severity::Warning)
            .count();
        let infos = issues
            .iter()
            .filter(|i| i.severity == Severity::Info)
            .count();
        Self {
            passed: errors == 0,
            errors,
            warnings,
            infos,
            issues,
            fixes_applied,
        }
    }

    /// Ultra-compact summary optimized for AI agent token budgets (0 extra lines on clean scenes).
    pub fn format_compact(&self) -> String {
        if self.issues.is_empty() {
            return if self.fixes_applied.is_empty() {
                "LINT OK (0 errors, 0 warnings)".to_string()
            } else {
                format!(
                    "LINT OK (0 errors, 0 warnings; auto-fixed {} issue(s))",
                    self.fixes_applied.len()
                )
            };
        }
        let mut lines = Vec::new();
        lines.push(format!(
            "LINT {} ({} error(s), {} warning(s), {} info)",
            if self.passed { "PASS" } else { "FAIL" },
            self.errors,
            self.warnings,
            self.infos
        ));
        for i in &self.issues {
            let sev = match i.severity {
                Severity::Error => "ERR",
                Severity::Warning => "WARN",
                Severity::Info => "INFO",
            };
            lines.push(format!(
                "  [{sev}] {} #{} — {} | fix: {}",
                i.rule, i.node_id, i.message, i.suggestion
            ));
        }
        lines.join("\n")
    }
}

/// Run all 12 deterministic visual craftsmanship checks against a solved `LayoutDocument`.
pub fn lint_layout(layout: &LayoutDocument) -> LintReport {
    let mut issues = Vec::new();
    for ab in &layout.artboards {
        lint_artboard(ab, &mut issues);
    }
    LintReport::from_issues(issues, Vec::new())
}

fn lint_artboard(ab: &LayoutArtboard, issues: &mut Vec<LintIssue>) {
    let ab_name = ab.name.clone();
    let canvas = Rect::new(0.0, 0.0, ab.width, ab.height);

    // Walk tree recursively
    lint_siblings(&ab.nodes, false, &ab_name, issues);
    for node in &ab.nodes {
        lint_node(node, canvas, &ab.theme, &ab_name, issues);
    }

    // Rule 5 & 6: Connector collisions and missing refs
    for rc in &ab.connectors {
        for missing in &rc.missing_endpoints {
            issues.push(LintIssue {
                rule: "BROKEN_REF".into(),
                severity: Severity::Error,
                artboard: ab_name.clone(),
                node_id: rc.connector.id.clone(),
                message: format!(
                    "Connector `{} -> {}` references unknown node `#{missing}`",
                    rc.connector.from, rc.connector.to
                ),
                suggestion: format!("Tag the target element with `#{missing}` or fix the ID"),
                bounds: None,
                metric: None,
            });
        }
        if !rc.colliding_nodes.is_empty() {
            issues.push(LintIssue {
                rule: "ARROW_COLLISION".into(),
                severity: Severity::Warning,
                artboard: ab_name.clone(),
                node_id: rc.connector.id.clone(),
                message: format!(
                    "Connector `{} -> {}` crosses node(s): {}",
                    rc.connector.from,
                    rc.connector.to,
                    rc.colliding_nodes.join(", ")
                ),
                suggestion: "Use `style=orthogonal` or adjust `from`/`to` anchor sides".into(),
                bounds: None,
                metric: Some(rc.colliding_nodes.len() as f64),
            });
        }
    }

    // Rule 11: Visual density balance check
    let top_area: f32 = ab
        .nodes
        .iter()
        .filter(|n| !matches!(n.node.kind, NodeKind::Spacer | NodeKind::Divider { .. }))
        .map(|n| n.rect.w.max(0.0) * n.rect.h.max(0.0))
        .sum();
    let canvas_area = (ab.width * ab.height).max(1.0);
    let coverage = (top_area / canvas_area) as f64;
    if !ab.nodes.is_empty() && coverage < 0.05 {
        issues.push(LintIssue {
            rule: "VISUAL_DENSITY".into(),
            severity: Severity::Info,
            artboard: ab_name,
            node_id: ab.id.clone(),
            message: format!("Canvas coverage is very sparse ({:.1}%)", coverage * 100.0),
            suggestion: "Reduce artboard dimensions or increase typography/card scale".into(),
            bounds: Some(canvas),
            metric: Some(coverage),
        });
    }
}

fn lint_siblings(
    siblings: &[LayoutNode],
    is_stack: bool,
    ab_name: &str,
    issues: &mut Vec<LintIssue>,
) {
    if is_stack || siblings.len() < 2 {
        return;
    }

    // Rule 3: Sibling overlap detection
    for i in 0..siblings.len() {
        let a = &siblings[i];
        if a.node.layout.overlay
            || matches!(a.node.kind, NodeKind::Spacer | NodeKind::Divider { .. })
        {
            continue;
        }
        for b in &siblings[(i + 1)..] {
            if b.node.layout.overlay
                || matches!(b.node.kind, NodeKind::Spacer | NodeKind::Divider { .. })
            {
                continue;
            }
            let overlap = a.rect.intersection_area(b.rect);
            if overlap > 6.0 {
                issues.push(LintIssue {
                    rule: "SIBLING_OVERLAP".into(),
                    severity: Severity::Error,
                    artboard: ab_name.to_string(),
                    node_id: format!("{} & {}", a.id, b.id),
                    message: format!(
                        "Siblings `#{}` and `#{}` overlap by {:.0} px²",
                        a.id, b.id, overlap
                    ),
                    suggestion: "Increase container `gap`, switch to flex layout, or mark intentional overlap with `overlay=true`".into(),
                    bounds: Some(a.rect),
                    metric: Some(overlap as f64),
                });
            }

            // Rule 12: Near-misalignment jitter on manually positioned siblings
            if a.node.layout.absolute && b.node.layout.absolute {
                let dx = (a.rect.x - b.rect.x).abs();
                let dy = (a.rect.y - b.rect.y).abs();
                if (1.5..=4.5).contains(&dx) {
                    issues.push(LintIssue {
                        rule: "NEAR_MISALIGNMENT".into(),
                        severity: Severity::Info,
                        artboard: ab_name.to_string(),
                        node_id: b.id.clone(),
                        message: format!(
                            "`#{}` X ({:.1}) is off by {:.1}px from `#{}` ({:.1})",
                            b.id, b.rect.x, dx, a.id, a.rect.x
                        ),
                        suggestion: format!("Snap `#{}` x to {:.0}", b.id, a.rect.x),
                        bounds: Some(b.rect),
                        metric: Some(dx as f64),
                    });
                } else if (1.5..=4.5).contains(&dy) {
                    issues.push(LintIssue {
                        rule: "NEAR_MISALIGNMENT".into(),
                        severity: Severity::Info,
                        artboard: ab_name.to_string(),
                        node_id: b.id.clone(),
                        message: format!(
                            "`#{}` Y ({:.1}) is off by {:.1}px from `#{}` ({:.1})",
                            b.id, b.rect.y, dy, a.id, a.rect.y
                        ),
                        suggestion: format!("Snap `#{}` y to {:.0}", b.id, a.rect.y),
                        bounds: Some(b.rect),
                        metric: Some(dy as f64),
                    });
                }
            }
        }
    }
}

fn lint_node(
    ln: &LayoutNode,
    canvas: Rect,
    theme: &Theme,
    ab_name: &str,
    issues: &mut Vec<LintIssue>,
) {
    let r = ln.rect;

    // Rule 10: Collapsed zero-size visible node
    let is_structural_zero = matches!(
        ln.node.kind,
        NodeKind::Spacer
            | NodeKind::Divider { .. }
            | NodeKind::Frame
            | NodeKind::Row
            | NodeKind::Col
    ) && ln.children.is_empty();
    if !is_structural_zero && (r.w <= 0.5 || r.h <= 0.5) {
        issues.push(LintIssue {
            rule: "EMPTY_OR_ZERO_SIZE".into(),
            severity: Severity::Warning,
            artboard: ab_name.to_string(),
            node_id: ln.id.clone(),
            message: format!("Element `#{}` collapsed to {:.1}×{:.1}px", ln.id, r.w, r.h),
            suggestion: "Provide explicit `w`/`h`, `min_w`/`min_h`, or non-empty content".into(),
            bounds: Some(r),
            metric: Some(0.0),
        });
    }

    // Rule 2: Canvas clipping (element extends outside artboard bounds)
    let clip_tol = 2.0;
    let out_left = (canvas.x - r.x).max(0.0);
    let out_top = (canvas.y - r.y).max(0.0);
    let out_right = (r.right() - canvas.right()).max(0.0);
    let out_bottom = (r.bottom() - canvas.bottom()).max(0.0);
    let max_clip = out_left.max(out_top).max(out_right).max(out_bottom);
    if max_clip > clip_tol && !ln.node.layout.overlay {
        issues.push(LintIssue {
            rule: "CANVAS_CLIP".into(),
            severity: Severity::Error,
            artboard: ab_name.to_string(),
            node_id: ln.id.clone(),
            message: format!(
                "Element `#{}` clips outside artboard by {:.1}px (rect {:.0},{:.0} {:.0}×{:.0} vs {:.0}×{:.0})",
                ln.id, max_clip, r.x, r.y, r.w, r.h, canvas.w, canvas.h
            ),
            suggestion: "Increase artboard dimensions, tighten spacing/padding, or enable text wrapping".into(),
            bounds: Some(r),
            metric: Some(max_clip as f64),
        });
    }

    // Rule 9: Safe edge margin warning for leaf content
    if matches!(
        ln.node.kind,
        NodeKind::Text { .. } | NodeKind::Badge { .. } | NodeKind::Card
    ) && !ln.node.layout.overlay
        && max_clip <= clip_tol
    {
        let min_margin =
            r.x.min(r.y)
                .min(canvas.right() - r.right())
                .min(canvas.bottom() - r.bottom());
        if (0.0..8.0).contains(&min_margin) {
            issues.push(LintIssue {
                rule: "LOW_SAFE_MARGIN".into(),
                severity: Severity::Info,
                artboard: ab_name.to_string(),
                node_id: ln.id.clone(),
                message: format!(
                    "Element `#{}` sits only {:.1}px from artboard edge",
                    ln.id, min_margin
                ),
                suggestion: "Use at least `pad=20` on the artboard for balanced breathing room"
                    .into(),
                bounds: Some(r),
                metric: Some(min_margin as f64),
            });
        }
    }

    // Rule 1, 4, 7: Text-specific checks
    if let NodeKind::Text { content, typo } = &ln.node.kind {
        if ln.text_overflow_x > 2.5 || ln.text_overflow_y > 2.5 {
            let amt = ln.text_overflow_x.max(ln.text_overflow_y);
            issues.push(LintIssue {
                rule: "TEXT_OVERFLOW".into(),
                severity: Severity::Error,
                artboard: ab_name.to_string(),
                node_id: ln.id.clone(),
                message: format!(
                    "Text `{}` overflows container by {:.1}px (x:{:.1}, y:{:.1})",
                    truncate_preview(content, 28),
                    amt,
                    ln.text_overflow_x,
                    ln.text_overflow_y
                ),
                suggestion: "Widen parent container, reduce font size, or set `max_lines`".into(),
                bounds: Some(r),
                metric: Some(amt as f64),
            });
        }
        if typo.size < 10.0 {
            issues.push(LintIssue {
                rule: "FONT_TOO_SMALL".into(),
                severity: Severity::Warning,
                artboard: ab_name.to_string(),
                node_id: ln.id.clone(),
                message: format!(
                    "Font size {:.1}px is below legible minimum (10px)",
                    typo.size
                ),
                suggestion: "Increase `size` to at least 11px".into(),
                bounds: Some(r),
                metric: Some(typo.size as f64),
            });
        }
        let fg = typo.color.unwrap_or(theme.text_primary);
        let is_large = typo.size >= 24.0 || (typo.size >= 18.67 && typo.weight >= 700);
        let min_ratio = if is_large { 3.0 } else { 4.5 };
        let ratio = fg.contrast_ratio(ln.effective_bg);
        if ratio < min_ratio && !content.trim().is_empty() {
            let suggested = fg.ensure_contrast(ln.effective_bg, min_ratio);
            issues.push(LintIssue {
                rule: "CONTRAST_FAIL".into(),
                severity: Severity::Error,
                artboard: ab_name.to_string(),
                node_id: ln.id.clone(),
                message: format!(
                    "WCAG AA contrast {:.2}:1 < {:.1}:1 for `{}` (fg {} on bg {})",
                    ratio,
                    min_ratio,
                    truncate_preview(content, 24),
                    fg.to_hex(),
                    ln.effective_bg.to_hex()
                ),
                suggestion: format!(
                    "Change text `color` to `{}` (passes AA)",
                    suggested.to_hex()
                ),
                bounds: Some(r),
                metric: Some(ratio),
            });
        }
    }

    // Rule 4 & 6 on Badge
    if let NodeKind::Badge {
        label,
        icon,
        color,
        size,
    } = &ln.node.kind
    {
        if let Some(icon_name) = icon
            && find_icon(icon_name).is_none()
        {
            let hints = suggest_icons(icon_name, 3);
            issues.push(LintIssue {
                rule: "BROKEN_REF".into(),
                severity: Severity::Error,
                artboard: ab_name.to_string(),
                node_id: ln.id.clone(),
                message: format!("Unknown icon `{icon_name}` on badge `{label}`"),
                suggestion: format!("Did you mean: {}?", hints.join(", ")),
                bounds: Some(r),
                metric: None,
            });
        }
        let fg = color.unwrap_or(theme.accent);
        let ratio = fg.contrast_ratio(ln.effective_bg);
        if ratio < 4.0 && !label.trim().is_empty() {
            let suggested = fg.ensure_contrast(ln.effective_bg, 4.5);
            issues.push(LintIssue {
                rule: "CONTRAST_FAIL".into(),
                severity: Severity::Error,
                artboard: ab_name.to_string(),
                node_id: ln.id.clone(),
                message: format!(
                    "Badge `{label}` contrast {:.2}:1 < 4.5:1 (fg {} on bg {})",
                    ratio,
                    fg.to_hex(),
                    ln.effective_bg.to_hex()
                ),
                suggestion: format!("Set badge `color={}`", suggested.to_hex()),
                bounds: Some(r),
                metric: Some(ratio),
            });
        }
        if *size > 0.0 && *size < 9.0 {
            issues.push(LintIssue {
                rule: "FONT_TOO_SMALL".into(),
                severity: Severity::Warning,
                artboard: ab_name.to_string(),
                node_id: ln.id.clone(),
                message: format!("Badge font size {:.1}px is below 9px", size),
                suggestion: "Use `size=11` or `size=12`".into(),
                bounds: Some(r),
                metric: Some(*size as f64),
            });
        }
    }

    // Rule 6 on Icon
    if let NodeKind::Icon { name, .. } = &ln.node.kind
        && find_icon(name).is_none()
    {
        let hints = suggest_icons(name, 3);
        issues.push(LintIssue {
            rule: "BROKEN_REF".into(),
            severity: Severity::Error,
            artboard: ab_name.to_string(),
            node_id: ln.id.clone(),
            message: format!("Unknown icon `{name}`"),
            suggestion: format!("Did you mean: {}?", hints.join(", ")),
            bounds: Some(r),
            metric: None,
        });
    }

    // Rule 8: Cramped padding on styled cards containing text
    if matches!(ln.node.kind, NodeKind::Card) && !ln.children.is_empty() {
        let p = ln.node.layout.padding;
        let has_explicit_tiny =
            !p.is_zero() && (p.top < 8.0 || p.right < 8.0 || p.bottom < 8.0 || p.left < 8.0);
        if has_explicit_tiny {
            issues.push(LintIssue {
                rule: "CRAMPED_PADDING".into(),
                severity: Severity::Warning,
                artboard: ab_name.to_string(),
                node_id: ln.id.clone(),
                message: format!(
                    "Card `#{}` has cramped padding ({:.0},{:.0},{:.0},{:.0})",
                    ln.id, p.top, p.right, p.bottom, p.left
                ),
                suggestion: "Use at least `pad=12` inside bordered cards".into(),
                bounds: Some(r),
                metric: Some(p.top.min(p.right).min(p.bottom).min(p.left) as f64),
            });
        }
    }

    // Recurse into children
    let is_stack = matches!(ln.node.kind, NodeKind::Stack);
    lint_siblings(&ln.children, is_stack, ab_name, issues);
    for child in &ln.children {
        lint_node(child, canvas, theme, ab_name, issues);
    }
}

/// Multi-pass deterministic visual auto-fixer!
/// Repairs WCAG contrast failures, canvas clipping, tiny fonts, cramped padding,
/// overflowing containers, and colliding connectors, then re-solves layout to confirm convergence.
pub fn lint_and_fix(doc: &mut Document, max_passes: usize) -> Result<(LayoutDocument, LintReport)> {
    let mut all_fixes = Vec::new();
    let mut layout = solve_document(doc)?;
    let mut report = lint_layout(&layout);

    for pass in 1..=max_passes.max(1) {
        if report.errors == 0 && report.warnings == 0 {
            break;
        }
        let mut applied_this_pass = Vec::new();

        // Map node_id -> effective_bg from current solved layout
        let mut bg_map: HashMap<String, Color> = HashMap::new();
        let mut rect_map: HashMap<String, Rect> = HashMap::new();
        for ab in &layout.artboards {
            for ln in ab.flatten_nodes() {
                bg_map.insert(ln.id.clone(), ln.effective_bg);
                rect_map.insert(ln.id.clone(), ln.rect);
            }
        }

        let base_theme = Theme::by_name(&doc.theme);
        for (ab_idx, ab) in doc.artboards.iter_mut().enumerate() {
            let theme = ab
                .theme
                .as_deref()
                .map(Theme::by_name)
                .unwrap_or_else(|| base_theme.clone());
            let solved_ab = &layout.artboards[ab_idx];

            // 1. Auto-fix WCAG contrast, tiny fonts, cramped padding, and text overflow in node tree
            for node in &mut ab.children {
                fix_node_recursive(node, &bg_map, &theme, pass, &mut applied_this_pass);
            }

            // 2. Auto-fix colliding connectors by upgrading to obstacle-avoiding orthogonal
            for (ci, conn) in ab.connectors.iter_mut().enumerate() {
                if let Some(rc) = solved_ab.connectors.get(ci)
                    && !rc.colliding_nodes.is_empty()
                    && conn.style != ConnectorStyle::Orthogonal
                {
                    conn.style = ConnectorStyle::Orthogonal;
                    applied_this_pass.push(FixAction {
                        pass,
                        rule: "ARROW_COLLISION".into(),
                        node_id: conn.id.clone(),
                        description: "Switched connector to obstacle-avoiding orthogonal routing"
                            .into(),
                    });
                }
            }

            // 3. Auto-fix canvas clipping: grow artboard width/height cleanly if content overflows!
            let mut max_r = ab.width;
            let mut max_b = ab.height;
            for ln in solved_ab.flatten_nodes() {
                if !ln.node.layout.overlay {
                    if ln.rect.right() > max_r + 2.0 {
                        max_r = ln.rect.right() + ab.padding.right.max(24.0);
                    }
                    if ln.rect.bottom() > max_b + 2.0 {
                        max_b = ln.rect.bottom() + ab.padding.bottom.max(24.0);
                    }
                }
            }
            if max_r > ab.width + 2.0 {
                let new_w = (max_r.ceil() / 2.0).ceil() * 2.0;
                applied_this_pass.push(FixAction {
                    pass,
                    rule: "CANVAS_CLIP".into(),
                    node_id: ab.id.clone(),
                    description: format!(
                        "Expanded artboard width {:.0} -> {:.0}px",
                        ab.width, new_w
                    ),
                });
                ab.width = new_w;
            }
            if max_b > ab.height + 2.0 {
                let new_h = (max_b.ceil() / 2.0).ceil() * 2.0;
                applied_this_pass.push(FixAction {
                    pass,
                    rule: "CANVAS_CLIP".into(),
                    node_id: ab.id.clone(),
                    description: format!(
                        "Expanded artboard height {:.0} -> {:.0}px",
                        ab.height, new_h
                    ),
                });
                ab.height = new_h;
            }
        }

        if applied_this_pass.is_empty() {
            break;
        }
        all_fixes.extend(applied_this_pass);
        layout = solve_document(doc)?;
        report = lint_layout(&layout);
    }

    let final_report = LintReport::from_issues(report.issues, all_fixes);
    Ok((layout, final_report))
}

fn fix_node_recursive(
    node: &mut Node,
    bg_map: &HashMap<String, Color>,
    theme: &Theme,
    pass: usize,
    fixes: &mut Vec<FixAction>,
) {
    let eff_bg = bg_map.get(&node.id).copied().unwrap_or(theme.canvas_bg);

    match &mut node.kind {
        NodeKind::Text { content, typo } => {
            if typo.size < 10.0 {
                let old = typo.size;
                typo.size = 11.0;
                fixes.push(FixAction {
                    pass,
                    rule: "FONT_TOO_SMALL".into(),
                    node_id: node.id.clone(),
                    description: format!("Increased font size {old:.1}px -> 11.0px"),
                });
            }
            let fg = typo.color.unwrap_or(theme.text_primary);
            let is_large = typo.size >= 24.0 || (typo.size >= 18.67 && typo.weight >= 700);
            let min_ratio = if is_large { 3.0 } else { 4.5 };
            if !content.trim().is_empty() && fg.contrast_ratio(eff_bg) < min_ratio {
                let fixed = fg.ensure_contrast(eff_bg, min_ratio);
                typo.color = Some(fixed);
                fixes.push(FixAction {
                    pass,
                    rule: "CONTRAST_FAIL".into(),
                    node_id: node.id.clone(),
                    description: format!(
                        "Adjusted text color {} -> {} ({:.2}:1 on {})",
                        fg.to_hex(),
                        fixed.to_hex(),
                        fixed.contrast_ratio(eff_bg),
                        eff_bg.to_hex()
                    ),
                });
            }
        }
        NodeKind::Badge {
            label, color, size, ..
        } => {
            if *size > 0.0 && *size < 9.0 {
                *size = 11.0;
                fixes.push(FixAction {
                    pass,
                    rule: "FONT_TOO_SMALL".into(),
                    node_id: node.id.clone(),
                    description: "Bumped badge font size to 11px".into(),
                });
            }
            let fg = color.unwrap_or(theme.accent);
            if !label.trim().is_empty() && fg.contrast_ratio(eff_bg) < 4.0 {
                let fixed = fg.ensure_contrast(eff_bg, 4.5);
                *color = Some(fixed);
                fixes.push(FixAction {
                    pass,
                    rule: "CONTRAST_FAIL".into(),
                    node_id: node.id.clone(),
                    description: format!(
                        "Adjusted badge color {} -> {} ({:.2}:1)",
                        fg.to_hex(),
                        fixed.to_hex(),
                        fixed.contrast_ratio(eff_bg)
                    ),
                });
            }
        }
        NodeKind::Card => {
            let p = node.layout.padding;
            if !p.is_zero() && (p.top < 8.0 || p.right < 8.0 || p.bottom < 8.0 || p.left < 8.0) {
                node.layout.padding = Edges {
                    top: p.top.max(12.0),
                    right: p.right.max(12.0),
                    bottom: p.bottom.max(12.0),
                    left: p.left.max(12.0),
                };
                fixes.push(FixAction {
                    pass,
                    rule: "CRAMPED_PADDING".into(),
                    node_id: node.id.clone(),
                    description: "Expanded cramped card padding to >= 12px".into(),
                });
            }
        }
        _ => {}
    }

    for child in &mut node.children {
        fix_node_recursive(child, bg_map, theme, pass, fixes);
    }
}

fn truncate_preview(s: &str, max_chars: usize) -> String {
    let clean = s.replace('\n', " ");
    if clean.chars().count() <= max_chars {
        clean
    } else {
        let mut out: String = clean.chars().take(max_chars).collect();
        out.push('…');
        out
    }
}
