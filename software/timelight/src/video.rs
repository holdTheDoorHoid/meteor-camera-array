//! Reading the timing light out of saved H.264 video.
//!
//! - [`demux_mkv`] reads a Matroska file (what RMS's `raw_video_save` writes,
//!   through GStreamer's `matroskamux`): the H.264 track's configuration and
//!   every frame with its container timestamp.
//! - [`measure`] decodes the frames and averages rectangles of the luma (Y)
//!   plane in each one: the LED glow, a background patch, and optionally a
//!   second light and its background. The decoder is either the built-in one
//!   (OpenH264, compiled from source by the `openh264` crate, no system
//!   packages) or any external program that writes raw 8-bit greyscale frames
//!   to its standard output.
//! - [`write_mkv`] writes a Matroska file laid out the way `matroskamux`
//!   does (used by the tests and by `simulate-rms`).
//!
//! Frames are returned in display order (sorted by timestamp). The built-in
//! decoder is given each frame's position as its input timestamp and reports
//! it back on the decoded picture, so a decoder that reorders pictures (B
//! frames) cannot mix up which picture belongs to which timestamp.

use crate::extract::Rect;
use crate::h264::{parse_avcc, push_annexb, split_annexb, split_avcc, StreamInfo};
use std::io::{Read, Write};
use std::path::Path;

/// How luma codes map to brightness 0-255.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LumaRange {
    /// Use what the stream's sequence parameter set says (limited when it says nothing, as H.264 specifies).
    Auto,
    /// 0-255.
    Full,
    /// 16-235, stretched to 0-255.
    Limited,
}

impl LumaRange {
    pub fn parse(s: &str) -> Result<LumaRange, String> {
        match s.to_ascii_lowercase().as_str() {
            "auto" => Ok(LumaRange::Auto),
            "full" => Ok(LumaRange::Full),
            "limited" | "tv" => Ok(LumaRange::Limited),
            _ => Err(format!("luma range \"{s}\" must be auto, full or limited")),
        }
    }
}

/// Which decoder turns H.264 into pictures.
#[derive(Clone, Debug)]
pub enum DecoderChoice {
    BuiltIn,
    /// A shell command; `{}` is replaced by the (quoted) file path. It must
    /// write raw 8-bit greyscale frames, width x height bytes each, in display
    /// order, to standard output, with the luma codes unchanged.
    External(String),
}

/// One compressed frame.
#[derive(Clone, Debug)]
pub struct Packet {
    /// Container timestamp in seconds (Matroska block time).
    pub ts: f64,
    pub keyframe: bool,
    /// The frame as an Annex B byte stream (start codes), ready for a decoder.
    pub data: Vec<u8>,
}

/// A demuxed video file.
#[derive(Clone, Debug)]
pub struct Demuxed {
    pub info: StreamInfo,
    pub width: usize,
    pub height: usize,
    pub packets: Vec<Packet>,
    pub muxing_app: String,
}

/// Read the H.264 track of a Matroska file.
pub fn demux_mkv(path: &Path) -> Result<Demuxed, String> {
    use matroska_demuxer::{Frame, MatroskaFile, TrackType};
    let name = path.display();
    let f = std::fs::File::open(path).map_err(|e| format!("cannot open {name}: {e}"))?;
    let mut mkv = MatroskaFile::open(std::io::BufReader::new(f))
        .map_err(|e| format!("{name} is not a readable Matroska (.mkv) file: {e}"))?;
    let scale_ns = mkv.info().timestamp_scale().get() as f64;
    let muxing_app = mkv.info().muxing_app().to_string();
    let track = mkv
        .tracks()
        .iter()
        .find(|t| t.track_type() == TrackType::Video)
        .ok_or_else(|| format!("{name} has no video track"))?
        .clone();
    let codec = track.codec_id().to_string();
    if codec != "V_MPEG4/ISO/AVC" {
        let what = if codec.starts_with("V_MPEGH") { " (H.265; the cameras must send H.264, see interfaces.md section 3)" } else { "" };
        return Err(format!("{name}: the video is {codec}{what}, not H.264"));
    }
    let cfg = parse_avcc(track.codec_private().ok_or_else(|| format!("{name}: the H.264 track has no configuration (CodecPrivate)"))?)
        .map_err(|e| format!("{name}: {e}"))?;
    let mut info = StreamInfo::default();
    let mut header = Vec::new();
    for n in cfg.sps.iter().chain(cfg.pps.iter()) {
        info.note_nal(n);
        push_annexb(&mut header, n);
    }
    let (mut width, mut height) = match track.video() {
        Some(v) => (v.pixel_width().get() as usize, v.pixel_height().get() as usize),
        None => (0, 0),
    };
    if let Some(s) = &info.sps {
        width = s.width as usize;
        height = s.height as usize;
    }
    let tn = track.track_number().get();
    let mut packets = Vec::new();
    let mut fr = Frame::default();
    loop {
        match mkv.next_frame(&mut fr) {
            Ok(true) => {}
            Ok(false) => break,
            // A segment cut short (RMS stopped while writing) still gives the frames before the cut.
            Err(e) => {
                if packets.is_empty() {
                    return Err(format!("{name}: cannot read the frames: {e}"));
                }
                break;
            }
        }
        if fr.track != tn {
            continue;
        }
        let nals = match split_avcc(&fr.data, cfg.length_size) {
            Ok(v) => v,
            Err(_) => break, // a damaged last frame
        };
        let mut data = if packets.is_empty() { header.clone() } else { Vec::with_capacity(fr.data.len() + 16) };
        for n in nals {
            info.note_nal(n);
            push_annexb(&mut data, n);
        }
        info.frames += 1;
        packets.push(Packet { ts: fr.timestamp as f64 * scale_ns * 1e-9, keyframe: fr.is_keyframe.unwrap_or(false), data });
    }
    if packets.is_empty() {
        return Err(format!("{name} contains no video frames"));
    }
    Ok(Demuxed { info, width, height, packets, muxing_app })
}

/// Read a raw H.264 Annex B file (`.h264`/`.264`), for `probe`. There are
/// no timestamps, so frames are numbered in decoding order at `fps`.
pub fn read_annexb_file(path: &Path, fps: f64) -> Result<Demuxed, String> {
    let data = std::fs::read(path).map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    let mut info = StreamInfo::default();
    let mut packets: Vec<Packet> = Vec::new();
    let mut pending: Vec<u8> = Vec::new();
    for n in split_annexb(&data) {
        info.note_nal(n);
        let t = n[0] & 0x1f;
        let first_slice = (t == 1 || t == 5) && n.len() > 1 && n[1] & 0x80 != 0; // first_mb_in_slice == 0
        if first_slice && packets_has_vcl(&pending) {
            let k = packets.len();
            packets.push(Packet { ts: k as f64 / fps, keyframe: false, data: std::mem::take(&mut pending) });
        }
        push_annexb(&mut pending, n);
    }
    if packets_has_vcl(&pending) {
        let k = packets.len();
        packets.push(Packet { ts: k as f64 / fps, keyframe: false, data: pending });
    }
    info.frames = packets.len();
    let (w, h) = info.sps.as_ref().map(|s| (s.width as usize, s.height as usize)).unwrap_or((0, 0));
    if packets.is_empty() {
        return Err(format!("{} contains no H.264 pictures", path.display()));
    }
    Ok(Demuxed { info, width: w, height: h, packets, muxing_app: String::new() })
}

fn packets_has_vcl(d: &[u8]) -> bool {
    split_annexb(d).iter().any(|n| matches!(n[0] & 0x1f, 1 | 5))
}

/// Mean of a rectangle in an 8-bit plane.
pub fn mean_plane(plane: &[u8], stride: usize, r: &Rect) -> f64 {
    let mut s: u64 = 0;
    for y in r.y..r.y + r.h {
        let row = &plane[y * stride + r.x..y * stride + r.x + r.w];
        s += row.iter().map(|&v| v as u64).sum::<u64>();
    }
    s as f64 / (r.w * r.h) as f64
}

/// The rectangle means of one decoded frame.
#[derive(Clone, Debug)]
pub struct FrameMeans {
    /// Container timestamp, seconds.
    pub ts: f64,
    /// One value per rectangle, 0-255 after the luma range is applied.
    pub means: Vec<f64>,
}

/// Result of measuring one file.
#[derive(Clone, Debug)]
pub struct Measured {
    pub frames: Vec<FrameMeans>,
    pub info: StreamInfo,
    pub width: usize,
    pub height: usize,
    /// Frames the decoder failed on or reported as damaged (left out).
    pub failed: usize,
    pub range_used: LumaRange,
    pub decode_seconds: f64,
}

fn range_map(range: LumaRange, info: &StreamInfo) -> (LumaRange, f64, f64) {
    let r = match range {
        LumaRange::Auto => match info.sps.as_ref().and_then(|s| s.full_range) {
            Some(true) => LumaRange::Full,
            _ => LumaRange::Limited,
        },
        r => r,
    };
    match r {
        LumaRange::Limited => (r, 16.0, 255.0 / 219.0),
        _ => (r, 0.0, 1.0),
    }
}

/// Decode a demuxed file and average the rectangles in every frame.
pub fn measure(dm: &Demuxed, path: &Path, rects: &[Rect], decoder: &DecoderChoice, range: LumaRange) -> Result<Measured, String> {
    let name = path.display();
    if dm.width == 0 || dm.height == 0 {
        return Err(format!("{name}: the picture size is unknown"));
    }
    for (k, r) in rects.iter().enumerate() {
        r.check(dm.width, dm.height, if k % 2 == 0 { "light" } else { "background" })
            .map_err(|e| format!("{name}: {e}"))?;
    }
    let (range_used, black, gain) = range_map(range, &dm.info);
    let conv = |m: f64| (m - black) * gain;
    let started = std::time::Instant::now();
    let n = dm.packets.len();
    // Per packet (decoding order): the means, if decoded cleanly.
    let mut per_packet: Vec<Option<Vec<f64>>> = vec![None; n];
    let mut failed = 0usize;
    match decoder {
        DecoderChoice::BuiltIn => {
            let bad = dm.info.unsupported();
            if !bad.is_empty() {
                return Err(format!(
                    "{name}: the built-in decoder cannot read this video: {}. Use an external decoder (--decoder-cmd), see the README",
                    bad.join("; ")
                ));
            }
            failed = decode_builtin(dm, |k, y, stride, w, h| {
                if w != dm.width || h != dm.height {
                    return false;
                }
                per_packet[k] = Some(rects.iter().map(|r| conv(mean_plane(y, stride, r))).collect());
                true
            })
            .map_err(|e| format!("{name}: {e}"))?;
        }
        DecoderChoice::External(cmd) => {
            let frames = decode_external(cmd, path, dm.width, dm.height, rects)?;
            // External decoders give frames in display order.
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by(|&a, &b| dm.packets[a].ts.partial_cmp(&dm.packets[b].ts).unwrap_or(std::cmp::Ordering::Equal));
            if frames.len() != n {
                return Err(format!(
                    "{name}: the external decoder gave {} frames but the file holds {n}; it must output every frame exactly once (for ffmpeg add -fps_mode passthrough)",
                    frames.len()
                ));
            }
            for (k, m) in order.into_iter().zip(frames) {
                per_packet[k] = Some(m.into_iter().map(conv).collect());
            }
        }
    }
    let mut frames: Vec<FrameMeans> = Vec::with_capacity(n);
    for (k, m) in per_packet.into_iter().enumerate() {
        match m {
            Some(means) => frames.push(FrameMeans { ts: dm.packets[k].ts, means }),
            None => {}
        }
    }
    failed = failed.max(n - frames.len());
    frames.sort_by(|a, b| a.ts.partial_cmp(&b.ts).unwrap_or(std::cmp::Ordering::Equal));
    Ok(Measured {
        frames,
        info: dm.info.clone(),
        width: dm.width,
        height: dm.height,
        failed,
        range_used,
        decode_seconds: started.elapsed().as_secs_f64(),
    })
}

/// Decode a demuxed file with the built-in decoder and hand each picture's
/// luma plane (display order, cropped to the picture size) to `sink`.
/// Returns the number of frames that could not be decoded cleanly.
pub fn decode_luma(dm: &Demuxed, mut sink: impl FnMut(&[u8]) -> Result<(), String>) -> Result<usize, String> {
    let bad = dm.info.unsupported();
    if !bad.is_empty() {
        return Err(format!("the built-in decoder cannot read this video: {}", bad.join("; ")));
    }
    let (w, h) = (dm.width, dm.height);
    let n = dm.packets.len();
    let mut pics: Vec<Option<Vec<u8>>> = vec![None; n];
    let failed = decode_builtin(dm, |k, y, stride, pw, ph| {
        if pw != w || ph != h {
            return false;
        }
        let mut v = Vec::with_capacity(w * h);
        for row in 0..h {
            v.extend_from_slice(&y[row * stride..row * stride + w]);
        }
        pics[k] = Some(v);
        true
    })?;
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| dm.packets[a].ts.partial_cmp(&dm.packets[b].ts).unwrap_or(std::cmp::Ordering::Equal));
    for k in order {
        if let Some(p) = &pics[k] {
            sink(p)?;
        }
    }
    Ok(failed)
}

/// Decode every packet with OpenH264. `sink(k, y, stride, width, height)` is
/// called for each cleanly decoded picture with the index of the packet it
/// came from, and returns whether it accepted it. Returns the number of
/// packets that failed.
fn decode_builtin(dm: &Demuxed, mut sink: impl FnMut(usize, &[u8], usize, usize, usize) -> bool) -> Result<usize, String> {
    use openh264::decoder::{Decoder, DecoderConfig};
    use openh264::OpenH264API;
    use openh264_sys2::{dsErrorFree, dsFramePending, SBufferInfo, DECODER_OPTION_NUM_OF_FRAMES_REMAINING_IN_BUFFER};
    let mut dec = Decoder::with_api_config(OpenH264API::from_source(), DecoderConfig::new())
        .map_err(|e| format!("the built-in decoder could not start: {e}"))?;
    let n = dm.packets.len();
    let mut bad = vec![false; n];
    let mut delivered = vec![false; n];
    // Called for each picture the decoder hands back.
    let take = |dst: &[*mut u8; 3], info: &SBufferInfo, bad: &[bool], delivered: &mut [bool], sink: &mut dyn FnMut(usize, &[u8], usize, usize, usize) -> bool| {
        if info.iBufferStatus != 1 || dst[0].is_null() {
            return;
        }
        let k = info.uiOutYuvTimeStamp as usize;
        if k >= n || bad[k] || delivered[k] {
            return;
        }
        // SAFETY: OpenH264 guarantees that when iBufferStatus is 1, pDst[0]
        // points at a luma plane of iHeight rows of iStride[0] bytes, valid
        // until the next call into the decoder. We copy what we need now.
        let (w, h, stride) = unsafe {
            let sb = info.UsrData.sSystemBuffer;
            (sb.iWidth, sb.iHeight, sb.iStride[0])
        };
        if w <= 0 || h <= 0 || stride < w {
            return;
        }
        let (w, h, stride) = (w as usize, h as usize, stride as usize);
        let y = unsafe { std::slice::from_raw_parts(dst[0] as *const u8, stride * h) };
        if sink(k, y, stride, w, h) {
            delivered[k] = true;
        }
    };
    // SAFETY: the raw API is used as OpenH264 documents it: one decoder,
    // one thread, buffers passed with their true lengths.
    let raw = unsafe { dec.raw_api() };
    for (k, p) in dm.packets.iter().enumerate() {
        let mut dst = [std::ptr::null_mut::<u8>(); 3];
        let mut info = SBufferInfo::default();
        info.uiInBsTimeStamp = k as u64;
        let st = unsafe { raw.decode_frame_no_delay(p.data.as_ptr(), p.data.len() as i32, dst.as_mut_ptr(), &mut info) };
        if st != dsErrorFree && st != dsFramePending {
            bad[k] = true;
        }
        take(&dst, &info, &bad, &mut delivered, &mut sink);
    }
    // Pictures still held back for reordering.
    let mut remaining: i32 = 0;
    unsafe {
        raw.get_option(DECODER_OPTION_NUM_OF_FRAMES_REMAINING_IN_BUFFER, (&mut remaining as *mut i32).cast());
    }
    for _ in 0..remaining.max(0) {
        let mut dst = [std::ptr::null_mut::<u8>(); 3];
        let mut info = SBufferInfo::default();
        unsafe {
            raw.flush_frame(dst.as_mut_ptr(), &mut info);
        }
        take(&dst, &info, &bad, &mut delivered, &mut sink);
    }
    Ok(delivered.iter().filter(|d| !**d).count())
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Run an external decoder and average the rectangles of each frame it writes.
fn decode_external(cmd: &str, path: &Path, w: usize, h: usize, rects: &[Rect]) -> Result<Vec<Vec<f64>>, String> {
    let p = path.to_str().ok_or_else(|| format!("{}: the file name is not plain text", path.display()))?;
    let line = if cmd.contains("{}") { cmd.replace("{}", &shell_quote(p)) } else { format!("{cmd} {}", shell_quote(p)) };
    let mut child = std::process::Command::new("sh")
        .arg("-c")
        .arg(&line)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start the external decoder: {e}"))?;
    let mut out = child.stdout.take().ok_or("cannot read the external decoder's output")?;
    let mut err_pipe = child.stderr.take();
    let err_thread = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(e) = err_pipe.as_mut() {
            let _ = e.read_to_string(&mut s);
        }
        s
    });
    let size = w * h;
    let mut buf = vec![0u8; size];
    let mut frames = Vec::new();
    let mut partial = 0;
    loop {
        let mut got = 0;
        while got < size {
            match out.read(&mut buf[got..]) {
                Ok(0) => break,
                Ok(k) => got += k,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(format!("could not read from the external decoder: {e}")),
            }
        }
        if got == 0 {
            break;
        }
        if got < size {
            partial = got;
            break;
        }
        frames.push(rects.iter().map(|r| mean_plane(&buf, w, r)).collect());
    }
    let status = child.wait().map_err(|e| format!("the external decoder did not finish: {e}"))?;
    let stderr = err_thread.join().unwrap_or_default();
    if !status.success() {
        let tail: String = stderr.lines().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" / ");
        return Err(format!("the external decoder failed on {} ({status}): {tail}", path.display()));
    }
    if partial > 0 {
        return Err(format!(
            "the external decoder's output for {} ended part-way through a frame ({partial} of {size} bytes); it must write {w}x{h} 8-bit greyscale frames",
            path.display()
        ));
    }
    Ok(frames)
}

// ---------------------------------------------------------------------------
// Writing Matroska (for tests and simulate-rms)

fn ebml_id(out: &mut Vec<u8>, id: u32) {
    let b = id.to_be_bytes();
    let skip = b.iter().position(|&x| x != 0).unwrap_or(3);
    out.extend_from_slice(&b[skip..]);
}

fn ebml_size(out: &mut Vec<u8>, n: u64) {
    for len in 1..=8u32 {
        if n < (1u64 << (7 * len)) - 1 {
            let v = n | (1u64 << (7 * len));
            out.extend_from_slice(&v.to_be_bytes()[(8 - len as usize)..]);
            return;
        }
    }
    out.extend_from_slice(&(n | (1u64 << 56)).to_be_bytes()); // not reached for our sizes
}

fn el(out: &mut Vec<u8>, id: u32, body: &[u8]) {
    ebml_id(out, id);
    ebml_size(out, body.len() as u64);
    out.extend_from_slice(body);
}

fn el_uint(out: &mut Vec<u8>, id: u32, v: u64) {
    let b = v.to_be_bytes();
    let skip = b.iter().position(|&x| x != 0).unwrap_or(7);
    el(out, id, &b[skip..]);
}

/// One frame to write: timestamp in milliseconds, keyframe flag, and the
/// frame as an Annex B stream (converted to length-prefixed form here).
pub struct MkvFrame {
    pub ts_ms: u64,
    pub keyframe: bool,
    pub annexb: Vec<u8>,
}

/// Write an H.264 Matroska file the way GStreamer's `matroskamux` lays it
/// out: EBML header, Segment with Info (1 ms timestamp scale), one video
/// track `V_MPEG4/ISO/AVC` with an `avcC` CodecPrivate, then Clusters of
/// SimpleBlocks holding length-prefixed (4-byte) NAL units, a new Cluster at
/// every keyframe. SPS and PPS go into CodecPrivate, not into the frames.
pub fn write_mkv(path: &Path, width: u32, height: u32, fps: f64, frames: &[MkvFrame]) -> Result<(), String> {
    let mut sps: Option<Vec<u8>> = None;
    let mut pps: Option<Vec<u8>> = None;
    let mut samples: Vec<Vec<u8>> = Vec::with_capacity(frames.len());
    for f in frames {
        let mut s = Vec::with_capacity(f.annexb.len());
        for n in split_annexb(&f.annexb) {
            match n[0] & 0x1f {
                7 => sps = sps.or_else(|| Some(n.to_vec())),
                8 => pps = pps.or_else(|| Some(n.to_vec())),
                9 => {}
                _ => {
                    s.extend_from_slice(&(n.len() as u32).to_be_bytes());
                    s.extend_from_slice(n);
                }
            }
        }
        samples.push(s);
    }
    let (sps, pps) = match (sps, pps) {
        (Some(a), Some(b)) => (a, b),
        _ => return Err("the H.264 stream has no SPS/PPS to put in the Matroska header".into()),
    };
    let mut out = Vec::new();
    let mut hdr = Vec::new();
    el_uint(&mut hdr, 0x4286, 1);
    el_uint(&mut hdr, 0x42F7, 1);
    el_uint(&mut hdr, 0x42F2, 4);
    el_uint(&mut hdr, 0x42F3, 8);
    el(&mut hdr, 0x4282, b"matroska");
    el_uint(&mut hdr, 0x4287, 4);
    el_uint(&mut hdr, 0x4285, 2);
    el(&mut out, 0x1A45DFA3, &hdr);

    let mut seg = Vec::new();
    let mut info = Vec::new();
    el_uint(&mut info, 0x2AD7B1, 1_000_000);
    el(&mut info, 0x4D80, b"timelight synthetic (matroskamux layout)");
    el(&mut info, 0x5741, b"timelight");
    let dur = frames.last().map_or(0, |f| f.ts_ms) as f64 + 1000.0 / fps;
    el(&mut info, 0x4489, &dur.to_be_bytes());
    el(&mut seg, 0x1549A966, &info);

    let mut te = Vec::new();
    el_uint(&mut te, 0xD7, 1);
    el_uint(&mut te, 0x73C5, 1);
    el_uint(&mut te, 0x83, 1);
    el(&mut te, 0x86, b"V_MPEG4/ISO/AVC");
    el_uint(&mut te, 0x23E383, (1e9 / fps).round() as u64);
    el(&mut te, 0x63A2, &crate::h264::build_avcc(&sps, &pps));
    let mut vid = Vec::new();
    el_uint(&mut vid, 0xB0, width as u64);
    el_uint(&mut vid, 0xBA, height as u64);
    el(&mut te, 0xE0, &vid);
    let mut tracks = Vec::new();
    el(&mut tracks, 0xAE, &te);
    el(&mut seg, 0x1654AE6B, &tracks);

    let mut k = 0;
    while k < frames.len() {
        let base = frames[k].ts_ms;
        let mut cl = Vec::new();
        el_uint(&mut cl, 0xE7, base);
        let mut j = k;
        while j < frames.len() && (j == k || !frames[j].keyframe) && frames[j].ts_ms - base < 30_000 {
            let rel = (frames[j].ts_ms - base) as i16;
            let mut b = vec![0x81];
            b.extend_from_slice(&rel.to_be_bytes());
            b.push(if frames[j].keyframe { 0x80 } else { 0x00 });
            b.extend_from_slice(&samples[j]);
            el(&mut cl, 0xA3, &b);
            j += 1;
        }
        el(&mut seg, 0x1F43B675, &cl);
        k = j;
    }
    el(&mut out, 0x18538067, &seg);
    let mut f = std::fs::File::create(path).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    f.write_all(&out).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Encode greyscale frames to H.264 with the built-in OpenH264 encoder
/// (Constrained Baseline: CAVLC, no B-frames). Returns one Annex B buffer per
/// frame. `full_range` sets the VUI flag.
pub fn encode_grey(width: usize, height: usize, fps: f64, frames: impl Iterator<Item = Vec<u8>>, full_range: bool, keyframe_every: u32) -> Result<Vec<(bool, Vec<u8>)>, String> {
    encode_grey_at(width, height, fps, frames, full_range, keyframe_every, None)
}

/// As [`encode_grey`], with a target bit rate (bits per second) instead of fixed quality.
pub fn encode_grey_at(width: usize, height: usize, fps: f64, frames: impl Iterator<Item = Vec<u8>>, full_range: bool, keyframe_every: u32, bitrate: Option<u32>) -> Result<Vec<(bool, Vec<u8>)>, String> {
    use openh264::encoder::{BitRate, Encoder, EncoderConfig, FrameRate, FrameType, IntraFramePeriod, QpRange, RateControlMode, VuiConfig};
    use openh264::formats::YUVBuffer;
    use openh264::OpenH264API;
    let cfg = EncoderConfig::new()
        .max_frame_rate(FrameRate::from_hz(fps as f32))
        .bitrate(BitRate::from_bps(bitrate.unwrap_or((width * height * 25 / 4).max(400_000) as u32)))
        .rate_control_mode(if bitrate.is_some() { RateControlMode::Bitrate } else { RateControlMode::Off })
        .qp(if bitrate.is_some() { QpRange::new(10, 51) } else { QpRange::new(10, 24) })
        .skip_frames(false)
        .scene_change_detect(false)
        .adaptive_quantization(false)
        .background_detection(false)
        .intra_frame_period(IntraFramePeriod::from_num_frames(keyframe_every))
        .vui(VuiConfig::bt709().full_range(full_range));
    let mut enc = Encoder::with_api_config(OpenH264API::from_source(), cfg).map_err(|e| format!("encoder: {e}"))?;
    let mut out = Vec::new();
    let chroma = vec![128u8; (width / 2) * (height / 2) * 2];
    for g in frames {
        if g.len() != width * height {
            return Err("frame has the wrong size".into());
        }
        let mut yuv = g;
        yuv.extend_from_slice(&chroma);
        let buf = YUVBuffer::from_vec(yuv, width, height);
        let bs = enc.encode(&buf).map_err(|e| format!("encoder: {e}"))?;
        let key = matches!(bs.frame_type(), FrameType::IDR | FrameType::I);
        let v = bs.to_vec();
        if v.is_empty() {
            return Err("the encoder skipped a frame".into());
        }
        out.push((key, v));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_write_demux_decode_roundtrip() {
        let (w, h) = (64usize, 48usize);
        let levels = [20u8, 90, 200, 140, 33, 77, 250, 5];
        let frames = levels.iter().map(|&v| {
            let mut f = vec![40u8; w * h];
            for y in 0..8 {
                for x in 0..16 {
                    f[y * w + x] = v;
                }
            }
            f
        });
        let enc = encode_grey(w, h, 25.0, frames, true, 4).unwrap();
        let dir = std::env::temp_dir().join(format!("timelight-video-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.mkv");
        let mk: Vec<MkvFrame> = enc.into_iter().enumerate().map(|(k, (key, d))| MkvFrame { ts_ms: 1000 + k as u64 * 40, keyframe: key, annexb: d }).collect();
        write_mkv(&path, w as u32, h as u32, 25.0, &mk).unwrap();
        let dm = demux_mkv(&path).unwrap();
        assert_eq!(dm.packets.len(), levels.len());
        assert_eq!((dm.width, dm.height), (w, h));
        assert!((dm.packets[3].ts - 1.120).abs() < 1e-9);
        let s = dm.info.sps.clone().unwrap();
        assert_eq!(s.full_range, Some(true));
        let rects = [Rect { x: 0, y: 0, w: 16, h: 8 }, Rect { x: 32, y: 16, w: 16, h: 16 }];
        let m = measure(&dm, &path, &rects, &DecoderChoice::BuiltIn, LumaRange::Auto).unwrap();
        assert_eq!(m.failed, 0);
        assert_eq!(m.frames.len(), levels.len());
        // Lossy compression of a sharp-edged block: a few codes of error.
        for (f, &v) in m.frames.iter().zip(&levels) {
            assert!((f.means[0] - v as f64).abs() < 5.0, "{} vs {v}", f.means[0]);
            assert!((f.means[1] - 40.0).abs() < 2.0);
        }
        // Limited range stretches 16-235 to 0-255.
        let lim = measure(&dm, &path, &rects, &DecoderChoice::BuiltIn, LumaRange::Limited).unwrap();
        assert!((lim.frames[0].means[1] - (m.frames[0].means[1] - 16.0) * 255.0 / 219.0).abs() < 1e-9);
        assert_eq!(m.range_used, LumaRange::Full);
        // An external "decoder" that is not there: a plain error.
        let e = measure(&dm, &path, &rects, &DecoderChoice::External("/nonexistent/decoder {}".into()), LumaRange::Full).unwrap_err();
        assert!(e.contains("external decoder"), "{e}");
        // Not a Matroska file.
        std::fs::write(dir.join("junk.mkv"), b"hello").unwrap();
        assert!(demux_mkv(&dir.join("junk.mkv")).unwrap_err().contains("Matroska"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
