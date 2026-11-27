//! I2C through /dev/i2c-N and the kernel's I2C_RDWR ioctl, which sends
//! several messages as one transfer with repeated starts in between (the
//! MLX90614 needs that for reads). Structures from the kernel headers
//! include/uapi/linux/i2c.h (struct i2c_msg, I2C_M_RD = 0x0001) and
//! include/uapi/linux/i2c-dev.h (I2C_RDWR = 0x0707, struct
//! i2c_rdwr_ioctl_data).
//!
//! COMPILED ONLY. Never run on real hardware yet.

use std::fs::{File, OpenOptions};
use std::os::unix::io::AsRawFd;

use crate::hw::I2cBus;

const I2C_RDWR: u64 = 0x0707;
const I2C_M_RD: u16 = 0x0001;

#[repr(C)]
struct I2cMsg {
    addr: u16,
    flags: u16,
    len: u16,
    buf: *mut u8,
}

#[repr(C)]
struct RdwrData {
    msgs: *mut I2cMsg,
    nmsgs: u32,
}

pub struct LinuxI2c {
    file: File,
    path: String,
}

impl LinuxI2c {
    pub fn open(path: &str) -> Result<LinuxI2c, String> {
        let file = OpenOptions::new().read(true).write(true).open(path).map_err(|e| {
            format!("cannot open the sensor bus {path} ({e}); is the bus switched on in the boot settings, and may this user use it (group i2c)?")
        })?;
        Ok(LinuxI2c { file, path: path.to_string() })
    }

    fn transfer(&mut self, msgs: &mut [I2cMsg]) -> Result<(), String> {
        let mut data = RdwrData { msgs: msgs.as_mut_ptr(), nmsgs: msgs.len() as u32 };
        // SAFETY: every message points at a live buffer of the stated length
        // for the duration of this call.
        let r = unsafe { libc::ioctl(self.file.as_raw_fd(), I2C_RDWR as _, &mut data as *mut RdwrData) };
        if r < 0 {
            return Err(format!("{} transfer failed: {}", self.path, std::io::Error::last_os_error()));
        }
        Ok(())
    }
}

impl I2cBus for LinuxI2c {
    fn write(&mut self, addr: u8, bytes: &[u8]) -> Result<(), String> {
        let mut b = bytes.to_vec();
        let mut m = [I2cMsg { addr: addr as u16, flags: 0, len: b.len() as u16, buf: b.as_mut_ptr() }];
        self.transfer(&mut m)
    }
    fn read(&mut self, addr: u8, buf: &mut [u8]) -> Result<(), String> {
        let mut m = [I2cMsg { addr: addr as u16, flags: I2C_M_RD, len: buf.len() as u16, buf: buf.as_mut_ptr() }];
        self.transfer(&mut m)
    }
    fn write_read(&mut self, addr: u8, bytes: &[u8], buf: &mut [u8]) -> Result<(), String> {
        let mut w = bytes.to_vec();
        let mut m = [
            I2cMsg { addr: addr as u16, flags: 0, len: w.len() as u16, buf: w.as_mut_ptr() },
            I2cMsg { addr: addr as u16, flags: I2C_M_RD, len: buf.len() as u16, buf: buf.as_mut_ptr() },
        ];
        self.transfer(&mut m)
    }
}
