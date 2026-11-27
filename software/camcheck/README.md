# camcheck

Bench test for network (RTSP) camera boards. It serves spec tests **T1** (does the
board really deliver 25 frames a second at full 4K?) and gives a first look at **T5**
(can the indoor computer keep up with five 4K streams?). See
`docs/four-camera-unit-spec.md` section 11.

One command connects to one or more cameras at once, receives their video for a set
time **without decoding it**, and writes a report saying, for each camera:

- what it delivers: codec (H.264 or H.265), picture size as written inside the video
  stream, and any frame rate the camera declares (in the stream and in its RTSP
  description);
- the frame rate it really runs at, and how many frames per second actually arrived;
- the gaps between frames (average, spread, shortest, longest, 1 % / 5 % / 50 % / 95 % /
  99 % points), both from the camera's own timestamps and from arrival times here;
- how fast or slow the camera's clock runs against this computer's (parts per million);
- missing frames, lost network packets, key-frame spacing, data rate (average and
  busiest second);
- **PASS or FAIL** against limits you set (defaults: at least 3840 x 2160, at least
  25.00 frames per second, no more than 0.1 % of frames missing, and the stream kept
  going for the whole run);
- how much processor time and memory camcheck itself used.

## Building

```
cd software/camcheck
cargo build --release        # program ends up in target/release/camcheck
cargo test                   # no camera and no internet needed
```

No system packages are needed. (Incremental compilation stays off, as on the rest of
this machine; sccache is used automatically.)

## Running it against a camera

First find the camera's RTSP address in its manual or web page. It usually looks like
`rtsp://admin:PASSWORD@192.168.1.11:554/stream1` (often `/stream1` or `/live/main` or
`/cam/realmonitor?channel=1&subtype=0`; the main stream, not the low-resolution sub
stream).

Quick look (a few seconds, writes nothing):

```
camcheck probe --url rtsp://admin:PASSWORD@192.168.1.11:554/stream1
```

Prints something like `cam1: H.264 (avc1.640033) 3840x2160  stream says 25.00 fps ...`.

Full measurement of one camera for five minutes:

```
camcheck measure --url C1=rtsp://admin:PASSWORD@192.168.1.11:554/stream1 --duration 5m --out bench-C1
```

Several cameras at once, from a camera list file `cameras.txt`:

```
# bench, 2026-12-01
C1 = rtsp://admin:PASSWORD@192.168.1.11:554/stream1
C2 = rtsp://admin:PASSWORD@192.168.1.12:554/stream1
C3 = rtsp://admin:PASSWORD@192.168.1.13:554/stream1
C4 = rtsp://admin:PASSWORD@192.168.1.14:554/stream1
C5 = rtsp://admin:PASSWORD@192.168.1.15:554/stream1
```

```
camcheck measure --cameras cameras.txt --duration 10m --out bench-five
```

Useful options (see `camcheck measure --help` for all):

| Option | Meaning |
|---|---|
| `--duration 10m` | how long to measure (`90`, `90s`, `5m`, `1h`). Use at least 5 minutes for a useful clock-drift figure. |
| `--warmup 2s` | time at the start that is not counted (default 2 s; cameras often send a burst at first). |
| `--min-resolution 3840x2160`, `--min-fps 25`, `--max-missing-percent 0.1` | the PASS / FAIL limits. |
| `--transport udp` | receive video as separate network packets instead of inside the connection. Shows real packet loss (see below). |
| `--frames-csv` | also write `frames-C1.csv` etc.: one row per frame with camera timestamp, arrival time (UTC), size and key-frame flag, for plotting. |
| `--jsonl` | also print one JSON line per camera to the screen, for other programs. The human summary then goes to the error stream. |
| `--user`, `--password` | credentials for cameras whose address has none. |

Ctrl-C stops early and still writes the report (the "Ran to the end" check then fails).

Exit status: 0 every camera passed, 1 at least one failed (or could not be reached),
2 the command itself could not run (bad option, unreadable file, ...).

## Reading the report

The output folder gets:

- `report.md` — for people. Opens in any text editor; looks best in a Markdown viewer
  (GitHub, VS Code, Obsidian...). It starts with the overall result, then one line per
  camera saying why it failed, then all the numbers side by side, then a "How to read
  this report" section explaining every row.
- `report.json` — every number, for programs. Top-level record has `"type":
  "camcheck_run"` and `"t"` (UTC start); each camera is a `"camcheck_camera"` record.
- `frames-<camera>.csv` — only with `--frames-csv`.

The numbers that matter most for T1:

- **Camera frame rate**: from the camera's own timestamps, counting missing frames as if
  present. This is what the frame-rate limit is checked against (rounded to two decimals,
  so a camera whose timestamps say 24.9996 counts as 25.00).
- **Missing frames %**: gaps in the camera timestamps of about two normal gaps or more.
- **Gap between frames, camera timestamps**: should be near-constant. A large spread
  means the camera's own frame timing is irregular, which matters for the timing light
  (T6).
- **Camera clock vs this computer**: drift in ppm. It assumes this computer's clock is
  right; run with the computer synchronised to GPS/NTP for a meaningful figure.

Times are UTC with millisecond digits, as `docs/interfaces.md` requires. Passwords are
replaced by `REDACTED` in every report, message and error; the user name is kept.

## What camcheck does not cover (yet)

- **No picture decoding.** So it cannot check exposure or gain locking, image content,
  or whether frames are corrupt inside; it only knows each frame's size, timestamp and
  whether it is a key frame. A camera that repeats an old picture with a fresh timestamp
  looks fine here.
- **Processor load is only the receiving cost.** GMN's RMS decodes every frame, which
  costs far more. The T5 answer needs RMS (or a decoder) running on the candidate PC.
- **Arrival time** is when the last network packet of a frame was handled here, which
  includes the network and this computer. It is not the exposure time. The timing light
  (T6, `software/timelight`) is what measures that.
- **TCP hides packet loss.** With the default `--transport tcp`, lost packets are resent
  by the network, so they show up as late frames rather than lost packets. Use
  `--transport udp` to see real loss (retina's UDP mode has no reorder buffer, so on a
  busy network out-of-order packets are counted as lost).
- **Missing frames are inferred from timestamp gaps.** If a camera drops a frame and
  stamps the next one as if nothing happened, camcheck cannot tell.
- Only the first video stream of each camera is measured. Audio and metadata streams
  are listed but ignored. MJPEG streams are not supported.
- Not yet tested against a real camera. Tested only against the mock camera in
  `tests/mock_rtsp/` (see below).

### What the automated tests cover

`cargo test` runs:

- unit tests for every statistic (mean, spread, percentiles, straight-line fit for drift,
  missing-frame counting, busiest-second data rate), for the analysis of synthetic frame
  lists (drops, drift through jitter, packet loss, repeated timestamps, tiny inputs), the
  PASS/FAIL rules, password removal, address and camera-file parsing, and time formats;
- end-to-end tests that run the real `camcheck` program against a small mock RTSP camera
  on 127.0.0.1. The mock answers DESCRIBE / SETUP / PLAY (with Basic password
  protection), and streams H.264 over the RTSP connection with real, bit-exact
  parameter sets (3840 x 2160 or 1280 x 720, 25 fps declared), key frames split into
  several packets, dropped frames, a lost packet, and timestamps that wrap around.
  The tests check codec, size, declared rate, measured rate, missing frames, lost
  packets, key-frame spacing, side-by-side report, JSON lines, CSV, that the password
  never appears anywhere, and that bad input gives a plain error (exit status 2).

Not covered by tests: **H.265** end to end (the parsing is retina's own and is
unit-tested there, but no H.265 parameter sets are built here), UDP transport, Digest
authentication (retina supports it; only Basic is exercised), real camera quirks, and
anything about picture content (the frames are filler bytes).

## Design choices

- **retina 0.4.22** (pure Rust RTSP client, used in production by Moonfire NVR) on
  **tokio**. It handles RTSP, Basic and Digest login, RTP over TCP and UDP, and
  reassembles H.264 **and H.265** frames, reading picture size and declared frame rate
  from the parameter sets. So no ffmpeg, no GStreamer and no system libraries are needed,
  and the whole measuring path is plain Rust.
- **Frame level, not packet level.** camcheck uses retina's reassembled frames. That
  gives exact frame timestamps, key-frame flags, sizes and lost-packet counts, but not a
  count of all packets received; "lost packets" is retina's count of sequence-number gaps.
- **The frame-rate check uses the camera's timestamps**, not the arrival count, so that
  dropped frames are judged only by the missing-frames limit and are not counted twice.
- Other dependencies: clap (options and help), serde / serde_json (JSON), url,
  jiff (UTC time formatting; already used by retina), libc (processor time). Process
  memory is read from `/proc`, so that figure is Linux only.
- `pretty-hex` is pinned to 0.4.1 in `Cargo.toml`: retina 0.4.22 does not compile with
  pretty-hex 0.4.3. Remove the pin when retina is updated.

## Pictures (snapshot)

`camcheck snapshot` exists but only prints that it is not available. It is the
place for a later "save one picture per camera as PNG" (useful for checking focus, the
timing-light patch position, and exposure). What it would need:

- an H.264 / H.265 **decoder**. Options: (a) link to FFmpeg's libavcodec, which needs the
  system packages `libavcodec-dev`, `libavformat-dev`, `libavutil-dev`, `libswscale-dev`
  (and `clang` for bindgen) at build time and the matching libraries at run time;
  (b) GStreamer with `gstreamer1.0-libav` or `gstreamer1.0-plugins-bad` (this machine's
  GStreamer has no H.264/H.265 decoder); (c) for H.264 only, `openh264` (the Rust crate
  builds Cisco's decoder from source, no system package, but no H.265);
- the frame data is already available inside camcheck (retina's `VideoFrame::data()`,
  with parameter sets from `VideoParameters`), so the decoder would be fed from the
  existing capture loop: wait for a key frame, decode it, write a 16-bit or 8-bit
  greyscale PNG (per `docs/interfaces.md` section 4) with the `png` crate.

None of these was installed for this version.

## Layout

| File | What it does |
|---|---|
| `src/main.rs` | options, help text, exit codes |
| `src/run.rs` | runs several cameras at once, writes report files |
| `src/capture.rs` | connects to one camera, records each frame's timestamp and arrival |
| `src/analysis.rs` | turns the frame list into the numbers |
| `src/stats.rs` | plain statistics |
| `src/report.rs` | PASS/FAIL rules, Markdown report |
| `src/procstat.rs` | camcheck's own processor and memory use |
| `src/redact.rs` | keeps passwords out of everything |
| `src/config.rs` | camera list file and `--url` parsing |
| `src/timefmt.rs` | UTC time and duration formats |
| `tests/e2e.rs`, `tests/mock_rtsp/` | end-to-end tests with a mock camera |
