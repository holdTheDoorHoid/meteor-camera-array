//! headctl: the control program for HUB, the helper computer in the outdoor
//! head of the meteor camera unit. Specification: docs/interfaces.md
//! section 9.

pub mod control;
pub mod crc;
pub mod dew;
pub mod example;
pub mod hw;
pub mod linux;
pub mod lock;
pub mod records;
pub mod requests;
pub mod selftest;
pub mod sensors;
pub mod settings;
pub mod sim;
pub mod sun;
pub mod timefmt;
