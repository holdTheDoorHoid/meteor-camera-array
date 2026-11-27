//! One `headctl` at a time may touch the hardware. `run` and `selftest`
//! both take an exclusive lock on a small file (Linux `flock`). The operating
//! system drops the lock when the process ends, even after a crash, so a
//! stale lock cannot block the next start.

use std::fs::{File, OpenOptions};
use std::os::unix::io::AsRawFd;
use std::path::Path;

pub struct HardwareLock {
    _file: File,
}

pub enum LockError {
    /// Another headctl holds it.
    Busy,
    Other(String),
}

pub fn acquire(path: &Path) -> Result<HardwareLock, LockError> {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .or_else(|_| OpenOptions::new().read(true).open(path))
        .map_err(|e| {
            LockError::Other(format!(
                "cannot open the lock file {} ({e}); run headctl as the same user as the service, or with sudo",
                path.display()
            ))
        })?;
    // SAFETY: flock on a file descriptor we own; no memory is shared.
    let r = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if r == 0 {
        Ok(HardwareLock { _file: file })
    } else {
        let e = std::io::Error::last_os_error();
        if e.raw_os_error() == Some(libc::EWOULDBLOCK) {
            Err(LockError::Busy)
        } else {
            Err(LockError::Other(format!("cannot lock {} ({e})", path.display())))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_holder_is_refused_and_lock_frees_on_drop() {
        let p = std::env::temp_dir().join(format!("headctl-lock-{}", std::process::id()));
        let a = acquire(&p).ok().expect("first lock");
        assert!(matches!(acquire(&p), Err(LockError::Busy)));
        drop(a);
        assert!(acquire(&p).is_ok());
        let _ = std::fs::remove_file(&p);
    }
}
