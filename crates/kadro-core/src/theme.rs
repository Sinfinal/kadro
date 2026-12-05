use crate::color::Color;
use crate::scene::{BackdropStyle, Paint};
use serde::{Deserialize, Serialize};

/// Complete cohesive design theme (colors, surfaces, typography defaults, chart palette, backdrop).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub description: String,
    pub dark: bool,
    pub canvas_bg: Color,
    pub canvas_bg_alt: Color,
    pub surface: Color,
    pub surface_alt: Color,
    pub border: Color,
    pub border_strong: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_alt: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub info: Color,
    pub code_bg: Color,
    pub chart_palette: [Color; 8],
    pub default_radius: f32,
    pub default_backdrop: BackdropStyle,
    pub sketch: bool,
}

impl Theme {
    pub fn by_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "linear" => Self::linear(),
            "vercel" => Self::vercel(),
            "paper" | "light" => Self::paper(),
            "blueprint" => Self::blueprint(),
            "nord" => Self::nord(),
            "catppuccin" | "mocha" => Self::catppuccin(),
            "solarized" => Self::solarized(),
            "terminal" | "hacker" => Self::terminal(),
            "editorial" | "warm" => Self::editorial(),
            "glass" | "aurora" => Self::glass(),
            "sketch" | "handdrawn" | "excalidraw" => Self::sketch(),
            _ => Self::obsidian(),
        }
    }

    pub fn all_names() -> &'static [&'static str] {
        &[
            "obsidian",
            "linear",
            "vercel",
            "paper",
            "blueprint",
            "nord",
            "catppuccin",
            "solarized",
            "terminal",
            "editorial",
            "glass",
            "sketch",
        ]
    }

    pub fn all() -> Vec<Self> {
        Self::all_names().iter().map(|n| Self::by_name(n)).collect()
    }

    pub fn default_canvas_paint(&self) -> Paint {
        if self.canvas_bg == self.canvas_bg_alt {
            Paint::solid(self.canvas_bg)
        } else {
            Paint::LinearGradient {
                angle: 135.0,
                stops: vec![
                    crate::scene::GradientStop {
                        offset: 0.0,
                        color: self.canvas_bg,
                    },
                    crate::scene::GradientStop {
                        offset: 1.0,
                        color: self.canvas_bg_alt,
                    },
                ],
            }
        }
    }

    pub fn obsidian() -> Self {
        Self {
            name: "obsidian".into(),
            description: "Deep zinc-slate dark studio theme with indigo & emerald highlights"
                .into(),
            dark: true,
            canvas_bg: Color::rgb(9, 11, 18),
            canvas_bg_alt: Color::rgb(15, 19, 32),
            surface: Color::rgb(20, 25, 39),
            surface_alt: Color::rgb(28, 35, 53),
            border: Color::rgb(42, 52, 74),
            border_strong: Color::rgb(71, 85, 105),
            text_primary: Color::rgb(248, 250, 252),
            text_secondary: Color::rgb(203, 213, 225),
            text_muted: Color::rgb(148, 163, 184),
            accent: Color::rgb(99, 102, 241),
            accent_alt: Color::rgb(56, 189, 248),
            success: Color::rgb(16, 185, 129),
            warning: Color::rgb(245, 158, 11),
            danger: Color::rgb(244, 63, 94),
            info: Color::rgb(56, 189, 248),
            code_bg: Color::rgb(13, 17, 27),
            chart_palette: [
                Color::rgb(99, 102, 241),
                Color::rgb(16, 185, 129),
                Color::rgb(56, 189, 248),
                Color::rgb(245, 158, 11),
                Color::rgb(236, 72, 153),
                Color::rgb(168, 85, 247),
                Color::rgb(20, 184, 166),
                Color::rgb(249, 115, 22),
            ],
            default_radius: 12.0,
            default_backdrop: BackdropStyle::Dots,
            sketch: false,
        }
    }

    pub fn linear() -> Self {
        Self {
            name: "linear".into(),
            description: "Ultra-crisp carbon black & lavender-violet product craft".into(),
            dark: true,
            canvas_bg: Color::rgb(8, 9, 10),
            canvas_bg_alt: Color::rgb(16, 17, 22),
            surface: Color::rgb(20, 21, 26),
            surface_alt: Color::rgb(29, 31, 38),
            border: Color::rgb(41, 44, 54),
            border_strong: Color::rgb(68, 72, 87),
            text_primary: Color::rgb(247, 248, 248),
            text_secondary: Color::rgb(194, 198, 212),
            text_muted: Color::rgb(138, 143, 152),
            accent: Color::rgb(110, 117, 240),
            accent_alt: Color::rgb(167, 139, 250),
            success: Color::rgb(38, 181, 125),
            warning: Color::rgb(242, 171, 65),
            danger: Color::rgb(235, 87, 87),
            info: Color::rgb(94, 158, 247),
            code_bg: Color::rgb(13, 14, 18),
            chart_palette: [
                Color::rgb(110, 117, 240),
                Color::rgb(167, 139, 250),
                Color::rgb(38, 181, 125),
                Color::rgb(94, 158, 247),
                Color::rgb(242, 171, 65),
                Color::rgb(235, 87, 87),
                Color::rgb(45, 212, 191),
                Color::rgb(244, 114, 182),
            ],
            default_radius: 10.0,
            default_backdrop: BackdropStyle::RadialGlow,
            sketch: false,
        }
    }

    pub fn vercel() -> Self {
        Self {
            name: "vercel".into(),
            description: "High-contrast monochrome black & pure white with electric blue".into(),
            dark: true,
            canvas_bg: Color::rgb(0, 0, 0),
            canvas_bg_alt: Color::rgb(10, 10, 10),
            surface: Color::rgb(17, 17, 17),
            surface_alt: Color::rgb(26, 26, 26),
            border: Color::rgb(46, 46, 46),
            border_strong: Color::rgb(82, 82, 82),
            text_primary: Color::rgb(255, 255, 255),
            text_secondary: Color::rgb(212, 212, 212),
            text_muted: Color::rgb(161, 161, 170),
            accent: Color::rgb(0, 112, 243),
            accent_alt: Color::rgb(121, 40, 202),
            success: Color::rgb(0, 200, 150),
            warning: Color::rgb(245, 166, 35),
            danger: Color::rgb(255, 51, 102),
            info: Color::rgb(50, 145, 255),
            code_bg: Color::rgb(12, 12, 12),
            chart_palette: [
                Color::rgb(255, 255, 255),
                Color::rgb(0, 112, 243),
                Color::rgb(0, 200, 150),
                Color::rgb(245, 166, 35),
                Color::rgb(255, 51, 102),
                Color::rgb(121, 40, 202),
                Color::rgb(80, 227, 194),
                Color::rgb(161, 161, 170),
            ],
            default_radius: 8.0,
            default_backdrop: BackdropStyle::Grid,
            sketch: false,
        }
    }

    pub fn paper() -> Self {
        Self {
            name: "paper".into(),
            description: "Clean high-legibility light theme for docs, decks, and print PDFs".into(),
            dark: false,
            canvas_bg: Color::rgb(250, 251, 253),
            canvas_bg_alt: Color::rgb(243, 246, 250),
            surface: Color::rgb(255, 255, 255),
            surface_alt: Color::rgb(241, 245, 249),
            border: Color::rgb(226, 232, 240),
            border_strong: Color::rgb(148, 163, 184),
            text_primary: Color::rgb(15, 23, 42),
            text_secondary: Color::rgb(51, 65, 85),
            text_muted: Color::rgb(100, 116, 139),
            accent: Color::rgb(79, 70, 229),
            accent_alt: Color::rgb(2, 132, 199),
            success: Color::rgb(5, 150, 105),
            warning: Color::rgb(217, 119, 6),
            danger: Color::rgb(225, 29, 72),
            info: Color::rgb(2, 132, 199),
            code_bg: Color::rgb(241, 245, 249),
            chart_palette: [
                Color::rgb(79, 70, 229),
                Color::rgb(5, 150, 105),
                Color::rgb(2, 132, 199),
                Color::rgb(217, 119, 6),
                Color::rgb(225, 29, 72),
                Color::rgb(124, 58, 237),
                Color::rgb(13, 148, 136),
                Color::rgb(234, 88, 12),
            ],
            default_radius: 10.0,
            default_backdrop: BackdropStyle::Dots,
            sketch: false,
        }
    }

    pub fn blueprint() -> Self {
        Self {
            name: "blueprint".into(),
            description: "Technical CAD/engineering cyan-on-navy schematic aesthetic".into(),
            dark: true,
            canvas_bg: Color::rgb(10, 25, 47),
            canvas_bg_alt: Color::rgb(13, 35, 66),
            surface: Color::rgb(17, 42, 78),
            surface_alt: Color::rgb(23, 56, 102),
            border: Color::rgb(56, 139, 253),
            border_strong: Color::rgb(125, 211, 252),
            text_primary: Color::rgb(240, 249, 255),
            text_secondary: Color::rgb(186, 230, 253),
            text_muted: Color::rgb(125, 211, 252),
            accent: Color::rgb(56, 189, 248),
            accent_alt: Color::rgb(103, 232, 249),
            success: Color::rgb(52, 211, 153),
            warning: Color::rgb(251, 191, 36),
            danger: Color::rgb(251, 113, 133),
            info: Color::rgb(125, 211, 252),
            code_bg: Color::rgb(8, 20, 38),
            chart_palette: [
                Color::rgb(56, 189, 248),
                Color::rgb(103, 232, 249),
                Color::rgb(52, 211, 153),
                Color::rgb(251, 191, 36),
                Color::rgb(167, 139, 250),
                Color::rgb(251, 113, 133),
                Color::rgb(147, 197, 253),
                Color::rgb(224, 242, 254),
            ],
            default_radius: 4.0,
            default_backdrop: BackdropStyle::Blueprint,
            sketch: false,
        }
    }

    pub fn nord() -> Self {
        Self {
            name: "nord".into(),
            description: "Arctic bluish-slate palette inspired by Nord".into(),
            dark: true,
            canvas_bg: Color::rgb(46, 52, 64),
            canvas_bg_alt: Color::rgb(39, 44, 54),
            surface: Color::rgb(59, 66, 82),
            surface_alt: Color::rgb(67, 76, 94),
            border: Color::rgb(76, 86, 106),
            border_strong: Color::rgb(129, 161, 193),
            text_primary: Color::rgb(236, 239, 244),
            text_secondary: Color::rgb(216, 222, 233),
            text_muted: Color::rgb(159, 174, 197),
            accent: Color::rgb(136, 192, 208),
            accent_alt: Color::rgb(129, 161, 193),
            success: Color::rgb(163, 190, 140),
            warning: Color::rgb(235, 203, 139),
            danger: Color::rgb(191, 97, 106),
            info: Color::rgb(136, 192, 208),
            code_bg: Color::rgb(36, 41, 51),
            chart_palette: [
                Color::rgb(136, 192, 208),
                Color::rgb(163, 190, 140),
                Color::rgb(235, 203, 139),
                Color::rgb(208, 135, 112),
                Color::rgb(180, 142, 173),
                Color::rgb(129, 161, 193),
                Color::rgb(143, 188, 187),
                Color::rgb(191, 97, 106),
            ],
            default_radius: 10.0,
            default_backdrop: BackdropStyle::Dots,
            sketch: false,
        }
    }

    pub fn catppuccin() -> Self {
        Self {
            name: "catppuccin".into(),
            description: "Soothing pastel-on-mocha developer aesthetic".into(),
            dark: true,
            canvas_bg: Color::rgb(24, 24, 37),
            canvas_bg_alt: Color::rgb(30, 30, 46),
            surface: Color::rgb(49, 50, 68),
            surface_alt: Color::rgb(69, 71, 90),
            border: Color::rgb(88, 91, 112),
            border_strong: Color::rgb(147, 153, 178),
            text_primary: Color::rgb(205, 214, 244),
            text_secondary: Color::rgb(186, 194, 222),
            text_muted: Color::rgb(166, 173, 200),
            accent: Color::rgb(203, 166, 247),
            accent_alt: Color::rgb(137, 180, 250),
            success: Color::rgb(166, 227, 161),
            warning: Color::rgb(249, 226, 175),
            danger: Color::rgb(243, 139, 168),
            info: Color::rgb(137, 220, 235),
            code_bg: Color::rgb(17, 17, 27),
            chart_palette: [
                Color::rgb(203, 166, 247),
                Color::rgb(137, 180, 250),
                Color::rgb(166, 227, 161),
                Color::rgb(250, 179, 135),
                Color::rgb(243, 139, 168),
                Color::rgb(148, 226, 213),
                Color::rgb(249, 226, 175),
                Color::rgb(245, 194, 231),
            ],
            default_radius: 12.0,
            default_backdrop: BackdropStyle::Dots,
            sketch: false,
        }
    }

    pub fn solarized() -> Self {
        Self {
            name: "solarized".into(),
            description: "Warm archival cream solarized light precision".into(),
            dark: false,
            canvas_bg: Color::rgb(253, 246, 227),
            canvas_bg_alt: Color::rgb(245, 238, 217),
            surface: Color::rgb(255, 252, 242),
            surface_alt: Color::rgb(238, 232, 213),
            border: Color::rgb(211, 203, 184),
            border_strong: Color::rgb(147, 161, 161),
            text_primary: Color::rgb(7, 54, 66),
            text_secondary: Color::rgb(88, 110, 117),
            text_muted: Color::rgb(101, 123, 131),
            accent: Color::rgb(38, 139, 210),
            accent_alt: Color::rgb(42, 161, 152),
            success: Color::rgb(133, 153, 0),
            warning: Color::rgb(181, 137, 0),
            danger: Color::rgb(220, 50, 47),
            info: Color::rgb(42, 161, 152),
            code_bg: Color::rgb(238, 232, 213),
            chart_palette: [
                Color::rgb(38, 139, 210),
                Color::rgb(42, 161, 152),
                Color::rgb(133, 153, 0),
                Color::rgb(181, 137, 0),
                Color::rgb(203, 75, 22),
                Color::rgb(211, 54, 130),
                Color::rgb(108, 113, 196),
                Color::rgb(220, 50, 47),
            ],
            default_radius: 8.0,
            default_backdrop: BackdropStyle::Paper,
            sketch: false,
        }
    }

    pub fn terminal() -> Self {
        Self {
            name: "terminal".into(),
            description: "Phosphor green & amber CLI retro-modern dark theme".into(),
            dark: true,
            canvas_bg: Color::rgb(6, 10, 8),
            canvas_bg_alt: Color::rgb(10, 18, 14),
            surface: Color::rgb(13, 22, 17),
            surface_alt: Color::rgb(19, 33, 25),
            border: Color::rgb(34, 84, 58),
            border_strong: Color::rgb(52, 211, 153),
            text_primary: Color::rgb(220, 252, 231),
            text_secondary: Color::rgb(134, 239, 172),
            text_muted: Color::rgb(74, 222, 128),
            accent: Color::rgb(34, 197, 94),
            accent_alt: Color::rgb(250, 204, 21),
            success: Color::rgb(74, 222, 128),
            warning: Color::rgb(250, 204, 21),
            danger: Color::rgb(248, 113, 113),
            info: Color::rgb(56, 189, 248),
            code_bg: Color::rgb(4, 8, 6),
            chart_palette: [
                Color::rgb(34, 197, 94),
                Color::rgb(250, 204, 21),
                Color::rgb(45, 212, 191),
                Color::rgb(56, 189, 248),
                Color::rgb(248, 113, 113),
                Color::rgb(163, 230, 53),
                Color::rgb(192, 132, 252),
                Color::rgb(251, 146, 60),
            ],
            default_radius: 6.0,
            default_backdrop: BackdropStyle::Grid,
            sketch: false,
        }
    }

    pub fn editorial() -> Self {
        Self {
            name: "editorial".into(),
            description: "Warm stone magazine & executive report aesthetic with terracotta accent"
                .into(),
            dark: false,
            canvas_bg: Color::rgb(249, 247, 242),
            canvas_bg_alt: Color::rgb(243, 239, 231),
            surface: Color::rgb(255, 254, 251),
            surface_alt: Color::rgb(244, 240, 232),
            border: Color::rgb(222, 214, 201),
            border_strong: Color::rgb(168, 156, 138),
            text_primary: Color::rgb(28, 25, 23),
            text_secondary: Color::rgb(68, 64, 60),
            text_muted: Color::rgb(120, 113, 108),
            accent: Color::rgb(194, 65, 12),
            accent_alt: Color::rgb(15, 118, 110),
            success: Color::rgb(21, 128, 61),
            warning: Color::rgb(180, 83, 9),
            danger: Color::rgb(185, 28, 28),
            info: Color::rgb(15, 118, 110),
            code_bg: Color::rgb(241, 236, 227),
            chart_palette: [
                Color::rgb(194, 65, 12),
                Color::rgb(15, 118, 110),
                Color::rgb(180, 83, 9),
                Color::rgb(30, 64, 175),
                Color::rgb(126, 34, 206),
                Color::rgb(21, 128, 61),
                Color::rgb(190, 24, 93),
                Color::rgb(87, 83, 78),
            ],
            default_radius: 6.0,
            default_backdrop: BackdropStyle::Paper,
            sketch: false,
        }
    }

    pub fn glass() -> Self {
        Self {
            name: "glass".into(),
            description: "Deep cosmic aurora backdrop with translucent frosted panels".into(),
            dark: true,
            canvas_bg: Color::rgb(11, 13, 30),
            canvas_bg_alt: Color::rgb(25, 16, 48),
            surface: Color::rgba(255, 255, 255, 18),
            surface_alt: Color::rgba(255, 255, 255, 30),
            border: Color::rgba(255, 255, 255, 42),
            border_strong: Color::rgba(255, 255, 255, 86),
            text_primary: Color::rgb(255, 255, 255),
            text_secondary: Color::rgb(226, 232, 240),
            text_muted: Color::rgb(165, 180, 252),
            accent: Color::rgb(129, 140, 248),
            accent_alt: Color::rgb(244, 114, 182),
            success: Color::rgb(52, 211, 153),
            warning: Color::rgb(251, 191, 36),
            danger: Color::rgb(251, 113, 133),
            info: Color::rgb(56, 189, 248),
            code_bg: Color::rgba(10, 12, 24, 180),
            chart_palette: [
                Color::rgb(129, 140, 248),
                Color::rgb(244, 114, 182),
                Color::rgb(56, 189, 248),
                Color::rgb(52, 211, 153),
                Color::rgb(251, 191, 36),
                Color::rgb(192, 132, 252),
                Color::rgb(45, 212, 191),
                Color::rgb(251, 146, 60),
            ],
            default_radius: 16.0,
            default_backdrop: BackdropStyle::RadialGlow,
            sketch: false,
        }
    }

    pub fn sketch() -> Self {
        Self {
            name: "sketch".into(),
            description: "Hand-drawn Excalidraw-style whiteboard aesthetic with ink strokes".into(),
            dark: false,
            canvas_bg: Color::rgb(254, 253, 250),
            canvas_bg_alt: Color::rgb(254, 253, 250),
            surface: Color::rgb(255, 255, 255),
            surface_alt: Color::rgb(248, 246, 240),
            border: Color::rgb(30, 41, 59),
            border_strong: Color::rgb(15, 23, 42),
            text_primary: Color::rgb(24, 24, 27),
            text_secondary: Color::rgb(63, 63, 70),
            text_muted: Color::rgb(113, 113, 122),
            accent: Color::rgb(37, 99, 235),
            accent_alt: Color::rgb(124, 58, 237),
            success: Color::rgb(22, 163, 74),
            warning: Color::rgb(217, 119, 6),
            danger: Color::rgb(220, 38, 38),
            info: Color::rgb(14, 165, 233),
            code_bg: Color::rgb(244, 244, 245),
            chart_palette: [
                Color::rgb(59, 130, 246),
                Color::rgb(16, 185, 129),
                Color::rgb(245, 158, 11),
                Color::rgb(239, 68, 68),
                Color::rgb(139, 92, 246),
                Color::rgb(236, 72, 153),
                Color::rgb(20, 184, 166),
                Color::rgb(249, 115, 22),
            ],
            default_radius: 10.0,
            default_backdrop: BackdropStyle::Dots,
            sketch: true,
        }
    }
}
