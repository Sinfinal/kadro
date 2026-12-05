use crate::charts::{escape_xml, render_chart_svg};
use crate::highlight::{highlight_line, token_color};
use crate::sketch::{sketch_polyline, sketch_rect_path};
use base64::Engine;
use kadro_core::*;
use kadro_layout::{
    LayoutArtboard, LayoutNode, Rect, RoutedConnector, css_font_family, measure_line_width,
    wrap_text,
};
use kadro_lint::{LintIssue, Severity};
use std::f32::consts::PI;

#[derive(Debug, Clone, Default)]
pub struct SvgOptions {
    pub debug_bounds: bool,
    pub lint_overlay: Vec<LintIssue>,
    /// Emit W3C ARIA `<title>`/`<desc>` accessibility tags, pure-CSS hover states,
    /// and native per-element `<title>` hover tooltips (zero JS, strict SVG 1.1).
    pub interactive: bool,
}

struct SvgEmitter<'a> {
    theme: &'a Theme,
    sketch: bool,
    interactive: bool,
    defs: String,
    body: String,
    def_counter: usize,
}

impl<'a> SvgEmitter<'a> {
    fn new(theme: &'a Theme, sketch: bool, interactive: bool) -> Self {
        Self {
            theme,
            sketch,
            interactive,
            defs: String::new(),
            body: String::new(),
            def_counter: 0,
        }
    }

    fn next_def_id(&mut self, prefix: &str) -> String {
        self.def_counter += 1;
        format!("{prefix}_{}", self.def_counter)
    }

    /// Convert a `Paint` into an SVG `fill="..."` (+ optional `fill-opacity="..."`) attribute string.
    /// Always uses strict SVG 1.1 hex + opacity so `usvg`, `svg2pdf`, browsers, and Figma match 100%.
    fn paint_fill_attrs(&mut self, paint: &Paint) -> String {
        match paint {
            Paint::None => r#"fill="none""#.to_string(),
            Paint::Solid { color } => color_attrs("fill", *color),
            Paint::LinearGradient { angle, stops } => {
                let id = self.next_def_id("lg");
                let rad = (*angle - 90.0).to_radians();
                let x1 = 50.0 - rad.cos() * 50.0;
                let y1 = 50.0 - rad.sin() * 50.0;
                let x2 = 50.0 + rad.cos() * 50.0;
                let y2 = 50.0 + rad.sin() * 50.0;
                let mut g = format!(
                    r#"<linearGradient id="{id}" x1="{x1:.1}%" y1="{y1:.1}%" x2="{x2:.1}%" y2="{y2:.1}%">"#
                );
                for st in stops {
                    g.push_str(&format!(
                        r#"<stop offset="{:.1}%" stop-color="{}" stop-opacity="{:.3}"/>"#,
                        st.offset * 100.0,
                        hex_rgb(st.color),
                        st.color.alpha_f32()
                    ));
                }
                g.push_str("</linearGradient>");
                self.defs.push_str(&g);
                format!(r#"fill="url(#{id})""#)
            }
            Paint::RadialGradient { cx, cy, r, stops } => {
                let id = self.next_def_id("rg");
                let mut g = format!(
                    r#"<radialGradient id="{id}" cx="{:.1}%" cy="{:.1}%" r="{:.1}%">"#,
                    cx * 100.0,
                    cy * 100.0,
                    r * 100.0
                );
                for st in stops {
                    g.push_str(&format!(
                        r#"<stop offset="{:.1}%" stop-color="{}" stop-opacity="{:.3}"/>"#,
                        st.offset * 100.0,
                        hex_rgb(st.color),
                        st.color.alpha_f32()
                    ));
                }
                g.push_str("</radialGradient>");
                self.defs.push_str(&g);
                format!(r#"fill="url(#{id})""#)
            }
        }
    }

    /// Emit ultra-crisp, zero-Gaussian-blur 4-layer pure-vector soft elevation shadow.
    /// Renders ~100x faster in `resvg` than `<feGaussianBlur>` AND stays 100% vector in PDF!
    fn emit_soft_shadow(&mut self, r: Rect, rad: f32, sh: Shadow) {
        let base_a = sh.color.alpha_f32();
        let spread = (sh.blur * 0.35).clamp(2.0, 14.0);
        let layers: [(f32, f32, f32); 4] = [
            (0.25, 0.25, 0.34),
            (0.55, 0.55, 0.22),
            (0.85, 0.85, 0.13),
            (1.15, 1.15, 0.06),
        ];
        for (expand_f, dy_f, op_f) in layers {
            let ex = spread * expand_f;
            let op = (base_a * op_f).clamp(0.01, 0.45);
            let x = r.x + sh.dx * dy_f - ex * 0.5;
            let y = r.y + sh.dy * dy_f - ex * 0.25;
            let w = r.w + ex;
            let h = r.h + ex * 0.85;
            let rr = rad + ex * 0.35;
            self.body.push_str(&format!(
                r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{rr:.1}" fill="{}" fill-opacity="{op:.3}"/>"#,
                hex_rgb(sh.color)
            ));
        }
    }

    fn emit_backdrop(&mut self, ab: &LayoutArtboard) {
        let w = ab.width;
        let h = ab.height;
        match ab.backdrop {
            BackdropStyle::None => {}
            BackdropStyle::Dots => {
                let dot_color = if ab.theme.dark {
                    Color::rgba(255, 255, 255, 26)
                } else {
                    Color::rgba(15, 23, 42, 22)
                };
                self.defs.push_str(&format!(
                    r#"<pattern id="bg_dots" width="24" height="24" patternUnits="userSpaceOnUse"><circle cx="2" cy="2" r="1.2" {}/></pattern>"#,
                    color_attrs("fill", dot_color)
                ));
                self.body.push_str(&format!(
                    r#"<rect width="{w:.1}" height="{h:.1}" fill="url(#bg_dots)"/>"#
                ));
            }
            BackdropStyle::Grid => {
                let line_color = if ab.theme.dark {
                    Color::rgba(255, 255, 255, 16)
                } else {
                    Color::rgba(15, 23, 42, 16)
                };
                self.defs.push_str(&format!(
                    r#"<pattern id="bg_grid" width="32" height="32" patternUnits="userSpaceOnUse"><path d="M 32 0 L 0 0 0 32" fill="none" {} stroke-width="1"/></pattern>"#,
                    color_attrs("stroke", line_color)
                ));
                self.body.push_str(&format!(
                    r#"<rect width="{w:.1}" height="{h:.1}" fill="url(#bg_grid)"/>"#
                ));
            }
            BackdropStyle::Blueprint => {
                let minor = Color::rgba(56, 189, 248, 22);
                let major = Color::rgba(56, 189, 248, 48);
                self.defs.push_str(&format!(
                    r#"<pattern id="bp_minor" width="20" height="20" patternUnits="userSpaceOnUse"><path d="M 20 0 L 0 0 0 20" fill="none" {} stroke-width="0.7"/></pattern><pattern id="bp_major" width="100" height="100" patternUnits="userSpaceOnUse"><rect width="100" height="100" fill="url(#bp_minor)"/><path d="M 100 0 L 0 0 0 100" fill="none" {} stroke-width="1.2"/></pattern>"#,
                    color_attrs("stroke", minor),
                    color_attrs("stroke", major)
                ));
                self.body.push_str(&format!(
                    r#"<rect width="{w:.1}" height="{h:.1}" fill="url(#bp_major)"/>"#
                ));
            }
            BackdropStyle::Cross => {
                let c = if ab.theme.dark {
                    Color::rgba(255, 255, 255, 26)
                } else {
                    Color::rgba(15, 23, 42, 24)
                };
                self.defs.push_str(&format!(
                    r#"<pattern id="bg_cross" width="28" height="28" patternUnits="userSpaceOnUse"><path d="M12 14h4M14 12v4" fill="none" {} stroke-width="1"/></pattern>"#,
                    color_attrs("stroke", c)
                ));
                self.body.push_str(&format!(
                    r#"<rect width="{w:.1}" height="{h:.1}" fill="url(#bg_cross)"/>"#
                ));
            }
            BackdropStyle::RadialGlow => {
                let c1 = ab.theme.accent;
                let c2 = ab.theme.accent_alt;
                self.defs.push_str(&format!(
                    r#"<radialGradient id="glow_a" cx="20%" cy="15%" r="55%"><stop offset="0%" stop-color="{}" stop-opacity="0.22"/><stop offset="100%" stop-color="{}" stop-opacity="0"/></radialGradient><radialGradient id="glow_b" cx="85%" cy="85%" r="50%"><stop offset="0%" stop-color="{}" stop-opacity="0.18"/><stop offset="100%" stop-color="{}" stop-opacity="0"/></radialGradient>"#,
                    hex_rgb(c1), hex_rgb(c1), hex_rgb(c2), hex_rgb(c2)
                ));
                self.body.push_str(&format!(
                    r#"<rect width="{w:.1}" height="{h:.1}" fill="url(#glow_a)"/><rect width="{w:.1}" height="{h:.1}" fill="url(#glow_b)"/>"#
                ));
            }
            BackdropStyle::Paper => {
                let c = Color::rgba(120, 113, 108, 16);
                self.defs.push_str(&format!(
                    r#"<pattern id="bg_paper" width="16" height="16" patternUnits="userSpaceOnUse"><circle cx="4" cy="4" r="0.8" {}/></pattern>"#,
                    color_attrs("fill", c)
                ));
                self.body.push_str(&format!(
                    r#"<rect width="{w:.1}" height="{h:.1}" fill="url(#bg_paper)"/>"#
                ));
            }
        }
    }

    fn emit_node(&mut self, ln: &LayoutNode) {
        let r = ln.rect;
        let st = &ln.node.style;
        let node_sketch = st.sketch.unwrap_or(self.sketch);

        let mut g_attrs = format!(r#" data-id="{}""#, escape_xml(&ln.id));
        let tooltip = if self.interactive {
            interactive_node_tooltip(ln)
        } else {
            None
        };
        if tooltip.is_some() {
            g_attrs.push_str(r#" data-kadro-hover="1""#);
        }
        if (st.opacity - 1.0).abs() > 0.005 {
            g_attrs.push_str(&format!(r#" opacity="{:.3}""#, st.opacity));
        }
        if st.rotation.abs() > 0.01 {
            g_attrs.push_str(&format!(
                r#" transform="rotate({:.2} {:.1} {:.1})""#,
                st.rotation,
                r.cx(),
                r.cy()
            ));
        }
        if ln.node.layout.clip {
            let cid = self.next_def_id("clip");
            let rad = st.radius.max(0.0);
            self.defs.push_str(&format!(
                r#"<clipPath id="{cid}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}"/></clipPath>"#,
                r.x, r.y, r.w, r.h, rad
            ));
            g_attrs.push_str(&format!(r#" clip-path="url(#{cid})""#));
        }

        self.body.push_str(&format!("<g{g_attrs}>"));
        if let Some(tip) = tooltip {
            self.body
                .push_str(&format!("<title>{}</title>", escape_xml(&tip)));
        }

        match &ln.node.kind {
            NodeKind::Card => self.emit_card(ln, node_sketch),
            NodeKind::Frame
            | NodeKind::Row
            | NodeKind::Col
            | NodeKind::Grid { .. }
            | NodeKind::Stack => {
                self.emit_container_bg(ln, node_sketch);
            }
            NodeKind::Window { style, title, url } => {
                self.emit_window(ln, *style, title, url.as_deref());
            }
            NodeKind::Divider { vertical } => {
                let c = st.stroke.unwrap_or(self.theme.border);
                let sw = if st.stroke_width > 0.0 {
                    st.stroke_width
                } else {
                    1.0
                };
                if *vertical {
                    self.body.push_str(&format!(
                        r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" {} stroke-width="{sw:.1}"/>"#,
                        r.cx(), r.y, r.cx(), r.bottom(), color_attrs("stroke", c)
                    ));
                } else {
                    self.body.push_str(&format!(
                        r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" {} stroke-width="{sw:.1}"/>"#,
                        r.x, r.cy(), r.right(), r.cy(), color_attrs("stroke", c)
                    ));
                }
            }
            NodeKind::Spacer => {}
            NodeKind::Text { typo, .. } => self.emit_text(ln, typo),
            NodeKind::Badge {
                label,
                icon,
                color,
                size,
            } => self.emit_badge(ln, label, icon.as_deref(), *color, *size),
            NodeKind::Kbd { keys } => self.emit_kbd(ln, keys),
            NodeKind::Icon {
                name,
                color,
                size,
                stroke_width,
            } => self.emit_icon(
                r,
                name,
                color.unwrap_or(self.theme.accent),
                *size,
                *stroke_width,
            ),
            NodeKind::Avatar {
                initials,
                color,
                status,
                ..
            } => self.emit_avatar(r, initials, color.unwrap_or(self.theme.accent), *status),
            NodeKind::Progress {
                value,
                max,
                label,
                color,
                ring,
            } => self.emit_progress(
                r,
                *value,
                *max,
                label.as_deref(),
                color.unwrap_or(self.theme.accent),
                *ring,
            ),
            NodeKind::Code {
                language,
                code,
                title,
                line_numbers,
                highlight_lines,
                font_size,
            } => self.emit_code(
                r,
                language,
                code,
                title.as_deref(),
                *line_numbers,
                highlight_lines,
                *font_size,
            ),
            NodeKind::Table {
                headers,
                rows,
                zebra,
                compact,
            } => self.emit_table(r, headers, rows, *zebra, *compact),
            NodeKind::Chart(spec) => {
                let prefix = self.next_def_id("ch");
                let svg = render_chart_svg(spec, r, self.theme, &prefix, &mut self.defs);
                self.body.push_str(&svg);
            }
            NodeKind::Shape(shape) => self.emit_shape(ln, shape, node_sketch),
            NodeKind::Image { src, fit } => self.emit_image(ln, src, *fit),
            NodeKind::Qr {
                data,
                size,
                fg,
                bg,
                label,
            } => self.emit_qr(ln, data, *size, *fg, *bg, label.as_deref()),
            NodeKind::Callout {
                variant,
                title,
                icon,
                color,
            } => self.emit_callout(ln, *variant, title.as_deref(), icon.as_deref(), *color),
            NodeKind::Timeline { items, horizontal } => self.emit_timeline(r, items, *horizontal),
            NodeKind::Tree {
                title,
                items,
                font_size,
            } => self.emit_tree(r, title.as_deref(), items, *font_size),
            NodeKind::Stat {
                label,
                value,
                delta,
                trend,
                color,
                icon,
            } => self.emit_stat(
                ln,
                label,
                value,
                delta.as_deref(),
                trend,
                *color,
                icon.as_deref(),
            ),
            NodeKind::Quote {
                text,
                author,
                role,
                avatar,
                color,
            } => self.emit_quote(
                ln,
                text,
                author.as_deref(),
                role.as_deref(),
                avatar.as_deref(),
                *color,
            ),
            NodeKind::Steps {
                items,
                active,
                horizontal,
                color,
            } => self.emit_steps(r, items, *active, *horizontal, *color),
            NodeKind::Kanban { columns } => self.emit_kanban(r, columns),
        }

        for child in &ln.children {
            self.emit_node(child);
        }

        self.body.push_str("</g>");
    }

    fn emit_card(&mut self, ln: &LayoutNode, sketch: bool) {
        let r = ln.rect;
        let st = &ln.node.style;
        let rad = if st.radius > 0.0 {
            st.radius
        } else {
            self.theme.default_radius
        };
        let fill = if st.fill.is_none() {
            Paint::solid(self.theme.surface)
        } else {
            st.fill.clone()
        };
        let stroke = st.stroke.unwrap_or(self.theme.border);
        let sw = if st.stroke_width > 0.0 {
            st.stroke_width
        } else if sketch {
            1.8
        } else {
            1.1
        };

        let fill_attr = self.paint_fill_attrs(&fill);
        let stroke_attr = color_attrs("stroke", stroke);
        let dash_attr = st
            .stroke_dash
            .as_deref()
            .map(|d| format!(r#" stroke-dasharray="{d}""#))
            .unwrap_or_default();

        if let Some(sh) = st.shadow {
            self.emit_soft_shadow(r, rad, sh);
        }

        if sketch {
            // Soft fill behind double hand-drawn border
            self.body.push_str(&format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}" {fill_attr}/>"#,
                r.x, r.y, r.w, r.h
            ));
            let (p1, p2) = sketch_rect_path(r, rad, &ln.id);
            self.body.push_str(&format!(
                r#"<path d="{p1}" fill="none" {stroke_attr} stroke-width="{sw:.1}" stroke-linecap="round"/>"#
            ));
            self.body.push_str(&format!(
                r#"<path d="{p2}" fill="none" {stroke_attr} stroke-width="{:.1}" stroke-linecap="round" opacity="0.55"/>"#,
                sw * 0.7
            ));
        } else {
            self.body.push_str(&format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}" {fill_attr} {stroke_attr} stroke-width="{sw:.1}"{dash_attr}/>"#,
                r.x, r.y, r.w, r.h
            ));
        }

        // Optional crisp left accent bar clipped cleanly inside card corners
        if let Some(bar_col) = st.accent_bar {
            let cid = self.next_def_id("barclip");
            self.defs.push_str(&format!(
                r#"<clipPath id="{cid}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}"/></clipPath>"#,
                r.x, r.y, r.w, r.h
            ));
            self.body.push_str(&format!(
                r#"<rect x="{:.1}" y="{:.1}" width="4" height="{:.1}" {} clip-path="url(#{cid})"/>"#,
                r.x, r.y, r.h, color_attrs("fill", bar_col)
            ));
        }
    }

    fn emit_container_bg(&mut self, ln: &LayoutNode, sketch: bool) {
        let st = &ln.node.style;
        if st.fill.is_none() && st.stroke.is_none() && st.shadow.is_none() {
            return;
        }
        let r = ln.rect;
        let rad = st.radius;
        let fill_attr = self.paint_fill_attrs(&st.fill);
        let stroke_attr = st
            .stroke
            .map(|c| {
                let sw = if st.stroke_width > 0.0 {
                    st.stroke_width
                } else {
                    1.0
                };
                format!(r#" {} stroke-width="{sw:.1}""#, color_attrs("stroke", c))
            })
            .unwrap_or_default();
        if let Some(sh) = st.shadow {
            self.emit_soft_shadow(r, rad, sh);
        }
        if sketch && st.stroke.is_some() {
            if !st.fill.is_none() {
                self.body.push_str(&format!(
                    r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}" {fill_attr}/>"#,
                    r.x, r.y, r.w, r.h
                ));
            }
            let (p1, _) = sketch_rect_path(r, rad, &ln.id);
            self.body.push_str(&format!(
                r#"<path d="{p1}" fill="none"{stroke_attr} stroke-linecap="round"/>"#
            ));
        } else {
            self.body.push_str(&format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}" {fill_attr}{stroke_attr}/>"#,
                r.x, r.y, r.w, r.h
            ));
        }
    }

    fn emit_window(&mut self, ln: &LayoutNode, style: WindowStyle, title: &str, url: Option<&str>) {
        let r = ln.rect;
        let st = &ln.node.style;
        let bg = if st.fill.is_none() {
            Paint::solid(self.theme.code_bg)
        } else {
            st.fill.clone()
        };
        let border = st.stroke.unwrap_or(self.theme.border_strong);
        let rad = match style {
            WindowStyle::Phone => 34.0,
            _ => {
                if st.radius > 0.0 {
                    st.radius
                } else {
                    14.0
                }
            }
        };
        let sh = st.shadow.or_else(|| Shadow::preset("lg", self.theme.dark));
        if let Some(s) = sh {
            self.emit_soft_shadow(r, rad, s);
        }
        let fill_attr = self.paint_fill_attrs(&bg);

        // Outer frame
        let bezel_w = if style == WindowStyle::Phone {
            4.0
        } else {
            1.2
        };
        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}" {fill_attr} {} stroke-width="{bezel_w:.1}"/>"#,
            r.x, r.y, r.w, r.h, color_attrs("stroke", border)
        ));

        match style {
            WindowStyle::Mac | WindowStyle::Terminal => {
                // Header strip
                let hdr_h = 38.0;
                let hdr_bg = self.theme.surface;
                let cid = self.next_def_id("wclip");
                self.defs.push_str(&format!(
                    r#"<clipPath id="{cid}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}"/></clipPath>"#,
                    r.x, r.y, r.w, r.h
                ));
                self.body.push_str(&format!(
                    r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{hdr_h:.1}" {} clip-path="url(#{cid})"/>"#,
                    r.x, r.y, r.w, color_attrs("fill", hdr_bg)
                ));
                self.body.push_str(&format!(
                    r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" {} stroke-width="1"/>"#,
                    r.x,
                    r.y + hdr_h,
                    r.right(),
                    r.y + hdr_h,
                    color_attrs("stroke", self.theme.border)
                ));
                // Traffic lights
                let cy = r.y + hdr_h * 0.5;
                for (i, c) in [
                    Color::rgb(255, 95, 86),
                    Color::rgb(255, 189, 46),
                    Color::rgb(39, 201, 63),
                ]
                .iter()
                .enumerate()
                {
                    self.body.push_str(&format!(
                        r#"<circle cx="{:.1}" cy="{cy:.1}" r="5.5" {}/>"#,
                        r.x + 20.0 + i as f32 * 18.0,
                        color_attrs("fill", *c)
                    ));
                }
                if !title.is_empty() {
                    self.body.push_str(&format!(
                        r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="12" font-weight="500" {}>{}</text>"#,
                        r.cx(),
                        cy + 4.0,
                        css_font_family(FontFamily::Mono),
                        color_attrs("fill", self.theme.text_muted),
                        escape_xml(title)
                    ));
                }
            }
            WindowStyle::Browser => {
                let hdr_h = 48.0;
                let cy = r.y + hdr_h * 0.5;
                self.body.push_str(&format!(
                    r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" {} stroke-width="1"/>"#,
                    r.x,
                    r.y + hdr_h,
                    r.right(),
                    r.y + hdr_h,
                    color_attrs("stroke", self.theme.border)
                ));
                for (i, c) in [
                    Color::rgb(255, 95, 86),
                    Color::rgb(255, 189, 46),
                    Color::rgb(39, 201, 63),
                ]
                .iter()
                .enumerate()
                {
                    self.body.push_str(&format!(
                        r#"<circle cx="{:.1}" cy="{cy:.1}" r="5" {}/>"#,
                        r.x + 18.0 + i as f32 * 16.0,
                        color_attrs("fill", *c)
                    ));
                }
                let bar_w = (r.w - 150.0).max(120.0);
                let bar_x = r.cx() - bar_w * 0.5;
                self.body.push_str(&format!(
                    r#"<rect x="{bar_x:.1}" y="{:.1}" width="{bar_w:.1}" height="26" rx="8" {} {} stroke-width="1"/>"#,
                    cy - 13.0,
                    color_attrs("fill", self.theme.surface_alt),
                    color_attrs("stroke", self.theme.border)
                ));
                let addr = url.unwrap_or(if title.is_empty() {
                    "https://kadro.dev"
                } else {
                    title
                });
                self.body.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="11.5" {}>{}</text>"#,
                    r.cx(),
                    cy + 4.0,
                    css_font_family(FontFamily::Mono),
                    color_attrs("fill", self.theme.text_secondary),
                    escape_xml(addr)
                ));
            }
            WindowStyle::Phone => {
                // Dynamic Island notch
                let notch_w = 88.0;
                self.body.push_str(&format!(
                    r#"<rect x="{:.1}" y="{:.1}" width="{notch_w:.1}" height="22" rx="11" {}/>"#,
                    r.cx() - notch_w * 0.5,
                    r.y + 10.0,
                    color_attrs("fill", Color::BLACK)
                ));
                if !title.is_empty() {
                    self.body.push_str(&format!(
                        r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="12" font-weight="600" {}>{}</text>"#,
                        r.x + 24.0,
                        r.y + 25.0,
                        css_font_family(FontFamily::Sans),
                        color_attrs("fill", self.theme.text_primary),
                        escape_xml(title)
                    ));
                }
                // Home indicator
                let ind_w = 110.0;
                self.body.push_str(&format!(
                    r#"<rect x="{:.1}" y="{:.1}" width="{ind_w:.1}" height="4" rx="2" {}/>"#,
                    r.cx() - ind_w * 0.5,
                    r.bottom() - 12.0,
                    color_attrs("fill", self.theme.text_muted.with_alpha(0.6))
                ));
            }
        }
    }

    fn emit_text(&mut self, ln: &LayoutNode, typo: &Typography) {
        let r = ln.rect;
        let color = typo.color.unwrap_or(self.theme.text_primary);
        let anchor = match typo.align {
            TextAlign::Left => "start",
            TextAlign::Center => "middle",
            TextAlign::Right => "end",
        };
        let tx = match typo.align {
            TextAlign::Left => r.x,
            TextAlign::Center => r.cx(),
            TextAlign::Right => r.right(),
        };
        let lh = (typo.size * typo.line_height).max(typo.size * 1.1);
        let style_attr = if typo.italic {
            r#" font-style="italic""#
        } else {
            ""
        };
        let deco_attr = if typo.underline {
            r#" text-decoration="underline""#
        } else if typo.strikethrough {
            r#" text-decoration="line-through""#
        } else {
            ""
        };
        let ls_attr = if typo.letter_spacing.abs() > 0.01 {
            format!(r#" letter-spacing="{:.2}""#, typo.letter_spacing)
        } else {
            String::new()
        };

        for (i, line) in ln.wrapped_lines.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            let baseline_y = r.y + typo.size * 0.84 + i as f32 * lh;
            self.body.push_str(&format!(
                r#"<text x="{tx:.1}" y="{baseline_y:.1}" text-anchor="{anchor}" font-family="{}" font-size="{:.1}" font-weight="{}" {}{style_attr}{deco_attr}{ls_attr}>{}</text>"#,
                css_font_family(typo.family),
                typo.size,
                typo.weight,
                color_attrs("fill", color),
                escape_xml(line)
            ));
        }
    }

    fn emit_badge(
        &mut self,
        ln: &LayoutNode,
        label: &str,
        icon: Option<&str>,
        color: Option<Color>,
        size: f32,
    ) {
        let r = ln.rect;
        let st = &ln.node.style;
        let fs = if size > 0.0 { size } else { 12.0 };
        let fg = color.unwrap_or(self.theme.accent);
        let fill = if st.fill.is_none() {
            Paint::solid(fg.with_alpha(0.16))
        } else {
            st.fill.clone()
        };
        let rad = if st.radius > 0.0 {
            st.radius
        } else {
            r.h * 0.5
        };
        let fill_attr = self.paint_fill_attrs(&fill);
        let border_col = st.stroke.unwrap_or_else(|| fg.with_alpha(0.35));
        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}" {fill_attr} {} stroke-width="1"/>"#,
            r.x, r.y, r.w, r.h, color_attrs("stroke", border_col)
        ));

        let text_w = measure_line_width(label, fs, FontFamily::Sans, 600, 0.0);
        let icon_sz = fs + 1.5;
        let gap = 5.0;
        let total_w = text_w + if icon.is_some() { icon_sz + gap } else { 0.0 };
        let start_x = r.cx() - total_w * 0.5;
        let mut text_x = start_x;
        if let Some(ic_name) = icon {
            let ic_rect = Rect::new(start_x, r.cy() - icon_sz * 0.5, icon_sz, icon_sz);
            self.emit_icon(ic_rect, ic_name, fg, icon_sz, 2.0);
            text_x += icon_sz + gap;
        }
        self.body.push_str(&format!(
            r#"<text x="{text_x:.1}" y="{:.1}" font-family="{}" font-size="{fs:.1}" font-weight="600" {}>{}</text>"#,
            r.cy() + fs * 0.35,
            css_font_family(FontFamily::Sans),
            color_attrs("fill", fg),
            escape_xml(label)
        ));
    }

    fn emit_kbd(&mut self, ln: &LayoutNode, keys: &str) {
        let r = ln.rect;
        // Subtle 2px keycap bottom lip
        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="6" {}/>"#,
            r.x,
            r.y + 2.0,
            r.w,
            r.h - 1.0,
            color_attrs("fill", self.theme.border_strong)
        ));
        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="6" {} {} stroke-width="1"/>"#,
            r.x, r.y, r.w, r.h - 2.0,
            color_attrs("fill", self.theme.surface_alt),
            color_attrs("stroke", self.theme.border_strong)
        ));
        self.body.push_str(&format!(
            r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="11.5" font-weight="600" {}>{}</text>"#,
            r.cx(),
            r.cy() + 3.0,
            css_font_family(FontFamily::Mono),
            color_attrs("fill", self.theme.text_primary),
            escape_xml(keys)
        ));
    }

    fn emit_icon(&mut self, r: Rect, name: &str, color: Color, size: f32, stroke_width: f32) {
        let scale = size / 24.0;
        let ox = r.cx() - size * 0.5;
        let oy = r.cy() - size * 0.5;
        let inner = find_icon(name)
            .map(|d| d.svg)
            .unwrap_or(r#"<circle cx="12" cy="12" r="9"/><path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3M12 17h.01"/>"#);
        self.body.push_str(&format!(
            r#"<g transform="translate({ox:.1},{oy:.1}) scale({scale:.4})" fill="none" {} stroke-width="{stroke_width:.2}" stroke-linecap="round" stroke-linejoin="round">{inner}</g>"#,
            color_attrs("stroke", color)
        ));
    }

    fn emit_avatar(&mut self, r: Rect, initials: &str, color: Color, status: Option<Color>) {
        let rad = r.w.min(r.h) * 0.5;
        let gid = self.next_def_id("av");
        self.defs.push_str(&format!(
            r#"<linearGradient id="{gid}" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="{}"/><stop offset="100%" stop-color="{}"/></linearGradient>"#,
            hex_rgb(color.lighten(0.08)),
            hex_rgb(color.darken(0.12))
        ));
        self.body.push_str(&format!(
            r#"<circle cx="{:.1}" cy="{:.1}" r="{rad:.1}" fill="url(#{gid})"/>"#,
            r.cx(),
            r.cy()
        ));
        let fs = (rad * 0.78).clamp(11.0, 28.0);
        let fg = color.contrast_text();
        self.body.push_str(&format!(
            r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{fs:.1}" font-weight="700" {}>{}</text>"#,
            r.cx(),
            r.cy() + fs * 0.35,
            css_font_family(FontFamily::Sans),
            color_attrs("fill", fg),
            escape_xml(initials)
        ));
        if let Some(st_col) = status {
            let sr = (rad * 0.28).clamp(4.0, 7.0);
            self.body.push_str(&format!(
                r#"<circle cx="{:.1}" cy="{:.1}" r="{sr:.1}" {} {} stroke-width="2"/>"#,
                r.cx() + rad * 0.72,
                r.cy() + rad * 0.72,
                color_attrs("fill", st_col),
                color_attrs("stroke", self.theme.canvas_bg)
            ));
        }
    }

    fn emit_progress(
        &mut self,
        r: Rect,
        value: f32,
        max: f32,
        label: Option<&str>,
        color: Color,
        ring: bool,
    ) {
        let pct = (value / max.max(1e-6)).clamp(0.0, 1.0);
        if ring {
            let rad = (r.w.min(r.h) * 0.5 - 6.0).max(12.0);
            let sw = (rad * 0.22).clamp(5.0, 12.0);
            let circ = 2.0 * PI * rad;
            let dash = circ * pct;
            self.body.push_str(&format!(
                r#"<circle cx="{:.1}" cy="{:.1}" r="{rad:.1}" fill="none" {} stroke-width="{sw:.1}"/>"#,
                r.cx(), r.cy(), color_attrs("stroke", self.theme.surface_alt)
            ));
            self.body.push_str(&format!(
                r#"<circle cx="{:.1}" cy="{:.1}" r="{rad:.1}" fill="none" {} stroke-width="{sw:.1}" stroke-linecap="round" stroke-dasharray="{dash:.2} {circ:.2}" transform="rotate(-90 {:.1} {:.1})"/>"#,
                r.cx(), r.cy(), color_attrs("stroke", color), r.cx(), r.cy()
            ));
            let txt = label
                .map(ToString::to_string)
                .unwrap_or_else(|| format!("{:.0}%", pct * 100.0));
            let fs = (rad * 0.52).clamp(11.0, 22.0);
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{fs:.1}" font-weight="700" {}>{}</text>"#,
                r.cx(), r.cy() + fs * 0.35, css_font_family(FontFamily::Mono), color_attrs("fill", self.theme.text_primary), escape_xml(&txt)
            ));
            return;
        }

        let bar_y = if let Some(lbl) = label {
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="12" font-weight="600" {}>{}</text>"#,
                r.x, r.y + 12.0, css_font_family(FontFamily::Sans), color_attrs("fill", self.theme.text_secondary), escape_xml(lbl)
            ));
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="{}" font-size="12" font-weight="600" {}>{:.0}%</text>"#,
                r.right(), r.y + 12.0, css_font_family(FontFamily::Mono), color_attrs("fill", color), pct * 100.0
            ));
            r.y + 20.0
        } else {
            r.y
        };
        let bar_h = (r.bottom() - bar_y).clamp(6.0, 12.0);
        let fill_w = (r.w * pct).max(if pct > 0.0 { bar_h } else { 0.0 });
        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{bar_y:.1}" width="{:.1}" height="{bar_h:.1}" rx="{:.1}" {}/>"#,
            r.x,
            r.w,
            bar_h * 0.5,
            color_attrs("fill", self.theme.surface_alt)
        ));
        if fill_w > 0.0 {
            self.body.push_str(&format!(
                r#"<rect x="{:.1}" y="{bar_y:.1}" width="{fill_w:.1}" height="{bar_h:.1}" rx="{:.1}" {}/>"#,
                r.x, bar_h * 0.5, color_attrs("fill", color)
            ));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_code(
        &mut self,
        r: Rect,
        language: &str,
        code: &str,
        title: Option<&str>,
        line_numbers: bool,
        highlight_lines: &[usize],
        font_size: f32,
    ) {
        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="10" {} {} stroke-width="1"/>"#,
            r.x, r.y, r.w, r.h,
            color_attrs("fill", self.theme.code_bg),
            color_attrs("stroke", self.theme.border)
        ));

        let mut top_y = r.y + 14.0;
        if let Some(t) = title {
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="11.5" font-weight="600" {}>{}</text>"#,
                r.x + 14.0, r.y + 19.0, css_font_family(FontFamily::Mono), color_attrs("fill", self.theme.text_muted), escape_xml(t)
            ));
            self.body.push_str(&format!(
                r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" {} stroke-width="1"/>"#,
                r.x,
                r.y + 28.0,
                r.right(),
                r.y + 28.0,
                color_attrs("stroke", self.theme.border)
            ));
            top_y = r.y + 40.0;
        }

        let lh = (font_size * 1.55).ceil();
        let gutter_w = if line_numbers { 38.0 } else { 0.0 };
        let code_x = r.x + 16.0 + gutter_w;

        let cid = self.next_def_id("codeclip");
        self.defs.push_str(&format!(
            r#"<clipPath id="{cid}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="10"/></clipPath>"#,
            r.x, r.y, r.w, r.h
        ));
        self.body
            .push_str(&format!(r#"<g clip-path="url(#{cid})">"#));

        for (idx, raw_line) in code.lines().enumerate() {
            let line_no = idx + 1;
            let row_y = top_y + idx as f32 * lh;
            let baseline = row_y + font_size * 0.92;

            if highlight_lines.contains(&line_no) {
                self.body.push_str(&format!(
                    r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{lh:.1}" {}/>"#,
                    r.x + 1.0,
                    row_y - 1.0,
                    r.w - 2.0,
                    color_attrs("fill", self.theme.accent.with_alpha(0.16))
                ));
                self.body.push_str(&format!(
                    r#"<rect x="{:.1}" y="{:.1}" width="3" height="{lh:.1}" {}/>"#,
                    r.x + 1.0,
                    row_y - 1.0,
                    color_attrs("fill", self.theme.accent)
                ));
            }

            if line_numbers {
                self.body.push_str(&format!(
                    r#"<text x="{:.1}" y="{baseline:.1}" text-anchor="end" font-family="{}" font-size="{:.1}" {}>{line_no}</text>"#,
                    r.x + 10.0 + gutter_w - 10.0,
                    css_font_family(FontFamily::Mono),
                    font_size * 0.88,
                    color_attrs("fill", self.theme.text_muted.with_alpha(0.6))
                ));
            }

            let spans = highlight_line(raw_line, language);
            let mut line_svg = format!(
                r#"<text x="{code_x:.1}" y="{baseline:.1}" xml:space="preserve" font-family="{}" font-size="{font_size:.1}">"#,
                css_font_family(FontFamily::Mono)
            );
            for sp in spans {
                let col = token_color(sp.kind, self.theme);
                line_svg.push_str(&format!(
                    r#"<tspan {}>{}</tspan>"#,
                    color_attrs("fill", col),
                    escape_xml(&sp.text)
                ));
            }
            line_svg.push_str("</text>");
            self.body.push_str(&line_svg);
        }
        self.body.push_str("</g>");
    }

    fn emit_table(
        &mut self,
        r: Rect,
        headers: &[String],
        rows: &[Vec<String>],
        zebra: bool,
        compact: bool,
    ) {
        let cols = headers
            .len()
            .max(rows.iter().map(Vec::len).max().unwrap_or(1))
            .max(1);
        let row_h = if compact { 34.0 } else { 42.0 };
        let col_w = r.w / cols as f32;
        let cid = self.next_def_id("tblclip");
        self.defs.push_str(&format!(
            r#"<clipPath id="{cid}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="10"/></clipPath>"#,
            r.x, r.y, r.w, r.h
        ));

        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="10" {} {} stroke-width="1"/>"#,
            r.x, r.y, r.w, r.h,
            color_attrs("fill", self.theme.surface),
            color_attrs("stroke", self.theme.border)
        ));
        self.body
            .push_str(&format!(r#"<g clip-path="url(#{cid})">"#));

        let mut y = r.y;
        if !headers.is_empty() {
            self.body.push_str(&format!(
                r#"<rect x="{:.1}" y="{y:.1}" width="{:.1}" height="{row_h:.1}" {}/>"#,
                r.x,
                r.w,
                color_attrs("fill", self.theme.surface_alt)
            ));
            for (ci, h) in headers.iter().enumerate() {
                let x = r.x + ci as f32 * col_w + 14.0;
                self.body.push_str(&format!(
                    r#"<text x="{x:.1}" y="{:.1}" font-family="{}" font-size="12.5" font-weight="700" {}>{}</text>"#,
                    y + row_h * 0.5 + 4.5,
                    css_font_family(FontFamily::Sans),
                    color_attrs("fill", self.theme.text_primary),
                    escape_xml(h)
                ));
            }
            y += row_h;
            self.body.push_str(&format!(
                r#"<line x1="{:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" {} stroke-width="1"/>"#,
                r.x,
                r.right(),
                color_attrs("stroke", self.theme.border_strong)
            ));
        }

        for (ri, row) in rows.iter().enumerate() {
            if zebra && ri % 2 == 1 {
                self.body.push_str(&format!(
                    r#"<rect x="{:.1}" y="{y:.1}" width="{:.1}" height="{row_h:.1}" {}/>"#,
                    r.x,
                    r.w,
                    color_attrs("fill", self.theme.surface_alt.with_alpha(0.45))
                ));
            }
            for (ci, cell) in row.iter().enumerate() {
                let x = r.x + ci as f32 * col_w + 14.0;
                let is_last_col = ci + 1 == cols && cols >= 3;
                let col = if ci == 0 {
                    self.theme.text_primary
                } else if is_last_col {
                    self.theme.success
                } else {
                    self.theme.text_secondary
                };
                let fw = if ci == 0 || is_last_col { "600" } else { "400" };
                self.body.push_str(&format!(
                    r#"<text x="{x:.1}" y="{:.1}" font-family="{}" font-size="12.5" font-weight="{fw}" {}>{}</text>"#,
                    y + row_h * 0.5 + 4.5,
                    css_font_family(FontFamily::Sans),
                    color_attrs("fill", col),
                    escape_xml(cell)
                ));
            }
            y += row_h;
            if ri + 1 < rows.len() {
                self.body.push_str(&format!(
                    r#"<line x1="{:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" {} stroke-width="0.8" opacity="0.65"/>"#,
                    r.x, r.right(), color_attrs("stroke", self.theme.border)
                ));
            }
        }
        self.body.push_str("</g>");
    }

    fn emit_shape(&mut self, ln: &LayoutNode, shape: &ShapeKind, sketch: bool) {
        let r = ln.rect;
        let st = &ln.node.style;
        let fill = if st.fill.is_none() && st.stroke.is_none() {
            Paint::solid(self.theme.accent)
        } else {
            st.fill.clone()
        };
        let fill_attr = self.paint_fill_attrs(&fill);
        let stroke_attr = st
            .stroke
            .map(|c| {
                let sw = if st.stroke_width > 0.0 {
                    st.stroke_width
                } else {
                    1.5
                };
                format!(r#" {} stroke-width="{sw:.1}""#, color_attrs("stroke", c))
            })
            .unwrap_or_default();
        match shape {
            ShapeKind::Rect => {
                if sketch {
                    let (p1, _) = sketch_rect_path(r, st.radius, &ln.id);
                    self.body.push_str(&format!(
                        r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" {fill_attr}/><path d="{p1}" fill="none"{stroke_attr}/>"#,
                        r.x, r.y, r.w, r.h, st.radius
                    ));
                } else {
                    self.body.push_str(&format!(
                        r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" {fill_attr}{stroke_attr}/>"#,
                        r.x, r.y, r.w, r.h, st.radius
                    ));
                }
            }
            ShapeKind::Circle => {
                let rad = r.w.min(r.h) * 0.5;
                self.body.push_str(&format!(
                    r#"<circle cx="{:.1}" cy="{:.1}" r="{rad:.1}" {fill_attr}{stroke_attr}/>"#,
                    r.cx(),
                    r.cy()
                ));
            }
            ShapeKind::Ellipse => {
                self.body.push_str(&format!(
                    r#"<ellipse cx="{:.1}" cy="{:.1}" rx="{:.1}" ry="{:.1}" {fill_attr}{stroke_attr}/>"#,
                    r.cx(), r.cy(), r.w * 0.5, r.h * 0.5
                ));
            }
            ShapeKind::Polygon { sides } => {
                let n = (*sides).max(3);
                let rad = r.w.min(r.h) * 0.5;
                let pts: Vec<String> = (0..n)
                    .map(|i| {
                        let ang = -PI * 0.5 + 2.0 * PI * (i as f32 / n as f32);
                        format!(
                            "{:.1},{:.1}",
                            r.cx() + rad * ang.cos(),
                            r.cy() + rad * ang.sin()
                        )
                    })
                    .collect();
                self.body.push_str(&format!(
                    r#"<polygon points="{}" {fill_attr}{stroke_attr}/>"#,
                    pts.join(" ")
                ));
            }
            ShapeKind::Star {
                points,
                inner_ratio,
            } => {
                let n = (*points).max(3) * 2;
                let outer = r.w.min(r.h) * 0.5;
                let inner = outer * inner_ratio.clamp(0.15, 0.85);
                let pts: Vec<String> = (0..n)
                    .map(|i| {
                        let rad = if i % 2 == 0 { outer } else { inner };
                        let ang = -PI * 0.5 + 2.0 * PI * (i as f32 / n as f32);
                        format!(
                            "{:.1},{:.1}",
                            r.cx() + rad * ang.cos(),
                            r.cy() + rad * ang.sin()
                        )
                    })
                    .collect();
                self.body.push_str(&format!(
                    r#"<polygon points="{}" {fill_attr}{stroke_attr}/>"#,
                    pts.join(" ")
                ));
            }
            ShapeKind::Line { x1, y1, x2, y2 } => {
                let c = st.stroke.unwrap_or(self.theme.accent);
                let sw = if st.stroke_width > 0.0 {
                    st.stroke_width
                } else {
                    2.0
                };
                self.body.push_str(&format!(
                    r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" {} stroke-width="{sw:.1}" stroke-linecap="round"/>"#,
                    r.x + x1, r.y + y1, r.x + x2, r.y + y2, color_attrs("stroke", c)
                ));
            }
            ShapeKind::Path { d, viewbox } => {
                if let Some((vw, vh)) = viewbox {
                    let sx = r.w / vw.max(1.0);
                    let sy = r.h / vh.max(1.0);
                    self.body.push_str(&format!(
                        r#"<g transform="translate({:.1},{:.1}) scale({sx:.4},{sy:.4})"><path d="{}" {fill_attr}{stroke_attr}/></g>"#,
                        r.x, r.y, escape_xml(d)
                    ));
                } else {
                    self.body.push_str(&format!(
                        r#"<g transform="translate({:.1},{:.1})"><path d="{}" {fill_attr}{stroke_attr}/></g>"#,
                        r.x, r.y, escape_xml(d)
                    ));
                }
            }
        }
    }

    fn emit_image(&mut self, ln: &LayoutNode, src: &str, fit: ImageFit) {
        let r = ln.rect;
        let href = if src.starts_with("data:") {
            src.to_string()
        } else if let Ok(bytes) = std::fs::read(src) {
            let mime = if src.ends_with(".jpg") || src.ends_with(".jpeg") {
                "image/jpeg"
            } else if src.ends_with(".svg") {
                "image/svg+xml"
            } else {
                "image/png"
            };
            let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
            format!("data:{mime};base64,{b64}")
        } else {
            return;
        };
        let par = match fit {
            ImageFit::Cover => "xMidYMid slice",
            ImageFit::Contain => "xMidYMid meet",
            ImageFit::Fill => "none",
        };
        let rad = ln.node.style.radius;
        let clip_attr = if rad > 0.0 {
            let cid = self.next_def_id("imgclip");
            self.defs.push_str(&format!(
                r#"<clipPath id="{cid}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}"/></clipPath>"#,
                r.x, r.y, r.w, r.h
            ));
            format!(r#" clip-path="url(#{cid})""#)
        } else {
            String::new()
        };
        self.body.push_str(&format!(
            r#"<image x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" href="{href}" preserveAspectRatio="{par}"{clip_attr}/>"#,
            r.x, r.y, r.w, r.h
        ));
    }

    fn emit_qr(
        &mut self,
        ln: &LayoutNode,
        data: &str,
        size: f32,
        fg: Option<Color>,
        bg: Option<Color>,
        label: Option<&str>,
    ) {
        let r = ln.rect;
        let st = &ln.node.style;
        let rad = if st.radius > 0.0 { st.radius } else { 10.0 };
        let bg_col = bg.unwrap_or(Color::WHITE);
        let fg_col = fg.unwrap_or(Color::rgb(15, 23, 42));
        let border_col = st.stroke.unwrap_or(self.theme.border_strong);

        let lbl_h = if label.is_some() { 22.0 } else { 0.0 };
        let qr_box_h = (r.h - lbl_h).max(32.0);
        if let Some(sh) = st.shadow {
            self.emit_soft_shadow(Rect::new(r.x, r.y, r.w, qr_box_h), rad, sh);
        }
        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}" {} {} stroke-width="1"/>"#,
            r.x,
            r.y,
            r.w,
            qr_box_h,
            color_attrs("fill", bg_col),
            color_attrs("stroke", border_col)
        ));

        let payload = if data.is_empty() {
            "https://github.com/Sinfinal/kadro"
        } else {
            data
        };
        if let Ok(code) = qrcode::QrCode::new(payload.as_bytes()) {
            let n = code.width();
            let quiet = 2usize;
            let total_mods = (n + quiet * 2) as f32;
            let inner_side = size.min(r.w - 8.0).min(qr_box_h - 8.0).max(24.0);
            let cell = inner_side / total_mods;
            let ox = r.x + (r.w - inner_side) * 0.5;
            let oy = r.y + (qr_box_h - inner_side) * 0.5;
            let cr = (cell * 0.22).min(1.4);
            let fg_attr = color_attrs("fill", fg_col);

            // Emit compact `<g>` of dark QR modules
            self.body.push_str(&format!(r#"<g {fg_attr}>"#));
            for y in 0..n {
                for x in 0..n {
                    if code[(x, y)] == qrcode::Color::Dark {
                        let px = ox + (x + quiet) as f32 * cell;
                        let py = oy + (y + quiet) as f32 * cell;
                        self.body.push_str(&format!(
                            r#"<rect x="{px:.2}" y="{py:.2}" width="{:.2}" height="{:.2}" rx="{cr:.2}"/>"#,
                            cell + 0.08,
                            cell + 0.08
                        ));
                    }
                }
            }
            self.body.push_str("</g>");
        }

        if let Some(lbl) = label {
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="11" font-weight="600" {}>{}</text>"#,
                r.cx(),
                r.y + qr_box_h + 15.0,
                css_font_family(FontFamily::Mono),
                color_attrs("fill", self.theme.text_muted),
                escape_xml(lbl)
            ));
        }
    }

    fn emit_callout(
        &mut self,
        ln: &LayoutNode,
        kind: CalloutKind,
        title: Option<&str>,
        icon: Option<&str>,
        color: Option<Color>,
    ) {
        let r = ln.rect;
        let st = &ln.node.style;
        let accent = color.unwrap_or(match kind {
            CalloutKind::Info => self.theme.info,
            CalloutKind::Tip => self.theme.success,
            CalloutKind::Warning => self.theme.warning,
            CalloutKind::Danger => self.theme.danger,
            CalloutKind::Note => self.theme.accent,
        });
        let icon_name = icon.unwrap_or(match kind {
            CalloutKind::Info => "info",
            CalloutKind::Tip => "sparkles",
            CalloutKind::Warning => "alert-triangle",
            CalloutKind::Danger => "shield-alert",
            CalloutKind::Note => "file-text",
        });
        let rad = if st.radius > 0.0 { st.radius } else { 10.0 };
        let tint_alpha = if self.theme.dark { 0.12 } else { 0.08 };
        let fill = if st.fill.is_none() {
            Paint::solid(accent.with_alpha(tint_alpha))
        } else {
            st.fill.clone()
        };
        let fill_attr = self.paint_fill_attrs(&fill);
        let border = st.stroke.unwrap_or_else(|| accent.with_alpha(0.36));

        if let Some(sh) = st.shadow {
            self.emit_soft_shadow(r, rad, sh);
        }

        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}" {fill_attr} {} stroke-width="1.1"/>"#,
            r.x,
            r.y,
            r.w,
            r.h,
            color_attrs("stroke", border)
        ));

        let cid = self.next_def_id("coclip");
        self.defs.push_str(&format!(
            r#"<clipPath id="{cid}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}"/></clipPath>"#,
            r.x, r.y, r.w, r.h
        ));
        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="4" height="{:.1}" {} clip-path="url(#{cid})"/>"#,
            r.x,
            r.y,
            r.h,
            color_attrs("fill", accent)
        ));

        if let Some(t) = title {
            let title_col = accent.ensure_contrast(ln.effective_bg, 4.5);
            let ic_rect = Rect::new(r.x + 18.0, r.y + 13.0, 16.0, 16.0);
            self.emit_icon(ic_rect, icon_name, title_col, 16.0, 2.0);
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="13.5" font-weight="700" {}>{}</text>"#,
                r.x + 41.0,
                r.y + 25.5,
                css_font_family(FontFamily::Sans),
                color_attrs("fill", title_col),
                escape_xml(t)
            ));
        }
    }

    fn emit_timeline(&mut self, r: Rect, items: &[TimelineItem], horizontal: bool) {
        if items.is_empty() {
            return;
        }
        let n = items.len();
        if horizontal {
            let col_w = r.w / n as f32;
            let rail_y = r.y + 20.0;
            // Rail segments between consecutive milestone dots
            for i in 0..n.saturating_sub(1) {
                let x1 = r.x + (i as f32 + 0.5) * col_w;
                let x2 = r.x + (i as f32 + 1.5) * col_w;
                let done = items[i].status == TimelineStatus::Done;
                let seg_col = if done {
                    items[i].color.unwrap_or(self.theme.success)
                } else {
                    self.theme.border_strong
                };
                let dash = if items[i + 1].status == TimelineStatus::Planned {
                    r#" stroke-dasharray="5,5""#
                } else {
                    ""
                };
                self.body.push_str(&format!(
                    r#"<line x1="{x1:.1}" y1="{rail_y:.1}" x2="{x2:.1}" y2="{rail_y:.1}" {} stroke-width="2.5"{dash}/>"#,
                    color_attrs("stroke", seg_col)
                ));
            }

            let card_y = rail_y + 24.0;
            let card_h = (r.bottom() - card_y).max(74.0);
            for (i, item) in items.iter().enumerate() {
                let cx = r.x + (i as f32 + 0.5) * col_w;
                let status_col = item.color.unwrap_or(match item.status {
                    TimelineStatus::Done => self.theme.success,
                    TimelineStatus::Active => self.theme.accent,
                    TimelineStatus::Planned => self.theme.text_muted,
                });

                // Milestone dot
                match item.status {
                    TimelineStatus::Done => {
                        self.body.push_str(&format!(
                            r#"<circle cx="{cx:.1}" cy="{rail_y:.1}" r="11" {} {} stroke-width="2"/>"#,
                            color_attrs("fill", status_col),
                            color_attrs("stroke", self.theme.canvas_bg)
                        ));
                        self.body.push_str(&format!(
                            r#"<path d="M {:.1} {:.1} l 3.2 3.2 l 5.8 -6.2" fill="none" {} stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
                            cx - 4.5,
                            rail_y + 0.2,
                            color_attrs("stroke", status_col.contrast_text())
                        ));
                    }
                    TimelineStatus::Active => {
                        self.body.push_str(&format!(
                            r#"<circle cx="{cx:.1}" cy="{rail_y:.1}" r="15" {}/>"#,
                            color_attrs("fill", status_col.with_alpha(0.22))
                        ));
                        self.body.push_str(&format!(
                            r#"<circle cx="{cx:.1}" cy="{rail_y:.1}" r="9" {} {} stroke-width="2.5"/>"#,
                            color_attrs("fill", status_col),
                            color_attrs("stroke", self.theme.canvas_bg)
                        ));
                    }
                    TimelineStatus::Planned => {
                        self.body.push_str(&format!(
                            r#"<circle cx="{cx:.1}" cy="{rail_y:.1}" r="8.5" {} {} stroke-width="2.5"/>"#,
                            color_attrs("fill", self.theme.surface),
                            color_attrs("stroke", self.theme.border_strong)
                        ));
                    }
                }

                // Milestone card below the rail
                let pad_x = 6.0;
                let bx = r.x + i as f32 * col_w + pad_x;
                let bw = (col_w - pad_x * 2.0).max(80.0);
                let border_c = if item.status == TimelineStatus::Active {
                    status_col.with_alpha(0.75)
                } else {
                    self.theme.border
                };
                self.body.push_str(&format!(
                    r#"<rect x="{bx:.1}" y="{card_y:.1}" width="{bw:.1}" height="{card_h:.1}" rx="10" {} {} stroke-width="1.2"/>"#,
                    color_attrs("fill", self.theme.surface),
                    color_attrs("stroke", border_c)
                ));

                // Top date badge pill + status tag
                let mut cur_y = card_y + 14.0;
                if !item.date.is_empty() {
                    let date_col = status_col.ensure_contrast(self.theme.surface, 4.5);
                    let dw =
                        measure_line_width(&item.date, 11.0, FontFamily::Mono, 700, 0.0) + 14.0;
                    self.body.push_str(&format!(
                        r#"<rect x="{:.1}" y="{:.1}" width="{dw:.1}" height="20" rx="10" {}/>"#,
                        bx + 12.0,
                        cur_y - 2.0,
                        color_attrs("fill", status_col.with_alpha(0.16))
                    ));
                    self.body.push_str(&format!(
                        r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="11" font-weight="700" {}>{}</text>"#,
                        bx + 19.0,
                        cur_y + 11.5,
                        css_font_family(FontFamily::Mono),
                        color_attrs("fill", date_col),
                        escape_xml(&item.date)
                    ));
                    cur_y += 28.0;
                }

                let inner_w = (bw - 24.0).max(40.0);
                let title_wrap = wrap_text(
                    &item.title,
                    14.0,
                    FontFamily::Sans,
                    700,
                    1.25,
                    0.0,
                    Some(inner_w),
                    Some(2),
                );
                for (li, line) in title_wrap.lines.iter().enumerate() {
                    self.body.push_str(&format!(
                        r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="14" font-weight="700" {}>{}</text>"#,
                        bx + 12.0,
                        cur_y + 12.0 + li as f32 * 17.5,
                        css_font_family(FontFamily::Sans),
                        color_attrs("fill", self.theme.text_primary),
                        escape_xml(line)
                    ));
                }
                cur_y += title_wrap.lines.len().max(1) as f32 * 17.5 + 6.0;

                if let Some(ref desc) = item.desc {
                    let desc_wrap = wrap_text(
                        desc,
                        12.0,
                        FontFamily::Sans,
                        400,
                        1.4,
                        0.0,
                        Some(inner_w),
                        Some(3),
                    );
                    for (li, line) in desc_wrap.lines.iter().enumerate() {
                        let ly = cur_y + 11.0 + li as f32 * 16.5;
                        if ly < card_y + card_h - 6.0 {
                            self.body.push_str(&format!(
                                r#"<text x="{:.1}" y="{ly:.1}" font-family="{}" font-size="12" {}>{}</text>"#,
                                bx + 12.0,
                                css_font_family(FontFamily::Sans),
                                color_attrs("fill", self.theme.text_secondary),
                                escape_xml(line)
                            ));
                        }
                    }
                }
            }
        } else {
            let row_h = (r.h / n as f32).max(60.0);
            let rail_x = r.x + 18.0;
            if n > 1 {
                self.body.push_str(&format!(
                    r#"<line x1="{rail_x:.1}" y1="{:.1}" x2="{rail_x:.1}" y2="{:.1}" {} stroke-width="2"/>"#,
                    r.y + 22.0,
                    r.y + (n - 1) as f32 * row_h + 22.0,
                    color_attrs("stroke", self.theme.border_strong)
                ));
            }
            for (i, item) in items.iter().enumerate() {
                let cy = r.y + i as f32 * row_h + 22.0;
                let status_col = item.color.unwrap_or(match item.status {
                    TimelineStatus::Done => self.theme.success,
                    TimelineStatus::Active => self.theme.accent,
                    TimelineStatus::Planned => self.theme.text_muted,
                });
                if item.status == TimelineStatus::Active {
                    self.body.push_str(&format!(
                        r#"<circle cx="{rail_x:.1}" cy="{cy:.1}" r="12" {}/>"#,
                        color_attrs("fill", status_col.with_alpha(0.22))
                    ));
                }
                self.body.push_str(&format!(
                    r#"<circle cx="{rail_x:.1}" cy="{cy:.1}" r="7.5" {} {} stroke-width="2"/>"#,
                    color_attrs(
                        "fill",
                        if item.status == TimelineStatus::Planned {
                            self.theme.surface
                        } else {
                            status_col
                        }
                    ),
                    color_attrs(
                        "stroke",
                        if item.status == TimelineStatus::Planned {
                            self.theme.border_strong
                        } else {
                            self.theme.canvas_bg
                        }
                    )
                ));

                let bx = rail_x + 22.0;
                let bw = (r.right() - bx).max(120.0);
                let bh = (row_h - 10.0).max(48.0);
                self.body.push_str(&format!(
                    r#"<rect x="{bx:.1}" y="{:.1}" width="{bw:.1}" height="{bh:.1}" rx="10" {} {} stroke-width="1"/>"#,
                    cy - 18.0,
                    color_attrs("fill", self.theme.surface),
                    color_attrs(
                        "stroke",
                        if item.status == TimelineStatus::Active {
                            status_col.with_alpha(0.65)
                        } else {
                            self.theme.border
                        }
                    )
                ));

                let mut tx = bx + 14.0;
                if !item.date.is_empty() {
                    let date_col = status_col.ensure_contrast(self.theme.surface, 4.5);
                    let dw =
                        measure_line_width(&item.date, 11.0, FontFamily::Mono, 700, 0.0) + 12.0;
                    self.body.push_str(&format!(
                        r#"<rect x="{tx:.1}" y="{:.1}" width="{dw:.1}" height="19" rx="9.5" {}/>"#,
                        cy - 9.0,
                        color_attrs("fill", status_col.with_alpha(0.16))
                    ));
                    self.body.push_str(&format!(
                        r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="11" font-weight="700" {}>{}</text>"#,
                        tx + 6.0,
                        cy + 4.0,
                        css_font_family(FontFamily::Mono),
                        color_attrs("fill", date_col),
                        escape_xml(&item.date)
                    ));
                    tx += dw + 10.0;
                }
                self.body.push_str(&format!(
                    r#"<text x="{tx:.1}" y="{:.1}" font-family="{}" font-size="14" font-weight="700" {}>{}</text>"#,
                    cy + 4.5,
                    css_font_family(FontFamily::Sans),
                    color_attrs("fill", self.theme.text_primary),
                    escape_xml(&item.title)
                ));
                if let Some(ref desc) = item.desc {
                    self.body.push_str(&format!(
                        r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="12" {}>{}</text>"#,
                        bx + 14.0,
                        cy + 24.0,
                        css_font_family(FontFamily::Sans),
                        color_attrs("fill", self.theme.text_secondary),
                        escape_xml(desc)
                    ));
                }
            }
        }
    }

    fn emit_tree(&mut self, r: Rect, title: Option<&str>, items: &[String], font_size: f32) {
        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="10" {} {} stroke-width="1"/>"#,
            r.x,
            r.y,
            r.w,
            r.h,
            color_attrs("fill", self.theme.code_bg),
            color_attrs("stroke", self.theme.border)
        ));

        let mut top_y = r.y + 14.0;
        if let Some(t) = title {
            let ic_rect = Rect::new(r.x + 14.0, r.y + 9.0, 15.0, 15.0);
            self.emit_icon(ic_rect, "folder", self.theme.warning, 15.0, 1.9);
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="12" font-weight="700" {}>{}</text>"#,
                r.x + 35.0,
                r.y + 21.0,
                css_font_family(FontFamily::Mono),
                color_attrs("fill", self.theme.text_primary),
                escape_xml(t)
            ));
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="{}" font-size="11" {}>{} entries</text>"#,
                r.right() - 14.0,
                r.y + 21.0,
                css_font_family(FontFamily::Mono),
                color_attrs("fill", self.theme.text_muted),
                items.len()
            ));
            self.body.push_str(&format!(
                r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" {} stroke-width="1"/>"#,
                r.x,
                r.y + 32.0,
                r.right(),
                r.y + 32.0,
                color_attrs("stroke", self.theme.border)
            ));
            top_y = r.y + 44.0;
        }

        let lh = (font_size * 1.72).ceil();
        let parsed: Vec<(usize, String, Option<String>, bool)> = items
            .iter()
            .map(|raw| {
                let spaces = raw.chars().take_while(|c| *c == ' ' || *c == '\t').count();
                let depth = spaces / 2;
                let trimmed = raw.trim();
                let (name, comment) = if let Some(idx) = trimmed.find(" #") {
                    (
                        trimmed[..idx].trim_end().to_string(),
                        Some(trimmed[idx + 2..].trim().to_string()),
                    )
                } else {
                    (trimmed.to_string(), None)
                };
                let is_dir = name.ends_with('/');
                (depth, name, comment, is_dir)
            })
            .collect();

        // Find max name right-edge so inline comments line up cleanly in a neat column
        let max_name_end = parsed
            .iter()
            .map(|(d, name, _, _)| {
                let indent = *d as f32 * 20.0;
                indent + 24.0 + measure_line_width(name, font_size, FontFamily::Mono, 600, 0.0)
            })
            .fold(0.0f32, f32::max);
        let comment_x = (r.x + 22.0 + max_name_end + 18.0).min(r.right() - 140.0);

        let cid = self.next_def_id("treeclip");
        self.defs.push_str(&format!(
            r#"<clipPath id="{cid}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="10"/></clipPath>"#,
            r.x, r.y, r.w, r.h
        ));
        self.body
            .push_str(&format!(r#"<g clip-path="url(#{cid})">"#));

        for (i, (depth, name, comment, is_dir)) in parsed.iter().enumerate() {
            let row_y = top_y + i as f32 * lh;
            let mid_y = row_y + lh * 0.45;
            let base_x = r.x + 16.0 + *depth as f32 * 20.0;

            // Subtle vertical ancestor guide lines + elbow connector
            for d in 0..*depth {
                let gx = r.x + 16.0 + d as f32 * 20.0 + 7.0;
                let has_later_at_depth = parsed[i + 1..].iter().any(|(nd, _, _, _)| *nd == d + 1);
                if d + 1 == *depth {
                    let v_end = if has_later_at_depth {
                        row_y + lh
                    } else {
                        mid_y
                    };
                    self.body.push_str(&format!(
                        r#"<path d="M {gx:.1} {:.1} L {gx:.1} {v_end:.1} M {gx:.1} {mid_y:.1} L {:.1} {mid_y:.1}" fill="none" {} stroke-width="1"/>"#,
                        row_y - lh * 0.25,
                        gx + 10.0,
                        color_attrs("stroke", self.theme.border_strong)
                    ));
                } else if has_later_at_depth {
                    self.body.push_str(&format!(
                        r#"<line x1="{gx:.1}" y1="{:.1}" x2="{gx:.1}" y2="{:.1}" {} stroke-width="1"/>"#,
                        row_y - lh * 0.25,
                        row_y + lh,
                        color_attrs("stroke", self.theme.border)
                    ));
                }
            }

            let icon_col = if *is_dir {
                self.theme.warning
            } else if name.ends_with(".rs") {
                Color::rgb(251, 146, 60)
            } else if name.ends_with(".kdr") {
                self.theme.accent
            } else if name.ends_with(".ts") || name.ends_with(".tsx") {
                Color::rgb(56, 189, 248)
            } else if name.ends_with(".md") {
                self.theme.success
            } else if name.ends_with(".toml") || name.ends_with(".json") || name.ends_with(".yaml")
            {
                Color::rgb(250, 204, 21)
            } else {
                self.theme.text_muted
            };
            let ic_rect = Rect::new(base_x, mid_y - 6.5, 13.0, 13.0);
            self.emit_icon(
                ic_rect,
                if *is_dir { "folder" } else { "file-code" },
                icon_col,
                13.0,
                1.8,
            );

            let name_col = if *is_dir {
                self.theme.text_primary
            } else {
                self.theme.text_secondary
            };
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="{font_size:.1}" font-weight="{}" {}>{}</text>"#,
                base_x + 19.0,
                mid_y + font_size * 0.34,
                css_font_family(FontFamily::Mono),
                if *is_dir { 700 } else { 500 },
                color_attrs("fill", name_col),
                escape_xml(name)
            ));

            if let Some(cmt) = comment {
                let cx = comment_x.max(
                    base_x + 26.0 + measure_line_width(name, font_size, FontFamily::Mono, 600, 0.0),
                );
                if cx < r.right() - 20.0 {
                    self.body.push_str(&format!(
                        r#"<text x="{cx:.1}" y="{:.1}" font-family="{}" font-size="{:.1}" {}># {}</text>"#,
                        mid_y + font_size * 0.34,
                        css_font_family(FontFamily::Mono),
                        (font_size - 1.2).max(10.5),
                        color_attrs("fill", self.theme.text_muted),
                        escape_xml(cmt)
                    ));
                }
            }
        }
        self.body.push_str("</g>");
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_stat(
        &mut self,
        ln: &LayoutNode,
        label: &str,
        value: &str,
        delta: Option<&str>,
        trend: &[f64],
        color: Option<Color>,
        icon: Option<&str>,
    ) {
        let r = ln.rect;
        let st = &ln.node.style;
        let accent = color.unwrap_or(self.theme.accent);
        let rad = if st.radius > 0.0 {
            st.radius
        } else {
            self.theme.default_radius
        };
        let fill = if st.fill.is_none() {
            Paint::solid(self.theme.surface)
        } else {
            st.fill.clone()
        };
        let border = st.stroke.unwrap_or(self.theme.border);
        let fill_attr = self.paint_fill_attrs(&fill);

        if let Some(sh) = st.shadow {
            self.emit_soft_shadow(r, rad, sh);
        }
        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}" {fill_attr} {} stroke-width="1.1"/>"#,
            r.x,
            r.y,
            r.w,
            r.h,
            color_attrs("stroke", border)
        ));
        if let Some(bar_col) = st.accent_bar {
            let cid = self.next_def_id("stclip");
            self.defs.push_str(&format!(
                r#"<clipPath id="{cid}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}"/></clipPath>"#,
                r.x, r.y, r.w, r.h
            ));
            self.body.push_str(&format!(
                r#"<rect x="{:.1}" y="{:.1}" width="4" height="{:.1}" {} clip-path="url(#{cid})"/>"#,
                r.x,
                r.y,
                r.h,
                color_attrs("fill", bar_col)
            ));
        }

        // Top row: optional icon + uppercase muted label + right-aligned delta pill
        let mut lbl_x = r.x + 16.0;
        if let Some(ic) = icon {
            let ic_rect = Rect::new(lbl_x, r.y + 14.0, 15.0, 15.0);
            self.emit_icon(ic_rect, ic, accent, 15.0, 2.0);
            lbl_x += 21.0;
        }
        self.body.push_str(&format!(
            r#"<text x="{lbl_x:.1}" y="{:.1}" font-family="{}" font-size="11.5" font-weight="600" letter-spacing="0.04em" {}>{}</text>"#,
            r.y + 26.0,
            css_font_family(FontFamily::Sans),
            color_attrs("fill", self.theme.text_muted),
            escape_xml(&label.to_uppercase())
        ));

        if let Some(d) = delta {
            let d_col = if color.is_some() {
                accent
            } else if d.starts_with('-') {
                self.theme.danger
            } else {
                self.theme.success
            };
            let d_fg = d_col.ensure_contrast(self.theme.surface, 4.5);
            let dw = measure_line_width(d, 11.0, FontFamily::Mono, 700, 0.0) + 14.0;
            let dx = r.right() - 14.0 - dw;
            self.body.push_str(&format!(
                r#"<rect x="{dx:.1}" y="{:.1}" width="{dw:.1}" height="21" rx="10.5" {}/>"#,
                r.y + 12.0,
                color_attrs("fill", d_col.with_alpha(0.16))
            ));
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="11" font-weight="700" {}>{}</text>"#,
                dx + dw * 0.5,
                r.y + 26.0,
                css_font_family(FontFamily::Mono),
                color_attrs("fill", d_fg),
                escape_xml(d)
            ));
        }

        // Main KPI figure (auto-scaled cleanly if wide)
        let max_val_w = (r.w - 32.0).max(60.0);
        let mut val_fs = 28.0f32;
        while val_fs > 16.0
            && measure_line_width(value, val_fs, FontFamily::Sans, 700, 0.0) > max_val_w
        {
            val_fs -= 2.0;
        }
        self.body.push_str(&format!(
            r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="{val_fs:.1}" font-weight="700" {}>{}</text>"#,
            r.x + 16.0,
            r.y + 66.0,
            css_font_family(FontFamily::Sans),
            color_attrs("fill", self.theme.text_primary),
            escape_xml(value)
        ));

        // Optional inline trend sparkline along the bottom (sanitize non-finite numbers)
        let clean_trend: Vec<f64> = trend.iter().copied().filter(|v| v.is_finite()).collect();
        if clean_trend.len() >= 2 {
            let trend = &clean_trend;
            let sx = r.x + 16.0;
            let sw = (r.w - 32.0).max(40.0);
            let sy = r.y + 82.0;
            let sh = (r.bottom() - sy - 12.0).clamp(18.0, 38.0);
            let min_v = trend.iter().copied().fold(f64::INFINITY, f64::min);
            let max_v = trend.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let span = (max_v - min_v).max(1e-6);
            let pts: Vec<(f32, f32)> = trend
                .iter()
                .enumerate()
                .map(|(i, &v)| {
                    let px = sx + (i as f32 / (trend.len() - 1) as f32) * sw;
                    let py = sy + sh - (((v - min_v) / span) as f32) * sh;
                    (px, py)
                })
                .collect();

            let mut line_d = format!("M {:.1} {:.1}", pts[0].0, pts[0].1);
            for p in &pts[1..] {
                line_d.push_str(&format!(" L {:.1} {:.1}", p.0, p.1));
            }
            let area_d = format!(
                "{line_d} L {:.1} {:.1} L {:.1} {:.1} Z",
                pts.last().unwrap().0,
                sy + sh,
                pts[0].0,
                sy + sh
            );
            let gid = self.next_def_id("spkg");
            self.defs.push_str(&format!(
                r#"<linearGradient id="{gid}" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="{}" stop-opacity="0.32"/><stop offset="100%" stop-color="{}" stop-opacity="0"/></linearGradient>"#,
                hex_rgb(accent),
                hex_rgb(accent)
            ));
            self.body
                .push_str(&format!(r#"<path d="{area_d}" fill="url(#{gid})"/>"#));
            self.body.push_str(&format!(
                r#"<path d="{line_d}" fill="none" {} stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
                color_attrs("stroke", accent)
            ));
            let last = pts.last().unwrap();
            self.body.push_str(&format!(
                r#"<circle cx="{:.1}" cy="{:.1}" r="3.2" {}/>"#,
                last.0,
                last.1,
                color_attrs("fill", accent)
            ));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_quote(
        &mut self,
        ln: &LayoutNode,
        text: &str,
        author: Option<&str>,
        role: Option<&str>,
        avatar: Option<&str>,
        color: Option<Color>,
    ) {
        let r = ln.rect;
        let st = &ln.node.style;
        let accent = color.unwrap_or(self.theme.accent);
        let rad = if st.radius > 0.0 {
            st.radius
        } else {
            self.theme.default_radius
        };
        let fill = if st.fill.is_none() {
            Paint::solid(self.theme.surface)
        } else {
            st.fill.clone()
        };
        let border = st.stroke.unwrap_or(self.theme.border);
        let fill_attr = self.paint_fill_attrs(&fill);

        if let Some(sh) = st.shadow {
            self.emit_soft_shadow(r, rad, sh);
        }
        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}" {fill_attr} {} stroke-width="1.1"/>"#,
            r.x,
            r.y,
            r.w,
            r.h,
            color_attrs("stroke", border)
        ));

        // Left editorial stripe
        let cid = self.next_def_id("qclip");
        self.defs.push_str(&format!(
            r#"<clipPath id="{cid}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rad:.1}"/></clipPath>"#,
            r.x, r.y, r.w, r.h
        ));
        self.body.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="4" height="{:.1}" {} clip-path="url(#{cid})"/>"#,
            r.x,
            r.y,
            r.h,
            color_attrs("fill", accent)
        ));

        // Subtle decorative oversized opening quote mark
        self.body.push_str(&format!(
            r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="52" font-weight="700" {}>“</text>"#,
            r.x + 18.0,
            r.y + 44.0,
            css_font_family(FontFamily::Serif),
            color_attrs("fill", accent.with_alpha(0.28))
        ));

        let inner_w = (r.w - 44.0).max(100.0);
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
        let mut cur_y = r.y + 38.0;
        for line in &wrapped.lines {
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{cur_y:.1}" font-family="{}" font-size="16" font-weight="500" font-style="italic" {}>{}</text>"#,
                r.x + 26.0,
                css_font_family(FontFamily::Sans),
                color_attrs("fill", self.theme.text_primary),
                escape_xml(line)
            ));
            cur_y += 24.0;
        }

        if let Some(auth) = author {
            let ay = (r.bottom() - 28.0).max(cur_y + 12.0);
            let mut tx = r.x + 26.0;
            let initials = avatar.map(ToString::to_string).unwrap_or_else(|| {
                auth.split_whitespace()
                    .filter_map(|w| w.chars().next())
                    .take(2)
                    .collect::<String>()
                    .to_uppercase()
            });
            if !initials.is_empty() {
                let av_rect = Rect::new(tx, ay - 15.0, 30.0, 30.0);
                self.emit_avatar(av_rect, &initials, accent, None);
                tx += 40.0;
            }
            self.body.push_str(&format!(
                r#"<text x="{tx:.1}" y="{:.1}" font-family="{}" font-size="13.5" font-weight="700" {}>{}</text>"#,
                if role.is_some() { ay - 2.0 } else { ay + 4.0 },
                css_font_family(FontFamily::Sans),
                color_attrs("fill", self.theme.text_primary),
                escape_xml(auth)
            ));
            if let Some(rl) = role {
                self.body.push_str(&format!(
                    r#"<text x="{tx:.1}" y="{:.1}" font-family="{}" font-size="12" {}>{}</text>"#,
                    ay + 14.0,
                    css_font_family(FontFamily::Sans),
                    color_attrs("fill", self.theme.text_muted),
                    escape_xml(rl)
                ));
            }
        }
    }

    fn emit_steps(
        &mut self,
        r: Rect,
        items: &[StepItem],
        active: Option<usize>,
        horizontal: bool,
        color: Option<Color>,
    ) {
        if items.is_empty() {
            return;
        }
        let accent = color.unwrap_or(self.theme.accent);
        let n = items.len();
        let active_idx = active.map(|a| a.saturating_sub(1));

        if horizontal {
            let col_w = r.w / n as f32;
            let cy = r.y + 22.0;
            for i in 0..n.saturating_sub(1) {
                let x1 = r.x + (i as f32 + 0.5) * col_w + 18.0;
                let x2 = r.x + (i as f32 + 1.5) * col_w - 18.0;
                if x2 > x1 {
                    let completed = active_idx.is_some_and(|a| i < a);
                    let rail_c = if completed {
                        self.theme.success
                    } else {
                        self.theme.border_strong
                    };
                    self.body.push_str(&format!(
                        r#"<line x1="{x1:.1}" y1="{cy:.1}" x2="{x2:.1}" y2="{cy:.1}" {} stroke-width="2" stroke-linecap="round"/>"#,
                        color_attrs("stroke", rail_c)
                    ));
                }
            }
            for (i, item) in items.iter().enumerate() {
                let cx = r.x + (i as f32 + 0.5) * col_w;
                let is_done = active_idx.is_some_and(|a| i < a);
                let is_active = active_idx.is_none_or(|a| i == a);
                let badge_col = if is_done {
                    self.theme.success
                } else if is_active {
                    accent
                } else {
                    self.theme.surface_alt
                };
                if is_active && active_idx.is_some() {
                    self.body.push_str(&format!(
                        r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="20" {}/>"#,
                        color_attrs("fill", accent.with_alpha(0.20))
                    ));
                }
                self.body.push_str(&format!(
                    r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="14.5" {} {} stroke-width="1.5"/>"#,
                    color_attrs("fill", badge_col),
                    color_attrs(
                        "stroke",
                        if is_done || is_active {
                            badge_col
                        } else {
                            self.theme.border_strong
                        }
                    )
                ));
                if is_done {
                    self.body.push_str(&format!(
                        r#"<path d="M {:.1} {:.1} l 3.8 3.8 l 6.8 -7.2" fill="none" {} stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"/>"#,
                        cx - 5.2,
                        cy + 0.3,
                        color_attrs("stroke", badge_col.contrast_text())
                    ));
                } else {
                    let num_fg = if is_active {
                        badge_col.contrast_text()
                    } else {
                        self.theme.text_muted
                    };
                    self.body.push_str(&format!(
                        r#"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="12.5" font-weight="700" {}>{}</text>"#,
                        cy + 4.4,
                        css_font_family(FontFamily::Mono),
                        color_attrs("fill", num_fg),
                        i + 1
                    ));
                }

                let inner_w = (col_w - 18.0).max(60.0);
                self.body.push_str(&format!(
                    r#"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="14" font-weight="700" {}>{}</text>"#,
                    cy + 36.0,
                    css_font_family(FontFamily::Sans),
                    color_attrs("fill", self.theme.text_primary),
                    escape_xml(&item.title)
                ));
                if let Some(ref d) = item.desc {
                    let dw = wrap_text(
                        d,
                        12.0,
                        FontFamily::Sans,
                        400,
                        1.35,
                        0.0,
                        Some(inner_w),
                        Some(2),
                    );
                    for (li, line) in dw.lines.iter().enumerate() {
                        self.body.push_str(&format!(
                            r#"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="12" {}>{}</text>"#,
                            cy + 56.0 + li as f32 * 16.5,
                            css_font_family(FontFamily::Sans),
                            color_attrs("fill", self.theme.text_secondary),
                            escape_xml(line)
                        ));
                    }
                }
            }
        } else {
            let row_h = (r.h / n as f32).max(58.0);
            let cx = r.x + 20.0;
            if n > 1 {
                self.body.push_str(&format!(
                    r#"<line x1="{cx:.1}" y1="{:.1}" x2="{cx:.1}" y2="{:.1}" {} stroke-width="2"/>"#,
                    r.y + 22.0,
                    r.y + (n - 1) as f32 * row_h + 22.0,
                    color_attrs("stroke", self.theme.border_strong)
                ));
            }
            for (i, item) in items.iter().enumerate() {
                let cy = r.y + i as f32 * row_h + 22.0;
                let is_done = active_idx.is_some_and(|a| i < a);
                let is_active = active_idx.is_none_or(|a| i == a);
                let badge_col = if is_done {
                    self.theme.success
                } else if is_active {
                    accent
                } else {
                    self.theme.surface_alt
                };
                self.body.push_str(&format!(
                    r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="13.5" {} {} stroke-width="1.5"/>"#,
                    color_attrs("fill", badge_col),
                    color_attrs("stroke", self.theme.canvas_bg)
                ));
                self.body.push_str(&format!(
                    r#"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="12" font-weight="700" {}>{}</text>"#,
                    cy + 4.2,
                    css_font_family(FontFamily::Mono),
                    color_attrs("fill", if is_done || is_active { badge_col.contrast_text() } else { self.theme.text_muted }),
                    i + 1
                ));
                self.body.push_str(&format!(
                    r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="14.5" font-weight="700" {}>{}</text>"#,
                    cx + 26.0,
                    cy + 4.0,
                    css_font_family(FontFamily::Sans),
                    color_attrs("fill", self.theme.text_primary),
                    escape_xml(&item.title)
                ));
                if let Some(ref d) = item.desc {
                    self.body.push_str(&format!(
                        r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="12.5" {}>{}</text>"#,
                        cx + 26.0,
                        cy + 23.0,
                        css_font_family(FontFamily::Sans),
                        color_attrs("fill", self.theme.text_secondary),
                        escape_xml(d)
                    ));
                }
            }
        }
    }

    fn emit_kanban(&mut self, r: Rect, columns: &[KanbanColumn]) {
        if columns.is_empty() {
            return;
        }
        let gap = 16.0f32;
        let n = columns.len();
        let col_w = ((r.w - gap * (n.saturating_sub(1)) as f32) / n as f32).max(120.0);

        for (ci, col) in columns.iter().enumerate() {
            let x = r.x + ci as f32 * (col_w + gap);
            let accent = col
                .color
                .unwrap_or(self.theme.chart_palette[ci % self.theme.chart_palette.len()]);

            // Column container
            self.body.push_str(&format!(
                r#"<rect x="{x:.1}" y="{:.1}" width="{col_w:.1}" height="{:.1}" rx="12" {} {} stroke-width="1"/>"#,
                r.y,
                r.h,
                color_attrs("fill", self.theme.surface_alt.with_alpha(if self.theme.dark { 0.55 } else { 0.7 })),
                color_attrs("stroke", self.theme.border)
            ));

            // Column header bar
            self.body.push_str(&format!(
                r#"<circle cx="{:.1}" cy="{:.1}" r="5" {}/>"#,
                x + 18.0,
                r.y + 24.0,
                color_attrs("fill", accent)
            ));
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="13.5" font-weight="700" {}>{}</text>"#,
                x + 30.0,
                r.y + 28.5,
                css_font_family(FontFamily::Sans),
                color_attrs("fill", self.theme.text_primary),
                escape_xml(&col.title)
            ));
            let cnt = col.cards.len().to_string();
            let cw = measure_line_width(&cnt, 11.0, FontFamily::Mono, 700, 0.0) + 14.0;
            self.body.push_str(&format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{cw:.1}" height="20" rx="10" {}/>"#,
                x + col_w - 14.0 - cw,
                r.y + 14.0,
                color_attrs("fill", accent.with_alpha(0.16))
            ));
            self.body.push_str(&format!(
                r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="11" font-weight="700" {}>{cnt}</text>"#,
                x + col_w - 14.0 - cw * 0.5,
                r.y + 27.5,
                css_font_family(FontFamily::Mono),
                color_attrs("fill", accent.ensure_contrast(self.theme.surface_alt, 4.5))
            ));

            // Cards inside column
            let mut cy = r.y + 48.0;
            let card_w = (col_w - 20.0).max(80.0);
            for card in &col.cards {
                let c_accent = card.color.unwrap_or(accent);
                let title_w = (card_w - 28.0).max(50.0);
                let tw = wrap_text(
                    &card.title,
                    13.0,
                    FontFamily::Sans,
                    600,
                    1.35,
                    0.0,
                    Some(title_w),
                    Some(2),
                );
                let has_footer = card.tag.is_some() || card.meta.is_some();
                let card_h = 24.0
                    + tw.lines.len().max(1) as f32 * 18.0
                    + if has_footer { 26.0 } else { 4.0 };
                if cy + card_h > r.bottom() - 8.0 {
                    break;
                }
                let cx = x + 10.0;
                self.body.push_str(&format!(
                    r#"<rect x="{cx:.1}" y="{cy:.1}" width="{card_w:.1}" height="{card_h:.1}" rx="9" {} {} stroke-width="1"/>"#,
                    color_attrs("fill", self.theme.surface),
                    color_attrs("stroke", self.theme.border)
                ));
                let cid = self.next_def_id("kclip");
                self.defs.push_str(&format!(
                    r#"<clipPath id="{cid}"><rect x="{cx:.1}" y="{cy:.1}" width="{card_w:.1}" height="{card_h:.1}" rx="9"/></clipPath>"#
                ));
                self.body.push_str(&format!(
                    r#"<rect x="{cx:.1}" y="{cy:.1}" width="3.5" height="{card_h:.1}" {} clip-path="url(#{cid})"/>"#,
                    color_attrs("fill", c_accent)
                ));

                for (li, line) in tw.lines.iter().enumerate() {
                    self.body.push_str(&format!(
                        r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="13" font-weight="600" {}>{}</text>"#,
                        cx + 14.0,
                        cy + 23.0 + li as f32 * 18.0,
                        css_font_family(FontFamily::Sans),
                        color_attrs("fill", self.theme.text_primary),
                        escape_xml(line)
                    ));
                }

                if has_footer {
                    let fy = cy + card_h - 14.0;
                    if let Some(ref tag) = card.tag {
                        let tw_px =
                            measure_line_width(tag, 10.5, FontFamily::Mono, 600, 0.0) + 12.0;
                        let tag_fg = c_accent.ensure_contrast(self.theme.surface, 4.5);
                        self.body.push_str(&format!(
                            r#"<rect x="{:.1}" y="{:.1}" width="{tw_px:.1}" height="18" rx="9" {}/>"#,
                            cx + 14.0,
                            fy - 12.0,
                            color_attrs("fill", c_accent.with_alpha(0.15))
                        ));
                        self.body.push_str(&format!(
                            r#"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="10.5" font-weight="600" {}>{}</text>"#,
                            cx + 20.0,
                            fy + 0.5,
                            css_font_family(FontFamily::Mono),
                            color_attrs("fill", tag_fg),
                            escape_xml(tag)
                        ));
                    }
                    if let Some(ref meta) = card.meta {
                        self.body.push_str(&format!(
                            r#"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="{}" font-size="11" {}>{}</text>"#,
                            cx + card_w - 12.0,
                            fy + 0.5,
                            css_font_family(FontFamily::Mono),
                            color_attrs("fill", self.theme.text_muted),
                            escape_xml(meta)
                        ));
                    }
                }
                cy += card_h + 10.0;
            }
        }
    }

    fn emit_connector(&mut self, rc: &RoutedConnector) {
        if rc.waypoints.len() < 2 {
            return;
        }
        let conn = &rc.connector;
        let color = conn.color.unwrap_or(self.theme.accent);
        let sw = conn.stroke_width.max(1.2);
        let dash = if conn.dashed {
            r#" stroke-dasharray="6,5""#
        } else {
            ""
        };

        let d = match conn.style {
            ConnectorStyle::Curved if rc.waypoints.len() == 4 => format!(
                "M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
                rc.waypoints[0].0,
                rc.waypoints[0].1,
                rc.waypoints[1].0,
                rc.waypoints[1].1,
                rc.waypoints[2].0,
                rc.waypoints[2].1,
                rc.waypoints[3].0,
                rc.waypoints[3].1
            ),
            ConnectorStyle::Sketch => {
                if rc.waypoints.len() == 4 {
                    // Sample curve and apply hand-drawn organic wobble
                    let pts: Vec<(f32, f32)> = (0..=6)
                        .map(|i| {
                            let t = i as f32 / 6.0;
                            let mt = 1.0 - t;
                            let p = &rc.waypoints;
                            (
                                mt * mt * mt * p[0].0
                                    + 3.0 * mt * mt * t * p[1].0
                                    + 3.0 * mt * t * t * p[2].0
                                    + t * t * t * p[3].0,
                                mt * mt * mt * p[0].1
                                    + 3.0 * mt * mt * t * p[1].1
                                    + 3.0 * mt * t * t * p[2].1
                                    + t * t * t * p[3].1,
                            )
                        })
                        .collect();
                    sketch_polyline(&pts, &conn.id)
                } else {
                    sketch_polyline(&rc.waypoints, &conn.id)
                }
            }
            ConnectorStyle::Orthogonal | ConnectorStyle::Elbow => {
                rounded_orthogonal_path(&rc.waypoints, conn.curve_radius)
            }
            _ => {
                let mut s = format!("M {:.1} {:.1}", rc.waypoints[0].0, rc.waypoints[0].1);
                for p in &rc.waypoints[1..] {
                    s.push_str(&format!(" L {:.1} {:.1}", p.0, p.1));
                }
                s
            }
        };

        self.body.push_str(&format!(
            r#"<path d="{d}" fill="none" {} stroke-width="{sw:.1}" stroke-linecap="round" stroke-linejoin="round"{dash}/>"#,
            color_attrs("stroke", color)
        ));

        // Explicit vector arrowheads (zero marker-url bugs in svg2pdf / Illustrator!)
        let end_p = *rc.waypoints.last().unwrap();
        let prev_p = rc.waypoints[rc.waypoints.len() - 2];
        let start_p = rc.waypoints[0];
        let next_p = rc.waypoints[1];

        match conn.arrow {
            ArrowKind::End => self.emit_arrowhead(prev_p, end_p, color, sw),
            ArrowKind::Start => self.emit_arrowhead(next_p, start_p, color, sw),
            ArrowKind::Both => {
                self.emit_arrowhead(prev_p, end_p, color, sw);
                self.emit_arrowhead(next_p, start_p, color, sw);
            }
            ArrowKind::Diamond => self.emit_diamond_head(prev_p, end_p, color),
            ArrowKind::Circle => {
                self.body.push_str(&format!(
                    r#"<circle cx="{:.1}" cy="{:.1}" r="4.5" {}/>"#,
                    end_p.0,
                    end_p.1,
                    color_attrs("fill", color)
                ));
            }
            ArrowKind::Crow => self.emit_crow_foot(prev_p, end_p, color, sw),
            ArrowKind::None => {}
        }
    }

    fn emit_connector_label(&mut self, rc: &RoutedConnector) {
        let conn = &rc.connector;
        let color = conn.color.unwrap_or(self.theme.accent);
        if let (Some(lbl), Some((lx, ly))) = (&conn.label, rc.label_pos) {
            let fs = 11.5f32;
            let tw = measure_line_width(lbl, fs, FontFamily::Mono, 600, 0.0);
            let pw = tw + 16.0;
            let ph = 22.0;
            self.body.push_str(&format!(
                r#"<rect x="{:.1}" y="{:.1}" width="{pw:.1}" height="{ph:.1}" rx="11" {} {} stroke-width="1"/>"#,
                lx - pw * 0.5,
                ly - ph * 0.5,
                color_attrs("fill", self.theme.canvas_bg),
                color_attrs("stroke", color.with_alpha(0.65))
            ));
            self.body.push_str(&format!(
                r#"<text x="{lx:.1}" y="{:.1}" text-anchor="middle" font-family="{}" font-size="{fs:.1}" font-weight="600" {}>{}</text>"#,
                ly + fs * 0.35,
                css_font_family(FontFamily::Mono),
                color_attrs("fill", self.theme.text_primary),
                escape_xml(lbl)
            ));
        }
    }

    fn emit_arrowhead(&mut self, from: (f32, f32), tip: (f32, f32), color: Color, sw: f32) {
        let ang = (tip.1 - from.1).atan2(tip.0 - from.0);
        let len = (9.0 + sw).clamp(9.0, 14.0);
        let spread = 0.46f32;
        let p1 = (
            tip.0 - len * (ang - spread).cos(),
            tip.1 - len * (ang - spread).sin(),
        );
        let p2 = (
            tip.0 - len * (ang + spread).cos(),
            tip.1 - len * (ang + spread).sin(),
        );
        self.body.push_str(&format!(
            r#"<polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" {}/>"#,
            tip.0,
            tip.1,
            p1.0,
            p1.1,
            p2.0,
            p2.1,
            color_attrs("fill", color)
        ));
    }

    fn emit_diamond_head(&mut self, from: (f32, f32), tip: (f32, f32), color: Color) {
        let ang = (tip.1 - from.1).atan2(tip.0 - from.0);
        let dx = ang.cos();
        let dy = ang.sin();
        let nx = -dy;
        let ny = dx;
        let mid = (tip.0 - dx * 6.0, tip.1 - dy * 6.0);
        let back = (tip.0 - dx * 12.0, tip.1 - dy * 12.0);
        let left = (mid.0 + nx * 4.5, mid.1 + ny * 4.5);
        let right = (mid.0 - nx * 4.5, mid.1 - ny * 4.5);
        self.body.push_str(&format!(
            r#"<polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" {}/>"#,
            tip.0,
            tip.1,
            left.0,
            left.1,
            back.0,
            back.1,
            right.0,
            right.1,
            color_attrs("fill", color)
        ));
    }

    fn emit_crow_foot(&mut self, from: (f32, f32), tip: (f32, f32), color: Color, sw: f32) {
        let ang = (tip.1 - from.1).atan2(tip.0 - from.0);
        let dx = ang.cos();
        let dy = ang.sin();
        let nx = -dy;
        let ny = dx;
        let base = (tip.0 - dx * 12.0, tip.1 - dy * 12.0);
        let top = (tip.0 + nx * 6.0, tip.1 + ny * 6.0);
        let bot = (tip.0 - nx * 6.0, tip.1 - ny * 6.0);
        let tick_a = (base.0 + nx * 5.0, base.1 + ny * 5.0);
        let tick_b = (base.0 - nx * 5.0, base.1 - ny * 5.0);
        self.body.push_str(&format!(
            r#"<path d="M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}" fill="none" {} stroke-width="{sw:.1}" stroke-linecap="round"/>"#,
            base.0, base.1, top.0, top.1,
            base.0, base.1, bot.0, bot.1,
            tick_a.0, tick_a.1, tick_b.0, tick_b.1,
            color_attrs("stroke", color)
        ));
    }

    fn emit_debug_and_lint(&mut self, ab: &LayoutArtboard, opts: &SvgOptions) {
        if opts.debug_bounds {
            for ln in ab.flatten_nodes() {
                let r = ln.rect;
                self.body.push_str(&format!(
                    r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="none" stroke="#38bdf8" stroke-width="0.9" stroke-dasharray="4,3" opacity="0.75"/>"##,
                    r.x, r.y, r.w, r.h
                ));
            }
        }
        for issue in &opts.lint_overlay {
            if issue.artboard != ab.name {
                continue;
            }
            if let Some(r) = issue.bounds {
                let col = match issue.severity {
                    Severity::Error => "#f43f5e",
                    Severity::Warning => "#f59e0b",
                    Severity::Info => "#38bdf8",
                };
                self.body.push_str(&format!(
                    r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="{col}" fill-opacity="0.12" stroke="{col}" stroke-width="2" stroke-dasharray="5,3"/>"##,
                    r.x, r.y, r.w, r.h
                ));
                let tag = format!("{} (#{})", issue.rule, issue.node_id);
                let tw = tag.len() as f32 * 6.5 + 10.0;
                self.body.push_str(&format!(
                    r##"<rect x="{:.1}" y="{:.1}" width="{tw:.1}" height="18" rx="4" fill="{col}"/>"##,
                    r.x,
                    (r.y - 20.0).max(2.0)
                ));
                self.body.push_str(&format!(
                    r##"<text x="{:.1}" y="{:.1}" font-family="{}" font-size="10" font-weight="700" fill="#ffffff">{}</text>"##,
                    r.x + 5.0,
                    (r.y - 7.5).max(14.5),
                    css_font_family(FontFamily::Mono),
                    escape_xml(&tag)
                ));
            }
        }
    }
}

/// Render a solved `LayoutArtboard` into clean, self-contained SVG 1.1 markup.
pub fn render_artboard_svg(ab: &LayoutArtboard, opts: &SvgOptions) -> String {
    let mut emitter = SvgEmitter::new(&ab.theme, ab.sketch, opts.interactive);
    if opts.interactive {
        emitter.defs.push_str(
            r#"<style>[data-kadro-hover="1"]{transition:filter 120ms ease,opacity 120ms ease;cursor:pointer;}[data-kadro-hover="1"]:hover{filter:brightness(1.09);}</style>"#,
        );
    }
    let bg_fill = emitter.paint_fill_attrs(&ab.background);
    emitter.body.push_str(&format!(
        r#"<rect width="{:.1}" height="{:.1}" {bg_fill}/>"#,
        ab.width, ab.height
    ));
    emitter.emit_backdrop(ab);

    for node in &ab.nodes {
        emitter.emit_node(node);
    }
    for conn in &ab.connectors {
        emitter.emit_connector(conn);
    }
    for conn in &ab.connectors {
        emitter.emit_connector_label(conn);
    }
    emitter.emit_debug_and_lint(ab, opts);

    let aria_attrs = if opts.interactive {
        format!(r#" role="img" aria-label="{}""#, escape_xml(&ab.name))
    } else {
        String::new()
    };
    let aria_meta = if opts.interactive {
        format!(
            "\n<title>{}</title>\n<desc>Vector graphic rendered by Kadro ({}×{}, theme: {})</desc>",
            escape_xml(&ab.name),
            ab.width as i32,
            ab.height as i32,
            escape_xml(&ab.theme.name)
        )
    } else {
        String::new()
    };

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.0}" height="{h:.0}" viewBox="0 0 {w:.0} {h:.0}"{aria_attrs}>{aria_meta}
<defs>{defs}</defs>
{body}
</svg>"#,
        w = ab.width,
        h = ab.height,
        defs = emitter.defs,
        body = emitter.body
    )
}

fn interactive_node_tooltip(ln: &LayoutNode) -> Option<String> {
    let r = ln.rect;
    match &ln.node.kind {
        NodeKind::Stat {
            label,
            value,
            delta,
            ..
        } => {
            let d = delta
                .as_deref()
                .map(|s| format!(" ({s})"))
                .unwrap_or_default();
            Some(format!("{label}: {value}{d}"))
        }
        NodeKind::Badge { label, .. } => Some(format!("Badge: {label}")),
        NodeKind::Callout { title, variant, .. } => Some(format!(
            "{:?} Callout: {}",
            variant,
            title.as_deref().unwrap_or(&ln.id)
        )),
        NodeKind::Qr { data, label, .. } => {
            Some(format!("QR {}: {data}", label.as_deref().unwrap_or("Code")))
        }
        NodeKind::Chart(spec) => Some(format!(
            "{:?} chart ({} pts)",
            spec.kind,
            spec.labels
                .len()
                .max(spec.series.first().map_or(0, |s| s.values.len()))
        )),
        NodeKind::Table { headers, rows, .. } => Some(format!(
            "Table: {} cols × {} rows",
            headers.len(),
            rows.len()
        )),
        NodeKind::Code {
            language, title, ..
        } => Some(format!(
            "Code ({language}){}",
            title
                .as_deref()
                .map(|t| format!(": {t}"))
                .unwrap_or_default()
        )),
        NodeKind::Window { title, .. } => Some(format!("Window: {title}")),
        NodeKind::Timeline { items, .. } => Some(format!("Timeline ({} milestones)", items.len())),
        NodeKind::Steps { items, .. } => Some(format!("Stepper ({} steps)", items.len())),
        NodeKind::Kanban { columns } => Some(format!("Kanban board ({} columns)", columns.len())),
        NodeKind::Quote { author, .. } => Some(format!(
            "Quote — {}",
            author.as_deref().unwrap_or("Attribution")
        )),
        NodeKind::Card => Some(format!("Card #{} ({:.0}×{:.0})", ln.id, r.w, r.h)),
        _ => None,
    }
}

fn rounded_orthogonal_path(pts: &[(f32, f32)], radius: f32) -> String {
    if pts.len() < 2 {
        return String::new();
    }
    let mut d = format!("M {:.1} {:.1}", pts[0].0, pts[0].1);
    if pts.len() == 2 {
        d.push_str(&format!(" L {:.1} {:.1}", pts[1].0, pts[1].1));
        return d;
    }
    for i in 1..(pts.len() - 1) {
        let prev = pts[i - 1];
        let curr = pts[i];
        let next = pts[i + 1];
        let d1 = (curr.0 - prev.0).hypot(curr.1 - prev.1);
        let d2 = (next.0 - curr.0).hypot(next.1 - curr.1);
        let r = radius.min(d1 * 0.45).min(d2 * 0.45);
        if r > 0.5 && d1 > 0.5 && d2 > 0.5 {
            let p_before = (
                curr.0 - (curr.0 - prev.0) / d1 * r,
                curr.1 - (curr.1 - prev.1) / d1 * r,
            );
            let p_after = (
                curr.0 + (next.0 - curr.0) / d2 * r,
                curr.1 + (next.1 - curr.1) / d2 * r,
            );
            d.push_str(&format!(
                " L {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1}",
                p_before.0, p_before.1, curr.0, curr.1, p_after.0, p_after.1
            ));
        } else {
            d.push_str(&format!(" L {:.1} {:.1}", curr.0, curr.1));
        }
    }
    let last = pts.last().unwrap();
    d.push_str(&format!(" L {:.1} {:.1}", last.0, last.1));
    d
}

fn hex_rgb(c: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

fn color_attrs(prefix: &str, c: Color) -> String {
    if c.a == 255 {
        format!(r#"{prefix}="{}""#, hex_rgb(c))
    } else if c.a == 0 {
        format!(r#"{prefix}="none""#)
    } else {
        format!(
            r#"{prefix}="{}" {prefix}-opacity="{:.3}""#,
            hex_rgb(c),
            c.alpha_f32()
        )
    }
}
