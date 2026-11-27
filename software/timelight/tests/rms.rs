//! The RMS path end to end: FT files written byte by byte in the format
//! RMS's FTfile.py writes, a synthetic station (raw video segments in
//! Matroska plus FT files, laid out as RMS lays them out) with known offsets,
//! the `rms` command recovering them per session, and every refusal.

use std::path::{Path, PathBuf};
use std::process::Command;
use timelight::extract::Rect;
use timelight::rms::{find_files, ft_file_name, hour_folder, read_ft_files, split_sessions};
use timelight::rmssim::{write_station, SessionTruth, SimSession, StationSim};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_timelight"))
}

fn tmp(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("rms").join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Pull one field out of a JSON line (the records are flat, so a simple scan is enough).
fn field<'a>(line: &'a str, key: &str) -> &'a str {
    let k = format!("\"{key}\":");
    let start = line.find(&k).unwrap_or_else(|| panic!("no {key} in {line}")) + k.len();
    let rest = &line[start..];
    let end = if rest.starts_with('"') { rest[1..].find('"').unwrap() + 2 } else { rest.find(|c| c == ',' || c == '}').unwrap() };
    &rest[..end]
}

fn num(line: &str, key: &str) -> Option<f64> {
    let v = field(line, key);
    if v == "null" {
        None
    } else {
        Some(v.parse().unwrap_or_else(|_| panic!("{key} = {v}")))
    }
}

/// A small, fast station: 160x90 pictures, light in the top rows.
fn small(sessions: Vec<SimSession>, seed: u64) -> StationSim {
    StationSim {
        width: 160,
        height: 90,
        light: Rect { x: 40, y: 0, w: 80, h: 4 },
        background: Rect { x: 40, y: 30, w: 80, h: 4 },
        sessions,
        seed,
        segment_s: 8.0,
        ..StationSim::default()
    }
}

fn ses(duration: f64, offset_ms: f64, gap: f64, restart: bool) -> SimSession {
    SimSession { duration, offset: offset_ms / 1e3, gap_before: gap, restart }
}

fn run_rms(dir: &Path, extra: &[&str]) -> (Option<i32>, String, String, Vec<String>) {
    let rec = dir.with_extension("jsonl");
    let _ = std::fs::remove_file(&rec);
    let mut cmd = bin();
    cmd.arg("rms").arg(dir);
    if !extra.contains(&"--light") {
        cmd.args(["--light", "40,0,80,4"]);
    }
    let out = cmd
        .args(["--background", "40,30,80,4", "--pulse-ms", "100", "--exposure-ms", "40", "--camera", "C2", "--record"])
        .arg(&rec)
        .args(extra)
        .output()
        .unwrap();
    let recs = std::fs::read_to_string(&rec).unwrap_or_default().lines().map(String::from).collect();
    (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned(), recs)
}

fn check_offsets(recs: &[String], truth: &[SessionTruth], expect_ok: &[bool]) {
    assert_eq!(recs.len(), truth.len(), "one record per session");
    for (k, (r, t)) in recs.iter().zip(truth).enumerate() {
        assert_eq!(field(r, "type"), "\"cam_time_offset\"");
        assert_eq!(field(r, "reference_row"), "0");
        assert_eq!(field(r, "session"), (k + 1).to_string());
        if expect_ok[k] {
            assert_eq!(field(r, "status"), "\"ok\"", "session {}: {r}", k + 1);
            let off = num(r, "offset_ms").unwrap();
            let unc = num(r, "uncertainty_ms").unwrap();
            let err = off - t.offset * 1e3;
            println!("session {}: true {:+.3} ms, measured {:+.3} +/- {:.3} ms (error {:+.3} ms)", k + 1, t.offset * 1e3, off, unc, err);
            assert!(err.abs() < 3.0 * unc, "session {}: error {err:.3} ms against stated {unc:.3} ms", k + 1);
            assert!(unc < 0.5, "session {}: uncertainty {unc} ms is worse than expected", k + 1);
            let lat = num(r, "camera_latency_add_s").unwrap();
            assert!((lat * 1e3 - off).abs() < 1e-3, "camera_latency_add_s is the offset in seconds");
        } else {
            assert_eq!(field(r, "offset_ms"), "null");
            assert_eq!(field(r, "camera_latency_add_s"), "null");
        }
    }
}

#[test]
fn ft_files_in_rms_layout_are_read_and_split() {
    let dir = tmp("ft_layout");
    // Written byte by byte as RMS's FTfile.write does with struct.pack("I")
    // and struct.pack("d") on a little-endian machine: count, then per frame
    // a 32-bit counter and a 64-bit Unix time, no padding.
    let write = |start: f64, first: u32, n: u32, step: f64| {
        let mut b = Vec::new();
        b.extend_from_slice(&n.to_le_bytes());
        for k in 0..n {
            b.extend_from_slice(&(first + k).to_le_bytes());
            b.extend_from_slice(&(start + k as f64 * step).to_le_bytes());
        }
        assert_eq!(b.len(), 4 + 12 * n as usize);
        let d = dir.join("TimeFiles").join(hour_folder(start));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(ft_file_name("US0001", start)), b).unwrap();
    };
    let t0 = 1_800_003_599.5; // the blocks cross an hour boundary
    write(t0, 0, 256, 0.04);
    write(t0 + 256.0 * 0.04, 256, 100, 0.04); // short block at a reconnection
    write(t0 + 356.0 * 0.04 + 2.5, 356, 256, 0.04); // after a 2.5 s gap
    // A damaged file (cut short) and a file that is not an FT file.
    let d = dir.join("TimeFiles").join("junk");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("FT_US0001_20270115_090000.bin"), [10u8, 0, 0, 0, 1, 2]).unwrap();
    std::fs::write(d.join("notes.txt"), "hello").unwrap();
    let f = find_files(&[dir.clone()]).unwrap();
    assert_eq!(f.ft.len(), 4);
    let hours: std::collections::BTreeSet<_> = f.ft.iter().map(|(_, p)| p.parent().unwrap().to_path_buf()).collect();
    assert!(hours.len() >= 3, "files are filed by hour like RMS: {hours:?}");
    let (e, notes) = read_ft_files(&f.ft).unwrap();
    assert_eq!(e.len(), 612);
    assert!(notes.len() == 1 && notes[0].contains("cut short"), "{notes:?}");
    assert!((e[300].t - (t0 + 300.0 * 0.04)).abs() < 1e-6 && e[300].frame == 300);
    let s = split_sessions(&e, 1.0);
    assert_eq!(s.iter().map(|x| x.entries.len()).collect::<Vec<_>>(), vec![356, 256]);
    // The rms command refuses plainly when there is no video at all.
    let out = bin().arg("rms").arg(&dir).args(["--light", "0,0,4,4", "--gamma", "1"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("no raw video segments") && !err.contains("panicked"), "{err}");
}

#[test]
fn end_to_end_recovers_each_sessions_offset() {
    let dir = tmp("e2e");
    // Four sessions: a normal one; a reconnection with a new offset; a
    // session too short to measure; RMS restarted (counter back to 0) with
    // a large negative offset.
    let sim = small(vec![ses(40.0, 35.0, 0.0, false), ses(30.0, -120.0, 3.0, false), ses(3.0, 10.0, 2.5, false), ses(30.0, 210.0, 4.0, true)], 7);
    let truth = write_station(&sim, &dir).unwrap();
    let (code, out, err, recs) = run_rms(&dir, &["--gamma", "1", "--current-camera-latency", "0.05", "--offset-min-ms", "-400", "--offset-max-ms", "590"]);
    println!("{out}\n{err}");
    assert_eq!(code, Some(2), "one session cannot be measured, so the exit code is 2");
    check_offsets(&recs, &truth, &[true, true, false, true]);
    assert_eq!(field(&recs[2], "status"), "\"too_few_frames\"");
    assert!(out.contains("TOO SHORT"));
    assert!(field(&recs[1], "session_began").contains("gap"));
    assert!(field(&recs[3], "session_began").contains("counter"));
    assert!(out.contains("to be confirmed with the GMN team"));
    let off = num(&recs[0], "offset_ms").unwrap();
    assert!(out.contains(&format!("from 0.050000 to {:.6} s", 0.05 + off / 1e3)), "{out}");
    assert!(out.contains("Constrained Baseline"));
    // Every frame RMS timed and the video kept was matched.
    for (r, t) in recs.iter().zip(&truth) {
        let m: usize = field(r, "video_frames_matched").parse().unwrap();
        assert_eq!(m, t.ft_frames);
    }

    // The brightness response not stated: every session refused, with the reason.
    let (code, out, _, recs) = run_rms(&dir, &["--offset-min-ms", "-400", "--offset-max-ms", "590"]);
    assert_eq!(code, Some(2));
    for (k, r) in recs.iter().enumerate() {
        assert_eq!(field(r, "offset_ms"), "null");
        if k != 2 {
            assert_eq!(field(r, "status"), "\"brightness_response_unknown\"");
        }
    }
    assert!(out.contains("NOT STATED"));

    // The same recording through the external-decoder path (here the
    // program's own `decode` command stands in for ffmpeg): same answers.
    let cmd = format!("{} decode {{}}", env!("CARGO_BIN_EXE_timelight"));
    let (_, out, err, recs2) = run_rms(&dir, &["--gamma", "1", "--decoder-cmd", &cmd, "--luma-range", "full", "--offset-min-ms", "-400", "--offset-max-ms", "590"]);
    println!("{err}");
    assert!(out.contains("Decoded"), "{out}");
    let (_, _, _, recs1) = run_rms(&dir, &["--gamma", "1", "--offset-min-ms", "-400", "--offset-max-ms", "590"]);
    for (a, b) in recs1.iter().zip(&recs2) {
        assert_eq!(field(a, "offset_ms"), field(b, "offset_ms"));
    }

    // Time window: only the second session.
    let from = timelight::timefmt::format_time(truth[1].first_ft - 0.5);
    let to = timelight::timefmt::format_time(truth[1].last_ft + 0.5);
    let (_, _, _, recs) = run_rms(&dir, &["--gamma", "1", "--from", &from, "--to", &to, "--offset-min-ms", "-400", "--offset-max-ms", "590"]);
    assert_eq!(recs.len(), 1);
    assert!((num(&recs[0], "offset_ms").unwrap() + 120.0).abs() < 1.0);
}

#[test]
fn rolling_shutter_second_light_measures_readout() {
    let dir = tmp("two_lights");
    let mut sim = small(vec![ses(40.0, 60.0, 0.0, false)], 11);
    sim.readout = 0.030;
    sim.light = Rect { x: 40, y: 2, w: 80, h: 4 };
    sim.light2 = Some(Rect { x: 40, y: 84, w: 80, h: 4 });
    sim.background2 = Some(Rect { x: 40, y: 60, w: 80, h: 4 });
    let truth = write_station(&sim, &dir).unwrap();
    let base = ["--gamma", "1", "--light", "40,2,80,4"];
    // Without the second light and without the readout: the correction from
    // the light's row (centre 4 of 90) to the top row is missing, 30 x 4/90 =
    // 1.33 ms, and the report says so.
    let (_, out, _, recs) = run_rms(&dir, &base);
    let off = num(&recs[0], "offset_ms").unwrap();
    println!("readout unknown: {off:.3} ms");
    assert!((off - (60.0 - 30.0 * 4.0 / 90.0)).abs() < 0.5);
    assert!(out.contains("readout time not given, so taken as 0"));
    // Readout given: corrected to the top row.
    let (_, _, _, recs) = run_rms(&dir, &[&base[..], &["--readout-ms", "30"]].concat());
    check_offsets(&recs, &truth, &[true]);
    assert!((num(&recs[0], "readout_correction_ms").unwrap() - 30.0 * 4.0 / 90.0).abs() < 1e-3);
    // Second light: the readout time is measured and used.
    let (_, out, _, recs) = run_rms(&dir, &[&base[..], &["--light2", "40,84,80,4", "--background2", "40,60,80,4"]].concat());
    println!("{out}");
    check_offsets(&recs, &truth, &[true]);
    let rd = num(&recs[0], "readout_measured_ms").unwrap();
    let ru = num(&recs[0], "readout_measured_uncertainty_ms").unwrap();
    println!("readout measured {rd:.3} +/- {ru:.3} ms (true 30)");
    assert!((rd - 30.0).abs() < 3.0 * ru && ru < 1.0);
    assert_eq!(field(&recs[0], "readout_source"), "\"measured with the second light\"");
    assert!(out.contains("rolling_shutter_readout"));
    // A second light too close to the first is refused.
    let (code, _, err, _) = run_rms(&dir, &[&base[..], &["--light2", "40,10,80,4"]].concat());
    assert_eq!(code, Some(1));
    assert!(err.contains("well below"), "{err}");
}

#[test]
fn refusals_from_video() {
    // The light is not visible (switched off): refused per session.
    let dir = tmp("dark");
    let mut sim = small(vec![ses(15.0, 20.0, 0.0, false)], 3);
    sim.led = 0.0;
    write_station(&sim, &dir).unwrap();
    let (code, _, _, recs) = run_rms(&dir, &["--gamma", "1"]);
    assert_eq!(code, Some(2));
    assert_eq!(field(&recs[0], "status"), "\"led_not_visible\"");
    assert_eq!(field(&recs[0], "offset_ms"), "null");

    // A rectangle outside the picture, a station code that is not there,
    // and several stations without --station: plain errors.
    let out = bin().arg("rms").arg(&dir).args(["--light", "150,0,80,4", "--gamma", "1"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("does not fit"));
    let out = bin().arg("rms").arg(&dir).args(["--light", "40,0,80,4", "--gamma", "1", "--station", "ZZ9999"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let other = dir.join("other");
    let mut sim2 = small(vec![ses(5.0, 0.0, 0.0, false)], 4);
    sim2.station = "XX0002".into();
    write_station(&sim2, &other).unwrap();
    let out = bin().arg("rms").arg(&dir).args(["--light", "40,0,80,4", "--gamma", "1"]).output().unwrap();
    let e = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.code() == Some(1) && e.contains("--station"), "{e}");

    // A video that is H.265 (codec ID changed in place): refused with the reason.
    let dir = tmp("hevc");
    write_station(&small(vec![ses(5.0, 0.0, 0.0, false)], 5), &dir).unwrap();
    let f = find_files(&[dir.clone()]).unwrap();
    for (_, _, p) in &f.video {
        let mut b = std::fs::read(p).unwrap();
        let at = b.windows(15).position(|w| w == b"V_MPEG4/ISO/AVC").unwrap();
        b[at..at + 15].copy_from_slice(b"V_MPEGH/ISO/HEV");
        std::fs::write(p, b).unwrap();
    }
    let (code, _, err, _) = run_rms(&dir, &["--gamma", "1"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("H.265") && !err.contains("panicked"), "{err}");

    // A damaged (truncated) video segment: the frames before the cut are used.
    let dir = tmp("truncated");
    let truth = write_station(&small(vec![ses(20.0, 15.0, 0.0, false)], 6), &dir).unwrap();
    let f = find_files(&[dir.clone()]).unwrap();
    let last = &f.video.last().unwrap().2;
    let b = std::fs::read(last).unwrap();
    std::fs::write(last, &b[..b.len() * 2 / 3]).unwrap();
    let (_, _, _, recs) = run_rms(&dir, &["--gamma", "1"]);
    let m: usize = field(&recs[0], "video_frames_matched").parse().unwrap();
    assert!(m < truth[0].ft_frames && m > truth[0].ft_frames / 2, "{m}");
    assert_eq!(field(&recs[0], "status"), "\"ok\"");
}

#[test]
fn undeclared_camera_gamma_with_moving_phase_is_caught() {
    // The camera encodes with gamma 2.2 but the user says linear. With the
    // exposure given and the frame phase moving (a camera clock 300 ppm off),
    // the partly lit frames show the mismatch and the answer is withheld.
    let dir = tmp("gamma");
    let mut sim = small(vec![ses(40.0, 25.0, 0.0, false)], 8);
    sim.gamma = 2.2;
    sim.drift_ppm = 300.0;
    write_station(&sim, &dir).unwrap();
    let (_, _, _, recs) = run_rms(&dir, &["--gamma", "1"]);
    println!("{}", recs[0]);
    assert_eq!(field(&recs[0], "status"), "\"brightness_response_mismatch\"");
    // Told the truth, it measures.
    let (_, _, _, recs) = run_rms(&dir, &["--gamma", "2.2"]);
    let off = num(&recs[0], "offset_ms").unwrap();
    let unc = num(&recs[0], "uncertainty_ms").unwrap();
    assert!((off - 25.0).abs() < 3.0 * unc, "{off} +/- {unc}");
}
