//! The rain sensor's serial port: a tty set to raw 8N1 at the chosen speed,
//! never blocking. Uses the C library's termios calls directly.
//!
//! COMPILED ONLY. Never run on real hardware yet.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::io::AsRawFd;

use crate::hw::SerialPort;

pub struct LinuxSerial {
    file: File,
}

fn speed(baud: u32) -> Option<libc::speed_t> {
    Some(match baud {
        1200 => libc::B1200,
        2400 => libc::B2400,
        4800 => libc::B4800,
        9600 => libc::B9600,
        19200 => libc::B19200,
        38400 => libc::B38400,
        57600 => libc::B57600,
        _ => return None,
    })
}

impl LinuxSerial {
    pub fn open(path: &str, baud: u32) -> Result<LinuxSerial, String> {
        let sp = speed(baud).ok_or_else(|| format!("{baud} baud is not a speed the rain sensor offers"))?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK)
            .open(path)
            .map_err(|e| format!("cannot open the rain sensor's serial port {path} ({e}); is the port switched on in the boot settings, and may this user use it (group dialout)?"))?;
        let fd = file.as_raw_fd();
        // SAFETY: termios is plain data; fd is a valid open terminal.
        unsafe {
            let mut t: libc::termios = std::mem::zeroed();
            if libc::tcgetattr(fd, &mut t) != 0 {
                return Err(format!("{path} is not a serial port: {}", std::io::Error::last_os_error()));
            }
            libc::cfmakeraw(&mut t);
            t.c_cflag |= libc::CLOCAL | libc::CREAD;
            t.c_cflag &= !(libc::CSTOPB | libc::PARENB | libc::CRTSCTS);
            t.c_cc[libc::VMIN] = 0;
            t.c_cc[libc::VTIME] = 0;
            libc::cfsetispeed(&mut t, sp);
            libc::cfsetospeed(&mut t, sp);
            if libc::tcsetattr(fd, libc::TCSANOW, &t) != 0 {
                return Err(format!("cannot set up {path}: {}", std::io::Error::last_os_error()));
            }
            libc::tcflush(fd, libc::TCIOFLUSH);
        }
        Ok(LinuxSerial { file })
    }
}

impl SerialPort for LinuxSerial {
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.file.write_all(bytes).map_err(|e| format!("serial write failed: {e}"))
    }
    fn read_available(&mut self) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        let mut buf = [0u8; 256];
        loop {
            match self.file.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => out.extend_from_slice(&buf[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(format!("serial read failed: {e}")),
            }
        }
        Ok(out)
    }
}
