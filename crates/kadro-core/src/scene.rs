use crate::color::Color;
use crate::error::Span;
use crate::theme::{Theme, ThemeOverrides};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Top-level Kadro design document containing one or more artboards (pages/slides/cards).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub theme: String,
    #[serde(default, skip_serializing_if = "ThemeOverrides::is_empty")]
    pub theme_overrides: ThemeOverrides,
    #[serde(default)]
    pub tokens: BTreeMap<String, String>,
    pub artboards: Vec<Artboard>,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            theme: "obsidian".to_string(),
            theme_overrides: ThemeOverrides::default(),
            tokens: BTreeMap::new(),
            artboards: Vec::new(),
        }
    }
}

impl Document {
    /// Resolve the document's active `Theme`, applying any custom Brand Kit `theme_overrides`.
    pub fn resolved_theme(&self) -> Theme {
        Theme::by_name(&self.theme).with_overrides(&self.theme_overrides)
    }
}

/// Decorative background overlay pattern on an artboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackdropStyle {
    #[default]
    None,
    Dots,
    Grid,
    Blueprint,
    Cross,
    RadialGlow,
    Paper,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artboard {
    pub id: String,
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub background: Paint,
    #[serde(default)]
    pub backdrop: BackdropStyle,
    #[serde(default)]
    pub padding: Edges,
    #[serde(default = "default_gap")]
    pub gap: f32,
    #[serde(default)]
    pub direction: FlexDirection,
    #[serde(default)]
    pub justify: JustifyContent,
    #[serde(default)]
    pub align: AlignItems,
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub sketch: bool,
    #[serde(default)]
    pub children: Vec<Node>,
    #[serde(default)]
    pub connectors: Vec<Connector>,
    #[serde(default)]
    pub span: Option<Span>,
}

fn default_gap() -> f32 {
    16.0
}

impl Artboard {
    pub fn new(name: impl Into<String>, width: f32, height: f32) -> Self {
        let name_s = name.into();
        let id = slugify(&name_s);
        Self {
            id,
            name: name_s,
            width,
            height,
            background: Paint::None,
            backdrop: BackdropStyle::None,
            padding: Edges::all(32.0),
            gap: 16.0,
            direction: FlexDirection::Column,
            justify: JustifyContent::Start,
            align: AlignItems::Stretch,
            theme: None,
            sketch: false,
            children: Vec::new(),
            connectors: Vec::new(),
            span: None,
        }
    }
}

pub fn slugify(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_dash = false;
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_end_matches('-').to_string();
    if trimmed.is_empty() {
        "artboard".to_string()
    } else {
        trimmed
    }
}

/// Fill or stroke paint (solid color, linear gradient, radial gradient, or none).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Paint {
    #[default]
    None,
    Solid {
        color: Color,
    },
    LinearGradient {
        angle: f32,
        stops: Vec<GradientStop>,
    },
    RadialGradient {
        cx: f32,
        cy: f32,
        r: f32,
        stops: Vec<GradientStop>,
    },
}

impl Paint {
    pub fn solid(color: Color) -> Self {
        Self::Solid { color }
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    /// Representative solid color (used for WCAG contrast checks & fallbacks).
    pub fn representative_color(&self) -> Option<Color> {
        match self {
            Self::None => None,
            Self::Solid { color } => {
                if color.a == 0 {
                    None
                } else {
                    Some(*color)
                }
            }
            Self::LinearGradient { stops, .. } | Self::RadialGradient { stops, .. } => {
                if stops.is_empty() {
                    None
                } else if stops.len() == 1 {
                    Some(stops[0].color)
                } else {
                    Some(stops[0].color.mix(stops[stops.len() - 1].color, 0.5))
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GradientStop {
    pub offset: f32, // 0.0 ..= 1.0
    pub color: Color,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Edges {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Edges {
    pub const ZERO: Self = Self {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };

    pub const fn all(v: f32) -> Self {
        Self {
            top: v,
            right: v,
            bottom: v,
            left: v,
        }
    }

    pub const fn xy(x: f32, y: f32) -> Self {
        Self {
            top: y,
            right: x,
            bottom: y,
            left: x,
        }
    }

    pub fn is_zero(&self) -> bool {
        self.top == 0.0 && self.right == 0.0 && self.bottom == 0.0 && self.left == 0.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlexDirection {
    Row,
    #[default]
    Column,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JustifyContent {
    #[default]
    Start,
    Center,
    End,
    Between,
    Around,
    Evenly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlignItems {
    Start,
    Center,
    End,
    #[default]
    Stretch,
    Baseline,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(tag = "unit", content = "value", rename_all = "snake_case")]
pub enum DimensionValue {
    #[default]
    Auto,
    Px(f32),
    Percent(f32),
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LayoutStyle {
    #[serde(default)]
    pub width: DimensionValue,
    #[serde(default)]
    pub height: DimensionValue,
    #[serde(default)]
    pub min_width: DimensionValue,
    #[serde(default)]
    pub min_height: DimensionValue,
    #[serde(default)]
    pub max_width: DimensionValue,
    #[serde(default)]
    pub max_height: DimensionValue,
    #[serde(default)]
    pub padding: Edges,
    #[serde(default)]
    pub margin: Edges,
    #[serde(default)]
    pub gap: Option<f32>,
    #[serde(default)]
    pub row_gap: Option<f32>,
    #[serde(default)]
    pub col_gap: Option<f32>,
    #[serde(default)]
    pub direction: Option<FlexDirection>,
    #[serde(default)]
    pub wrap: bool,
    #[serde(default)]
    pub justify: Option<JustifyContent>,
    #[serde(default)]
    pub align: Option<AlignItems>,
    #[serde(default)]
    pub align_self: Option<AlignItems>,
    #[serde(default)]
    pub grow: f32,
    #[serde(default)]
    pub shrink: Option<f32>,
    #[serde(default)]
    pub col_span: Option<u16>,
    #[serde(default)]
    pub row_span: Option<u16>,
    /// Absolute positioning relative to parent artboard/container (when `pos=x,y` is set).
    #[serde(default)]
    pub absolute: bool,
    #[serde(default)]
    pub x: Option<f32>,
    #[serde(default)]
    pub y: Option<f32>,
    #[serde(default)]
    pub right: Option<f32>,
    #[serde(default)]
    pub bottom: Option<f32>,
    #[serde(default)]
    pub aspect_ratio: Option<f32>,
    #[serde(default)]
    pub clip: bool,
    /// Mark node as an intentional overlay (exempt from sibling overlap lint).
    #[serde(default)]
    pub overlay: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Shadow {
    pub dx: f32,
    pub dy: f32,
    pub blur: f32,
    pub color: Color,
}

impl Shadow {
    pub fn preset(name: &str, dark_theme: bool) -> Option<Self> {
        let base_alpha = if dark_theme { 0.45 } else { 0.14 };
        match name {
            "none" => None,
            "sm" => Some(Self {
                dx: 0.0,
                dy: 2.0,
                blur: 6.0,
                color: Color::BLACK.with_alpha(base_alpha * 0.7),
            }),
            "md" => Some(Self {
                dx: 0.0,
                dy: 6.0,
                blur: 16.0,
                color: Color::BLACK.with_alpha(base_alpha),
            }),
            "lg" => Some(Self {
                dx: 0.0,
                dy: 14.0,
                blur: 32.0,
                color: Color::BLACK.with_alpha(base_alpha * 1.15),
            }),
            "xl" => Some(Self {
                dx: 0.0,
                dy: 22.0,
                blur: 48.0,
                color: Color::BLACK.with_alpha(base_alpha * 1.3),
            }),
            "glow" => Some(Self {
                dx: 0.0,
                dy: 0.0,
                blur: 24.0,
                color: Color::rgb(99, 102, 241).with_alpha(0.35),
            }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisualStyle {
    #[serde(default)]
    pub fill: Paint,
    #[serde(default)]
    pub stroke: Option<Color>,
    #[serde(default)]
    pub stroke_width: f32,
    #[serde(default)]
    pub stroke_dash: Option<String>,
    #[serde(default)]
    pub radius: f32,
    #[serde(default = "default_opacity")]
    pub opacity: f32,
    #[serde(default)]
    pub shadow: Option<Shadow>,
    #[serde(default)]
    pub shadow_preset: Option<String>,
    #[serde(default)]
    pub rotation: f32,
    #[serde(default)]
    pub blur: f32,
    #[serde(default)]
    pub sketch: Option<bool>,
    #[serde(default)]
    pub accent_bar: Option<Color>,
}

fn default_opacity() -> f32 {
    1.0
}

impl Default for VisualStyle {
    fn default() -> Self {
        Self {
            fill: Paint::None,
            stroke: None,
            stroke_width: 0.0,
            stroke_dash: None,
            radius: 0.0,
            opacity: 1.0,
            shadow: None,
            shadow_preset: None,
            rotation: 0.0,
            blur: 0.0,
            sketch: None,
            accent_bar: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontFamily {
    #[default]
    Sans,
    Mono,
    Serif,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Typography {
    pub size: f32,
    pub weight: u16,
    pub color: Option<Color>,
    pub family: FontFamily,
    pub align: TextAlign,
    pub line_height: f32,
    pub letter_spacing: f32,
    pub max_lines: Option<usize>,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub uppercase: bool,
}

impl Default for Typography {
    fn default() -> Self {
        Self {
            size: 15.0,
            weight: 400,
            color: None,
            family: FontFamily::Sans,
            align: TextAlign::Left,
            line_height: 1.4,
            letter_spacing: 0.0,
            max_lines: None,
            italic: false,
            underline: false,
            strikethrough: false,
            uppercase: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowStyle {
    #[default]
    Mac,
    Terminal,
    Browser,
    Phone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChartKind {
    #[default]
    Bar,
    HBar,
    Line,
    Area,
    Donut,
    Spark,
    Radar,
    Heatmap,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartSeries {
    pub name: String,
    pub values: Vec<f64>,
    #[serde(default)]
    pub color: Option<Color>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartSpec {
    pub kind: ChartKind,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub series: Vec<ChartSeries>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default = "default_true")]
    pub show_values: bool,
    #[serde(default = "default_true")]
    pub show_grid: bool,
    #[serde(default)]
    pub show_legend: bool,
    #[serde(default)]
    pub colors: Vec<Color>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "snake_case")]
pub enum ShapeKind {
    Rect,
    Circle,
    Ellipse,
    Polygon {
        sides: u32,
    },
    Star {
        points: u32,
        inner_ratio: f32,
    },
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    },
    Path {
        d: String,
        viewbox: Option<(f32, f32)>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageFit {
    #[default]
    Cover,
    Contain,
    Fill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalloutKind {
    #[default]
    Info,
    Tip,
    Warning,
    Danger,
    Note,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimelineStatus {
    Done,
    #[default]
    Active,
    Planned,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelineItem {
    pub date: String,
    pub title: String,
    #[serde(default)]
    pub desc: Option<String>,
    #[serde(default)]
    pub status: TimelineStatus,
    #[serde(default)]
    pub color: Option<Color>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepItem {
    pub title: String,
    #[serde(default)]
    pub desc: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KanbanCard {
    pub title: String,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub meta: Option<String>,
    #[serde(default)]
    pub color: Option<Color>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KanbanColumn {
    pub title: String,
    #[serde(default)]
    pub color: Option<Color>,
    #[serde(default)]
    pub cards: Vec<KanbanCard>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NodeKind {
    Row,
    Col,
    Grid {
        cols: u16,
        #[serde(default)]
        rows: Option<u16>,
    },
    Stack,
    Card,
    Frame,
    Spacer,
    Divider {
        #[serde(default)]
        vertical: bool,
    },
    Text {
        content: String,
        #[serde(default)]
        typo: Typography,
    },
    Badge {
        label: String,
        #[serde(default)]
        icon: Option<String>,
        #[serde(default)]
        color: Option<Color>,
        #[serde(default)]
        size: f32,
    },
    Kbd {
        keys: String,
    },
    Icon {
        name: String,
        #[serde(default)]
        color: Option<Color>,
        #[serde(default = "default_icon_size")]
        size: f32,
        #[serde(default = "default_icon_stroke")]
        stroke_width: f32,
    },
    Avatar {
        initials: String,
        #[serde(default)]
        size: f32,
        #[serde(default)]
        color: Option<Color>,
        #[serde(default)]
        status: Option<Color>,
    },
    Progress {
        value: f32,
        #[serde(default = "default_progress_max")]
        max: f32,
        #[serde(default)]
        label: Option<String>,
        #[serde(default)]
        color: Option<Color>,
        #[serde(default)]
        ring: bool,
    },
    Code {
        language: String,
        code: String,
        #[serde(default)]
        title: Option<String>,
        #[serde(default = "default_true")]
        line_numbers: bool,
        #[serde(default)]
        highlight_lines: Vec<usize>,
        #[serde(default = "default_code_size")]
        font_size: f32,
    },
    Window {
        style: WindowStyle,
        #[serde(default)]
        title: String,
        #[serde(default)]
        url: Option<String>,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
        #[serde(default = "default_true")]
        zebra: bool,
        #[serde(default)]
        compact: bool,
    },
    Chart(ChartSpec),
    Shape(ShapeKind),
    Image {
        src: String,
        #[serde(default)]
        fit: ImageFit,
    },
    /// Pure-Rust vector QR code with optional caption label.
    Qr {
        data: String,
        #[serde(default = "default_qr_size")]
        size: f32,
        #[serde(default)]
        fg: Option<Color>,
        #[serde(default)]
        bg: Option<Color>,
        #[serde(default)]
        label: Option<String>,
    },
    /// Styled left-accent alert box container (`info`, `tip`, `warning`, `danger`, `note`).
    Callout {
        #[serde(default)]
        variant: CalloutKind,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        icon: Option<String>,
        #[serde(default)]
        color: Option<Color>,
    },
    /// Horizontal or vertical product roadmap / release milestone track.
    Timeline {
        items: Vec<TimelineItem>,
        #[serde(default = "default_true")]
        horizontal: bool,
    },
    /// Developer file & directory tree card with optional inline `# comment` annotations.
    Tree {
        #[serde(default)]
        title: Option<String>,
        items: Vec<String>,
        #[serde(default = "default_code_size")]
        font_size: f32,
    },
    /// Unified KPI metric card with delta pill and optional inline trend sparkline.
    Stat {
        label: String,
        value: String,
        #[serde(default)]
        delta: Option<String>,
        #[serde(default)]
        trend: Vec<f64>,
        #[serde(default)]
        color: Option<Color>,
        #[serde(default)]
        icon: Option<String>,
    },
    /// Editorial pull-quote / testimonial card with attribution and optional avatar.
    Quote {
        text: String,
        #[serde(default)]
        author: Option<String>,
        #[serde(default)]
        role: Option<String>,
        #[serde(default)]
        avatar: Option<String>,
        #[serde(default)]
        color: Option<Color>,
    },
    /// Numbered horizontal or vertical process stepper / onboarding flow.
    Steps {
        items: Vec<StepItem>,
        #[serde(default)]
        active: Option<usize>,
        #[serde(default = "default_true")]
        horizontal: bool,
        #[serde(default)]
        color: Option<Color>,
    },
    /// Multi-column engineering Kanban / sprint board.
    Kanban {
        columns: Vec<KanbanColumn>,
    },
}

fn default_icon_size() -> f32 {
    20.0
}
fn default_icon_stroke() -> f32 {
    1.8
}
fn default_progress_max() -> f32 {
    100.0
}
fn default_code_size() -> f32 {
    13.0
}
fn default_qr_size() -> f32 {
    104.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    #[serde(default)]
    pub layout: LayoutStyle,
    #[serde(default)]
    pub style: VisualStyle,
    #[serde(default)]
    pub children: Vec<Node>,
    #[serde(default)]
    pub span: Option<Span>,
}

impl Node {
    pub fn new(id: impl Into<String>, kind: NodeKind) -> Self {
        Self {
            id: id.into(),
            kind,
            layout: LayoutStyle::default(),
            style: VisualStyle::default(),
            children: Vec::new(),
            span: None,
        }
    }

    /// Convenience constructor for a plain styled text node.
    pub fn text(id: impl Into<String>, content: impl Into<String>) -> Self {
        Self::new(
            id,
            NodeKind::Text {
                content: content.into(),
                typo: Typography::default(),
            },
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectorStyle {
    #[default]
    Orthogonal,
    Curved,
    Straight,
    Elbow,
    Sketch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArrowKind {
    #[default]
    End,
    Start,
    Both,
    None,
    Diamond,
    Circle,
    Crow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorSide {
    #[default]
    Auto,
    Top,
    Right,
    Bottom,
    Left,
    Center,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Connector {
    pub id: String,
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub style: ConnectorStyle,
    #[serde(default)]
    pub arrow: ArrowKind,
    #[serde(default)]
    pub from_side: AnchorSide,
    #[serde(default)]
    pub to_side: AnchorSide,
    #[serde(default)]
    pub color: Option<Color>,
    #[serde(default = "default_connector_stroke")]
    pub stroke_width: f32,
    #[serde(default)]
    pub dashed: bool,
    #[serde(default = "default_curve")]
    pub curve_radius: f32,
    #[serde(default)]
    pub span: Option<Span>,
}

fn default_connector_stroke() -> f32 {
    2.0
}
fn default_curve() -> f32 {
    10.0
}
