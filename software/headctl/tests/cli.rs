//! The headctl program itself: help, settings, simulate, requests and the
//! self-test refusal. No hardware: every path points into a temporary
//! folder, and the one 'run' test points at a GPIO chip that does not exist.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_headctl");

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("headctl-cli-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run(args: &[&str]) -> Output {
    Command::new(BIN).args(args).output().expect("program runs")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}
fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn assert_plain_failure(o: &Output, code: i32, expect: &str) {
    let err = stderr(o);
    assert_eq!(o.status.code(), Some(code), "stderr: {err}");
    assert!(!err.contains("panicked"), "crashed: {err}");
    assert!(err.contains(expect), "message was: {err}");
}

/// A settings file whose socket, lock and records all live in `dir`.
fn settings_in(dir: &Path, extra: &str) -> PathBuf {
    let p = dir.join("h.toml");
    let text = format!(
        "[files]\nrecords_dir = \"{d}/rec\"\nsocket = \"{d}/h.sock\"\nlock = \"{d}/h.lock\"\n[power]\nshunt_ohm = 0.005\n{extra}",
        d = dir.display()
    );
    std::fs::write(&p, text).unwrap();
    p
}

#[test]
fn help_is_plain() {
    let o = run(&["--help"]);
    assert!(o.status.success());
    let t = stdout(&o);
    for w in ["watchdog", "headctl example", "headctl status", "cam-cycle", "selftest", "simulate"] {
        assert!(t.contains(w), "help lacks {w}");
    }
    let o = run(&["simulate", "--help"]);
    assert!(stdout(&o).contains("loop-stall"));
}

#[test]
fn example_then_check() {
    let d = tmp("example");
    let f = d.join("x.toml");
    let o = run(&["example", "--out", f.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stderr(&o));
    let o = run(&["example", "--out", f.to_str().unwrap()]);
    assert_plain_failure(&o, 1, "already exists");
    let o = run(&["check", "--config", f.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stdout(&o));
    let t = stdout(&o);
    assert!(t.contains("No errors."));
    assert!(t.contains("What these settings mean"));
    assert!(t.contains("within 3 °C of its dew point"));
    assert!(t.contains("shunt_ohm is the default"), "warns about the placeholder resistor");
}

#[test]
fn bad_settings_are_explained() {
    let d = tmp("bad");
    let f = d.join("bad.toml");
    std::fs::write(&f, "[heater]\non_within_c = 6\noff_above_c = 5\n").unwrap();
    let o = run(&["check", "--config", f.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("must be larger than heater.on_within_c"));
    std::fs::write(&f, "[heater]\nonwithin = 6\n").unwrap();
    let o = run(&["check", "--config", f.to_str().unwrap()]);
    assert_plain_failure(&o, 1, "line 2");
    let o = run(&["check", "--config", d.join("missing.toml").to_str().unwrap()]);
    assert_plain_failure(&o, 1, "cannot read the settings file");
    std::fs::write(&f, "this is not toml [[[").unwrap();
    let o = run(&["simulate", "--config", f.to_str().unwrap(), "--scenario", "rain", "--out", d.to_str().unwrap()]);
    assert_plain_failure(&o, 1, "could not be read");
}

#[test]
fn simulate_writes_day_files() {
    let d = tmp("sim");
    let cfg = settings_in(&d, "");
    let out = d.join("out");
    let o = run(&["simulate", "--config", cfg.to_str().unwrap(), "--scenario", "clear-dry", "--out", out.to_str().unwrap()]);
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(stdout(&o).contains("camera_off      C3: power-cycle requested"));
    // 22:00 to 06:00 UTC crosses midnight: two day files.
    let a = std::fs::read_to_string(out.join("headctl-2026-11-26.jsonl")).unwrap();
    let b = std::fs::read_to_string(out.join("headctl-2026-11-27.jsonl")).unwrap();
    for line in a.lines().chain(b.lines()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("every line is JSON");
        assert!(v["type"].is_string() && v["t"].is_string());
    }
    assert_eq!(a.lines().filter(|l| l.contains("\"hub_env\"")).count(), 720, "two hours of 10-s records");
    let o = run(&["simulate", "--config", cfg.to_str().unwrap(), "--scenario", "tornado", "--out", out.to_str().unwrap()]);
    assert_plain_failure(&o, 1, "The scenarios are: clear-dry");
}

#[test]
fn requests_without_a_running_program() {
    let d = tmp("req");
    let cfg = settings_in(&d, "");
    let o = run(&["status", "--config", cfg.to_str().unwrap()]);
    assert_plain_failure(&o, 2, "Is 'headctl run' running?");
    let o = run(&["cam", "C9", "off"]);
    assert_plain_failure(&o, 1, "not a camera name");
    let o = run(&["lights", "dim"]);
    assert_plain_failure(&o, 1, "should be on or off");
}

#[test]
fn selftest_simulated_runs_and_is_refused_while_locked() {
    let d = tmp("self");
    let cfg = settings_in(&d, "");
    let o = run(&["selftest", "--config", cfg.to_str().unwrap(), "--simulated", "--pause", "2"]);
    let t = stdout(&o);
    assert!(o.status.success(), "{t}\n{}", stderr(&o));
    assert!(t.contains("the fan should now be RUNNING"));
    assert!(t.contains("OK: WDOG_OK went low when the kicks stopped."));
    assert!(t.contains("OK: the heaters draw power."));
    assert!(t.contains("OK: C5 draws power and was switched."));
    assert!(!t.contains("PROBLEM"), "{t}");
    // Now pretend 'headctl run' holds the lock.
    let _held = headctl::lock::acquire(&d.join("h.lock")).ok().expect("lock");
    let o = run(&["selftest", "--config", cfg.to_str().unwrap(), "--simulated"]);
    assert_plain_failure(&o, 1, "'headctl run' is active");
    let o = run(&["run", "--config", cfg.to_str().unwrap()]);
    assert_plain_failure(&o, 1, "already using the hardware");
}

#[test]
fn run_without_gpio_fails_plainly() {
    let d = tmp("run");
    let chip = d.join("no-such-gpiochip");
    let cfg = settings_in(&d, &format!("[gpio]\nchip = \"{}\"\n", chip.display()));
    let o = run(&["run", "--config", cfg.to_str().unwrap()]);
    assert_plain_failure(&o, 2, "cannot open the GPIO chip");
}
