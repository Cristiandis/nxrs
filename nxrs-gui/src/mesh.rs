//! A UI frame as triangles and one RGBA atlas, for GPU renderers.
//!
//! Build it on any thread, then hand it to [`crate::VkRenderer::upload`].

use crate::canvas::{DrawTarget, Rect, Text, rgba, sin_cos};
use crate::image::Image;
use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

/// Side of the square atlas in pixels.
pub const ATLAS_SIZE: u32 = 1024;
/// Most vertices a frame can hold.
pub const MAX_VERTICES: usize = 65536;

/// Position in 1280x720 pixels, premultiplied color, atlas coordinates.
#[repr(C)]
#[derive(Clone, Copy)]
#[allow(missing_docs)]
pub struct Vertex {
    pub pos: [f32; 2],
    pub color: [f32; 4],
    pub uv: [f32; 2],
}

/// Consecutive vertices sharing one clip rectangle.
#[derive(Clone, Copy)]
#[allow(missing_docs)]
pub struct Batch {
    pub clip: Rect,
    pub first: u32,
    pub count: u32,
}

type Area = (u32, u32, u32, u32);

/// The triangles of one frame. Keep it between frames to reuse the atlas.
pub struct Mesh {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) batches: Vec<Batch>,
    pub(crate) atlas: Vec<u8>,
    /// Changes whenever the atlas does.
    pub(crate) version: u32,
    glyphs: BTreeMap<(char, u32), Area>,
    pictures: BTreeMap<(u32, u32, u32), Area>,
    next: (u32, u32),
    row: u32,
    full: bool,
}

impl Default for Mesh {
    fn default() -> Self {
        let mut mesh = Self {
            vertices: Vec::new(),
            batches: Vec::new(),
            atlas: vec![0; (ATLAS_SIZE * ATLAS_SIZE * 4) as usize],
            version: 0,
            glyphs: BTreeMap::new(),
            pictures: BTreeMap::new(),
            next: (0, 0),
            row: 0,
            full: false,
        };
        mesh.reset();
        mesh
    }
}

impl Mesh {
    /// Copies a finished frame into `self`, skipping an unchanged atlas.
    /// The result is for uploading only, not for drawing into.
    pub fn copy_from(&mut self, other: &Mesh) {
        self.vertices.clone_from(&other.vertices);
        self.batches.clone_from(&other.batches);
        if self.version != other.version {
            self.atlas.copy_from_slice(&other.atlas);
            self.version = other.version;
        }
    }

    /// Draws one frame into the mesh with `draw`.
    pub fn build(&mut self, text: &mut Text, mut draw: impl FnMut(&mut MeshCanvas)) {
        // A full atlas is emptied before the next frame, never in the middle
        // of one, so earlier triangles stay valid.
        if self.full {
            self.reset();
        }
        self.vertices.clear();
        self.batches.clear();
        draw(&mut MeshCanvas {
            mesh: self,
            text,
            clip: crate::layout::SCREEN,
        });
    }

    fn reset(&mut self) {
        self.atlas.fill(0);
        // The white texel used by solid shapes.
        self.atlas[..4].fill(255);
        self.glyphs.clear();
        self.pictures.clear();
        (self.next, self.row, self.full) = ((2, 0), 2, false);
        self.version = self.version.wrapping_add(1);
    }

    fn store(&mut self, w: u32, h: u32, texel: impl Fn(u32, u32) -> [u8; 4]) -> Option<Area> {
        let (mut x, mut y) = self.next;
        if x + w > ATLAS_SIZE {
            (x, y, self.row) = (0, y + self.row, 0);
        }
        if w > ATLAS_SIZE || y + h > ATLAS_SIZE {
            self.full = true;
            return None;
        }
        for dy in 0..h {
            for dx in 0..w {
                let at = (((y + dy) * ATLAS_SIZE + x + dx) * 4) as usize;
                self.atlas[at..at + 4].copy_from_slice(&texel(dx, dy));
            }
        }
        self.next = (x + w, y);
        self.row = self.row.max(h);
        self.version = self.version.wrapping_add(1);
        Some((x, y, w, h))
    }

    fn triangle(&mut self, clip: Rect, color: [f32; 4], points: [([f32; 2], [f32; 2]); 3]) {
        if self.vertices.len() + 3 > MAX_VERTICES {
            return;
        }
        match self.batches.last_mut() {
            Some(batch) if batch.clip == clip => batch.count += 3,
            _ => self.batches.push(Batch {
                clip,
                first: self.vertices.len() as u32,
                count: 3,
            }),
        }
        self.vertices
            .extend(points.map(|(pos, uv)| Vertex { pos, color, uv }));
    }

    fn quad(&mut self, clip: Rect, color: [f32; 4], a: Rect, uv: Option<Area>) {
        let (x0, y0) = (a.x as f32, a.y as f32);
        let (x1, y1) = ((a.x + a.w) as f32, (a.y + a.h) as f32);
        let k = 1.0 / ATLAS_SIZE as f32;
        let (u0, v0, u1, v1) = match uv {
            Some((x, y, w, h)) => (
                x as f32 * k,
                y as f32 * k,
                (x + w) as f32 * k,
                (y + h) as f32 * k,
            ),
            None => (0.5 * k, 0.5 * k, 0.5 * k, 0.5 * k),
        };
        let (a, b) = (([x0, y0], [u0, v0]), ([x1, y0], [u1, v0]));
        let (c, d) = (([x1, y1], [u1, v1]), ([x0, y1], [u0, v1]));
        self.triangle(clip, color, [a, b, c]);
        self.triangle(clip, color, [a, c, d]);
    }
}

fn premultiplied(color: u32, alpha: u32) -> [f32; 4] {
    let (r, g, b, a) = rgba(color, alpha);
    [r * a, g * a, b * a, a]
}

/// Draws into a [`Mesh`].
pub struct MeshCanvas<'a, 'f> {
    mesh: &'a mut Mesh,
    text: &'a mut Text<'f>,
    clip: Rect,
}

impl DrawTarget for MeshCanvas<'_, '_> {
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
        if a.w <= 0 || a.h <= 0 || alpha == 0 {
            return;
        }
        let color = premultiplied(color, alpha);
        let r = r.min(a.w / 2).min(a.h / 2).max(0);
        if r == 0 {
            self.mesh.quad(self.clip, color, a, None);
            return;
        }
        let white = [0.5 / ATLAS_SIZE as f32; 2];
        let (x0, y0) = (a.x as f32, a.y as f32);
        let (x1, y1) = ((a.x + a.w) as f32, (a.y + a.h) as f32);
        let rf = r as f32;
        let segments = (r + 1).clamp(4, 16);
        let quarter = core::f32::consts::FRAC_PI_2;
        let mut ring = Vec::new();
        let corners = [
            (x0 + rf, y0 + rf),
            (x1 - rf, y0 + rf),
            (x1 - rf, y1 - rf),
            (x0 + rf, y1 - rf),
        ];
        for (n, (cx, cy)) in corners.into_iter().enumerate() {
            for i in 0..=segments {
                let angle = quarter * (n as f32 + 2.0 + i as f32 / segments as f32);
                let (cos, sin) = sin_cos(angle);
                ring.push([cx + rf * cos, cy + rf * sin]);
            }
        }
        let center = [(x0 + x1) * 0.5, (y0 + y1) * 0.5];
        for i in 0..ring.len() {
            let next = ring[(i + 1) % ring.len()];
            self.mesh.triangle(
                self.clip,
                color,
                [(center, white), (ring[i], white), (next, white)],
            );
        }
    }

    fn text(&mut self, s: &str, x: i32, mid: i32, size: u32, color: u32) {
        let baseline = mid + self.text.baseline_offset(size);
        let color = premultiplied(color, 255);
        let mut pen = x;
        for ch in s.chars() {
            let advance = self.text.advance(ch, size);
            let g = self.text.glyph(ch, size);
            if g.w > 0 && !g.coverage.is_empty() {
                let (w, h) = (g.w as u32, g.coverage.len() as u32 / g.w as u32);
                let area = self.mesh.glyphs.get(&(ch, size)).copied().or_else(|| {
                    let area = self
                        .mesh
                        .store(w, h, |x, y| [g.coverage[(y * w + x) as usize]; 4])?;
                    self.mesh.glyphs.insert((ch, size), area);
                    Some(area)
                });
                if area.is_some() {
                    let a = Rect::new(pen + g.left, baseline + g.top, w as i32, h as i32);
                    self.mesh.quad(self.clip, color, a, area);
                }
            }
            pen += advance;
        }
    }

    fn image(&mut self, image: &Image, a: Rect) {
        if a.w <= 0 || a.h <= 0 {
            return;
        }
        let (w, h) = ((a.w as u32).min(512), (a.h as u32).min(512));
        let key = (image.id(), w, h);
        let area = self.mesh.pictures.get(&key).copied().or_else(|| {
            let area = self.mesh.store(w, h, |x, y| image.sample(x, y, w, h))?;
            self.mesh.pictures.insert(key, area);
            Some(area)
        });
        if area.is_some() {
            self.mesh.quad(self.clip, [1.0; 4], a, area);
        }
    }
}
