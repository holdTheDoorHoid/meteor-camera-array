//! Texas Instruments INA226 power monitor on the I/O board.
//!
//! Source: TI, INA226 datasheet, SBOS547C (June 2011, revised August 2026):
//! - section 7.1 register map (Table 7-1): 00h configuration (reset 4127h),
//!   01h shunt voltage, 02h bus voltage, FEh manufacturer ID = 5449h
//!   ("TI"), FFh die ID (2260h or 2261h).
//! - section 7.1.1 (Tables 7-2 to 7-6): configuration bits. We write 4527h:
//!   bits 14-12 = 100 (as at reset), AVG = 010 (16 averages),
//!   VBUSCT = 100 (1.1 ms), VSHCT = 100 (1.1 ms), MODE = 111 (shunt and bus,
//!   continuous). One full reading then takes 16 × 2.2 ms ≈ 35 ms, so a new
//!   averaged value is always ready at our 10 s interval.
//! - section 7.1.2: shunt voltage, two's complement, 2.5 µV per count.
//! - section 7.1.3: bus voltage, 1.25 mV per count (full scale 40.96 V; the
//!   pin is rated to 36 V).
//! - Registers are 16 bits, most significant byte first: write the register
//!   pointer, then read two bytes (the serial-interface figures, "Frame 3
//!   Data MSByte, Frame 4 Data LSByte").
//!
//! The INA226 has no checksum. Current is worked out here from the shunt
//! voltage and the shunt resistance in the settings file, so the chip's
//! calibration register is not used.

use crate::hw::I2cBus;

pub const DEFAULT_ADDR: u8 = 0x40;
pub const REG_CONFIG: u8 = 0x00;
pub const REG_SHUNT: u8 = 0x01;
pub const REG_BUS: u8 = 0x02;
pub const REG_MFR_ID: u8 = 0xFE;
pub const MFR_ID_TI: u16 = 0x5449;
pub const CONFIG: u16 = 0x4527;
pub const CONFIG_AT_RESET: u16 = 0x4127;
pub const SHUNT_V_PER_COUNT: f64 = 2.5e-6;
pub const BUS_V_PER_COUNT: f64 = 1.25e-3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub v12_v: f64,
    pub i_a: f64,
    pub p_w: f64,
}

pub fn read_reg(bus: &mut dyn I2cBus, addr: u8, reg: u8) -> Result<u16, String> {
    let mut b = [0u8; 2];
    bus.write_read(addr, &[reg], &mut b).map_err(|e| format!("no answer at address 0x{addr:02X} ({e})"))?;
    Ok(u16::from_be_bytes(b))
}

pub fn write_reg(bus: &mut dyn I2cBus, addr: u8, reg: u8, v: u16) -> Result<(), String> {
    let [hi, lo] = v.to_be_bytes();
    bus.write(addr, &[reg, hi, lo]).map_err(|e| format!("no answer at address 0x{addr:02X} ({e})"))
}

/// Check the chip is what we expect and set it up. `check_id = false` skips
/// the maker check, for a compatible part from another maker.
pub fn setup(bus: &mut dyn I2cBus, addr: u8, check_id: bool) -> Result<(), String> {
    if check_id {
        let id = read_reg(bus, addr, REG_MFR_ID)?;
        if id != MFR_ID_TI {
            return Err(format!(
                "the chip at 0x{addr:02X} does not identify as an INA226 (maker code 0x{id:04X}, expected 0x{MFR_ID_TI:04X}). \
                 If a compatible part from another maker is fitted, set check_id = false under [power]"
            ));
        }
    }
    write_reg(bus, addr, REG_CONFIG, CONFIG)?;
    let back = read_reg(bus, addr, REG_CONFIG)?;
    if back != CONFIG {
        return Err(format!("set-up did not stick (configuration reads 0x{back:04X}, wrote 0x{CONFIG:04X})"));
    }
    Ok(())
}

/// Turn the two raw registers into volts, amps and watts.
pub fn convert(shunt_raw: u16, bus_raw: u16, shunt_ohm: f64) -> Reading {
    let v_shunt = (shunt_raw as i16) as f64 * SHUNT_V_PER_COUNT;
    let v12 = bus_raw as f64 * BUS_V_PER_COUNT;
    let i = v_shunt / shunt_ohm;
    Reading { v12_v: v12, i_a: i, p_w: v12 * i }
}

/// One reading. Also checks the configuration is still ours: if the chip was
/// reset (for example by a supply dip) this returns an error so the caller
/// sets it up again, rather than trusting readings taken with other settings.
pub fn read(bus: &mut dyn I2cBus, addr: u8, shunt_ohm: f64) -> Result<Reading, String> {
    let cfg = read_reg(bus, addr, REG_CONFIG)?;
    if cfg != CONFIG {
        return Err(format!("its settings were lost (configuration reads 0x{cfg:04X}); it will be set up again"));
    }
    let shunt = read_reg(bus, addr, REG_SHUNT)?;
    let v = read_reg(bus, addr, REG_BUS)?;
    Ok(convert(shunt, v, shunt_ohm))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensors::testbus::Scripted;

    #[test]
    fn datasheet_worked_example() {
        // Datasheet section 7 example table: shunt register 1F40h = 8000 → 20 mV;
        // bus register 2570h = 9584 → 11.98 V. With a 2 mΩ shunt that is 10 A.
        let r = convert(0x1F40, 0x2570, 0.002);
        assert!((r.v12_v - 11.98).abs() < 1e-9);
        assert!((r.i_a - 10.0).abs() < 1e-9);
        assert!((r.p_w - 119.8).abs() < 1e-6);
    }

    #[test]
    fn negative_shunt_voltage() {
        // Section 7.1.2: negative values are two's complement. −80 mV = −32000 = 0x8300
        let r = convert(0x8300, 0x2570, 0.01);
        assert!((r.i_a + 8.0).abs() < 1e-9, "{r:?}");
    }

    #[test]
    fn setup_writes_and_checks() {
        let mut bus = Scripted::new(vec![
            (0x40, vec![0xFE], vec![0x54, 0x49]),
            (0x40, vec![0x00, 0x45, 0x27], vec![]),
            (0x40, vec![0x00], vec![0x45, 0x27]),
        ]);
        setup(&mut bus, 0x40, true).unwrap();
        bus.assert_done();
    }

    #[test]
    fn wrong_chip_is_refused() {
        let mut bus = Scripted::new(vec![(0x40, vec![0xFE], vec![0x12, 0x34])]);
        let e = setup(&mut bus, 0x40, true).unwrap_err();
        assert!(e.contains("does not identify as an INA226"), "{e}");
    }

    #[test]
    fn reset_chip_is_noticed() {
        let mut bus = Scripted::new(vec![(0x40, vec![0x00], vec![0x41, 0x27])]);
        assert!(read(&mut bus, 0x40, 0.01).unwrap_err().contains("settings were lost"));
    }

    #[test]
    fn full_read() {
        // 12.0 V = 9600 counts = 0x2580; 2.5 A through 10 mΩ = 25 mV = 10000 counts = 0x2710
        let mut bus = Scripted::new(vec![
            (0x40, vec![0x00], vec![0x45, 0x27]),
            (0x40, vec![0x01], vec![0x27, 0x10]),
            (0x40, vec![0x02], vec![0x25, 0x80]),
        ]);
        let r = read(&mut bus, 0x40, 0.01).unwrap();
        assert!((r.v12_v - 12.0).abs() < 1e-9 && (r.i_a - 2.5).abs() < 1e-9 && (r.p_w - 30.0).abs() < 1e-9);
    }
}
