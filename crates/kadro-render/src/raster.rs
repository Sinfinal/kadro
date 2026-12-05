use crate::svg::{SvgOptions, render_artboard_svg};
use kadro_core::{KadroError, Result};
use kadro_layout::{LayoutArtboard, LayoutDocument, embedded_font_blobs, needs_system_fonts};
use pdf_writer::{Finish, Name, Pdf, Rect as PdfRect, Ref};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, OnceLock};

/// Ultra-fast embedded-only font database (<2ms cold init, zero OS font scanning!).
fn embedded_fontdb() -> Arc<fontdb::Database> {
    static DB: OnceLock<Arc<fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = fontdb::Database::new();
        for blob in embedded_font_blobs() {
            db.load_font_data(blob.to_vec());
        }
        db.set_sans_serif_family("IBM Plex Sans");
        db.set_monospace_family("JetBrains Mono");
        Arc::new(db)
    })
    .clone()
}

/// Lazy system-font fallback database (only initialized when CJK/Arabic/emoji text is encountered).
fn system_fallback_fontdb() -> Arc<fontdb::Database> {
    static DB: OnceLock<Arc<fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = (*embedded_fontdb()).clone();
        db.load_system_fonts();
        Arc::new(db)
    })
    .clone()
}

fn build_fontdb(svg: &str, extra_font_dir: Option<&Path>) -> Arc<fontdb::Database> {
    let base = if needs_system_fonts(svg) {
        system_fallback_fontdb()
    } else {
        embedded_fontdb()
    };
    if let Some(dir) = extra_font_dir {
        let mut db = (*base).clone();
        db.load_fonts_dir(dir);
        Arc::new(db)
    } else {
        base
    }
}

fn parse_usvg_tree(svg: &str, fontdb: Arc<fontdb::Database>) -> Result<usvg::Tree> {
    let opt = usvg::Options {
        fontdb,
        font_family: "IBM Plex Sans".to_string(),
        ..Default::default()
    };
    usvg::Tree::from_str(svg, &opt).map_err(|e| KadroError::Render(format!("SVG parse error: {e}")))
}

/// Rasterize an SVG string directly to Retina PNG bytes in pure Rust (`resvg` + `tiny-skia`).
pub fn svg_to_png_bytes(svg: &str, scale: f32, font_dir: Option<&Path>) -> Result<Vec<u8>> {
    let scale = scale.clamp(0.25, 4.0);
    let tree = parse_usvg_tree(svg, build_fontdb(svg, font_dir))?;
    let size = tree.size();
    let pw = ((size.width() * scale).ceil() as u32).max(1);
    let ph = ((size.height() * scale).ceil() as u32).max(1);

    let mut pixmap = tiny_skia::Pixmap::new(pw, ph)
        .ok_or_else(|| KadroError::Render(format!("Failed to allocate {pw}×{ph} pixmap")))?;
    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    pixmap
        .encode_png()
        .map_err(|e| KadroError::Render(format!("PNG encode error: {e}")))
}

/// Render a solved `LayoutArtboard` directly to PNG bytes.
pub fn render_artboard_png(
    ab: &LayoutArtboard,
    scale: f32,
    opts: &SvgOptions,
    font_dir: Option<&Path>,
) -> Result<Vec<u8>> {
    let svg = render_artboard_svg(ab, opts);
    svg_to_png_bytes(&svg, scale, font_dir)
}

/// Render an entire multi-artboard `LayoutDocument` into a crisp multi-page Vector PDF in pure Rust!
pub fn render_document_pdf(
    layout: &LayoutDocument,
    opts: &SvgOptions,
    font_dir: Option<&Path>,
) -> Result<Vec<u8>> {
    if layout.artboards.is_empty() {
        return Err(KadroError::Export("Document contains no artboards".into()));
    }
    let conv_opts = svg2pdf::ConversionOptions::default();

    // Single artboard fast path via svg2pdf::to_pdf
    if layout.artboards.len() == 1 {
        let svg = render_artboard_svg(&layout.artboards[0], opts);
        let db = build_fontdb(&svg, font_dir);
        let tree = parse_usvg_tree(&svg, db)?;
        return svg2pdf::to_pdf(&tree, conv_opts, svg2pdf::PageOptions::default())
            .map_err(|e| KadroError::Export(format!("PDF export error: {e}")));
    }

    // Multi-artboard vector PDF assembly using `pdf-writer` + `svg2pdf::to_chunk` with unique ref renumbering
    let mut pdf = Pdf::new();
    let mut alloc = Ref::new(1);
    let catalog_id = alloc.bump();
    let pages_id = alloc.bump();

    let mut page_ids = Vec::with_capacity(layout.artboards.len());
    let mut page_records = Vec::with_capacity(layout.artboards.len());

    for ab in &layout.artboards {
        let svg = render_artboard_svg(ab, opts);
        let db = build_fontdb(&svg, font_dir);
        let tree = parse_usvg_tree(&svg, db)?;
        let (raw_chunk, raw_xobj_id) = svg2pdf::to_chunk(&tree, conv_opts)
            .map_err(|e| KadroError::Export(format!("PDF page `{}` error: {e}", ab.name)))?;

        let mut map = HashMap::new();
        let chunk = raw_chunk.renumber(|old| *map.entry(old).or_insert_with(|| alloc.bump()));
        let xobj_id = *map.get(&raw_xobj_id).ok_or_else(|| {
            KadroError::Export("Missing PDF XObject ref after renumbering".into())
        })?;

        let page_id = alloc.bump();
        let content_id = alloc.bump();

        page_ids.push(page_id);
        page_records.push((ab.width, ab.height, chunk, xobj_id, page_id, content_id));
    }

    pdf.catalog(catalog_id).pages(pages_id);
    pdf.pages(pages_id)
        .kids(page_ids.iter().copied())
        .count(page_ids.len() as i32);

    for (w, h, chunk, xobj_id, page_id, content_id) in page_records {
        // Convert 96 DPI CSS px -> 72 DPI PDF pt (0.75 scale)
        let pt_w = w * 0.75;
        let pt_h = h * 0.75;
        pdf.extend(&chunk);

        let mut content = pdf_writer::Content::new();
        content.save_state();
        content.transform([pt_w, 0.0, 0.0, pt_h, 0.0, 0.0]);
        content.x_object(Name(b"KadroPage"));
        content.restore_state();
        pdf.stream(content_id, &content.finish());

        let mut page = pdf.page(page_id);
        page.parent(pages_id);
        page.media_box(PdfRect::new(0.0, 0.0, pt_w, pt_h));
        page.contents(content_id);
        page.resources()
            .x_objects()
            .pair(Name(b"KadroPage"), xobj_id);
        page.finish();
    }

    Ok(pdf.finish())
}
