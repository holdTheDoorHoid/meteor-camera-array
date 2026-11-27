//! Reading capture files (bytes plus arrival times) as a stream.

use lm_proto::capture::{parse_record_header, CAPTURE_MAGIC, MAX_CHUNK, RECORD_HEADER_LEN};

/// Splits a capture stream into (arrival ns, bytes) chunks, whatever sizes
/// it is read in.
#[derive(Default)]
pub struct CaptureStream {
    buf: Vec<u8>,
    header_checked: bool,
}

impl CaptureStream {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feed(&mut self, data: &[u8]) -> Result<Vec<(i64, Vec<u8>)>, String> {
        self.buf.extend_from_slice(data);
        let mut out = Vec::new();
        if !self.header_checked {
            if self.buf.len() < CAPTURE_MAGIC.len() {
                return Ok(out);
            }
            if self.buf[..CAPTURE_MAGIC.len()] != CAPTURE_MAGIC {
                return Err("this is not a light meter capture file".into());
            }
            self.buf.drain(..CAPTURE_MAGIC.len());
            self.header_checked = true;
        }
        let mut at = 0;
        while self.buf.len() - at >= RECORD_HEADER_LEN {
            let mut h = [0u8; RECORD_HEADER_LEN];
            h.copy_from_slice(&self.buf[at..at + RECORD_HEADER_LEN]);
            let (ns, len) = parse_record_header(h);
            if len > MAX_CHUNK {
                return Err(format!(
                    "the capture file is damaged (a chunk claims {len} bytes); data after this point cannot be read"
                ));
            }
            let end = at + RECORD_HEADER_LEN + len as usize;
            if self.buf.len() < end {
                break;
            }
            out.push((ns, self.buf[at + RECORD_HEADER_LEN..end].to_vec()));
            at = end;
        }
        self.buf.drain(..at);
        Ok(out)
    }

    /// Bytes left over at the end (a chunk cut short by a power cut).
    pub fn leftover(&self) -> usize {
        self.buf.len()
    }
}

/// Does this look like the start of a capture file?
pub fn is_capture(prefix: &[u8]) -> bool {
    prefix.len() >= CAPTURE_MAGIC.len() && prefix[..CAPTURE_MAGIC.len()] == CAPTURE_MAGIC
}

#[cfg(test)]
mod tests {
    use super::*;
    use lm_proto::capture::record_header;

    #[test]
    fn chunks_in_any_read_size() {
        let mut f = CAPTURE_MAGIC.to_vec();
        for i in 0..10u8 {
            f.extend_from_slice(&record_header(i as i64 * 1000, i as u32));
            f.extend(std::iter::repeat(i).take(i as usize));
        }
        for step in [1, 3, 13, 1000] {
            let mut c = CaptureStream::new();
            let mut got = Vec::new();
            for part in f.chunks(step) {
                got.extend(c.feed(part).unwrap());
            }
            assert_eq!(got.len(), 10);
            assert_eq!(got[7], (7000, vec![7u8; 7]));
            assert_eq!(c.leftover(), 0);
        }
        assert!(CaptureStream::new().feed(b"not a capture file").is_err());
    }
}
