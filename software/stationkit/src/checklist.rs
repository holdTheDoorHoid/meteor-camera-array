//! The day-one checklist: from one camera on the bench to five cameras overnight.

use crate::rmsconf;
use crate::site::Site;

pub struct Step {
    pub title: String,
    pub tool: String,
    pub commands: Vec<String>,
    pub expect: String,
    /// true once someone has done this step on the real hardware. Nobody has yet.
    pub verified: bool,
}

fn step(title: &str, tool: &str, commands: &[&str], expect: &str) -> Step {
    Step {
        title: title.into(),
        tool: tool.into(),
        commands: commands.iter().map(|c| c.to_string()).collect(),
        expect: expect.into(),
        verified: false,
    }
}

pub fn steps(s: &Site, site_file: &str) -> Vec<Step> {
    let first = s.cameras.first();
    let c1 = first.map(|c| c.name.clone()).unwrap_or_else(|| "C1".into());
    let c1_url = first.map(|c| c.url_plain()).unwrap_or_default();
    let c1_user = first.map(|c| c.user.clone()).unwrap_or_else(|| "admin".into());
    let c1_code = s.rms_cameras().first().map(|c| c.station_code.clone()).unwrap_or_else(|| "XX0001".into());
    let c1_dir = s.rms_cameras().first().map(|c| rmsconf::data_dir(c)).unwrap_or_default();
    let w = s.sensor.width_px;
    let h = s.sensor.height_px;
    let fps = s.video.fps;
    let n = s.cameras.len();
    let codes: Vec<String> = s.rms_cameras().iter().map(|c| c.station_code.clone()).collect();

    let mut v = vec![
        step("Check the site file", "stationkit", &[&format!("stationkit check {site_file}")],
            "\"No errors.\" Warnings list what is still a placeholder (pulse length, gamma, station codes, readout time); that is expected on day one."),
        step("Build the kit", "stationkit", &[&format!("stationkit build {site_file} --out station-kit")],
            "A folder `station-kit` with this checklist, `cameras.txt`, `commands.md`, `resources.md`, `time/` and one folder per camera under `rms/`."),
        step(&format!("Plug in ONE camera ({c1}) on the bench"), "the camera's own web page",
            &[&format!("ping -c 3 {}", first.map(|c| c.address.as_str()).unwrap_or("CAMERA_ADDRESS"))],
            &format!("Camera powered from the injector, its address set to the one in the site file, replies to ping. In its web page: main stream H.264, {w} x {h}, {fps} frames a second, fixed bit rate {} Mbit/s, exposure fixed at {} ms, gain fixed, automatic exposure/gain/noise reduction/WDR/defog/anti-flicker off, black-and-white, no flip or mirror, linear gamma if offered. Settings written down.", s.video.bitrate_mbps, s.video.exposure_ms)),
        step(&format!("Is {c1} sending what RMS needs?"), "camcheck",
            &["read -rs -p 'Camera password: ' CAM_PASS; echo", &format!("camcheck probe --url {c1}={c1_url} --user {c1_user} --password \"$CAM_PASS\"")],
            &format!("`H.264 ... {w}x{h}` and `stream says {fps:.2} fps`. H.265 or a smaller size = change the camera's settings; if the board cannot do H.264 at {w} x {h} and {fps} fps it fails the bench test."),
        ),
        step(&format!("Measure {c1} for 5 minutes"), "camcheck",
            &[&format!("camcheck measure --url {c1}={c1_url} --user {c1_user} --password \"$CAM_PASS\" --duration 5m --out bench-{c1}")],
            "PASS. `bench-C1/report.md` shows the camera frame rate (at least the nominal rate), under 0.1 % missing frames, steady gaps between frames."),
        step("Set up GPS time on HUB", "gpsd + chrony (time/hub/)",
            &["sudo ppstest /dev/pps0", "gpspipe -w -n 20 | grep TPV", "chronyc sources -v", "chronyc tracking"],
            "As in `time/test-procedure.md`: one pulse a second; a 3-D fix; `#* PPS` chosen; Stratum 1 with an offset of microseconds."),
        step("Measure the GPS pulse length once", "oscilloscope, or a timer on HUB / the light meter's Pico",
            &[&format!("(edit {site_file}: pulse_ms = <measured>, pulse_measured = true)"), &format!("stationkit build {site_file} --out station-kit")],
            &format!("A value close to the design {} ms. The rebuilt `commands.md` now gives timelight `--pulse-ms`.", s.timing.pulse_ms)),
        step("Set up BASE to take time from HUB only", "chrony (time/base/)",
            &["systemctl is-active systemd-timesyncd", "chronyc sources -v", "chronyc tracking", "date -u"],
            &format!("`inactive`; a single source `^* {}`; offset under 100 microseconds; `date -u` shows the same second as an independent UTC clock.", s.network.hub_address)),
        step("Install RMS (prerelease branch) for several cameras", "GMN's scripts (by hand)",
            &["(follow GMN's 'Advanced RMS installations and Multi-camera support' page: Scripts/MultiCamLinux/GRMSL_Install.sh)", "cd ~/source/RMS && git fetch && git checkout prerelease && git rev-parse HEAD", &format!("~/source/RMS/Scripts/MultiCamLinux/add_GStation.sh   # enter {}", codes.join(", "))],
            &format!("RMS on the `prerelease` branch (needed for `rolling_shutter_readout`; the install script clones `master`); commit noted. Folders `~/source/Stations/<code>/` and `~/RMS_data/<code>/` exist for each of {}; stationkit was checked against prerelease {}.", codes.join(", "), &rmsconf::RMS_COMMIT[..8])),
        step(&format!("Apply {c1}'s settings and mask"), "text editor + cp",
            &[&format!("cp station-kit/rms/{c1}/mask.bmp ~/source/Stations/{c1_code}/mask.bmp"), &format!("nano ~/source/Stations/{c1_code}/.config   # change each line listed in station-kit/rms/{c1}/settings.config; fill in CAMERA_PASSWORD"), &format!("chmod 600 ~/source/Stations/{c1_code}/.config")],
            &format!("Every line from `settings.config` changed in place, none added twice. `mask.bmp` is {w} x {h}.")),
        step(&format!("Run {c1}'s station by hand for a few minutes"), "RMS",
            &[&format!("~/source/RMS/Scripts/MultiCamLinux/StartCapture.sh {c1_code}"), &format!("ls {c1_dir}/CapturedFiles {c1_dir}/TimeFiles {c1_dir}/VideoFiles")],
            "The log shows the GStreamer pipeline running and no message about falling back to cv2. FF files, FT_*.bin files and *_video.mkv files appear. (During daylight RMS waits for night: test after dark, or follow GMN's documentation for a forced test.) Note 'Last Calculated FPS' at the end of the session and put it in `fps:`."),
        step("Check the timing light and the mask on a real picture", "RMS saved frames (FramesFiles) + an image viewer",
            &[&format!("ls {c1_dir}/FramesFiles")],
            "The glow sits inside `timing_glow`, the chosen `timing_patch` is evenly lit and not clipped (fully lit about 150 to 230 out of 255), `background_patch` is dark and unlit. If not, correct the site file, rebuild, copy the new mask."),
        step(&format!("Measure {c1}'s timing offset"), "stationkit stamps + ffmpeg + timelight (commands.md)",
            &[&format!("(the {c1} block of station-kit/commands.md)")],
            &format!("`status: ok`, an `offset_ms` with `uncertainty_ms` well under 1. Set `camera_latency` = old + offset_ms/1000 in `~/source/Stations/{c1_code}/.config`, restart, measure again: the offset is then within its uncertainty of 0.")),
    ];
    if n > 1 {
        let others: Vec<String> = s.cameras.iter().skip(1).map(|c| c.name.clone()).collect();
        v.push(step(&format!("Add the other cameras one at a time ({})", others.join(", ")), "camcheck, then the same RMS steps as for the first camera",
            &["camcheck measure --url NAME=rtsp://... --user USER --password \"$CAM_PASS\" --duration 5m --out bench-NAME   # per camera, from commands.md"],
            "Each one PASSes on its own before the next is added; each station's settings, mask and password applied; each runs by hand."));
        v.push(step(&format!("All {n} cameras at once"), "camcheck",
            &["camcheck measure --cameras station-kit/cameras.txt --user USER --password \"$CAM_PASS\" --duration 10m --out bench-all --transport udp"],
            "PASS for every camera, no lost packets to speak of. This is the network and receiving side only; decoding load comes in the next step."));
    }
    v.push(step(&format!("{n} stations running overnight"), "RMS (autostart entries made by add_GStation.sh)",
        &["(log out and in, or reboot BASE: the stations start one after another)", "free -g   # during the night", "df -h ~/RMS_data"],
        &format!("All stations capture all night. Memory in use stays below `resources.md`'s worst case; no station's log shows dropped-frame storms or a fallback to cv2. In the morning each data folder has about {:.0} FF files per hour of darkness.", s.video.fps * 3600.0 / 256.0)));
    v.push(step("Morning after: timing of every camera, every session", "timelight (commands.md), chronyc",
        &["chronyc tracking", "(each camera's timelight block in commands.md)"],
        "BASE still on HUB. Each camera's offset `ok`; a different offset after a camera reconnected is expected (RMS re-reads its time origin), a steady drift within a session is not and goes to GMN."));
    v.push(step("Register the stations with GMN", "e-mail (GMN wiki 'The last steps'), then stationkit",
        &[&format!("(edit {site_file}: real station codes)"), &format!("stationkit build {site_file} --out station-kit")],
        "GMN issues one code per camera. Rebuilt fragments set `upload_enabled: true`; follow each camera's checklist step for moving to the real code."));
    v
}

pub fn markdown(s: &Site, site_file: &str) -> String {
    let st = steps(s, site_file);
    let mut o = String::from("# Day-one checklist\n\n");
    o += &format!("Site: {}. Do the steps in order. Each step names the tool, the command and what a good result looks like.\n\n", s.site.name);
    let unverified = st.iter().filter(|x| !x.verified).count();
    o += &format!("**{} of {} steps have NOT been verified on real hardware** (marked UNVERIFIED). Nobody has yet done any of them with the real cameras, HUB or BASE: expect to correct this list as you go.\n\n", unverified, st.len());
    o += "Commands are written for BASE's terminal unless the step says HUB. `camcheck`, `timelight` and `stationkit` are this project's programs (see `commands.md` for building them).\n\n";
    for (k, x) in st.iter().enumerate() {
        o += &format!("## {}. {}{}\n\n", k + 1, x.title, if x.verified { "" } else { " — UNVERIFIED" });
        o += &format!("- **Tool:** {}\n", x.tool);
        o += "- **Command:**\n\n```\n";
        for c in &x.commands {
            o += c;
            o += "\n";
        }
        o += "```\n\n";
        o += &format!("- **Good result:** {}\n\n", x.expect);
    }
    o += "## Not covered here\n\n- Focusing the lenses and fixing the cameras in the nose.\n- The light meter, cloud sensor and fast camera.\n- RMS calibration (the platepar) after the first clear night: RMS can fit it itself (`auto_calibration`), otherwise follow GMN's wiki.\n";
    o
}
