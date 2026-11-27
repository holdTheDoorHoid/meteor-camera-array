//! The two 8-bit checksums the sensors use. Both are plain CRC-8, most
//! significant bit first, no reflection, no final XOR; they differ only in
//! polynomial and starting value.

/// CRC-8, MSB first, no reflection, no final XOR.
pub fn crc8(poly: u8, init: u8, data: &[u8]) -> u8 {
    let mut crc = init;
    for &b in data {
        crc ^= b;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 { (crc << 1) ^ poly } else { crc << 1 };
        }
    }
    crc
}

/// Melexis MLX90614 "PEC" (SMBus packet error code): polynomial
/// X8+X2+X1+1 = 0x07, starting value 0. Datasheet MLX90614 rev 021,
/// section 4.1.4.3.1.
pub fn smbus_pec(data: &[u8]) -> u8 {
    crc8(0x07, 0x00, data)
}

/// Sensirion SHT4x checksum: polynomial 0x31 (x8+x5+x4+1), starting value
/// 0xFF, no reflection, final XOR 0x00. Datasheet SHT4x v7.3, section 4.4,
/// Table 7.
pub fn sensirion_crc(data: &[u8]) -> u8 {
    crc8(0x31, 0xFF, data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensirion_example_from_datasheet() {
        // SHT4x datasheet section 4.4: CRC(0xBEEF) = 0x92
        assert_eq!(sensirion_crc(&[0xBE, 0xEF]), 0x92);
    }

    #[test]
    fn melexis_example_from_datasheet() {
        // MLX90614 datasheet Figure 6: SA=0x5A, read RAM 0x07, data 0x3AD2, PEC 0x30.
        // PEC covers address+W, command, address+R, LSByte, MSByte.
        assert_eq!(smbus_pec(&[0xB4, 0x07, 0xB5, 0xD2, 0x3A]), 0x30);
        // Figure 7: write word EEPROM 0x02 (command 0x22), data 0xC807 → PEC 0x48
        assert_eq!(smbus_pec(&[0xB4, 0x22, 0x07, 0xC8]), 0x48);
        // Figure 8: sleep command 0xFF → PEC 0xE8
        assert_eq!(smbus_pec(&[0xB4, 0xFF]), 0xE8);
    }
}
