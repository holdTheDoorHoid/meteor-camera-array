//! Requests to the running program from a second `headctl` on the same
//! machine.
//!
//! How it works: `headctl run` listens on a Unix-domain socket (a special
//! file, by default /run/headctl/headctl.sock). A request is ONE line of
//! text; the answer is one or more lines of text starting with `ok` or
//! `error`, after which the connection is closed. Requests:
//!
//!   status            plain-language summary
//!   cam-cycle C3      camera C3 off for 10 s, then on
//!   cam C3 off|on     camera C3 off until switched on again (or restart)
//!   lights off|on     timing lights
//!
//! The control loop looks for requests once per pass, takes at most two
//! per pass, and gives each 0.1 s to send its line and 0.1 s to take the
//! answer, so a stuck client cannot stall the loop past its 1 s deadline
//! (and stop the watchdog kicks).

use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::control::RequestSource;
use crate::settings::camera_number;

#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    Status,
    CamCycle(u8),
    Cam(u8, bool),
    Lights(bool),
}

impl Request {
    pub fn to_line(&self) -> String {
        match self {
            Request::Status => "status".into(),
            Request::CamCycle(n) => format!("cam-cycle C{n}"),
            Request::Cam(n, on) => format!("cam C{n} {}", if *on { "on" } else { "off" }),
            Request::Lights(on) => format!("lights {}", if *on { "on" } else { "off" }),
        }
    }
}

fn on_off(w: &str) -> Result<bool, String> {
    match w.to_ascii_lowercase().as_str() {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(format!("\"{w}\" should be on or off")),
    }
}

fn cam(w: &str) -> Result<u8, String> {
    camera_number(w).ok_or_else(|| format!("\"{w}\" is not a camera name; use C1 to C5"))
}

pub fn parse(line: &str) -> Result<Request, String> {
    let w: Vec<&str> = line.split_whitespace().collect();
    match w.as_slice() {
        ["status"] => Ok(Request::Status),
        ["cam-cycle", c] => Ok(Request::CamCycle(cam(c)?)),
        ["cam", c, s] => Ok(Request::Cam(cam(c)?, on_off(s)?)),
        ["lights", s] => Ok(Request::Lights(on_off(s)?)),
        _ => Err(format!(
            "unknown request \"{}\"; known: status, cam-cycle C3, cam C3 off|on, lights off|on",
            line.trim()
        )),
    }
}

pub struct SocketServer {
    listener: UnixListener,
    path: PathBuf,
}

impl SocketServer {
    /// Create the socket. Call only while holding the run lock, because an
    /// old socket file left by a crashed run is removed first.
    pub fn bind(path: &Path) -> Result<SocketServer, String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("cannot create the folder for the request socket {}: {e}", dir.display()))?;
        }
        let _ = std::fs::remove_file(path);
        let listener = UnixListener::bind(path).map_err(|e| format!("cannot create the request socket {}: {e}", path.display()))?;
        listener.set_nonblocking(true).map_err(|e| format!("cannot set up the request socket: {e}"))?;
        // Owner and group may send requests; others may not.
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o660));
        Ok(SocketServer { listener, path: path.to_path_buf() })
    }

    fn serve_one(stream: UnixStream, handle: &mut dyn FnMut(Request) -> String) {
        let mut stream = stream;
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
        let _ = stream.set_write_timeout(Some(Duration::from_millis(100)));
        let mut buf = Vec::new();
        let mut chunk = [0u8; 256];
        let started = std::time::Instant::now();
        while !buf.contains(&b'\n') && buf.len() < 512 && started.elapsed() < Duration::from_millis(100) {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&buf);
        let line = text.lines().next().unwrap_or("").to_string();
        let answer = match parse(&line) {
            Ok(r) => handle(r),
            Err(e) => format!("error: {e}"),
        };
        let _ = stream.write_all(answer.as_bytes());
        let _ = stream.write_all(b"\n");
    }
}

impl RequestSource for SocketServer {
    fn poll(&mut self, _now: f64, handle: &mut dyn FnMut(Request) -> String) {
        for _ in 0..2 {
            match self.listener.accept() {
                Ok((s, _)) => Self::serve_one(s, handle),
                Err(_) => break,
            }
        }
    }
}

impl Drop for SocketServer {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Send one request to the running program and return its answer.
pub fn send(socket: &Path, req: &Request) -> Result<String, String> {
    let mut s = UnixStream::connect(socket).map_err(|e| {
        format!(
            "could not reach the running headctl at {} ({e}). Is 'headctl run' running? \
             Check with: systemctl status headctl. If it is, you may need to be in the group \
             that owns that file, or use sudo.",
            socket.display()
        )
    })?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
    s.write_all(format!("{}\n", req.to_line()).as_bytes()).map_err(|e| format!("could not send the request: {e}"))?;
    let _ = s.shutdown(std::net::Shutdown::Write);
    let mut out = String::new();
    s.read_to_string(&mut out).map_err(|e| format!("no answer from headctl within 5 s ({e})"))?;
    if out.trim().is_empty() {
        return Err("headctl closed the connection without answering".into());
    }
    Ok(out)
}

/// Requests at given times, for the simulator.
pub struct Scripted {
    pub items: Vec<(f64, Request)>,
    pub answers: Vec<(f64, String)>,
}

impl RequestSource for Scripted {
    fn poll(&mut self, now: f64, handle: &mut dyn FnMut(Request) -> String) {
        while let Some(pos) = self.items.iter().position(|(t, _)| *t <= now) {
            let (_, r) = self.items.remove(pos);
            let a = handle(r);
            self.answers.push((now, a));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_requests() {
        assert_eq!(parse("status\n"), Ok(Request::Status));
        assert_eq!(parse("cam-cycle C3"), Ok(Request::CamCycle(3)));
        assert_eq!(parse("cam c2 OFF"), Ok(Request::Cam(2, false)));
        assert_eq!(parse("lights on"), Ok(Request::Lights(true)));
        assert!(parse("cam C9 off").unwrap_err().contains("C1 to C5"));
        assert!(parse("reboot").unwrap_err().contains("unknown request"));
        assert!(parse("lights dim").unwrap_err().contains("on or off"));
        for r in [Request::Status, Request::CamCycle(1), Request::Cam(5, true), Request::Lights(false)] {
            assert_eq!(parse(&r.to_line()), Ok(r));
        }
    }

    #[test]
    fn socket_round_trip() {
        let dir = std::env::temp_dir().join(format!("headctl-sock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("h.sock");
        let mut server = SocketServer::bind(&path).unwrap();
        let p2 = path.clone();
        let client = std::thread::spawn(move || send(&p2, &Request::CamCycle(3)));
        let start = std::time::Instant::now();
        let mut got = None;
        while got.is_none() && start.elapsed() < Duration::from_millis(900) {
            server.poll(0.0, &mut |r| {
                got = Some(r.clone());
                "ok: done".to_string()
            });
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(got, Some(Request::CamCycle(3)));
        assert_eq!(client.join().unwrap().unwrap().trim(), "ok: done");
        drop(server);
        assert!(!path.exists(), "socket file removed on exit");
        let e = send(&path, &Request::Status).unwrap_err();
        assert!(e.contains("Is 'headctl run' running?"), "{e}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
