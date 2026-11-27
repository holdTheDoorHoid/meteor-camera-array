//! Melexis MLX90614 infrared thermometer (the cloud sensor).
//!
//! Source: Melexis, MLX90614 datasheet, DOC#3901090614, datasheet rev 021,
//! 02-Jun-2026:
//! - section 4.1.3.4, Table 14 (RAM): TA (sensor's own temperature) at RAM
//!   0x06, TOBJ1 (object, i.e. the sky) at RAM 0x07.
//! - section 4.1.4.3.6, Table 15: RAM is read with command `000x xxxx`, i.e.
//!   the RAM address itself. The most significant bit of a temperature read
//!   from RAM is an error flag (1 = error).
//! - section 4.1.4.3.7, Figure 6 ("read word"): S, address+W, command,
//!   repeated S, address+R, LSByte, MSByte, PEC, P. Low byte first.
//! - section 4.1.4.3.1: PEC is CRC-8 with polynomial X8+X2+X1+1 over every
//!   byte of the message (both address bytes included).
//! - section 4.1.8.1/4.1.8.2: 0.02 K per count; °C = K − 273.15.
//! - section 3.2.2: SMBus clock 10–100 kHz (the bus must not run faster).

use crate::crc::smbus_pec;
use crate::hw::I2cBus;

pub const DEFAULT_ADDR: u8 = 0x5A;
pub const RAM_TA: u8 = 0x06;
pub const RAM_TOBJ1: u8 = 0x07;

/// Read one RAM word with its PEC checked. Returns the 16-bit value.
pub fn read_ram(bus: &mut dyn I2cBus, addr: u8, ram: u8) -> Result<u16, String> {
    let cmd = ram & 0x1F; // opcode 000x xxxx
    let mut buf = [0u8; 3];
    bus.write_read(addr, &[cmd], &mut buf)
        .map_err(|e| format!("no answer at address 0x{addr:02X} ({e})"))?;
    let expect = smbus_pec(&[addr << 1, cmd, (addr << 1) | 1, buf[0], buf[1]]);
    if buf[2] != expect {
        return Err(format!(
            "checksum wrong (sent 0x{:02X}, should be 0x{expect:02X}); the disturbed reading was thrown away",
            buf[2]
        ));
    }
    Ok(u16::from_le_bytes([buf[0], buf[1]]))
}

/// Convert a RAM temperature word to °C. Err if the sensor's error flag is set.
pub fn word_to_c(w: u16) -> Result<f64, String> {
    if w & 0x8000 != 0 {
        return Err(format!("the sensor flagged its own reading as faulty (value 0x{w:04X})"));
    }
    Ok(w as f64 * 0.02 - 273.15)
}

/// What the sensor sees (the sky), °C.
pub fn read_object_c(bus: &mut dyn I2cBus, addr: u8) -> Result<f64, String> {
    word_to_c(read_ram(bus, addr, RAM_TOBJ1)?)
}

/// The sensor's own temperature, °C.
pub fn read_ambient_c(bus: &mut dyn I2cBus, addr: u8) -> Result<f64, String> {
    word_to_c(read_ram(bus, addr, RAM_TA)?)
}

/// Build the 3 bytes the chip sends for a word, PEC included (used by the
/// simulator and by tests).
pub fn reply_bytes(addr: u8, cmd: u8, word: u16) -> [u8; 3] {
    let [lo, hi] = word.to_le_bytes();
    [lo, hi, smbus_pec(&[addr << 1, cmd, (addr << 1) | 1, lo, hi])]
}

/// °C to the word the chip would hold.
pub fn c_to_word(c: f64) -> u16 {
    (((c + 273.15) / 0.02).round().clamp(0.0, 32767.0)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensors::testbus::Scripted;

    #[test]
    fn datasheet_example_reads_correctly() {
        // Figure 6: RAM 0x07 → bytes D2 3A, PEC 30 → 0x3AD2 = 15058 → 301.16 K → 28.01 °C
        let mut bus = Scripted::new(vec![(0x5A, vec![0x07], vec![0xD2, 0x3A, 0x30])]);
        let c = read_object_c(&mut bus, 0x5A).unwrap();
        assert!((c - 28.01).abs() < 1e-9, "{c}");
        bus.assert_done();
    }

    #[test]
    fn bad_checksum_is_refused() {
        let mut bus = Scripted::new(vec![(0x5A, vec![0x07], vec![0xD2, 0x3A, 0x31])]);
        let e = read_object_c(&mut bus, 0x5A).unwrap_err();
        assert!(e.contains("checksum wrong"), "{e}");
        assert!(e.contains("0x30"), "{e}");
    }

    #[test]
    fn error_flag_is_refused() {
        let r = reply_bytes(0x5A, 0x06, 0x8000 | 15000);
        let mut bus = Scripted::new(vec![(0x5A, vec![0x06], r.to_vec())]);
        let e = read_ambient_c(&mut bus, 0x5A).unwrap_err();
        assert!(e.contains("faulty"), "{e}");
    }

    #[test]
    fn cold_sky_round_trip() {
        // A clear sky reads far below zero.
        let w = c_to_word(-25.5);
        let mut bus = Scripted::new(vec![(0x5A, vec![0x07], reply_bytes(0x5A, 0x07, w).to_vec())]);
        let c = read_object_c(&mut bus, 0x5A).unwrap();
        assert!((c + 25.5).abs() < 0.011, "{c}");
    }

    #[test]
    fn no_answer_is_an_error() {
        let mut bus = Scripted::new(vec![]);
        assert!(read_object_c(&mut bus, 0x5A).unwrap_err().contains("no answer"));
    }
}
