//! End-to-end checks of the command-line tool. No hardware, no network.
//! Output files go only into this package's own target folder.

use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_skyplan"))
}

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("cli-test").join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run_ok(args: &[&str]) -> String {
    let out = bin().args(args).output().expect("runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{args:?} failed: {err}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn run_err(args: &[&str]) -> String {
    let out = bin().args(args).output().expect("runs");
    assert!(!out.status.success(), "{args:?} should fail");
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!err.contains("panicked"), "{args:?} panicked: {err}");
    err
}

#[test]
fn help_is_plain() {
    let h = run_ok(&["--help"]);
    for cmd in ["layout", "compare", "footprint", "overlap", "windows", "nose", "chart", "stl-info"] {
        assert!(h.contains(cmd), "{cmd} missing from help");
    }
    let h = run_ok(&["layout", "--help"]);
    assert!(h.contains("--lenses") && h.contains("block"));
}

#[test]
fn bad_input_gives_a_sentence_not_a_crash() {
    let e = run_err(&["layout", "--lenses", "banana"]);
    assert!(e.contains("could not read the lens"));
    let e = run_err(&["layout", "--arrangement", "hexagon"]);
    assert!(e.contains("unknown arrangement"));
    let e = run_err(&["layout", "--lenses", "4x16/1.6", "--overlap", "40"]);
    assert!(e.contains("too large"));
    let e = run_err(&["overlap", "--stations", "/nonexistent/skyplan/folder"]);
    assert!(e.contains("cannot open the folder"));
    let e = run_err(&["footprint", "--az", "10", "--el", "120"]);
    assert!(e.contains("elevation"));
    let e = run_err(&["footprint", "--az", "10", "--lat", "95"]);
    assert!(e.contains("latitude"));
    let e = run_err(&["nose", "--lenses", "4x8/1.6", "--arrangement", "row", "--out", "/nonexistent/x.scad"]);
    assert!(e.contains("nose shape") || e.contains("cannot"));
    let e = run_err(&["nose", "--window", "porthole"]);
    assert!(e.contains("unknown window"));
    let e = run_err(&["nose", "--lens-body", "custom:10,40,7,36,24"]);
    assert!(e.contains("lens diameter"));
    let e = run_err(&["nose", "--extras", "X=window"]);
    assert!(e.contains("diameter"));
    let e = run_err(&["stl-info", "/nonexistent/skyplan/x.stl"]);
    assert!(e.contains("cannot read"));
}

#[test]
fn decided_case_is_the_default() {
    let out = run_ok(&["layout"]);
    assert!(out.contains("4 x 8.5 mm f/1.5") && out.contains("6.00 degrees"), "{out}");
    assert!(out.contains("-21.82") && out.contains("11.26"));
    let d = scratch("defaults");
    let svg = d.join("chart.svg");
    let s = run_ok(&["chart", "--out", svg.to_str().unwrap()]);
    assert!(s.contains("Wrote"));
    assert!(std::fs::read_to_string(&svg).unwrap().contains("azimuth 0, elevation 40"));
}

#[test]
fn every_command_writes_its_files() {
    let d = scratch("all");
    let ds = d.to_str().unwrap();
    let out = run_ok(&["layout", "--lenses", "2x8/1.6,2x16/1.6"]);
    assert!(out.contains("C4") && out.contains("16 mm f/1.6"));
    run_ok(&["compare", "--out-dir", ds]);
    assert!(d.join("compare.md").exists() && d.join("compare.csv").exists());
    run_ok(&["footprint", "--out-dir", ds]);
    for f in ["footprint-100km.geojson", "footprint-100km.kml", "footprint-70km.geojson", "footprint-70km.kml"] {
        assert!(d.join(f).exists(), "{f}");
    }
    let w = run_ok(&["windows", "--lenses", "6,8,16"]);
    assert!(w.contains("| 16 mm |"));
    let scad = d.join("nose.scad");
    let rep = d.join("nose.md");
    let out = run_ok(&["nose", "--volume-step", "3", "--out", scad.to_str().unwrap(), "--report", rep.to_str().unwrap()]);
    assert!(out.contains("PASS") && !out.contains("FAIL"), "{out}");
    let text = std::fs::read_to_string(&scad).unwrap();
    assert!(text.contains("CUT 1\"-32 UN-2B HERE") && text.contains("module nose()"));
    assert!(rep.exists());
    let fit = d.join("fit.scad");
    run_ok(&["nose", "--fit-check", "--extras", "none", "--volume-step", "3", "--out", fit.to_str().unwrap()]);
    assert!(std::fs::read_to_string(&fit).unwrap().contains("FIT-CHECK"));
    // A tiny closed STL (a tetrahedron) passes stl-info; a broken one fails.
    let stl = d.join("t.stl");
    let tet = "solid t\nfacet normal 0 0 0\nouter loop\nvertex 0 0 0\nvertex 0 1 0\nvertex 1 0 0\nendloop\nendfacet\nfacet normal 0 0 0\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 0 1\nendloop\nendfacet\nfacet normal 0 0 0\nouter loop\nvertex 0 0 0\nvertex 0 0 1\nvertex 0 1 0\nendloop\nendfacet\nfacet normal 0 0 0\nouter loop\nvertex 1 0 0\nvertex 0 1 0\nvertex 0 0 1\nendloop\nendfacet\nendsolid t\n";
    std::fs::write(&stl, tet).unwrap();
    assert!(run_ok(&["stl-info", stl.to_str().unwrap()]).contains("ONE CLOSED SOLID"));
    let broken: String = tet.lines().take(16).map(|l| format!("{l}\n")).collect();
    std::fs::write(&stl, broken).unwrap();
    run_err(&["stl-info", stl.to_str().unwrap()]);
    let svg = d.join("chart.svg");
    let s = run_ok(&["chart", "--sun", "--out", svg.to_str().unwrap()]);
    assert!(s.contains("C1:"));
    assert!(std::fs::read_to_string(&svg).unwrap().starts_with("<svg"));
}

/// Reads the real GMN files when they are present locally (they are
/// downloaded data, not part of the repository). Skipped otherwise.
#[test]
fn real_gmn_files_parse_and_scan() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../refs-local/gmn_kml_fov_us_100km");
    if !dir.is_dir() {
        eprintln!("GMN files not present; skipping");
        return;
    }
    let (st, skipped) = skyplan::kml::load_dir(&dir, &skyplan::kml::Limits::default()).unwrap();
    assert_eq!(st.len() + skipped.len(), 257);
    assert!(skipped.is_empty(), "{skipped:?}");
    for s in &st {
        let alt = s.median_alt_m.unwrap();
        assert!((alt - 100_000.0).abs() < 2_000.0, "{} at {alt}", s.name);
    }
    let d = scratch("gmn");
    let out = run_ok(&[
        "overlap",
        "--stations",
        dir.to_str().unwrap(),
        "--lenses",
        "4x16/1.6",
        "--az",
        "270",
        "--elevations",
        "40",
        "--az-step",
        "30",
        "--out-dir",
        d.to_str().unwrap(),
    ]);
    assert!(out.contains("do not say which stations are still active"));
    assert!(out.contains("Best pointing directions"));
    assert!(d.join("overlap-scan.csv").exists());
}

#[test]
fn nose_revision_3_writes_every_file_and_reports_its_failures() {
    let d = scratch("rev3");
    let scad = d.join("nose.scad");
    let rep = d.join("nose.md");
    // Some revision 3 checks fail by design at the defaults (the fibre ends
    // are outside the pictures; the 25 mm grating is too small), so the tool
    // exits with an error, but it still writes everything.
    let e = run_err(&["nose", "--rev3", "--volume-step", "3", "--out", scad.to_str().unwrap(), "--report", rep.to_str().unwrap()]);
    assert!(e.contains("check(s) failed"), "{e}");
    for f in ["nose.scad", "nose.md", "nose-lid.csv", "nose-lid.svg"] {
        assert!(d.join(f).exists(), "{f}");
    }
    let svg = std::fs::read_to_string(d.join("nose-lid.svg")).unwrap();
    assert!(svg.contains("VIEWED FROM OUTSIDE") && svg.contains("100 mm") && svg.contains("mm\" height="));
    let csv = std::fs::read_to_string(d.join("nose-lid.csv")).unwrap();
    assert!(csv.contains("item,what,u_mm,v_mm") && csv.contains("\nB1,") && csv.contains("OUTSIDE"));
    let md = std::fs::read_to_string(&rep).unwrap();
    for t in ["## Lid pattern", "## Timing-light fibre channels", "## Window heater seats", "## Grating seat at C5", "ASSUMPTION", "PLACEHOLDER"] {
        assert!(md.contains(t), "{t}");
    }
    // Revision 3 options are refused when they make no sense.
    let e = run_err(&["nose", "--grating", "25x20x3"]);
    assert!(e.contains("square or round"), "{e}");
    let e = run_err(&["nose", "--lid", "--lid-bolt", "M7"]);
    assert!(e.contains("M7"), "{e}");
    let e = run_err(&["nose", "--fibres", "--visor", "0"]);
    assert!(e.contains("visor"), "{e}");
}

#[test]
fn nose_revision_4_passes_every_check_and_spectral_prints_its_table() {
    let d = scratch("rev4");
    let scad = d.join("nose.scad");
    let rep = d.join("nose.md");
    // Revision 4 draws the timing-light tip pieces and gives C5 its own
    // small lens, so nothing fails at the defaults any more.
    run_ok(&["nose", "--rev4", "--volume-step", "3", "--out", scad.to_str().unwrap(), "--report", rep.to_str().unwrap()]);
    for f in ["nose.scad", "nose.md", "nose-lid.csv", "nose-lid.svg"] {
        assert!(d.join(f).exists(), "{f}");
    }
    let md = std::fs::read_to_string(&rep).unwrap();
    assert!(!md.contains("**FAIL**"));
    for t in ["## Timing-light tip pieces (revision 4)", "three candidates compared on C1", "CIL059", "The whole visible spectrum", "ASSUMED"] {
        assert!(md.contains(t), "{t}");
    }
    let text = std::fs::read_to_string(&scad).unwrap();
    assert!(text.contains("Revision 4") && text.contains("tip piece") && text.contains("M12 x 0.5"));
    // The tip piece needs the fibre channels; a bad lens name is a sentence.
    let e = run_err(&["nose", "--tip"]);
    assert!(e.contains("fibre"), "{e}");
    let e = run_err(&["nose", "--rev4", "--c5-lens", "banana"]);
    assert!(e.contains("lens body"), "{e}");
    // The spectral comparison.
    let out = run_ok(&["spectral"]);
    assert!(out.contains("nm per pixel") && out.contains("ESTIMATE") && out.contains("5.9 mm f/1.7"));
    let e = run_err(&["spectral", "--lines", "0"]);
    assert!(e.contains("lines per mm"), "{e}");
    let h = run_ok(&["nose", "--help"]);
    assert!(h.contains("--rev4") && h.contains("--c5-lens"));
}
