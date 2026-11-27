//! Turn decoded pictures into a series: average a patch rectangle and a
//! background rectangle in each frame, and pair each frame with its timestamp.
//!
//! Inputs:
//! - raw 8-bit greyscale frames, `width * height` bytes each, back to back,
//!   from a file or standard input (what `ffmpeg -f rawvideo -pix_fmt gray -`
//!   produces); or
//! - a folder of PNG frames (8- or 16-bit, grey or colour; colour is turned
//!   into brightness; 16-bit values are scaled to 0-255), taken in file-name
//!   order unless the timestamp file names them.
//! - a CSV of timestamps with a header: column `t` (UTC; ISO 8601 or seconds
//!   since 1970), optionally `frame` (camera frame counter) and, for PNG
//!   folders, optionally `file`. Row k belongs to the k-th frame.

use crate::estimate::Observation;
use std::io::Read;
use std::path::{Path, PathBuf};

/// A rectangle in pixel coordinates: left column, top row, width, height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

impl Rect {
    pub fn parse(s: &str) -> Result<Rect, String> {
        let parts: Vec<&str> = s.split(',').map(|p| p.trim()).collect();
        if parts.len() != 4 {
            return Err(format!("rectangle \"{s}\" must be four whole numbers: left,top,width,height"));
        }
        let mut v = [0usize; 4];
        for (i, p) in parts.iter().enumerate() {
            v[i] = p.parse().map_err(|_| format!("rectangle \"{s}\": \"{p}\" is not a whole number"))?;
        }
        if v[2] == 0 || v[3] == 0 {
            return Err(format!("rectangle \"{s}\" has zero width or height"));
        }
        Ok(Rect { x: v[0], y: v[1], w: v[2], h: v[3] })
    }
    pub fn check(&self, width: usize, height: usize, what: &str) -> Result<(), String> {
        if self.x + self.w > width || self.y + self.h > height {
            return Err(format!(
                "the {what} rectangle ({},{} size {}x{}) does not fit inside a {}x{} picture",
                self.x, self.y, self.w, self.h, width, height
            ));
        }
        Ok(())
    }
    /// Centre row, for the rolling-shutter correction.
    pub fn centre_row(&self) -> f64 {
        self.y as f64 + self.h as f64 / 2.0
    }
}

/// Mean of a rectangle in a frame of `f64` brightness values.
fn mean_rect(px: &dyn Fn(usize, usize) -> f64, r: &Rect) -> f64 {
    let mut s = 0.0;
    for yy in r.y..r.y + r.h {
        for xx in r.x..r.x + r.w {
            s += px(xx, yy);
        }
    }
    s / (r.w * r.h) as f64
}

/// A timestamp row: time, optional frame counter, optional file name.
#[derive(Debug, Clone)]
pub struct Stamp {
    pub t: f64,
    pub frame: Option<i64>,
    pub file: Option<String>,
}

pub fn read_stamps(path: &Path) -> Result<Vec<Stamp>, String> {
    let f = std::fs::File::open(path).map_err(|e| format!("cannot open the timestamp file {}: {e}", path.display()))?;
    let (header, rows) = crate::series::read_table(std::io::BufReader::new(f), "timestamp file")?;
    let pos = |names: &[&str]| header.iter().position(|h| names.contains(&h.as_str()));
    let it = pos(&["t", "time", "timestamp"]).ok_or("the timestamp file has no \"t\" column")?;
    let ifr = pos(&["frame", "frame_number", "index"]);
    let ifi = pos(&["file", "filename", "name"]);
    let mut out = Vec::new();
    for (line, r) in rows {
        let g = |i: usize| r.get(i).map(|s| s.as_str()).unwrap_or("");
        let t = crate::timefmt::parse_time(g(it)).map_err(|e| format!("timestamp file line {line}: {e}"))?;
        let frame = match ifr {
            Some(i) if !g(i).is_empty() => Some(g(i).parse::<i64>().map_err(|_| format!("timestamp file line {line}: frame \"{}\" is not a whole number", g(i)))?),
            _ => None,
        };
        let file = ifi.map(|i| g(i).to_string()).filter(|s| !s.is_empty());
        out.push(Stamp { t, frame, file });
    }
    if out.is_empty() {
        return Err("the timestamp file has no data rows".into());
    }
    Ok(out)
}

/// Read raw 8-bit greyscale frames from a reader.
pub fn from_raw<R: Read>(
    mut input: R,
    width: usize,
    height: usize,
    patch: Rect,
    background: Option<Rect>,
    stamps: &[Stamp],
) -> Result<Vec<Observation>, String> {
    if width == 0 || height == 0 {
        return Err("width and height must be more than zero".into());
    }
    patch.check(width, height, "patch")?;
    if let Some(b) = &background {
        b.check(width, height, "background")?;
    }
    let size = width.checked_mul(height).ok_or("width times height is too large")?;
    let mut buf = vec![0u8; size];
    let mut out = Vec::new();
    loop {
        let mut got = 0;
        while got < size {
            match input.read(&mut buf[got..]) {
                Ok(0) => break,
                Ok(k) => got += k,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(format!("could not read the frames: {e}")),
            }
        }
        if got == 0 {
            break;
        }
        if got < size {
            return Err(format!(
                "the frame data ended part-way through frame {} ({} of {} bytes); check --width and --height",
                out.len() + 1,
                got,
                size
            ));
        }
        let k = out.len();
        let st = stamps.get(k).ok_or_else(|| {
            format!("there are more frames than timestamps ({} timestamps); every frame needs one", stamps.len())
        })?;
        let px = |x: usize, y: usize| buf[y * width + x] as f64;
        let p = mean_rect(&px, &patch);
        let b = background.as_ref().map(|r| mean_rect(&px, r));
        out.push(Observation { t: st.t, patch: p, background: b, frame: st.frame });
    }
    if out.len() != stamps.len() {
        return Err(format!(
            "there are {} frames but {} timestamps; they must match one to one",
            out.len(),
            stamps.len()
        ));
    }
    Ok(out)
}

/// Read one PNG as brightness values 0-255 (f64). Returns (width, height, pixels).
fn read_png(path: &Path) -> Result<(usize, usize, Vec<f64>), String> {
    let f = std::fs::File::open(path).map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    let mut dec = png::Decoder::new(std::io::BufReader::new(f));
    dec.set_transformations(png::Transformations::EXPAND);
    let mut reader = dec.read_info().map_err(|e| format!("{} is not a readable PNG: {e}", path.display()))?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("{} could not be decoded: {e}", path.display()))?;
    let (w, h) = (info.width as usize, info.height as usize);
    let channels = info.color_type.samples();
    let sixteen = info.bit_depth == png::BitDepth::Sixteen;
    let bps = if sixteen { 2 } else { 1 };
    let stride = info.line_size;
    let mut px = vec![0.0; w * h];
    for y in 0..h {
        let row = &buf[y * stride..y * stride + w * channels * bps];
        for x in 0..w {
            let sample = |c: usize| -> f64 {
                let i = (x * channels + c) * bps;
                if sixteen {
                    u16::from_be_bytes([row[i], row[i + 1]]) as f64 / 257.0
                } else {
                    row[i] as f64
                }
            };
            px[y * w + x] = match channels {
                1 | 2 => sample(0),
                _ => 0.2126 * sample(0) + 0.7152 * sample(1) + 0.0722 * sample(2),
            };
        }
    }
    Ok((w, h, px))
}

/// Read a folder of PNG frames.
pub fn from_png_dir(dir: &Path, patch: Rect, background: Option<Rect>, stamps: &[Stamp]) -> Result<Vec<Observation>, String> {
    let files: Vec<PathBuf> = if stamps.iter().all(|s| s.file.is_some()) {
        stamps.iter().map(|s| dir.join(s.file.as_deref().unwrap_or(""))).collect()
    } else {
        let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
            .map_err(|e| format!("cannot read the folder {}: {e}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().map_or(false, |x| x.eq_ignore_ascii_case("png")))
            .collect();
        v.sort();
        if v.len() != stamps.len() {
            return Err(format!(
                "the folder has {} PNG files but the timestamp file has {} rows; they must match one to one (in file-name order), or add a \"file\" column",
                v.len(),
                stamps.len()
            ));
        }
        v
    };
    let mut out = Vec::with_capacity(files.len());
    for (k, path) in files.iter().enumerate() {
        let (w, h, px) = read_png(path)?;
        patch.check(w, h, "patch")?;
        if let Some(b) = &background {
            b.check(w, h, "background")?;
        }
        let get = |x: usize, y: usize| px[y * w + x];
        let p = mean_rect(&get, &patch);
        let b = background.as_ref().map(|r| mean_rect(&get, r));
        out.push(Observation { t: stamps[k].t, patch: p, background: b, frame: stamps[k].frame });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raw_frames_are_averaged() {
        let (w, h) = (8, 4);
        let mut bytes = Vec::new();
        for k in 0..3u8 {
            for y in 0..h {
                for x in 0..w {
                    bytes.push(if x < 2 && y < 2 { 100 + k } else { 10 });
                }
            }
        }
        let stamps: Vec<Stamp> = (0..3).map(|k| Stamp { t: k as f64 * 0.04, frame: None, file: None }).collect();
        let patch = Rect::parse("0,0,2,2").unwrap();
        let bg = Rect::parse("4,0,4,4").unwrap();
        let obs = from_raw(&bytes[..], w, h, patch, Some(bg), &stamps).unwrap();
        assert_eq!(obs.len(), 3);
        assert_eq!(obs[2].patch, 102.0);
        assert_eq!(obs[0].background, Some(10.0));
        // Truncated input and mismatched counts are reported, not panics.
        assert!(from_raw(&bytes[..bytes.len() - 1], w, h, patch, None, &stamps).unwrap_err().contains("part-way"));
        assert!(from_raw(&bytes[..], w, h, patch, None, &stamps[..2]).unwrap_err().contains("more frames"));
        assert!(from_raw(&bytes[..], w, h, Rect::parse("7,0,2,2").unwrap(), None, &stamps).unwrap_err().contains("does not fit"));
        assert!(Rect::parse("1,2,3").is_err());
    }
}
