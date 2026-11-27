//! Framing: wrap a payload in header + CRC, and find frames again in a byte
//! stream that may have lost or damaged bytes.

use crate::crc::Crc32;
use crate::packet::{self, Packet, ParseError};
use crate::{CRC_LEN, HEADER_LEN, MAGIC, MAX_FRAME, MAX_PAYLOAD, PROTOCOL_VERSION};

/// Wrap `payload` in a frame. Returns the frame length, or `None` if the
/// payload is too long or `out` is too small.
pub fn encode_frame(kind: u8, seq: u16, payload: &[u8], out: &mut [u8]) -> Option<usize> {
    if payload.len() > MAX_PAYLOAD {
        return None;
    }
    let total = HEADER_LEN + payload.len() + CRC_LEN;
    let out = out.get_mut(..total)?;
    out[0..2].copy_from_slice(&MAGIC);
    out[2] = PROTOCOL_VERSION;
    out[3] = kind;
    out[4..6].copy_from_slice(&seq.to_le_bytes());
    out[6..8].copy_from_slice(&(payload.len() as u16).to_le_bytes());
    out[HEADER_LEN..HEADER_LEN + payload.len()].copy_from_slice(payload);
    let mut c = Crc32::new();
    c.update(&out[..HEADER_LEN + payload.len()]);
    out[HEADER_LEN + payload.len()..].copy_from_slice(&c.finish().to_le_bytes());
    Some(total)
}

/// A frame whose CRC checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame<'a> {
    pub version: u8,
    pub kind: u8,
    pub seq: u16,
    pub payload: &'a [u8],
}

impl<'a> Frame<'a> {
    /// Interpret the payload. Frames of an unknown protocol version should
    /// not be interpreted; check `version` first.
    pub fn packet(&self) -> Result<Packet<'a>, ParseError> {
        packet::parse(self.kind, self.payload)
    }
}

/// Counters kept by the decoder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DecoderStats {
    /// Good frames delivered.
    pub frames: u64,
    /// Bytes thrown away while looking for the start of a frame.
    pub bytes_skipped: u64,
    /// Candidate frames whose CRC did not match.
    pub crc_errors: u64,
    /// Candidate headers with an impossible length.
    pub bad_headers: u64,
}

const BUF: usize = 2 * MAX_FRAME;

/// Streaming frame finder. Feed it bytes in any chunk sizes; it calls back
/// once per good frame, in order.
///
/// Resynchronisation: whenever a candidate frame fails (bad length or bad
/// CRC) the decoder drops only the first byte of the candidate and searches
/// again, so a good frame that starts inside the damaged region is still
/// found.
pub struct Decoder {
    buf: [u8; BUF],
    len: usize,
    stats: DecoderStats,
}

impl Default for Decoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Decoder {
    pub const fn new() -> Self {
        Decoder { buf: [0; BUF], len: 0, stats: DecoderStats { frames: 0, bytes_skipped: 0, crc_errors: 0, bad_headers: 0 } }
    }

    pub fn stats(&self) -> DecoderStats {
        self.stats
    }

    /// Bytes held waiting for the rest of a frame.
    pub fn pending(&self) -> usize {
        self.len
    }

    pub fn feed<F: FnMut(Frame<'_>)>(&mut self, mut data: &[u8], mut on_frame: F) {
        while !data.is_empty() {
            let room = BUF - self.len;
            let n = room.min(data.len());
            self.buf[self.len..self.len + n].copy_from_slice(&data[..n]);
            self.len += n;
            data = &data[n..];
            self.scan(&mut on_frame);
        }
    }

    fn drop_front(&mut self, n: usize) {
        let n = n.min(self.len);
        self.buf.copy_within(n..self.len, 0);
        self.len -= n;
    }

    fn scan<F: FnMut(Frame<'_>)>(&mut self, on_frame: &mut F) {
        loop {
            if self.len == 0 {
                return;
            }
            // Align on a magic pattern.
            let aligned = self.buf[0] == MAGIC[0] && (self.len < 2 || self.buf[1] == MAGIC[1]);
            if !aligned {
                let mut p = 1;
                while p < self.len {
                    if self.buf[p] == MAGIC[0] && (p + 1 == self.len || self.buf[p + 1] == MAGIC[1]) {
                        break;
                    }
                    p += 1;
                }
                self.stats.bytes_skipped += p as u64;
                self.drop_front(p);
                continue;
            }
            if self.len < HEADER_LEN {
                return;
            }
            let plen = u16::from_le_bytes([self.buf[6], self.buf[7]]) as usize;
            if plen > MAX_PAYLOAD {
                self.stats.bad_headers += 1;
                self.stats.bytes_skipped += 1;
                self.drop_front(1);
                continue;
            }
            let total = HEADER_LEN + plen + CRC_LEN;
            if self.len < total {
                return;
            }
            let mut c = Crc32::new();
            c.update(&self.buf[..HEADER_LEN + plen]);
            let want = u32::from_le_bytes([
                self.buf[HEADER_LEN + plen],
                self.buf[HEADER_LEN + plen + 1],
                self.buf[HEADER_LEN + plen + 2],
                self.buf[HEADER_LEN + plen + 3],
            ]);
            if c.finish() != want {
                self.stats.crc_errors += 1;
                self.stats.bytes_skipped += 1;
                self.drop_front(1);
                continue;
            }
            self.stats.frames += 1;
            on_frame(Frame {
                version: self.buf[2],
                kind: self.buf[3],
                seq: u16::from_le_bytes([self.buf[4], self.buf[5]]),
                payload: &self.buf[HEADER_LEN..HEADER_LEN + plen],
            });
            self.drop_front(total);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::{write_samples, Fault, FaultCode, PpsCapture};
    use std::vec::Vec;

    /// Tiny deterministic generator so the tests need no crates.
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (self.0 >> 33) as u32
        }
    }

    fn make_stream(n: usize) -> (Vec<u8>, Vec<(u16, u64)>) {
        let mut out = Vec::new();
        let mut ids = Vec::new();
        let mut payload = [0u8; MAX_PAYLOAD];
        let mut frame = [0u8; MAX_FRAME];
        let mut samples = [0i32; 100];
        for i in 0..n {
            let seq = i as u16;
            let (kind, plen, id) = match i % 3 {
                0 => {
                    for (k, s) in samples.iter_mut().enumerate() {
                        *s = (i * 1000 + k) as i32 - 500_000;
                    }
                    let first = (i as u64) * 100;
                    (2u8, write_samples(first, &samples, &mut payload).unwrap(), first)
                }
                1 => {
                    let p = PpsCapture { pps_count: i as u32, sample_index: i as u64 * 7, lead_ticks: 999, flags: 0 };
                    (3u8, p.write(&mut payload).unwrap(), i as u64 * 7)
                }
                _ => {
                    let f = Fault { code: FaultCode::Overrun, at_sample: i as u64, detail: 1 };
                    (5u8, f.write(&mut payload).unwrap(), i as u64)
                }
            };
            let len = encode_frame(kind, seq, &payload[..plen], &mut frame).unwrap();
            out.extend_from_slice(&frame[..len]);
            ids.push((seq, id));
        }
        (out, ids)
    }

    fn id_of(f: &Frame<'_>) -> u64 {
        match f.packet().unwrap() {
            Packet::Samples(s) => s.first_index,
            Packet::Pps(p) => p.sample_index,
            Packet::Fault(x) => x.at_sample,
            _ => u64::MAX,
        }
    }

    fn decode_all(bytes: &[u8], chunk: usize) -> (Vec<(u16, u64)>, DecoderStats) {
        let mut d = Decoder::new();
        let mut got = Vec::new();
        for c in bytes.chunks(chunk.max(1)) {
            d.feed(c, |f| {
                assert_eq!(f.version, PROTOCOL_VERSION);
                got.push((f.seq, id_of(&f)));
            });
        }
        (got, d.stats())
    }

    #[test]
    fn clean_stream_any_chunking() {
        let (bytes, ids) = make_stream(60);
        for chunk in [1, 2, 7, 64, 333, 100_000] {
            let (got, st) = decode_all(&bytes, chunk);
            assert_eq!(got, ids, "chunk {chunk}");
            assert_eq!(st.crc_errors, 0);
            assert_eq!(st.bytes_skipped, 0);
        }
    }

    #[test]
    fn leading_garbage_and_false_magic() {
        let (bytes, ids) = make_stream(10);
        let mut s = Vec::from(&[0xA5u8, 0x5A, 1, 2, 0xFF, 0xFF, 0x00, 0x01, 0xA5, 0xA5, 0x13][..]);
        s.extend_from_slice(&bytes);
        let (got, _) = decode_all(&s, 5);
        assert_eq!(got, ids);
    }

    #[test]
    fn single_corrupt_byte_loses_only_that_frame() {
        let (bytes, ids) = make_stream(30);
        // Corrupt one byte in the middle of every frame-sized region in turn.
        let mut rng = Lcg(1);
        for _ in 0..200 {
            let mut s = bytes.clone();
            let pos = rng.next() as usize % s.len();
            s[pos] ^= 1 << (rng.next() % 8);
            let (got, _) = decode_all(&s, 17);
            assert!(got.len() >= ids.len() - 1, "lost more than one frame");
            for g in &got {
                assert!(ids.contains(g), "invented a frame {g:?}");
            }
        }
    }

    #[test]
    fn dropped_bytes_lose_only_frames_they_touch() {
        let (bytes, ids) = make_stream(40);
        // byte range of each frame in the clean stream
        let mut ranges = Vec::new();
        let mut at = 0usize;
        let mut d = Decoder::new();
        d.feed(&bytes, |f| {
            let len = HEADER_LEN + f.payload.len() + CRC_LEN;
            ranges.push((at, at + len));
            at += len;
        });
        let mut rng = Lcg(2);
        for _ in 0..300 {
            let mut s = bytes.clone();
            let start = rng.next() as usize % s.len();
            let n = 1 + rng.next() as usize % 40;
            let end = (start + n).min(s.len());
            s.drain(start..end);
            let (got, _) = decode_all(&s, 64);
            for (k, &(a, b)) in ranges.iter().enumerate() {
                let touched = a < end && start < b;
                if !touched {
                    assert!(got.contains(&ids[k]), "lost untouched frame {k}");
                }
            }
            for g in &got {
                assert!(ids.contains(g));
            }
            // Order is kept.
            let pos: Vec<usize> = got.iter().map(|g| ids.iter().position(|x| x == g).unwrap()).collect();
            assert!(pos.windows(2).all(|w| w[0] < w[1]));
        }
    }

    #[test]
    fn heavy_random_damage_never_invents_frames() {
        let (bytes, ids) = make_stream(200);
        let mut rng = Lcg(3);
        let mut s = Vec::new();
        for &b in &bytes {
            match rng.next() % 1000 {
                0..=4 => {}                                // drop
                5..=9 => s.push(b ^ 0x5A),                 // flip
                10..=12 => { s.push(b); s.push(0xA5); }    // insert a false magic start
                _ => s.push(b),
            }
        }
        let (got, st) = decode_all(&s, 50);
        for g in &got {
            assert!(ids.contains(g));
        }
        assert!(got.len() > ids.len() / 3, "recovered too little: {}", got.len());
        assert!(st.crc_errors + st.bad_headers > 0);
    }

    #[test]
    fn oversized_length_is_skipped() {
        let (bytes, ids) = make_stream(5);
        let mut s = Vec::from(&[0xA5u8, 0x5A, 1, 2, 0, 0, 0xFF, 0xFF][..]);
        s.extend_from_slice(&bytes);
        let (got, st) = decode_all(&s, 3);
        assert_eq!(got, ids);
        assert_eq!(st.bad_headers, 1);
    }

    #[test]
    fn encode_refuses_too_long() {
        let p = [0u8; MAX_PAYLOAD + 1];
        let mut out = [0u8; MAX_FRAME + 8];
        assert_eq!(encode_frame(2, 0, &p, &mut out), None);
        let mut small = [0u8; 4];
        assert_eq!(encode_frame(2, 0, &[1, 2, 3], &mut small), None);
    }
}
