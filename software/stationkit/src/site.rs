//! The site file: one TOML file describing the station. Reading it and checking it.

use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub site: Location,
    pub pointing: Pointing,
    pub sensor: Sensor,
    pub video: Video,
    pub timing: Timing,
    pub network: Network,
    #[serde(default)]
    pub rms: RmsOptions,
    #[serde(default, rename = "camera")]
    pub cameras: Vec<Camera>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Location {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    /// Metres above mean sea level (what RMS calls `elevation`).
    pub height_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pointing {
    pub azimuth_deg: f64,
    pub elevation_deg: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sensor {
    pub model: String,
    pub width_px: u32,
    pub height_px: u32,
    pub pixel_um: f64,
    /// Time to read all rows, top to bottom, in milliseconds. Leave out while unknown.
    pub readout_ms: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Video {
    pub fps: f64,
    pub codec: String,
    /// Bit rate of the main stream as set on the camera, megabits per second.
    pub bitrate_mbps: f64,
    /// Exposure time set on the camera for night use, milliseconds.
    pub exposure_ms: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timing {
    /// GPS pulse (timing light) length in milliseconds.
    pub pulse_ms: f64,
    /// false while `pulse_ms` is the design value rather than a measurement.
    #[serde(default)]
    pub pulse_measured: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Network {
    pub hub_address: String,
    pub base_address: String,
    /// The head network in CIDR form, e.g. 192.168.10.0/24.
    pub subnet: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RmsOptions {
    #[serde(default = "default_group")]
    pub camera_group_name: String,
    #[serde(default = "default_queue")]
    pub gst_queue_size: u32,
    #[serde(default = "default_decoder")]
    pub gst_decoder: String,
    #[serde(default = "default_protocol")]
    pub protocol: String,
    /// Seconds between the start of one station and the next.
    #[serde(default = "default_stagger")]
    pub stagger_seconds: u32,
    /// Assumed size of one saved 4K JPEG frame, MB (only for the estimate).
    #[serde(default = "default_jpeg_mb")]
    pub jpeg_mb: f64,
    /// Assumed memory for decoder, Python and detection per camera, GB (only for the estimate).
    #[serde(default = "default_alloc")]
    pub per_camera_overhead_gb: f64,
}

fn default_group() -> String {
    "none".into()
}
fn default_queue() -> u32 {
    100
}
fn default_decoder() -> String {
    "avdec_h264".into()
}
fn default_protocol() -> String {
    "udp".into()
}
fn default_stagger() -> u32 {
    15
}
fn default_jpeg_mb() -> f64 {
    1.5
}
fn default_alloc() -> f64 {
    1.5
}

impl Default for RmsOptions {
    fn default() -> Self {
        RmsOptions {
            camera_group_name: default_group(),
            gst_queue_size: default_queue(),
            gst_decoder: default_decoder(),
            protocol: default_protocol(),
            stagger_seconds: default_stagger(),
            jpeg_mb: default_jpeg_mb(),
            per_camera_overhead_gb: default_alloc(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Camera {
    pub name: String,
    pub address: String,
    #[serde(default = "default_port")]
    pub rtsp_port: u16,
    pub stream_path: String,
    #[serde(default = "default_user")]
    pub user: String,
    pub station_code: String,
    pub lens_mm: f64,
    #[serde(default)]
    pub offset_right_deg: f64,
    #[serde(default)]
    pub offset_up_deg: f64,
    /// Brightness response in RMS's convention: recorded = light^gamma. 1.0 = linear.
    pub gamma: f64,
    #[serde(default)]
    pub gamma_measured: bool,
    #[serde(default = "default_true")]
    pub run_rms: bool,
    pub timing_glow: Rect,
    pub timing_patch: Option<Rect>,
    pub background_patch: Option<Rect>,
    #[serde(default, rename = "mask_rect")]
    pub mask_rects: Vec<Rect>,
    #[serde(default, rename = "mask_polygon")]
    pub mask_polygons: Vec<Polygon>,
}

fn default_port() -> u16 {
    554
}
fn default_user() -> String {
    "admin".into()
}
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    pub left: i64,
    pub top: i64,
    pub width: i64,
    pub height: i64,
}

impl Rect {
    pub fn arg(&self) -> String {
        format!("{},{},{},{}", self.left, self.top, self.width, self.height)
    }
    pub fn centre_row(&self) -> f64 {
        self.top as f64 + self.height as f64 / 2.0
    }
    fn inside(&self, w: i64, h: i64) -> bool {
        self.left >= 0 && self.top >= 0 && self.left + self.width <= w && self.top + self.height <= h
    }
    fn touches(&self, w: i64, h: i64) -> bool {
        self.left < w && self.top < h && self.left + self.width > 0 && self.top + self.height > 0
    }
    fn contains(&self, o: &Rect) -> bool {
        o.left >= self.left
            && o.top >= self.top
            && o.left + o.width <= self.left + self.width
            && o.top + o.height <= self.top + self.height
    }
    fn overlaps(&self, o: &Rect) -> bool {
        self.left < o.left + o.width
            && o.left < self.left + self.width
            && self.top < o.top + o.height
            && o.top < self.top + self.height
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Polygon {
    #[serde(default)]
    pub label: String,
    pub points: Vec<[f64; 2]>,
}

impl Camera {
    pub fn station_is_placeholder(&self) -> bool {
        self.station_code.to_ascii_uppercase().starts_with("XX")
    }
    /// RTSP address with a placeholder where the password goes. Never a real password.
    pub fn url_with_placeholder(&self) -> String {
        format!(
            "rtsp://{}:CAMERA_PASSWORD@{}:{}{}",
            self.user, self.address, self.rtsp_port, self.stream_path
        )
    }
    /// RTSP address with no user name or password at all.
    pub fn url_plain(&self) -> String {
        format!("rtsp://{}:{}{}", self.address, self.rtsp_port, self.stream_path)
    }
}

impl Site {
    pub fn frame_period_ms(&self) -> f64 {
        1000.0 / self.video.fps
    }
    pub fn rms_cameras(&self) -> Vec<&Camera> {
        self.cameras.iter().filter(|c| c.run_rms).collect()
    }
}

/// Read a site file's text. The error is a plain sentence with the line number.
pub fn parse(text: &str, source: &str) -> Result<Site, String> {
    toml::from_str::<Site>(text).map_err(|e| {
        let mut msg = format!("{source} could not be read: {}", e.message());
        if let Some(span) = e.span() {
            let line = text[..span.start.min(text.len())].matches('\n').count() + 1;
            msg = format!("{source}, line {line}: {}", e.message());
        }
        msg.push_str(
            "\n(Run `stationkit example` to see a complete, correct site file to copy from.)",
        );
        msg
    })
}

#[derive(Debug, Default)]
pub struct Findings {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl Findings {
    fn err(&mut self, s: impl Into<String>) {
        self.errors.push(s.into());
    }
    fn warn(&mut self, s: impl Into<String>) {
        self.warnings.push(s.into());
    }
}

pub fn parse_ipv4(s: &str) -> Option<[u8; 4]> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    let mut out = [0u8; 4];
    for (i, p) in parts.iter().enumerate() {
        if p.is_empty() || p.len() > 3 || !p.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        out[i] = p.parse().ok()?;
    }
    Some(out)
}

pub fn parse_cidr(s: &str) -> Option<([u8; 4], u32)> {
    let (a, b) = s.split_once('/')?;
    let ip = parse_ipv4(a)?;
    let bits: u32 = b.parse().ok()?;
    if bits > 32 {
        return None;
    }
    Some((ip, bits))
}

fn in_subnet(ip: [u8; 4], net: ([u8; 4], u32)) -> bool {
    let a = u32::from_be_bytes(ip);
    let n = u32::from_be_bytes(net.0);
    let mask = if net.1 == 0 { 0 } else { u32::MAX << (32 - net.1) };
    a & mask == n & mask
}

fn station_code_ok(s: &str) -> bool {
    s.len() == 6
        && s[..2].chars().all(|c| c.is_ascii_uppercase())
        && s[2..].chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

/// Check everything that can be checked without hardware. Errors stop `build`; warnings do not.
pub fn validate(s: &Site) -> Findings {
    let mut f = Findings::default();
    let w = s.sensor.width_px as i64;
    let h = s.sensor.height_px as i64;

    // Site
    if !(-90.0..=90.0).contains(&s.site.latitude) {
        f.err(format!("[site] latitude {} is not between -90 and 90 degrees.", s.site.latitude));
    }
    if !(-180.0..=180.0).contains(&s.site.longitude) {
        f.err(format!("[site] longitude {} is not between -180 and 180 degrees (west is negative).", s.site.longitude));
    }
    if !(-500.0..=9000.0).contains(&s.site.height_m) {
        f.err(format!("[site] height_m {} metres is not a plausible height above sea level.", s.site.height_m));
    }
    if (s.site.latitude.abs() < 1e-9) && (s.site.longitude.abs() < 1e-9) {
        f.warn("[site] latitude and longitude are both 0: is the position filled in?");
    }

    // Pointing
    if !(0.0..360.0).contains(&s.pointing.azimuth_deg) {
        f.err(format!("[pointing] azimuth_deg {} must be from 0 up to (not including) 360, degrees east of true north.", s.pointing.azimuth_deg));
    }
    if !(0.0..=90.0).contains(&s.pointing.elevation_deg) {
        f.err(format!("[pointing] elevation_deg {} must be between 0 (horizon) and 90 (straight up).", s.pointing.elevation_deg));
    }

    // Sensor and video
    if w < 16 || h < 16 || w > 20000 || h > 20000 {
        f.err(format!("[sensor] picture size {w} x {h} is not plausible."));
    }
    if !(s.sensor.pixel_um > 0.0 && s.sensor.pixel_um < 50.0) {
        f.err(format!("[sensor] pixel_um {} must be the pixel size in micrometres (2.0 for the IMX678).", s.sensor.pixel_um));
    }
    if !(s.video.fps > 0.0 && s.video.fps <= 1000.0) {
        f.err(format!("[video] fps {} must be a positive frame rate.", s.video.fps));
    }
    let codec = s.video.codec.to_ascii_uppercase().replace(['.', ' ', '-'], "");
    if codec != "H264" {
        f.err(format!(
            "[video] codec is {:?}. RMS's accurate capture path only handles H.264 (interfaces.md section 3); set the camera to H.264 and write \"H.264\" here.",
            s.video.codec
        ));
    }
    if !(s.video.bitrate_mbps > 0.0 && s.video.bitrate_mbps < 1000.0) {
        f.err(format!("[video] bitrate_mbps {} must be the camera's stream bit rate in megabits per second.", s.video.bitrate_mbps));
    }
    let period = if s.video.fps > 0.0 { 1000.0 / s.video.fps } else { f64::NAN };
    if !(s.video.exposure_ms > 0.0) {
        f.err("[video] exposure_ms must be the camera's night exposure in milliseconds.");
    } else if s.video.exposure_ms > period + 1e-6 {
        f.err(format!("[video] exposure_ms {} is longer than one frame ({:.1} ms at {} fps), which a video camera cannot do.", s.video.exposure_ms, period, s.video.fps));
    } else if s.video.exposure_ms < 0.5 * period {
        f.warn(format!("[video] exposure_ms {} is under half a frame. The timing light then gives poor results (timelight README, 'short exposures'); GMN sets the exposure to the whole frame ({:.0} ms).", s.video.exposure_ms, period));
    }
    match s.sensor.readout_ms {
        Some(r) if !(r >= 0.0 && r <= period + 1e-6) => f.err(format!(
            "[sensor] readout_ms {r} must be between 0 and one frame period ({period:.1} ms)."
        )),
        None => f.warn("[sensor] readout_ms is not given: the sensor's row readout time is unknown, so RMS is told 0 (rows spread over the whole frame). Measure it (two timing lights, or the maker's figure) and add it."),
        _ => {}
    }

    // Timing pulse
    let p = s.timing.pulse_ms;
    if !(p > 0.0 && p < 1000.0) {
        f.err(format!("[timing] pulse_ms {p} must be between 0 and 1000 milliseconds."));
    } else if period.is_finite() {
        let frames = p / period;
        let frac = frames - frames.floor();
        if frames < 1.0 + s.video.exposure_ms / period - 1e-9 {
            f.err(format!("[timing] pulse_ms {p} is shorter than one frame plus the exposure ({:.0} ms); timelight then cannot tell how bright 'fully on' is. 100 ms suits 25 fps.", period + s.video.exposure_ms));
        }
        if (frac - 0.5).abs() > 0.25 {
            f.warn(format!(
                "[timing] pulse_ms {p} is {frames:.2} frame periods. The rule in interfaces.md is a whole number of frames plus about a half (100 ms at 25 fps, 117 ms at 30 fps); near a whole number the timing light loses precision."
            ));
        }
    }
    if !s.timing.pulse_measured {
        f.warn("[timing] pulse_measured is false: pulse_ms is the design value, not a measurement. Measure it once on the PPS line and set pulse_measured = true.");
    }

    // Network
    let net = parse_cidr(&s.network.subnet);
    if net.is_none() {
        f.err(format!("[network] subnet {:?} should look like 192.168.10.0/24.", s.network.subnet));
    }
    let mut seen_ip: HashSet<String> = HashSet::new();
    for (label, a) in [("hub_address", &s.network.hub_address), ("base_address", &s.network.base_address)] {
        match parse_ipv4(a) {
            None => f.err(format!("[network] {label} {a:?} is not an address like 192.168.10.2.")),
            Some(ip) => {
                if let Some(n) = net {
                    if !in_subnet(ip, n) {
                        f.err(format!("[network] {label} {a} is outside the subnet {}.", s.network.subnet));
                    }
                }
                if !seen_ip.insert(a.clone()) {
                    f.err(format!("[network] {label} {a} is used twice."));
                }
            }
        }
    }

    // RMS options
    if !matches!(s.rms.protocol.as_str(), "udp" | "tcp") {
        f.err(format!("[rms] protocol {:?} must be \"udp\" or \"tcp\".", s.rms.protocol));
    } else if s.rms.protocol == "tcp" {
        f.warn("[rms] protocol is tcp. RMS issue #1120: with newer GStreamer, TCP gave drifting timestamps; the maintainers advise udp.");
    }
    if s.rms.gst_queue_size == 0 || s.rms.gst_queue_size > 1000 {
        f.err(format!("[rms] gst_queue_size {} must be between 1 and 1000 frames.", s.rms.gst_queue_size));
    }
    if s.rms.gst_decoder.trim().is_empty() || s.rms.gst_decoder.contains(';') {
        f.err("[rms] gst_decoder must be a GStreamer element name such as avdec_h264.");
    }
    if s.rms.camera_group_name.contains(';') {
        f.err("[rms] camera_group_name must not contain ';' (RMS cuts everything after it).");
    }
    if !(s.rms.jpeg_mb > 0.0) || !(s.rms.per_camera_overhead_gb >= 0.0) {
        f.err("[rms] jpeg_mb must be positive and per_camera_overhead_gb zero or more.");
    }

    // Cameras
    if s.cameras.is_empty() {
        f.err("No [[camera]] sections: describe at least one camera.");
    }
    if s.cameras.len() > 5 {
        f.warn(format!("{} cameras described; the unit has C1 to C5.", s.cameras.len()));
    }
    let mut names = HashSet::new();
    let mut codes = HashSet::new();
    for c in &s.cameras {
        let n = if c.name.is_empty() { "(no name)".to_string() } else { c.name.clone() };
        let at = format!("camera {n}:");
        if !names.insert(c.name.clone()) {
            f.err(format!("{at} the name is used twice."));
        }
        if c.name.is_empty() || c.name.len() > 16 || !c.name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_') {
            f.err(format!("{at} the name must be short, letters and digits only (C1 to C5)."));
        } else if !["C1", "C2", "C3", "C4", "C5"].contains(&c.name.as_str()) {
            f.warn(format!("{at} interfaces.md names the cameras C1 to C5."));
        }
        match parse_ipv4(&c.address) {
            None => f.err(format!("{at} address {:?} is not an address like 192.168.10.11 (no rtsp://, no user name, no password here).", c.address)),
            Some(ip) => {
                if let Some(nw) = net {
                    if !in_subnet(ip, nw) {
                        f.err(format!("{at} address {} is outside the subnet {}.", c.address, s.network.subnet));
                    }
                }
                if !seen_ip.insert(c.address.clone()) {
                    f.err(format!("{at} address {} is already used by another device in this file.", c.address));
                }
            }
        }
        if c.rtsp_port == 0 {
            f.err(format!("{at} rtsp_port must not be 0 (usually 554)."));
        }
        if !c.stream_path.starts_with('/') {
            f.err(format!("{at} stream_path {:?} must start with / (for example /stream1).", c.stream_path));
        }
        if c.stream_path.contains(';') {
            f.err(format!("{at} stream_path contains ';'. RMS cuts every setting at ';' (it treats the rest as a comment), so the address would be broken."));
        }
        if c.stream_path.chars().any(|ch| ch.is_whitespace() || ch == '"') {
            f.err(format!("{at} stream_path must not contain spaces or quotes."));
        }
        let lower = c.stream_path.to_ascii_lowercase();
        if c.stream_path.contains('@') || lower.contains("password=") || lower.contains("pwd=") || lower.contains("pass=") {
            f.err(format!("{at} stream_path seems to contain a password. Never put passwords in the site file; the generated files carry a placeholder the operator fills in on BASE."));
        }
        if c.user.is_empty() || c.user.contains([':', '@', '/', ';', ' ']) {
            f.err(format!("{at} user {:?} must be a plain user name (no : @ / ; or spaces).", c.user));
        }
        if !station_code_ok(&c.station_code) {
            f.err(format!("{at} station_code {:?} must be two capital letters and four letters or digits, e.g. US00A2 (GMN's format). Use XX0001 to XX0005 until GMN issues codes.", c.station_code));
        } else if !codes.insert(c.station_code.clone()) {
            f.err(format!("{at} station_code {} is used twice; every camera is its own GMN station.", c.station_code));
        } else if c.station_is_placeholder() && c.run_rms {
            f.warn(format!("{at} station_code {} is a placeholder. Uploads stay off until GMN issues a real code.", c.station_code));
        }
        if !(c.lens_mm > 0.5 && c.lens_mm < 500.0) {
            f.err(format!("{at} lens_mm {} must be the focal length in millimetres.", c.lens_mm));
        }
        if c.offset_right_deg.abs() > 90.0 || c.offset_up_deg.abs() > 90.0 {
            f.err(format!("{at} offsets must be within 90 degrees of the boresight."));
        }
        if !(c.gamma >= 0.2 && c.gamma <= 5.0) {
            f.err(format!("{at} gamma {} must be between 0.2 and 5 (1.0 = linear; RMS's convention: recorded = light^gamma, so a typical camera curve is 0.45).", c.gamma));
        }
        if !c.gamma_measured {
            f.warn(format!("{at} gamma_measured is false: the brightness response is assumed, not measured. A wrong value biases the timing light by milliseconds (interfaces.md section 3)."));
        }

        // Rectangles and polygons
        let g = &c.timing_glow;
        let mut rects: Vec<(&str, &Rect)> = vec![("timing_glow", g)];
        if let Some(p) = &c.timing_patch {
            rects.push(("timing_patch", p));
        }
        if let Some(p) = &c.background_patch {
            rects.push(("background_patch", p));
        }
        for r in &c.mask_rects {
            rects.push(("mask_rect", r));
        }
        for (label, r) in &rects {
            if r.width <= 0 || r.height <= 0 {
                f.err(format!("{at} {label} has width {} and height {}; both must be positive.", r.width, r.height));
            } else if !r.touches(w, h) {
                f.err(format!("{at} {label} ({}) lies entirely outside the {w} x {h} picture. Rectangles are left,top,width,height in pixels from the top-left corner.", r.arg()));
            } else if !r.inside(w, h) && (*label == "timing_patch" || *label == "background_patch") {
                f.err(format!("{at} {label} ({}) runs off the {w} x {h} picture; timelight needs it fully inside.", r.arg()));
            } else if !r.inside(w, h) {
                f.warn(format!("{at} {label} ({}) runs off the picture; only the part inside is masked.", r.arg()));
            }
        }
        if g.width > 0 && g.height > 0 && g.top > h / 10 {
            f.warn(format!("{at} timing_glow starts at row {}. interfaces.md puts the timing light at the top edge, because RMS takes a frame's time as its top row.", g.top));
        }
        if let Some(p) = &c.timing_patch {
            if p.width > 0 && p.height > 0 {
                if !g.contains(p) {
                    f.err(format!("{at} timing_patch ({}) must lie inside timing_glow ({}).", p.arg(), g.arg()));
                }
                if p.width * p.height < 25 {
                    f.warn(format!("{at} timing_patch is under 25 pixels; timelight's README asks for at least 5 x 5, better 10 x 10."));
                }
            }
        } else {
            f.warn(format!("{at} timing_patch is not given yet. After the first picture from the camera, choose an evenly lit square of at least 10 x 10 pixels inside the glow and add it."));
        }
        if let Some(b) = &c.background_patch {
            if b.width > 0 && b.height > 0 && g.overlaps(b) {
                f.warn(format!("{at} background_patch overlaps timing_glow; it should be dark, near the glow but not lit by it."));
            }
        } else {
            f.warn(format!("{at} background_patch is not given yet. Choose a dark patch near the glow, not lit by it and out of the sky (it is masked too)."));
        }
        for (i, poly) in c.mask_polygons.iter().enumerate() {
            let pl = if poly.label.is_empty() { format!("mask_polygon {}", i + 1) } else { format!("mask_polygon {:?}", poly.label) };
            if poly.points.len() < 3 {
                f.err(format!("{at} {pl} has {} points; a polygon needs at least 3.", poly.points.len()));
                continue;
            }
            if poly.points.iter().any(|p| !p[0].is_finite() || !p[1].is_finite()) {
                f.err(format!("{at} {pl} has a point that is not a number."));
                continue;
            }
            let all_out = poly.points.iter().all(|p| p[0] < 0.0) || poly.points.iter().all(|p| p[0] > w as f64)
                || poly.points.iter().all(|p| p[1] < 0.0) || poly.points.iter().all(|p| p[1] > h as f64);
            if all_out {
                f.err(format!("{at} {pl} lies entirely outside the {w} x {h} picture. Points are [x, y] in pixels from the top-left corner."));
            }
            let mut area2 = 0.0;
            for k in 0..poly.points.len() {
                let a = poly.points[k];
                let b = poly.points[(k + 1) % poly.points.len()];
                area2 += a[0] * b[1] - b[0] * a[1];
            }
            if area2.abs() < 1.0 {
                f.err(format!("{at} {pl} has no area (its points are in a line)."));
            }
        }
    }
    let rms_count = s.cameras.iter().filter(|c| c.run_rms).count();
    if !s.cameras.is_empty() && rms_count == 0 {
        f.warn("No camera has run_rms = true, so no RMS settings are generated.");
    }
    f
}
