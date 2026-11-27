# stationkit

Turns one **site file** into everything needed to bring up the five-camera meteor
station on day one, so that when the hardware arrives the set-up is a checklist and
not a research project. Follows `docs/interfaces.md` version 0.2.

**Nothing it writes has been tried on real hardware.** Every step of the generated
checklist is marked UNVERIFIED. stationkit itself never touches a camera, HUB, BASE
or the network, never edits RMS's own files, and never writes a password.

## Build and run

```
cd software/stationkit
cargo build --release            # the program is target/release/stationkit
cargo test                       # no hardware, no network

stationkit example --out site.toml       # filled-in example for the first unit
stationkit check site.toml               # mistakes and placeholders, in plain words
stationkit build site.toml --out kit     # write the kit
stationkit stamps --help                 # RMS frame times for timelight (see below)
```

Exit status: 0 done, 1 the site file has problems, 2 the command could not run.
Dependencies: `clap`, `serde`, `toml`. No system packages. Incremental compilation
stays off (machine-wide rule); sccache is used as configured.

## The site file

TOML. `stationkit example` writes a complete, commented one (Philadelphia test site,
latitude 39.95, longitude -75.16, pointing north 40 degrees up, 8 mm lenses on IMX678,
placeholder addresses in 192.168.10.x). Sections:

| Section | Holds |
|---|---|
| `[site]` | name, latitude, longitude (east positive), `height_m` above **mean sea level** |
| `[pointing]` | boresight `azimuth_deg`, `elevation_deg` |
| `[sensor]` | model, `width_px`, `height_px`, `pixel_um`, optional `readout_ms` (leave out while unknown) |
| `[video]` | `fps`, `codec` (must be H.264), `bitrate_mbps`, night `exposure_ms` |
| `[timing]` | GPS pulse `pulse_ms`, `pulse_measured` |
| `[network]` | `subnet`, `hub_address`, `base_address` |
| `[rms]` | optional: `camera_group_name`, `gst_queue_size`, `gst_decoder`, `protocol`, `stagger_seconds`, and two estimate-only assumptions (`jpeg_mb`, `per_camera_overhead_gb`) |
| `[[camera]]` | `name`, `address`, `rtsp_port`, `stream_path`, `user`, `station_code`, `lens_mm`, offsets, `gamma`, `gamma_measured`, `run_rms`, `timing_glow`, optional `timing_patch` and `background_patch`, any number of `[[camera.mask_rect]]` and `[[camera.mask_polygon]]` |

Pixel rectangles are `{ left, top, width, height }` from the top-left corner; polygon
points are `[x, y]`. `gamma` uses **RMS's convention** (recorded = light^gamma, so 1.0 is
linear and a typical camera curve is 0.45); stationkit converts it for timelight, whose
`--gamma` is the inverse. Unknown names in the file are refused (catches typos).

`check` separates **errors** (must fix; `build` writes nothing) from **warnings**
(placeholders and risks: unmeasured pulse, assumed gamma, placeholder station codes,
unknown readout time, glow not at the top edge, pulse near a whole number of frames).

## What `build` writes

| File | What it is | What the operator still does by hand |
|---|---|---|
| `day-one-checklist.md` | 18 steps from "plug in one camera on the bench" to "five stations overnight" and the morning after; each names the tool, the command and a good result. | Everything in it. |
| `rms/<C>/settings.config` | The RMS settings for that camera, in RMS's own format, every line with its reason (see below). | Change the matching lines in `~/source/Stations/<code>/.config`; fill in `CAMERA_PASSWORD`; `chmod 600`. |
| `rms/<C>/mask.bmp` | The RMS mask: timing glow, timing and background patches, rectangles and polygons black. | Copy into the station folder. |
| `rms/<C>/checklist.md` | Short per-camera list, including how to update `camera_latency` from timelight. | |
| `cameras.txt` | camcheck's camera list (`C1 = rtsp://address:port/path`, no credentials). | Give the password with `--user/--password`, or a private copy. |
| `commands.md` | camcheck and timelight command lines with the real option names, per camera. | Install `ffmpeg`/`ffprobe` on BASE (owner's decision). |
| `time/hub/config.txt.add`, `time/hub/gpsd`, `time/hub/chrony.conf` | HUB: UART + PPS overlay, gpsd, chrony with NMEA (numbering) + PPS (placing), serving the head subnet, no internet servers. | Install `gpsd`, `gpsd-clients`, `chrony`, `pps-tools` (owner's decision); copy the files. |
| `time/base/chrony.conf` | BASE: HUB as the only server. | Install chrony; make sure systemd-timesyncd is off. |
| `time/test-procedure.md` | Commands whose output shows the time service works, and what good output looks like. | |
| `resources.md`, `darkness.csv` | Memory, files per night, raw video size, drive size, drive wear; hours of darkness every day of the year. | |
| `README.md` | Index, camera pointing table and the outstanding warnings. | |

Also by hand: installing RMS (GMN's multi-camera scripts, then `git checkout prerelease`),
running GMN's `add_GStation.sh` for each code, setting each camera's own web page
(H.264, size, rate, fixed exposure and gain, no flip, NTP from HUB), measuring the pulse
length, gamma and readout time, and e-mailing GMN for station codes.

### The RMS settings, and why

Size and rate (`width`, `height`, `fps`); `device` (the stream, with the placeholder
`CAMERA_PASSWORD`); `media_backend: gst` (the only path with careful timestamps);
`protocol: udp` (RMS issue #1120); `gst_colorspace: GRAY8`; `raw_video_save: true` and
`raw_video_duration: 30`; `save_frame_times: true` (FT files);
`camera_buffer: 1` and `camera_latency: 0.05` (initial; new = old + timelight's
`offset_ms`/1000); `deinterlace_order: -1` and `rolling_shutter_readout` (0 until the
readout is measured); `frame_time_offset: 0` (it does not apply to FF files);
`gamma`; `fov_w/fov_h`; `data_dir: ~/RMS_data/<code>` and the station folder
`~/source/Stations/<code>/` as `add_GStation.sh` lays them out; `extra_space_gb`
20 x stations; retention defaults; staggered `capture_wait_seconds`;
`reboot_after_processing: false`; `upload_enabled: false` while the code is a placeholder;
`mask_download_permissive: false` (so GMN's server cannot replace our mask).

## Checked against RMS's source

Read with `gh`/raw file pages, branch `prerelease`, commit
`b680dd842370634647d46870444caab6ca57d5b9` (2026-11-24); nothing cloned, run or installed.

Confirmed: every option name above and its section (`RMS/ConfigReader.py`
`parseSystem`, `parseCapture`, `parseUpload`, `parseCalibration`); defaults
`camera_latency 0.05`, `gst_queue_size 100`, `rolling_shutter_readout 0`;
the mask format (`RMS/Routines/MaskImage.py`: first channel, 0 = ignore, size must
match, loaded from the station's config folder, where a server download also lands);
the shipped `mask.bmp` (8-bit palette BMP, 1280 x 720, bottom-up, 3779 px/m; our
header matches its first 54 bytes byte for byte in a test); FT file layout
(`RMS/Formats/FTfile.py`: count, then 4-byte counter + 8-byte time, 12 bytes a frame);
raw video name and folders; RMS's capture horizon (`-5:26`, `RMS/CaptureDuration.py`);
the disk arithmetic (`RMS/DeleteOldObservations.py`); the multi-camera layout
(`Scripts/MultiCamLinux/add_GStation.sh`, `StartCapture.sh`).

Found beyond (or differing from) `docs/gmn-software-notes.md`:

- RMS reads `.config` in **strict** mode: a name twice in a section is an error, so the
  fragment's lines must replace existing ones, not be appended.
- RMS cuts **every** value at the first `;` (`removeInlineComments`), even without a space
  before it: a camera password or stream path containing `;` silently breaks `device`.
- At exactly 3840 x 2160 the frame buffers are padded to 3841 x 2161 (`RMS/Misc.py`
  `frameBufferShape`), 4.25 GB a camera.
- Three GStreamer stages each hold up to `gst_queue_size` decoded frames (not one).
- RMS's `gamma` is the encoding exponent (0.45 typical); timelight's `--gamma` is its inverse (2.2).
- A raw video frame's RMS time is the name time plus its presentation time, snapped to
  the FT entry within half a frame (`RMS/Formats/FrameTimes.py`); `stationkit stamps`
  does the same.

## `stationkit stamps`

timelight needs, for each decoded frame, the time RMS gave it. `stamps` reads the
station's FT files and one raw video's frame presentation times (from `ffprobe`) and
writes `stamps.csv` (`t` in Unix seconds, `snapped` 1/0) for `timelight extract
--timestamps`. Frames RMS dropped in processing keep the video's own time and are
counted on screen.

## Estimates: how they are made

`resources.md` states every assumption. Memory: two 256-frame buffers (always), three
full GStreamer queues (worst case), plus an assumed 1.5 GB per camera for decoder,
Python and detection and 4 GB for the system. Storage: FF files at RMS's own 4 bytes a
pixel, FT files, raw video at the configured bit rate, saved JPEG frames (assumed 1.5 MB);
drive sized for RMS's default retention on the longest night plus 25 %. Darkness: NOAA
declination series, Sun's centre at RMS's -5 deg 26 min, spherical Earth; expected within
a few minutes of a full ephemeris, not compared with RMS's own result.

For the example site: 13.8 h longest night, 8.0 h shortest, 3,989 h a year; memory
32.7 GB normal, 47.3 GB worst, 48 GB recommended; 19.9 GB and 1,543 files per camera-hour;
1.37 TB and about 106,000 files on the longest night for five cameras; a 10 TB drive for
RMS's default retention (6 TB with `capt_dirs_to_keep: 3`); about 400 TB written a year.

## Unverified

Everything that touches hardware or RMS at run time: whether the camera boards take
these settings; that RMS accepts the fragments and the mask (format checked against the
code and the shipped file only); whether GStreamer's RTSP source decodes percent-encoded
passwords; the Pi 5 UART device name, the `pps-gpio` overlay on the Pi 5, the NMEA offset
of 0.2 s; chrony's display of the noselect NMEA source; memory and disk figures (no 4K
RMS has been run); the JPEG size and bit rate; the solar model against RMS's own
calculation; `stamps` against real RMS files (tested on synthetic FT files only).

## Files

`src/site.rs` (site file and checks), `src/rmsconf.rs` (RMS fragment, per-camera list),
`src/mask.rs` (rasteriser, BMP writer), `src/tools.rs` (camcheck/timelight), `src/timesvc.rs`
(gpsd/chrony), `src/resources.rs`, `src/sun.rs`, `src/geom.rs`, `src/checklist.rs`,
`src/stamps.rs`, `src/example.rs`, `src/main.rs`. Tests: `tests/kit.rs` (23 tests).
