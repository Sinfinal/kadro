//! Pure-Rust visual pixel diff (SSIM, MAE, RMSE, changed bbox + highlighted heatmap PNG)
//! and semantic layout-tree diff engine.

#[cfg(feature = "raster")]
use kadro_core::{KadroError, Result};
#[cfg(feature = "raster")]
use kadro_layout::Rect;
use kadro_layout::{LayoutArtboard, LayoutNode};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
#[cfg(feature = "raster")]
use std::io::Cursor;

#[cfg(feature = "raster")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PixelDiffReport {
    pub width: u32,
    pub height: u32,
    pub dimension_mismatch: bool,
    /// Structural Similarity Index (`1.0` = identical, `0.0` = completely different).
    pub ssim: f64,
    /// Mean Absolute Error across RGB channels (`0.0..=255.0`).
    pub mae: f64,
    /// Percentage of pixels whose max channel delta exceeds threshold (`0.0..=100.0`).
    pub changed_percent: f64,
    pub changed_pixels: u64,
    pub total_pixels: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_region: Option<Rect>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutDiffItem {
    pub node_id: String,
    pub change: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticDiffReport {
    pub identical: bool,
    pub changes: Vec<LayoutDiffItem>,
}

/// Compare two PNG images pixel-by-pixel, returning SSIM/MAE metrics and a visual diff heatmap PNG.
#[cfg(feature = "raster")]
pub fn diff_png_bytes(a_png: &[u8], b_png: &[u8]) -> Result<(PixelDiffReport, Vec<u8>)> {
    let (aw, ah, a_rgba) = decode_png_rgba(a_png)?;
    let (bw, bh, b_rgba) = decode_png_rgba(b_png)?;

    let w = aw.max(bw);
    let h = ah.max(bh);
    let mismatch = aw != bw || ah != bh;

    let mut diff_img = vec![0u8; (w as usize) * (h as usize) * 4];
    let mut sum_abs = 0.0f64;
    let mut changed_pixels = 0u64;
    let mut min_x = u32::MAX;
    let mut min_y = u32::MAX;
    let mut max_x = 0u32;
    let mut max_y = 0u32;

    // Global luminance stats for fast SSIM
    let mut sum_a = 0.0f64;
    let mut sum_b = 0.0f64;
    let mut sum_a2 = 0.0f64;
    let mut sum_b2 = 0.0f64;
    let mut sum_ab = 0.0f64;

    let total = (w as u64) * (h as u64);
    for y in 0..h {
        for x in 0..w {
            let pa = sample_rgba(&a_rgba, aw, ah, x, y);
            let pb = sample_rgba(&b_rgba, bw, bh, x, y);
            let dr = (pa[0] as i32 - pb[0] as i32).abs();
            let dg = (pa[1] as i32 - pb[1] as i32).abs();
            let db = (pa[2] as i32 - pb[2] as i32).abs();
            let max_d = dr.max(dg).max(db);
            sum_abs += (dr + dg + db) as f64 / 3.0;

            let la = 0.299 * pa[0] as f64 + 0.587 * pa[1] as f64 + 0.114 * pa[2] as f64;
            let lb = 0.299 * pb[0] as f64 + 0.587 * pb[1] as f64 + 0.114 * pb[2] as f64;
            sum_a += la;
            sum_b += lb;
            sum_a2 += la * la;
            sum_b2 += lb * lb;
            sum_ab += la * lb;

            let idx = ((y as usize) * (w as usize) + (x as usize)) * 4;
            if max_d > 4 {
                changed_pixels += 1;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
                // Vivid magenta highlight proportional to intensity
                let boost = ((max_d as f32 / 64.0).clamp(0.45, 1.0) * 255.0) as u8;
                diff_img[idx] = 244;
                diff_img[idx + 1] = 63;
                diff_img[idx + 2] = boost.max(120);
                diff_img[idx + 3] = 255;
            } else {
                // Dimmed grayscale context so unchanged areas stay recognizable
                let gray = (lb * 0.28) as u8;
                diff_img[idx] = gray;
                diff_img[idx + 1] = gray;
                diff_img[idx + 2] = gray;
                diff_img[idx + 3] = 255;
            }
        }
    }

    let n = total.max(1) as f64;
    let mu_a = sum_a / n;
    let mu_b = sum_b / n;
    let var_a = (sum_a2 / n - mu_a * mu_a).max(0.0);
    let var_b = (sum_b2 / n - mu_b * mu_b).max(0.0);
    let cov_ab = sum_ab / n - mu_a * mu_b;
    let c1 = (0.01 * 255.0_f64).powi(2);
    let c2 = (0.03 * 255.0_f64).powi(2);
    let ssim = (((2.0 * mu_a * mu_b + c1) * (2.0 * cov_ab + c2))
        / ((mu_a * mu_a + mu_b * mu_b + c1) * (var_a + var_b + c2)))
        .clamp(0.0, 1.0);

    let changed_region = if changed_pixels > 0 {
        Some(Rect::new(
            min_x as f32,
            min_y as f32,
            (max_x - min_x + 1) as f32,
            (max_y - min_y + 1) as f32,
        ))
    } else {
        None
    };

    let diff_png = encode_png_rgba(w, h, &diff_img)?;

    let report = PixelDiffReport {
        width: w,
        height: h,
        dimension_mismatch: mismatch,
        ssim,
        mae: sum_abs / n,
        changed_percent: (changed_pixels as f64 / n) * 100.0,
        changed_pixels,
        total_pixels: total,
        changed_region,
    };

    Ok((report, diff_png))
}

/// Compare two solved `LayoutArtboard`s semantically (added/removed/moved/resized nodes).
pub fn diff_layouts(a: &LayoutArtboard, b: &LayoutArtboard) -> SemanticDiffReport {
    let map_a: HashMap<&str, &LayoutNode> = a
        .flatten_nodes()
        .into_iter()
        .map(|n| (n.id.as_str(), n))
        .collect();
    let map_b: HashMap<&str, &LayoutNode> = b
        .flatten_nodes()
        .into_iter()
        .map(|n| (n.id.as_str(), n))
        .collect();

    let mut changes = Vec::new();
    for (&id, na) in &map_a {
        match map_b.get(id) {
            None => changes.push(LayoutDiffItem {
                node_id: id.to_string(),
                change: "removed".into(),
                detail: format!("Removed node (was {:.0}×{:.0})", na.rect.w, na.rect.h),
            }),
            Some(nb) => {
                let dx = nb.rect.x - na.rect.x;
                let dy = nb.rect.y - na.rect.y;
                let dw = nb.rect.w - na.rect.w;
                let dh = nb.rect.h - na.rect.h;
                if dx.abs() > 1.0 || dy.abs() > 1.0 {
                    changes.push(LayoutDiffItem {
                        node_id: id.to_string(),
                        change: "moved".into(),
                        detail: format!("Moved by (Δx={dx:+.1}, Δy={dy:+.1})"),
                    });
                }
                if dw.abs() > 1.0 || dh.abs() > 1.0 {
                    changes.push(LayoutDiffItem {
                        node_id: id.to_string(),
                        change: "resized".into(),
                        detail: format!("Resized by (Δw={dw:+.1}, Δh={dh:+.1})"),
                    });
                }
            }
        }
    }
    for (&id, nb) in &map_b {
        if !map_a.contains_key(id) {
            changes.push(LayoutDiffItem {
                node_id: id.to_string(),
                change: "added".into(),
                detail: format!(
                    "Added at ({:.0},{:.0}) {:.0}×{:.0}",
                    nb.rect.x, nb.rect.y, nb.rect.w, nb.rect.h
                ),
            });
        }
    }
    changes.sort_by(|x, y| x.node_id.cmp(&y.node_id));
    SemanticDiffReport {
        identical: changes.is_empty(),
        changes,
    }
}

#[cfg(feature = "raster")]
fn sample_rgba(buf: &[u8], w: u32, h: u32, x: u32, y: u32) -> [u8; 4] {
    if x >= w || y >= h {
        return [0, 0, 0, 0];
    }
    let i = ((y as usize) * (w as usize) + (x as usize)) * 4;
    [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]
}

#[cfg(feature = "raster")]
fn decode_png_rgba(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>)> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|e| KadroError::Render(format!("PNG decode error: {e}")))?;
    let mut buf = vec![0u8; reader.output_buffer_size().unwrap_or(0)];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| KadroError::Render(format!("PNG frame error: {e}")))?;
    let raw = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => raw.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in raw.as_chunks::<3>().0 {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in raw.as_chunks::<2>().0 {
                out.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for &g in raw {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        _ => return Err(KadroError::Render("Unsupported PNG color type".into())),
    };
    Ok((info.width, info.height, rgba))
}

#[cfg(feature = "raster")]
fn encode_png_rgba(w: u32, h: u32, rgba: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, w, h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| KadroError::Render(format!("PNG header error: {e}")))?;
        writer
            .write_image_data(rgba)
            .map_err(|e| KadroError::Render(format!("PNG write error: {e}")))?;
    }
    Ok(out)
}
