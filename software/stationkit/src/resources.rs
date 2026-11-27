//! Memory, files and storage on BASE, from RMS's own arithmetic.

use crate::site::Site;
use crate::sun;

pub const GB: f64 = 1e9;
pub const TB: f64 = 1e12;

/// RMS retention defaults (template `.config`, prerelease b680dd84), which the
/// generated settings keep.
pub const CAPT_DIRS_TO_KEEP: f64 = 8.0;
pub const TIMES_DAYS_TO_KEEP: f64 = 8.0;
pub const VIDEO_DAYS_TO_KEEP: f64 = 2.0;
pub const FRAME_DAYS_TO_KEEP: f64 = 4.0;
pub const RAW_VIDEO_SEGMENT_S: f64 = 30.0;
pub const FRAME_SAVE_INTERVAL_S: f64 = 5.0;
pub const OS_AND_TOOLS_GB: f64 = 4.0;
pub const MARGIN: f64 = 1.25;

#[derive(Debug, Clone)]
pub struct Inputs {
    pub width: f64,
    pub height: f64,
    pub fps: f64,
    pub cameras: f64,
    pub bitrate_mbps: f64,
    pub queue: f64,
    pub jpeg_mb: f64,
    pub overhead_gb: f64,
    pub night_hours: Vec<f64>,
}

impl Inputs {
    pub fn from_site(s: &Site) -> Inputs {
        Inputs {
            width: s.sensor.width_px as f64,
            height: s.sensor.height_px as f64,
            fps: s.video.fps,
            cameras: s.rms_cameras().len() as f64,
            bitrate_mbps: s.video.bitrate_mbps,
            queue: s.rms.gst_queue_size as f64,
            jpeg_mb: s.rms.jpeg_mb,
            overhead_gb: s.rms.per_camera_overhead_gb,
            night_hours: sun::year(s.site.latitude).iter().map(|d| d.capture_hours).collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Estimate {
    pub pad: f64,
    pub frame_buffers_bytes: f64,
    pub queues_worst_bytes: f64,
    pub per_camera_steady_bytes: f64,
    pub per_camera_worst_bytes: f64,
    pub total_steady_bytes: f64,
    pub total_worst_bytes: f64,
    pub ram_recommended_gb: u32,

    pub ff_files_per_hour: f64,
    pub ff_bytes_each: f64,
    pub ft_bytes_each: f64,
    pub video_files_per_hour: f64,
    pub video_bytes_per_hour: f64,
    pub jpeg_files_per_hour: f64,
    pub jpeg_bytes_per_hour: f64,
    pub bytes_per_camera_hour: f64,
    pub files_per_camera_hour: f64,

    pub longest_night_h: f64,
    pub shortest_night_h: f64,
    pub mean_night_h: f64,
    pub hours_per_year: f64,

    pub longest_night_bytes_all: f64,
    pub longest_night_files_all: f64,
    pub longest_night_video_bytes_all: f64,
    pub kept_bytes_default: f64,
    pub extra_space_bytes: f64,
    pub drive_needed_bytes: f64,
    pub drive_recommended_tb: u32,
    pub kept_bytes_3_nights: f64,
    pub drive_needed_3_nights_bytes: f64,
    pub drive_recommended_3_nights_tb: u32,
    pub written_per_year_bytes: f64,
    pub files_per_year: f64,
}

fn round_up(v: f64, steps: &[u32]) -> u32 {
    for &s in steps {
        if v <= s as f64 {
            return s;
        }
    }
    (v.ceil()) as u32
}

pub fn estimate(i: &Inputs) -> Estimate {
    let (w, h) = (i.width, i.height);
    // RMS/Misc.py frameBufferShape: pad by one pixel when 256*w*h is a multiple of 512 KiB.
    let pad = if ((256.0 * w * h) as u64) % (512 * 1024) == 0 { 1.0 } else { 0.0 };
    let frame_buffers = 2.0 * 256.0 * (h + pad) * (w + pad);
    // Three bounded GStreamer stages hold decoded frames (BufferedCapture.py 1180-1186):
    // the queue after the decoder (I420, 1.5 bytes/pixel), the queue after
    // conversion and the appsink (GRAY8, 1 byte/pixel each).
    let queues = i.queue * w * h * (1.5 + 1.0 + 1.0);
    let overhead = i.overhead_gb * GB;
    let steady = frame_buffers + overhead;
    let worst = steady + queues;
    let total_steady = steady * i.cameras + OS_AND_TOOLS_GB * GB;
    let total_worst = worst * i.cameras + OS_AND_TOOLS_GB * GB;
    let ram = round_up(total_worst / GB, &[8, 16, 32, 48, 64, 96, 128, 192, 256, 384, 512]);

    let ff_per_hour = 3600.0 * i.fps / 256.0;
    let ff_each = 4.0 * w * h; // RMS/DeleteOldObservations.py: width*height*4 per FF file
    let ft_each = 4.0 + 256.0 * 12.0; // RMS/Formats/FTfile.py: count, then (u32, f64) per frame
    let video_files = 3600.0 / RAW_VIDEO_SEGMENT_S;
    let video_bytes = i.bitrate_mbps * 1e6 / 8.0 * 3600.0;
    let jpeg_files = 3600.0 / FRAME_SAVE_INTERVAL_S;
    let jpeg_bytes = jpeg_files * i.jpeg_mb * 1e6;
    let per_cam_hour = ff_per_hour * (ff_each + ft_each) + video_bytes + jpeg_bytes;
    let files_per_cam_hour = 2.0 * ff_per_hour + video_files + jpeg_files;

    let longest = i.night_hours.iter().cloned().fold(0.0, f64::max);
    let shortest = i.night_hours.iter().cloned().fold(f64::INFINITY, f64::min);
    let year_h: f64 = i.night_hours.iter().sum();
    let mean = if i.night_hours.is_empty() { 0.0 } else { year_h / i.night_hours.len() as f64 };

    let ff_night = longest * ff_per_hour * ff_each;
    let ft_night = longest * ff_per_hour * ft_each;
    let video_night = longest * video_bytes;
    let jpeg_night = longest * jpeg_bytes;
    let kept = i.cameras
        * (CAPT_DIRS_TO_KEEP * ff_night
            + TIMES_DAYS_TO_KEEP * ft_night
            + VIDEO_DAYS_TO_KEEP * video_night
            + FRAME_DAYS_TO_KEEP * jpeg_night);
    let kept3 = i.cameras
        * (3.0 * ff_night + TIMES_DAYS_TO_KEEP * ft_night + VIDEO_DAYS_TO_KEEP * video_night + FRAME_DAYS_TO_KEEP * jpeg_night);
    let extra = 20.0 * i.cameras * GB; // extra_space_gb as add_GStation.sh sets it
    let need = (kept + extra) * MARGIN;
    let need3 = (kept3 + extra) * MARGIN;
    let sizes = [1, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 28, 32];

    Estimate {
        pad,
        frame_buffers_bytes: frame_buffers,
        queues_worst_bytes: queues,
        per_camera_steady_bytes: steady,
        per_camera_worst_bytes: worst,
        total_steady_bytes: total_steady,
        total_worst_bytes: total_worst,
        ram_recommended_gb: ram,
        ff_files_per_hour: ff_per_hour,
        ff_bytes_each: ff_each,
        ft_bytes_each: ft_each,
        video_files_per_hour: video_files,
        video_bytes_per_hour: video_bytes,
        jpeg_files_per_hour: jpeg_files,
        jpeg_bytes_per_hour: jpeg_bytes,
        bytes_per_camera_hour: per_cam_hour,
        files_per_camera_hour: files_per_cam_hour,
        longest_night_h: longest,
        shortest_night_h: shortest,
        mean_night_h: mean,
        hours_per_year: year_h,
        longest_night_bytes_all: longest * per_cam_hour * i.cameras,
        longest_night_files_all: longest * files_per_cam_hour * i.cameras,
        longest_night_video_bytes_all: video_night * i.cameras,
        kept_bytes_default: kept,
        extra_space_bytes: extra,
        drive_needed_bytes: need,
        drive_recommended_tb: round_up(need / TB, &sizes),
        kept_bytes_3_nights: kept3,
        drive_needed_3_nights_bytes: need3,
        drive_recommended_3_nights_tb: round_up(need3 / TB, &sizes),
        written_per_year_bytes: year_h * per_cam_hour * i.cameras,
        files_per_year: year_h * files_per_cam_hour * i.cameras,
    }
}

fn g(v: f64) -> String {
    format!("{:.1} GB", v / GB)
}
fn t(v: f64) -> String {
    format!("{:.2} TB", v / TB)
}
fn n0(v: f64) -> String {
    let s = format!("{:.0}", v);
    let mut out = String::new();
    for (k, ch) in s.chars().enumerate() {
        if k > 0 && (s.len() - k) % 3 == 0 && ch != '-' {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn markdown(s: &Site) -> String {
    let i = Inputs::from_site(s);
    let e = estimate(&i);
    let days = sun::year(s.site.latitude);
    let mut o = String::new();
    let cams = i.cameras as u32;
    o += &format!("# BASE resources estimate\n\nSite: {} (latitude {:.2}). Picture {} x {} at {} frames a second, {} cameras running RMS, camera bit rate {} Mbit/s.\n\n", s.site.name, s.site.latitude, i.width, i.height, i.fps, cams, i.bitrate_mbps);
    o += "**Nothing here is measured.** It is RMS's own arithmetic plus the assumptions listed. GB = 10^9 bytes, TB = 10^12 bytes.\n\n";

    o += "## Hours of darkness\n\n";
    o += &format!(
        "RMS captures while the Sun is more than 5 degrees 26 minutes below the horizon (`RMS/CaptureDuration.py`). At this site that is **{:.1} h on the longest night, {:.1} h on the shortest, {:.1} h on average, {} h a year**. Every day is in `darkness.csv` (with astronomical darkness, Sun 18 degrees down, for comparison).\n\n",
        e.longest_night_h, e.shortest_night_h, e.mean_night_h, n0(e.hours_per_year)
    );
    o += "Solar model: NOAA's declination series at noon, spherical Earth, no height correction. Expected to be within a few minutes of a full ephemeris at mid-latitudes; not compared against RMS's own calculation.\n\n";
    o += "| Month (15th) | Capture hours | Astronomical darkness hours |\n|---|---|---|\n";
    for d in days.iter().filter(|d| d.day == 15) {
        o += &format!("| {} | {:.1} | {:.1} |\n", MONTHS[d.month as usize - 1], d.capture_hours, d.astronomical_hours);
    }

    o += "\n## Memory\n\n| Item | Per camera | Why |\n|---|---|---|\n";
    o += &format!("| RMS frame buffers | {} | Two shared buffers of 256 frames, one byte per pixel (`RMS/StartCapture.py`), each {} x {} after RMS's one-pixel padding (`RMS/Misc.py` `frameBufferShape` pads when 256 x width x height is a multiple of 512 KiB{}). Always allocated. |\n", g(e.frame_buffers_bytes), i.height + e.pad, i.width + e.pad, if e.pad > 0.0 { ", which it is here" } else { "; not the case here" });
    o += &format!("| GStreamer queues, when full | {} | `gst_queue_size` = {} frames in each of three stages: after the decoder (assumed I420, 1.5 bytes a pixel), after conversion to GRAY8 and in the appsink (1 byte a pixel each). Empty in normal running; they fill only when RMS falls behind. |\n", g(e.queues_worst_bytes), i.queue);
    o += &format!("| Decoder, Python, detection | {} | **Assumption** (`per_camera_overhead_gb`). Not measured anywhere at 4K. |\n", g(i.overhead_gb * GB));
    o += &format!("| **Per camera** | {} normal, {} worst | |\n\n", g(e.per_camera_steady_bytes), g(e.per_camera_worst_bytes));
    o += &format!("All {} cameras plus {} for the operating system and our tools (assumption): **{} normal, {} worst case**. Recommended memory: **{} GB**. If that is too much, lower `gst_queue_size` (each 10 frames less saves {} per camera in the worst case).\n\n", cams, g(OS_AND_TOOLS_GB * GB), g(e.total_steady_bytes), g(e.total_worst_bytes), e.ram_recommended_gb, g(10.0 * i.width * i.height * 3.5));

    o += "## Files written\n\n| File type | Files per camera-hour | Size each | Per camera-hour | Source of the arithmetic |\n|---|---|---|---|---|\n";
    o += &format!("| FF files (256-frame summaries) | {:.1} | {:.1} MB | {} | 256 frames each; RMS plans 4 bytes a pixel per file (`DeleteOldObservations.py`). FITS headers ignored. |\n", e.ff_files_per_hour, e.ff_bytes_each / 1e6, g(e.ff_files_per_hour * e.ff_bytes_each));
    o += &format!("| FT files (time of every frame) | {:.1} | {} bytes | {:.4} GB | 4-byte count, then 4-byte counter + 8-byte time per frame (`RMS/Formats/FTfile.py`). |\n", e.ff_files_per_hour, e.ft_bytes_each, e.ff_files_per_hour * e.ft_bytes_each / GB);
    o += &format!("| Raw video (`.mkv`, 30 s each) | {:.0} | {:.0} MB | {} | Camera bit rate {} Mbit/s, copied without re-encoding. **Assumed bit rate.** |\n", e.video_files_per_hour, e.video_bytes_per_hour / e.video_files_per_hour / 1e6, g(e.video_bytes_per_hour), i.bitrate_mbps);
    o += &format!("| Saved frames (JPEG every 5 s) | {:.0} | {:.1} MB | {} | `save_frames` is on by default, one every 5 s. **Assumed {} MB per 4K JPEG.** |\n", e.jpeg_files_per_hour, i.jpeg_mb, g(e.jpeg_bytes_per_hour), i.jpeg_mb);
    o += &format!("| **Total** | {:.0} | | **{}** | |\n\n", e.files_per_camera_hour, g(e.bytes_per_camera_hour));
    o += &format!("Longest night, all {} cameras: **{} files, {}** (of which raw video {}).\n\nNot counted: archived detections, logs, calibration files, thumbnails and timelapses (small next to the above, but not measured at 4K).\n\n", cams, n0(e.longest_night_files_all), t(e.longest_night_bytes_all), t(e.longest_night_video_bytes_all));

    o += "## Drive size\n\nRMS keeps, by default: FF files of 8 nights (`capt_dirs_to_keep`), FT files of 8 days, raw video of 2 days, saved frames of 4 days. Sized on the longest night:\n\n";
    o += &format!("| Retention | Data kept | Plus free-space reserve | With 25 % margin | Drive |\n|---|---|---|---|---|\n| RMS defaults (8 nights of FF files) | {} | {} | {} | **{} TB** |\n| `capt_dirs_to_keep: 3` | {} | {} | {} | **{} TB** |\n\n", t(e.kept_bytes_default), g(e.extra_space_bytes), t(e.drive_needed_bytes), e.drive_recommended_tb, t(e.kept_bytes_3_nights), g(e.extra_space_bytes), t(e.drive_needed_3_nights_bytes), e.drive_recommended_3_nights_tb);
    o += "The reserve is `extra_space_gb` = 20 GB per station, as GMN's multi-camera script sets it. A smaller drive does not stop RMS: before each night it deletes the oldest nights until the next night fits, so it simply keeps fewer nights.\n\n";

    o += "## Drive wear per year\n\n";
    o += &format!("Written per year (all cameras, every night of the year, at the hours above): **{}** in about {} files.\n\n", t(e.written_per_year_bytes), n0(e.files_per_year));
    let per_day = e.written_per_year_bytes / 365.0;
    let tb_year = e.written_per_year_bytes / TB;
    let cap = e.drive_recommended_tb as f64;
    o += &format!("- Solid-state drive: compare with the drive's rated endurance (TBW). Consumer drives are commonly rated about 300 to 600 TBW per TB of capacity (typical figures, check the chosen model). For a {} TB drive that is {:.0} to {:.0} TBW, which at {:.0} TB a year lasts {:.1} to {:.1} years. Drive writes per day: {:.2}.\n", e.drive_recommended_tb, 300.0 * cap, 600.0 * cap, tb_year, 300.0 * cap / tb_year, 600.0 * cap / tb_year, per_day / (cap * TB));
    o += &format!("- Hard drive: compare with the workload rating (reads plus writes per year). Desktop and NAS drives are commonly rated 55 to 180 TB a year, enterprise drives 550 TB a year (typical figures). Detection also reads every FF file back, so the workload is at least {} a year.\n", t(e.written_per_year_bytes + e.hours_per_year * e.ff_files_per_hour * e.ff_bytes_each * i.cameras));
    o += "- Writes are lower bounds: file-system overhead, archives and re-processing add to them.\n\n";

    o += "## Assumptions, in one place\n\n";
    o += &format!("1. Picture {} x {}, {} frames a second, {} RMS stations (from the site file).\n", i.width, i.height, i.fps, cams);
    o += &format!("2. Camera bit rate {} Mbit/s, steady (site file; a variable bit rate camera writes less on dark nights).\n", i.bitrate_mbps);
    o += &format!("3. Saved 4K JPEG frames {} MB each; decoder, Python and detection need {} GB per camera; system and our tools need {} GB.\n", i.jpeg_mb, i.overhead_gb, OS_AND_TOOLS_GB);
    o += "4. RMS settings as generated: GRAY8 colour space, raw video on, FT files on, saved frames left on, retention left at RMS defaults.\n";
    o += "5. Capture every night of the year, clear or cloudy (RMS does not stop for cloud).\n";
    o += "6. Hours of darkness from the simple solar model above.\n";
    o
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

pub fn darkness_csv(s: &Site) -> String {
    let mut o = String::from("month,day,day_of_year,rms_capture_hours,astronomical_darkness_hours\n");
    for d in sun::year(s.site.latitude) {
        o += &format!("{},{},{},{:.3},{:.3}\n", d.month, d.day, d.doy, d.capture_hours, d.astronomical_hours);
    }
    o
}
