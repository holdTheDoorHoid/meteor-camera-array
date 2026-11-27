//! Per-camera RMS settings fragment (RMS's own `.config` format) and checklist.
//!
//! Every option name and section below was checked against RMS `prerelease`
//! commit b680dd842370634647d46870444caab6ca57d5b9: the template `.config` and
//! `RMS/ConfigReader.py` (`parseSystem`, `parseCapture`, `parseUpload`,
//! `parseCalibration`). RMS reads the file with Python's RawConfigParser in
//! strict mode, so a key that appears twice in a section is an error: these
//! lines REPLACE the existing ones, they are not appended. RMS also cuts every
//! value at the first ';' (`removeInlineComments`), which is why the comments
//! below can sit on the same line and why no value may contain ';'.

use crate::geom;
use crate::site::{Camera, Site};

pub const RMS_COMMIT: &str = "b680dd842370634647d46870444caab6ca57d5b9";

struct Frag {
    out: String,
}

impl Frag {
    fn section(&mut self, name: &str, why: &str) {
        self.out += &format!("\n[{name}]{}; {why}\n", " ".repeat(40usize.saturating_sub(name.len() + 2)));
    }
    fn line(&mut self, key: &str, value: &str, why: &str) {
        debug_assert!(!value.contains(';'));
        let kv = format!("{key}: {value}");
        let pad = if kv.len() < 40 { 40 - kv.len() } else { 1 };
        self.out += &format!("{kv}{}; {why}\n", " ".repeat(pad));
    }
}

pub fn station_dir(c: &Camera) -> String {
    format!("~/source/Stations/{}", c.station_code)
}

pub fn data_dir(c: &Camera) -> String {
    format!("~/RMS_data/{}", c.station_code)
}

/// The settings fragment for one camera. `index` is its place among the RMS cameras (0-based).
pub fn fragment(s: &Site, c: &Camera, index: usize) -> String {
    let n_rms = s.rms_cameras().len();
    let (fov_w, fov_h) = geom::fov_deg(s.sensor.width_px, s.sensor.height_px, s.sensor.pixel_um, c.lens_mm);
    let readout_s = s.sensor.readout_ms.map(|r| r / 1000.0);
    let mut f = Frag { out: String::new() };
    f.out += &format!(
        "; RMS settings for camera {} (station {}), written by stationkit from the site file.\n\
         ; Every line is checked against RMS prerelease commit {}.\n\
         ; HOW TO APPLY: open {}/.config and, for each line below, find the line with the\n\
         ; same name in the same [section] and change its value. Do NOT paste this file in\n\
         ; or add a second copy of a line: RMS refuses a file in which a name appears twice.\n\
         ; Everything after ';' on a line is a comment and is ignored by RMS.\n\
         ; NEVER commit or share the .config once the password is filled in.\n",
        c.name, c.station_code, RMS_COMMIT, station_dir(c)
    );

    f.section("System", "station identity and behaviour");
    if c.station_is_placeholder() {
        f.line("stationID", &c.station_code, "PLACEHOLDER until GMN issues this camera's code (two letters + four characters)");
    } else {
        f.line("stationID", &c.station_code, "this camera's GMN station code; each camera is its own station");
    }
    f.line("latitude", &format!("{:.6}", s.site.latitude), "site latitude, degrees north (WGS84), from the site file");
    f.line("longitude", &format!("{:.6}", s.site.longitude), "site longitude, degrees EAST (west is negative)");
    f.line("elevation", &format!("{:.0}", s.site.height_m), "metres above mean sea level, NOT raw GPS height (RMS converts)");
    f.line("camera_group_name", &s.rms.camera_group_name, "groups this unit's stations on GMN's weblog");
    f.line("reboot_after_processing", "false", "one BASE runs several stations: one must not reboot it under the others");

    f.section("Capture", "how frames come in, are timed and are kept");
    f.line("device", &c.url_with_placeholder(), "camera main stream. Replace CAMERA_PASSWORD on BASE only, by hand");
    f.line("protocol", &s.rms.protocol, "RMS issue #1120: TCP gave drifting timestamps on newer GStreamer; udp advised");
    f.line("media_backend", "gst", "the only capture path with careful timestamps; cv2 is poor (and is the silent fallback)");
    f.line("gst_decoder", &s.rms.gst_decoder, "H.264 decoder element; a hardware decoder can be named here once tested");
    f.line("gst_colorspace", "GRAY8", "one byte per pixel: camera is in black-and-white mode, saves conversion work");
    f.line("gst_queue_size", &s.rms.gst_queue_size.to_string(), "decoded frames per queue; lower it if BASE runs short of memory (see resources.md)");
    f.line("width", &s.sensor.width_px.to_string(), "must equal the stream exactly: larger frames abort capture, smaller are padded");
    f.line("height", &s.sensor.height_px.to_string(), "must equal the stream exactly (and the mask's height)");
    f.line("bit_depth", "8", "RMS captures 8-bit frames");
    f.line("gamma", &format!("{:.2}", c.gamma), if c.gamma_measured { "measured brightness response (RMS: recorded = light^gamma)" } else { "ASSUMED brightness response (1.0 = linear); measure it on the bench" });
    f.line("fps", &format!("{:.1}", s.video.fps), "nominal rate; after the first session copy 'Last Calculated FPS' from the log");
    f.line("camera_buffer", "1", "RMS default, kept fixed so that all timing correction lives in camera_latency");
    f.line("camera_latency", "0.05", "INITIAL value (RMS default). Update from timelight: new = old + offset_ms/1000");
    f.line("deinterlace_order", "-1", "rolling-shutter sensor: turns on RMS's row-by-row time correction");
    match readout_s {
        Some(r) => f.line("rolling_shutter_readout", &format!("{r:.4}"), "sensor readout time, seconds, top row to bottom (prerelease only)"),
        None => f.line("rolling_shutter_readout", "0", "readout time UNKNOWN: 0 = rows spread over the whole frame. Set seconds when measured"),
    }
    f.line("frame_time_offset", "0", "leave 0: applies only to re-read videos, not FF files; opposite sign to timelight");
    f.line("fov_w", &format!("{fov_w:.1}"), &format!("approximate field across, degrees ({} mm lens, ideal); a starting guess for calibration", c.lens_mm));
    f.line("fov_h", &format!("{fov_h:.1}"), "approximate field down, degrees");
    f.line("save_frame_times", "true", "FT files: RMS's time for every frame, which timelight compares with the light");
    f.line("raw_video_save", "true", "keep the camera's H.264 stream unchanged, so timelight can see the timing light");
    f.line("raw_video_duration", "30", "30-second video files: short enough to analyse one at a time");
    f.line("data_dir", &data_dir(c), "this station's own data folder, as GMN's multi-camera script lays it out");
    f.line("extra_space_gb", &format!("{}", 20 * n_rms), "free space kept per night: 20 GB x stations, as GMN's multi-camera script sets");
    f.line("capt_dirs_to_keep", "8", "RMS default: 8 nights of FF files (see resources.md for the drive size this needs)");
    f.line("video_days_to_keep", "2", "RMS default: raw video is large, 2 days is enough to run timelight each morning");
    f.line("times_days_to_keep", "8", "RMS default: FT files are small");
    f.line("capture_wait_seconds", &(index as u32 * s.rms.stagger_seconds).to_string(), "start the stations one after another, not all at once");

    f.section("Upload", "sending data to GMN");
    if c.station_is_placeholder() {
        f.line("upload_enabled", "false", "no real station code yet; turn on once GMN has issued it");
    } else {
        f.line("upload_enabled", "true", "GMN has issued the station code");
    }

    f.section("Calibration", "calibration and mask");
    f.line("mask_download_permissive", "false", "stop GMN's server replacing our mask.bmp, which hides the timing light");
    f.out
}

/// A short checklist for one camera.
pub fn checklist(s: &Site, c: &Camera) -> String {
    let (az, el) = geom::camera_pointing(s.pointing.azimuth_deg, s.pointing.elevation_deg, c.offset_right_deg, c.offset_up_deg);
    let (fw, fh) = geom::fov_deg(s.sensor.width_px, s.sensor.height_px, s.sensor.pixel_um, c.lens_mm);
    let tl_gamma = 1.0 / c.gamma;
    let mut o = format!("# Camera {} (station {}) — RMS checklist\n\n", c.name, c.station_code);
    o += "**Not verified on real hardware.** Nobody has yet run these steps with the real camera board.\n\n";
    o += &format!("Points at azimuth {az:.1}, elevation {el:.1} degrees (boresight plus offset {:+.1}, {:+.1}, turn then tilt). Field about {fw:.1} x {fh:.1} degrees ({} mm, ideal lens).\n\n", c.offset_right_deg, c.offset_up_deg, c.lens_mm);
    o += "1. **Camera's own web page**: main stream H.264, 3840 x 2160, 25 frames a second, fixed bit rate; exposure fixed at the frame period; gain fixed; automatic exposure, gain, noise reduction, wide dynamic range, defog, anti-flicker OFF; black-and-white mode; picture NOT flipped or mirrored (turn the camera instead); gamma or contrast curve off (linear) if the board allows it. Write the settings down.\n";
    o += &format!("2. **Copy the mask**: `cp mask.bmp {}/mask.bmp` (replaces RMS's 1280 x 720 mask; must be exactly {} x {}, black = ignore).\n", station_dir(c), s.sensor.width_px, s.sensor.height_px);
    o += &format!("3. **Edit the settings**: open `{}/.config` and change each line listed in `settings.config` (same name, same section). Do not add a line twice.\n", station_dir(c));
    o += "4. **Password**: in the `device:` line replace `CAMERA_PASSWORD` with the camera's password, then `chmod 600` the `.config`. The password must not contain `;` (RMS cuts the line there). Characters `@ : / ? # %` must be written as `%40 %3A %2F %3F %23 %25` (whether RMS's GStreamer source decodes these is NOT verified; simplest is a password of letters and digits).\n";
    o += &format!("5. **Start it once by hand**: `~/source/RMS/Scripts/MultiCamLinux/StartCapture.sh {}`. In the log look for the GStreamer pipeline starting (and NO message about reverting to cv2), then after the session 'Last Calculated FPS'. Put that number in `fps:`.\n", c.station_code);
    o += &format!("6. **Check the files appear** in `{}`: `CapturedFiles/` (FF files), `TimeFiles/` (FT_*.bin), `VideoFiles/` (*_video.mkv).\n", data_dir(c));
    o += &format!("7. **Timing**: run the timelight commands in `commands.md` for {}. If the result is `status: ok`, set `camera_latency` = old value + `offset_ms`/1000 (a positive offset means RMS's times are late; RMS's rule is 'if timestamps are late, increase latency'). Restart the station and run timelight again: the new offset should be within its stated uncertainty of 0.\n", c.name);
    o += &format!("   - timelight is told gamma {tl_gamma:.3}: its `--gamma` is the inverse of RMS's `gamma` (RMS: recorded = light^gamma; timelight: recorded = light^(1/gamma)).\n");
    o += &format!("   - Open question for GMN: whether RMS's frame time means the start or the middle of the top row's exposure. timelight measures to the middle; if RMS means the start, the right value is {:.0} ms (half the exposure) different.\n", s.video.exposure_ms / 2.0);
    o += "   - RMS re-reads its time origin each time the camera reconnects: measure each session separately.\n";
    o += "8. **Readout time**: when the sensor's readout time is measured, put it in the site file (`readout_ms`), rebuild, and copy the new `rolling_shutter_readout` line.\n";
    if c.station_is_placeholder() {
        o += &format!("9. **When GMN issues the real code**: put it in the site file, rebuild, and add the real station with GMN's `add_GStation.sh` (it makes `~/source/Stations/<code>/`, `~/RMS_data/<code>/` and the autostart entry); copy this camera's edited settings and mask across, then remove the {} start-up entry. `upload_enabled` becomes true in the new fragment.\n", c.station_code);
    }
    o
}
