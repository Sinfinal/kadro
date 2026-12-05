//! Core scene IR, WCAG 2.1 color math, curated themes, vector icons, and starter templates for **Kadro**.
//!
//! ```rust
//! use kadro_core::{Color, Theme, TEMPLATES, ICONS};
//!
//! let theme = Theme::by_name("obsidian");
//! let fixed = Color::parse("#1a1f2e").unwrap().ensure_contrast(theme.surface, 4.5);
//! assert!(fixed.contrast_ratio(theme.surface) >= 4.5);
//! assert_eq!(TEMPLATES.len(), 20);
//! assert!(ICONS.len() >= 150);
//! ```

pub mod color;
pub mod error;
pub mod icons;
pub mod scene;
pub mod templates;
pub mod theme;

pub use color::Color;
pub use error::{KadroError, Result, Span};
pub use icons::{ICONS, IconDef, find_icon, suggest_icons};
pub use scene::*;
pub use templates::{TEMPLATES, TemplateDef, find_template};
pub use theme::{Theme, ThemeOverrides};
