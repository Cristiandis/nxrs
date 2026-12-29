//! Pictures that can be drawn by the UI.

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU32, Ordering};

static NEXT_ID: AtomicU32 = AtomicU32::new(0);

/// An RGBA8888 picture with straight (not premultiplied) alpha.
///
/// Cloning is cheap because clones share the pixels. Decoding files such as
/// PNG is up to the caller.
#[derive(Clone)]
pub struct Image {
    id: u32,
    width: u32,
    height: u32,
    pixels: Arc<[u8]>,
}

impl Image {
    /// Wraps rows of `[r, g, b, a]` pixels, top row first.
    ///
    /// Returns `None` if a side is zero or longer than 4096, or if `pixels`
    /// is not exactly `width * height * 4` bytes.
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Option<Self> {
        let valid = (1..=4096).contains(&width)
            && (1..=4096).contains(&height)
            && pixels.len() == width as usize * height as usize * 4;
        valid.then(|| Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            width,
            height,
            pixels: pixels.into(),
        })
    }

    /// Width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    // Identifies the pixels, so renderers can cache them.
    pub(crate) fn id(&self) -> u32 {
        self.id
    }

    // The premultiplied pixel at (x, y) of this image scaled to w by h.
    // Averages the covered source pixels, which keeps downscaled images smooth.
    pub(crate) fn sample(&self, x: u32, y: u32, w: u32, h: u32) -> [u8; 4] {
        let span = |i: u32, to: u32, from: u32| {
            let start = (i as u64 * from as u64 / to as u64) as u32;
            let end = ((i as u64 + 1) * from as u64 / to as u64) as u32;
            start..end.max(start + 1)
        };
        let (mut sum, mut n) = ([0u64; 4], 0u64);
        for sy in span(y, h, self.height) {
            for sx in span(x, w, self.width) {
                let o = (sy as usize * self.width as usize + sx as usize) * 4;
                let p = &self.pixels[o..o + 4];
                let a = p[3] as u64;
                for c in 0..3 {
                    sum[c] += (p[c] as u64 * a + 127) / 255;
                }
                sum[3] += a;
                n += 1;
            }
        }
        sum.map(|v| ((v + n / 2) / n) as u8)
    }
}
