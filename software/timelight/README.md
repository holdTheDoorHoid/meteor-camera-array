# timelight

Measures how far a camera's recorded frame timestamps are from the true time
each frame was exposed, using the timing light (T1–T5): an LED at the top edge
of the picture that the GPS pulse switches on at the start of every UTC second.
It works directly from the files GMN's station software (RMS) saves.

Follows `docs/interfaces.md` **version 0.2** (section 3, video; section 4,
time, the timing light and where the analyser gets its frames; section 5, the
`cam_time_offset` record). Nothing here has been tried on real hardware or on
files written by a real RMS station. Every number below comes from simulated
data; see "What has and has not been checked" near the end.

---

## Part 1: in plain language

**The idea.** The LED comes on at the exact start of every second and stays on
for about a tenth of a second. The camera takes 25 pictures a second, each
collecting light for a short time (its *exposure*). If the LED switched on
part-way through an exposure, that picture shows the LED only partly bright,
and how bright tells you how far into the exposure the second began. Over many
seconds this pins down, to a fraction of a millisecond, when each picture was
really taken. Compare that with the time RMS wrote for the picture: the
difference is the **offset**.

**The sign.** As in `interfaces.md`: a positive `offset_ms` means RMS's time
is *later* than the true middle of the exposure of the picture's **top row**.
To correct a time, subtract the offset.

**Working from RMS's files.** RMS can keep the camera's video exactly as the
camera sent it, in 30-second files (`raw_video_save: true` in its `.config`),
and always writes a small file with the time it gave every frame (FT files).
`timelight rms` reads both, matches each video frame to its RMS time the same
way RMS's own tools do, measures the light in every frame, and works out the
offset. It decodes the video itself; nothing has to be installed.

**One answer per session.** RMS reads the computer clock afresh every time it
(re)connects to the camera, so the offset can change at each reconnection.
The program finds those places (a jump in RMS's frame times, or RMS's frame
counter starting again) and gives a separate answer for each stretch
("session"). A session that is too short (under about 4 seconds, 100 frames)
or whose answer cannot be trusted gets no number, and the report says why.

**What it needs from you.**

1. The station's folder (or the folders with its `TimeFiles` and `VideoFiles`).
2. Where the light is: a short, wide rectangle on the LED's glow near the top
   edge (`--light`), and a nearby rectangle the LED does not light
   (`--background`).
3. **The camera's brightness response** (`--gamma 1` if the camera records
   brightness linearly, i.e. gamma is off; otherwise the measured value).
   This is required: a wrong or missing value gives a *confidently wrong*
   answer of a few milliseconds, which the data usually cannot reveal. Without
   it the program measures but withholds the number.
4. The **pulse length** (`--pulse-ms`, measured once on the GPS pulse line)
   and the **exposure time** (`--exposure-ms`, 40 at night) if known. Both
   make the answer much more robust.
5. If known, the sensor's **readout time** (`--readout-ms`). Or fit the
   optional second light at the bottom edge (`--light2`) and the program
   measures it.

**What it gives back.** Per session: the offset with an honest "give or take",
or a plain reason why there is none; the camera's true frame rate; drift and
scatter of the times; and the value for RMS's `camera_latency` setting,
labelled **"to be confirmed with the GMN team"** (see Part 3 for why). One
`cam_time_offset` record per session goes into a JSON Lines file.

**How good.** With a full-frame exposure, the pulse length given and a linear
camera: about 0.1 ms from one minute of video in the simulations, ten times
better than the 1 ms goal. Video compression adds a small error that does not
average away (about 0.05–0.2 ms in the simulations); the stated uncertainty
includes an allowance for it.

---

## Part 2: using it

Build: `cargo build --release` (uses the machine's sccache; incremental
compilation stays off). The program is `target/release/timelight`. Every
command has `--help`.

```
# Try it without a camera: a pretend station with three sessions
timelight simulate-rms --out demo
timelight rms demo --light 80,0,160,6 --background 80,40,160,6 \
    --pulse-ms 100 --exposure-ms 40 --gamma 1 --record offsets.jsonl

# A real station (RMS data folder for station US0001), one hour of one night
timelight rms ~/RMS_data/US0001 --from 2027-01-15T03:00:00Z --to 2027-01-15T04:00:00Z \
    --light 3200,0,400,8 --background 3200,60,400,8 --pulse-ms 100 --exposure-ms 40 \
    --gamma 1 --current-camera-latency 0.05 --camera C1 --record offsets.jsonl

# What kind of H.264 is this, can the built-in decoder read it, how fast?
timelight probe ~/RMS_data/US0001/VideoFiles/.../US0001_20270115_030012_345678_video.mkv
timelight decode-speed                 # 4K test stream, frames per second on this computer
```

RMS settings needed: `raw_video_save: true` (default false),
`save_frame_times: true` (the default), and keep the files long enough
(`video_days_to_keep`, `times_days_to_keep`). Decoding 4K takes about one
core per camera in real time (Part 4), so analyse a sample, e.g. one or two
minutes per hour, with `--from`/`--to`.

Rectangles are `left,top,width,height` in pixels. Make `--light` **a short,
wide strip** (a few rows) on the glow: with a rolling shutter each row is
exposed at a slightly different time, and a tall rectangle blurs the timing.
The program warns above 16 rows. The light's centre row is taken from the
rectangle and the correction from that row to the top row
(`readout × row / rows`) is applied and reported explicitly.

Exit codes: 0 every session gave an offset; 2 at least one did not (its
record has `offset_ms: null` and a `status`); 1 bad input (plain message).

### Other commands

- `estimate` works from a brightness list (CSV: `t`, `patch`, optional
  `background`, `frame`), as before. It now also needs `--gamma`.
- `extract` turns already-decoded frames (raw greyscale on standard input, or
  PNGs) into that CSV, as before.
- `decode FILE.mkv` writes the built-in decoder's frames as raw 8-bit
  greyscale to standard output, for other tools.
- `simulate`, `trial`: the brightness-list simulator and precision planner.
- `glow-study --out runs/glow-study`: the study of the timing light as a large,
  soft, out-of-focus glow (how big and how bright it may be, what it costs
  RMS's meteor and star detection, short calibration runs, pulse length).
  Rewrites every CSV table in that folder, `tables.md` (the same tables in
  Markdown) and the example pictures; takes about 35 minutes on 8 cores.
  `--quick` gives rough numbers in a few minutes; `--skip-compression`
  leaves out the H.264 check; `--only precision,faintest,sensitivity,compression`
  runs only the named slow parts (the quick parts always run, and
  `tables.md` then holds only what was run). The write-up that interprets the tables is
  `runs/glow-study/STUDY-timing-light-glow.md` (written by hand from the
  tables, so re-check its numbers after a re-run). Simulation only: RMS is
  not run; its FF statistics and thresholds are re-implemented per pixel in
  `src/glow.rs`.

  The glow model is an option of the brightness-list simulator
  (`SimParams::glow`, off by default, so nothing else changes): a uniform
  disc with a blurred edge, cut off by the picture's edge, summed by the
  analyser over the whole glow with the glow's own shape as weights (or over
  a plain rectangle), with pixel, row, frame and photon noise and the
  rolling-shutter delay of every row. The estimator can be told how such a
  summed light is spread over rows (`Settings::row_profile`, empty by
  default) and then models the rolling shutter across it. It works out the sum's brightness and
  noise frame by frame without drawing the 8 million pixels.

### If the built-in decoder cannot read a camera's video

Give an external decoder; `{}` is replaced by each video file, and it must
write raw 8-bit greyscale frames, every frame once, in display order, with the
luma codes unchanged:

```
timelight rms ... --decoder-cmd \
  "ffmpeg -v error -i {} -map 0:v:0 -fps_mode passthrough -vf extractplanes=y -f rawvideo -pix_fmt gray -"
```

`extractplanes=y` copies the Y plane without any range conversion, so
`--luma-range auto` stays correct; with a different command that converts
limited to full range, add `--luma-range full`. This ffmpeg line has not been
run here (there is no ffmpeg on this machine); the pipe itself is tested with
`timelight decode` standing in for ffmpeg.

---

## Part 3: RMS's files, precisely

Read from CroatianMeteorNetwork/RMS, branch `prerelease`, commit
**`b680dd842370634647d46870444caab6ca57d5b9`** (2026-11-24), through `gh api`
(not cloned, not run). Line numbers are for that commit.

### FT files (the time of every frame)

`RMS/Formats/FTfile.py`:

```
15:  FT_ENTRY_DTYPE = np.dtype([('frame', np.uint32), ('time', np.float64)])
29:      n_frames = int(np.frombuffer(data, dtype=np.uint32, count=1)[0])
33:      entries = np.frombuffer(data, dtype=FT_ENTRY_DTYPE, count=n_frames, offset=4)
75:          ft_file.write(struct.pack("I", n_frames))
79:              ft_file.write(struct.pack("I", frame_number))
80:              ft_file.write(struct.pack("d", timestamp))
```

So: a 32-bit unsigned count, then per frame a 32-bit unsigned frame counter
and a 64-bit float Unix time (seconds, UTC), **12 bytes per frame, no
padding**, native byte order (little-endian on every machine RMS runs on; the
reader assumes little-endian). Extra bytes after the stated count are ignored,
as RMS does; a file shorter than its count is skipped with a note. Times of 0
or less are dropped, as RMS's `readCaptureTimes` does.

Name and place, `RMS/BufferedCapture.py`:

```
2474:  base_time = UTCFromTimestamp.utcfromtimestamp(first_frame_timestamp)
2475:  ft_filename = base_time.strftime("FT_{}_%Y%m%d_%H%M%S.bin".format(self.config.stationID))
2476:  ft_subpath = os.path.join(self.config.data_dir, self.config.times_dir, base_time.strftime("%Y/%Y%m%d-%j/%Y%m%d-%j_%H"))
```

with `times_dir = "TimeFiles"` (`RMS/ConfigReader.py:295`). One file per block
of 256 frames (`BufferedCapture.py:2084`); a block cut short by a
disconnection is still written. The entries are `(total_frames,
frame_timestamp)` (`BufferedCapture.py:2153`); `total_frames` starts at 0 when
capture starts (`:1963`) and counts frames RMS processed (`:2429`). It is
**not** reset on reconnection, and frames the camera or network lost do not
advance it, so it cannot reveal lost frames; the times can.

### Raw video segments

`RMS/BufferedCapture.py`:

```
947:  segment_filename = segment_time.strftime("{}_%Y%m%d_%H%M%S_%f_video.mkv".format(self.config.stationID))
948:  segment_subpath = os.path.join(self.config.data_dir, self.config.video_dir, segment_time.strftime("%Y/%Y%m%d-%j/%Y%m%d-%j_%H"))
1198: "t. ! queue2 max-size-buffers=150 max-size-bytes=2097152 max-size-time=5000000000 ! "
1199: "h264parse ! "
1200: "splitmuxsink name=splitmuxsink0 async-finalize=true max-size-time={:d} muxer-factory=matroskamux"
```

with `video_dir = "VideoFiles"` (`ConfigReader.py:294`), `raw_video_save:
false` and `raw_video_duration: 30` in the template `.config` (lines 277,
281). The stream is the camera's H.264, copied after `rtph264depay !
h264parse` without decoding, into Matroska by GStreamer's `matroskamux`. The
name time is RMS's start time plus the running time of the segment's first
frame (`moveSegment`, lines 894–956); it uses the raw arrival time, while the
FT times are smoothed (`smoothPTS`), so the two differ by a few milliseconds.

### How RMS matches video frames to FT times

`RMS/Formats/FrameTimes.py`:

```
62:  CAPTURE_VIDEO_PATTERN = re.compile(r"^(?P<station>.+?)_(?P<time>\d{8}_\d{6}_\d{6})_video\.\w+$")
366:     return float(np.median(np.diff(capture_times)))
422:             times.append(cap.get(cv2.CAP_PROP_POS_MSEC)/1000.0)
435:     return times - times[0]
452:     tol = framePeriod(capture_times)/2
457:     nearest = np.where(np.abs(frame_times - before) <= np.abs(after - frame_times), before, after)
459:     matched = np.abs(nearest - frame_times) <= tol
```

A video frame's time is the time in the file name plus its presentation time
from the first frame; it takes the nearest FT time if that is within half the
median FT spacing, and otherwise keeps its own time (a frame RMS did not
process; the module's docstring, lines 15–18, says the video "can drop frames
the video keeps").

**What timelight does:** the same, with two differences. (1) Frames without
an FT time are left out, because only RMS's own times are being measured.
(2) Before snapping, the common difference between the name time and the FT
times is measured (circular mean over the segment) and taken out. When it is
small this changes nothing; when it is a sizeable part of a frame (the name
uses unsmoothed arrival time) RMS's per-frame snapping would assign some
frames to the neighbouring FT entry, and timelight notes it. Two video frames
claiming one FT time are both left out.

### Sessions

RMS's time origin is re-read at every (re)connection (gmn-software-notes §3).
A new session starts where, in the FT entries taken in file order:

- the frame counter does not go up by exactly one (RMS restarted, or an FT
  file is missing);
- the time does not advance;
- the time jumps by more than `--max-gap-s` (default 1 s), which is what a
  reconnection looks like (the counter carries on, the time jumps).

A reconnection shorter than 1 s would be missed; the per-session estimate
then usually reports `offset_jumped` (a change of the offset part-way). RMS's
log lines `Start time is ...` mark reconnections exactly; reading the log is
not implemented.

### The record (interfaces.md 0.2, section 5)

One JSON line per session. The fields 0.2 defines come first, in its order:

```
{"type":"cam_time_offset","t":"2027-01-15T08:01:23.744Z","camera":"C1","status":"ok",
 "offset_ms":52.040,"uncertainty_ms":0.124,"exposure_ms":39.999,"pulse_ms":100.000,
 "reference_row":0,"frames_used":989, ...}
```

`t` is the middle of the frames used. When `status` is not `ok`,
`offset_ms` and `uncertainty_ms` are `null`. Added fields: `gamma`,
`response_supplied`, `patch_row`, `rows`, `readout_ms`,
`readout_correction_ms`, `systematic_allowance_ms`, the estimator's
diagnostics (as before), and for `rms`: `source` (`"rms"`), `station`,
`session`, `session_start`, `session_end`, `session_began` (why the session
starts there), `ft_frames`, `video_frames_matched`, `video_files`,
`readout_source`, `readout_measured_ms`, `readout_measured_uncertainty_ms`,
`second_light_status`, `luma_range`, `camera_latency_add_s`,
`camera_latency_suggested_s`, `notes`.

### The RMS setting

From gmn-software-notes §(c) 9: new `camera_latency` = old `camera_latency` +
`offset_ms`/1000 (RMS subtracts `camera_latency` from its times,
`BufferedCapture.py:1252`). This assumes RMS's "frame time" means the middle
of the top row's exposure; RMS's rolling-shutter code says a frame's time is
its top row's but not whether start or middle of the exposure. Hence **"to be
confirmed with the GMN team"** on every printed value. RMS's
`frame_time_offset` has the opposite sign (true = timestamp + offset); the
report prints that value too. A single `camera_latency` cannot follow offsets
that change between sessions; the summary says when they do.

---

## Part 4: the decoder

The built-in decoder is Cisco's **OpenH264 2.7.0**, compiled from source by
the `openh264` crate (needs only the C/C++ compiler cargo already uses; `nasm`,
present on this machine, makes it faster). No system package is installed.

**What it handles**, from its source (`codec/decoder/core/src/au_parser.cpp`,
`decode_slice.cpp`, `plus/src/welsDecoderExt.cpp`): profiles Baseline, Main,
High (its README still says "Constrained Baseline", but the code parses CABAC,
B slices, 8×8 transforms and reorders B-frames for display); 4:2:0 or
monochrome; 8-bit; up to 36,864 macroblocks per picture, so **3840×2160
(32,400 macroblocks) fits**; any level (level limits only warn).

**What it cannot decode** (refused with a plain message by `rms` and
`probe`): interlaced video (`frame_mbs_only_flag = 0`), more than 8 bits per
sample (High 10), 4:2:2 or 4:4:4 colour, pictures over 36,864 macroblocks
(e.g. 4096×2304 is the limit), and slice groups (FMO). Its source notes that
**explicit weighted bi-prediction** in B-frames is not supported; `probe` and
`rms` warn when a stream uses it. H.265 is refused (interfaces.md requires
H.264).

**How it is checked here:**

- Constrained Baseline (CAVLC, no B-frames), 3840×2160, level 5.1: encoded
  here with OpenH264's encoder and decoded; every frame decoded cleanly.
- **High profile, CABAC, B-frames**: two phone videos found on this machine
  (720×1280, level 3.1, 531 of 1021 slices B; 420×420, 279 of 403 B),
  extracted from MP4 to raw H.264 in the scratch area and decoded with
  `probe`: all frames decoded cleanly. The pictures, put in display order by
  the decoder's own timestamps, change more smoothly than in decoding order,
  as they should. These were not 4K and not from a security camera.
- Each picture is matched to its frame through the decoder's input/output
  timestamp, not by output order, so reordering cannot mix up frames.

**Speed** (`timelight decode-speed`; Intel i5-8250U laptop, one core,
Constrained Baseline 3840×2160 test stream at 25 fps):

| bit rate | decoded frames per second | share of real time |
|---|---|---|
| 4 Mbit/s | 38 | 153 % |
| 8 Mbit/s | 33 | 131 % |
| 16 Mbit/s | 24 | 94 % |
| 40–70 Mbit/s | 11 | 44 % |

A real camera's High-profile CABAC stream will be somewhat slower per frame.
So: roughly one core per 4K camera for real-time decoding; sampling a minute
or two per hour costs a few percent of one core.

---

## Part 5: the synthetic RMS recording, and what has and has not been checked

`timelight simulate-rms` and the tests write a pretend station
(`src/rmssim.rs`):

**Imitated:** frames from the camera's own clock (30 ppm off); every row
exposed `readout × row / height` after the top one; the light on for the
pulse at every UTC second, as a soft glow; sky background; per-pixel noise
(4 codes); optional gamma; 0.5 % of frames lost before RMS (missing from video
and FT) and 0.3 % dropped by RMS (in the video only); RMS's FT time = true
mid-exposure of the top row + that session's offset + 1 ms scatter; the
video's own times following arrival with 3 ms scatter, rounded to 1 ms like
Matroska; segment name time differing from the FT time by up to 8 ms;
reconnections with a gap and a new offset, the counter carrying on; restarts
with the counter at 0; FT files of 256 frames, short at reconnections; video
segments starting at keyframes; names and hour folders exactly as above.

**Not imitated:** a real camera's H.264 (OpenH264's encoder writes
Constrained Baseline: CAVLC, no B-frames, while cameras send Main/High with
CABAC and sometimes B-frames); GStreamer's exact Matroska layout (timelight
writes EBML header, Info, Tracks with an `avcC` CodecPrivate, Clusters of
SimpleBlocks at each keyframe; it does not write SeekHead, Cues or Tags, and
real `matroskamux` output was not available to compare); RMS's own smoothing
of times; real network arrival behaviour; real sensor non-uniformity; a real
LED glow shape. Pictures are 160×90 to 320×180 for speed, not 4K.

**Checked against the simulation** (tests, `cargo test`): offsets of each
session recovered within 3 stated uncertainties (errors 0.00–0.19 ms with
stated 0.12–0.13 ms); sessions split at a reconnection and at a restart; a
3-second session reported as too short; readout time measured with two lights
(30.2 ± 0.2 ms, true 30); a camera gamma of 2.2 declared linear caught when
the exposure is given and the frame phase moves; external-decoder path giving
identical answers; truncated, damaged and H.265 files, missing video, wrong
rectangles, several stations: refused or skipped with plain messages.

**Found in the simulation:** compression makes partly lit frames a little too
bright or dark (about 0.1 % of the light's brightness), which shifts the
answer by 0.04–0.18 ms however long the recording. The `rms` command
therefore adds `0.003 × exposure` (0.12 ms at 40 ms) to the uncertainty
(`--compression-allowance`; record field `systematic_allowance_ms`). Real
cameras compress differently; measure it on the first unit.

**Not checked against real RMS output at all.** No FT file or raw video
segment from a real station was available. RMS's repository has no sample FT
or video files (its tests build FT files the same way timelight does;
`Tests/ExampleStationData/stations.tar.bz2`, 10 MB, was not downloaded and
by its readme holds station data for calibration). To check on the first real
station: `probe` one segment; run `rms` on two minutes and confirm that every
FT time is matched (`video_frames_matched` = `ft_frames`) and that the
sessions agree with RMS's log lines `Start time is ...`.

---

## Part 6: the method, precisely

### Model

Times in seconds, UTC. For frame number *n* (the camera's count):

- True mid-exposure of the **light's row**: `c_n = c0 + T·(n − n̄)`. The camera
  makes frames from its own crystal, so this is a straight line. `T` is the
  true frame period.
- Rolling shutter: row *r* is exposed `readout·r/rows` after row 0. The
  offset refers to **the top row** (interfaces.md 0.2):
  `offset_top = offset_light + readout·light_row/rows`. A global shutter is
  `readout = 0`. If the readout is not given and there is no second light, 0
  is used and the report says how much that may leave out.
- **Second light** (bottom edge, same pulse): each light's offset is measured
  at its own row; then `readout = (offset_1 − offset_2) · rows / (row_2 − row_1)`
  and `offset_top = offset_1 + readout · row_1/rows`, with the uncertainty
  propagated. A readout outside 0..one frame is reported as impossible and not
  used. If a readout is also given, the given one is used and a disagreement
  noted.
- LED: on during `[k, k+P)` for every whole second *k*.
- Lit fraction `f(c; E, P)` = share of the exposure window `[c − E/2, c + E/2]`
  during which the LED was on, computed exactly.
- Brightness (after subtracting the background patch's changes about its
  median, and undoing the stated gamma): `y_n = B + A·f(c_n; E, P) + noise`.
- Values at the saturation level (255) are treated as "at least 255", at 0 as
  "at most 0" (censored). For video, luma codes are first mapped to 0–255:
  limited range (16–235) is stretched, as the stream's header says
  (`--luma-range` overrides).
- Recorded timestamp: `τ_n = c_n + offset(t) + jitter`.

Unknowns: `c0, T, A, B`, and `E`, `P` unless given.

### Frame numbers, fit, uncertainty

Unchanged from before: frames are counted from the timestamps (RMS's frame
counter does not count lost frames, so it is not used); a scan over phase,
exposure and pulse, then Levenberg–Marquardt from the best starts with
censored values handled; outliers (> 6σ, at most 2 %) dropped; the offset is
the mean of `τ_n − c_n`. The uncertainty is the largest of the curvature
value, a profile scan of `c0` and a nuisance scan over exposure and pulse,
plus timestamp jitter `/√frames`, plus (for video) the compression allowance.

### Brightness response check (new)

Under the model the residuals of partly lit frames average to zero whatever
their lit fraction. The residuals are grouped into four bins of lit fraction;
if the bin means differ from zero by more than chance (score above
12 + 4 per bin, ignoring deviations below 0.3 % of the light's brightness),
the answer is withheld as `brightness_response_mismatch`. This catches an
undeclared gamma when the partly lit frames take many different lit
fractions (exposure given, or the frame phase moving); in the tests it caught
10 of 12 undeclared gammas from 0.7 to 2.2 (the two missed were off by 0.7
and 0.3 ms, exposure not given). It **cannot** catch it when the
phase hardly moves (only a few distinct lit fractions, which a slightly
different fitted exposure can imitate): there a gamma of 2.2 declared linear
still gives a confident 3.3 ms error. That is why the response must be
stated.

### When it refuses to answer

| status | what it means |
|---|---|
| `too_few_frames` | under 100 frames or 4 s (a short RMS session; or no video for the session) |
| `bad_timestamps` | timestamps not increasing, or not matching `--fps` |
| `led_not_visible` | the best flash explains too little of the brightness changes |
| `saturated` | most visibly or partly lit frames are clipped at 255 |
| `exposure_pulse_ambiguous` | neither given and the pulse is not longer than a frame |
| `phase_did_not_move` | uncertainty above `--max-uncertainty-ms` (default 10) |
| `ambiguous_whole_frames` | the timestamps cannot count frames, or a solution 1–2 frames away fits nearly as well, or parts disagree by whole frames |
| `offset_jumped` | parts of the session disagree by more than 5× their uncertainty (e.g. a reconnection shorter than `--max-gap-s`) |
| `ambiguous_whole_seconds` | the answer is too close to the edge of `--offset-min-ms`..`--offset-max-ms` |
| `brightness_response_unknown` | `--gamma` not given (new) |
| `brightness_response_mismatch` | partly lit frames do not follow the stated brightness response (new) |

### Achieved precision (simulated brightness lists)

Conditions unless stated: 25 fps, exposure = whole frame, pulse 100 ms, LED
adds 150 to a background of 20, noise 3 on the patch mean, 2 ms timestamp
jitter, camera clock +30 ppm, 1 % frames dropped, random phase. No compression
(see Part 5 for its extra error). "rms" is the actual error, "stated" the
median uncertainty given.

| case | results | rms error | 95 % of errors below | stated |
|---|---|---|---|---|
| **60 s, pulse length given** | 40/40 | **0.094 ms** | 0.18 ms | 0.097 ms |
| **10 min, pulse length given** | 10/10 | **0.036 ms** | 0.07 ms | 0.030 ms |
| 60 s, nothing given | 36/40 | 1.4 ms | 2.9 ms | 5.9 ms |
| 10 min, nothing given | 5/5 | 0.050 ms | 0.07 ms | 0.044 ms |
| 60 s, rolling shutter 30 ms, patch at bottom | 40/40 | 0.091 ms | 0.16 ms | 0.095 ms |
| 60 s, faint LED (40) and noise 8 | 30/30 | 0.59 ms | 1.1 ms | 0.75 ms |
| 60 s, 20 ms exposure, pulse given | 40/40 | 0.77 ms | 1.5 ms | 3.4 ms |
| 10 min, 20 ms exposure, pulse given | 10/10 | 0.031 ms | 0.06 ms | 0.024 ms |
| 60 s, 10 ms exposure, pulse given | 25/30 | 4.5 ms | 10 ms | 3.6 ms |
| 10 min, 10 ms exposure, pulse given | 9/10 | 0.24 ms | 0.44 ms | 0.59 ms |
| 60 s, 30 fps (pulse = exactly 3 frames) | 29/30 | 1.1 ms | 2.6 ms | 4.5 ms |
| 60 s, 30 fps, pulse 117 ms (3.5 frames) | 30/30 | 0.087 ms | 0.15 ms | 0.083 ms |

The test suite's sweep (144 recordings over exposure, rolling shutter, drift,
noise, drops, offsets −300..+400 ms, pulse given) checks that at least 85 %
give a result and that 60 % / 90 % / 97 % fall within 1 / 2 / 3 stated
uncertainties, with none worse than 5.

### Known limits

- **Brightness response**: see above. Automatic exposure and gain must be off.
- **Compression**: about 0.05–0.2 ms that does not average away (simulated).
- **Offset that is not steady**: a slow drift is followed and reported; a
  sudden change is usually caught (`offset_jumped`), a small one (3 ms) not
  always.
- **Clock curvature**: the camera clock is a constant rate within a session;
  for hour-long sessions, analyse pieces with `--from`/`--to`.
- **Readout time**: an error in it moves the result by `error × light_row/rows`
  (small for a light in the top rows).
- **Whole seconds**: the light repeats every second, so a clock wrong by whole
  seconds is invisible.

---

## Part 7: guidance for the hardware

**LED brightness.** Fully lit, the glow strip should read 150–230 of 255 over
a background of 10–30, with the night settings locked. Saturation is worse
than dimness.

**Light rectangle.** The glow is hundreds of pixels across; measure a strip a
few rows tall and as wide as the even part of the glow (e.g. 400 × 8). The
whole glow is still masked out of RMS's detection.

**Recording length.** With exposure = whole frame and pulse given, one minute
per session is plenty; sessions under 10 s are of little use.

**Pulse length.** A whole number of frames plus a half (100 ms at 25 fps;
117 ms or 150 ms at 30 fps), measured once and given with `--pulse-ms`.

**Second light.** At the bottom edge, same pulse, its own short strip and
background. It measures the readout time to about 0.2 ms in 40 s (simulated),
which is what RMS's `rolling_shutter_readout` needs.

**Bit rate.** Use a fixed, generous bit rate; compression error is the floor
of this method's precision (Part 5).

### Changes suggested to `interfaces.md` (0.2)

- §4 "Where the analyser gets its frames": the analyser now decodes H.264
  itself without a system package; "needs a video decoder on BASE" can go,
  with the decoder's limits (no interlace, 8-bit 4:2:0 only, ≤ 36,864
  macroblocks) added to the camera requirements.
- §4: the light rectangle recorded per camera should be a short, wide strip on
  the glow, separate from the (larger) mask rectangle.
- §5 record: list the fields `rms` adds (session start/end, station,
  `readout_source`, `systematic_allowance_ms`, `camera_latency_add_s`) and
  state that `t` is the middle of the frames used.
- §3: record each camera's exposure time and luma range (full/limited) along
  with gamma; give a fixed (CBR) bit rate.
- §7/§8: RMS's frame-time meaning (start or middle of the top row's exposure)
  is an open question to GMN; the `camera_latency` conversion depends on it.
- Keep RMS's logs: their `Start time is` lines would mark sessions exactly.

---

## Files

- `src/estimate.rs`: the estimator (now with the brightness response check and
  the systematic allowance). `src/model.rs`: lit fraction.
- `src/rms.rs`: FT files, RMS file names and folders, sessions, matching.
- `src/video.rs`: Matroska reading and writing, the built-in decoder,
  external decoders, rectangle means. `src/h264.rs`: H.264 headers.
- `src/station.rs`: the `rms` command. `src/rmssim.rs`: the pretend station.
- `src/sim.rs` (brightness-list simulator, `run_trials`, `par_map`),
  `src/extract.rs`, `src/series.rs`, `src/report.rs`, `src/timefmt.rs`,
  `src/rng.rs`.
- `src/glow.rs`: the timing light as a large out-of-focus glow (shape, the
  analyser's weighted sum, noise, rolling shutter) and RMS's FF statistics
  and thresholds per pixel. `src/glowstudy.rs`: the `glow-study` command.
  Their tests are unit tests in those files (`cargo test --lib glow`).
- `tests/rms.rs`: FT files in RMS's layout, the RMS path end to end, two
  lights, refusals. `tests/cli.rs`, `tests/failures.rs` (each refusal of the
  estimator, gamma), `tests/sweep.rs`, `tests/precision.rs`
  (`cargo test --test precision -- --nocapture` prints the table).

`TIMELIGHT_DEBUG=1` prints the profile scan, the response check and the
largest residuals to standard error.

Dependencies: `clap` (command line), `png` (PNG frames), `matroska-demuxer`
(reading .mkv), `openh264` and `openh264-sys2` (the decoder, compiled from
source; `openh264-sys2` only for the decoder's timestamp interface). No system
packages.
