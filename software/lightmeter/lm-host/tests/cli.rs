//! The lm-host program itself: as a pipe, through a pseudo-terminal like a
//! real serial port, and with bad input (plain messages, never a crash).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use lm_sim::{run, run_to_capture, SimConfig};

const BIN: &str = env!("CARGO_BIN_EXE_lm-host");

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("lm-host-cli-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn read_lines(dir: &Path) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
    files.sort();
    for f in files {
        if f.extension().is_some_and(|e| e == "jsonl") {
            for line in std::fs::read_to_string(&f).unwrap().lines() {
                out.push(serde_json::from_str(line).expect("every line is JSON"));
            }
        }
    }
    out
}

fn assert_plain_failure(out: std::process::Output, expect: &str) {
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(!err.contains("panicked"), "crashed: {err}");
    assert!(err.contains(expect), "message was: {err}");
}

#[test]
fn pipe_from_simulator_capture_format() {
    let dir = tmp("pipe");
    let (bytes, _) = run_to_capture(&SimConfig::standard(31));
    let mut child = Command::new(BIN)
        .args(["log", "--input", "-", "--quiet", "--out"])
        .arg(&dir)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    for c in bytes.chunks(1000) {
        stdin.write_all(c).unwrap();
    }
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let recs = read_lines(&dir);
    let lm: Vec<_> = recs.iter().filter(|r| r["type"] == "lm").collect();
    assert!(lm.len() >= 39, "{}", lm.len());
    // interfaces.md shape
    for r in &lm {
        assert_eq!(r["rate"], 2000);
        assert!(r["t"].as_str().unwrap().ends_with('Z'));
        assert!(r["raw"].is_array());
    }
    assert!(recs.iter().any(|r| r["type"] == "lm_pps"));
    // hourly file name
    let names: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
    assert_eq!(names, vec!["lm-2026-11-26T13.jsonl".to_string()]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn hourly_rotation() {
    let dir = tmp("rotate");
    let mut cfg = SimConfig::standard(32);
    cfg.start_utc = 1_795_701_600 - 20; // 20 s before 14:00:00
    cfg.fireball = None;
    let (bytes, _) = run_to_capture(&cfg);
    let f = dir.join("in.lmcap");
    std::fs::write(&f, bytes).unwrap();
    let out_dir = dir.join("out");
    let out = Command::new(BIN).args(["log", "--quiet", "--input"]).arg(&f).arg("--out").arg(&out_dir).output().unwrap();
    assert!(out.status.success());
    let mut names: Vec<_> = std::fs::read_dir(&out_dir).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
    names.sort();
    assert_eq!(names, vec!["lm-2026-11-26T13.jsonl", "lm-2026-11-26T14.jsonl"]);
    // every block is in the file of its own hour
    for n in &names {
        let hour = &n[3..16];
        for line in std::fs::read_to_string(out_dir.join(n)).unwrap().lines() {
            let v: serde_json::Value = serde_json::from_str(line).unwrap();
            assert!(v["t"].as_str().unwrap().starts_with(hour), "{} in {n}", v["t"]);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The real serial-port code path: the simulator writes into a
/// pseudo-terminal in real time and lm-host reads it with --port.
#[test]
fn pseudo_terminal_like_a_serial_port() {
    let dir = tmp("pty");
    let mut pty = match lm_sim::pty::open() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("skipping: no pseudo-terminals here ({e})");
            return;
        }
    };
    let mut child = Command::new(BIN)
        .args(["log", "--quiet", "--port", &pty.path, "--out"])
        .arg(&dir)
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(300));
    let mut cfg = SimConfig::standard(33);
    cfg.duration_s = 4.5;
    cfg.fireball = None;
    let (s, f) = {
        let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
        (d.as_secs() as i64, d.subsec_nanos() as f64 * 1e-9)
    };
    cfg.start_utc = s;
    let wall0 = Instant::now();
    run(&cfg, &mut |c| {
        let due = Duration::from_secs_f64((c.true_s - f).max(0.0));
        let el = wall0.elapsed();
        if due > el {
            std::thread::sleep(due - el);
        }
        pty.write_all(c.bytes).unwrap();
        pty.flush().unwrap();
    });
    // the last block is written once the pulse after it is due
    std::thread::sleep(Duration::from_millis(800));
    child.kill().unwrap();
    let out = child.wait_with_output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!err.contains("panicked"), "{err}");
    let recs = read_lines(&dir);
    let lm: Vec<_> = recs.iter().filter(|r| r["type"] == "lm").collect();
    assert!(lm.len() >= 2, "only {} blocks via the pseudo-terminal; stderr: {err}", lm.len());
    let ok = lm.iter().filter(|r| r["pps"] == "ok").count();
    assert!(ok >= 1, "no block timed by pulses");
    // real clock was used: the times are close to now
    let t0 = lm_host::timefmt::parse_utc(lm[0]["t"].as_str().unwrap()).unwrap();
    assert!((t0.sec - s).abs() <= 3, "first block at {} but run started at {s}", t0.sec);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bad_input_gives_plain_messages() {
    let dir = tmp("bad");
    // garbage file without arrival times
    let g = dir.join("garbage.bin");
    std::fs::write(&g, b"this is not light meter data at all").unwrap();
    let out = Command::new(BIN).args(["log", "--input"]).arg(&g).arg("--out").arg(dir.join("o")).output().unwrap();
    assert_plain_failure(out, "--start-utc");
    // garbage with a start time: runs, writes nothing, no crash
    let out = Command::new(BIN)
        .args(["log", "--quiet", "--start-utc", "2026-11-26T13:00:00Z", "--input"])
        .arg(&g)
        .arg("--out")
        .arg(dir.join("o"))
        .output()
        .unwrap();
    assert!(out.status.success());
    // missing file
    let out = Command::new(BIN).args(["log", "--input", "/nonexistent/x.lmcap"]).output().unwrap();
    assert_plain_failure(out, "cannot open");
    // nothing to read from
    let out = Command::new(BIN).args(["log"]).output().unwrap();
    assert_plain_failure(out, "--port");
    // bad time
    let out = Command::new(BIN).args(["curve", "--data", ".", "--from", "noon", "--to", "later"]).output().unwrap();
    assert_plain_failure(out, "could not read the time");
    // window with no data
    let out = Command::new(BIN)
        .args(["curve", "--data"])
        .arg(&dir)
        .args(["--from", "2026-11-26T13:00:00Z", "--to", "2026-11-26T13:00:05Z"])
        .output()
        .unwrap();
    assert_plain_failure(out, "no lm-");
    // bad calibration
    let cal = dir.join("cal.txt");
    std::fs::write(&cal, "slope = fast\n").unwrap();
    let mut cfg = SimConfig::standard(34);
    cfg.duration_s = 8.0;
    let (bytes, _) = run_to_capture(&cfg);
    let cap = dir.join("in.lmcap");
    std::fs::write(&cap, &bytes).unwrap();
    // truncated capture: still processes what is there
    std::fs::write(dir.join("cut.lmcap"), &bytes[..bytes.len() / 2 + 7]).unwrap();
    let out = Command::new(BIN).args(["log", "--input"]).arg(dir.join("cut.lmcap")).arg("--out").arg(dir.join("cut")).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = Command::new(BIN).args(["log", "--quiet", "--input"]).arg(&cap).arg("--out").arg(dir.join("d")).output().unwrap();
    assert!(out.status.success());
    let out = Command::new(BIN)
        .args(["curve", "--data"])
        .arg(dir.join("d"))
        .args(["--from", "2026-11-26T13:33:25Z", "--to", "2026-11-26T13:33:27Z", "--cal"])
        .arg(&cal)
        .output()
        .unwrap();
    assert_plain_failure(out, "unknown setting");
    // inspect garbage
    let out = Command::new(BIN).arg("inspect").arg(&g).output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("bytes skipped"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn help_is_readable() {
    for args in [vec!["--help"], vec!["log", "--help"], vec!["curve", "--help"]] {
        let out = Command::new(BIN).args(&args).output().unwrap();
        assert!(out.status.success());
        let s = String::from_utf8_lossy(&out.stdout);
        assert!(s.len() > 200);
    }
}

#[test]
fn curve_command_end_to_end() {
    let dir = tmp("curve");
    let cfg = SimConfig::standard(35);
    let (bytes, truth) = run_to_capture(&cfg);
    let cap = dir.join("in.lmcap");
    std::fs::write(&cap, &bytes).unwrap();
    let out = Command::new(BIN).args(["log", "--quiet", "--input"]).arg(&cap).arg("--out").arg(dir.join("d")).output().unwrap();
    assert!(out.status.success());
    let cal = dir.join("cal.txt");
    let ex = Command::new(BIN).arg("example-calibration").output().unwrap();
    std::fs::write(&cal, &ex.stdout).unwrap();
    let pk = truth.fireball.unwrap().peak_s;
    let from = lm_host::Utc::new(cfg.start_utc, 0.0).add(pk - 2.0);
    let to = from.add(4.0);
    let out = Command::new(BIN)
        .args(["curve", "--mains", "60", "--data"])
        .arg(dir.join("d"))
        .args(["--from", &from.iso(), "--to", &to.iso(), "--cal"])
        .arg(&cal)
        .arg("--out")
        .arg(dir.join("fb"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let md = std::fs::read_to_string(dir.join("fb.md")).unwrap();
    assert!(md.contains("Peak") && md.contains("magnitude") && md.contains("Rise time"), "{md}");
    let csv = std::fs::read_to_string(dir.join("fb.csv")).unwrap();
    assert!(csv.starts_with("utc,t_s,raw,amps,amps_clean,signal_amps,signal_lux,signal_magnitude"));
    let _ = std::fs::remove_dir_all(&dir);
}
