//! The filled-in example site file for the first unit.

pub const EXAMPLE: &str = r#"# Site file for stationkit: one file describes the whole station.
# Written by `stationkit example`. Edit the values, then run
#   stationkit check site.toml
#   stationkit build site.toml --out station-kit
#
# Pixel rectangles are { left, top, width, height } counted from the TOP-LEFT
# corner of the camera's picture, x to the right, y down. Polygon points are
# [x, y] in the same pixels. NEVER put a password in this file: the generated
# files carry the placeholder CAMERA_PASSWORD, filled in by hand on BASE.

[site]
name = "Unit 1, Philadelphia test site"
latitude = 39.95          # degrees, north positive
longitude = -75.16        # degrees, EAST positive (so west is negative)
height_m = 12             # metres above MEAN SEA LEVEL (not the raw GPS height)

[pointing]
azimuth_deg = 0           # boresight: degrees east of true north (0 = north)
elevation_deg = 40        # degrees above the horizon

[sensor]
model = "Sony IMX678"
width_px = 3840
height_px = 2160
pixel_um = 2.0
# readout_ms = 30         # time to read all rows top to bottom. UNKNOWN: leave
                          # out until measured; RMS is then told 0 (whole frame).

[video]
fps = 25.0
codec = "H.264"           # must be H.264 (interfaces.md section 3)
bitrate_mbps = 16         # main-stream bit rate set on the camera (assumed; check)
exposure_ms = 40          # night exposure set on the camera = whole frame at 25 fps

[timing]
pulse_ms = 100            # GPS pulse length. 100 ms = 2.5 frames at 25 fps.
pulse_measured = false    # set true once measured on the PPS line

[network]
subnet = "192.168.10.0/24"     # the head's network (placeholder)
hub_address = "192.168.10.2"   # HUB, the Raspberry Pi Compute Module 5 in the head (placeholder)
base_address = "192.168.10.3"  # BASE, the indoor computer (placeholder)

[rms]
camera_group_name = "Philadelphia unit 1"  # groups the stations on GMN's weblog
gst_queue_size = 100      # RMS default; lower it if BASE runs short of memory
gst_decoder = "avdec_h264"  # RMS default software decoder
protocol = "udp"          # RMS issue #1120: udp gives steadier timestamps
stagger_seconds = 15      # each station starts this much after the previous one
jpeg_mb = 1.5             # assumed size of one saved 4K JPEG (estimate only)
per_camera_overhead_gb = 1.5  # assumed memory for decoder, Python, detection (estimate only)

# ---- Cameras. Looking out from behind the unit: C1 upper left, C2 upper
# right, C3 lower left, C4 lower right. C5 is the spectral camera.
# Offsets (owner decision 13, 8 mm block): turn +-23.3, tilt +-12.1 degrees.

[[camera]]
name = "C1"
address = "192.168.10.11"   # placeholder
rtsp_port = 554
stream_path = "/stream1"    # main stream path from the camera's manual (placeholder)
user = "admin"              # user name only; the password is never written here
station_code = "XX0001"     # placeholder until GMN issues a code
lens_mm = 8.0
offset_right_deg = -23.3
offset_up_deg = 12.1
gamma = 1.0                 # brightness response, RMS convention: 1.0 = linear
gamma_measured = false
run_rms = true
timing_glow = { left = 3440, top = 0, width = 400, height = 300 }   # glow in the top-right corner (expected, not yet seen)
timing_patch = { left = 3780, top = 10, width = 40, height = 40 }   # evenly lit part of the glow, for timelight
background_patch = { left = 3340, top = 10, width = 40, height = 40 } # dark patch beside it, also masked

[[camera]]
name = "C2"
address = "192.168.10.12"
stream_path = "/stream1"
station_code = "XX0002"
lens_mm = 8.0
offset_right_deg = 23.3
offset_up_deg = 12.1
gamma = 1.0
timing_glow = { left = 3440, top = 0, width = 400, height = 300 }
timing_patch = { left = 3780, top = 10, width = 40, height = 40 }
background_patch = { left = 3340, top = 10, width = 40, height = 40 }

[[camera.mask_rect]]        # example: a neighbour's lit window (placeholder position)
left = 200
top = 1700
width = 300
height = 250

[[camera]]
name = "C3"
address = "192.168.10.13"
stream_path = "/stream1"
station_code = "XX0003"
lens_mm = 8.0
offset_right_deg = -23.3
offset_up_deg = -12.1
gamma = 1.0
timing_glow = { left = 3440, top = 0, width = 400, height = 300 }
timing_patch = { left = 3780, top = 10, width = 40, height = 40 }
background_patch = { left = 3340, top = 10, width = 40, height = 40 }

[[camera.mask_polygon]]     # example: roof edge along the bottom (placeholder shape)
label = "roof edge"
points = [[0, 2160], [0, 1950], [1800, 2040], [3840, 1980], [3840, 2160]]

[[camera]]
name = "C4"
address = "192.168.10.14"
stream_path = "/stream1"
station_code = "XX0004"
lens_mm = 8.0
offset_right_deg = 23.3
offset_up_deg = -12.1
gamma = 1.0
timing_glow = { left = 3440, top = 0, width = 400, height = 300 }
timing_patch = { left = 3780, top = 10, width = 40, height = 40 }
background_patch = { left = 3340, top = 10, width = 40, height = 40 }

[[camera.mask_polygon]]
label = "roof edge"
points = [[0, 2160], [0, 1990], [2000, 2050], [3840, 1960], [3840, 2160]]

[[camera]]
name = "C5"                 # spectral camera: same board, grating in front
address = "192.168.10.15"
stream_path = "/stream1"
station_code = "XX0005"
lens_mm = 8.0               # placeholder: C5's lens is not chosen
offset_right_deg = 0.0
offset_up_deg = 0.0
gamma = 1.0
run_rms = true              # whether GMN wants a grating camera is an open question
timing_glow = { left = 3440, top = 0, width = 400, height = 300 }
timing_patch = { left = 3780, top = 10, width = 40, height = 40 }
background_patch = { left = 3340, top = 10, width = 40, height = 40 }
"#;
