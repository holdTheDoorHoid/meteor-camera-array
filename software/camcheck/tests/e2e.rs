//! End-to-end tests: the real `camcheck` program against mock cameras on 127.0.0.1.
//! No hardware and no internet needed.

mod mock_rtsp;

use std::path::PathBuf;
use std::process::{Command, Output};

use mock_rtsp::StreamPlan;

const PASSWORD: &str = "Tr1cky-pa55word";

fn camcheck(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_camcheck"))
        .args(args)
        .output()
        .expect("run camcheck")
}

fn temp_dir(name: &str) -> PathBuf {
    // Inside target/tmp of this package, never the system temporary folder.
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("camcheck-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

#[test]
fn measures_two_cameras_side_by_side() {
    // C1: 4K, 25 fps, password protected, parameter sets in the SDP. Frame slots 10,
    // 20 and 21 are never sent; frame slot 30's packet is lost on the "network".
    let c1 = mock_rtsp::start(StreamPlan {
        frames: 25 * 5,
        drop: vec![10, 20, 21],
        lose_packet: vec![30],
        auth: Some(("admin".into(), PASSWORD.into())),
        ..Default::default()
    });
    // C2: 1280x720 at 25 fps, clean, parameter sets sent inside the stream only.
    let c2 = mock_rtsp::start(StreamPlan {
        width_mbs: 80,
        height_mbs: 45,
        frames: 25 * 5,
        gop: 10,
        sprop_in_sdp: false,
        ..Default::default()
    });

    let out_dir = temp_dir("two");
    let u1 = format!("C1={}", c1.url_with("admin", PASSWORD));
    let u2 = format!("C2={}", c2.url());
    let out = camcheck(&[
        "measure",
        "--url",
        &u1,
        "--url",
        &u2,
        "--duration",
        "2.5s",
        "--warmup",
        "0",
        "--out",
        out_dir.to_str().unwrap(),
        "--jsonl",
        "--frames-csv",
    ]);
    let stdout = text(&out.stdout);
    let stderr = text(&out.stderr);
    // Default limits: C1 fails on missing frames, C2 on resolution.
    assert_eq!(
        out.status.code(),
        Some(1),
        "stdout:\n{stdout}\nstderr:\n{stderr}"
    );

    let md = std::fs::read_to_string(out_dir.join("report.md")).unwrap();
    let json_text = std::fs::read_to_string(out_dir.join("report.json")).unwrap();
    let csv = std::fs::read_to_string(out_dir.join("frames-C1.csv")).unwrap();

    // The password must not appear anywhere.
    for (what, s) in [
        ("stdout", &stdout),
        ("stderr", &stderr),
        ("report.md", &md),
        ("report.json", &json_text),
        ("csv", &csv),
    ] {
        assert!(!s.contains(PASSWORD), "password leaked into {what}");
    }
    assert!(md.contains("rtsp://admin:REDACTED@127.0.0.1"));

    // One JSON line per camera on standard output.
    let lines: Vec<serde_json::Value> = stdout
        .lines()
        .map(|l| serde_json::from_str(l).expect("each stdout line is JSON"))
        .collect();
    assert_eq!(lines.len(), 2, "{stdout}");
    assert_eq!(lines[0]["type"], "camcheck_camera");
    assert_eq!(lines[0]["camera"], "C1");
    assert!(lines[0]["t"].as_str().unwrap().ends_with('Z'));

    let j: serde_json::Value = serde_json::from_str(&json_text).unwrap();
    assert_eq!(j["type"], "camcheck_run");
    assert_eq!(j["overall"], "FAIL");
    assert!(j["process"]["memory_mb_peak"].as_f64().unwrap_or(1.0) > 0.0);

    let cam1 = &j["cameras"][0];
    let a1 = &cam1["analysis"];
    assert_eq!(cam1["stream"]["codec"], "H.264");
    assert_eq!(cam1["stream"]["width"], 3840);
    assert_eq!(cam1["stream"]["height"], 2160);
    assert_eq!(cam1["stream"]["declared_fps_in_stream"], 25.0);
    assert_eq!(cam1["stream"]["declared_fps_in_description"], 25.0);
    assert_eq!(cam1["end"], "completed");
    let fps = a1["camera_fps"].as_f64().unwrap();
    assert!((fps - 25.0).abs() < 1e-6, "camera fps {fps}");
    // Slots 10, 20, 21 dropped and 30 lost: 4 missing frames in 3 gaps.
    assert_eq!(a1["missing"]["missing_frames"], 4, "{a1}");
    assert_eq!(a1["missing"]["gaps"], 3);
    assert_eq!(a1["missing"]["largest_gap_frames"], 2);
    assert_eq!(a1["lost_packets"], 1);
    assert_eq!(a1["timestamp_anomalies"], 0);
    // Camera timestamps are exact; local arrival roughly 40 ms apart.
    assert!(a1["camera_intervals_ms"]["p50"].as_f64().unwrap() - 40.0 < 1e-6);
    let arr = a1["arrival_intervals_ms"]["p50"].as_f64().unwrap();
    assert!((arr - 40.0).abs() < 10.0, "arrival median {arr}");
    let received = a1["frames_received"].as_u64().unwrap();
    assert!((50..=66).contains(&received), "received {received}");
    // Key frames every 25 slots.
    let ks = &a1["key_frames"]["spacing_seconds"]["mean"];
    assert!((ks.as_f64().unwrap() - 1.0).abs() < 1e-6, "{ks}");
    assert!(a1["data_rate"]["average_mbps"].as_f64().unwrap() > 0.05);
    let checks1: Vec<(String, bool)> = cam1["checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["name"].as_str().unwrap().to_string(),
                c["pass"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        checks1,
        [
            ("Resolution".to_string(), true),
            ("Frame rate".to_string(), true),
            ("Missing frames".to_string(), false),
            ("Ran to the end".to_string(), true)
        ]
    );

    let cam2 = &j["cameras"][1];
    assert_eq!(cam2["stream"]["width"], 1280, "{cam2}");
    assert_eq!(cam2["stream"]["height"], 720);
    assert_eq!(cam2["analysis"]["missing"]["missing_frames"], 0);
    assert_eq!(cam2["verdict"], "FAIL");
    assert_eq!(cam2["checks"][0]["pass"], false);
    let ks2 = cam2["analysis"]["key_frames"]["spacing_frames"]["mean"]
        .as_f64()
        .unwrap();
    assert!((ks2 - 10.0).abs() < 1e-6);

    // The report names both cameras in one side-by-side table.
    assert!(md.contains("| | C1 | C2 |"), "{md}");
    assert!(md.contains("**Overall result: FAIL**"));

    // CSV has a header and one row per received frame.
    assert_eq!(csv.lines().count() as u64, received + 1);

    let _ = c1.handle.join();
    let _ = c2.handle.join();
    // Set CAMCHECK_KEEP_TEST_OUTPUT=1 to look at a sample report under target/tmp.
    if std::env::var_os("CAMCHECK_KEEP_TEST_OUTPUT").is_none() {
        let _ = std::fs::remove_dir_all(&out_dir);
    }
}

#[test]
fn relaxed_limits_pass() {
    let cam = mock_rtsp::start(StreamPlan {
        width_mbs: 80,
        height_mbs: 45,
        frames: 25 * 4,
        ..Default::default()
    });
    let out_dir = temp_dir("pass");
    let url = cam.url();
    let out = camcheck(&[
        "measure",
        "--url",
        &url,
        "--duration",
        "1.5",
        "--warmup",
        "0.2",
        "--min-resolution",
        "1280x720",
        "--out",
        out_dir.to_str().unwrap(),
    ]);
    let stdout = text(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{stdout}\n{}",
        text(&out.stderr)
    );
    assert!(stdout.contains("cam1   PASS"), "{stdout}");
    assert!(stdout.contains("Overall: PASS"));
    let _ = cam.handle.join();
    let _ = std::fs::remove_dir_all(&out_dir);
}

#[test]
fn probe_reports_stream_facts() {
    let cam = mock_rtsp::start(StreamPlan {
        frames: 25 * 3,
        auth: Some(("admin".into(), PASSWORD.into())),
        ..Default::default()
    });
    let url = cam.url_with("admin", PASSWORD);
    let out = camcheck(&["probe", "--url", &url]);
    let stdout = text(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{stdout}\n{}",
        text(&out.stderr)
    );
    assert!(stdout.contains("cam1: H.264"), "{stdout}");
    assert!(stdout.contains("3840x2160"), "{stdout}");
    assert!(stdout.contains("stream says 25.00 fps"), "{stdout}");
    assert!(!stdout.contains(PASSWORD) && !text(&out.stderr).contains(PASSWORD));
    let _ = cam.handle.join();
}

#[test]
fn wrong_password_is_a_plain_failure_without_the_password() {
    let cam = mock_rtsp::start(StreamPlan {
        auth: Some(("admin".into(), "right-one".into())),
        ..Default::default()
    });
    let url = cam.url_with("admin", PASSWORD);
    let out = camcheck(&["probe", "--url", &url, "--connect-timeout", "5s"]);
    let all = text(&out.stdout) + &text(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{all}");
    assert!(all.contains("FAILED"), "{all}");
    assert!(!all.contains(PASSWORD), "{all}");
    assert!(!all.contains("panicked"), "{all}");
}

#[test]
fn unreachable_camera_still_gives_a_report() {
    // Find a free port, then close it so nothing is listening.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let out_dir = temp_dir("unreach");
    let url = format!("C3=rtsp://u:{PASSWORD}@127.0.0.1:{port}/x");
    let out = camcheck(&[
        "measure",
        "--url",
        &url,
        "--duration",
        "1",
        "--out",
        out_dir.to_str().unwrap(),
    ]);
    let all = text(&out.stdout) + &text(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{all}");
    assert!(
        !all.contains(PASSWORD) && !all.contains("panicked"),
        "{all}"
    );
    let md = std::fs::read_to_string(out_dir.join("report.md")).unwrap();
    assert!(md.contains("C3") && md.contains("FAIL"));
    assert!(!md.contains(PASSWORD));
    let _ = std::fs::remove_dir_all(&out_dir);
}

#[test]
fn bad_input_gives_plain_errors() {
    let cases: &[&[&str]] = &[
        &["measure", "--url", "rtsp://x/", "--duration", "ten"],
        &["measure", "--url", "http://admin:secret99@x/"],
        &["measure", "--url", "rtsp://x/", "--min-resolution", "4k"],
        &["measure", "--cameras", "/nonexistent/cameras.txt"],
        &["measure"],
        &["snapshot", "--url", "rtsp://x/"],
    ];
    for args in cases {
        let out = camcheck(args);
        let err = text(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {err}");
        assert!(
            !err.contains("panicked") && !err.contains("RUST_BACKTRACE"),
            "{args:?}: {err}"
        );
        assert!(!err.contains("secret99"), "{args:?}: {err}");
        assert!(err.contains("error"), "{args:?}: {err}");
    }
}

#[test]
fn help_is_available() {
    for args in [
        &["--help"][..],
        &["measure", "--help"],
        &["probe", "--help"],
        &["snapshot", "--help"],
    ] {
        let out = camcheck(args);
        assert_eq!(out.status.code(), Some(0));
        assert!(text(&out.stdout).len() > 200);
    }
}

#[test]
fn camera_list_file() {
    let cam = mock_rtsp::start(StreamPlan {
        frames: 25 * 3,
        ..Default::default()
    });
    let dir = temp_dir("list");
    std::fs::create_dir_all(&dir).unwrap();
    let list = dir.join("cameras.txt");
    std::fs::write(&list, format!("# bench\nC5 = \"{}\"\n", cam.url())).unwrap();
    let out = camcheck(&[
        "measure",
        "--cameras",
        list.to_str().unwrap(),
        "--duration",
        "1",
        "--warmup",
        "0",
        "--out",
        dir.join("r").to_str().unwrap(),
        "--jsonl",
    ]);
    let stdout = text(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{stdout}\n{}",
        text(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_str(stdout.lines().next().unwrap()).unwrap();
    assert_eq!(v["camera"], "C5");
    let _ = cam.handle.join();
    let _ = std::fs::remove_dir_all(&dir);
}
