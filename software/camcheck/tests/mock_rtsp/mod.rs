//! A tiny RTSP camera that runs on the loopback interface, for tests.
//!
//! It answers DESCRIBE / SETUP / PLAY (optionally behind Basic authentication) and then
//! sends a synthetic H.264 stream over the RTSP connection (RTP over TCP, "interleaved").
//!
//! The video is not real picture data: the parameter sets (SPS/PPS) are genuine and
//! built here bit by bit, so picture size and declared frame rate are real, but the
//! frame contents are filler bytes. That is enough for camcheck, which never decodes
//! pictures. It does mean these tests say nothing about decoding.

#![allow(dead_code)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub struct StreamPlan {
    pub width_mbs: u32,
    pub height_mbs: u32,
    /// Frames per second written in the SPS (time_scale / (2 * num_units_in_tick)).
    pub sps_fps: u32,
    /// Frames per second actually sent.
    pub fps: u32,
    /// How many frame slots to send (including skipped ones).
    pub frames: u32,
    pub gop: u32,
    /// Frame slots that are never sent (their timestamps are skipped).
    pub drop: Vec<u32>,
    /// Frame slots whose RTP packet is "lost": its sequence number is used up but the
    /// packet is never sent.
    pub lose_packet: Vec<u32>,
    /// Put SPS/PPS in the SDP (true) or send them in-band before each key frame (false).
    pub sprop_in_sdp: bool,
    /// Require this user:password with Basic authentication.
    pub auth: Option<(String, String)>,
}

impl Default for StreamPlan {
    fn default() -> Self {
        StreamPlan {
            width_mbs: 240,
            height_mbs: 135,
            sps_fps: 25,
            fps: 25,
            frames: 100,
            gop: 25,
            drop: vec![],
            lose_packet: vec![],
            sprop_in_sdp: true,
            auth: None,
        }
    }
}

// ------------------------------------------------------------------ bitstream helpers

struct BitWriter {
    bytes: Vec<u8>,
    bit: u8,
}

impl BitWriter {
    fn new() -> Self {
        BitWriter {
            bytes: vec![],
            bit: 0,
        }
    }
    fn put(&mut self, v: bool) {
        if self.bit == 0 {
            self.bytes.push(0);
        }
        if v {
            *self.bytes.last_mut().unwrap() |= 0x80 >> self.bit;
        }
        self.bit = (self.bit + 1) % 8;
    }
    fn u(&mut self, bits: u32, v: u32) {
        for i in (0..bits).rev() {
            self.put((v >> i) & 1 == 1);
        }
    }
    fn ue(&mut self, v: u32) {
        let x = v + 1;
        let len = 32 - x.leading_zeros();
        self.u(len - 1, 0);
        self.u(len, x);
    }
    fn trailing(mut self) -> Vec<u8> {
        self.put(true);
        while self.bit != 0 {
            self.put(false);
        }
        self.bytes
    }
}

/// Insert emulation-prevention bytes (00 00 0x -> 00 00 03 0x for x <= 3).
fn escape(rbsp: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut zeros = 0;
    for &b in rbsp {
        if zeros >= 2 && b <= 3 {
            out.push(3);
            zeros = 0;
        }
        out.push(b);
        zeros = if b == 0 { zeros + 1 } else { 0 };
    }
    out
}

pub fn sps(width_mbs: u32, height_mbs: u32, fps: u32) -> Vec<u8> {
    let mut w = BitWriter::new();
    w.u(8, 77); // profile_idc: Main
    w.u(8, 0x40); // constraint flags
    w.u(8, 51); // level 5.1
    w.ue(0); // seq_parameter_set_id
    w.ue(0); // log2_max_frame_num_minus4
    w.ue(2); // pic_order_cnt_type
    w.ue(1); // max_num_ref_frames
    w.u(1, 0); // gaps_in_frame_num_value_allowed_flag
    w.ue(width_mbs - 1);
    w.ue(height_mbs - 1);
    w.u(1, 1); // frame_mbs_only_flag
    w.u(1, 1); // direct_8x8_inference_flag
    w.u(1, 0); // frame_cropping_flag
    w.u(1, 1); // vui_parameters_present_flag
    w.u(1, 0); // aspect_ratio_info_present_flag
    w.u(1, 0); // overscan_info_present_flag
    w.u(1, 0); // video_signal_type_present_flag
    w.u(1, 0); // chroma_loc_info_present_flag
    w.u(1, 1); // timing_info_present_flag
    w.u(32, 1); // num_units_in_tick
    w.u(32, 2 * fps); // time_scale
    w.u(1, 1); // fixed_frame_rate_flag
    w.u(1, 0); // nal_hrd_parameters_present_flag
    w.u(1, 0); // vcl_hrd_parameters_present_flag
    w.u(1, 0); // pic_struct_present_flag
    w.u(1, 0); // bitstream_restriction_flag
    let mut nal = vec![0x67];
    nal.extend(escape(&w.trailing()));
    nal
}

pub fn pps() -> Vec<u8> {
    let mut w = BitWriter::new();
    w.ue(0); // pic_parameter_set_id
    w.ue(0); // seq_parameter_set_id
    w.u(1, 0); // entropy_coding_mode_flag
    w.u(1, 0); // bottom_field_pic_order_in_frame_present_flag
    w.ue(0); // num_slice_groups_minus1
    w.ue(0); // num_ref_idx_l0_default_active_minus1
    w.ue(0); // num_ref_idx_l1_default_active_minus1
    w.u(1, 0); // weighted_pred_flag
    w.u(2, 0); // weighted_bipred_idc
    w.ue(0); // pic_init_qp_minus26 (se 0 == ue 0)
    w.ue(0); // pic_init_qs_minus26
    w.ue(0); // chroma_qp_index_offset
    w.u(1, 1); // deblocking_filter_control_present_flag
    w.u(1, 0); // constrained_intra_pred_flag
    w.u(1, 0); // redundant_pic_cnt_present_flag
    let mut nal = vec![0x68];
    nal.extend(escape(&w.trailing()));
    nal
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in data.chunks(3) {
        let b = [c[0], *c.get(1).unwrap_or(&0), *c.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= c.len() {
                out.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

// ------------------------------------------------------------------ server

pub struct MockCamera {
    pub port: u16,
    pub handle: JoinHandle<Result<(), String>>,
}

impl MockCamera {
    pub fn url(&self) -> String {
        format!("rtsp://127.0.0.1:{}/stream1", self.port)
    }
    pub fn url_with(&self, user: &str, pass: &str) -> String {
        format!("rtsp://{user}:{pass}@127.0.0.1:{}/stream1", self.port)
    }
}

/// Start a mock camera on 127.0.0.1 (any free port). It serves one client and stops.
pub fn start(plan: StreamPlan) -> MockCamera {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let port = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        let (sock, _) = listener.accept().map_err(|e| e.to_string())?;
        sock.set_read_timeout(Some(Duration::from_secs(20))).ok();
        serve(sock, port, &plan)
    });
    MockCamera { port, handle }
}

struct Request {
    method: String,
    cseq: String,
    headers: Vec<(String, String)>,
}

fn read_request(r: &mut BufReader<TcpStream>) -> Result<Option<Request>, String> {
    let mut first = String::new();
    loop {
        first.clear();
        if r.read_line(&mut first).map_err(|e| e.to_string())? == 0 {
            return Ok(None);
        }
        if !first.trim().is_empty() {
            break;
        }
    }
    let method = first.split_whitespace().next().unwrap_or("").to_string();
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        if r.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
            return Ok(None);
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    let get = |k: &str| headers.iter().find(|(h, _)| h == k).map(|(_, v)| v.clone());
    if let Some(len) = get("content-length").and_then(|v| v.parse::<usize>().ok()) {
        let mut body = vec![0; len];
        r.read_exact(&mut body).map_err(|e| e.to_string())?;
    }
    let cseq = get("cseq").unwrap_or_default();
    Ok(Some(Request {
        method,
        cseq,
        headers,
    }))
}

fn reply(
    w: &mut TcpStream,
    cseq: &str,
    status: &str,
    extra: &str,
    body: &str,
) -> Result<(), String> {
    let mut msg = format!("RTSP/1.0 {status}\r\nCSeq: {cseq}\r\n{extra}");
    if !body.is_empty() {
        msg.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    msg.push_str("\r\n");
    msg.push_str(body);
    w.write_all(msg.as_bytes()).map_err(|e| e.to_string())
}

const SSRC: u32 = 0x1122_3344;
const TS_BASE: u32 = 0xFFFF_0000; // close to wrap-around, to exercise unwrapping
const SEQ_BASE: u16 = 65_500; // likewise for sequence numbers

fn serve(sock: TcpStream, port: u16, plan: &StreamPlan) -> Result<(), String> {
    let mut w = sock.try_clone().map_err(|e| e.to_string())?;
    let mut r = BufReader::new(sock);
    let sps = sps(plan.width_mbs, plan.height_mbs, plan.sps_fps);
    let pps = pps();
    let session = "Session: 6c7a2f91;timeout=60\r\n";
    let expected_auth = plan
        .auth
        .as_ref()
        .map(|(u, p)| format!("Basic {}", base64(format!("{u}:{p}").as_bytes())));

    loop {
        let Some(req) = read_request(&mut r)? else {
            return Ok(());
        };
        if let Some(exp) = &expected_auth {
            let got = req
                .headers
                .iter()
                .find(|(h, _)| h == "authorization")
                .map(|(_, v)| v);
            if got != Some(exp) {
                reply(
                    &mut w,
                    &req.cseq,
                    "401 Unauthorized",
                    "WWW-Authenticate: Basic realm=\"mock\"\r\n",
                    "",
                )?;
                continue;
            }
        }
        match req.method.as_str() {
            "OPTIONS" => reply(
                &mut w,
                &req.cseq,
                "200 OK",
                "Public: OPTIONS, DESCRIBE, SETUP, PLAY, TEARDOWN, GET_PARAMETER\r\n",
                "",
            )?,
            "DESCRIBE" => {
                let fmtp = if plan.sprop_in_sdp {
                    format!(
                        "a=fmtp:96 packetization-mode=1;profile-level-id=4D4033;sprop-parameter-sets={},{}\r\n",
                        base64(&sps),
                        base64(&pps)
                    )
                } else {
                    "a=fmtp:96 packetization-mode=1\r\n".to_string()
                };
                let sdp = format!(
                    "v=0\r\no=- 1 1 IN IP4 127.0.0.1\r\ns=mock camera\r\nt=0 0\r\na=tool:mockcam 1.0\r\na=control:*\r\n\
                     m=video 0 RTP/AVP 96\r\na=rtpmap:96 H264/90000\r\n{fmtp}a=framerate:{}\r\na=control:trackID=0\r\n",
                    plan.fps
                );
                reply(
                    &mut w,
                    &req.cseq,
                    "200 OK",
                    &format!(
                        "Content-Base: rtsp://127.0.0.1:{port}/stream1/\r\nContent-Type: application/sdp\r\n"
                    ),
                    &sdp,
                )?;
            }
            "SETUP" => reply(
                &mut w,
                &req.cseq,
                "200 OK",
                &format!(
                    "Transport: RTP/AVP/TCP;unicast;interleaved=0-1;ssrc={SSRC:08X}\r\n{session}"
                ),
                "",
            )?,
            "PLAY" => {
                reply(
                    &mut w,
                    &req.cseq,
                    "200 OK",
                    &format!(
                        "{session}RTP-Info: url=rtsp://127.0.0.1:{port}/stream1/trackID=0;seq={SEQ_BASE};rtptime={TS_BASE}\r\n"
                    ),
                    "",
                )?;
                // Drain anything the client sends from now on (RTCP, keepalives).
                std::thread::spawn(move || {
                    let mut sink = [0u8; 4096];
                    while matches!(r.read(&mut sink), Ok(n) if n > 0) {}
                });
                return send_stream(&mut w, plan, &sps, &pps);
            }
            "TEARDOWN" => {
                reply(&mut w, &req.cseq, "200 OK", session, "")?;
                return Ok(());
            }
            _ => reply(&mut w, &req.cseq, "200 OK", session, "")?,
        }
    }
}

fn rtp(seq: u16, ts: u32, mark: bool, payload: &[u8]) -> Vec<u8> {
    let mut p = Vec::with_capacity(16 + payload.len());
    let len = (12 + payload.len()) as u16;
    p.push(b'$');
    p.push(0);
    p.extend(len.to_be_bytes());
    p.push(0x80);
    p.push(if mark { 0x80 | 96 } else { 96 });
    p.extend(seq.to_be_bytes());
    p.extend(ts.to_be_bytes());
    p.extend(SSRC.to_be_bytes());
    p.extend_from_slice(payload);
    p
}

fn send_stream(w: &mut TcpStream, plan: &StreamPlan, sps: &[u8], pps: &[u8]) -> Result<(), String> {
    let tick = 90_000 / plan.fps;
    let start = Instant::now();
    let mut seq = SEQ_BASE;
    for i in 0..plan.frames {
        let due = start + Duration::from_secs_f64(f64::from(i) / f64::from(plan.fps));
        if let Some(wait) = due.checked_duration_since(Instant::now()) {
            std::thread::sleep(wait);
        }
        if plan.drop.contains(&i) {
            continue;
        }
        let ts = TS_BASE.wrapping_add(i * tick);
        let key = i % plan.gop == 0;
        let mut packets: Vec<Vec<u8>> = Vec::new();
        if key {
            if !plan.sprop_in_sdp {
                packets.push(rtp(0, ts, false, sps));
                packets.push(rtp(0, ts, false, pps));
            }
            // A 3000-byte IDR slice sent as three FU-A fragments.
            let body: Vec<u8> = (0..3000u32).map(|k| (k % 251) as u8 | 1).collect();
            let chunks: Vec<&[u8]> = body.chunks(1000).collect();
            for (k, c) in chunks.iter().enumerate() {
                let mut fu = vec![0x7C, 0x05];
                if k == 0 {
                    fu[1] |= 0x80;
                }
                if k == chunks.len() - 1 {
                    fu[1] |= 0x40;
                }
                fu.extend_from_slice(c);
                packets.push(rtp(0, ts, k == chunks.len() - 1, &fu));
            }
        } else {
            let mut nal = vec![0x41, 0x9A];
            nal.extend((0..400u32).map(|k| (k % 13) as u8 + 1));
            packets.push(rtp(0, ts, true, &nal));
        }
        let lost = plan.lose_packet.contains(&i);
        for mut p in packets {
            p[6..8].copy_from_slice(&seq.to_be_bytes());
            seq = seq.wrapping_add(1);
            if lost {
                // Use up the sequence number but never send this frame's packets.
                continue;
            }
            if w.write_all(&p).is_err() {
                return Ok(()); // client went away: normal end of a test
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_known() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
    }
}
