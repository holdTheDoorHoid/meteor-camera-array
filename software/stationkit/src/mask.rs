//! The RMS mask image: `mask.bmp`, exactly the picture size, black (0) = ignore,
//! white (255) = use.
//!
//! Format confirmed against RMS `prerelease` (commit b680dd84):
//! - `RMS/Routines/MaskImage.py` `loadMask`: the image is read (imageio), the first
//!   channel is kept, pixels equal to 0 are ignored, anything else is used;
//!   `maskImage` skips the mask when its shape differs from the image.
//! - The `mask.bmp` shipped with RMS is an uncompressed 8-bit palette BMP
//!   (BITMAPINFOHEADER, 256 colours, bottom-up rows, 3779 pixels per metre).
//!
//! We write the same layout with a grey palette (entry i = grey level i), so the
//! first channel equals the pixel value whether the reader expands the palette or not.

use crate::site::{Camera, Rect};

pub const HEADER_LEN: usize = 14 + 40 + 256 * 4;

/// A mask held top row first: 255 = use, 0 = ignore.
pub struct Mask {
    pub width: usize,
    pub height: usize,
    pub px: Vec<u8>,
}

impl Mask {
    pub fn new(width: usize, height: usize) -> Mask {
        Mask { width, height, px: vec![255; width * height] }
    }

    pub fn get(&self, x: usize, y: usize) -> u8 {
        self.px[y * self.width + x]
    }

    pub fn ignored(&self) -> usize {
        self.px.iter().filter(|&&v| v == 0).count()
    }

    /// Black out a rectangle (clipped to the picture).
    pub fn rect(&mut self, r: &Rect) {
        let x0 = r.left.max(0) as usize;
        let y0 = r.top.max(0) as usize;
        let x1 = ((r.left + r.width).max(0) as usize).min(self.width);
        let y1 = ((r.top + r.height).max(0) as usize).min(self.height);
        for y in y0..y1.max(y0) {
            for x in x0..x1.max(x0) {
                self.px[y * self.width + x] = 0;
            }
        }
    }

    /// Black out a polygon. A pixel is inside when its centre is inside
    /// (even-odd rule), so a polygon along pixel edges covers exactly those pixels.
    pub fn polygon(&mut self, pts: &[[f64; 2]]) {
        if pts.len() < 3 {
            return;
        }
        let mut xs: Vec<f64> = Vec::new();
        for y in 0..self.height {
            let yc = y as f64 + 0.5;
            xs.clear();
            for k in 0..pts.len() {
                let a = pts[k];
                let b = pts[(k + 1) % pts.len()];
                if (a[1] <= yc) != (b[1] <= yc) {
                    xs.push(a[0] + (yc - a[1]) * (b[0] - a[0]) / (b[1] - a[1]));
                }
            }
            xs.sort_by(|p, q| p.partial_cmp(q).unwrap_or(std::cmp::Ordering::Equal));
            for pair in xs.chunks(2) {
                if pair.len() < 2 {
                    break;
                }
                // pixels whose centre x+0.5 lies in [pair0, pair1)
                let start = (pair[0] - 0.5).ceil().max(0.0);
                let end = (pair[1] - 0.5).ceil().min(self.width as f64);
                if end <= start {
                    continue;
                }
                for x in start as usize..end as usize {
                    self.px[y * self.width + x] = 0;
                }
            }
        }
    }

    /// The BMP file bytes.
    pub fn to_bmp(&self) -> Vec<u8> {
        let stride = (self.width + 3) & !3;
        let image_size = stride * self.height;
        let file_size = HEADER_LEN + image_size;
        let mut b = Vec::with_capacity(file_size);
        // BITMAPFILEHEADER
        b.extend_from_slice(b"BM");
        b.extend_from_slice(&(file_size as u32).to_le_bytes());
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&(HEADER_LEN as u32).to_le_bytes());
        // BITMAPINFOHEADER
        b.extend_from_slice(&40u32.to_le_bytes());
        b.extend_from_slice(&(self.width as i32).to_le_bytes());
        b.extend_from_slice(&(self.height as i32).to_le_bytes()); // positive = bottom-up
        b.extend_from_slice(&1u16.to_le_bytes()); // planes
        b.extend_from_slice(&8u16.to_le_bytes()); // bits per pixel
        b.extend_from_slice(&0u32.to_le_bytes()); // no compression
        b.extend_from_slice(&(image_size as u32).to_le_bytes());
        b.extend_from_slice(&3779i32.to_le_bytes()); // 96 dpi, as RMS's own mask
        b.extend_from_slice(&3779i32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes()); // colours used: 0 = all 256
        b.extend_from_slice(&0u32.to_le_bytes()); // important colours: all
        // grey palette, blue-green-red-reserved
        for i in 0..=255u8 {
            b.extend_from_slice(&[i, i, i, 0]);
        }
        let pad = stride - self.width;
        for y in (0..self.height).rev() {
            b.extend_from_slice(&self.px[y * self.width..(y + 1) * self.width]);
            b.extend(std::iter::repeat(0u8).take(pad));
        }
        b
    }
}

/// The mask for one camera: timing glow, the two timelight patches, the
/// rectangles and the polygons.
pub fn camera_mask(c: &Camera, width: u32, height: u32) -> Mask {
    let mut m = Mask::new(width as usize, height as usize);
    m.rect(&c.timing_glow);
    if let Some(p) = &c.timing_patch {
        m.rect(p);
    }
    if let Some(p) = &c.background_patch {
        m.rect(p);
    }
    for r in &c.mask_rects {
        m.rect(r);
    }
    for p in &c.mask_polygons {
        m.polygon(&p.points);
    }
    m
}

/// Read back the facts about a BMP that RMS depends on (for tests and for `build`'s own check).
pub struct BmpInfo {
    pub width: i32,
    pub height: i32,
    pub bits: u16,
    pub compression: u32,
    pub data_offset: u32,
    pub file_size: u32,
}

pub fn read_bmp_header(b: &[u8]) -> Option<BmpInfo> {
    if b.len() < 54 || &b[0..2] != b"BM" {
        return None;
    }
    let u32at = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    Some(BmpInfo {
        file_size: u32at(2),
        data_offset: u32at(10),
        width: u32at(18) as i32,
        height: u32at(22) as i32,
        bits: u16::from_le_bytes([b[28], b[29]]),
        compression: u32at(30),
    })
}

/// Pixel value at (x, y), y counted from the top, from BMP bytes written by `to_bmp`.
pub fn bmp_pixel(b: &[u8], x: usize, y: usize) -> Option<u8> {
    let info = read_bmp_header(b)?;
    let w = info.width as usize;
    let h = info.height as usize;
    if x >= w || y >= h {
        return None;
    }
    let stride = (w + 3) & !3;
    let row_from_bottom = h - 1 - y;
    b.get(info.data_offset as usize + row_from_bottom * stride + x).copied()
}
