//! Sensirion SHT45 air temperature and humidity sensor.
//!
//! Source: Sensirion, Datasheet SHT4x, version 7.3, June 2026:
//! - section 4.5, Table 8: command 0xFD = "measure T & RH with high
//!   precision (high repeatability)", answer 6 bytes:
//!   [T msb, T lsb, CRC, RH msb, RH lsb, CRC].
//! - section 3.1 (timings): high-repeatability measurement takes 6.9 ms
//!   typical, 8.3 ms maximum. We wait 10 ms before reading.
//! - section 4.4, Table 7: CRC-8, polynomial 0x31, start 0xFF, no
//!   reflection, final XOR 0; CRC(0xBEEF) = 0x92.
//! - section 4.6: T = −45 + 175·S_T/(2^16−1) °C; RH = −6 + 125·S_RH/(2^16−1) %;
//!   the datasheet advises cropping RH to 0–100 %, which we do.
//! - Address 0x44 for the SHT45-AD1B (ordering table).

use crate::crc::sensirion_crc;
use crate::hw::{Clock, I2cBus};

pub const DEFAULT_ADDR: u8 = 0x44;
pub const CMD_MEASURE_HIGH: u8 = 0xFD;
/// Wait after the command before reading (maximum 8.3 ms plus margin).
pub const WAIT_S: f64 = 0.010;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub t_c: f64,
    pub rh_pct: f64,
}

pub fn decode(buf: &[u8; 6]) -> Result<Reading, String> {
    for (i, name) in [(0usize, "temperature"), (3, "humidity")] {
        let crc = sensirion_crc(&buf[i..i + 2]);
        if crc != buf[i + 2] {
            return Err(format!(
                "{name} checksum wrong (sent 0x{:02X}, should be 0x{crc:02X}); the disturbed reading was thrown away",
                buf[i + 2]
            ));
        }
    }
    let st = u16::from_be_bytes([buf[0], buf[1]]) as f64;
    let srh = u16::from_be_bytes([buf[3], buf[4]]) as f64;
    Ok(Reading { t_c: -45.0 + 175.0 * st / 65535.0, rh_pct: (-6.0 + 125.0 * srh / 65535.0).clamp(0.0, 100.0) })
}

/// One high-precision measurement.
pub fn measure(bus: &mut dyn I2cBus, clock: &mut dyn Clock, addr: u8) -> Result<Reading, String> {
    bus.write(addr, &[CMD_MEASURE_HIGH]).map_err(|e| format!("no answer at address 0x{addr:02X} ({e})"))?;
    clock.sleep(WAIT_S);
    let mut buf = [0u8; 6];
    bus.read(addr, &mut buf).map_err(|e| format!("did not hand over its measurement ({e})"))?;
    decode(&buf)
}

/// The 6 bytes the chip sends for a given temperature and humidity (for the
/// simulator and tests).
pub fn reply_bytes(t_c: f64, rh_pct: f64) -> [u8; 6] {
    let st = (((t_c + 45.0) / 175.0) * 65535.0).round().clamp(0.0, 65535.0) as u16;
    let srh = (((rh_pct + 6.0) / 125.0) * 65535.0).round().clamp(0.0, 65535.0) as u16;
    let [a, b] = st.to_be_bytes();
    let [c, d] = srh.to_be_bytes();
    [a, b, sensirion_crc(&[a, b]), c, d, sensirion_crc(&[c, d])]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensors::testbus::{Scripted, TestClock};

    #[test]
    fn exact_bytes() {
        // S_T = 0x6666 = 26214 → −45 + 175·26214/65535 = 25.000 °C
        // S_RH = 0x8000 = 32768 → −6 + 125·32768/65535 = 56.501 %
        let t = [0x66, 0x66, sensirion_crc(&[0x66, 0x66])];
        let h = [0x80, 0x00, sensirion_crc(&[0x80, 0x00])];
        let reply = vec![t[0], t[1], t[2], h[0], h[1], h[2]];
        let mut bus = Scripted::new(vec![(0x44, vec![0xFD], vec![]), (0x44, vec![], reply)]);
        let mut clock = TestClock(0.0);
        let r = measure(&mut bus, &mut clock, 0x44).unwrap();
        assert!((r.t_c - 25.0).abs() < 0.001, "{r:?}");
        assert!((r.rh_pct - 56.501).abs() < 0.001, "{r:?}");
        assert!(clock.0 >= 0.0083, "waited the datasheet's maximum time");
        bus.assert_done();
    }

    #[test]
    fn checksum_failure_in_either_word() {
        let mut b = reply_bytes(10.0, 80.0);
        b[2] ^= 1;
        assert!(decode(&b).unwrap_err().contains("temperature checksum wrong"));
        let mut b = reply_bytes(10.0, 80.0);
        b[5] ^= 0x80;
        assert!(decode(&b).unwrap_err().contains("humidity checksum wrong"));
    }

    #[test]
    fn humidity_is_cropped() {
        // S_RH = 0xFFFF → 119 % before cropping
        let b = [0x66, 0x66, sensirion_crc(&[0x66, 0x66]), 0xFF, 0xFF, sensirion_crc(&[0xFF, 0xFF])];
        assert_eq!(decode(&b).unwrap().rh_pct, 100.0);
        let b = [0x66, 0x66, sensirion_crc(&[0x66, 0x66]), 0x00, 0x00, sensirion_crc(&[0x00, 0x00])];
        assert_eq!(decode(&b).unwrap().rh_pct, 0.0);
    }

    #[test]
    fn round_trip() {
        let r = decode(&reply_bytes(-12.34, 91.2)).unwrap();
        assert!((r.t_c + 12.34).abs() < 0.003 && (r.rh_pct - 91.2).abs() < 0.002, "{r:?}");
    }

    #[test]
    fn missing_sensor() {
        let mut bus = Scripted::new(vec![]);
        let mut clock = TestClock(0.0);
        assert!(measure(&mut bus, &mut clock, 0x44).unwrap_err().contains("no answer at address 0x44"));
    }
}
