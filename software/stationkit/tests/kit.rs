//! Tests for stationkit. No hardware, no network. Files are written only under
//! cargo's own temporary folder inside `target/`.

use stationkit::site::{self, Site};
use stationkit::*;

fn example() -> Site {
    site::parse(example::EXAMPLE, "example").expect("example parses")
}

fn with(edit: impl Fn(&str) -> String) -> Result<Site, String> {
    site::parse(&edit(example::EXAMPLE), "test.toml")
}

fn errors_of(edit: impl Fn(&str) -> String) -> Vec<String> {
    let s = with(edit).expect("still parses");
    site::validate(&s).errors
}

fn file<'a>(files: &'a [OutFile], path: &str) -> &'a [u8] {
    &files.iter().find(|f| f.path.to_str() == Some(path)).unwrap_or_else(|| panic!("{path} not generated")).bytes
}

fn text<'a>(files: &'a [OutFile], path: &str) -> &'a str {
    std::str::from_utf8(file(files, path)).expect("utf-8")
}

// ---------------------------------------------------------------- site file

#[test]
fn example_is_valid_with_expected_warnings() {
    let s = example();
    assert_eq!(s.cameras.len(), 5);
    assert_eq!(s.site.latitude, 39.95);
    assert_eq!(s.site.longitude, -75.16);
    assert_eq!(s.pointing.azimuth_deg, 0.0);
    assert_eq!(s.pointing.elevation_deg, 40.0);
    assert!(s.cameras.iter().take(4).all(|c| c.lens_mm == 8.0));
    assert!(s.cameras.iter().all(|c| c.address.starts_with("192.168.")));
    let f = site::validate(&s);
    assert!(f.errors.is_empty(), "{:?}", f.errors);
    let w = f.warnings.join("\n");
    assert!(w.contains("pulse_measured is false"));
    assert!(w.contains("readout_ms is not given"));
    assert!(w.contains("XX0001 is a placeholder"));
    assert!(w.contains("gamma_measured is false"));
}

#[test]
fn unknown_and_missing_fields_are_plain_errors_with_line() {
    let e = with(|t| t.replace("latitude = 39.95", "latitud = 39.95")).unwrap_err();
    assert!(e.contains("line 13"), "{e}");
    assert!(e.contains("latitud"), "{e}");
    let e = with(|t| t.replace("pulse_ms = 100 ", "")).unwrap_err();
    assert!(e.contains("pulse_ms"), "{e}");
    let e = with(|t| t.replace("fps = 25.0", "fps = \"fast\"")).unwrap_err();
    assert!(e.contains("line"), "{e}");
}

#[test]
fn validation_catches_each_kind_of_mistake() {
    let has = |errs: Vec<String>, needle: &str| assert!(errs.iter().any(|e| e.contains(needle)), "no {needle:?} in {errs:?}");
    has(errors_of(|t| t.replace("latitude = 39.95", "latitude = 139.95")), "latitude");
    has(errors_of(|t| t.replace("elevation_deg = 40", "elevation_deg = 95")), "elevation_deg");
    has(errors_of(|t| t.replace("codec = \"H.264\"", "codec = \"H.265\"")), "H.264");
    has(errors_of(|t| t.replacen("stream_path = \"/stream1\"", "stream_path = \"/user=admin&password=x\"", 1)), "password");
    has(errors_of(|t| t.replacen("stream_path = \"/stream1\"", "stream_path = \"/a;b\"", 1)), "';'");
    has(errors_of(|t| t.replacen("stream_path = \"/stream1\"", "stream_path = \"stream1\"", 1)), "must start with /");
    has(errors_of(|t| t.replace("station_code = \"XX0002\"", "station_code = \"XX0001\"")), "used twice");
    has(errors_of(|t| t.replace("station_code = \"XX0002\"", "station_code = \"us12\"")), "two capital letters");
    has(errors_of(|t| t.replace("address = \"192.168.10.12\"", "address = \"10.0.0.12\"")), "outside the subnet");
    has(errors_of(|t| t.replace("address = \"192.168.10.12\"", "address = \"192.168.10.11\"")), "already used");
    has(errors_of(|t| t.replace("address = \"192.168.10.12\"", "address = \"rtsp://x\"")), "not an address");
    has(errors_of(|t| t.replacen("timing_glow = { left = 3440", "timing_glow = { left = 5000", 1)), "outside");
    has(errors_of(|t| t.replacen("timing_patch = { left = 3780, top = 10", "timing_patch = { left = 3000, top = 10", 1)), "inside timing_glow");
    has(errors_of(|t| t.replace("points = [[0, 2160], [0, 1950], [1800, 2040], [3840, 1980], [3840, 2160]]", "points = [[0, 0], [10, 10]]")), "at least 3");
    has(errors_of(|t| t.replace("exposure_ms = 40 ", "exposure_ms = 50 ")), "longer than one frame");
    has(errors_of(|t| t.replace("pulse_ms = 100 ", "pulse_ms = 50 ")), "shorter than one frame plus the exposure");
    has(errors_of(|t| t.replacen("gamma = 1.0 ", "gamma = 9 ", 1)), "gamma");
    has(errors_of(|t| t.replace("protocol = \"udp\"", "protocol = \"http\"")), "protocol");
}

#[test]
fn pulse_rule_warns_on_whole_frames() {
    let s = with(|t| t.replace("pulse_ms = 100 ", "pulse_ms = 120 ")).unwrap();
    let f = site::validate(&s);
    assert!(f.errors.is_empty());
    assert!(f.warnings.iter().any(|w| w.contains("3.00 frame periods")), "{:?}", f.warnings);
}

// ---------------------------------------------------------------- RMS settings

/// Read a fragment the way RMS does: sections, `key: value`, value cut at the first ';'.
fn rms_parse(t: &str) -> Vec<(String, String, String)> {
    let mut section = String::new();
    let mut out = Vec::new();
    for line in t.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with(';') || l.starts_with('#') {
            continue;
        }
        let clean = l.split(';').next().unwrap().trim();
        if clean.starts_with('[') {
            section = clean.trim_matches(['[', ']']).to_string();
            continue;
        }
        let (k, v) = clean.split_once(':').expect("key: value");
        out.push((section.clone(), k.trim().to_string(), v.trim().to_string()));
    }
    out
}

#[test]
fn settings_fragment_has_every_needed_line_once_with_a_reason() {
    let s = example();
    let files = generate(&s, "site.toml");
    let t = text(&files, "rms/C1/settings.config");
    // every line is a comment or carries one
    for line in t.lines().filter(|l| !l.trim().is_empty()) {
        assert!(line.contains("; "), "line without a reason: {line}");
    }
    let kv = rms_parse(t);
    let get = |sec: &str, key: &str| {
        let m: Vec<_> = kv.iter().filter(|(s, k, _)| s == sec && k == key).collect();
        assert_eq!(m.len(), 1, "{sec}/{key} should appear exactly once");
        m[0].2.clone()
    };
    assert_eq!(get("System", "stationID"), "XX0001");
    assert_eq!(get("System", "latitude"), "39.950000");
    assert_eq!(get("System", "longitude"), "-75.160000");
    assert_eq!(get("System", "elevation"), "12");
    assert_eq!(get("System", "reboot_after_processing"), "false");
    assert_eq!(get("Capture", "width"), "3840");
    assert_eq!(get("Capture", "height"), "2160");
    assert_eq!(get("Capture", "fps"), "25.0");
    assert_eq!(get("Capture", "device"), "rtsp://admin:CAMERA_PASSWORD@192.168.10.11:554/stream1");
    assert_eq!(get("Capture", "media_backend"), "gst");
    assert_eq!(get("Capture", "protocol"), "udp");
    assert_eq!(get("Capture", "raw_video_save"), "true");
    assert_eq!(get("Capture", "save_frame_times"), "true");
    assert_eq!(get("Capture", "camera_latency"), "0.05");
    assert_eq!(get("Capture", "camera_buffer"), "1");
    assert_eq!(get("Capture", "deinterlace_order"), "-1");
    assert_eq!(get("Capture", "rolling_shutter_readout"), "0");
    assert_eq!(get("Capture", "frame_time_offset"), "0");
    assert_eq!(get("Capture", "gamma"), "1.00");
    assert_eq!(get("Capture", "data_dir"), "~/RMS_data/XX0001");
    assert_eq!(get("Capture", "extra_space_gb"), "100");
    assert_eq!(get("Capture", "capture_wait_seconds"), "0");
    assert_eq!(get("Capture", "fov_w"), "51.3");
    assert_eq!(get("Capture", "fov_h"), "30.2");
    assert_eq!(get("Upload", "upload_enabled"), "false");
    assert_eq!(get("Calibration", "mask_download_permissive"), "false");
    // staggered starts
    let c3 = rms_parse(text(&files, "rms/C3/settings.config"));
    assert!(c3.iter().any(|(_, k, v)| k == "capture_wait_seconds" && v == "30"));
}

#[test]
fn readout_and_real_station_code_flow_through() {
    let s = with(|t| t.replace("# readout_ms = 30 ", "readout_ms = 31.5 ").replace("XX0001", "US00A1")).unwrap();
    let files = generate(&s, "site.toml");
    let kv = rms_parse(text(&files, "rms/C1/settings.config"));
    assert!(kv.iter().any(|(_, k, v)| k == "rolling_shutter_readout" && v == "0.0315"));
    assert!(kv.iter().any(|(_, k, v)| k == "upload_enabled" && v == "true"));
    assert!(kv.iter().any(|(_, k, v)| k == "stationID" && v == "US00A1"));
    assert!(text(&files, "commands.md").contains("--readout-ms 31.5"));
}

#[test]
fn no_password_is_ever_written() {
    let s = example();
    let files = generate(&s, "site.toml");
    for f in &files {
        if let Ok(t) = std::str::from_utf8(&f.bytes) {
            for (k, line) in t.lines().enumerate() {
                if let Some(at) = line.find("://") {
                    let rest = &line[at + 3..];
                    if let Some(i) = rest.find('@') {
                        let userinfo = &rest[..i];
                        assert!(
                            userinfo.ends_with(":CAMERA_PASSWORD") || userinfo.ends_with("USER:PASSWORD"),
                            "{}:{} has credentials: {line}",
                            f.path.display(),
                            k + 1
                        );
                    }
                }
            }
        }
    }
    assert!(text(&files, "cameras.txt").lines().filter(|l| !l.starts_with('#')).all(|l| !l.contains('@')));
}

// ---------------------------------------------------------------- mask image

/// First 54 bytes of the mask.bmp shipped with RMS prerelease b680dd84 (1280 x 720), read with xxd.
const RMS_SHIPPED_HEADER: [u8; 54] = [
    0x42, 0x4d, 0x36, 0x14, 0x0e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x36, 0x04, 0x00, 0x00, 0x28, 0x00, 0x00, 0x00,
    0x00, 0x05, 0x00, 0x00, 0xd0, 0x02, 0x00, 0x00, 0x01, 0x00, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10,
    0x0e, 0x00, 0xc3, 0x0e, 0x00, 0x00, 0xc3, 0x0e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

#[test]
fn bmp_header_matches_the_mask_shipped_with_rms() {
    let b = mask::Mask::new(1280, 720).to_bmp();
    assert_eq!(&b[..54], &RMS_SHIPPED_HEADER[..]);
    assert_eq!(b.len(), 922_678); // same size as RMS's own mask.bmp
}

#[test]
fn camera_mask_bytes_are_exactly_what_rms_expects() {
    let s = example();
    let files = generate(&s, "site.toml");
    let b = file(&files, "rms/C1/mask.bmp");
    let info = mask::read_bmp_header(b).unwrap();
    assert_eq!(&b[0..2], b"BM");
    assert_eq!(info.width, 3840);
    assert_eq!(info.height, 2160); // positive: rows stored bottom-up
    assert_eq!(info.bits, 8);
    assert_eq!(info.compression, 0);
    assert_eq!(info.data_offset, 1078);
    assert_eq!(info.file_size as usize, b.len());
    assert_eq!(b.len(), 1078 + 3840 * 2160);
    // grey palette: entry i is (i, i, i)
    for i in [0usize, 1, 128, 255] {
        assert_eq!(&b[54 + 4 * i..58 + 4 * i], &[i as u8, i as u8, i as u8, 0]);
    }
    // only black and white
    assert!(b[1078..].iter().all(|&v| v == 0 || v == 255));
    let px = |x, y| mask::bmp_pixel(b, x, y).unwrap();
    // timing glow 3440..3840 x 0..300 is black, just outside it is white
    assert_eq!(px(3440, 0), 0);
    assert_eq!(px(3839, 299), 0);
    assert_eq!(px(3439, 0), 255);
    assert_eq!(px(3440, 300), 255);
    // background patch 3340..3380 x 10..50 black too
    assert_eq!(px(3340, 10), 0);
    assert_eq!(px(3379, 49), 0);
    assert_eq!(px(3380, 49), 255);
    // sky is white; the bottom-left pixel is stored first in the file
    assert_eq!(px(1920, 1080), 255);
    assert_eq!(b[1078], 255);
    // the whole count: glow 400*300 + background 40*40 (the timing patch lies inside the glow)
    let black = b[1078..].iter().filter(|&&v| v == 0).count();
    assert_eq!(black, 400 * 300 + 40 * 40);
}

#[test]
fn rectangles_and_polygons_are_rasterised_exactly() {
    let mut m = mask::Mask::new(10, 6);
    m.rect(&site::Rect { left: 8, top: -2, width: 5, height: 4 }); // clipped: x 8..10, y 0..2
    assert_eq!(m.ignored(), 4);
    let mut m = mask::Mask::new(10, 6);
    m.polygon(&[[2.0, 1.0], [6.0, 1.0], [6.0, 4.0], [2.0, 4.0]]); // pixel-edge square: 4 x 3
    assert_eq!(m.ignored(), 12);
    assert_eq!(m.get(2, 1), 0);
    assert_eq!(m.get(5, 3), 0);
    assert_eq!(m.get(6, 3), 255);
    assert_eq!(m.get(2, 4), 255);
    // right triangle with legs 6: pixel centres strictly inside the lower-left half
    let mut m = mask::Mask::new(10, 10);
    m.polygon(&[[0.0, 0.0], [0.0, 6.0], [6.0, 6.0]]);
    // row y has centre y+0.5 and the edge there is at x = y+0.5; pixel x is inside when its
    // centre x+0.5 < y+0.5, so pixels 0..y-1: 0+1+2+3+4+5 = 15 (centres on the edge stay white)
    assert_eq!(m.ignored(), 15);
    // a polygon in the example: C3's roof edge masks the bottom corners, not the middle
    let s = example();
    let c3 = s.cameras.iter().find(|c| c.name == "C3").unwrap();
    let m = mask::camera_mask(c3, 3840, 2160);
    assert_eq!(m.get(0, 2159), 0);
    assert_eq!(m.get(1800, 2050), 0);
    assert_eq!(m.get(1800, 2030), 255);
    assert_eq!(m.get(1920, 1000), 255);
}

// ---------------------------------------------------------------- estimates

#[test]
fn night_length_matches_hand_worked_values() {
    // cos H = (sin h0 - sin phi sin d) / (cos phi cos d), worked by hand for phi = 39.95,
    // h0 = -5 deg 26 min: winter solstice (d = -23.44) H = 76.78 deg, night 13.76 h;
    // summer solstice H = 119.86 deg, night 8.02 h; equinox H = 97.10 deg, night 11.05 h.
    let h0 = sun::RMS_CAPTURE_ALTITUDE;
    assert!((sun::hours_below(39.95, -23.44, h0) - 13.76).abs() < 0.01);
    assert!((sun::hours_below(39.95, 23.44, h0) - 8.02).abs() < 0.01);
    assert!((sun::hours_below(39.95, 0.0, h0) - 11.05).abs() < 0.01);
    // polar night and midnight sun
    assert_eq!(sun::hours_below(80.0, -23.0, h0), 24.0);
    assert_eq!(sun::hours_below(80.0, 23.0, h0), 0.0);
    assert_eq!(sun::hours_below(-80.0, 23.0, h0), 24.0);
    // the year: extremes near the solstices, declination model within 0.1 degree
    assert!((sun::declination_deg(172, 365) - 23.44).abs() < 0.1);
    assert!((sun::declination_deg(355, 365) + 23.44).abs() < 0.1);
    let y = sun::year(39.95);
    assert_eq!(y.len(), 365);
    let sum = sun::summarise(&y);
    assert!((sum.max_hours - 13.76).abs() < 0.05, "{}", sum.max_hours);
    assert!((sum.min_hours - 8.02).abs() < 0.05, "{}", sum.min_hours);
    assert!(sum.mean_hours > 10.6 && sum.mean_hours < 11.2, "{}", sum.mean_hours);
}

fn inputs(night: Vec<f64>) -> resources::Inputs {
    resources::Inputs {
        width: 3840.0,
        height: 2160.0,
        fps: 25.0,
        cameras: 5.0,
        bitrate_mbps: 16.0,
        queue: 100.0,
        jpeg_mb: 1.5,
        overhead_gb: 1.5,
        night_hours: night,
    }
}

#[test]
fn memory_matches_hand_worked_numbers() {
    let e = resources::estimate(&inputs(vec![10.0]));
    // 256*3840*2160 = 2,123,366,400 = 4050 * 512 KiB exactly, so RMS pads by one pixel:
    // 2 * 256 * 2161 * 3841 = 4,249,805,312 bytes
    assert_eq!(e.pad, 1.0);
    assert_eq!(e.frame_buffers_bytes, 4_249_805_312.0);
    // 100 frames * 8,294,400 pixels * (1.5 + 1 + 1) bytes = 2,903,040,000
    assert_eq!(e.queues_worst_bytes, 2_903_040_000.0);
    // 5 * (4.2498 + 1.5) GB + 4 GB = 32.749 GB; worst + 5 * 2.903 = 47.264 GB -> 48 GB
    assert!((e.total_steady_bytes / 1e9 - 32.749).abs() < 0.001);
    assert!((e.total_worst_bytes / 1e9 - 47.264).abs() < 0.001);
    assert_eq!(e.ram_recommended_gb, 48);
    // 1280 x 720: 256*921600 = 450 * 512 KiB, also padded
    let mut i = inputs(vec![10.0]);
    i.width = 1920.0;
    i.height = 1080.0; // 256*2073600 = 1012.5 * 512 KiB: no padding
    assert_eq!(resources::estimate(&i).pad, 0.0);
}

#[test]
fn files_and_storage_match_hand_worked_numbers() {
    let e = resources::estimate(&inputs(vec![10.0, 10.0]));
    // 3600 * 25 / 256 = 351.5625 FF files an hour, 4 * 8,294,400 = 33,177,600 bytes each
    assert_eq!(e.ff_files_per_hour, 351.5625);
    assert_eq!(e.ff_bytes_each, 33_177_600.0);
    assert_eq!(e.ft_bytes_each, 3076.0);
    // 16 Mbit/s = 2 MB/s = 7.2 GB an hour in 120 files; JPEG 720 an hour * 1.5 MB = 1.08 GB
    assert_eq!(e.video_bytes_per_hour, 7.2e9);
    assert_eq!(e.video_files_per_hour, 120.0);
    assert_eq!(e.jpeg_bytes_per_hour, 1.08e9);
    // 11.664e9 + 351.5625*3076 + 7.2e9 + 1.08e9 = 19,945,081,406.25
    assert!((e.bytes_per_camera_hour - 19_945_081_406.25).abs() < 1.0);
    assert_eq!(e.files_per_camera_hour, 351.5625 * 2.0 + 120.0 + 720.0);
    // longest night 10 h, 5 cameras: kept = 5*(8*116.64e9 + 8*10,814,062.5 + 2*72e9 + 4*10.8e9)
    let kept = 5.0 * (8.0 * 116.64e9 + 8.0 * 10_814_062.5 + 2.0 * 72e9 + 4.0 * 10.8e9);
    assert!((e.kept_bytes_default - kept).abs() < 1.0);
    assert_eq!(e.extra_space_bytes, 100e9);
    assert!((e.drive_needed_bytes - (kept + 100e9) * 1.25).abs() < 1.0); // 7.1276 TB
    assert_eq!(e.drive_recommended_tb, 8);
    // two nights of 10 h a year: 20 h * 5 cameras * 19.945 GB
    assert!((e.written_per_year_bytes - 20.0 * 5.0 * 19_945_081_406.25).abs() < 10.0);
}

#[test]
fn resources_report_states_assumptions_and_darkness() {
    let s = example();
    let files = generate(&s, "site.toml");
    let r = text(&files, "resources.md");
    for needle in ["Assumptions", "13.8 h on the longest night", "8.0 h on the shortest", "48 GB", "Assumed bit rate", "per_camera_overhead_gb", "Drive wear per year", "TBW"] {
        assert!(r.contains(needle), "resources.md lacks {needle:?}");
    }
    let csv = text(&files, "darkness.csv");
    assert_eq!(csv.lines().count(), 366);
    assert!(csv.starts_with("month,day,day_of_year,rms_capture_hours,astronomical_darkness_hours\n"));
}

// ---------------------------------------------------------------- geometry

#[test]
fn camera_pointing_turns_then_tilts() {
    let (az, el) = geom::camera_pointing(0.0, 40.0, 0.0, 0.0);
    assert!(az.abs() < 1e-9 && (el - 40.0).abs() < 1e-9);
    let (az, el) = geom::camera_pointing(0.0, 0.0, 90.0, 0.0);
    assert!((az - 90.0).abs() < 1e-9 && el.abs() < 1e-9);
    let (az, el) = geom::camera_pointing(180.0, 0.0, 0.0, 30.0);
    assert!((az - 180.0).abs() < 1e-9 && (el - 30.0).abs() < 1e-9);
    // C1 and C2 mirror each other about north
    let (a1, e1) = geom::camera_pointing(0.0, 40.0, -23.3, 12.1);
    let (a2, e2) = geom::camera_pointing(0.0, 40.0, 23.3, 12.1);
    assert!((a1 + a2 - 360.0).abs() < 1e-9 && (e1 - e2).abs() < 1e-9);
    let (w, h) = geom::fov_deg(3840, 2160, 2.0, 8.0);
    assert!((w - 51.282).abs() < 0.001 && (h - 30.219).abs() < 0.001);
}

// ---------------------------------------------------------------- tools and time

#[test]
fn camera_list_is_in_camchecks_format() {
    let s = example();
    let files = generate(&s, "site.toml");
    let t = text(&files, "cameras.txt");
    let lines: Vec<&str> = t.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), 5);
    assert_eq!(lines[0], "C1 = rtsp://192.168.10.11:554/stream1");
    for l in lines {
        let (name, addr) = l.split_once(" = ").unwrap();
        assert!(name.len() <= 16 && name.chars().all(|c| c.is_ascii_alphanumeric()));
        assert!(addr.starts_with("rtsp://"));
    }
}

#[test]
fn commands_use_the_tools_real_option_names() {
    let s = example();
    let files = generate(&s, "site.toml");
    let t = text(&files, "commands.md");
    for needle in [
        "camcheck probe   --url C1=rtsp://192.168.10.11:554/stream1 --user admin --password \"$CAM_PASS\"",
        "camcheck measure --cameras cameras.txt --user admin --password \"$CAM_PASS\" --duration 10m --out bench-all --frames-csv",
        "--transport udp",
        "timelight extract --raw - --width 3840 --height 2160 --patch 3780,10,40,40 --background 3340,10,40,40 --timestamps stamps-C1.csv --out series-C1.csv",
        "timelight estimate series-C1.csv --camera C1 --fps 25 --exposure-ms 40 --gamma 1 --rows 2160 --patch-row 30 --reference-row 0 --record offsets.jsonl",
        "stationkit stamps --video \"$V\" --pts pts.txt --times ~/RMS_data/XX0001/TimeFiles --fps 25 --out stamps-C1.csv",
    ] {
        assert!(t.contains(needle), "commands.md lacks {needle}");
    }
    // pulse not measured: no --pulse-ms yet
    assert!(t.lines().filter(|l| l.starts_with("timelight estimate")).all(|l| !l.contains("--pulse-ms")));
    let s = with(|t| t.replace("pulse_measured = false", "pulse_measured = true")).unwrap();
    assert!(tools::commands_md(&s).contains("--pulse-ms 100 --record"));
    // a camera with gamma 0.45 (RMS convention) is 2.222 for timelight
    let s = with(|t| t.replacen("gamma = 1.0 ", "gamma = 0.45 ", 1)).unwrap();
    assert!(tools::timelight_estimate_args(&s, &s.cameras[0]).contains("--gamma 2.222"));
}

fn commented_settings(t: &str) -> Vec<String> {
    // every setting line must have a comment on the line directly above it
    let lines: Vec<&str> = t.lines().collect();
    let mut settings = Vec::new();
    for (k, l) in lines.iter().enumerate() {
        if l.trim().is_empty() || l.starts_with('#') {
            continue;
        }
        assert!(k > 0 && lines[k - 1].starts_with('#'), "setting without a comment above it: {l}");
        settings.push(l.to_string());
    }
    settings
}

#[test]
fn time_service_files_are_complete_and_commented() {
    let s = example();
    let files = generate(&s, "site.toml");
    let hub = commented_settings(text(&files, "time/hub/chrony.conf"));
    assert!(hub.iter().any(|l| l.starts_with("refclock SHM 0 refid NMEA") && l.contains("noselect")));
    assert!(hub.iter().any(|l| l == "refclock PPS /dev/pps0 refid PPS lock NMEA prefer"));
    assert!(hub.iter().any(|l| l == "allow 192.168.10.0/24"));
    assert!(!hub.iter().any(|l| l.starts_with("pool") || l.starts_with("server")));
    let base = commented_settings(text(&files, "time/base/chrony.conf"));
    let servers: Vec<_> = base.iter().filter(|l| l.starts_with("server") || l.starts_with("pool") || l.starts_with("peer")).collect();
    assert_eq!(servers, vec!["server 192.168.10.2 iburst minpoll 4 maxpoll 4 prefer"]);
    assert!(!base.iter().any(|l| l.starts_with("allow")));
    let cfg = commented_settings(text(&files, "time/hub/config.txt.add"));
    assert_eq!(cfg, vec!["dtparam=uart0=on", "dtoverlay=pps-gpio,gpiopin=18"]);
    let gpsd = commented_settings(text(&files, "time/hub/gpsd"));
    assert!(gpsd.contains(&"DEVICES=\"/dev/ttyAMA0 /dev/pps0\"".to_string()));
    let p = text(&files, "time/test-procedure.md");
    for needle in ["ppstest /dev/pps0", "chronyc sources -v", "chronyc tracking", "#* PPS", "^* 192.168.10.2", "Good:"] {
        assert!(p.contains(needle), "test procedure lacks {needle}");
    }
}

#[test]
fn day_one_checklist_runs_bench_to_overnight_and_is_all_unverified() {
    let s = example();
    let st = checklist::steps(&s, "site.toml");
    assert!(st.len() >= 10);
    assert!(st.iter().all(|x| !x.verified && !x.tool.is_empty() && !x.commands.is_empty() && !x.expect.is_empty()));
    assert!(st.iter().position(|x| x.title.contains("ONE camera")).unwrap() < st.iter().position(|x| x.title.contains("overnight")).unwrap());
    let md = checklist::markdown(&s, "site.toml");
    assert_eq!(md.matches("— UNVERIFIED").count(), st.len());
    assert!(md.contains("5 stations running overnight"));
}

// ---------------------------------------------------------------- stamps (FT files)

fn ft_bytes(entries: &[(u32, f64)]) -> Vec<u8> {
    let mut b = (entries.len() as u32).to_le_bytes().to_vec();
    for (c, t) in entries {
        b.extend_from_slice(&c.to_le_bytes());
        b.extend_from_slice(&t.to_le_bytes());
    }
    b
}

#[test]
fn ft_files_and_names_are_read_like_rms() {
    // 2026-11-27 03:14:15 UTC = 1795749255 (worked with a calendar)
    assert_eq!(stamps::ft_name_time("FT_XX0001_20261127_031415.bin"), Some(1_795_749_255.0));
    assert_eq!(stamps::video_name_time("XX0001_20261127_031415_926000_video.mkv"), Some(1_795_749_255.926));
    assert_eq!(stamps::video_name_time("XX0001_20261127_031415_video.mkv"), None);
    assert_eq!(stamps::ft_name_time("FT_US_X_20261327_031415.bin"), None);
    let b = ft_bytes(&[(0, 100.0), (1, 100.04)]);
    assert_eq!(b.len(), 4 + 2 * 12);
    assert_eq!(stamps::parse_ft(&b, "x").unwrap(), vec![(0, 100.0), (1, 100.04)]);
    assert!(stamps::parse_ft(&b[..20], "x").unwrap_err().contains("not an FT file"));
}

#[test]
fn video_frames_snap_to_ft_entries_within_half_a_frame() {
    let start = 1000.0;
    // FT entries every 40 ms, but frame 3 was dropped by RMS's processing
    let ft: Vec<(u32, f64)> = (0..10u32).filter(|&k| k != 3).map(|k| (k, start + 0.003 + 0.04 * k as f64)).collect();
    let pts: Vec<f64> = (0..10).map(|k| 5.0 + 0.04 * k as f64).collect(); // video starts at a non-zero pts
    let r = stamps::snap(start, &pts, &ft, 25.0);
    assert_eq!((r.frames, r.snapped, r.not_snapped), (10, 9, 1));
    let rows: Vec<&str> = r.csv.lines().collect();
    assert_eq!(rows[0], "t,snapped");
    assert_eq!(rows[1], "1000.003000,1");
    assert_eq!(rows[4], "1000.120000,0");
    assert_eq!(rows[5], "1000.163000,1");
}

#[test]
fn stamps_end_to_end_from_folders() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("stamps_e2e");
    let _ = std::fs::remove_dir_all(&dir);
    let times = dir.join("TimeFiles/2026/20261127-331/20261127-331_03");
    std::fs::create_dir_all(&times).unwrap();
    let t0 = 1_795_749_255.0;
    let entries: Vec<(u32, f64)> = (0..256u32).map(|k| (k, t0 + 0.04 * k as f64)).collect();
    std::fs::write(times.join("FT_XX0001_20261127_031415.bin"), ft_bytes(&entries)).unwrap();
    std::fs::write(times.join("FT_XX0001_20260101_000000.bin"), ft_bytes(&[(0, 1.0)])).unwrap(); // other day, ignored
    let pts = dir.join("pts.txt");
    std::fs::write(&pts, (0..50).map(|k| format!("{:.6}\n", 0.04 * k as f64)).collect::<String>()).unwrap();
    let r = stamps::run("XX0001_20261127_031416_000000_video.mkv", &pts, &dir.join("TimeFiles"), 25.0).unwrap();
    assert_eq!((r.frames, r.snapped), (50, 50));
    assert!(r.csv.lines().nth(1).unwrap().starts_with("1795749256.000000"));
    let e = stamps::run("not_a_video.mkv", &pts, &dir, 25.0).unwrap_err();
    assert!(e.contains("not an RMS raw video name"));
}

// ---------------------------------------------------------------- the program itself

fn run(args: &[&str], cwd: &std::path::Path) -> (i32, String) {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_stationkit")).args(args).current_dir(cwd).output().unwrap();
    let all = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(!all.contains("panicked"), "{all}");
    (out.status.code().unwrap_or(-1), all)
}

#[test]
fn command_line_end_to_end() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli_e2e");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let (code, out) = run(&["--help"], &dir);
    assert_eq!(code, 0);
    assert!(out.contains("site file") && out.contains("stationkit build site.toml"));

    assert_eq!(run(&["example", "--out", "site.toml"], &dir).0, 0);
    let (code, out) = run(&["example", "--out", "site.toml"], &dir);
    assert_eq!(code, 2);
    assert!(out.contains("already exists"));

    let (code, out) = run(&["check", "site.toml"], &dir);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("No errors."));

    let (code, out) = run(&["build", "site.toml", "--out", "kit"], &dir);
    assert_eq!(code, 0, "{out}");
    assert!(dir.join("kit/rms/C5/mask.bmp").exists());
    assert!(dir.join("kit/time/test-procedure.md").exists());
    // building again into the same kit folder is allowed
    assert_eq!(run(&["build", "site.toml", "--out", "kit"], &dir).0, 0);
    // but not into a folder with someone else's files
    std::fs::create_dir_all(dir.join("theirs")).unwrap();
    std::fs::write(dir.join("theirs/notes.txt"), "keep me").unwrap();
    let (code, out) = run(&["build", "site.toml", "--out", "theirs"], &dir);
    assert_eq!(code, 2);
    assert!(out.contains("not made by stationkit"));

    std::fs::write(dir.join("bad.toml"), example::EXAMPLE.replace("codec = \"H.264\"", "codec = \"H.265\"")).unwrap();
    let (code, out) = run(&["check", "bad.toml"], &dir);
    assert_eq!(code, 1);
    assert!(out.contains("H.264"));
    let (code, out) = run(&["build", "bad.toml", "--out", "kit2"], &dir);
    assert_eq!(code, 1);
    assert!(out.contains("Nothing was written"));
    assert!(!dir.join("kit2").exists());

    std::fs::write(dir.join("broken.toml"), "this is = = not toml").unwrap();
    let (code, out) = run(&["check", "broken.toml"], &dir);
    assert_eq!(code, 1);
    assert!(out.contains("line 1"), "{out}");
    let (code, out) = run(&["check", "missing.toml"], &dir);
    assert_eq!(code, 1);
    assert!(out.contains("cannot read the site file"));
}
