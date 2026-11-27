# GMN station software (RMS) — notes for the hardware design

2026-11-26. Written from reading the source code and wiki only. Nothing here was
run, installed or tested. Text quoted from the repositories is reported as data.

**What was read**

| Repository | Branch | Commit | Date of commit |
|---|---|---|---|
| CroatianMeteorNetwork/RMS | `prerelease` (main reference below) | `b680dd842370634647d46870444caab6ca57d5b9` | 2026-11-24 |
| CroatianMeteorNetwork/RMS | `master` (the default branch; what a fresh install clones) | `59b74fcb7a77bd6ed819204b930dd4fdfcfb1c54` | 2026-09-08 |
| CroatianMeteorNetwork/RMS | `alpha2` (experimental, for context only) | `37e337877832e0d17f8e5f6f4062b0e3905142e9` | 2026-11-25 |
| wmpg/WesternMeteorPyLib | `master` | `73f726ed289a2c68b4faa8da73d2ec683a519726` | 2026-11-26 |

`prerelease` is 951 commits ahead of `master`. Several things that matter to us
(adjustable rolling-shutter readout time, `frame_time_offset`) exist **only on
`prerelease`**. Line numbers below are for `prerelease` unless marked `master`.
GMN wiki pages read: Main Page, Advanced RMS installations and Multi-camera
support, The complete how-to, Focusing a camera and the first tests, The last
steps, Announce your fancy new camera.

---

## (a) Summary in plain language

**Works for us as it is**

- **4K resolution is allowed.** Width, height and frame rate are plain settings
  in each camera's settings file. Nothing in the code fixes the picture size.
  Detection settings are scaled to the picture size automatically.
- **Network cameras over RTSP** are the normal case. The preferred capture
  method (GStreamer) stamps frames more carefully than the fallback (OpenCV).
- **Several cameras on one Linux computer** is supported: one folder and one
  settings file per camera, started by GMN's own scripts. Each camera is its own
  station with its own station code.
- **Masking the LED corner** is easy: a black-and-white picture (`mask.bmp`),
  same size as the camera image, black where RMS should ignore. The LED pixels
  are still recorded in all files; they are only hidden from detection.
- **Our analyser can get every frame with RMS's own time for it**: RMS can save
  the camera's video stream unchanged (`raw_video_save`) and a small file with
  the time it gave every frame (FT files, on by default). RMS's own tools already
  match video frames to those times, so the method is established.
- **Rolling-shutter correction exists** and is on in the standard settings. The
  newest version lets us tell it how fast our sensor reads out.
- **There is a per-camera timing correction setting** (`camera_latency`). Our
  timing light measures exactly the number that goes into it.

**Does not work as it is**

- **H.265 is not handled by the preferred capture method.** The GStreamer path
  is written for H.264 only. An H.265 camera would make RMS fall back silently
  to the method with poor timestamps. **The cameras must send H.264 at 4K, 25
  frames per second.** Many 4K boards default to H.265.
- **The standard camera-control tool will probably not drive our boards.** It
  speaks the protocol of the Xiongmai-type firmware used on the standard GMN
  camera. Whether the Smtsec IMX678 boards speak it is unknown. If not,
  exposure and gain have to be set with the board's own tools.
- **A 4K camera needs a lot of memory and disk.** About 4.3 GB of memory per
  camera just for RMS's two frame buffers, so over 21 GB for five, before
  decoding and detection. Each 10-second summary file is about 33 MB, roughly
  115 GB per camera per 10-hour night before old nights are deleted.
- **RMS's timing correction is one fixed number per camera**, and the start of
  the time scale is re-read from the computer clock every time the camera
  connection restarts. So the offset can jump at each reconnection and our
  analyser must measure it per session, not once.
- **The `master` branch** (what a fresh multi-camera install gets) lacks the
  adjustable rolling-shutter readout time.

**Unknown (the code does not settle it)**

- Whether anyone runs RMS above 1920×1080. Nothing in the code, issues or wiki
  shows it. The detection machine-learning filter was trained on IMX291/IMX307
  data only.
- Whether five 4K streams can be decoded and processed on one computer, and how
  much hardware decoding helps. RMS allows a hardware decoder to be named but
  ships with a software one.
- How fast the IMX678 reads out its rows at 25 frames per second on these boards.
- What GMN requires before data from a new sensor is used. The wiki asks only
  for a station code, position, a calibration and (if needed) a mask.

---

## (b) Answers, question by question

### 1. Resolution

- **Settings**: `[Capture]` section of `.config`: `width: 1280`, `height: 720`
  (`.config:168-169`), `fps: 25.0` (`.config:190`). The comment asks for the
  measured rate: "Please update the value here with the log's reported value"
  (`.config:187`). Code defaults are the same (`RMS/ConfigReader.py:241-248`);
  parsing at `ConfigReader.py:1085-1096` and `1238-1244` (only an upper cap of
  1,000,000 fps).
- **No fixed picture size in capture**: the frame size is read from the stream
  (`RMS/BufferedCapture.py:1486-1505`). If it differs from `width`/`height` RMS
  only warns: "smaller frames are zero-padded, larger ones abort capture"
  (`BufferedCapture.py:1495-1500`). So `width: 3840`, `height: 2160` must match.
- **Detection parameters scale with size**: `normalizeParameter` and
  `normalizeParameterMeteor` multiply by `width/720` and `height/576`
  (`ConfigReader.py:751-784`). The `.config` comments say distances are
  "rescaled to 720x576" (`.config:636-644`). Brightness thresholds
  (`k1`, `j1`, `.config:603-606`) are not scaled.
- **Downscaling options**:
  - `detection_binning_factor` (`.config:587-597`) — "only supported for
    videos, images, and vid files, but no FF files!" So it does **not** apply
    to live capture. The code confirms it is skipped for FF input
    (`RMS/Detection.py:1156`, `1516`, `1610`).
  - `video_scale_width` / `video_scale_height` and `video_crop`
    (`.config:149-165`; pipeline at `BufferedCapture.py:1162-1177`). GStreamer
    only. Scaling applies to everything RMS processes and keeps, including the
    FF files. The saved raw video stays at full size. This is the only way to
    make RMS work at, say, 1920×1080 from a 4K camera.
  - `roi_left/right/up/down` (`.config:171-175`): a crop.
- **Memory**: two shared buffers of 256 frames each, one byte per pixel
  (`RMS/StartCapture.py:993-1009`; 256-frame block at
  `BufferedCapture.py:2084`). At 3840×2160 that is 2 × 256 × 8.3 MB ≈ 4.25 GB
  per camera *(arithmetic)*. GStreamer queues hold up to `gst_queue_size: 100`
  decoded frames each (`.config:129-133`, pipeline at `BufferedCapture.py:1180-1187`);
  at 4K a full queue is about 1.2–2.5 GB *(arithmetic)*. Known memory trouble at
  1080p: issue #392 ("runs out of memory (All 32 GB of RAM…)" with flats on).
- **FF file format**: 256 frames per file, fixed (`BufferedCapture.py:2084`,
  `RMS/Formats/FFfits.py:212`). Four 8-bit images per file: maximum, frame
  number of the maximum, average, standard deviation (`RMS/Formats/FFStruct.py:30-33`,
  `CompressionCy.pyx:11` uses `uint8`). The frame-number image is 8-bit, which
  is why a file cannot hold more than 256 frames. FITS written uncompressed
  (`FFfits.py:40-52`). Disk planning assumes 4 bytes per pixel per FF file
  (`RMS/DeleteOldObservations.py:877`). Capture is reduced to 8-bit and, from a
  colour stream, the **green channel** is used (`BufferedCapture.py:2386-2389`).
  `bit_depth: 8` (`.config:177-178`).
- **Anyone above 1920×1080?** No evidence. Issues mention 1080p (#392, #200).
  The only larger size in the code is a still-image import for the Desert
  Fireball Network, 7360×4912 (`ConfigReader.py:890-896`), which is not video
  capture. Searches of issues and pull requests for "4K", "3840", "IMX678",
  "H.265" found nothing relevant.

### 2. Capture back-ends

- **Choice**: `media_backend: gst` (`.config:113-119`): `gst` (preferred, "the
  highest timestamps accuracy"), `cv2` ("poor timestamping performance"),
  `v4l2`. "If gst, or v4l2 return an error, the code reverts to cv2."
- **Fallback is silent in effect**: any GStreamer error switches to OpenCV
  (`BufferedCapture.py:1530-1533`, `1562-1572`). It is only logged and noted in
  the night's observation summary (`media_backend`, `BufferedCapture.py:1524`, `1568`).
- **Pipeline for an RTSP camera** (`BufferedCapture.py:1150-1208`):
  `rtspsrc buffer-mode=1 udp-buffer-size=… protocols=tcp|udp location=… ! rtph264depay ! h264parse ! tee`,
  then `queue ! <gst_decoder> ! queue leaky=downstream … ! [videoscale] [videocrop] videoconvert ! video/x-raw,format=<gst_colorspace> ! queue ! appsink`,
  and, if raw video is saved, a second branch
  `queue2 ! h264parse ! splitmuxsink … muxer-factory=matroskamux`.
- **H.264 vs H.265**: `rtph264depay ! h264parse` is hard-coded
  (`BufferedCapture.py:1159`, `1199`). **H.265 is not handled** on the GStreamer
  path. The same on `alpha2` (`BufferedCapture.py:1576` there). Only the
  camera-control tool knows H.265 exists (`Utils/CameraControl.py:335-336`).
  OpenCV would probably decode H.265, but with poor timestamps.
- **Hardware decoding**: not used by default. `gst_decoder: avdec_h264`
  (software); the comment lists `decodebin`, `avdec_h264`, `nvh264dec`
  (`.config:125-127`). Any GStreamer decoder element can be named here.
  `gst_colorspace: BGR` or `GRAY8` (`.config:121-123`).
- **Transport**: `protocol: tcp` (`.config:103-105`). Issue #1120 (closed
  2026-11-23): on newer GStreamer with TCP the timestamps were synthetic and
  drifted; the maintainers' answer was "`protocol: udp` and `media_backend: gst`
  are needed". With UDP, `udp_buffer_size` and `Scripts/UpdateBuffers.sh`
  (`.config:107-111`).
- **`device` line**: `device: rtsp://192.168.42.10:554/user=admin&password=&channel=1&stream=0.sdp`
  (`.config:101`). This is the standard GMN camera's URL form; ours will be
  whatever the Smtsec board uses. The camera-control tool takes the IP address,
  user and password out of this line (`CameraControl.py:1001-1013`).

### 3. Timestamps

**How a frame gets its time (GStreamer path)**

1. When the pipeline starts, RMS reads the computer clock just before the
   PAUSED state: `start_time = time.time()` (`BufferedCapture.py:1001-1003`).
2. It subtracts the per-camera constants:
   `self.start_timestamp = start_time - (camera_buffer/fps + camera_latency)`
   (`BufferedCapture.py:1252`).
3. For every frame it takes the GStreamer presentation timestamp (PTS)
   (`BufferedCapture.py:593`), smooths it with a running straight-line fit that
   follows the least-delayed frames (`BufferedCapture.py:354-554`, explanation
   at `446-459`), and sets `timestamp = start_timestamp + smoothed_pts`
   (`BufferedCapture.py:626-634`). Issue #1120 notes the two running-time terms
   cancel, so it is simply start time plus smoothed PTS.
4. With `rtspsrc buffer-mode=1` the PTS follows the arrival time of packets at
   the computer, not a time from the camera (maintainer comment on #1120: "the
   pts representing the arrival time at the entrance gate").

So: **computer clock read once at connection, plus smoothed arrival times, minus
a fixed latency.** No camera clock and no GPS are involved. The origin is re-read
at every reconnection (`BufferedCapture.py:1879-1882` reset, then
`createGstreamDevice` again).

- **OpenCV path**: `timestamp = time.time()` at the moment the frame is read
  (`BufferedCapture.py:640-644`).
- **FF file time** = time of the first frame of its 256-frame block
  (`BufferedCapture.py:2141-2149`, `2443-2453`), written into the file name to
  the millisecond (`RMS/Compression.py:203-223`), e.g.
  `FF_XX0001_20261126_031415_926_….fits`. Frames inside an FF file are timed
  as first-frame time plus frame number divided by `fps`.
- **Correction constants per camera**: `camera_buffer: 1` (frames) and
  `camera_latency: 0.05` (seconds) (`.config:192-211`), formula
  "corrected_timestamp = timestamp - camera_buffer / fps - total_latency" and
  "If timestamps are late, increase latency. If early, decrease latency."
  The values were set for "RPi4, IMX291, 720p @ 25 FPS, VBR". Pull request #257
  (which introduced PTS timing): "Cameras of other types have not been evaluated."
- **`frame_time_offset`** (`prerelease` only, `.config:232-239`): added to
  frame times "when the frames of a recording are read for processing", for
  videos and image sequences, **"not to FF files, whose times are their
  names"**. Sign: "the true time of a frame is its timestamp + frame_time_offset".
- **Accuracy claimed**: nothing stated in `prerelease`. The `alpha2` branch,
  tested against a camera that embeds its own capture time in each frame, says
  of the current method: "stock -13.1 ppm / 20 ms" peak-to-peak over a 25-minute
  run, versus 1.8 ms for its improved method (`alpha2` `BufferedCapture.py:84-97`).
  The maintainer also mentions "a slight step error after reconnects" (#1120).
- **What it needs of the computer clock**: no requirement stated in code or
  wiki. RMS records which clock service runs (systemd-timesyncd, chrony, ntpd)
  and its reported error each night (`RMS/Formats/ObservationSummary.py:429-520`,
  chrony at `702-715`). `time_server` (`.config:61-62`) is only used for that
  check when no service is found. The multi-camera script sets the time zone to
  UTC (`Scripts/MultiCamLinux/add_GStation.sh:184`).

### 4. Rolling shutter

- **In RMS detection**: `deinterlace_order` (`.config:217-221`): `-2` = global
  shutter (no correction), `-1` = rolling shutter (correction on). The template
  `.config` sets `-1`; the code default when the line is missing is `-2`
  (`ConfigReader.py:277`).
- **`rolling_shutter_readout`** (`prerelease` only, `.config:223-230`): time in
  seconds to read all rows. `0` (default) means "the rows to be read over the
  whole frame period (the original RMS correction)". Formula: point time =
  "frame time + readout*row/rows". Crops are accounted for.
- Code: `RMS/Routines/RollingShutterCorrection.py:28-49` (readout in frames),
  `66-114` (crops), `143-166` (correction). Convention: "The time of a frame is
  the time of its first (top) row" (line 4). Applied to each meteor centroid in
  `Detection.py:1508-1520`. On `master` the correction always assumes the whole
  frame period (`master` `Detection.py:1441-1445`).
- **What it needs to be told**: only the readout time, and whether the image was
  cropped. It must be "measured, e.g. against another camera with a global
  shutter", or taken as "the row time of the sensor mode times the number of
  rows" (`RollingShutterCorrection.py:12-18`).
- **Wiki**: do not flip or mirror the picture in the camera's settings; turn the
  camera physically instead, because RMS corrects for the rolling shutter
  (page "Focusing a camera and the first tests").
- **Platepar**: no rolling-shutter field found in `RMS/Formats/Platepar.py`.
- **WesternMeteorPyLib**: no rolling-shutter correction found in
  `wmpl/Trajectory/Trajectory.py`, `CorrelateRMS.py`, `Formats/ECSV.py`,
  `Formats/RMSJSON.py`. It takes the times RMS wrote. It does fit a timing
  offset per station by default: `estimate_timing_vel` "True by default"
  (`Trajectory.py:5409-5411`).

### 5. Mask

- File `mask.bmp` (`.config` key `mask`, default `mask.bmp`,
  `ConfigReader.py:287`, `1277-1278`), in the station's configuration folder
  (`MaskImage.py:134-140`; the multi-camera script copies one into each station
  folder, `add_GStation.sh:145`). A `mask.zip` holding `mask.bmp` also works
  (`MaskImage.py:105-119`, `168-174`).
- Format: an image, first channel used; **black (0) = ignore**, anything else =
  use (`MaskImage.py:184-187`, `213-214`). Masked pixels are replaced by the
  image average.
- **Size must equal the image exactly.** If not, the mask is skipped
  (`MaskImage.py:208-211`) or reset to "no mask" with a printed warning
  (`MaskImage.py:77-79`). The mask shipped with RMS is not 3840×2160.
- Where it applies: meteor detection on FF files, and the live fireball
  detector (`RMS/VideoExtraction.py:57-61`, `294-297`). Star extraction ignores
  stars near the mask edge (`RMS/ExtractStars.py:125-128`). The recorded data
  (FF files, raw video) are **not** masked, so the LED remains visible to us.
- **The GMN server can replace it**: with `mask_download_permissive: true`
  (`.config:822-823`) RMS downloads `mask_latest.bmp` from the server, if one
  exists there, over the local mask (`RMS/DownloadMask.py:132-146`).

### 6. Several cameras on one computer

- Wiki page "Advanced RMS installations and Multi-camera support" mostly points
  to installer scripts and Raspberry Pi 5 PDFs; it gives no limits.
- Scripts: `Scripts/MultiCamLinux/GRMSL_Install.sh` clones RMS (default branch,
  i.e. `master`) and runs `add_GStation.sh`, which asks for station codes and for
  each one (`add_GStation.sh:113-172`):
  - creates `~/source/Stations/<ID>/` with its own `.config` and `mask.bmp`;
  - creates `~/RMS_data/<ID>/` as that station's data folder;
  - sets `stationID`, `data_dir`, `extra_space_gb` = 20 GB × number of stations,
    and turns off `reboot_after_processing` (the default `true` would reboot the
    shared computer, `.config:89-90`);
  - adds a desktop autostart entry running
    `Scripts/MultiCamLinux/StartCapture.sh <ID>`, which runs
    `python -m RMS.StartCapture -c ~/source/Stations/<ID>/.config`
    (`StartCapture.sh:56-67`, `109`).
  - It assumes a desktop session (lxterminal, gnome settings).
- One SSH key is shared by all stations (`add_GStation.sh:174-183`).
- `GRMSUpdater.sh` stops all stations, updates and restarts them (cron).
- Staggered starts: `capture_wait_seconds`, `capture_wait_randomize`
  (`.config:402-406`). `postprocess_at_end` moves detection to the end of the
  night (`.config:408-413`). `num_cores` limits detection CPU (`.config:712-714`).
- **No stated limits** on how many cameras per computer, CPU or memory.

### 7. Hooks and access to frames

- **External script**: `external_script_run`, `external_script_path`,
  `external_function_name: rmsExternal`, `external_script_log`,
  `auto_reprocess_external_script_run` (`.config:64-84`). It is **a Python
  function**, imported and called in a separate process as
  `rmsExternal(captured_night_dir, archived_night_dir, config)`
  (`RMS/RunExternalScript.py:62-66`, `122-127`). It runs **once, at the end of
  the night**, after detection, archiving, upload queueing and timelapses
  (`StartCapture.py:1514-1534`), and after automatic reprocessing if enabled
  (`StartCapture.py:1739-1740`). Example: `Tests/SkeletonExternalScript.py`.
  `reboot_lock_file: .reboot_lock` delays the reboot while it works
  (`.config:92-96`). No hook runs during capture.
- **Raw video**: `raw_video_save: true`, `raw_video_duration: 30` seconds
  (`.config:276-281`). The camera's H.264 stream is copied without decoding into
  Matroska files `<station>_YYYYMMDD_HHMMSS_ffffff_video.mkv` under
  `<data_dir>/VideoFiles/YYYY/YYYYMMDD-DDD/YYYYMMDD-DDD_HH/`
  (`BufferedCapture.py:894-956`, name at `947-948`). The name time uses the same
  start time and PTS as the frames. Full resolution, before any RMS scaling or
  crop. Kept `video_days_to_keep: 2` days (`.config:341-342`).
- **Frame time files (FT)**: `save_frame_times: true` (on by default,
  `.config:250-251`). One file per 256-frame block,
  `FT_<station>_YYYYMMDD_HHMMSS.bin` under `<data_dir>/TimeFiles/…/`
  (`BufferedCapture.py:2465-2480`). Binary: a 32-bit count, then per frame a
  32-bit frame counter and a 64-bit Unix time (`RMS/Formats/FTfile.py:14-15`,
  `60-80`). These are the exact times RMS gave each processed frame. Kept
  `times_days_to_keep: 8` days (`.config:344-345`).
- **Matching video frames to FT times is an existing RMS method**:
  `RMS/Formats/FrameTimes.py:11-23` — the video's frames are timed "the time in
  its name plus the presentation time of the frame), each snapped to the FT
  entry within half a frame". It also warns the video can contain frames the
  processing dropped.
- **Individual frames**: `save_frames: true` saves single frames as JPEG or PNG
  (`frame_file_type`, `.config:253-267`), named
  `<station>_YYYYMMDD_HHMMSS_mmm_n.jpg` under `<data_dir>/FramesFiles/…`
  (`RMS/RawFrameSave.py:150-180`). The interval is
  `frame_save_aligned_interval`, default 5 s, "not exposed in .config" but read
  from it if present (`ConfigReader.py:389`, `1331-1333`;
  `BufferedCapture.py:1029-1047`). Setting it to one frame period would in
  principle save every frame, but at 4K that is untested and probably too slow.
  Frames are deleted after the timelapse unless `frame_cleanup: none`
  (`.config:256-258`).
- **FF files** keep, for each pixel, which of the 256 frames was brightest. For
  the LED patch this gives one "on" frame per 10 s, too coarse for our purpose
  but a free cross-check.
- **Closest to "every frame of a corner patch with RMS's time"**:
  `raw_video_save: true` + FT files, decoded by our analyser.

### 8. Camera control

- Module `Utils/CameraControl.py`, using the `python-dvr` library (`dvrip`,
  `CameraControl.py:76-80`): "control the IMX291 Cameras and possibly other IMX
  cameras that comply with the dvrip protocol and can be controlled from CMS"
  (lines 3-4). This is the Xiongmai "Sofia/DVRIP" protocol (CMS and XMEye
  software). Commands like `SetParam Camera ExposureParam LeastTime 40000`
  (lines 31-38).
- Settings are listed in `camera_settings.json` (sections `init`, `day`,
  `night`) and sent when `initialize_camera: true` (`.config:140-145`,
  `BufferedCapture.py:1363-1390`) or by `Scripts/RMS_SetCameraParams.sh`
  (`SwitchMode init` then reboot). Day/night switching with
  `continuous_capture` + `switch_camera_modes` (`.config:269-274`).
- **Prescribed night settings** (`camera_settings.json:2-70`;
  `Utils/setAllCameraParams.py:336-356`):
  - exposure fixed at 40 ms (`LeastTime` = `MostTime` = 40000 µs), i.e. the full
    frame period at 25 fps;
  - automatic gain on, gain limit 60 (`camera_settings.json`) or 70
    (`setAllCameraParams.py`); wiki: 15 for IMX307;
  - `DayNightColor: 2` (black-and-white mode in this firmware), `IRCUTMode: 0`;
    wiki says the IR-blocking filter is removed;
  - noise reduction off (`Day_nfLevel`, `Night_nfLevel` 0), DWDR off
    (`BroadTrends AutoGain 0`), defog off at night, anti-flicker off, no
    flip/mirror, `ElecLevel` (AE reference) 60;
  - H.264, VBR 4096 kbit/s, GOP 2, 25 fps, 720P (`camera_settings.json:11-20`);
  - gamma is not set on the camera; `gamma: 1.0` in `.config:180-181` tells RMS
    what the camera delivers ("Usually 0.45 or 1.0").
- **Other makers' boards**: will only work if the board's firmware answers the
  DVRIP protocol (Xiongmai/XMEye-type, normally TCP port 34567). Nothing in RMS
  mentions Smtsec, Hi3519DV500 or Hi3516CV610. Not settled; to check on a
  sample. Experimental branches add ONVIF control (`ONVIF-support`,
  `Utils/CameraControlONVIF.py`) and OpenIPC "science camera" firmware that
  embeds each frame's capture time and exposure in the video (`alpha2`,
  `.config` there lines 147-150 and 330-345; tested on GK7205V200/IMX307).
  Neither is in `prerelease`.

### 9. New hardware

- No sensor-type field, no list of approved sensors, no acceptance test in the
  code. Sensor-related settings are only `bit_depth`, `gamma`, `fps`,
  `deinterlace_order`, `rolling_shutter_readout`, `fov_w/fov_h`.
- Things tuned on the standard camera: `ml_filter: 0.85` "only optimized on
  moderate field of view images and IMX291 and IMX307 data" (`.config:695-699`);
  `camera_latency` defaults (`.config:197-200`); detection thresholds.
- RMS reports the camera's firmware version and model each night if it can read
  them (`camera_information`, `camera_firmware_version` in the observation
  summary).
- Wiki "The last steps": before data is used, config with station code and
  position, a mask if needed, and a calibration (platepar) after the first clear
  night. Newer RMS also fits the calibration itself (`auto_calibration: true`,
  `.config:825-864`). Nothing about sensor approval.

### 10. Station code and upload

- Wiki "The last steps": e-mail the GMN coordinator (address on that page) with
  country, short camera description, coordinates, SSH public key and pointing.
  Code format: two-letter country code plus four characters (e.g. `US00A2`).
- Upload: each morning by SFTP to `gmn.uwo.ca` with the SSH key
  (`.config:426-477`; `RMS/UploadManager.py` uses paramiko). `upload_mode`
  chooses how much is sent; normal mode sends FF files with detections and
  fireball clips (100–500 MB at 720p; about 9 times the pixels at 4K).
- **Five cameras = five stations**: the multi-camera script gives each its own
  station code, folder and settings (`add_GStation.sh:85-172`).
  `camera_group_name` groups them on the weblog (`.config:58-59`).

---

## (c) What this means for our design

**Camera board**

1. **Require H.264 at 3840×2160, 25 fps on the main stream.** Test it on each
   sample board. H.265-only boards are not usable with RMS's good timing path.
   Check the board can hold a fixed bit rate high enough for star fields.
2. **Exposure and gain must be fixable from the board's own interface** (web
   page, ONVIF or vendor tool), because RMS's control tool probably cannot reach
   it. Test on the samples whether the board answers DVRIP (port 34567); if it
   does, RMS's tool may work.
3. Set the board like GMN's: exposure = frame period (40 ms), black-and-white
   mode, noise reduction, DWDR, defog, anti-flicker and flip/mirror off.
   Measure its gamma and put it in `gamma`.
4. **Keep the picture unflipped in firmware**; rotate cameras physically if the
   nose needs it, so the top of the image is the first row read.
5. Ask for the IMX678 readout mode used at 25 fps (row time × rows), or measure
   it (point 7 below).

**Timing-light analyser**

6. **Input**: the `.mkv` raw video (`raw_video_save: true`) plus FT files for
   RMS's time of every frame. Match video frames to FT entries the same way
   RMS's `FrameTimes.py` does. Our analyser must decode H.264 at 4K; that needs
   a decoding library on BASE (a system package; owner's decision). Running it
   on samples (some minutes per hour) rather than continuously keeps CPU down.
   Raw video for five 4K cameras is large; keep only what the analyser needs.
7. **Put the LED in a top corner** (first rows read). RMS defines a frame's
   time as its top row, so a top-row patch measures RMS's offset directly. A
   second LED patch at the bottom edge would also measure the sensor's readout
   time, which is exactly what `rolling_shutter_readout` needs.
8. **Report per capture session**, not one number per camera: RMS re-reads its
   time origin from the computer clock at every reconnection. Detect sessions
   from the RMS log (`Start time is …`) or from jumps in the FT times.
9. **Sign conventions differ.** Ours: positive `offset_ms` = recorded time later
   than true. RMS `frame_time_offset`: true = timestamp + offset (opposite
   sign). RMS `camera_latency`: increase it when timestamps are late. Our
   result maps to the RMS setting as: new `camera_latency` = old `camera_latency`
   + `offset_ms`/1000, assuming RMS's "frame time" means the middle of the
   top row's exposure (to confirm with GMN). The analyser should print the
   suggested `camera_latency` value.
10. A fixed `camera_latency` cannot correct drift. If our analyser finds drift
    within sessions (as #1120 reported over TCP), use `protocol: udp` and
    report the drift to GMN.
11. Masks must be exactly 3840×2160 with the LED rectangle black. Set
    `mask_download_permissive: false`, or ask GMN not to replace it.

**Indoor computer (BASE)**

12. **Memory**: plan at least 6–8 GB per camera *(estimate: 4.25 GB fixed
    buffers plus decode queues and detection)*, so 32–48 GB for five, and
    consider lowering `gst_queue_size`. To be measured with `camcheck`.
13. **Decoding**: five 4K H.264 streams in software is heavy. Choose a computer
    whose GPU has a GStreamer H.264 hardware decoder and test it by naming it in
    `gst_decoder`. Use `gst_colorspace: GRAY8` to save conversion work.
14. **Disk**: FF files are about 33 MB each, about 115 GB per camera per
    10-hour night, ~575 GB per night for five, plus raw video. Several
    terabytes, and set `capt_dirs_to_keep` / quotas accordingly.
15. **Clock**: RMS uses the computer's clock directly. BASE must follow HUB's
    GPS time (chrony recommended; RMS reads chrony's error into its nightly
    summary).
16. **Software**: use the multi-camera scripts' layout but switch to the
    `prerelease` branch (for `rolling_shutter_readout`). One RMS process per
    camera; set `reboot_after_processing: false`; stagger starts with
    `capture_wait_seconds`. Our own hooks: either a three-line Python
    `rmsExternal` that starts our Rust program at the end of the night, or a
    separate service watching `TimeFiles` and `VideoFiles`, which avoids any
    Python of ours.
17. Five cameras at one site are five GMN stations with five codes.

---

## (d) Questions for the GMN team

1. Has anyone run RMS at 3840×2160 or above? Any known problems with memory,
   detection speed, the machine-learning filter or the server?
2. Would you accept data from IMX678 cameras at 4K, and what do you want to see
   first (test nights, comparison with a standard camera, calibration quality)?
3. Should a 4K camera run at full resolution, or use `video_scale_width/height`
   to process at a lower size while keeping raw video?
4. Is H.265 support planned for the GStreamer capture path?
5. What exactly does an RMS frame timestamp represent: start, middle or end of
   the top row's exposure?
6. We can measure each camera's true offset with a GPS-driven LED. Would you
   want those measurements, and is `camera_latency` the right place for them?
   Would a time-varying correction be welcome?
7. Is the per-frame-timestamp work on `alpha2` (OpenIPC science firmware) meant
   for other boards? Is a Hi3519DV500 or Hi3516CV610 port of interest?
8. What readout time should `rolling_shutter_readout` use for an IMX678 board at
   25 fps, and would you accept a value measured with two timing LEDs?
9. Which branch should a new multi-camera station run: `master` or `prerelease`?
10. Recommended computer for five 4K cameras: memory, CPU, GPU decoder, disk?
11. Do five cameras at one site need five station codes, and can they share one
    SSH key and one `camera_group_name`?
12. Can you avoid pushing a server mask over our LED mask, or include the LED
    patch in any mask you make?
13. How much upload per night is acceptable from five 4K cameras? Should we use
    `upload_mode` 2 or 3?
14. Is a camera that cannot be configured through DVRIP (settings fixed by its
    own web page) acceptable?
