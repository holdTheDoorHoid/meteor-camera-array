//! The command-line tool end to end: simulate -> estimate, extract from raw
//! frames and from PNG frames, help text, and plain errors for bad input.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::io::Write;
use timelight::sim::{simulate, SimParams};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_timelight"))
}

fn tmp(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cli");
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

fn json_field<'a>(line: &'a str, key: &str) -> &'a str {
    let k = format!("\"{key}\":");
    let start = line.find(&k).unwrap_or_else(|| panic!("no {key} in {line}")) + k.len();
    let rest = &line[start..];
    let end = rest.find(|c| c == ',' || c == '}').unwrap();
    &rest[..end]
}

#[test]
fn simulate_then_estimate_writes_record() {
    let csv = tmp("sim.csv");
    let rec = tmp("rec.jsonl");
    let _ = std::fs::remove_file(&rec);
    let out = bin()
        .args(["simulate", "--offset-ms", "-73.5", "--seed", "4", "--out"])
        .arg(&csv)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = bin()
        .arg("estimate")
        .arg(&csv)
        .args(["--camera", "C3", "--pulse-ms", "100", "--fps", "25", "--gamma", "1", "--record"])
        .arg(&rec)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("EARLIER"), "{text}");
    let line = std::fs::read_to_string(&rec).unwrap();
    let line = line.trim();
    assert_eq!(json_field(line, "type"), "\"cam_time_offset\"");
    assert_eq!(json_field(line, "camera"), "\"C3\"");
    assert_eq!(json_field(line, "status"), "\"ok\"");
    let off: f64 = json_field(line, "offset_ms").parse().unwrap();
    let unc: f64 = json_field(line, "uncertainty_ms").parse().unwrap();
    assert!((off + 73.5).abs() < 4.0 * unc + 0.01, "{off} +/- {unc}");
    assert!(json_field(line, "t").starts_with("\"2027-"));
    let _: f64 = json_field(line, "exposure_ms").parse().unwrap();
    let _: usize = json_field(line, "frames_used").parse().unwrap();
}

#[test]
fn undetermined_result_exits_2_with_null_offset() {
    let csv = tmp("dark.csv");
    let out = bin().args(["simulate", "--led", "0", "--out"]).arg(&csv).output().unwrap();
    assert!(out.status.success());
    let out = bin().arg("estimate").arg(&csv).arg("--json-only").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    let line = String::from_utf8_lossy(&out.stdout);
    assert_eq!(json_field(&line, "offset_ms"), "null");
    assert_eq!(json_field(&line, "status"), "\"led_not_visible\"");
}

#[test]
fn estimate_without_gamma_withholds_the_offset() {
    let csv = tmp("nogamma.csv");
    let out = bin().args(["simulate", "--seed", "5", "--out"]).arg(&csv).output().unwrap();
    assert!(out.status.success());
    let out = bin().arg("estimate").arg(&csv).args(["--pulse-ms", "100"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("brightness_response_unknown") && text.contains("NOT STATED"), "{text}");
    assert!(text.contains("\"offset_ms\":null"), "{text}");
}

#[test]
fn help_is_plain() {
    let out = bin().arg("--help").output().unwrap();
    let h = String::from_utf8_lossy(&out.stdout);
    assert!(h.contains("simulate") && h.contains("estimate") && h.contains("extract") && h.contains("trial"));
    assert!(h.contains("rms") && h.contains("probe") && h.contains("decode-speed"));
    let out = bin().args(["rms", "--help"]).output().unwrap();
    let h = String::from_utf8_lossy(&out.stdout);
    assert!(h.contains("--light2") && h.contains("--decoder-cmd") && h.contains("--gamma"), "{h}");
    let out = bin().args(["estimate", "--help"]).output().unwrap();
    let h = String::from_utf8_lossy(&out.stdout);
    assert!(h.contains("pulse length"), "{h}");
}

#[test]
fn bad_input_gives_message_not_crash() {
    let bad = tmp("bad.csv");
    std::fs::write(&bad, "t,patch\n1800000000.0,12\n1800000000.04,banana\n").unwrap();
    let out = bin().arg("estimate").arg(&bad).output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1));
    assert!(err.contains("line 3") && !err.contains("panicked"), "{err}");
    let out = bin().args(["estimate", "/nonexistent/file.csv"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked"));
    let out = bin().args(["simulate", "--fps=-3"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked"));
}

/// Make frames from a simulated series: a 32 x 24 picture, LED patch at
/// (2,2) size 6x4 holding the patch value, background patch at (20,2).
fn frames_from_series(seed: u64) -> (Vec<Vec<u8>>, Vec<f64>, f64) {
    let p = SimParams { seed, duration: 30.0, offset: 0.087, ..SimParams::default() };
    let (obs, _) = simulate(&p).unwrap();
    let (w, h) = (32usize, 24usize);
    let mut frames = Vec::new();
    let mut times = Vec::new();
    for o in &obs {
        let mut f = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                let v = if (2..8).contains(&x) && (2..6).contains(&y) {
                    o.patch
                } else {
                    o.background.unwrap()
                };
                f[y * w + x] = v.round().clamp(0.0, 255.0) as u8;
            }
        }
        frames.push(f);
        times.push(o.t);
    }
    (frames, times, p.offset)
}

fn write_stamps(path: &PathBuf, times: &[f64], with_files: bool) {
    let mut s = String::from(if with_files { "t,file\n" } else { "t\n" });
    for (k, t) in times.iter().enumerate() {
        if with_files {
            s.push_str(&format!("{t:.6},f{k:05}.png\n"));
        } else {
            s.push_str(&format!("{t:.6}\n"));
        }
    }
    std::fs::write(path, s).unwrap();
}

fn estimate_offset(series: &PathBuf) -> (f64, f64) {
    let out = bin().arg("estimate").arg(series).args(["--json-only", "--pulse-ms", "100", "--gamma", "1"]).output().unwrap();
    let line = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(out.status.success(), "{line}");
    (json_field(&line, "offset_ms").parse().unwrap(), json_field(&line, "uncertainty_ms").parse().unwrap())
}

#[test]
fn extract_raw_from_stdin_then_estimate() {
    let (frames, times, true_off) = frames_from_series(21);
    let stamps = tmp("raw_stamps.csv");
    write_stamps(&stamps, &times, false);
    let series = tmp("raw_series.csv");
    let mut child = bin()
        .args(["extract", "--raw", "-", "--width", "32", "--height", "24", "--patch", "2,2,6,4", "--background", "20,2,6,4", "--timestamps"])
        .arg(&stamps)
        .arg("--out")
        .arg(&series)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut si = child.stdin.take().unwrap();
        for f in &frames {
            si.write_all(f).unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("--patch-row 4.0"));
    let (off, unc) = estimate_offset(&series);
    assert!((off - true_off * 1e3).abs() < 4.0 * unc + 0.05, "{off} +/- {unc}");
}

#[test]
fn extract_png_folder_then_estimate() {
    let (frames, times, true_off) = frames_from_series(22);
    let dir = tmp("pngs");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (k, f) in frames.iter().enumerate() {
        let file = std::fs::File::create(dir.join(format!("f{k:05}.png"))).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), 32, 24);
        enc.set_color(png::ColorType::Grayscale);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().unwrap();
        wr.write_image_data(f).unwrap();
    }
    let stamps = tmp("png_stamps.csv");
    write_stamps(&stamps, &times, true);
    let series = tmp("png_series.csv");
    let out = bin()
        .args(["extract", "--png-dir"])
        .arg(&dir)
        .args(["--patch", "2,2,6,4", "--background", "20,2,6,4", "--timestamps"])
        .arg(&stamps)
        .arg("--out")
        .arg(&series)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let (off, unc) = estimate_offset(&series);
    assert!((off - true_off * 1e3).abs() < 4.0 * unc + 0.05, "{off} +/- {unc}");

    // Wrong rectangle: a plain error.
    let out = bin()
        .args(["extract", "--png-dir"])
        .arg(&dir)
        .args(["--patch", "30,2,6,4", "--timestamps"])
        .arg(&stamps)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("does not fit"));
}
