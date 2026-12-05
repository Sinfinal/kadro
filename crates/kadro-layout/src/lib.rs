//! Flexbox & CSS Grid layout solver (`taffy`), cached OFL font shaping with CJK kinsoku wrapping,
//! and obstacle-avoiding orthogonal connector router for **Kadro**.
//!
//! ```rust
//! use kadro_core::{Artboard, Document, Node};
//! use kadro_layout::solve_document;
//!
//! let mut ab = Artboard::new("Demo", 800.0, 400.0);
//! ab.children.push(Node::text("t1", "Hello Flexbox"));
//! let doc = Document {
//!     theme: "obsidian".into(),
//!     tokens: Default::default(),
//!     artboards: vec![ab],
//! };
//! let layout = solve_document(&doc).unwrap();
//! assert_eq!(layout.artboards[0].nodes.len(), 1);
//! assert!(layout.artboards[0].nodes[0].rect.w > 0.0);
//! ```

pub mod fonts;
pub mod router;
pub mod solver;

pub use fonts::{
    WrappedText, css_font_family, embedded_font_blobs, measure_line_width, needs_system_fonts,
    wrap_text,
};
pub use router::{Rect, RoutedConnector, route_connectors};
pub use solver::{
    LayoutArtboard, LayoutDocument, LayoutNode, solve_artboard, solve_document,
    window_chrome_padding,
};
