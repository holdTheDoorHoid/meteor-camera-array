//! GPIO through the Linux kernel's character-device interface (version 2 of
//! the "uAPI": /dev/gpiochipN and ioctl calls), with no extra library.
//!
//! Structures and request numbers follow the kernel header
//! include/uapi/linux/gpio.h (struct gpio_v2_line_request,
//! gpio_v2_line_config, gpio_v2_line_values; GPIO_V2_GET_LINE_IOCTL = 0x07,
//! GPIO_V2_LINE_SET_CONFIG_IOCTL = 0x0D, GPIO_V2_LINE_GET_VALUES_IOCTL = 0x0E,
//! all with magic 0xB4). Sizes are checked at compile time below.
//!
//! Each line is requested on its own, so each can be switched between
//! "driven" (output) and "released" (input with no pull of our own, so the
//! I/O board's resistor decides) without touching the others.
//!
//! COMPILED ONLY. Never run on real hardware yet.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::os::unix::io::{AsRawFd, FromRawFd, RawFd};

use crate::hw::{InLine, Inputs, OutLine, Outputs};

const FLAG_INPUT: u64 = 1 << 2;
const FLAG_OUTPUT: u64 = 1 << 3;
const FLAG_BIAS_DISABLED: u64 = 1 << 10;
const ATTR_ID_OUTPUT_VALUES: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
struct LineAttribute {
    id: u32,
    padding: u32,
    /// union { flags; values; debounce_period_us }
    value: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct LineConfigAttribute {
    attr: LineAttribute,
    mask: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct LineConfig {
    flags: u64,
    num_attrs: u32,
    padding: [u32; 5],
    attrs: [LineConfigAttribute; 10],
}

#[repr(C)]
struct LineRequest {
    offsets: [u32; 64],
    consumer: [u8; 32],
    config: LineConfig,
    num_lines: u32,
    event_buffer_size: u32,
    padding: [u32; 5],
    fd: i32,
}

#[repr(C)]
struct LineValues {
    bits: u64,
    mask: u64,
}

// The kernel's own sizes (gpio.h): any mismatch here is a compile error.
const _: () = assert!(std::mem::size_of::<LineConfigAttribute>() == 24);
const _: () = assert!(std::mem::size_of::<LineConfig>() == 272);
const _: () = assert!(std::mem::size_of::<LineRequest>() == 592);
const _: () = assert!(std::mem::size_of::<LineValues>() == 16);

const fn iowr(nr: u64, size: usize) -> u64 {
    (3 << 30) | ((size as u64) << 16) | (0xB4 << 8) | nr
}
const GET_LINE: u64 = iowr(0x07, std::mem::size_of::<LineRequest>());
const SET_CONFIG: u64 = iowr(0x0D, std::mem::size_of::<LineConfig>());
const GET_VALUES: u64 = iowr(0x0E, std::mem::size_of::<LineValues>());

fn empty_config(flags: u64) -> LineConfig {
    LineConfig {
        flags,
        num_attrs: 0,
        padding: [0; 5],
        attrs: [LineConfigAttribute { attr: LineAttribute { id: 0, padding: 0, value: 0 }, mask: 0 }; 10],
    }
}

fn released_config() -> LineConfig {
    empty_config(FLAG_INPUT | FLAG_BIAS_DISABLED)
}

fn output_config(high: bool) -> LineConfig {
    let mut c = empty_config(FLAG_OUTPUT);
    c.num_attrs = 1;
    c.attrs[0] = LineConfigAttribute {
        attr: LineAttribute { id: ATTR_ID_OUTPUT_VALUES, padding: 0, value: high as u64 },
        mask: 1,
    };
    c
}

fn os_err(what: &str) -> String {
    format!("{what}: {}", std::io::Error::last_os_error())
}

/// One requested line.
struct Line {
    file: File,
}

impl Line {
    fn request(chip: &File, offset: u32, config: LineConfig) -> Result<Line, String> {
        let mut consumer = [0u8; 32];
        consumer[..7].copy_from_slice(b"headctl");
        let mut offsets = [0u32; 64];
        offsets[0] = offset;
        let mut req = LineRequest { offsets, consumer, config, num_lines: 1, event_buffer_size: 0, padding: [0; 5], fd: -1 };
        // SAFETY: GET_LINE takes a pointer to a gpio_v2_line_request of exactly this layout.
        let r = unsafe { libc::ioctl(chip.as_raw_fd(), GET_LINE as _, &mut req as *mut LineRequest) };
        if r < 0 || req.fd < 0 {
            return Err(os_err(&format!("cannot claim GPIO line {offset} (is another program using it?)")));
        }
        // SAFETY: the kernel handed us a new file descriptor that we now own.
        Ok(Line { file: unsafe { File::from_raw_fd(req.fd as RawFd) } })
    }

    fn configure(&self, mut config: LineConfig) -> Result<(), String> {
        // SAFETY: SET_CONFIG takes a pointer to a gpio_v2_line_config.
        let r = unsafe { libc::ioctl(self.file.as_raw_fd(), SET_CONFIG as _, &mut config as *mut LineConfig) };
        if r < 0 {
            return Err(os_err("cannot change the GPIO line"));
        }
        Ok(())
    }

    fn get(&self) -> Result<bool, String> {
        let mut v = LineValues { bits: 0, mask: 1 };
        // SAFETY: GET_VALUES takes a pointer to a gpio_v2_line_values.
        let r = unsafe { libc::ioctl(self.file.as_raw_fd(), GET_VALUES as _, &mut v as *mut LineValues) };
        if r < 0 {
            return Err(os_err("cannot read the GPIO line"));
        }
        Ok(v.bits & 1 != 0)
    }
}

fn open_chip(path: &str) -> Result<File, String> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| format!("cannot open the GPIO chip {path} ({e}); check the path in [gpio] chip and that this user may use GPIO (group gpio)"))
}

pub struct LinuxOutputs {
    lines: BTreeMap<OutLine, Line>,
}

impl LinuxOutputs {
    /// Claim every output line, each as an input (released), which is what
    /// the board's resting states assume.
    pub fn open(chip: &str, map: &[(OutLine, u32)]) -> Result<LinuxOutputs, String> {
        let chip_file = open_chip(chip)?;
        let mut lines = BTreeMap::new();
        for &(name, offset) in map {
            let l = Line::request(&chip_file, offset, released_config()).map_err(|e| format!("{name}: {e}"))?;
            lines.insert(name, l);
        }
        Ok(LinuxOutputs { lines })
    }
}

impl Outputs for LinuxOutputs {
    fn drive(&mut self, line: OutLine, high: bool) -> Result<(), String> {
        let l = self.lines.get(&line).ok_or_else(|| format!("{line} has no GPIO line in the settings"))?;
        l.configure(output_config(high))
    }
    fn release(&mut self, line: OutLine) -> Result<(), String> {
        let l = self.lines.get(&line).ok_or_else(|| format!("{line} has no GPIO line in the settings"))?;
        l.configure(released_config())
    }
}

pub struct LinuxInputs {
    lines: BTreeMap<InLine, Line>,
}

impl LinuxInputs {
    pub fn open(chip: &str, map: &[(InLine, u32)]) -> Result<LinuxInputs, String> {
        let chip_file = open_chip(chip)?;
        let mut lines = BTreeMap::new();
        for &(name, offset) in map {
            let l = Line::request(&chip_file, offset, released_config()).map_err(|e| format!("{name}: {e}"))?;
            lines.insert(name, l);
        }
        Ok(LinuxInputs { lines })
    }
}

impl Inputs for LinuxInputs {
    fn read(&mut self, line: InLine) -> Result<bool, String> {
        let l = self.lines.get(&line).ok_or_else(|| format!("{line} has no GPIO line in the settings"))?;
        l.get()
    }
}
