//! Capture files: the controller's bytes exactly as received, each chunk
//! stamped with the HUB's clock at arrival, so a recording can be replayed
//! through the logger later with the same timing information it had live.
//!
//! Layout: the 8-byte header [`CAPTURE_MAGIC`], then any number of records:
//! arrival time (i64, nanoseconds since 1970-01-01 UTC by the HUB's clock),
//! length (u32), then that many bytes. Little-endian.

/// First 8 bytes of a capture file.
pub const CAPTURE_MAGIC: [u8; 8] = *b"LMCAP\x00\x01\n";
/// Bytes before each chunk.
pub const RECORD_HEADER_LEN: usize = 12;
/// Chunks longer than this are refused when reading (damage).
pub const MAX_CHUNK: u32 = 1 << 20;

pub fn record_header(arrival_ns: i64, len: u32) -> [u8; RECORD_HEADER_LEN] {
    let mut h = [0u8; RECORD_HEADER_LEN];
    h[..8].copy_from_slice(&arrival_ns.to_le_bytes());
    h[8..].copy_from_slice(&len.to_le_bytes());
    h
}

pub fn parse_record_header(h: [u8; RECORD_HEADER_LEN]) -> (i64, u32) {
    let mut t = [0u8; 8];
    t.copy_from_slice(&h[..8]);
    let mut l = [0u8; 4];
    l.copy_from_slice(&h[8..]);
    (i64::from_le_bytes(t), u32::from_le_bytes(l))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn header_round_trip() {
        let h = record_header(-5, 77);
        assert_eq!(parse_record_header(h), (-5, 77));
        let h = record_header(1_795_700_000_123_456_789, 1);
        assert_eq!(parse_record_header(h), (1_795_700_000_123_456_789, 1));
    }
}
