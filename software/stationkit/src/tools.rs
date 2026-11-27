//! Inputs and ready-to-paste command lines for the sibling tools `camcheck` and `timelight`.
//! Option names are taken from their READMEs and `--help` source (camcheck
//! `src/main.rs`, timelight `src/main.rs`).

use crate::rmsconf;
use crate::site::{Camera, Site};

/// The camera list file camcheck reads (`--cameras`): `C1 = rtsp://address/path`, no passwords.
pub fn cameras_txt(s: &Site, source: &str) -> String {
    let mut o = format!(
        "# Camera list for camcheck (--cameras), written by stationkit from {source}.\n\
         # Format (docs/interfaces.md, camera list file): NAME = rtsp://address/path\n\
         # No user names or passwords here: give them with --user and --password, or\n\
         # make a private copy with rtsp://USER:PASSWORD@address... and chmod 600 it.\n"
    );
    for c in &s.cameras {
        o += &format!("{} = {}\n", c.name, c.url_plain());
    }
    o
}

fn ff(v: f64) -> String {
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_string()
}

pub fn timelight_estimate_args(s: &Site, c: &Camera) -> String {
    let patch_row = c.timing_patch.map(|p| ff(p.centre_row())).unwrap_or_else(|| "PATCH_ROW".into());
    let mut a = format!(
        "--camera {} --fps {} --exposure-ms {} --gamma {} --rows {} --patch-row {} --reference-row 0",
        c.name,
        ff(s.video.fps),
        ff(s.video.exposure_ms),
        ff(1.0 / c.gamma),
        s.sensor.height_px,
        patch_row
    );
    if let Some(r) = s.sensor.readout_ms {
        a += &format!(" --readout-ms {}", ff(r));
    }
    if s.timing.pulse_measured {
        a += &format!(" --pulse-ms {}", ff(s.timing.pulse_ms));
    }
    a
}

pub fn commands_md(s: &Site) -> String {
    let mut o = String::from("# Commands for camcheck and timelight\n\n");
    o += "**Not verified on real hardware.** The option names are those in the tools' READMEs; the commands have not been run against a real camera or a real RMS night.\n\n";
    o += "Build the tools once (on BASE, or a bench computer):\n\n```\ncd software/camcheck  && cargo build --release   # target/release/camcheck\ncd ../timelight       && cargo build --release   # target/release/timelight\ncd ../stationkit      && cargo build --release   # target/release/stationkit\n```\n\nBelow, `camcheck`, `timelight` and `stationkit` mean those programs (add the `target/release/` path or copy them into `~/bin`).\n\n";

    o += "## camcheck: is each camera sending what RMS needs?\n\n";
    o += "Type the camera password once into a shell variable (the password is not shown on screen and does not go into the shell history):\n\n```\nread -rs -p 'Camera password: ' CAM_PASS; echo\n```\n\n";
    o += "camcheck keeps passwords out of its reports, but while it runs other users of the computer can see its command line. For more privacy make a private copy of `cameras.txt` with `rtsp://USER:PASSWORD@...` addresses, `chmod 600` it, and drop `--user`/`--password`.\n\n";
    for c in &s.cameras {
        o += &format!("### {} alone\n\n```\ncamcheck probe   --url {}={} --user {} --password \"$CAM_PASS\"\ncamcheck measure --url {}={} --user {} --password \"$CAM_PASS\" --duration 5m --out bench-{}\n```\n\nExpect from `probe`: `H.264 ... {}x{}` and `stream says {:.2} fps`. Expect from `measure`: PASS (at least {}x{}, at least {:.2} frames a second, under 0.1 % missing frames).\n\n",
            c.name, c.name, c.url_plain(), c.user, c.name, c.url_plain(), c.user, c.name,
            s.sensor.width_px, s.sensor.height_px, s.video.fps, s.sensor.width_px, s.sensor.height_px, s.video.fps);
    }
    let users: std::collections::BTreeSet<&str> = s.cameras.iter().map(|c| c.user.as_str()).collect();
    let user = s.cameras.first().map(|c| c.user.as_str()).unwrap_or("admin");
    o += &format!("### All cameras at once (spec test T5, first look)\n\n```\ncamcheck measure --cameras cameras.txt --user {user} --password \"$CAM_PASS\" --duration 10m --out bench-all --frames-csv\ncamcheck measure --cameras cameras.txt --user {user} --password \"$CAM_PASS\" --duration 10m --out bench-all-udp --transport udp\n```\n\n");
    if users.len() > 1 {
        o += "The cameras have different user names, so `--user` cannot cover them all: use the private camera file instead.\n\n";
    }
    o += &format!("The second run uses UDP, as RMS will (`protocol: {}`), and shows real packet loss. Expect PASS for every camera. Exit status 0 = all passed, 1 = at least one failed, 2 = the command could not run.\n\n", s.rms.protocol);

    o += "## timelight: how late are RMS's timestamps?\n\n";
    o += "Needs on BASE: `ffmpeg` and `ffprobe` (a system package, **not installed**; the owner decides). Run on a finished 30-second raw video file (not the one being written).\n\n";
    if !s.timing.pulse_measured {
        o += &format!("**The pulse length is not measured yet**, so `--pulse-ms` is left out below and timelight measures it itself; it then needs 5 to 10 minutes of video for a good answer (one 30 s file gives about 1.4 ms). Measure the pulse (day-one checklist), set `pulse_measured = true` in the site file and rebuild: the commands then gain `--pulse-ms {}`.\n\n", ff(s.timing.pulse_ms));
    }
    if s.sensor.readout_ms.is_none() {
        o += "The sensor readout time is unknown, so `--readout-ms` is left out (timelight then assumes 0). With the patch near the top row the error from this is at most readout x patch row / rows, well under 1 ms.\n\n";
    }
    for c in s.rms_cameras() {
        let d = rmsconf::data_dir(c);
        o += &format!("### {} (station {})\n\n```\n", c.name, c.station_code);
        o += &format!("V=$(ls {d}/VideoFiles/*/*/*/*_video.mkv | sort | tail -n 2 | head -n 1)   # newest finished file\n");
        o += "ffprobe -v error -select_streams v:0 -show_entries frame=pts_time -of csv=p=0 \"$V\" > pts.txt\n";
        o += &format!("stationkit stamps --video \"$V\" --pts pts.txt --times {d}/TimeFiles --fps {} --out stamps-{}.csv\n", ff(s.video.fps), c.name);
        match (&c.timing_patch, &c.background_patch) {
            (Some(p), b) => {
                let bg = b.map(|b| format!(" --background {}", b.arg())).unwrap_or_default();
                o += &format!("ffmpeg -v error -i \"$V\" -f rawvideo -pix_fmt gray - | timelight extract --raw - --width {} --height {} --patch {}{} --timestamps stamps-{}.csv --out series-{}.csv\n", s.sensor.width_px, s.sensor.height_px, p.arg(), bg, c.name, c.name);
            }
            (None, _) => {
                o += &format!("# timing_patch not set in the site file yet: choose it from a picture first\nffmpeg -v error -i \"$V\" -f rawvideo -pix_fmt gray - | timelight extract --raw - --width {} --height {} --patch LEFT,TOP,WIDTH,HEIGHT --timestamps stamps-{}.csv --out series-{}.csv\n", s.sensor.width_px, s.sensor.height_px, c.name, c.name);
            }
        }
        o += &format!("timelight estimate series-{}.csv {} --record offsets.jsonl\n```\n\n", c.name, timelight_estimate_args(s, c));
    }
    o += "What to look for:\n\n- `stationkit stamps` prints how many frames it matched to RMS's FT entries. Every frame should match; unmatched frames (RMS dropped them in processing) keep the video's own time and are marked `snapped=0`.\n- `timelight estimate` prints `status: ok` with `offset_ms` and `uncertainty_ms`, and appends a `cam_time_offset` line to `offsets.jsonl`. A positive offset means RMS's times are late.\n- Then: new `camera_latency` = old `camera_latency` + `offset_ms`/1000 (see each camera's checklist).\n";
    o
}
