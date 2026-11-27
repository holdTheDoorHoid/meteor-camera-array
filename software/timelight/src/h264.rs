//! Just enough H.264 bitstream reading to (a) hand a Matroska track to a
//! decoder and (b) say plainly what kind of stream a camera sends: profile,
//! level, picture size, CABAC or not, B-frames or not, interlaced or not,
//! luma range. Nothing here decodes pictures.
//!
//! References: ITU-T H.264 sections 7.3.2.1 (sequence parameter set), 7.3.2.2
//! (picture parameter set), 7.3.3 (slice header), E.1.1 (VUI), and ISO/IEC
//! 14496-15 section 5.3.3 (the `avcC` record Matroska stores as CodecPrivate).

/// Read bits from an RBSP (emulation prevention bytes already removed).
struct Bits<'a> {
    d: &'a [u8],
    pos: usize,
}

impl<'a> Bits<'a> {
    fn new(d: &'a [u8]) -> Self {
        Bits { d, pos: 0 }
    }
    fn u1(&mut self) -> Result<u32, String> {
        let byte = self.d.get(self.pos / 8).ok_or("the H.264 header ended early")?;
        let b = (byte >> (7 - (self.pos % 8))) & 1;
        self.pos += 1;
        Ok(b as u32)
    }
    fn u(&mut self, n: u32) -> Result<u32, String> {
        let mut v = 0u32;
        for _ in 0..n {
            v = (v << 1) | self.u1()?;
        }
        Ok(v)
    }
    fn ue(&mut self) -> Result<u32, String> {
        let mut zeros = 0;
        while self.u1()? == 0 {
            zeros += 1;
            if zeros > 31 {
                return Err("an H.264 header contains an impossible number".into());
            }
        }
        if zeros == 0 {
            return Ok(0);
        }
        let rest = self.u(zeros)?;
        Ok(((1u64 << zeros) - 1 + rest as u64).min(u32::MAX as u64) as u32)
    }
    fn se(&mut self) -> Result<i32, String> {
        let k = self.ue()? as i64;
        Ok(if k % 2 == 1 { ((k + 1) / 2) as i32 } else { (-(k / 2)) as i32 })
    }
}

/// Remove emulation prevention bytes (00 00 03 -> 00 00).
pub fn rbsp(nal: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(nal.len());
    let mut zeros = 0;
    for &b in nal {
        if zeros >= 2 && b == 3 {
            zeros = 0;
            continue;
        }
        zeros = if b == 0 { zeros + 1 } else { 0 };
        out.push(b);
    }
    out
}

/// Sequence parameter set: the facts we report and check.
#[derive(Debug, Clone, PartialEq)]
pub struct Sps {
    pub profile_idc: u8,
    pub constraint_flags: u8,
    pub level_idc: u8,
    pub id: u32,
    pub chroma_format_idc: u32,
    pub bit_depth_luma: u32,
    pub frame_mbs_only: bool,
    pub width: u32,
    pub height: u32,
    pub mb_width: u32,
    pub mb_height: u32,
    /// `Some(true)` = full range (0-255), `Some(false)` = limited (16-235),
    /// `None` = the stream does not say.
    pub full_range: Option<bool>,
}

impl Sps {
    pub fn profile_name(&self) -> String {
        let cs1 = self.constraint_flags & 0x40 != 0;
        match self.profile_idc {
            66 if cs1 => "Constrained Baseline".into(),
            66 => "Baseline".into(),
            77 => "Main".into(),
            88 => "Extended".into(),
            100 => "High".into(),
            110 => "High 10".into(),
            122 => "High 4:2:2".into(),
            244 => "High 4:4:4".into(),
            p => format!("profile {p}"),
        }
    }
    pub fn level_name(&self) -> String {
        if self.level_idc == 11 && self.constraint_flags & 0x10 != 0 && self.profile_idc == 66 {
            return "1b".into();
        }
        format!("{}.{}", self.level_idc / 10, self.level_idc % 10)
    }
}

fn skip_scaling_list(b: &mut Bits, size: usize) -> Result<(), String> {
    let mut last = 8i32;
    let mut next = 8i32;
    for _ in 0..size {
        if next != 0 {
            let delta = b.se()? as i64;
            next = (last as i64 + delta + 256).rem_euclid(256) as i32;
        }
        if next != 0 {
            last = next;
        }
    }
    Ok(())
}

/// Parse a sequence parameter set NAL unit (including its one-byte header).
pub fn parse_sps(nal: &[u8]) -> Result<Sps, String> {
    if nal.is_empty() || nal[0] & 0x1f != 7 {
        return Err("not a sequence parameter set".into());
    }
    let d = rbsp(&nal[1..]);
    let mut b = Bits::new(&d);
    let profile_idc = b.u(8)? as u8;
    let constraint_flags = b.u(8)? as u8;
    let level_idc = b.u(8)? as u8;
    let id = b.ue()?;
    let mut chroma_format_idc = 1;
    let mut bit_depth_luma = 8;
    if matches!(profile_idc, 100 | 110 | 122 | 244 | 44 | 83 | 86 | 118 | 128 | 138 | 139 | 134 | 135) {
        chroma_format_idc = b.ue()?;
        if chroma_format_idc == 3 {
            b.u1()?;
        }
        bit_depth_luma = b.ue()?.saturating_add(8);
        let _bit_depth_chroma = b.ue()?;
        b.u1()?; // qpprime_y_zero_transform_bypass_flag
        if b.u1()? == 1 {
            let n = if chroma_format_idc != 3 { 8 } else { 12 };
            for i in 0..n {
                if b.u1()? == 1 {
                    skip_scaling_list(&mut b, if i < 6 { 16 } else { 64 })?;
                }
            }
        }
    }
    b.ue()?; // log2_max_frame_num_minus4
    let poc_type = b.ue()?;
    if poc_type == 0 {
        b.ue()?;
    } else if poc_type == 1 {
        b.u1()?;
        b.se()?;
        b.se()?;
        let n = b.ue()?;
        if n > 255 {
            return Err("the sequence parameter set is not valid H.264".into());
        }
        for _ in 0..n {
            b.se()?;
        }
    }
    b.ue()?; // max_num_ref_frames
    b.u1()?; // gaps_in_frame_num_value_allowed_flag
    let mb_width = b.ue()?.saturating_add(1);
    let map_height = b.ue()?.saturating_add(1);
    if mb_width > 2048 || map_height > 2048 {
        return Err("the sequence parameter set gives an impossible picture size".into());
    }
    let frame_mbs_only = b.u1()? == 1;
    if !frame_mbs_only {
        b.u1()?;
    }
    b.u1()?; // direct_8x8_inference_flag
    let (mut cl, mut cr, mut ct, mut cb) = (0, 0, 0, 0);
    if b.u1()? == 1 {
        cl = b.ue()?;
        cr = b.ue()?;
        ct = b.ue()?;
        cb = b.ue()?;
    }
    let mb_height = map_height * if frame_mbs_only { 1 } else { 2 };
    let (sub_w, sub_h) = match chroma_format_idc {
        1 => (2, 2),
        2 => (2, 1),
        _ => (1, 1),
    };
    let crop_x: u32 = if chroma_format_idc == 0 { 1 } else { sub_w };
    let crop_y: u32 = (if chroma_format_idc == 0 { 1 } else { sub_h }) * if frame_mbs_only { 1 } else { 2 };
    let width = (mb_width * 16).saturating_sub(crop_x.saturating_mul(cl.saturating_add(cr)));
    let height = (mb_height * 16).saturating_sub(crop_y.saturating_mul(ct.saturating_add(cb)));
    let mut full_range = None;
    // VUI, up to the video signal type. A truncated VUI is not an error for us.
    let vui = (|| -> Result<Option<bool>, String> {
        if b.u1()? == 0 {
            return Ok(None);
        }
        if b.u1()? == 1 {
            let idc = b.u(8)?;
            if idc == 255 {
                b.u(16)?;
                b.u(16)?;
            }
        }
        if b.u1()? == 1 {
            b.u1()?;
        }
        if b.u1()? == 1 {
            b.u(3)?;
            return Ok(Some(b.u1()? == 1));
        }
        Ok(None)
    })();
    if let Ok(v) = vui {
        full_range = v;
    }
    Ok(Sps { profile_idc, constraint_flags, level_idc, id, chroma_format_idc, bit_depth_luma, frame_mbs_only, width, height, mb_width, mb_height, full_range })
}

/// Picture parameter set: the facts we report.
#[derive(Debug, Clone, PartialEq)]
pub struct Pps {
    pub id: u32,
    pub sps_id: u32,
    pub cabac: bool,
    pub slice_groups: u32,
    pub weighted_bipred_idc: u32,
}

pub fn parse_pps(nal: &[u8]) -> Result<Pps, String> {
    if nal.is_empty() || nal[0] & 0x1f != 8 {
        return Err("not a picture parameter set".into());
    }
    let d = rbsp(&nal[1..]);
    let mut b = Bits::new(&d);
    let id = b.ue()?;
    let sps_id = b.ue()?;
    let cabac = b.u1()? == 1;
    b.u1()?; // bottom_field_pic_order_in_frame_present_flag
    let slice_groups = b.ue()?.saturating_add(1);
    let mut weighted_bipred_idc = 0;
    if slice_groups == 1 {
        b.ue()?;
        b.ue()?;
        b.u1()?; // weighted_pred_flag
        weighted_bipred_idc = b.u(2)?;
    }
    Ok(Pps { id, sps_id, cabac, slice_groups, weighted_bipred_idc })
}

/// Slice type of a coded slice NAL (types 1 and 5): 0 P, 1 B, 2 I, 3 SP, 4 SI.
pub fn slice_type(nal: &[u8]) -> Option<u32> {
    let t = nal.first()? & 0x1f;
    if t != 1 && t != 5 {
        return None;
    }
    let d = rbsp(&nal[1..nal.len().min(32)]);
    let mut b = Bits::new(&d);
    b.ue().ok()?; // first_mb_in_slice
    Some(b.ue().ok()? % 5)
}

/// Split an Annex B byte stream (00 00 01 / 00 00 00 01 start codes) into NAL units.
pub fn split_annexb(data: &[u8]) -> Vec<&[u8]> {
    let mut starts = Vec::new();
    let mut i = 0;
    while i + 2 < data.len() {
        if data[i] == 0 && data[i + 1] == 0 && data[i + 2] == 1 {
            starts.push(i + 3);
            i += 3;
        } else {
            i += 1;
        }
    }
    let mut out = Vec::new();
    for (k, &s) in starts.iter().enumerate() {
        let mut e = if k + 1 < starts.len() { starts[k + 1] - 3 } else { data.len() };
        while e > s && data[e - 1] == 0 {
            e -= 1;
        }
        if e > s {
            out.push(&data[s..e]);
        }
    }
    out
}

/// The `avcC` decoder configuration record (Matroska CodecPrivate for
/// `V_MPEG4/ISO/AVC`): NAL length size and the SPS/PPS units.
#[derive(Debug, Clone)]
pub struct AvcConfig {
    pub length_size: usize,
    pub sps: Vec<Vec<u8>>,
    pub pps: Vec<Vec<u8>>,
}

pub fn parse_avcc(d: &[u8]) -> Result<AvcConfig, String> {
    let bad = || "the video track's H.264 configuration (avcC) is damaged".to_string();
    if d.len() < 7 || d[0] != 1 {
        return Err(bad());
    }
    let length_size = (d[4] & 3) as usize + 1;
    if length_size == 3 {
        return Err(bad());
    }
    let mut p = 5;
    let take = |p: &mut usize, n_bits_mask: u8| -> Result<Vec<Vec<u8>>, String> {
        let n = (*d.get(*p).ok_or_else(bad)? & n_bits_mask) as usize;
        *p += 1;
        let mut v = Vec::new();
        for _ in 0..n {
            if *p + 2 > d.len() {
                return Err(bad());
            }
            let len = u16::from_be_bytes([d[*p], d[*p + 1]]) as usize;
            *p += 2;
            if *p + len > d.len() {
                return Err(bad());
            }
            v.push(d[*p..*p + len].to_vec());
            *p += len;
        }
        Ok(v)
    };
    let sps = take(&mut p, 0x1f)?;
    let pps = take(&mut p, 0xff)?;
    Ok(AvcConfig { length_size, sps, pps })
}

/// Build an `avcC` record from SPS and PPS units (used when writing test files).
pub fn build_avcc(sps: &[u8], pps: &[u8]) -> Vec<u8> {
    let mut v = vec![1, sps.get(1).copied().unwrap_or(66), sps.get(2).copied().unwrap_or(0), sps.get(3).copied().unwrap_or(30), 0xff, 0xe1];
    v.extend_from_slice(&(sps.len() as u16).to_be_bytes());
    v.extend_from_slice(sps);
    v.push(1);
    v.extend_from_slice(&(pps.len() as u16).to_be_bytes());
    v.extend_from_slice(pps);
    v
}

/// Split a length-prefixed (AVCC) sample into NAL units.
pub fn split_avcc(sample: &[u8], length_size: usize) -> Result<Vec<&[u8]>, String> {
    let mut out = Vec::new();
    let mut p = 0;
    while p < sample.len() {
        if p + length_size > sample.len() {
            return Err("a video frame is cut short (NAL length runs past the end)".into());
        }
        let mut len = 0usize;
        for k in 0..length_size {
            len = (len << 8) | sample[p + k] as usize;
        }
        p += length_size;
        if p + len > sample.len() {
            return Err("a video frame is cut short (NAL unit runs past the end)".into());
        }
        if len > 0 {
            out.push(&sample[p..p + len]);
        }
        p += len;
    }
    Ok(out)
}

/// Append NAL units to an Annex B buffer.
pub fn push_annexb(out: &mut Vec<u8>, nal: &[u8]) {
    out.extend_from_slice(&[0, 0, 0, 1]);
    out.extend_from_slice(nal);
}

/// What we learned about a stream.
#[derive(Debug, Clone, Default)]
pub struct StreamInfo {
    pub sps: Option<Sps>,
    pub cabac: Option<bool>,
    pub weighted_bipred_idc: u32,
    pub slice_groups: u32,
    pub frames: usize,
    pub i_slices: usize,
    pub p_slices: usize,
    pub b_slices: usize,
    pub other_slices: usize,
}

impl StreamInfo {
    pub fn note_nal(&mut self, nal: &[u8]) {
        match nal.first().map(|h| h & 0x1f) {
            Some(7) => {
                if let Ok(s) = parse_sps(nal) {
                    self.sps = Some(s);
                }
            }
            Some(8) => {
                if let Ok(p) = parse_pps(nal) {
                    self.cabac = Some(p.cabac);
                    self.weighted_bipred_idc = p.weighted_bipred_idc;
                    self.slice_groups = p.slice_groups;
                }
            }
            Some(1) | Some(5) => match slice_type(nal) {
                Some(0) => self.p_slices += 1,
                Some(1) => self.b_slices += 1,
                Some(2) => self.i_slices += 1,
                _ => self.other_slices += 1,
            },
            _ => {}
        }
    }

    /// One line for a person.
    pub fn describe(&self) -> String {
        let mut s = match &self.sps {
            Some(p) => format!(
                "H.264 {} profile, level {}, {}x{}, {}{}",
                p.profile_name(),
                p.level_name(),
                p.width,
                p.height,
                if p.frame_mbs_only { "progressive" } else { "INTERLACED" },
                match p.full_range {
                    Some(true) => ", full-range luma (0-255)",
                    Some(false) => ", limited-range luma (16-235)",
                    None => ", luma range not stated",
                }
            ),
            None => "H.264 (no sequence parameter set seen)".into(),
        };
        if let Some(c) = self.cabac {
            s.push_str(if c { ", CABAC" } else { ", CAVLC" });
        }
        s.push_str(&format!(
            ", {} frames: slices I {} / P {} / B {}{}",
            self.frames,
            self.i_slices,
            self.p_slices,
            self.b_slices,
            if self.other_slices > 0 { format!(" / other {}", self.other_slices) } else { String::new() }
        ));
        s
    }

    /// Things the built-in decoder (OpenH264) cannot handle, as plain reasons.
    /// Empty means it should decode.
    pub fn unsupported(&self) -> Vec<String> {
        let mut v = Vec::new();
        if let Some(p) = &self.sps {
            if !p.frame_mbs_only {
                v.push("the video is interlaced, which the built-in decoder does not support".into());
            }
            if p.bit_depth_luma != 8 {
                v.push(format!("the video has {}-bit samples; the built-in decoder handles 8-bit only", p.bit_depth_luma));
            }
            if p.chroma_format_idc > 1 {
                v.push("the video uses 4:2:2 or 4:4:4 colour; the built-in decoder handles 4:2:0 only".into());
            }
            if p.mb_width as u64 * p.mb_height as u64 > 36864 {
                v.push(format!("the picture ({}x{}) is larger than the built-in decoder's limit of 36864 macroblocks (about 4096x2304)", p.width, p.height));
            }
        }
        if self.slice_groups > 1 {
            v.push("the video uses slice groups (FMO), which the built-in decoder does not support".into());
        }
        v
    }

    /// Things the built-in decoder handles in its source code but that no test
    /// here has exercised, as plain notes.
    pub fn untested(&self) -> Vec<String> {
        let mut v = Vec::new();
        if self.cabac == Some(true) {
            v.push("CABAC entropy coding".to_string());
        }
        if self.b_slices > 0 {
            v.push("B-frames".to_string());
            if self.weighted_bipred_idc == 1 {
                v.push("explicit weighted bi-prediction (OpenH264 notes this as not supported; brightness of B-frames may be wrong)".to_string());
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Write bits for building test headers.
    struct W {
        v: Vec<u8>,
        n: usize,
    }
    impl W {
        fn new() -> Self {
            W { v: Vec::new(), n: 0 }
        }
        fn bit(&mut self, b: u32) {
            if self.n % 8 == 0 {
                self.v.push(0);
            }
            if b != 0 {
                let last = self.v.len() - 1;
                self.v[last] |= 1 << (7 - self.n % 8);
            }
            self.n += 1;
        }
        fn u(&mut self, n: u32, v: u32) {
            for i in (0..n).rev() {
                self.bit((v >> i) & 1);
            }
        }
        fn ue(&mut self, v: u32) {
            let x = v + 1;
            let len = 32 - x.leading_zeros();
            for _ in 0..len - 1 {
                self.bit(0);
            }
            self.u(len, x);
        }
    }

    #[test]
    fn sps_high_profile_4k_with_vui() {
        let mut w = W::new();
        w.u(8, 100);
        w.u(8, 0);
        w.u(8, 51);
        w.ue(0);
        w.ue(1); // chroma 4:2:0
        w.ue(0);
        w.ue(0);
        w.bit(0);
        w.bit(0); // no scaling matrix
        w.ue(0); // log2_max_frame_num
        w.ue(0); // poc type 0
        w.ue(2);
        w.ue(4);
        w.bit(0);
        w.ue(239); // 240 MBs wide
        w.ue(134); // 135 MBs high
        w.bit(1); // frame_mbs_only
        w.bit(1);
        w.bit(0); // no crop (2160 = 135*16)
        w.bit(1); // VUI
        w.bit(0);
        w.bit(0);
        w.bit(1);
        w.u(3, 5);
        w.bit(1); // full range
        w.bit(0);
        w.bit(1); // stop bit-ish padding
        let mut nal = vec![0x67];
        nal.extend_from_slice(&w.v);
        let s = parse_sps(&nal).unwrap();
        assert_eq!((s.width, s.height), (3840, 2160));
        assert_eq!(s.profile_name(), "High");
        assert_eq!(s.level_name(), "5.1");
        assert_eq!(s.full_range, Some(true));
        let mut info = StreamInfo { sps: Some(s), ..Default::default() };
        assert!(info.unsupported().is_empty());
        info.sps.as_mut().unwrap().frame_mbs_only = false;
        assert!(info.unsupported()[0].contains("interlaced"));
    }

    #[test]
    fn random_bytes_never_panic() {
        let mut r = crate::rng::Rng::new(9);
        for len in [0usize, 1, 2, 3, 5, 8, 16, 40, 200] {
            for _ in 0..300 {
                let mut v: Vec<u8> = (0..len).map(|_| (r.next_u64() & 0xff) as u8).collect();
                let _ = split_annexb(&v);
                let _ = split_avcc(&v, 4);
                let _ = parse_avcc(&v);
                let _ = crate::rms::parse_ft(&v);
                if !v.is_empty() {
                    v[0] = 0x67;
                    let _ = parse_sps(&v);
                    v[0] = 0x68;
                    let _ = parse_pps(&v);
                    v[0] = 0x65;
                    let _ = slice_type(&v);
                    let mut info = StreamInfo::default();
                    info.note_nal(&v);
                    let _ = info.describe();
                }
            }
        }
    }

    #[test]
    fn annexb_and_avcc_roundtrip() {
        let sps = vec![0x67, 66, 0xc0, 30, 0xaa];
        let pps = vec![0x68, 0xce, 0x38, 0x80];
        let cfg = parse_avcc(&build_avcc(&sps, &pps)).unwrap();
        assert_eq!(cfg.length_size, 4);
        assert_eq!(cfg.sps[0], sps);
        assert_eq!(cfg.pps[0], pps);
        let mut ab = Vec::new();
        push_annexb(&mut ab, &sps);
        push_annexb(&mut ab, &pps);
        let nals = split_annexb(&ab);
        assert_eq!(nals, vec![&sps[..], &pps[..]]);
        let sample = [0, 0, 0, 2, 0x65, 0x88, 0, 0, 0, 9];
        assert!(split_avcc(&sample, 4).is_err());
        assert_eq!(split_avcc(&sample[..6], 4).unwrap(), vec![&[0x65u8, 0x88][..]]);
        assert!(parse_avcc(&[1, 2]).is_err());
        assert_eq!(rbsp(&[0, 0, 3, 1]), vec![0, 0, 1]);
    }
}
