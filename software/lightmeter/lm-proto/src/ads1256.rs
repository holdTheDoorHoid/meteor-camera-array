//! Texas Instruments ADS1255/ADS1256 command bytes, register values and
//! timing, kept here so they can be checked by tests on an ordinary computer.
//!
//! Source: ADS1255/ADS1256 datasheet SBAS288K (June 2003, revised September
//! 2013). Page numbers are the numbers printed on the pages.

/// Converter master clock the Pico supplies on CLKIN (p. 3: external clock
/// 0.1–10 MHz; the data-rate table on p. 32 assumes 7.68 MHz).
pub const CLKIN_HZ: u32 = 7_680_000;

// ---- Commands (Table 24, p. 34) --------------------------------------------
pub const CMD_WAKEUP: u8 = 0x00;
pub const CMD_RDATA: u8 = 0x01;
pub const CMD_RDATAC: u8 = 0x03;
pub const CMD_SDATAC: u8 = 0x0F;
pub const CMD_RREG: u8 = 0x10;
pub const CMD_WREG: u8 = 0x50;
pub const CMD_SELFCAL: u8 = 0xF0;
pub const CMD_SYNC: u8 = 0xFC;
pub const CMD_STANDBY: u8 = 0xFD;
pub const CMD_RESET: u8 = 0xFE;

// ---- Registers (Table 23, p. 30) -------------------------------------------
pub const REG_STATUS: u8 = 0x00;
pub const REG_MUX: u8 = 0x01;
pub const REG_ADCON: u8 = 0x02;
pub const REG_DRATE: u8 = 0x03;

/// STATUS (p. 30): ORDER = 0 (most significant bit first), ACAL = 0 (we
/// calibrate explicitly with SELFCAL), BUFEN = 1 (input buffer on, input
/// range AGND to AVDD − 2 V, p. 3). Bits 7–4 are the read-only chip ID and
/// bit 0 mirrors DRDY.
pub const STATUS_VALUE: u8 = 0b0000_0010;
/// Bits of STATUS we set and can compare on read-back.
pub const STATUS_MASK: u8 = 0b0000_1110;
/// MUX (p. 31): positive input AIN0 (log amp output), negative input AINCOM
/// (log amp analogue ground). PSEL = 0000, NSEL = 1xxx.
pub const MUX_VALUE: u8 = 0b0000_1000;
/// ADCON (p. 31): CLKOUT off (00), sensor-detect current off (00), PGA = 1
/// (000).
pub const ADCON_VALUE: u8 = 0b0000_0000;
/// DRATE (p. 32): 1011 0000 = 2,000 samples per second at 7.68 MHz. Rates
/// scale with the master clock.
pub const DRATE_2000: u8 = 0b1011_0000;

// ---- Timing (Timing Characteristics, p. 6 and p. 7) ------------------------
/// t1: SCLK period at least 4 master-clock periods: 1.92 MHz at 7.68 MHz.
/// The firmware asks for 1.5 MHz to leave margin.
pub const SCLK_MAX_HZ: u32 = CLKIN_HZ / 4;
/// t6: 50 master-clock periods from the last command bit to the first data
/// bit for RDATA / RREG (6.51 µs at 7.68 MHz).
pub const T6_CLKIN: u32 = 50;
/// t11 after RREG / WREG / RDATA: 4 master-clock periods.
pub const T11_SHORT_CLKIN: u32 = 4;
/// t11 after SYNC: 24 master-clock periods.
pub const T11_SYNC_CLKIN: u32 = 24;
/// t16: RESET / SYNC pulse width at least 4 master-clock periods.
pub const T16_CLKIN: u32 = 4;
/// Self-calibration at 2,000 samples/s takes 2.0 ms (Table 21, p. 25).
pub const SELFCAL_US_AT_2000: u32 = 2_000;
/// Settling time at 2,000 samples/s: 0.68 ms (Table 13, p. 20).
pub const SETTLING_US_AT_2000: u32 = 680;
/// Output code full scale (p. 23): +FS = 0x7FFFFF, −FS = 0x800000, LSB =
/// 2·VREF / (PGA · (2²³ − 1)).
pub const FULL_SCALE_CODE: i32 = 0x7F_FFFF;

/// Microseconds for `n` master-clock periods, rounded up.
pub const fn clkin_periods_us(n: u32) -> u32 {
    ((n as u64 * 1_000_000 + CLKIN_HZ as u64 - 1) / CLKIN_HZ as u64) as u32
}

/// The bytes to send to write STATUS, MUX, ADCON and DRATE in one WREG
/// command (p. 34: first byte 0101 rrrr, second byte 0000 nnnn with n =
/// registers − 1).
pub const fn config_write_sequence() -> [u8; 6] {
    [CMD_WREG | REG_STATUS, 3, STATUS_VALUE, MUX_VALUE, ADCON_VALUE, DRATE_2000]
}

/// The command to read back the same four registers (followed by t6, then
/// four bytes are clocked out).
pub const fn config_read_command() -> [u8; 2] {
    [CMD_RREG | REG_STATUS, 3]
}

/// Did the four registers read back as written?
pub fn config_matches(readback: [u8; 4]) -> bool {
    (readback[0] & STATUS_MASK) == STATUS_VALUE
        && readback[1] == MUX_VALUE
        && readback[2] == ADCON_VALUE
        && readback[3] == DRATE_2000
}

/// Convert the three data bytes (most significant byte first, as the
/// converter sends them with ORDER = 0) to a signed count.
pub fn sample_from_be(b: [u8; 3]) -> i32 {
    let u = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
    ((u << 8) as i32) >> 8
}

/// Volts at the converter input for a count, with gain 1 and the given
/// reference (p. 23).
pub fn count_to_volts(count: i32, vref: f64) -> f64 {
    count as f64 * 2.0 * vref / FULL_SCALE_CODE as f64
}

/// Nominal sample rate for a master clock frequency at DRATE = 2,000 (data
/// rates scale with the clock, p. 32).
pub fn rate_for_clock(clkin_hz: f64) -> f64 {
    2000.0 * clkin_hz / CLKIN_HZ as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_bytes() {
        assert_eq!(config_write_sequence(), [0x50, 0x03, 0x02, 0x08, 0x00, 0xB0]);
        assert_eq!(config_read_command(), [0x10, 0x03]);
    }

    #[test]
    fn readback_ignores_id_and_drdy_bits() {
        assert!(config_matches([0x32, 0x08, 0x00, 0xB0])); // ID=3, DRDY=0
        assert!(config_matches([0x33, 0x08, 0x00, 0xB0])); // DRDY=1
        assert!(!config_matches([0x30, 0x08, 0x00, 0xB0])); // buffer off
        assert!(!config_matches([0x32, 0x01, 0x00, 0xB0])); // reset MUX
        assert!(!config_matches([0x32, 0x08, 0x20, 0xB0])); // CLKOUT still on
        assert!(!config_matches([0x32, 0x08, 0x00, 0xF0])); // 30 kSPS default
        assert!(!config_matches([0xFF, 0xFF, 0xFF, 0xFF])); // bus floating high
        assert!(!config_matches([0, 0, 0, 0])); // bus stuck low
    }

    #[test]
    fn data_format() {
        assert_eq!(sample_from_be([0x7F, 0xFF, 0xFF]), 0x7F_FFFF);
        assert_eq!(sample_from_be([0x80, 0x00, 0x00]), -0x80_0000);
        assert_eq!(sample_from_be([0xFF, 0xFF, 0xFF]), -1);
        assert_eq!(sample_from_be([0x00, 0x00, 0x01]), 1);
        assert!((count_to_volts(0x7F_FFFF, 2.5) - 5.0).abs() < 1e-12);
    }

    #[test]
    fn timing() {
        assert_eq!(SCLK_MAX_HZ, 1_920_000);
        assert_eq!(clkin_periods_us(T6_CLKIN), 7); // 6.51 µs rounded up
        assert_eq!(clkin_periods_us(T16_CLKIN), 1);
        // The Pico's 76.8 MHz system clock (12 MHz x 128 / 20) divided by
        // 10 gives exactly the 7.68 MHz master clock; one sample is 38,400
        // system cycles and 19,200 pulse-counter ticks.
        assert_eq!(12_000_000u64 * 128 / 20, crate::SYS_CLOCK_HZ as u64);
        assert_eq!(crate::SYS_CLOCK_HZ / 10, CLKIN_HZ);
        assert_eq!(crate::SYS_CLOCK_HZ / 2000, 38_400);
        assert_eq!(crate::NOMINAL_TICK_HZ / 2000, 19_200);
        assert!((rate_for_clock(7_680_000.0) - 2000.0).abs() < 1e-9);
    }
}
