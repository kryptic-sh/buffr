use std::collections::HashMap;
use std::sync::{
    Arc,
    OnceLock,
};

use fontdue::{
    Font as FdFont,
    FontSettings,
    Metrics,
};

const TARGET_PX: f32 = 15.0;

/// One rasterized glyph: the fontdue metrics/bitmap plus the whole-pixel
/// advance, cached together under an `Arc` so measuring and drawing a
/// glyph share a single lookup and a cache hit hands out a refcount bump
/// instead of copying the bitmap.
struct GlyphEntry {
    metrics: Metrics,
    bitmap: Vec<u8>,
    /// Advance width in whole pixels, excluding the 1-px inter-glyph gap
    /// [`text_width`] and [`draw_text`] insert.
    advance: usize,
}

struct TtfFace {
    font: FdFont,
    advance: usize,
    /// Pixel height of an upper-case glyph (rasterized 'M'). Used to
    /// position the baseline so caps are visually centred inside the
    /// `TARGET_PX`-tall cell instead of bottom-aligned.
    cap_height: usize,
    cache: std::sync::Mutex<HashMap<char, Arc<GlyphEntry>>>,
}

/// Take a mutex without ever propagating poison. A panic inside one
/// rasterize must not permanently kill every future repaint (M28).
fn lock_ignore_poison<T>(m: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Upper bound on glyphs kept in the per-face raster cache.
///
/// A page can rewrite `document.title` with fresh exotic characters a
/// few times a second, feeding never-before-seen glyphs into the cache
/// at up to 60 fps — unbounded growth would reach hundreds of MB over
/// a long session. The glyphs actually visible in one
/// frame are few (truncated titles/URLs), so evicting the whole cache
/// when it outgrows this bound is cheap: misses simply re-rasterize.
const GLYPH_CACHE_CAP: usize = 4096;

/// Look up a glyph in the cache, rasterizing and inserting it on a
/// miss. Returns an `Arc` clone — a refcount bump, never a bitmap
/// copy — so callers can use the entry after the lock is released.
fn glyph_entry(f: &TtfFace, c: char) -> Arc<GlyphEntry> {
    if let Some(entry) = lock_ignore_poison(&f.cache).get(&c).cloned() {
        return entry;
    }
    // Rasterize outside the lock: fontdue must never run while the
    // cache mutex is held, or one panicking glyph would poison it for
    // the life of the process. Poison is ignored on top of that, so a
    // panic elsewhere can't stop the chrome repainting either.
    let (metrics, bitmap) = f.font.rasterize(c, TARGET_PX);
    let advance = metrics.advance_width.round().max(0.0) as usize;
    let entry = Arc::new(GlyphEntry {
        metrics,
        bitmap,
        advance,
    });
    let mut cache = lock_ignore_poison(&f.cache);
    // Bound the cache (C-A1): once it outgrows the cap, drop everything
    // rather than evicting one entry — the visible glyph set is small,
    // so a flush costs only re-rasterization on the next miss, and it
    // stays O(1) per insert. The entry being inserted is then re-added
    // below, so this insert is never lost.
    if cache.len() >= GLYPH_CACHE_CAP {
        cache.clear();
    }
    cache.entry(c).or_insert_with(|| entry.clone()).clone()
}

enum FontFace {
    Ttf(Box<TtfFace>),
    Bitmap,
}

static FACE: OnceLock<FontFace> = OnceLock::new();

fn load_face() -> FontFace {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();

    let names = [
        "Hack",
        "JetBrains Mono",
        "DejaVu Sans Mono",
        "Liberation Mono",
        "monospace",
    ];

    for name in names {
        let family = if name == "monospace" {
            fontdb::Family::Monospace
        } else {
            fontdb::Family::Name(name)
        };
        let query = fontdb::Query {
            families: &[family],
            ..fontdb::Query::default()
        };
        let Some(id) = db.query(&query) else {
            continue;
        };
        let mut result = None;
        db.with_face_data(id, |data, idx| {
            let settings = FontSettings {
                collection_index: idx,
                scale: TARGET_PX,
                ..FontSettings::default()
            };
            if let Ok(font) = FdFont::from_bytes(data, settings) {
                let (metrics, _) = font.rasterize('M', TARGET_PX);
                let advance = metrics.advance_width.round() as usize;
                result = Some(TtfFace {
                    font,
                    advance: advance.max(1),
                    cap_height: metrics.height.max(1),
                    cache: std::sync::Mutex::new(HashMap::new()),
                });
            }
        });
        if let Some(face) = result {
            return FontFace::Ttf(Box::new(face));
        }
    }

    FontFace::Bitmap
}

fn face() -> &'static FontFace {
    FACE.get_or_init(load_face)
}

/// Nominal cell width — the advance of `'M'`. Callers that need a
/// fixed column size (rect sizing, cursor cells) use this; anything
/// measuring real text must use [`text_width`] / [`char_width`], which
/// honour per-glyph advances.
pub fn glyph_w() -> usize {
    match face() {
        FontFace::Ttf(f) => f.advance,
        FontFace::Bitmap => BITMAP_GLYPH_W,
    }
}

/// Advance width of a single glyph in whole pixels, excluding the 1-px
/// inter-glyph gap [`text_width`] and [`draw_text`] insert. Full-width
/// CJK glyphs report ~2× [`glyph_w`]; zero-width combining marks report
/// 0 so they stack on the preceding glyph instead of claiming a cell.
pub fn char_width(c: char) -> usize {
    match face() {
        FontFace::Ttf(f) => glyph_entry(f, c).advance,
        FontFace::Bitmap => BITMAP_GLYPH_W,
    }
}

pub fn glyph_h() -> usize {
    match face() {
        FontFace::Ttf(_) => TARGET_PX as usize,
        FontFace::Bitmap => BITMAP_GLYPH_H,
    }
}

/// Rendered pixel width of `s`: the sum of each glyph's advance plus a
/// 1-px gap between adjacent glyphs (no trailing gap). Matches the pen
/// walk in [`draw_text`] exactly, so truncation and centring stay
/// correct for non-ASCII text.
pub fn text_width(s: &str) -> usize {
    let mut w = 0usize;
    let mut n = 0usize;
    for c in s.chars() {
        w += char_width(c);
        n += 1;
    }
    if n == 0 {
        return 0;
    }
    w + n - 1
}

pub fn draw_text(buf: &mut [u32], width: usize, height: usize, x: i32, y: i32, s: &str, fg: u32) {
    let mut pen_x = x;
    match face() {
        FontFace::Ttf(f) => {
            for c in s.chars() {
                // One lookup per glyph: the same entry both draws and
                // advances, instead of `draw_char` + `char_width` doing
                // two separate cache lookups.
                let entry = glyph_entry(f, c);
                draw_ttf_char_with_entry(f, buf, width, height, pen_x, y, &entry, fg);
                pen_x += entry.advance as i32 + 1;
            }
        }
        FontFace::Bitmap => {
            for c in s.chars() {
                draw_bitmap_char(buf, width, height, pen_x, y, bitmap_glyph(c), fg);
                pen_x += BITMAP_GLYPH_W as i32 + 1;
            }
        }
    }
}

/// Draw a single glyph at `(x, y)`. No per-char string allocation —
/// callers animating per-cell (the loading splash) pass the `char`
/// directly. One cache lookup for TTF faces, matching [`draw_text`]'s
/// per-glyph path.
pub fn draw_char(buf: &mut [u32], width: usize, height: usize, x: i32, y: i32, c: char, fg: u32) {
    match face() {
        FontFace::Ttf(f) => {
            let entry = glyph_entry(f, c);
            draw_ttf_char_with_entry(f, buf, width, height, x, y, &entry, fg);
        }
        FontFace::Bitmap => {
            draw_bitmap_char(buf, width, height, x, y, bitmap_glyph(c), fg);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_ttf_char_with_entry(
    f: &TtfFace,
    buf: &mut [u32],
    width: usize,
    height: usize,
    x: i32,
    y: i32,
    entry: &GlyphEntry,
    fg: u32,
) {
    let metrics = entry.metrics;
    let bitmap = &entry.bitmap;

    let fg_r = (fg >> 16) & 0xFF;
    let fg_g = (fg >> 8) & 0xFF;
    let fg_b = fg & 0xFF;

    let baseline_y = y + (TARGET_PX as i32 + f.cap_height as i32) / 2;
    let glyph_x = x + metrics.xmin;
    let glyph_y = baseline_y - metrics.height as i32 - metrics.ymin;

    for row in 0..metrics.height {
        let py = glyph_y + row as i32;
        if py < 0 || py as usize >= height {
            continue;
        }
        for col in 0..metrics.width {
            let coverage = bitmap[row * metrics.width + col];
            if coverage == 0 {
                continue;
            }
            let px = glyph_x + col as i32;
            if px < 0 || px as usize >= width {
                continue;
            }
            let idx = (py as usize) * width + (px as usize);
            let Some(slot) = buf.get_mut(idx) else {
                continue;
            };
            if coverage == 255 {
                *slot = fg;
                continue;
            }
            let bg = *slot;
            let bg_r = (bg >> 16) & 0xFF;
            let bg_g = (bg >> 8) & 0xFF;
            let bg_b = bg & 0xFF;
            let c = coverage as u32;
            let inv = 255 - c;
            let out_r = (fg_r * c + bg_r * inv) / 255;
            let out_g = (fg_g * c + bg_g * inv) / 255;
            let out_b = (fg_b * c + bg_b * inv) / 255;
            *slot = 0xFF_00_00_00 | (out_r << 16) | (out_g << 8) | out_b;
        }
    }
}

fn draw_bitmap_char(
    buf: &mut [u32],
    width: usize,
    height: usize,
    x: i32,
    y: i32,
    g: BitmapGlyph,
    fg: u32,
) {
    for (row_idx, row) in g.iter().enumerate() {
        let py = y + row_idx as i32;
        if py < 0 || py as usize >= height {
            continue;
        }
        for col in 0..BITMAP_GLYPH_W {
            let bit = 1u8 << (BITMAP_GLYPH_W - 1 - col);
            if row & bit == 0 {
                continue;
            }
            let px = x + col as i32;
            if px < 0 || px as usize >= width {
                continue;
            }
            let idx = (py as usize) * width + (px as usize);
            if let Some(slot) = buf.get_mut(idx) {
                *slot = fg;
            }
        }
    }
}

const BITMAP_GLYPH_W: usize = 6;
const BITMAP_GLYPH_H: usize = 10;
type BitmapGlyph = [u8; BITMAP_GLYPH_H];

const BITMAP_MISSING: BitmapGlyph = [
    0b00_0000, 0b01_1110, 0b01_0010, 0b01_0010, 0b01_0010, 0b01_0010, 0b01_0010, 0b01_1110,
    0b00_0000, 0b00_0000,
];

fn bitmap_glyph(c: char) -> BitmapGlyph {
    if (c as u32) > 0x7e {
        return BITMAP_MISSING;
    }
    for &(ch, g) in BITMAP_GLYPHS {
        if ch == c {
            return g;
        }
    }
    BITMAP_MISSING
}

const __: u8 = 0b00_0000;

#[rustfmt::skip]
const BITMAP_GLYPHS: &[(char, BitmapGlyph)] = &[
    (' ',  [__, __, __, __, __, __, __, __, __, __]),
    ('!',  [__, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, __, 0b00_1000, __, __]),
    ('"',  [__, 0b01_0100, 0b01_0100, __, __, __, __, __, __, __]),
    ('#',  [__, 0b01_0100, 0b01_0100, 0b11_1110, 0b01_0100, 0b11_1110, 0b01_0100, 0b01_0100, __, __]),
    ('$',  [__, 0b00_1000, 0b01_1110, 0b10_1000, 0b01_1100, 0b00_1010, 0b11_1100, 0b00_1000, __, __]),
    ('%',  [__, 0b11_0010, 0b10_0100, 0b00_1000, 0b01_0000, 0b10_0110, 0b00_0110, __, __, __]),
    ('&',  [__, 0b01_1000, 0b10_0100, 0b01_1000, 0b10_1010, 0b10_0100, 0b01_1010, __, __, __]),
    ('\'', [__, 0b00_1000, 0b00_1000, __, __, __, __, __, __, __]),
    ('(',  [__, 0b00_0100, 0b00_1000, 0b01_0000, 0b01_0000, 0b01_0000, 0b00_1000, 0b00_0100, __, __]),
    (')',  [__, 0b01_0000, 0b00_1000, 0b00_0100, 0b00_0100, 0b00_0100, 0b00_1000, 0b01_0000, __, __]),
    ('*',  [__, __, 0b10_1010, 0b01_1100, 0b11_1110, 0b01_1100, 0b10_1010, __, __, __]),
    ('+',  [__, __, __, 0b00_1000, 0b00_1000, 0b11_1110, 0b00_1000, 0b00_1000, __, __]),
    (',',  [__, __, __, __, __, __, 0b00_1000, 0b00_1000, 0b01_0000, __]),
    ('-',  [__, __, __, __, __, 0b11_1110, __, __, __, __]),
    ('.',  [__, __, __, __, __, __, __, 0b00_1000, __, __]),
    ('/',  [__, 0b00_0010, 0b00_0100, 0b00_0100, 0b00_1000, 0b01_0000, 0b01_0000, 0b10_0000, __, __]),
    ('0',  [__, 0b01_1100, 0b10_0010, 0b10_0110, 0b10_1010, 0b11_0010, 0b10_0010, 0b01_1100, __, __]),
    ('1',  [__, 0b00_1000, 0b01_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b01_1100, __, __]),
    ('2',  [__, 0b01_1100, 0b10_0010, 0b00_0010, 0b00_0100, 0b00_1000, 0b01_0000, 0b11_1110, __, __]),
    ('3',  [__, 0b01_1100, 0b10_0010, 0b00_0010, 0b00_1100, 0b00_0010, 0b10_0010, 0b01_1100, __, __]),
    ('4',  [__, 0b00_0100, 0b00_1100, 0b01_0100, 0b10_0100, 0b11_1110, 0b00_0100, 0b00_0100, __, __]),
    ('5',  [__, 0b11_1110, 0b10_0000, 0b11_1100, 0b00_0010, 0b00_0010, 0b10_0010, 0b01_1100, __, __]),
    ('6',  [__, 0b01_1100, 0b10_0000, 0b10_0000, 0b11_1100, 0b10_0010, 0b10_0010, 0b01_1100, __, __]),
    ('7',  [__, 0b11_1110, 0b00_0010, 0b00_0100, 0b00_1000, 0b01_0000, 0b01_0000, 0b01_0000, __, __]),
    ('8',  [__, 0b01_1100, 0b10_0010, 0b10_0010, 0b01_1100, 0b10_0010, 0b10_0010, 0b01_1100, __, __]),
    ('9',  [__, 0b01_1100, 0b10_0010, 0b10_0010, 0b01_1110, 0b00_0010, 0b00_0010, 0b01_1100, __, __]),
    (':',  [__, __, __, 0b00_1000, __, __, 0b00_1000, __, __, __]),
    (';',  [__, __, __, 0b00_1000, __, __, 0b00_1000, 0b00_1000, 0b01_0000, __]),
    ('<',  [__, __, 0b00_0100, 0b00_1000, 0b01_0000, 0b00_1000, 0b00_0100, __, __, __]),
    ('=',  [__, __, __, 0b11_1110, __, 0b11_1110, __, __, __, __]),
    ('>',  [__, __, 0b01_0000, 0b00_1000, 0b00_0100, 0b00_1000, 0b01_0000, __, __, __]),
    ('?',  [__, 0b01_1100, 0b10_0010, 0b00_0010, 0b00_0100, 0b00_1000, __, 0b00_1000, __, __]),
    ('@',  [__, 0b01_1100, 0b10_0010, 0b10_1110, 0b10_1010, 0b10_1110, 0b10_0000, 0b01_1100, __, __]),
    ('A',  [__, 0b01_1100, 0b10_0010, 0b10_0010, 0b11_1110, 0b10_0010, 0b10_0010, 0b10_0010, __, __]),
    ('B',  [__, 0b11_1100, 0b10_0010, 0b10_0010, 0b11_1100, 0b10_0010, 0b10_0010, 0b11_1100, __, __]),
    ('C',  [__, 0b01_1100, 0b10_0010, 0b10_0000, 0b10_0000, 0b10_0000, 0b10_0010, 0b01_1100, __, __]),
    ('D',  [__, 0b11_1100, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_0010, 0b11_1100, __, __]),
    ('E',  [__, 0b11_1110, 0b10_0000, 0b10_0000, 0b11_1100, 0b10_0000, 0b10_0000, 0b11_1110, __, __]),
    ('F',  [__, 0b11_1110, 0b10_0000, 0b10_0000, 0b11_1100, 0b10_0000, 0b10_0000, 0b10_0000, __, __]),
    ('G',  [__, 0b01_1100, 0b10_0010, 0b10_0000, 0b10_1110, 0b10_0010, 0b10_0010, 0b01_1100, __, __]),
    ('H',  [__, 0b10_0010, 0b10_0010, 0b10_0010, 0b11_1110, 0b10_0010, 0b10_0010, 0b10_0010, __, __]),
    ('I',  [__, 0b01_1100, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b01_1100, __, __]),
    ('J',  [__, 0b00_1110, 0b00_0100, 0b00_0100, 0b00_0100, 0b00_0100, 0b10_0100, 0b01_1000, __, __]),
    ('K',  [__, 0b10_0010, 0b10_0100, 0b10_1000, 0b11_0000, 0b10_1000, 0b10_0100, 0b10_0010, __, __]),
    ('L',  [__, 0b10_0000, 0b10_0000, 0b10_0000, 0b10_0000, 0b10_0000, 0b10_0000, 0b11_1110, __, __]),
    ('M',  [__, 0b10_0010, 0b11_0110, 0b10_1010, 0b10_1010, 0b10_0010, 0b10_0010, 0b10_0010, __, __]),
    ('N',  [__, 0b10_0010, 0b11_0010, 0b10_1010, 0b10_0110, 0b10_0010, 0b10_0010, 0b10_0010, __, __]),
    ('O',  [__, 0b01_1100, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_0010, 0b01_1100, __, __]),
    ('P',  [__, 0b11_1100, 0b10_0010, 0b10_0010, 0b11_1100, 0b10_0000, 0b10_0000, 0b10_0000, __, __]),
    ('Q',  [__, 0b01_1100, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_1010, 0b10_0100, 0b01_1010, __, __]),
    ('R',  [__, 0b11_1100, 0b10_0010, 0b10_0010, 0b11_1100, 0b10_1000, 0b10_0100, 0b10_0010, __, __]),
    ('S',  [__, 0b01_1110, 0b10_0000, 0b10_0000, 0b01_1100, 0b00_0010, 0b00_0010, 0b11_1100, __, __]),
    ('T',  [__, 0b11_1110, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, __, __]),
    ('U',  [__, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_0010, 0b01_1100, __, __]),
    ('V',  [__, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_0010, 0b01_0100, 0b00_1000, __, __]),
    ('W',  [__, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_1010, 0b10_1010, 0b11_0110, 0b10_0010, __, __]),
    ('X',  [__, 0b10_0010, 0b10_0010, 0b01_0100, 0b00_1000, 0b01_0100, 0b10_0010, 0b10_0010, __, __]),
    ('Y',  [__, 0b10_0010, 0b10_0010, 0b01_0100, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, __, __]),
    ('Z',  [__, 0b11_1110, 0b00_0010, 0b00_0100, 0b00_1000, 0b01_0000, 0b10_0000, 0b11_1110, __, __]),
    ('[',  [__, 0b01_1100, 0b01_0000, 0b01_0000, 0b01_0000, 0b01_0000, 0b01_0000, 0b01_1100, __, __]),
    ('\\', [__, 0b10_0000, 0b01_0000, 0b01_0000, 0b00_1000, 0b00_0100, 0b00_0100, 0b00_0010, __, __]),
    (']',  [__, 0b01_1100, 0b00_0100, 0b00_0100, 0b00_0100, 0b00_0100, 0b00_0100, 0b01_1100, __, __]),
    ('^',  [__, 0b00_1000, 0b01_0100, 0b10_0010, __, __, __, __, __, __]),
    ('_',  [__, __, __, __, __, __, __, __, 0b11_1110, __]),
    ('`',  [0b01_0000, 0b00_1000, __, __, __, __, __, __, __, __]),
    ('a',  [__, __, __, 0b01_1100, 0b00_0010, 0b01_1110, 0b10_0010, 0b01_1110, __, __]),
    ('b',  [__, 0b10_0000, 0b10_0000, 0b11_1100, 0b10_0010, 0b10_0010, 0b10_0010, 0b11_1100, __, __]),
    ('c',  [__, __, __, 0b01_1100, 0b10_0010, 0b10_0000, 0b10_0010, 0b01_1100, __, __]),
    ('d',  [__, 0b00_0010, 0b00_0010, 0b01_1110, 0b10_0010, 0b10_0010, 0b10_0010, 0b01_1110, __, __]),
    ('e',  [__, __, __, 0b01_1100, 0b10_0010, 0b11_1110, 0b10_0000, 0b01_1100, __, __]),
    ('f',  [__, 0b00_1100, 0b01_0010, 0b01_0000, 0b11_1100, 0b01_0000, 0b01_0000, 0b01_0000, __, __]),
    ('g',  [__, __, __, 0b01_1110, 0b10_0010, 0b01_1110, 0b00_0010, 0b00_0010, 0b01_1100, __]),
    ('h',  [__, 0b10_0000, 0b10_0000, 0b11_1100, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_0010, __, __]),
    ('i',  [__, 0b00_1000, __, 0b01_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b01_1100, __, __]),
    ('j',  [__, 0b00_0100, __, 0b00_1100, 0b00_0100, 0b00_0100, 0b00_0100, 0b00_0100, 0b01_1000, __]),
    ('k',  [__, 0b10_0000, 0b10_0000, 0b10_0100, 0b10_1000, 0b11_0000, 0b10_1000, 0b10_0100, __, __]),
    ('l',  [__, 0b01_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b01_1100, __, __]),
    ('m',  [__, __, __, 0b11_0100, 0b10_1010, 0b10_1010, 0b10_0010, 0b10_0010, __, __]),
    ('n',  [__, __, __, 0b11_1100, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_0010, __, __]),
    ('o',  [__, __, __, 0b01_1100, 0b10_0010, 0b10_0010, 0b10_0010, 0b01_1100, __, __]),
    ('p',  [__, __, __, 0b11_1100, 0b10_0010, 0b10_0010, 0b11_1100, 0b10_0000, 0b10_0000, __]),
    ('q',  [__, __, __, 0b01_1110, 0b10_0010, 0b10_0010, 0b01_1110, 0b00_0010, 0b00_0010, __]),
    ('r',  [__, __, __, 0b10_1100, 0b11_0010, 0b10_0000, 0b10_0000, 0b10_0000, __, __]),
    ('s',  [__, __, __, 0b01_1110, 0b10_0000, 0b01_1100, 0b00_0010, 0b11_1100, __, __]),
    ('t',  [__, 0b01_0000, 0b01_0000, 0b11_1100, 0b01_0000, 0b01_0000, 0b01_0010, 0b00_1100, __, __]),
    ('u',  [__, __, __, 0b10_0010, 0b10_0010, 0b10_0010, 0b10_0010, 0b01_1110, __, __]),
    ('v',  [__, __, __, 0b10_0010, 0b10_0010, 0b10_0010, 0b01_0100, 0b00_1000, __, __]),
    ('w',  [__, __, __, 0b10_0010, 0b10_0010, 0b10_1010, 0b10_1010, 0b01_0100, __, __]),
    ('x',  [__, __, __, 0b10_0010, 0b01_0100, 0b00_1000, 0b01_0100, 0b10_0010, __, __]),
    ('y',  [__, __, __, 0b10_0010, 0b10_0010, 0b01_1110, 0b00_0010, 0b00_0010, 0b01_1100, __]),
    ('z',  [__, __, __, 0b11_1110, 0b00_0100, 0b00_1000, 0b01_0000, 0b11_1110, __, __]),
    ('{',  [__, 0b00_0100, 0b00_1000, 0b00_1000, 0b01_0000, 0b00_1000, 0b00_1000, 0b00_0100, __, __]),
    ('|',  [__, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, 0b00_1000, __, __]),
    ('}',  [__, 0b01_0000, 0b00_1000, 0b00_1000, 0b00_0100, 0b00_1000, 0b00_1000, 0b01_0000, __, __]),
    ('~',  [__, __, __, 0b01_0010, 0b10_1010, 0b10_0100, __, __, __, __]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyph_w_positive() {
        assert!(glyph_w() > 0);
    }

    #[test]
    fn glyph_h_positive() {
        assert!(glyph_h() > 0);
    }

    #[test]
    fn text_width_zero_for_empty() {
        assert_eq!(text_width(""), 0);
    }

    #[test]
    fn text_width_one_glyph_no_trailing_gap() {
        assert_eq!(text_width("A"), glyph_w());
    }

    #[test]
    fn text_width_n_glyphs_includes_gaps() {
        assert_eq!(text_width("AB"), 2 * glyph_w() + 1);
        assert_eq!(text_width("ABC"), 3 * glyph_w() + 2);
    }

    #[test]
    fn text_width_ascii_unchanged_by_per_glyph_advances() {
        // ASCII in a monospace face has a uniform advance, so the
        // per-glyph sum must still equal the old fixed-cell formula.
        for s in ["A", "hi", "Hello, World!", "https://example.com/a?b=c"] {
            let n = s.chars().count();
            assert_eq!(
                text_width(s),
                n * (glyph_w() + 1) - 1,
                "ASCII measurement changed for {s:?}"
            );
        }
    }

    #[test]
    fn text_width_is_sum_of_char_advances_plus_gaps() {
        // Holds for any script, including full-width CJK where
        // char_width() is ~2 * glyph_w().
        for s in ["aB1", "héllo", "漢字テスト", "mixed 漢 ascii"] {
            let n = s.chars().count();
            let expected: usize = s.chars().map(char_width).sum::<usize>() + n - 1;
            assert_eq!(text_width(s), expected, "mismatch for {s:?}");
        }
    }

    #[test]
    fn char_width_matches_single_char_text_width() {
        for c in ['A', ' ', 'é', '漢'] {
            assert_eq!(text_width(&c.to_string()), char_width(c));
        }
    }

    #[test]
    fn char_width_cached_value_is_stable() {
        let first = char_width('漢');
        assert_eq!(first, char_width('漢'));
    }

    #[test]
    fn text_width_hi_sane() {
        let w = text_width("hi");
        assert!(w > 0, "text_width(\"hi\") must be positive, got {w}");
    }

    #[test]
    fn glyph_cache_is_bounded_after_cap() {
        // C-A1: a page rewriting document.title with fresh exotic chars
        // feeds never-before-seen glyphs into the process-lifetime cache;
        // it must flush past the cap instead of growing without limit.
        // Only the Ttf face has a cache — the Bitmap fallback has none.
        let FontFace::Ttf(face) = face() else { return };
        for c in (0x2_0000u32..0x2_0000 + GLYPH_CACHE_CAP as u32 + 500).filter_map(char::from_u32) {
            char_width(c);
        }
        let len = lock_ignore_poison(&face.cache).len();
        assert!(
            len <= GLYPH_CACHE_CAP,
            "glyph cache must stay at or under the cap, got {len}"
        );
    }

    #[test]
    fn draw_text_clips_offscreen() {
        let mut buf = vec![0u32; 20 * 20];
        draw_text(&mut buf, 20, 20, 100, 0, "HI", 0xFF_FFFF);
        draw_text(&mut buf, 20, 20, -50, 0, "HI", 0xFF_FFFF);
        draw_text(&mut buf, 20, 20, 0, 100, "HI", 0xFF_FFFF);
    }

    #[test]
    fn draw_text_writes_non_bg_pixels() {
        let bg = 0u32;
        let fg = 0xEE_EE_EE;
        let w = 200;
        let h = 40;
        let mut buf = vec![bg; w * h];
        draw_text(&mut buf, w, h, 0, 0, "Hi", fg);
        assert!(
            buf.iter().any(|&px| px != bg),
            "draw_text must write at least one non-background pixel"
        );
    }

    #[test]
    fn draw_char_matches_draw_text_for_single_glyph() {
        // The per-cell splash path must render exactly like drawing the
        // same char through draw_text — identical pixels prove the
        // allocation-free path didn't change the output.
        let w = 80;
        let h = 40;
        let fg = 0xEE_EE_EE;
        let mut via_char = vec![0u32; w * h];
        let mut via_text = vec![0u32; w * h];
        draw_char(&mut via_char, w, h, 5, 8, 'H', fg);
        draw_text(&mut via_text, w, h, 5, 8, "H", fg);
        assert_eq!(via_char, via_text);
    }
}
