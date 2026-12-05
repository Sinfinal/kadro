//! Deterministic hand-drawn "Sketch / Excalidraw" path generator.
//! Seeded strictly from node IDs so renders are 100% reproducible across runs.

use kadro_layout::Rect;

pub struct Rng(u64);

impl Rng {
    pub fn from_seed(seed: &str) -> Self {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in seed.as_bytes() {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        Self(h | 1)
    }

    pub fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        ((x >> 40) as f32) / ((1u32 << 24) as f32)
    }

    pub fn jitter(&mut self, amp: f32) -> f32 {
        (self.next_f32() * 2.0 - 1.0) * amp
    }
}

/// Generate a subtle double-pass wobbly SVG path for a rounded rectangle.
pub fn sketch_rect_path(r: Rect, radius: f32, seed: &str) -> (String, String) {
    let mut rng = Rng::from_seed(seed);
    let pass1 = build_wobbly_box(r, radius, &mut rng, 1.35);
    let pass2 = build_wobbly_box(r, radius, &mut rng, 1.65);
    (pass1, pass2)
}

fn build_wobbly_box(r: Rect, radius: f32, rng: &mut Rng, amp: f32) -> String {
    let rad = radius.min(r.w * 0.25).min(r.h * 0.25).max(2.0);
    let x0 = r.x + rng.jitter(amp * 0.6);
    let y0 = r.y + rng.jitter(amp * 0.6);
    let x1 = r.right() + rng.jitter(amp * 0.6);
    let y1 = r.bottom() + rng.jitter(amp * 0.6);
    let mx = (x0 + x1) * 0.5;
    let my = (y0 + y1) * 0.5;

    format!(
        "M {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1}",
        x0 + rad,
        y0,
        mx + rng.jitter(amp),
        y0 + rng.jitter(amp),
        x1 - rad,
        y0 + rng.jitter(amp * 0.4),
        x1,
        y0,
        x1 + rng.jitter(amp * 0.4),
        y0 + rad,
        x1 + rng.jitter(amp),
        my + rng.jitter(amp),
        x1 + rng.jitter(amp * 0.4),
        y1 - rad,
        x1,
        y1,
        x1 - rad,
        y1 + rng.jitter(amp * 0.4),
        mx + rng.jitter(amp),
        y1 + rng.jitter(amp),
        x0 + rad,
        y1 + rng.jitter(amp * 0.4),
        x0,
        y1,
        x0 + rng.jitter(amp * 0.4),
        y1 - rad,
        x0 + rng.jitter(amp),
        my + rng.jitter(amp),
        x0 + rng.jitter(amp * 0.4),
        y0 + rad,
        x0,
        y0,
        x0 + rad,
        y0 + rng.jitter(amp * 0.3),
    )
}

/// Generate a hand-drawn organic line/curve between points.
pub fn sketch_polyline(pts: &[(f32, f32)], seed: &str) -> String {
    if pts.len() < 2 {
        return String::new();
    }
    let mut rng = Rng::from_seed(seed);
    let mut d = format!("M {:.1} {:.1}", pts[0].0, pts[0].1);
    for w in pts.windows(2) {
        let mx = (w[0].0 + w[1].0) * 0.5 + rng.jitter(2.2);
        let my = (w[0].1 + w[1].1) * 0.5 + rng.jitter(2.2);
        d.push_str(&format!(
            " Q {:.1} {:.1} {:.1} {:.1}",
            mx, my, w[1].0, w[1].1
        ));
    }
    d
}
