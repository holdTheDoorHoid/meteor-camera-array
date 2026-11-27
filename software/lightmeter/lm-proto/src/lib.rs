//! Wire format between the L1 light meter controller (a Raspberry Pi Pico 2)
//! and the HUB, plus the parts of the controller's behaviour that do not need
//! the hardware, so they can be unit tested on an ordinary computer.
//!
//! The crate needs no standard library and no heap, so the same code runs in
//! the firmware, in the simulator and in the HUB logger.
//!
//! # Frame layout (all multi-byte numbers little-endian)
//!
//! | Offset | Size | Field                                         |
//! |--------|------|-----------------------------------------------|
//! | 0      | 2    | Magic `A5 5A`                                 |
//! | 2      | 1    | Protocol version (currently 1)                |
//! | 3      | 1    | Packet kind (see [`Kind`])                    |
//! | 4      | 2    | Sequence number, +1 per packet, wraps         |
//! | 6      | 2    | Payload length N (at most [`MAX_PAYLOAD`])    |
//! | 8      | N    | Payload                                       |
//! | 8+N    | 4    | CRC-32 (IEEE) of bytes 0 .. 8+N               |
//!
//! A receiver that meets corrupted or missing bytes throws away one byte at a
//! time until it finds a magic pattern followed by a frame whose CRC checks
//! (see [`Decoder`]).

#![no_std]
#![forbid(unsafe_code)]

#[cfg(test)]
extern crate std;

pub mod ads1256;
pub mod capture;
pub mod crc;
pub mod frame;
pub mod logic;
pub mod packet;

pub use frame::{encode_frame, Decoder, DecoderStats, Frame};
pub use packet::{
    Fault, FaultCode, Hello, Kind, Packet, ParseError, PpsCapture, ResetCause, SamplesView,
    Status,
};

/// First two bytes of every frame.
pub const MAGIC: [u8; 2] = [0xA5, 0x5A];
/// Protocol version written in every frame header. A receiver must refuse
/// frames whose version it does not know.
pub const PROTOCOL_VERSION: u8 = 1;
/// Bytes before the payload.
pub const HEADER_LEN: usize = 8;
/// Bytes after the payload.
pub const CRC_LEN: usize = 4;
/// Largest payload a frame may carry. Anything longer is treated as damage.
pub const MAX_PAYLOAD: usize = 512;
/// Largest complete frame.
pub const MAX_FRAME: usize = HEADER_LEN + MAX_PAYLOAD + CRC_LEN;
/// Bytes per raw sample on the wire (24-bit two's complement, as the
/// converter produces it).
pub const SAMPLE_BYTES: usize = 3;
/// Samples the controller puts in one packet (50 ms at 2,000 per second).
pub const SAMPLES_PER_PACKET: usize = 100;
/// Most samples that fit in one packet.
pub const MAX_SAMPLES_PER_PACKET: usize = (MAX_PAYLOAD - 10) / SAMPLE_BYTES;

/// Nominal sample rate in millihertz (2,000.000 samples per second).
pub const NOMINAL_RATE_MHZ: u32 = 2_000_000;
/// Controller system clock: 12 MHz crystal x 128 / (5 x 4) = 76.8 MHz,
/// inside the RP2350's 150 MHz rating, and exactly 10 x the converter's
/// 7.68 MHz master clock.
pub const SYS_CLOCK_HZ: u32 = 76_800_000;
/// Rate of the pulse-capture counter: the PIO loop runs at the system clock
/// and takes two cycles per count (26.04 ns per tick).
pub const NOMINAL_TICK_HZ: u32 = SYS_CLOCK_HZ / 2;
