use kadro_core::{AnchorSide, Connector, ConnectorStyle};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(self) -> f32 {
        self.y + self.h
    }

    pub fn cx(self) -> f32 {
        self.x + self.w * 0.5
    }

    pub fn cy(self) -> f32 {
        self.y + self.h * 0.5
    }

    pub fn inflate(self, pad: f32) -> Self {
        Self {
            x: self.x - pad,
            y: self.y - pad,
            w: (self.w + pad * 2.0).max(0.0),
            h: (self.h + pad * 2.0).max(0.0),
        }
    }

    pub fn intersection_area(self, other: Self) -> f32 {
        let x1 = self.x.max(other.x);
        let y1 = self.y.max(other.y);
        let x2 = self.right().min(other.right());
        let y2 = self.bottom().min(other.bottom());
        if x2 > x1 && y2 > y1 {
            (x2 - x1) * (y2 - y1)
        } else {
            0.0
        }
    }

    pub fn anchor_point(self, side: AnchorSide) -> (f32, f32) {
        match side {
            AnchorSide::Top => (self.cx(), self.y),
            AnchorSide::Right => (self.right(), self.cy()),
            AnchorSide::Bottom => (self.cx(), self.bottom()),
            AnchorSide::Left => (self.x, self.cy()),
            AnchorSide::Center | AnchorSide::Auto => (self.cx(), self.cy()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutedConnector {
    pub connector: Connector,
    pub waypoints: Vec<(f32, f32)>,
    pub from_side: AnchorSide,
    pub to_side: AnchorSide,
    pub label_pos: Option<(f32, f32)>,
    pub missing_endpoints: Vec<String>,
    /// IDs of unrelated obstacle nodes crossed by this routed path (used by kadro-lint).
    pub colliding_nodes: Vec<String>,
}

/// Route all connectors on an artboard with obstacle-aware orthogonal corridor selection
/// and automatic connector label pill de-overlapping.
pub fn route_connectors(
    connectors: &[Connector],
    node_rects: &HashMap<String, Rect>,
    obstacle_rects: &[(String, Rect)],
) -> Vec<RoutedConnector> {
    let mut routed: Vec<RoutedConnector> = connectors
        .iter()
        .map(|conn| route_one(conn, node_rects, obstacle_rects))
        .collect();
    deoverlap_connector_labels(&mut routed, obstacle_rects);
    routed
}

fn deoverlap_connector_labels(routed: &mut [RoutedConnector], obstacles: &[(String, Rect)]) {
    let mut placed: Vec<Rect> = Vec::new();
    for rc in routed.iter_mut() {
        let Some(ref lbl) = rc.connector.label else {
            continue;
        };
        if rc.waypoints.len() < 2 {
            continue;
        }
        let pw = lbl.chars().count() as f32 * 7.2 + 22.0;
        let ph = 26.0f32;
        let pill_rect = |(x, y): (f32, f32)| Rect::new(x - pw * 0.5, y - ph * 0.5, pw, ph);

        let mut candidates: Vec<(f32, f32)> = Vec::new();
        if let Some(p) = rc.label_pos {
            candidates.push(p);
        }
        // Prefer later/target-leg segments first on multi-bend forks so sibling branches separate naturally
        if !matches!(
            rc.connector.style,
            ConnectorStyle::Curved | ConnectorStyle::Sketch
        ) {
            for w in rc.waypoints.windows(2).rev() {
                let len = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
                if len >= 20.0 {
                    candidates.push(((w[0].0 + w[1].0) * 0.5, (w[0].1 + w[1].1) * 0.5));
                    if len >= 56.0 {
                        candidates.push((
                            w[0].0 + (w[1].0 - w[0].0) * 0.65,
                            w[0].1 + (w[1].1 - w[0].1) * 0.65,
                        ));
                        candidates.push((
                            w[0].0 + (w[1].0 - w[0].0) * 0.35,
                            w[0].1 + (w[1].1 - w[0].1) * 0.35,
                        ));
                    }
                }
            }
        }
        if let Some(base) = rc.label_pos {
            for dy in [28.0f32, -28.0, 56.0, -56.0] {
                candidates.push((base.0, base.1 + dy));
            }
        }

        let chosen = candidates
            .into_iter()
            .min_by(|&a, &b| {
                let score = |pt: (f32, f32)| -> (usize, usize) {
                    let r = pill_rect(pt);
                    let lbl_hits = placed
                        .iter()
                        .filter(|o| r.intersection_area(**o) > 1.0)
                        .count();
                    let obs_hits = obstacles
                        .iter()
                        .filter(|(_, o)| r.intersection_area(*o) > 4.0)
                        .count();
                    (lbl_hits, obs_hits)
                };
                score(a).cmp(&score(b))
            })
            .or(rc.label_pos);

        if let Some(pt) = chosen {
            rc.label_pos = Some(pt);
            placed.push(pill_rect(pt));
        }
    }
}

fn route_one(
    conn: &Connector,
    node_rects: &HashMap<String, Rect>,
    obstacle_rects: &[(String, Rect)],
) -> RoutedConnector {
    let mut missing = Vec::new();
    let Some(&r_from) = node_rects.get(&conn.from) else {
        missing.push(conn.from.clone());
        return RoutedConnector {
            connector: conn.clone(),
            waypoints: Vec::new(),
            from_side: conn.from_side,
            to_side: conn.to_side,
            label_pos: None,
            missing_endpoints: missing,
            colliding_nodes: Vec::new(),
        };
    };
    let Some(&r_to) = node_rects.get(&conn.to) else {
        missing.push(conn.to.clone());
        return RoutedConnector {
            connector: conn.clone(),
            waypoints: Vec::new(),
            from_side: conn.from_side,
            to_side: conn.to_side,
            label_pos: None,
            missing_endpoints: missing,
            colliding_nodes: Vec::new(),
        };
    };

    let (from_side, to_side) = choose_sides(r_from, r_to, conn.from_side, conn.to_side);
    let p0 = r_from.anchor_point(from_side);
    let p1 = r_to.anchor_point(to_side);

    // Filter obstacles: exclude endpoints AND any ancestor container that encloses either endpoint!
    let obstacles: Vec<(String, Rect)> = obstacle_rects
        .iter()
        .filter(|(id, r)| {
            id != &conn.from
                && id != &conn.to
                && !rect_encloses(*r, r_from)
                && !rect_encloses(*r, r_to)
        })
        .cloned()
        .collect();

    let waypoints = match conn.style {
        ConnectorStyle::Straight => vec![p0, p1],
        ConnectorStyle::Curved | ConnectorStyle::Sketch => {
            // Waypoints store start, c1, c2, end for curved; renderer handles cubic spline
            let (c1, c2) = bezier_controls(p0, from_side, p1, to_side);
            vec![p0, c1, c2, p1]
        }
        ConnectorStyle::Elbow => route_elbow(p0, from_side, p1, to_side),
        ConnectorStyle::Orthogonal => route_orthogonal(p0, from_side, p1, to_side, &obstacles),
    };

    // Evaluate collisions against non-endpoint obstacles
    let colliding_nodes = detect_path_collisions(&waypoints, conn.style, &obstacles);
    let label_pos = conn
        .label
        .as_ref()
        .map(|_| compute_label_pos(&waypoints, conn.style, &obstacles));

    RoutedConnector {
        connector: conn.clone(),
        waypoints,
        from_side,
        to_side,
        label_pos,
        missing_endpoints: missing,
        colliding_nodes,
    }
}

fn rect_encloses(outer: Rect, inner: Rect) -> bool {
    outer.x <= inner.x + 1.0
        && outer.y <= inner.y + 1.0
        && outer.right() >= inner.right() - 1.0
        && outer.bottom() >= inner.bottom() - 1.0
}

fn choose_sides(
    a: Rect,
    b: Rect,
    req_from: AnchorSide,
    req_to: AnchorSide,
) -> (AnchorSide, AnchorSide) {
    let gap_right = b.x - a.right();
    let gap_left = a.x - b.right();
    let gap_down = b.y - a.bottom();
    let gap_up = a.y - b.bottom();

    let horiz_overlap = a.x.max(b.x) < a.right().min(b.right()) - 4.0;
    let vert_overlap = a.y.max(b.y) < a.bottom().min(b.bottom()) - 4.0;

    let (auto_from, auto_to) = if gap_down >= -2.0 && horiz_overlap {
        // B is directly below A (e.g. stacked tier or parent-above-child cards)
        (AnchorSide::Bottom, AnchorSide::Top)
    } else if gap_up >= -2.0 && horiz_overlap {
        // B is directly above A
        (AnchorSide::Top, AnchorSide::Bottom)
    } else if gap_right >= -2.0 && vert_overlap {
        // B is directly to the right of A
        (AnchorSide::Right, AnchorSide::Left)
    } else if gap_left >= -2.0 && vert_overlap {
        // B is directly to the left of A
        (AnchorSide::Left, AnchorSide::Right)
    } else if gap_right >= -2.0 && gap_right >= gap_down.max(gap_up) {
        (AnchorSide::Right, AnchorSide::Left)
    } else if gap_left >= -2.0 && gap_left >= gap_down.max(gap_up) {
        (AnchorSide::Left, AnchorSide::Right)
    } else if gap_down >= -2.0 {
        (AnchorSide::Bottom, AnchorSide::Top)
    } else if gap_up >= -2.0 {
        (AnchorSide::Top, AnchorSide::Bottom)
    } else {
        let dx = b.cx() - a.cx();
        let dy = b.cy() - a.cy();
        if dx.abs() >= dy.abs() {
            if dx >= 0.0 {
                (AnchorSide::Right, AnchorSide::Left)
            } else {
                (AnchorSide::Left, AnchorSide::Right)
            }
        } else if dy >= 0.0 {
            (AnchorSide::Bottom, AnchorSide::Top)
        } else {
            (AnchorSide::Top, AnchorSide::Bottom)
        }
    };

    let from = if req_from == AnchorSide::Auto {
        auto_from
    } else {
        req_from
    };
    let to = if req_to == AnchorSide::Auto {
        auto_to
    } else {
        req_to
    };
    (from, to)
}

fn side_dir(side: AnchorSide) -> (f32, f32) {
    match side {
        AnchorSide::Top => (0.0, -1.0),
        AnchorSide::Right => (1.0, 0.0),
        AnchorSide::Bottom => (0.0, 1.0),
        AnchorSide::Left => (-1.0, 0.0),
        _ => (1.0, 0.0),
    }
}

fn bezier_controls(
    p0: (f32, f32),
    from_side: AnchorSide,
    p1: (f32, f32),
    to_side: AnchorSide,
) -> ((f32, f32), (f32, f32)) {
    let dist = ((p1.0 - p0.0).hypot(p1.1 - p0.1) * 0.35).clamp(28.0, 140.0);
    let (fx, fy) = side_dir(from_side);
    let (tx, ty) = side_dir(to_side);
    (
        (p0.0 + fx * dist, p0.1 + fy * dist),
        (p1.0 + tx * dist, p1.1 + ty * dist),
    )
}

fn route_elbow(
    p0: (f32, f32),
    from_side: AnchorSide,
    p1: (f32, f32),
    to_side: AnchorSide,
) -> Vec<(f32, f32)> {
    match (from_side, to_side) {
        (AnchorSide::Right | AnchorSide::Left, AnchorSide::Left | AnchorSide::Right) => {
            let mid_x = (p0.0 + p1.0) * 0.5;
            vec![p0, (mid_x, p0.1), (mid_x, p1.1), p1]
        }
        (AnchorSide::Top | AnchorSide::Bottom, AnchorSide::Top | AnchorSide::Bottom) => {
            let mid_y = (p0.1 + p1.1) * 0.5;
            vec![p0, (p0.0, mid_y), (p1.0, mid_y), p1]
        }
        (AnchorSide::Right | AnchorSide::Left, AnchorSide::Top | AnchorSide::Bottom) => {
            vec![p0, (p1.0, p0.1), p1]
        }
        _ => vec![p0, (p0.0, p1.1), p1],
    }
}

/// Obstacle-avoiding orthogonal Manhattan corridor search.
fn route_orthogonal(
    p0: (f32, f32),
    from_side: AnchorSide,
    p1: (f32, f32),
    to_side: AnchorSide,
    obstacles: &[(String, Rect)],
) -> Vec<(f32, f32)> {
    let span = (p1.0 - p0.0).abs().max((p1.1 - p0.1).abs());
    let stub = (span * 0.22).clamp(8.0, 20.0);
    let (fx, fy) = side_dir(from_side);
    let (tx, ty) = side_dir(to_side);
    let s0 = (p0.0 + fx * stub, p0.1 + fy * stub);
    let s1 = (p1.0 + tx * stub, p1.1 + ty * stub);

    let mut candidates: Vec<Vec<(f32, f32)>> = Vec::new();

    // Candidate 1: direct mid-X or mid-Y corridor
    let mid_x = (s0.0 + s1.0) * 0.5;
    let mid_y = (s0.1 + s1.1) * 0.5;
    candidates.push(dedup_points(vec![
        p0,
        s0,
        (mid_x, s0.1),
        (mid_x, s1.1),
        s1,
        p1,
    ]));
    candidates.push(dedup_points(vec![
        p0,
        s0,
        (s0.0, mid_y),
        (s1.0, mid_y),
        s1,
        p1,
    ]));

    // Candidate 2: single-bend L corridors
    candidates.push(dedup_points(vec![p0, s0, (s1.0, s0.1), s1, p1]));
    candidates.push(dedup_points(vec![p0, s0, (s0.0, s1.1), s1, p1]));

    // Candidate 3: escape corridors around obstacle boundaries (top/bottom/left/right margins)
    let margin = 16.0f32;
    for (_, r) in obstacles {
        let top_y = r.y - margin;
        let bot_y = r.bottom() + margin;
        let left_x = r.x - margin;
        let right_x = r.right() + margin;
        candidates.push(dedup_points(vec![
            p0,
            s0,
            (s0.0, top_y),
            (s1.0, top_y),
            s1,
            p1,
        ]));
        candidates.push(dedup_points(vec![
            p0,
            s0,
            (s0.0, bot_y),
            (s1.0, bot_y),
            s1,
            p1,
        ]));
        candidates.push(dedup_points(vec![
            p0,
            s0,
            (left_x, s0.1),
            (left_x, s1.1),
            s1,
            p1,
        ]));
        candidates.push(dedup_points(vec![
            p0,
            s0,
            (right_x, s0.1),
            (right_x, s1.1),
            s1,
            p1,
        ]));
    }

    // Score each candidate: prioritize 0 collisions, then fewest bends, then shortest length
    candidates
        .into_iter()
        .min_by(|a, b| {
            let score = |pts: &[(f32, f32)]| -> (usize, usize, i64) {
                let cols = count_polyline_collisions(pts, obstacles);
                let bends = pts.len().saturating_sub(2);
                let len = polyline_length(pts) as i64;
                (cols, bends, len)
            };
            score(a).cmp(&score(b))
        })
        .unwrap_or_else(|| vec![p0, p1])
}

fn dedup_points(pts: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    let mut out: Vec<(f32, f32)> = Vec::new();
    for p in pts {
        if let Some(&last) = out.last()
            && (last.0 - p.0).abs() < 0.5
            && (last.1 - p.1).abs() < 0.5
        {
            continue;
        }
        out.push(p);
    }
    // Remove collinear redundant middle points
    let mut clean: Vec<(f32, f32)> = Vec::new();
    for p in out {
        while clean.len() >= 2 {
            let a = clean[clean.len() - 2];
            let b = clean[clean.len() - 1];
            let collinear_x = (a.0 - b.0).abs() < 0.5 && (b.0 - p.0).abs() < 0.5;
            let collinear_y = (a.1 - b.1).abs() < 0.5 && (b.1 - p.1).abs() < 0.5;
            if collinear_x || collinear_y {
                clean.pop();
            } else {
                break;
            }
        }
        clean.push(p);
    }
    clean
}

fn polyline_length(pts: &[(f32, f32)]) -> f32 {
    pts.windows(2)
        .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
        .sum()
}

fn count_polyline_collisions(pts: &[(f32, f32)], obstacles: &[(String, Rect)]) -> usize {
    let mut hits = 0;
    for (_, r) in obstacles {
        let box_r = r.inflate(-2.0);
        if pts
            .windows(2)
            .any(|w| segment_intersects_rect(w[0], w[1], box_r))
        {
            hits += 1;
        }
    }
    hits
}

fn detect_path_collisions(
    pts: &[(f32, f32)],
    style: ConnectorStyle,
    obstacles: &[(String, Rect)],
) -> Vec<String> {
    let sampled: Vec<(f32, f32)> =
        if matches!(style, ConnectorStyle::Curved | ConnectorStyle::Sketch) && pts.len() == 4 {
            (0..=16)
                .map(|i| {
                    let t = i as f32 / 16.0;
                    cubic_eval(pts[0], pts[1], pts[2], pts[3], t)
                })
                .collect()
        } else {
            pts.to_vec()
        };

    let mut colliding = Vec::new();
    for (id, r) in obstacles {
        let shrunk = r.inflate(-3.0);
        if sampled
            .windows(2)
            .any(|w| segment_intersects_rect(w[0], w[1], shrunk))
        {
            colliding.push(id.clone());
        }
    }
    colliding
}

fn cubic_eval(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    t: f32,
) -> (f32, f32) {
    let mt = 1.0 - t;
    let x =
        mt * mt * mt * p0.0 + 3.0 * mt * mt * t * p1.0 + 3.0 * mt * t * t * p2.0 + t * t * t * p3.0;
    let y =
        mt * mt * mt * p0.1 + 3.0 * mt * mt * t * p1.1 + 3.0 * mt * t * t * p2.1 + t * t * t * p3.1;
    (x, y)
}

fn segment_intersects_rect(a: (f32, f32), b: (f32, f32), r: Rect) -> bool {
    // Liang-Barsky line clipping algorithm
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let p = [-dx, dx, -dy, dy];
    let q = [a.0 - r.x, r.right() - a.0, a.1 - r.y, r.bottom() - a.1];
    let mut u1 = 0.0f32;
    let mut u2 = 1.0f32;
    for i in 0..4 {
        if p[i].abs() < 1e-6 {
            if q[i] < 0.0 {
                return false;
            }
        } else {
            let t = q[i] / p[i];
            if p[i] < 0.0 {
                u1 = u1.max(t);
            } else {
                u2 = u2.min(t);
            }
        }
    }
    u1 <= u2
}

fn compute_label_pos(
    pts: &[(f32, f32)],
    style: ConnectorStyle,
    obstacles: &[(String, Rect)],
) -> (f32, f32) {
    if matches!(style, ConnectorStyle::Curved | ConnectorStyle::Sketch) && pts.len() == 4 {
        return cubic_eval(pts[0], pts[1], pts[2], pts[3], 0.5);
    }
    if pts.len() < 2 {
        return pts.first().copied().unwrap_or((0.0, 0.0));
    }
    // Choose midpoint of the longest segment that doesn't sit inside an obstacle
    let mut best = ((pts[0].0 + pts[1].0) * 0.5, (pts[0].1 + pts[1].1) * 0.5);
    let mut best_len = -1.0f32;
    for w in pts.windows(2) {
        let len = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        let mid = ((w[0].0 + w[1].0) * 0.5, (w[0].1 + w[1].1) * 0.5);
        let clear = !obstacles.iter().any(|(_, r)| {
            mid.0 >= r.x && mid.0 <= r.right() && mid.1 >= r.y && mid.1 <= r.bottom()
        });
        let score = if clear { len + 1000.0 } else { len };
        if score > best_len {
            best_len = score;
            best = mid;
        }
    }
    best
}
