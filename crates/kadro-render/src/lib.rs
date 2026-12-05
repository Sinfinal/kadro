//! Pure-Rust strict SVG 1.1 emitter, 8-type vector chart engine, QR/widget renderer,
//! and optional Retina PNG (`resvg`), Vector PDF (`svg2pdf`), and SSIM visual diff backends.
//!
//! ```rust
//! use kadro_core::{Artboard, Document, Node};
//! use kadro_layout::solve_document;
//! use kadro_render::{SvgOptions, render_artboard_svg};
//!
//! let mut ab = Artboard::new("Card", 640.0, 320.0);
//! ab.children.push(Node::text("t1", "Zero Chromium"));
//! let doc = Document {
//!     theme: "obsidian".into(),
//!     tokens: Default::default(),
//!     artboards: vec![ab],
//! };
//! let layout = solve_document(&doc).unwrap();
//! let svg = render_artboard_svg(&layout.artboards[0], &SvgOptions::default());
//! assert!(svg.starts_with("<svg ") && !svg.contains("rgba("));
//! ```

pub mod charts;
pub mod diff;
pub mod highlight;
#[cfg(feature = "raster")]
pub mod raster;
pub mod sketch;
pub mod svg;

pub use diff::{LayoutDiffItem, SemanticDiffReport, diff_layouts};
#[cfg(feature = "raster")]
pub use diff::{PixelDiffReport, diff_png_bytes};
#[cfg(feature = "raster")]
pub use raster::{render_artboard_png, render_document_pdf, svg_to_png_bytes};
pub use svg::{SvgOptions, render_artboard_svg};
