//! Software drawing into a linear RGBA8888 buffer.

use crate::image::Image;
use ab_glyph::{Font, FontRef, ScaleFont, point};
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

/// A rectangle in screen pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width.
    pub w: i32,
    /// Height.
    pub h: i32,
}

impl Rect {
    /// Creates a rectangle.
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }
    /// Grows the rectangle by `n` pixels on every side.
    pub fn grow(self, n: i32) -> Self {
        Self::new(self.x - n, self.y - n, self.w + 2 * n, self.h + 2 * n)
    }

    /// Returns whether `(x, y)` is inside the rectangle.
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

pub(crate) struct Glyph {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) w: i32,
    pub(crate) coverage: Vec<u8>,
}

/// Fonts with a cache of rasterized glyphs.
pub struct Text<'f> {
    // Never empty. Later fonts supply characters that earlier ones lack.
    fonts: Vec<FontRef<'f>>,
    cache: BTreeMap<(char, u32), Glyph>,
}

impl<'f> Text<'f> {
    /// Parses a TrueType font.
    pub fn new(data: &'f [u8]) -> Option<Self> {
        let font = FontRef::try_from_slice(data).ok()?;
        Some(Self {
            fonts: alloc::vec![font],
            cache: BTreeMap::new(),
        })
    }

    /// Adds a font for characters that the fonts before it do not have.
    ///
    /// Returns `false` if the font cannot be parsed.
    pub fn add_font(&mut self, data: &'f [u8]) -> bool {
        let Ok(font) = FontRef::try_from_slice(data) else {
            return false;
        };
        self.fonts.push(font);
        // Characters that were missing until now may be in this font.
        self.cache.clear();
        true
    }

    fn font_for(&self, ch: char) -> &FontRef<'f> {
        self.fonts
            .iter()
            .find(|font| font.glyph_id(ch).0 != 0)
            .unwrap_or(&self.fonts[0])
    }

    /// Width of one line of text in pixels.
    pub fn width(&self, s: &str, size: u32) -> i32 {
        s.chars().map(|ch| self.advance(ch, size)).sum()
    }

    // Distance from the vertical center of a line to its baseline.
    pub(crate) fn baseline_offset(&self, size: u32) -> i32 {
        let font = &self.fonts[0];
        let f = font.as_scaled(scale(font, size));
        ((f.ascent() + f.descent()) / 2.0) as i32
    }

    pub(crate) fn advance(&self, ch: char, size: u32) -> i32 {
        let font = self.font_for(ch);
        let f = font.as_scaled(scale(font, size));
        f.h_advance(f.glyph_id(ch)) as i32
    }

    pub(crate) fn glyph(&mut self, ch: char, size: u32) -> &Glyph {
        if !self.cache.contains_key(&(ch, size)) {
            let glyph = rasterize(self.font_for(ch), ch, size);
            self.cache.insert((ch, size), glyph);
        }
        &self.cache[&(ch, size)]
    }
}

// `size` is the em size, as in borealis; ab_glyph scales by line height.
fn scale(font: &FontRef<'_>, size: u32) -> f32 {
    let em = font.units_per_em().unwrap_or(1000.0);
    size as f32 * font.height_unscaled() / em
}

fn rasterize(font: &FontRef<'_>, ch: char, size: u32) -> Glyph {
    let mut g = Glyph {
        left: 0,
        top: 0,
        w: 0,
        coverage: Vec::new(),
    };
    let id = font
        .glyph_id(ch)
        .with_scale_and_position(scale(font, size), point(0.0, 0.0));
    let Some(outline) = font.outline_glyph(id) else {
        return g;
    };
    let b = outline.px_bounds();
    let (w, h) = (b.width() as i32 + 1, b.height() as i32 + 1);
    (g.left, g.top, g.w) = (b.min.x as i32, b.min.y as i32, w);
    g.coverage.resize((w * h) as usize, 0);
    outline.draw(|px, py, v| {
        if let Some(p) = g.coverage.get_mut((py as i32 * w + px as i32) as usize) {
            *p = (v.clamp(0.0, 1.0) * 255.0) as u8;
        }
    });
    g
}

/// A surface the UI can draw on.
///
/// Coordinates are pixels on a 1280 by 720 screen. Colors are `0xRRGGBB`, and
/// `alpha` goes from 0 (invisible) to 255 (solid).
pub trait DrawTarget {
    /// The current clip rectangle.
    fn clip(&self) -> Rect;
    /// Limits drawing to `clip`.
    fn set_clip(&mut self, clip: Rect);
    /// Width of one line of text in pixels.
    fn text_width(&self, s: &str, size: u32) -> i32;
    /// Fills a rectangle whose corners have radius `r`.
    fn round_rect(&mut self, a: Rect, r: i32, color: u32, alpha: u32);
    /// Fills a plain rectangle.
    fn rect(&mut self, a: Rect, color: u32) {
        self.round_rect(a, 0, color, 255);
    }
    /// The pulsing Horizon focus highlight around `a`.
    fn highlight(&mut self, a: Rect, bg: u32, c1: u32, c2: u32, tick: u32) {
        for i in (1..=4).rev() {
            let s = Rect::new(a.x, a.y + 4, a.w, a.h).grow(5 + i * 2);
            self.round_rect(s, 8 + i * 2, 0, 14);
        }
        let t = (tick % 120) as i32;
        let t = if t < 60 { t } else { 120 - t } as u32;
        let mix = |s: u32| (((c1 >> s) & 0xff) * (60 - t) + ((c2 >> s) & 0xff) * t) / 60;
        let border = mix(16) << 16 | mix(8) << 8 | mix(0);
        self.round_rect(a.grow(5), 8, border, 255);
        self.round_rect(a, 4, bg, 255);
    }
    /// Draws one line. `mid` is the vertical center of the line.
    fn text(&mut self, s: &str, x: i32, mid: i32, size: u32, color: u32);
    /// Draws `image` scaled to fill `a`, blended using its alpha.
    fn image(&mut self, image: &Image, a: Rect);
}

fn blend(data: &mut [u8], stride: usize, x: i32, y: i32, color: u32, alpha: u32) {
    if x < 0 || y < 0 {
        return;
    }
    let o = y as usize * stride + x as usize * 4;
    let Some(px) = data.get_mut(o..o + 4) else {
        return;
    };
    let a = alpha + (alpha >> 7);
    for (i, shift) in [16, 8, 0].into_iter().enumerate() {
        px[i] = ((((color >> shift) & 0xff) * a + px[i] as u32 * (256 - a)) >> 8) as u8;
    }
    px[3] = 0xff;
}

/// The frame being drawn.
pub struct Canvas<'a, 'f> {
    data: &'a mut [u8],
    stride: usize,
    /// Drawing is limited to this area.
    pub clip: Rect,
    /// Fonts and glyph cache.
    pub text: &'a mut Text<'f>,
}

impl<'a, 'f> Canvas<'a, 'f> {
    /// `stride` is the length of a row in bytes.
    pub fn new(data: &'a mut [u8], stride: usize, text: &'a mut Text<'f>) -> Self {
        Self {
            data,
            stride,
            clip: crate::layout::SCREEN,
            text,
        }
    }

    fn visible(&self, a: Rect) -> (i32, i32, i32, i32) {
        let c = self.clip;
        let width = (self.stride / 4) as i32;
        let height = (self.data.len() / self.stride) as i32;
        (
            a.x.max(c.x).max(0),
            a.y.max(c.y).max(0),
            (a.x + a.w).min(c.x + c.w).min(width),
            (a.y + a.h).min(c.y + c.h).min(height),
        )
    }

    fn span(&mut self, x0: i32, x1: i32, y: i32, color: u32, alpha: u32) {
        if x0 >= x1 || alpha == 0 {
            return;
        }
        let o = y as usize * self.stride;
        let row = &mut self.data[o + x0 as usize * 4..o + x1 as usize * 4];
        let src = color.swap_bytes() >> 8 | 0xff00_0000;
        if alpha >= 255 {
            for px in row.chunks_exact_mut(4) {
                px.copy_from_slice(&src.to_le_bytes());
            }
            return;
        }
        let a = alpha + (alpha >> 7);
        let (rb, g) = ((src & 0x00ff_00ff) * a, (src & 0x0000_ff00) * a);
        for px in row.chunks_exact_mut(4) {
            let d = u32::from_le_bytes([px[0], px[1], px[2], px[3]]);
            let new_rb = (rb + (d & 0x00ff_00ff) * (256 - a)) >> 8 & 0x00ff_00ff;
            let new_g = (g + (d & 0x0000_ff00) * (256 - a)) >> 8 & 0x0000_ff00;
            px.copy_from_slice(&(new_rb | new_g | 0xff00_0000).to_le_bytes());
        }
    }

    /// Fills a rectangle whose corners have radius `r`.
    pub fn round_rect(&mut self, a: Rect, r: i32, color: u32, alpha: u32) {
        let r = r.min(a.w / 2).min(a.h / 2).max(0);
        let (x0, y0, x1, y1) = self.visible(a);
        let (left, right) = (a.x + r, a.x + a.w - r);
        for y in y0..y1 {
            let dy = (2 * (a.y + r) - (2 * y + 1))
                .max((2 * y + 1) - 2 * (a.y + a.h - r))
                .max(0);
            if dy == 0 || r == 0 {
                self.span(x0, x1, y, color, alpha);
                continue;
            }
            self.span(x0.max(left), x1.min(right), y, color, alpha);
            for x in (x0..x1.min(left)).chain(x0.max(right)..x1) {
                let dx = (2 * left - (2 * x + 1)).max((2 * x + 1) - 2 * right).max(0);
                let edge = (2 * r + 1) * (2 * r + 1) - (dx * dx + dy * dy);
                if edge > 0 {
                    let cover = alpha * (edge.min(4 * r + 1) as u32) / (4 * r + 1) as u32;
                    self.span(x, x + 1, y, color, cover);
                }
            }
        }
    }

    /// Fills a plain rectangle.
    pub fn rect(&mut self, a: Rect, color: u32) {
        self.round_rect(a, 0, color, 255);
    }

    /// Draws `image` scaled to fill `a`, blended using its alpha.
    pub fn image(&mut self, image: &Image, a: Rect) {
        if a.w <= 0 || a.h <= 0 {
            return;
        }
        let (x0, y0, x1, y1) = self.visible(a);
        for y in y0..y1 {
            for x in x0..x1 {
                let s = image.sample((x - a.x) as u32, (y - a.y) as u32, a.w as u32, a.h as u32);
                if s[3] == 0 {
                    continue;
                }
                let o = y as usize * self.stride + x as usize * 4;
                let px = &mut self.data[o..o + 4];
                let keep = 255 - s[3] as u32;
                for i in 0..3 {
                    px[i] = (s[i] as u32 + (px[i] as u32 * keep + 127) / 255).min(255) as u8;
                }
                px[3] = 0xff;
            }
        }
    }

    /// Draws one line. `mid` is the vertical center of the line.
    pub fn text(&mut self, s: &str, x: i32, mid: i32, size: u32, color: u32) {
        let baseline = mid + self.text.baseline_offset(size);
        let mut pen = x;
        let full = self.visible(self.clip);
        let clip_to = |a: Rect| {
            (
                a.x.max(full.0),
                a.y.max(full.1),
                (a.x + a.w).min(full.2),
                (a.y + a.h).min(full.3),
            )
        };
        for ch in s.chars() {
            let advance = self.text.advance(ch, size);
            let g = self.text.glyph(ch, size);
            let area = Rect::new(
                pen + g.left,
                baseline + g.top,
                g.w,
                g.coverage.len() as i32 / g.w.max(1),
            );
            let (x0, y0, x1, y1) = clip_to(area);
            for y in y0..y1 {
                for x in x0..x1 {
                    let v = g.coverage[((y - area.y) * g.w + x - area.x) as usize];
                    if v != 0 {
                        blend(self.data, self.stride, x, y, color, v as u32);
                    }
                }
            }
            pen += advance;
        }
    }
}

impl DrawTarget for Canvas<'_, '_> {
    fn clip(&self) -> Rect {
        self.clip
    }

    fn set_clip(&mut self, clip: Rect) {
        self.clip = clip;
    }

    fn text_width(&self, s: &str, size: u32) -> i32 {
        self.text.width(s, size)
    }

    fn round_rect(&mut self, a: Rect, r: i32, color: u32, alpha: u32) {
        Canvas::round_rect(self, a, r, color, alpha);
    }

    fn rect(&mut self, a: Rect, color: u32) {
        Canvas::rect(self, a, color);
    }

    fn text(&mut self, s: &str, x: i32, mid: i32, size: u32, color: u32) {
        Canvas::text(self, s, x, mid, size, color);
    }

    fn image(&mut self, image: &Image, a: Rect) {
        Canvas::image(self, image, a);
    }
}

#[cfg(any(feature = "deko3d", feature = "vulkan"))]
pub(crate) fn rgba(color: u32, alpha: u32) -> (f32, f32, f32, f32) {
    (
        ((color >> 16) & 0xff) as f32 / 255.0,
        ((color >> 8) & 0xff) as f32 / 255.0,
        (color & 0xff) as f32 / 255.0,
        (alpha.min(255) as f32) / 255.0,
    )
}

#[cfg(any(feature = "deko3d", feature = "vulkan"))]
// No math crate needed.
pub(crate) fn sin_cos(x: f32) -> (f32, f32) {
    let tau = core::f32::consts::TAU;
    let mut x = x % tau;
    if x > core::f32::consts::PI {
        x -= tau;
    } else if x < -core::f32::consts::PI {
        x += tau;
    }
    let x2 = x * x;
    let sin = x
        * (1.0
            - x2 / 6.0
                * (1.0 - x2 / 20.0 * (1.0 - x2 / 42.0 * (1.0 - x2 / 72.0 * (1.0 - x2 / 110.0)))));
    let cos = 1.0
        - x2 / 2.0 * (1.0 - x2 / 12.0 * (1.0 - x2 / 30.0 * (1.0 - x2 / 56.0 * (1.0 - x2 / 90.0))));
    (cos, sin)
}
