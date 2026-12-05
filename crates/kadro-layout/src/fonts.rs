use kadro_core::FontFamily;
use std::sync::OnceLock;
use ttf_parser::Face;

pub const IBM_PLEX_SANS_REGULAR: &[u8] =
    include_bytes!("../../../assets/fonts/IBMPlexSans-Regular.ttf");
pub const IBM_PLEX_SANS_SEMIBOLD: &[u8] =
    include_bytes!("../../../assets/fonts/IBMPlexSans-SemiBold.ttf");
pub const IBM_PLEX_SANS_BOLD: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexSans-Bold.ttf");
pub const JETBRAINS_MONO_REGULAR: &[u8] =
    include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf");
pub const JETBRAINS_MONO_BOLD: &[u8] =
    include_bytes!("../../../assets/fonts/JetBrainsMono-Bold.ttf");

/// All embedded OFL font bytes so layout and renderer share 100% identical typography.
pub fn embedded_font_blobs() -> &'static [&'static [u8]] {
    static BLOBS: [&[u8]; 5] = [
        IBM_PLEX_SANS_REGULAR,
        IBM_PLEX_SANS_SEMIBOLD,
        IBM_PLEX_SANS_BOLD,
        JETBRAINS_MONO_REGULAR,
        JETBRAINS_MONO_BOLD,
    ];
    &BLOBS
}

pub fn css_font_family(family: FontFamily) -> &'static str {
    match family {
        FontFamily::Sans => {
            "'IBM Plex Sans', 'PingFang SC', 'Microsoft YaHei', 'Noto Sans CJK SC', 'Hiragino Sans', 'Segoe UI', system-ui, sans-serif"
        }
        FontFamily::Mono => {
            "'JetBrains Mono', 'Cascadia Mono', 'PingFang SC', 'Microsoft YaHei', Consolas, monospace"
        }
        FontFamily::Serif => "Georgia, 'IBM Plex Sans', 'Songti SC', 'SimSun', serif",
    }
}

/// Cached parsed TTF face with O(1) precomputed normalized ASCII advance table.
struct CachedFontMetrics {
    face: Option<Face<'static>>,
    upem: f32,
    /// Normalized advance (`advance / upem`) for ASCII bytes `0..128`.
    ascii_adv: [f32; 128],
}

impl CachedFontMetrics {
    fn new(data: &'static [u8]) -> Self {
        let face = Face::parse(data, 0).ok();
        let upem = face
            .as_ref()
            .map(|f| f.units_per_em().max(1) as f32)
            .unwrap_or(1000.0);
        let mut ascii_adv = [0.56f32; 128];
        for b in 0u8..128 {
            let ch = b as char;
            ascii_adv[b as usize] = face
                .as_ref()
                .and_then(|f| f.glyph_index(ch).and_then(|g| f.glyph_hor_advance(g)))
                .map(|adv| adv as f32 / upem)
                .unwrap_or_else(|| estimate_char_ratio(ch));
        }
        Self {
            face,
            upem,
            ascii_adv,
        }
    }

    #[inline]
    fn measure_char(&self, ch: char, font_size: f32) -> f32 {
        let code = ch as u32;
        if code < 128 {
            return self.ascii_adv[code as usize] * font_size;
        }
        if let Some(ref face) = self.face
            && let Some(gid) = face.glyph_index(ch)
            && let Some(adv) = face.glyph_hor_advance(gid)
        {
            return (adv as f32 / self.upem) * font_size;
        }
        estimate_char_ratio(ch) * font_size
    }
}

fn pick_font(family: FontFamily, weight: u16) -> &'static CachedFontMetrics {
    static SANS_REG: OnceLock<CachedFontMetrics> = OnceLock::new();
    static SANS_SEMI: OnceLock<CachedFontMetrics> = OnceLock::new();
    static SANS_BOLD: OnceLock<CachedFontMetrics> = OnceLock::new();
    static MONO_REG: OnceLock<CachedFontMetrics> = OnceLock::new();
    static MONO_BOLD: OnceLock<CachedFontMetrics> = OnceLock::new();

    match family {
        FontFamily::Mono => {
            if weight >= 600 {
                MONO_BOLD.get_or_init(|| CachedFontMetrics::new(JETBRAINS_MONO_BOLD))
            } else {
                MONO_REG.get_or_init(|| CachedFontMetrics::new(JETBRAINS_MONO_REGULAR))
            }
        }
        FontFamily::Sans | FontFamily::Serif => {
            if weight >= 700 {
                SANS_BOLD.get_or_init(|| CachedFontMetrics::new(IBM_PLEX_SANS_BOLD))
            } else if weight >= 550 {
                SANS_SEMI.get_or_init(|| CachedFontMetrics::new(IBM_PLEX_SANS_SEMIBOLD))
            } else {
                SANS_REG.get_or_init(|| CachedFontMetrics::new(IBM_PLEX_SANS_REGULAR))
            }
        }
    }
}

/// Check if an SVG string needs OS system fonts (e.g. CJK / Arabic / Devanagari / emoji)
/// beyond our embedded IBM Plex Sans + JetBrains Mono glyph coverage.
pub fn needs_system_fonts(text: &str) -> bool {
    text.chars().any(|ch| {
        let cp = ch as u32;
        // CJK, Hangul, Kana, Arabic, Hebrew, Cyrillic-ext, Emoji
        (0x0590..=0x06FF).contains(&cp)
            || (0x0900..=0x109F).contains(&cp)
            || (0x2E80..=0x9FFF).contains(&cp)
            || (0xAC00..=0xD7AF).contains(&cp)
            || (0xF900..=0xFAFF).contains(&cp)
            || (0xFF00..=0xFFEF).contains(&cp)
            || (0x1F300..=0x1FAFF).contains(&cp)
    })
}

fn is_cjk_or_wide(ch: char) -> bool {
    let cp = ch as u32;
    (0x4E00..=0x9FFF).contains(&cp)
        || (0x3400..=0x4DBF).contains(&cp)
        || (0x3000..=0x30FF).contains(&cp)
        || (0xAC00..=0xD7AF).contains(&cp)
        || (0xFF00..=0xFFEF).contains(&cp)
        || (0x1F300..=0x1FAFF).contains(&cp)
}

fn estimate_char_ratio(ch: char) -> f32 {
    if is_cjk_or_wide(ch) {
        1.02
    } else if ch == ' ' {
        0.28
    } else if matches!(ch, 'i' | 'l' | 'I' | '!' | '|' | '.' | ',' | ':' | ';') {
        0.30
    } else if matches!(ch, 'm' | 'w' | 'M' | 'W' | '@' | '%') {
        0.85
    } else {
        0.56
    }
}

/// Measure single-line advance width using cached embedded TTF glyph metrics (O(1) per ASCII char).
pub fn measure_line_width(
    text: &str,
    font_size: f32,
    family: FontFamily,
    weight: u16,
    letter_spacing: f32,
) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let face = pick_font(family, weight);
    let mut width = 0.0f32;
    let mut count = 0usize;
    for ch in text.chars() {
        width += face.measure_char(ch, font_size);
        count += 1;
    }
    if count > 1 {
        width += (count - 1) as f32 * letter_spacing;
    }
    width * 1.02
}

#[derive(Debug, Clone)]
pub struct WrappedText {
    pub lines: Vec<String>,
    pub width: f32,
    pub height: f32,
    pub truncated: bool,
    pub overflow_x: f32,
}

/// Deterministically wrap text into lines fitting `max_width` (if constrained), honoring `\n` and `max_lines`.
#[allow(clippy::too_many_arguments)]
pub fn wrap_text(
    raw: &str,
    font_size: f32,
    family: FontFamily,
    weight: u16,
    line_height: f32,
    letter_spacing: f32,
    max_width: Option<f32>,
    max_lines: Option<usize>,
) -> WrappedText {
    let lh_px = (font_size * line_height).max(font_size * 1.1);
    let mut lines: Vec<String> = Vec::new();
    let mut truncated = false;
    let mut max_measured_w = 0.0f32;

    for para in raw.split('\n') {
        if para.is_empty() {
            lines.push(String::new());
            continue;
        }
        let Some(limit) = max_width else {
            let w = measure_line_width(para, font_size, family, weight, letter_spacing);
            max_measured_w = max_measured_w.max(w);
            lines.push(para.to_string());
            continue;
        };

        let effective_limit = limit.max(font_size);
        let tokens = split_wrap_tokens(para);
        let mut current = String::new();

        for token in tokens {
            let tok_w = measure_line_width(&token, font_size, family, weight, letter_spacing);
            if current.is_empty() {
                if tok_w <= effective_limit {
                    current = token.trim_start().to_string();
                } else {
                    let mut chunk = String::new();
                    for ch in token.trim_start().chars() {
                        let mut next = chunk.clone();
                        next.push(ch);
                        let nw =
                            measure_line_width(&next, font_size, family, weight, letter_spacing);
                        if !chunk.is_empty() && nw > effective_limit {
                            let cw = measure_line_width(
                                &chunk,
                                font_size,
                                family,
                                weight,
                                letter_spacing,
                            );
                            max_measured_w = max_measured_w.max(cw);
                            lines.push(chunk);
                            chunk = ch.to_string();
                        } else {
                            chunk = next;
                        }
                    }
                    current = chunk;
                }
            } else {
                let candidate = format!("{current}{token}");
                let cand_w =
                    measure_line_width(&candidate, font_size, family, weight, letter_spacing);
                if cand_w <= effective_limit {
                    current = candidate;
                } else {
                    let trimmed = current.trim_end().to_string();
                    let tw =
                        measure_line_width(&trimmed, font_size, family, weight, letter_spacing);
                    max_measured_w = max_measured_w.max(tw);
                    lines.push(trimmed);
                    current = token.trim_start().to_string();
                }
            }
        }
        if !current.is_empty() {
            let trimmed = current.trim_end().to_string();
            let tw = measure_line_width(&trimmed, font_size, family, weight, letter_spacing);
            max_measured_w = max_measured_w.max(tw);
            lines.push(trimmed);
        }
    }

    if lines.is_empty() {
        lines.push(String::new());
    }

    if let Some(ml) = max_lines
        && lines.len() > ml
    {
        lines.truncate(ml);
        truncated = true;
        if let Some(last) = lines.last_mut() {
            let mut trimmed = last.trim_end().to_string();
            if let Some(limit) = max_width {
                while !trimmed.is_empty()
                    && measure_line_width(
                        &format!("{trimmed}…"),
                        font_size,
                        family,
                        weight,
                        letter_spacing,
                    ) > limit
                {
                    trimmed.pop();
                }
            }
            trimmed.push('…');
            *last = trimmed;
        }
    }

    let overflow_x = max_width
        .map(|limit| (max_measured_w - limit).max(0.0))
        .unwrap_or(0.0);

    let width = if let Some(limit) = max_width {
        max_measured_w.min(limit)
    } else {
        max_measured_w
    };
    let height = (lines.len() as f32) * lh_px;

    WrappedText {
        lines,
        width,
        height,
        truncated,
        overflow_x,
    }
}

fn is_cjk_no_line_start(ch: char) -> bool {
    matches!(
        ch,
        '，' | '。'
            | '、'
            | '；'
            | '：'
            | '！'
            | '？'
            | '）'
            | '》'
            | '】'
            | '」'
            | '』'
            | '”'
            | '’'
            | '·'
    )
}

fn split_wrap_tokens(s: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut buf = String::new();
    for ch in s.chars() {
        if is_cjk_no_line_start(ch) {
            // CJK kinsoku shori: attach closing/separator punctuation to the preceding token
            // so lines never start with a dangling `、` or `，`.
            if !buf.is_empty() {
                buf.push(ch);
                tokens.push(std::mem::take(&mut buf));
            } else if let Some(prev) = tokens.last_mut() {
                prev.push(ch);
            } else {
                tokens.push(ch.to_string());
            }
        } else if is_cjk_or_wide(ch) {
            if !buf.is_empty() {
                tokens.push(std::mem::take(&mut buf));
            }
            tokens.push(ch.to_string());
        } else if ch.is_whitespace() {
            if !buf.is_empty() {
                tokens.push(std::mem::take(&mut buf));
            }
            tokens.push(" ".to_string());
        } else {
            buf.push(ch);
        }
    }
    if !buf.is_empty() {
        tokens.push(buf);
    }
    tokens
}
