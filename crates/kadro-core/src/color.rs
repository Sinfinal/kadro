use serde::{Deserialize, Serialize};
use std::fmt;

/// Straight-alpha RGBA color in sRGB space (`0..=255` per channel).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Default for Color {
    fn default() -> Self {
        Self::TRANSPARENT
    }
}

impl Color {
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const WHITE: Self = Self::rgb(255, 255, 255);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let s = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
        match s.len() {
            3 => {
                let r = u8::from_str_radix(&s[0..1], 16).ok()? * 17;
                let g = u8::from_str_radix(&s[1..2], 16).ok()? * 17;
                let b = u8::from_str_radix(&s[2..3], 16).ok()? * 17;
                Some(Self::rgb(r, g, b))
            }
            4 => {
                let r = u8::from_str_radix(&s[0..1], 16).ok()? * 17;
                let g = u8::from_str_radix(&s[1..2], 16).ok()? * 17;
                let b = u8::from_str_radix(&s[2..3], 16).ok()? * 17;
                let a = u8::from_str_radix(&s[3..4], 16).ok()? * 17;
                Some(Self::rgba(r, g, b, a))
            }
            6 => {
                let r = u8::from_str_radix(&s[0..2], 16).ok()?;
                let g = u8::from_str_radix(&s[2..4], 16).ok()?;
                let b = u8::from_str_radix(&s[4..6], 16).ok()?;
                Some(Self::rgb(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&s[0..2], 16).ok()?;
                let g = u8::from_str_radix(&s[2..4], 16).ok()?;
                let b = u8::from_str_radix(&s[4..6], 16).ok()?;
                let a = u8::from_str_radix(&s[6..8], 16).ok()?;
                Some(Self::rgba(r, g, b, a))
            }
            _ => None,
        }
    }

    pub fn parse(input: &str) -> Option<Self> {
        let s = input.trim();
        if s.starts_with('#') {
            return Self::from_hex(s);
        }
        let lower = s.to_ascii_lowercase();
        if let Some(c) = Self::from_named(&lower) {
            return Some(c);
        }
        if let Some(inner) = lower.strip_prefix("rgb(").and_then(|v| v.strip_suffix(')')) {
            let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
            if parts.len() == 3 {
                let r = parts[0].parse::<f32>().ok()?.clamp(0.0, 255.0) as u8;
                let g = parts[1].parse::<f32>().ok()?.clamp(0.0, 255.0) as u8;
                let b = parts[2].parse::<f32>().ok()?.clamp(0.0, 255.0) as u8;
                return Some(Self::rgb(r, g, b));
            }
        }
        if let Some(inner) = lower
            .strip_prefix("rgba(")
            .and_then(|v| v.strip_suffix(')'))
        {
            let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
            if parts.len() == 4 {
                let r = parts[0].parse::<f32>().ok()?.clamp(0.0, 255.0) as u8;
                let g = parts[1].parse::<f32>().ok()?.clamp(0.0, 255.0) as u8;
                let b = parts[2].parse::<f32>().ok()?.clamp(0.0, 255.0) as u8;
                let a_f = parts[3].parse::<f32>().ok()?;
                let a = if a_f <= 1.0 {
                    (a_f.clamp(0.0, 1.0) * 255.0).round() as u8
                } else {
                    a_f.clamp(0.0, 255.0).round() as u8
                };
                return Some(Self::rgba(r, g, b, a));
            }
        }
        if let Some(inner) = lower.strip_prefix("hsl(").and_then(|v| v.strip_suffix(')')) {
            let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
            if parts.len() == 3 {
                let h = parts[0].trim_end_matches("deg").parse::<f32>().ok()?;
                let s = parts[1].trim_end_matches('%').parse::<f32>().ok()? / 100.0;
                let l = parts[2].trim_end_matches('%').parse::<f32>().ok()? / 100.0;
                return Some(Self::from_hsl(h, s, l, 1.0));
            }
        }
        None
    }

    pub fn from_named(name: &str) -> Option<Self> {
        Some(match name {
            "transparent" | "none" => Self::TRANSPARENT,
            "black" => Self::BLACK,
            "white" => Self::WHITE,
            "red" => Self::rgb(239, 68, 68),
            "orange" => Self::rgb(249, 115, 22),
            "amber" => Self::rgb(245, 158, 11),
            "yellow" => Self::rgb(234, 179, 8),
            "lime" => Self::rgb(132, 204, 22),
            "green" => Self::rgb(34, 197, 94),
            "emerald" => Self::rgb(16, 185, 129),
            "teal" => Self::rgb(20, 184, 166),
            "cyan" => Self::rgb(6, 182, 212),
            "sky" => Self::rgb(14, 165, 233),
            "blue" => Self::rgb(59, 130, 246),
            "indigo" => Self::rgb(99, 102, 241),
            "violet" => Self::rgb(139, 92, 246),
            "purple" => Self::rgb(168, 85, 247),
            "fuchsia" => Self::rgb(217, 70, 239),
            "pink" => Self::rgb(236, 72, 153),
            "rose" => Self::rgb(244, 63, 94),
            "slate" => Self::rgb(100, 116, 139),
            "gray" | "grey" => Self::rgb(107, 114, 128),
            "zinc" => Self::rgb(113, 113, 122),
            "neutral" => Self::rgb(115, 115, 115),
            "stone" => Self::rgb(120, 113, 108),
            _ => return None,
        })
    }

    pub fn alpha_f32(&self) -> f32 {
        self.a as f32 / 255.0
    }

    pub fn with_alpha(self, alpha: f32) -> Self {
        Self {
            a: (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
            ..self
        }
    }

    /// Composite `self` (foreground) over `bg` (background) using Porter-Duff source-over.
    pub fn over(self, bg: Self) -> Self {
        let sa = self.alpha_f32();
        let da = bg.alpha_f32();
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 1e-6 {
            return Self::TRANSPARENT;
        }
        let blend = |sc: u8, dc: u8| -> u8 {
            let v = (sc as f32 * sa + dc as f32 * da * (1.0 - sa)) / out_a;
            v.round().clamp(0.0, 255.0) as u8
        };
        Self::rgba(
            blend(self.r, bg.r),
            blend(self.g, bg.g),
            blend(self.b, bg.b),
            (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
        )
    }

    /// Linearly interpolate between `self` and `other` (`t` in `0.0..=1.0`).
    pub fn mix(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let lerp = |a: u8, b: u8| -> u8 {
            (a as f32 + (b as f32 - a as f32) * t)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Self::rgba(
            lerp(self.r, other.r),
            lerp(self.g, other.g),
            lerp(self.b, other.b),
            lerp(self.a, other.a),
        )
    }

    pub fn to_hsl(self) -> (f32, f32, f32) {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) * 0.5;
        if (max - min).abs() < 1e-6 {
            return (0.0, 0.0, l);
        }
        let d = max - min;
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        let mut h = if (max - r).abs() < 1e-6 {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if (max - g).abs() < 1e-6 {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        h *= 60.0;
        (h, s, l)
    }

    pub fn from_hsl(h: f32, s: f32, l: f32, alpha: f32) -> Self {
        let h = ((h % 360.0) + 360.0) % 360.0;
        let s = s.clamp(0.0, 1.0);
        let l = l.clamp(0.0, 1.0);
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = l - c / 2.0;
        let (r1, g1, b1) = match h {
            h if h < 60.0 => (c, x, 0.0),
            h if h < 120.0 => (x, c, 0.0),
            h if h < 180.0 => (0.0, c, x),
            h if h < 240.0 => (0.0, x, c),
            h if h < 300.0 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        Self::rgba(
            ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
        )
    }

    pub fn lighten(self, amount: f32) -> Self {
        let (h, s, l) = self.to_hsl();
        Self::from_hsl(h, s, (l + amount).clamp(0.0, 1.0), self.alpha_f32())
    }

    pub fn darken(self, amount: f32) -> Self {
        let (h, s, l) = self.to_hsl();
        Self::from_hsl(h, s, (l - amount).clamp(0.0, 1.0), self.alpha_f32())
    }

    /// WCAG 2.1 relative luminance (`0.0` black .. `1.0` white).
    pub fn relative_luminance(self) -> f64 {
        fn channel(c: u8) -> f64 {
            let v = c as f64 / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }

    /// WCAG 2.1 contrast ratio (`1.0` .. `21.0`).
    pub fn contrast_ratio(self, bg: Self) -> f64 {
        let fg = if self.a < 255 { self.over(bg) } else { self };
        let l1 = fg.relative_luminance();
        let l2 = bg.relative_luminance();
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    /// Pick crisp dark or light readable text color over `self`.
    pub fn contrast_text(self) -> Self {
        let white = Self::rgb(248, 250, 252);
        let dark = Self::rgb(15, 23, 42);
        if white.contrast_ratio(self) >= dark.contrast_ratio(self) {
            white
        } else {
            dark
        }
    }

    /// Deterministically adjust foreground lightness (preserving hue) until `contrast_ratio(fg, bg) >= min_ratio`.
    pub fn ensure_contrast(self, bg: Self, min_ratio: f64) -> Self {
        if self.contrast_ratio(bg) >= min_ratio {
            return self;
        }
        let (h, s, l) = self.to_hsl();
        let alpha = self.alpha_f32().max(0.95);
        let bg_lum = bg.relative_luminance();
        let go_lighter = bg_lum < 0.35;

        let mut lo = if go_lighter { l } else { 0.0 };
        let mut hi = if go_lighter { 1.0 } else { l };
        let mut best = if go_lighter {
            Self::rgb(248, 250, 252)
        } else {
            Self::rgb(15, 23, 42)
        };

        for _ in 0..20 {
            let mid = (lo + hi) * 0.5;
            let cand = Self::from_hsl(h, s, mid, alpha);
            if cand.contrast_ratio(bg) >= min_ratio {
                best = cand;
                if go_lighter {
                    hi = mid;
                } else {
                    lo = mid;
                }
            } else if go_lighter {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        if best.contrast_ratio(bg) >= min_ratio {
            best
        } else {
            bg.contrast_text()
        }
    }

    pub fn to_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }

    pub fn to_css(self) -> String {
        if self.a == 255 {
            self.to_hex()
        } else {
            format!(
                "rgba({}, {}, {}, {:.3})",
                self.r,
                self.g,
                self.b,
                self.alpha_f32()
            )
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_and_rgb() {
        assert_eq!(Color::parse("#6366f1"), Some(Color::rgb(99, 102, 241)));
        assert_eq!(Color::parse("#fff"), Some(Color::WHITE));
        assert_eq!(
            Color::parse("rgba(16, 185, 129, 0.5)"),
            Some(Color::rgba(16, 185, 129, 128))
        );
        assert_eq!(Color::parse("indigo"), Some(Color::rgb(99, 102, 241)));
    }

    #[test]
    fn wcag_contrast_and_auto_fix() {
        assert!((Color::WHITE.contrast_ratio(Color::BLACK) - 21.0).abs() < 0.01);
        let bg = Color::rgb(15, 23, 42);
        let low_fg = Color::rgb(51, 65, 85);
        assert!(low_fg.contrast_ratio(bg) < 4.5);
        let fixed = low_fg.ensure_contrast(bg, 4.5);
        assert!(fixed.contrast_ratio(bg) >= 4.5);
    }
}
