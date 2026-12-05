use crate::fonts::{measure_line_width, wrap_text};
use crate::router::{Rect, RoutedConnector, route_connectors};
use kadro_core::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use taffy::LayoutOutput;
use taffy::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutDocument {
    pub theme: Theme,
    pub artboards: Vec<LayoutArtboard>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutArtboard {
    pub id: String,
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub theme: Theme,
    pub background: Paint,
    pub backdrop: BackdropStyle,
    pub sketch: bool,
    pub nodes: Vec<LayoutNode>,
    pub connectors: Vec<RoutedConnector>,
}

impl LayoutArtboard {
    /// Collect flat index of all nodes by ID for fast inspection, linting, and diffing.
    pub fn flatten_nodes(&self) -> Vec<&LayoutNode> {
        let mut out = Vec::new();
        fn walk<'a>(nodes: &'a [LayoutNode], out: &mut Vec<&'a LayoutNode>) {
            for n in nodes {
                out.push(n);
                walk(&n.children, out);
            }
        }
        walk(&self.nodes, &mut out);
        out
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutNode {
    pub id: String,
    pub node: Node,
    /// Absolute artboard-space bounding box.
    pub rect: Rect,
    /// Effective solid background color behind this node (for WCAG contrast checks).
    pub effective_bg: Color,
    /// Pre-wrapped text lines (populated for `NodeKind::Text`).
    pub wrapped_lines: Vec<String>,
    /// Horizontal text overflow in pixels (> 0 means text exceeds box width).
    pub text_overflow_x: f32,
    /// Vertical text overflow in pixels (> 0 means text exceeds box height).
    pub text_overflow_y: f32,
    pub text_truncated: bool,
    pub children: Vec<LayoutNode>,
}

struct MeasureCtx {
    node: Node,
}

/// Solve full layout (Flexbox, CSS Grid, exact TTF text shaping, and obstacle-avoiding connector routing)
/// for every artboard in a `Document`.
pub fn solve_document(doc: &Document) -> Result<LayoutDocument> {
    let base_theme = Theme::by_name(&doc.theme);
    let mut artboards = Vec::with_capacity(doc.artboards.len());
    for ab in &doc.artboards {
        artboards.push(solve_artboard(ab, &base_theme)?);
    }
    Ok(LayoutDocument {
        theme: base_theme,
        artboards,
    })
}

pub fn solve_artboard(ab: &Artboard, base_theme: &Theme) -> Result<LayoutArtboard> {
    let theme = ab
        .theme
        .as_deref()
        .map(Theme::by_name)
        .unwrap_or_else(|| base_theme.clone());
    let bg_paint = if ab.background.is_none() {
        theme.default_canvas_paint()
    } else {
        ab.background.clone()
    };
    let canvas_bg_color = bg_paint.representative_color().unwrap_or(theme.canvas_bg);

    let mut taffy: TaffyTree<MeasureCtx> = TaffyTree::new();
    let mut child_ids = Vec::with_capacity(ab.children.len());
    let mut taffy_map: Vec<(NodeId, &Node)> = Vec::new();

    for child in &ab.children {
        let tid = build_taffy_node(&mut taffy, child, &theme, &mut taffy_map)?;
        child_ids.push(tid);
    }

    let root_style = Style {
        display: Display::Flex,
        flex_direction: match ab.direction {
            kadro_core::FlexDirection::Row => taffy::FlexDirection::Row,
            kadro_core::FlexDirection::Column => taffy::FlexDirection::Column,
        },
        justify_content: map_justify(ab.justify),
        align_items: map_align(ab.align),
        size: Size {
            width: length(ab.width),
            height: length(ab.height),
        },
        padding: map_edges_lp(ab.padding),
        gap: Size {
            width: length(ab.gap),
            height: length(ab.gap),
        },
        ..Default::default()
    };

    let root = taffy
        .new_with_children(root_style, &child_ids)
        .map_err(|e| KadroError::Layout(format!("Taffy root error: {e:?}")))?;

    taffy
        .compute_layout_with_measure(
            root,
            Size {
                width: AvailableSpace::Definite(ab.width),
                height: AvailableSpace::Definite(ab.height),
            },
            |inputs, _node_id, node_context, _style| {
                let Some(ctx) = node_context else {
                    return LayoutOutput::HIDDEN;
                };
                LayoutOutput::from_outer_size(measure_leaf(
                    &ctx.node,
                    inputs.known_dimensions,
                    inputs.available_space,
                ))
            },
        )
        .map_err(|e| KadroError::Layout(format!("Taffy layout solve error: {e:?}")))?;

    let mut nodes = Vec::with_capacity(ab.children.len());
    for (&tid, child) in child_ids.iter().zip(ab.children.iter()) {
        nodes.push(extract_layout(
            &taffy,
            tid,
            child,
            0.0,
            0.0,
            canvas_bg_color,
            &theme,
        )?);
    }

    // Build node bounding-box maps for smart obstacle-avoiding connector routing
    let mut node_rects: HashMap<String, Rect> = HashMap::new();
    let mut obstacles: Vec<(String, Rect)> = Vec::new();
    collect_rects(&nodes, &mut node_rects, &mut obstacles);

    let connectors = route_connectors(&ab.connectors, &node_rects, &obstacles);

    Ok(LayoutArtboard {
        id: ab.id.clone(),
        name: ab.name.clone(),
        width: ab.width,
        height: ab.height,
        sketch: ab.sketch || theme.sketch,
        backdrop: if ab.backdrop == BackdropStyle::None && ab.background.is_none() {
            theme.default_backdrop
        } else {
            ab.backdrop
        },
        theme,
        background: bg_paint,
        nodes,
        connectors,
    })
}

fn collect_rects(
    nodes: &[LayoutNode],
    map: &mut HashMap<String, Rect>,
    obstacles: &mut Vec<(String, Rect)>,
) {
    for n in nodes {
        map.insert(n.id.clone(), n.rect);
        // Only solid visual boxes (cards, windows, shapes, tables, charts) act as routing obstacles
        let is_obstacle = matches!(
            n.node.kind,
            NodeKind::Card
                | NodeKind::Window { .. }
                | NodeKind::Table { .. }
                | NodeKind::Chart(_)
                | NodeKind::Code { .. }
                | NodeKind::Shape(_)
                | NodeKind::Callout { .. }
                | NodeKind::Tree { .. }
                | NodeKind::Stat { .. }
                | NodeKind::Qr { .. }
                | NodeKind::Quote { .. }
                | NodeKind::Kanban { .. }
        );
        if is_obstacle && n.rect.w > 4.0 && n.rect.h > 4.0 {
            obstacles.push((n.id.clone(), n.rect));
        }
        collect_rects(&n.children, map, obstacles);
    }
}

fn build_taffy_node<'a>(
    taffy: &mut TaffyTree<MeasureCtx>,
    node: &'a Node,
    theme: &Theme,
    map: &mut Vec<(NodeId, &'a Node)>,
) -> Result<NodeId> {
    let style = build_node_style(node, theme);

    let tid = if is_container(&node.kind) && !node.children.is_empty() {
        let mut children = Vec::with_capacity(node.children.len());
        for c in &node.children {
            let mut c_tid = build_taffy_node(taffy, c, theme, map)?;
            // In a `Stack` container, children default to absolute overlay at (0,0) unless sized otherwise
            if matches!(node.kind, NodeKind::Stack) && !c.layout.absolute {
                let mut cs = taffy
                    .style(c_tid)
                    .map_err(|e| KadroError::Layout(format!("{e:?}")))?
                    .clone();
                cs.position = Position::Absolute;
                cs.inset = taffy::Rect {
                    left: length(0.0),
                    top: length(0.0),
                    right: auto(),
                    bottom: auto(),
                };
                taffy
                    .set_style(c_tid, cs)
                    .map_err(|e| KadroError::Layout(format!("{e:?}")))?;
                let _ = &mut c_tid;
            }
            children.push(c_tid);
        }
        taffy
            .new_with_children(style, &children)
            .map_err(|e| KadroError::Layout(format!("Taffy container error: {e:?}")))?
    } else {
        taffy
            .new_leaf_with_context(style, MeasureCtx { node: node.clone() })
            .map_err(|e| KadroError::Layout(format!("Taffy leaf error: {e:?}")))?
    };

    map.push((tid, node));
    Ok(tid)
}

fn is_container(kind: &NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Row
            | NodeKind::Col
            | NodeKind::Grid { .. }
            | NodeKind::Stack
            | NodeKind::Card
            | NodeKind::Frame
            | NodeKind::Window { .. }
            | NodeKind::Callout { .. }
    )
}

pub fn window_chrome_padding(style: WindowStyle) -> Edges {
    match style {
        WindowStyle::Mac | WindowStyle::Terminal => Edges {
            top: 38.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        },
        WindowStyle::Browser => Edges {
            top: 48.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        },
        WindowStyle::Phone => Edges {
            top: 38.0,
            right: 8.0,
            bottom: 22.0,
            left: 8.0,
        },
    }
}

fn build_node_style(node: &Node, _theme: &Theme) -> Style {
    let l = &node.layout;
    let mut s = Style {
        size: Size {
            width: map_dim(l.width),
            height: map_dim(l.height),
        },
        min_size: Size {
            width: map_dim_lpa(l.min_width),
            height: map_dim_lpa(l.min_height),
        },
        max_size: Size {
            width: map_dim_lpa(l.max_width),
            height: map_dim_lpa(l.max_height),
        },
        padding: map_edges_lp(l.padding),
        margin: map_edges_lpa(l.margin),
        flex_grow: l.grow,
        flex_shrink: l.shrink.unwrap_or(
            if matches!(
                node.kind,
                NodeKind::Icon { .. }
                    | NodeKind::Badge { .. }
                    | NodeKind::Kbd { .. }
                    | NodeKind::Avatar { .. }
                    | NodeKind::Divider { .. }
                    | NodeKind::Qr { .. }
            ) || l.width != DimensionValue::Auto
                || l.height != DimensionValue::Auto
            {
                0.0
            } else {
                1.0
            },
        ),
        aspect_ratio: l.aspect_ratio,
        ..Default::default()
    };

    if let Some(a) = l.align_self {
        s.align_self = Some(map_align(a));
    } else if matches!(
        node.kind,
        NodeKind::Badge { .. }
            | NodeKind::Icon { .. }
            | NodeKind::Kbd { .. }
            | NodeKind::Avatar { .. }
            | NodeKind::Qr { .. }
    ) && l.width == DimensionValue::Auto
    {
        // Prevent inline badges, icons, keycaps, avatars, and QR codes from stretching across full column width!
        s.align_self = Some(taffy::AlignSelf::FLEX_START);
    }

    if let Some(cs) = l.col_span {
        s.grid_column = taffy::Line {
            start: GridPlacement::Auto,
            end: GridPlacement::Span(cs),
        };
    }
    if let Some(rs) = l.row_span {
        s.grid_row = taffy::Line {
            start: GridPlacement::Auto,
            end: GridPlacement::Span(rs),
        };
    }

    if l.absolute {
        s.position = Position::Absolute;
        s.inset = taffy::Rect {
            left: l.x.map(length).unwrap_or_else(auto),
            top: l.y.map(length).unwrap_or_else(auto),
            right: l.right.map(length).unwrap_or_else(auto),
            bottom: l.bottom.map(length).unwrap_or_else(auto),
        };
    }

    let gap_x = l.col_gap.or(l.gap);
    let gap_y = l.row_gap.or(l.gap);

    match &node.kind {
        NodeKind::Row => {
            s.display = Display::Flex;
            s.flex_direction = taffy::FlexDirection::Row;
            s.flex_wrap = if l.wrap {
                FlexWrap::Wrap
            } else {
                FlexWrap::NoWrap
            };
            s.justify_content = map_justify(l.justify.unwrap_or(kadro_core::JustifyContent::Start));
            s.align_items = map_align(l.align.unwrap_or(kadro_core::AlignItems::Stretch));
            let g = l.gap.unwrap_or(12.0);
            s.gap = Size {
                width: length(gap_x.unwrap_or(g)),
                height: length(gap_y.unwrap_or(g)),
            };
        }
        NodeKind::Col | NodeKind::Card | NodeKind::Frame => {
            s.display = Display::Flex;
            s.flex_direction = match l.direction.unwrap_or(kadro_core::FlexDirection::Column) {
                kadro_core::FlexDirection::Row => taffy::FlexDirection::Row,
                kadro_core::FlexDirection::Column => taffy::FlexDirection::Column,
            };
            s.flex_wrap = if l.wrap {
                FlexWrap::Wrap
            } else {
                FlexWrap::NoWrap
            };
            s.justify_content = map_justify(l.justify.unwrap_or(kadro_core::JustifyContent::Start));
            s.align_items = map_align(l.align.unwrap_or(kadro_core::AlignItems::Stretch));
            let default_gap = if matches!(node.kind, NodeKind::Card) {
                10.0
            } else {
                12.0
            };
            let g = l.gap.unwrap_or(default_gap);
            s.gap = Size {
                width: length(gap_x.unwrap_or(g)),
                height: length(gap_y.unwrap_or(g)),
            };
            if matches!(node.kind, NodeKind::Card) && l.padding.is_zero() {
                s.padding = map_edges_lp(Edges::all(16.0));
            }
            // Prevent flex items inside grow containers from overflowing text horizontally
            if l.grow > 0.0 && l.min_width == DimensionValue::Auto {
                s.min_size.width = length(0.0);
            }
        }
        NodeKind::Window { style: ws, .. } => {
            s.display = Display::Flex;
            s.flex_direction = taffy::FlexDirection::Column;
            let chrome = window_chrome_padding(*ws);
            let combined = Edges {
                top: l.padding.top + chrome.top,
                right: l.padding.right + chrome.right,
                bottom: l.padding.bottom + chrome.bottom,
                left: l.padding.left + chrome.left,
            };
            s.padding = map_edges_lp(combined);
            let g = l.gap.unwrap_or(0.0);
            s.gap = Size {
                width: length(g),
                height: length(g),
            };
        }
        NodeKind::Callout { title, .. } => {
            s.display = Display::Flex;
            s.flex_direction = taffy::FlexDirection::Column;
            let base = if l.padding.is_zero() {
                Edges {
                    top: 14.0,
                    right: 16.0,
                    bottom: 14.0,
                    left: 18.0,
                }
            } else {
                l.padding
            };
            let title_hdr = if title.is_some() { 26.0 } else { 0.0 };
            s.padding = map_edges_lp(Edges {
                top: base.top + title_hdr,
                right: base.right,
                bottom: base.bottom,
                left: base.left + 4.0,
            });
            let g = l.gap.unwrap_or(6.0);
            s.gap = Size {
                width: length(g),
                height: length(g),
            };
            if l.grow > 0.0 && l.min_width == DimensionValue::Auto {
                s.min_size.width = length(0.0);
            }
        }
        NodeKind::Grid { cols, rows } => {
            s.display = Display::Grid;
            let c = (*cols).max(1);
            // minmax(0, 1fr) guarantees equal responsive columns that never blow out the artboard!
            s.grid_template_columns = vec![minmax(length(0.0), fr(1.0)); c as usize];
            if let Some(r) = rows {
                s.grid_template_rows = vec![minmax(length(0.0), fr(1.0)); (*r).max(1) as usize];
            }
            let g = l.gap.unwrap_or(16.0);
            s.gap = Size {
                width: length(gap_x.unwrap_or(g)),
                height: length(gap_y.unwrap_or(g)),
            };
        }
        NodeKind::Stack => {
            s.display = Display::Flex;
            s.flex_direction = taffy::FlexDirection::Column;
        }
        NodeKind::Spacer => {
            if l.width == DimensionValue::Auto && l.height == DimensionValue::Auto && l.grow == 0.0
            {
                s.flex_grow = 1.0;
            }
        }
        NodeKind::Divider { vertical } => {
            if *vertical {
                s.size.width = length(1.0);
                if l.height == DimensionValue::Auto {
                    s.align_self = Some(taffy::AlignSelf::STRETCH);
                    s.min_size.height = length(16.0);
                }
            } else {
                s.size.height = length(1.0);
                if l.width == DimensionValue::Auto {
                    s.align_self = Some(taffy::AlignSelf::STRETCH);
                }
            }
        }
        NodeKind::Chart(_) if l.height == DimensionValue::Auto && l.grow == 0.0 => {
            s.flex_grow = 1.0;
            s.min_size.height = length(160.0);
        }
        _ => {}
    }

    s
}

fn measure_leaf(
    node: &Node,
    known: Size<Option<f32>>,
    available: Size<AvailableSpace>,
) -> Size<f32> {
    let avail_w = known.width.or(match available.width {
        AvailableSpace::Definite(w) => Some(w),
        _ => None,
    });
    let max_w = match node.layout.max_width {
        DimensionValue::Px(mw) => Some(avail_w.map(|a| a.min(mw)).unwrap_or(mw)),
        _ => avail_w,
    };

    match &node.kind {
        NodeKind::Text { content, typo } => {
            let txt = if typo.uppercase {
                content.to_uppercase()
            } else {
                content.clone()
            };
            let wrapped = wrap_text(
                &txt,
                typo.size,
                typo.family,
                typo.weight,
                typo.line_height,
                typo.letter_spacing,
                max_w,
                typo.max_lines,
            );
            Size {
                width: known.width.unwrap_or(wrapped.width.ceil()),
                height: known.height.unwrap_or(wrapped.height.ceil()),
            }
        }
        NodeKind::Badge {
            label, icon, size, ..
        } => {
            let fs = if *size > 0.0 { *size } else { 12.0 };
            let text_w = measure_line_width(label, fs, FontFamily::Sans, 600, 0.0);
            let icon_w = if icon.is_some() { fs + 6.0 } else { 0.0 };
            let pad_x = (fs * 0.9).max(10.0);
            let pad_y = (fs * 0.42).max(5.0);
            Size {
                width: known
                    .width
                    .unwrap_or((text_w + icon_w + pad_x * 2.0).ceil()),
                height: known.height.unwrap_or((fs * 1.25 + pad_y * 2.0).ceil()),
            }
        }
        NodeKind::Kbd { keys } => {
            let text_w = measure_line_width(keys, 12.0, FontFamily::Mono, 600, 0.0);
            Size {
                width: known.width.unwrap_or((text_w + 16.0).max(28.0).ceil()),
                height: known.height.unwrap_or(26.0),
            }
        }
        NodeKind::Icon { size, .. } => Size {
            width: known.width.unwrap_or(*size),
            height: known.height.unwrap_or(*size),
        },
        NodeKind::Avatar { size, .. } => {
            let s = if *size > 0.0 { *size } else { 36.0 };
            Size {
                width: known.width.unwrap_or(s),
                height: known.height.unwrap_or(s),
            }
        }
        NodeKind::Progress { label, ring, .. } => {
            if *ring {
                let s = known.width.or(known.height).unwrap_or(72.0);
                Size {
                    width: s,
                    height: s,
                }
            } else {
                let h = if label.is_some() { 32.0 } else { 10.0 };
                Size {
                    width: known.width.or(avail_w).unwrap_or(180.0),
                    height: known.height.unwrap_or(h),
                }
            }
        }
        NodeKind::Code {
            code,
            title,
            line_numbers,
            font_size,
            ..
        } => {
            let lines: Vec<&str> = code.lines().collect();
            let line_count = lines.len().max(1);
            let max_line_w = lines
                .iter()
                .map(|l| measure_line_width(l, *font_size, FontFamily::Mono, 400, 0.0))
                .fold(0.0f32, f32::max);
            let gutter = if *line_numbers { 38.0 } else { 0.0 };
            let title_h = if title.is_some() { 30.0 } else { 0.0 };
            let lh = (*font_size * 1.55).ceil();
            let intrinsic_w = (max_line_w + gutter + 32.0).ceil();
            let intrinsic_h = (line_count as f32 * lh + 28.0 + title_h).ceil();
            Size {
                width: known
                    .width
                    .or(avail_w.map(|a| a.min(intrinsic_w).max(intrinsic_w.min(a))))
                    .unwrap_or(intrinsic_w),
                height: known.height.unwrap_or(intrinsic_h),
            }
        }
        NodeKind::Table {
            headers,
            rows,
            compact,
            ..
        } => {
            let row_h = if *compact { 34.0 } else { 42.0 };
            let header_h = if headers.is_empty() { 0.0 } else { row_h };
            let total_h = header_h + rows.len() as f32 * row_h + 2.0;
            Size {
                width: known.width.or(avail_w).unwrap_or(520.0),
                height: known.height.unwrap_or(total_h),
            }
        }
        NodeKind::Chart(spec) => {
            let default_h = match spec.kind {
                ChartKind::Spark => 48.0,
                ChartKind::HBar => (spec.labels.len().max(3) as f32 * 40.0 + 36.0).max(160.0),
                _ => 210.0,
            };
            Size {
                width: known.width.or(avail_w).unwrap_or(360.0),
                height: known.height.unwrap_or(default_h),
            }
        }
        NodeKind::Qr { size, label, .. } => {
            let pad = 16.0;
            let lbl_h = if label.is_some() { 22.0 } else { 0.0 };
            let box_w = (*size + pad).ceil();
            let box_h = (*size + pad + lbl_h).ceil();
            Size {
                width: known.width.unwrap_or(box_w),
                height: known.height.unwrap_or(box_h),
            }
        }
        NodeKind::Callout { title, .. } => {
            let h = if title.is_some() { 54.0 } else { 44.0 };
            Size {
                width: known.width.or(avail_w).unwrap_or(360.0),
                height: known.height.unwrap_or(h),
            }
        }
        NodeKind::Timeline { items, horizontal } => {
            let count = items.len().max(1);
            if *horizontal {
                let has_desc = items.iter().any(|i| i.desc.is_some());
                let def_h = if has_desc { 164.0 } else { 112.0 };
                Size {
                    width: known
                        .width
                        .or(avail_w)
                        .unwrap_or((count as f32 * 220.0).max(320.0)),
                    height: known.height.unwrap_or(def_h),
                }
            } else {
                let row_h = 74.0;
                Size {
                    width: known.width.or(avail_w).unwrap_or(480.0),
                    height: known.height.unwrap_or(count as f32 * row_h + 16.0),
                }
            }
        }
        NodeKind::Tree {
            title,
            items,
            font_size,
        } => {
            let lh = (*font_size * 1.72).ceil();
            let title_h = if title.is_some() { 34.0 } else { 0.0 };
            let line_count = items.len().max(1);
            let max_line_w = items
                .iter()
                .map(|l| measure_line_width(l, *font_size, FontFamily::Mono, 500, 0.0) + 46.0)
                .fold(240.0f32, f32::max);
            let intrinsic_w = (max_line_w + 32.0).ceil();
            let intrinsic_h = (line_count as f32 * lh + 26.0 + title_h).ceil();
            Size {
                width: known
                    .width
                    .or(avail_w.map(|a| a.max(intrinsic_w.min(a))))
                    .unwrap_or(intrinsic_w),
                height: known.height.unwrap_or(intrinsic_h),
            }
        }
        NodeKind::Stat { trend, .. } => {
            let def_h = if trend.len() >= 2 { 126.0 } else { 96.0 };
            Size {
                width: known.width.or(avail_w).unwrap_or(210.0),
                height: known.height.unwrap_or(def_h),
            }
        }
        NodeKind::Quote { text, author, .. } => {
            let w = known.width.or(avail_w).unwrap_or(440.0);
            let inner_w = (w - 44.0).max(120.0);
            let wrapped = wrap_text(
                text,
                16.0,
                FontFamily::Sans,
                500,
                1.5,
                0.0,
                Some(inner_w),
                None,
            );
            let author_h = if author.is_some() { 48.0 } else { 8.0 };
            let h = (wrapped.height + 46.0 + author_h).ceil();
            Size {
                width: w,
                height: known.height.unwrap_or(h),
            }
        }
        NodeKind::Steps {
            items, horizontal, ..
        } => {
            let n = items.len().max(1);
            if *horizontal {
                let has_desc = items.iter().any(|i| i.desc.is_some());
                let def_h = if has_desc { 114.0 } else { 72.0 };
                Size {
                    width: known
                        .width
                        .or(avail_w)
                        .unwrap_or((n as f32 * 210.0).max(320.0)),
                    height: known.height.unwrap_or(def_h),
                }
            } else {
                Size {
                    width: known.width.or(avail_w).unwrap_or(420.0),
                    height: known.height.unwrap_or(n as f32 * 68.0 + 8.0),
                }
            }
        }
        NodeKind::Kanban { columns } => {
            let max_cards = columns
                .iter()
                .map(|c| c.cards.len())
                .max()
                .unwrap_or(1)
                .max(1);
            let def_h = (64.0 + max_cards as f32 * 82.0).max(220.0);
            Size {
                width: known
                    .width
                    .or(avail_w)
                    .unwrap_or((columns.len().max(1) as f32 * 280.0).max(400.0)),
                height: known.height.unwrap_or(def_h),
            }
        }
        NodeKind::Shape(ShapeKind::Line { x1, y1, x2, y2 }) => Size {
            width: known.width.unwrap_or((x2 - x1).abs().max(2.0)),
            height: known.height.unwrap_or((y2 - y1).abs().max(2.0)),
        },
        NodeKind::Shape(_) | NodeKind::Image { .. } => Size {
            width: known.width.unwrap_or(100.0),
            height: known.height.unwrap_or(100.0),
        },
        NodeKind::Divider { vertical } => {
            if *vertical {
                Size {
                    width: known.width.unwrap_or(1.0),
                    height: known.height.unwrap_or(24.0),
                }
            } else {
                Size {
                    width: known.width.or(avail_w).unwrap_or(100.0),
                    height: known.height.unwrap_or(1.0),
                }
            }
        }
        NodeKind::Spacer => Size {
            width: known.width.unwrap_or(0.0),
            height: known.height.unwrap_or(0.0),
        },
        _ => Size {
            width: known.width.unwrap_or(0.0),
            height: known.height.unwrap_or(0.0),
        },
    }
}

fn extract_layout(
    taffy: &TaffyTree<MeasureCtx>,
    tid: NodeId,
    node: &Node,
    parent_x: f32,
    parent_y: f32,
    parent_bg: Color,
    theme: &Theme,
) -> Result<LayoutNode> {
    let layout = taffy
        .layout(tid)
        .map_err(|e| KadroError::Layout(format!("Missing layout for `{}`: {e:?}", node.id)))?;

    let rect = Rect::new(
        parent_x + layout.location.x,
        parent_y + layout.location.y,
        layout.size.width,
        layout.size.height,
    );

    // Resolve effective background color for this node and its descendants
    let own_paint = resolve_node_surface_color(node, theme);
    let effective_bg = match own_paint {
        Some(c) => c.over(parent_bg),
        None => parent_bg,
    };

    let (wrapped_lines, text_overflow_x, text_overflow_y, text_truncated) =
        if let NodeKind::Text { content, typo } = &node.kind {
            let txt = if typo.uppercase {
                content.to_uppercase()
            } else {
                content.clone()
            };
            let w_limit = if rect.w > 1.0 { Some(rect.w) } else { None };
            let wrapped = wrap_text(
                &txt,
                typo.size,
                typo.family,
                typo.weight,
                typo.line_height,
                typo.letter_spacing,
                w_limit,
                typo.max_lines,
            );
            let overflow_y = if rect.h > 1.0 {
                (wrapped.height - rect.h - 2.0).max(0.0)
            } else {
                0.0
            };
            (
                wrapped.lines,
                wrapped.overflow_x,
                overflow_y,
                wrapped.truncated,
            )
        } else {
            (Vec::new(), 0.0, 0.0, false)
        };

    let child_tids = taffy
        .children(tid)
        .map_err(|e| KadroError::Layout(format!("{e:?}")))?;

    let mut children = Vec::with_capacity(node.children.len());
    for (&ctid, cnode) in child_tids.iter().zip(node.children.iter()) {
        children.push(extract_layout(
            taffy,
            ctid,
            cnode,
            rect.x,
            rect.y,
            effective_bg,
            theme,
        )?);
    }

    Ok(LayoutNode {
        id: node.id.clone(),
        node: node.clone(),
        rect,
        effective_bg,
        wrapped_lines,
        text_overflow_x,
        text_overflow_y,
        text_truncated,
        children,
    })
}

fn resolve_node_surface_color(node: &Node, theme: &Theme) -> Option<Color> {
    if let Some(c) = node.style.fill.representative_color() {
        return Some(c);
    }
    match &node.kind {
        NodeKind::Card | NodeKind::Stat { .. } | NodeKind::Quote { .. } => Some(theme.surface),
        NodeKind::Callout { variant, color, .. } => {
            let base = color.unwrap_or(match variant {
                CalloutKind::Info => theme.info,
                CalloutKind::Tip => theme.success,
                CalloutKind::Warning => theme.warning,
                CalloutKind::Danger => theme.danger,
                CalloutKind::Note => theme.accent,
            });
            Some(base.with_alpha(if theme.dark { 0.14 } else { 0.09 }))
        }
        NodeKind::Window { .. } | NodeKind::Code { .. } | NodeKind::Tree { .. } => {
            Some(theme.code_bg)
        }
        NodeKind::Badge { .. } => Some(theme.accent.with_alpha(0.18)),
        NodeKind::Kbd { .. } => Some(theme.surface_alt),
        NodeKind::Table { .. } => Some(theme.surface),
        _ => None,
    }
}

fn map_dim(d: DimensionValue) -> Dimension {
    match d {
        DimensionValue::Auto => auto(),
        DimensionValue::Px(v) => length(v),
        DimensionValue::Percent(p) => percent(p / 100.0),
    }
}

fn map_dim_lpa(d: DimensionValue) -> LengthPercentageAuto {
    match d {
        DimensionValue::Auto => auto(),
        DimensionValue::Px(v) => length(v),
        DimensionValue::Percent(p) => percent(p / 100.0),
    }
}

fn map_edges_lp(e: Edges) -> taffy::Rect<LengthPercentage> {
    taffy::Rect {
        top: length(e.top),
        right: length(e.right),
        bottom: length(e.bottom),
        left: length(e.left),
    }
}

fn map_edges_lpa(e: Edges) -> taffy::Rect<LengthPercentageAuto> {
    taffy::Rect {
        top: length(e.top),
        right: length(e.right),
        bottom: length(e.bottom),
        left: length(e.left),
    }
}

fn map_justify(j: kadro_core::JustifyContent) -> taffy::JustifyContent {
    match j {
        kadro_core::JustifyContent::Start => taffy::JustifyContent::FLEX_START,
        kadro_core::JustifyContent::Center => taffy::JustifyContent::CENTER,
        kadro_core::JustifyContent::End => taffy::JustifyContent::FLEX_END,
        kadro_core::JustifyContent::Between => taffy::JustifyContent::SPACE_BETWEEN,
        kadro_core::JustifyContent::Around => taffy::JustifyContent::SPACE_AROUND,
        kadro_core::JustifyContent::Evenly => taffy::JustifyContent::SPACE_EVENLY,
    }
}

fn map_align(a: kadro_core::AlignItems) -> taffy::AlignItems {
    match a {
        kadro_core::AlignItems::Start => taffy::AlignItems::FLEX_START,
        kadro_core::AlignItems::Center => taffy::AlignItems::CENTER,
        kadro_core::AlignItems::End => taffy::AlignItems::FLEX_END,
        kadro_core::AlignItems::Stretch => taffy::AlignItems::STRETCH,
        kadro_core::AlignItems::Baseline => taffy::AlignItems::BASELINE,
    }
}
