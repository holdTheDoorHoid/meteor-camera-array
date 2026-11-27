# Interface plan, version 0.8

2026-11-26. This is the working agreement between the hardware and the
software, so that both can be built at the same time. Anything built for this
project follows the names, units and formats here. Change this file first if
something has to change.

Read first: `../DECISIONS.md` (what the owner decided) and
`four-camera-unit-spec.md` (what the first unit must do).

**Changes in 0.2** (from the first round of building; sources in brackets):
video must be H.264 [gmn-software-notes]; timing lights go in a top corner,
optional second light at the bottom edge [gmn-software-notes]; the camera's
brightness response must be known and automatic exposure off [timelight];
pulse length rule and what the pattern cannot detect [timelight]; pulse must
be 3.3 V logic, which rules out one GPS candidate [head-electronics]; how a
camera offset is applied, and corrected offsets [skyplan]; record types and
the camera list file [camcheck]; new electrical names and the warm bay
[head-electronics].

**Changes in 0.3** (from the second round): camera angles follow the lens
actually bought [skyplan]; which way the brightness-response number is written
[stationkit]; video limits the built-in decoder imposes, and per-camera
settings to record [timelight]; the timing light is a short wide strip
[timelight]; light meter record types and block rule [lightmeter]; camera
password rule [stationkit]; two new tools.

**Changes in 0.4** (owner decision 15, first unit designed for −20 °C to
+50 °C): HUB is a Raspberry Pi Compute Module 5 on a carrier board, not a
Raspberry Pi 5; the warm bay (BAY) and its heater (`HEAT_BAY`) are not part of
the first unit; every part inside the head must be rated to −20 °C or colder,
or be listed as an exception; the head's power converter class is chosen after
the bench power test; new document `hardware/enclosure-and-wiring.md` with the
names of the mechanical parts.

**Changes in 0.5** (start of the third round): new section 9, the agreement
between the helper computer's program (`headctl`), the I/O board and the
nose: which way each control signal works, what happens when the helper
computer is off, sensor addresses, a power monitor on the I/O board, the
records `headctl` writes, and what the nose must provide for the lid, the
timing-light fibres, the window heaters and the grating.

**Changes in 0.6** (found while `headctl` and the I/O board were built):
`CAM_PWR_Cn` is the control line and `CAM_V12_Cn` the switched power; the
camera start-up spacing is done by the I/O board, not the program; how the
board holds its resting states; the timing-light current floor; what the
power limit is measured against; smaller clarifications in 9.3 and 9.4.

**Changes in 0.7** (start of the fourth round): new section 10, the
agreement for the mounting hardware, the timing-light tip study, the spectral
camera's optics and the I/O board's outline.

**Changes in 0.8** (end of the fourth round): new section 11 records what
the round found. **Where section 11 differs from sections 4, 9 or 10, section
11 is right**; the older text is left in place until the next full revision.

## 1. Parts of the system and their names

**Outdoor head**

| Name | What it is |
|---|---|
| C1–C4 | The four main 4K cameras. Looking out from behind the unit: C1 upper left, C2 upper right, C3 lower left, C4 lower right. |
| C5 | Spectral camera: same board as C1–C4 with a grating in front of the lens. |
| F1 | Fast bright-event camera (global shutter), plugged into the head hub. |
| L1 | Light meter: photodiode, wide-range amplifier, converter, small controller. |
| S1 | Cloud sensor (infrared thermometer) and rain sensor. |
| G1 | GPS receiver with a once-per-second pulse output ("PPS"). |
| T1–T5 | Timing lights: one at the top edge of the view of each of C1–C5. |
| HUB | Head hub: the small helper computer in the head. A Raspberry Pi Compute Module 5 (rated −20 to +85 °C) on a carrier board. It uses the same main chip as the Raspberry Pi 5, so pin numbers and software settings written for the Pi 5 carry over; this has not been checked on hardware. |
| SW | Network switch in the head. |
| PWR | Power stage: takes power from the cable, makes 12 V and 5 V, drives heaters and fan. |
| BAY | Warm bay: a small insulated, heated compartment inside the head for HUB and SW. **Not part of the first unit** (decision 15). Kept as a name for the product version, if it is designed for −30 °C. |
| NOSE | The machined front piece that holds C1–C5 and the ports for F1, L1 and S1 at their angles. |
| BOX | The bought weatherproof box behind the nose. |
| TRAY | The removable plate inside the box that carries HUB, SW, PWR and the small boards. |

**Indoors**

| Name | What it is |
|---|---|
| BASE | The supplied indoor computer. Runs GMN's software (RMS), one instance per main camera, plus our add-on programs. |
| INJ | Power sender that puts power on the one network cable. |

## 2. Geometry

- **Boresight**: the unit's centre line. Described by azimuth (degrees east of
  true north) and elevation (degrees above the horizon).
- **Camera offsets**: each camera's centre line relative to boresight, as
  (right-left, up-down) in degrees. Right and up are positive, looking out.
  **An offset is applied by turning first (right-left, about the unit's
  up-down axis), then tilting (up-down).**
- **Lens set**: the lenses and the nose that holds them. It is always an
  input, never a constant. **Decided for the first build (owner decision 13):
  8 mm lenses, two-by-two block, offsets turn ±23.3° and tilt ±12.1°, giving
  6° overlap at the middle of each shared edge** (less at the corners).
  Boresight for the first unit: azimuth 0° (north), elevation 40°. One 16 mm
  lens is bought as a sample; see `lens-options.md`.
- **The angles follow the lens actually fitted.** Those above are for a true
  8 mm lens. The main candidate lens (Commonlands CIL521) is 8.5 mm, which
  for the same 6° overlap needs **turn ±21.82°, tilt ±11.26°**. The nose is
  not cut until the lens is chosen.
- **Sensor**: Sony IMX678, 3840 × 2160 pixels of 2.0 µm (7.68 × 4.32 mm). Also
  an input, not a constant.
- Angles in degrees, lengths in millimetres, distances over ground in
  kilometres, heights above ground in kilometres.

## 3. Video

- **Main cameras must send H.264, not H.265**, at 3840 × 2160 and 25 frames a
  second. GMN's software handles only H.264 on its accurate capture path and
  silently falls back to a path with poor timestamps otherwise. A board that
  cannot do H.264 at 4K and 25 frames a second fails the bench test.
- Automatic exposure and automatic gain must be switched off for night use,
  and the settings recorded.
- The camera's brightness response ("gamma") must be known: either linear, or
  a measured value recorded in configuration. GMN's own setup assumes linear.
  **Which way the number is written:** site files record it the way GMN's
  software does, where pixel value = light raised to that number (1.0 is
  linear; ordinary video is about 0.45). Our timing analyser's `--gamma`
  option takes the inverse (1.0 linear; about 2.2 for ordinary video). The
  setup tool converts between them.
- **What the stream must be for our built-in decoder:** 8-bit, ordinary
  (progressive, not interlaced) H.264 in the usual colour format. A fixed data
  rate is preferred over a variable one.
- **Recorded per camera** alongside its settings: exposure time, gain, whether
  brightness values use the full or the limited video range, and data rate.
- **Camera passwords must not contain a semicolon**; GMN's settings file cuts
  every value at one.
- C5 (spectral) runs its own copy of GMN's software for capture, like the
  main cameras. Whether it is registered with GMN as a station is open.
- Raw video may be kept for a shorter time than GMN's default to reduce drive
  wear; the timing analyser only needs a few minutes per session.
- GMN's software version: the `prerelease` branch is needed for the
  adjustable row-by-row readout correction and the per-camera time offset.

## 4. Time

- All times are UTC. Timestamps in files are ISO 8601 with at least
  millisecond digits (`2026-11-26T03:14:15.926Z`) or seconds since
  1970-01-01 as a decimal number. Never local time.
- G1's pulse rises at the start of each UTC second and is **3.3 V logic**.
  (The Adafruit PA1616S gives 2.8 V and is not suitable without a level
  shifter; the u-blox MAX-M10S is the working choice.)
- HUB disciplines its clock from G1 (pulse plus serial time messages; `gpsd`
  and `chrony`) and serves time to BASE over the network. BASE never takes
  time from the internet when HUB is reachable.

### Timing light pattern

- T1–T5 are driven from G1's pulse through a simple buffer and driver. **No
  software is in the path.** Light on = pulse high. The driver's fixed delay
  (estimated under 25 millionths of a second) is measured once and recorded.
- **Pulse length: a whole number of frame periods plus about half a period**,
  and never an exact multiple. At 25 frames a second, 100 ms (2.5 frames) is
  right. At 30 frames a second it would be exactly 3 frames and must be
  changed (117 ms or 150 ms). The measured pulse length is recorded in
  configuration; the analyser is far more precise when given it.
- **Position: at the top edge of each camera's picture**, because GMN's
  software takes a frame's time to be the time of its top row. The reference
  row for "the time of a frame" is therefore **the top row**.
- Optional: a second light at the bottom edge of one camera, to measure the
  sensor's readout time directly.
- The light shows as a soft glow, expected to be some hundreds of pixels
  across, not a sharp patch. It should be shaped as **a short, wide strip
  along the top edge** (few rows tall), so it has one well-defined row
  position. Two rectangles are recorded per camera: the strip the analyser
  measures, and a larger one masked out of GMN's detection (`mask.bmp`, with GMN's remote mask updates turned
  off for that station).
- **What this pattern cannot do, by design:** it cannot detect a clock that is
  wrong by a whole number of seconds; it gives poor results with short
  exposures; and it gives a confidently wrong answer (about 3 ms) if the
  camera's brightness response is not what the analyser was told. A
  GPS-clocked counter on several lights would remove the first limit; it is
  noted as a possible later upgrade, not part of the first unit.

### Where the analyser gets its frames

- From GMN's own saved files: raw video (`raw_video_save`) plus the
  frame-time files GMN writes for every frame (FT files). The analyser
  measures each recording session separately, because GMN's software resets
  its time reference every time a camera reconnects.
- The analyser has its own built-in H.264 decoder, so nothing extra is
  installed on BASE for this. An outside decoder can be plugged in if a
  camera's stream is something the built-in one cannot read.
- GMN's log files are kept too: their "Start time" lines mark exactly where
  each session begins.

## 5. Data formats

Everything our own programs write is one of:

- **Reports for people**: Markdown (`.md`).
- **Records for programs**: JSON Lines (`.jsonl`), one JSON object per line,
  with a `"type"` field and a `"t"` timestamp field where time applies. A
  single whole-run summary may also be written as one JSON file (`.json`).
- **Tables**: CSV with a header row.
- **Pictures**: PNG (8- or 16-bit greyscale for measurements); SVG for charts.
- **Map outlines**: GeoJSON and KML.

Record types in use: `cam_time_offset` (timelight); `camcheck_run`,
`camcheck_camera`, `camcheck_probe` (camcheck); `lm`, `lm_pps`, `lm_event`,
`lm_status` (light meter); `hub_env`, `hub_power`, `hub_event` (headctl,
section 9). Each tool's README lists the fields it writes.

### Camera list file

One camera per line, `C1 = rtsp://address/path`. Passwords are never written
in reports or logs. Where the passwords are kept on BASE is not yet decided.

### Camera clock drift

Reported in parts per million. Positive means the camera's clock runs fast.

### Light meter records (L1 → HUB)

Firmware written, never run on a board.

- Sample rate 2,000 per second. The controller supplies the converter's
  clock, so the sample rate is tied to the controller's clock (76.8 MHz
  system clock, divided by 10 for the converter).
- Each `lm` block runs from one GPS pulse to the next, so it lines up with a
  UTC second. Lost samples are written as `null`, never filled in.
- The converter's fixed filter delay (about 0.317 ms by calculation, to be
  measured) is applied as a named constant, not hidden.
- The controller captures the arrival of each G1 pulse against its sample
  counter and reports it, so HUB can convert sample numbers to UTC.
- HUB writes JSON Lines: `{"type":"lm","t":<UTC of first sample>,"rate":2000,
  "raw":[...]}` in blocks of one second, plus `{"type":"lm_pps",...}` records
  with the measured pulse-to-sample alignment.
- Raw values are the converter's signed counts. Conversion to light units
  lives in a separate calibration file, never baked into the records. Lamp
  flicker is removed in software, not in the circuit.

### Timing offsets (analyser → anything that needs them)

`{"type":"cam_time_offset","t":...,"camera":"C1","status":"ok",
"offset_ms":...,"uncertainty_ms":...,"exposure_ms":...,"pulse_ms":...,
"reference_row":0,"frames_used":...}`

- A positive `offset_ms` means the recorded timestamp is later than the true
  time. This is the opposite sign to GMN's `frame_time_offset` setting.
- When the analyser cannot give a trustworthy answer, `status` says why and
  `offset_ms` is null. It never guesses.

## 6. Software layout

- Our own programs are written in Rust. GMN's software (Python) is used
  unmodified and is not part of this repository.
- `software/<name>/` — each program is its own Rust package with its own
  `Cargo.toml` for now.

| Package | Job | State on 2026-11-26 |
|---|---|---|
| `software/camcheck` | Bench-test a network camera board: real resolution and frame rate, dropped frames, timing jitter, data rate; several streams at once. | Built; tested only against a pretend camera. |
| `software/timelight` | The timing-light analyser and a simulator for testing it. Reads the video and frame-time files GMN's software saves. | Built; tested only against simulated data and synthetic copies of GMN's file layout. |
| `software/skyplan` | Geometry: camera offsets for a lens set, sky coverage, sharpness, window sizes, overlap with existing GMN stations, a 3D model of the nose. | Built; the nose model exports from OpenSCAD as one valid solid. It is a concept, not a drawing a machinist could work from. |
| `software/lightmeter` | Light meter firmware, logger and simulator. | Built; firmware compiles for the controller but has never run on one. |
| `software/headctl` | The program that runs on HUB: keeps the watchdog fed, reads the cloud, rain, air and power sensors, runs the window heaters and fan, switches camera power, writes records. Section 9. | Being written in the third round. |
| `software/stationkit` | From one site file: settings for GMN's software per camera, mask images, time setup, resource estimate, day-one checklist. | Built; nothing it produces has been tried on real hardware. |

- Every program: `--help` that a non-programmer can follow; exits with an
  error message, never a crash dump, on bad input; has automated tests that
  run with `cargo test` and need no hardware and no network.
- Incremental compilation stays off (machine-wide rule). No new system
  packages are installed without the owner's say-so; if a program needs one at
  run time, its README says which and why.
- No radio (Wi-Fi/Bluetooth) is used anywhere in the product.

## 7. Hardware layout

- `hardware/head-electronics.md` — block diagram, power budget, signal list,
  parts, bench plan and open risks for everything inside the head.
- `hardware/enclosure-and-wiring.md` — how the nose, box and tray go together,
  where each part sits, every cable, and the temperature rating of each part.
- Power over the cable: the cable, the indoor power sender (INJ) and the surge
  protector are specified for the highest class (IEEE 802.3bt Type 4). Whether
  the converter in the head must also be the highest class is decided after
  the bench power test; without the warm bay heater the head's estimated
  worst case is about 60 W at the cable end, between the two classes
  (about 51 W and 71 W). The layout proposes putting the converter outside
  the box if the lower class proves enough.
- **Temperature rule for the first unit:** every part inside the head is
  rated to −20 °C or colder and +60 °C or hotter, or it appears in the
  exceptions table in `hardware/enclosure-and-wiring.md` with the reason.
- Electrical names used across documents: `PPS` (G1 pulse, 3.3 V logic),
  `PPS_HUB`, `PPS_L1` (buffered copies), `TL_EN` (timing lights enable),
  `LED_T1`…`LED_T5`, `V_CABLE` (power arriving on the network cable), `V12`,
  `V5` (HUB), `V5A` (quiet 5 V for the light meter), `V3P3_T` (timing logic),
  `CAM_PWR_C1`…`CAM_PWR_C5` (HUB's control line for each camera's power),
  `CAM_V12_C1`…`CAM_V12_C5` (the switched 12 V going to each camera),
  `HEAT_EN` (window heaters), `HEAT_BAY` (warm bay heater; unused on the
  first unit), `FAN_EN`, `WDOG_KICK` (HUB "I am alive" signal; if it stops,
  the heaters go off and the fan runs), `WDOG_OK`, `RAIN_*`.

## 8. Known unknowns that code must not hard-wire

- Which camera board is chosen, its real frame rate at 4K in H.264, whether
  exposure and gain can be locked, and whether GMN's camera-control tool can
  talk to it.
- Lens set (6, 8, 16 mm or mixed).
- G1's measured pulse length.
- The sensor's readout time at 25 frames a second.

## 9. HUB, the I/O board and the nose (third round)

Pin numbers are in `../hardware/enclosure-and-wiring.md` section 7. This
section fixes what each signal means, so the program, the circuit and the
nose can be made at the same time. Nothing here has been tried on hardware.

### 9.1 Control signals between HUB and the I/O board

All are 3.3 V logic. "Resting state" is what the I/O board does with the
line when HUB is off, restarting or has not yet set the pin; the board must
hold that state by itself with a resistor strong enough to win against the
HUB pin's own weak pull (about 50 kΩ; use 4.7 kΩ or stronger).

| Signal | HUB pin direction | Meaning | Resting state |
|---|---|---|---|
| `WDOG_KICK` | out | HUB changes the level at least once a second while its control loop is healthy. | — |
| `WDOG_OK` | in (GPIO21, header pin 40) | High while the watchdog has seen a kick within its window (about 10 s). | Low |
| `HEAT_EN` | out | High = window heaters on. The heaters only get power while `HEAT_EN` is high **and** `WDOG_OK` is high **and** the over-temperature cut-out is closed. | Low: heaters off |
| `FAN_EN` | out | High = inside fan on. If `WDOG_OK` is low the fan runs regardless. | Low (but the fan runs, because the watchdog is not fed) |
| `TL_EN` | out | Low = timing lights off. | High: lights flash |
| `CAM_PWR_C1`…`CAM_PWR_C5` | out | Low = that camera's 12 V is off. | High: camera on |
| `PPS_HUB` | in | Buffered copy of G1's pulse. The rising edge is the start of the second. | — |
| `RAIN_OC` | in | Low = the rain sensor says it is raining. | High (pulled up on the board) |

Change from `head-electronics.md` section 8.2: on the first unit there is no
thermostat fallback. When the watchdog is not fed the window heaters are
simply off. A heater stuck off costs dewy pictures; a heater stuck on in
summer is the dangerous failure.

The rule behind the resting states: losing the helper computer must not lose
the night's video or the timing lights.

How the board holds them (0.6): the resting pull-up resistors go to the HUB's
own 3.3 V supply, not to the board's always-on 3.3 V, so that no current is
pushed into a HUB that is switched off. A "HUB off" detector on the board
forces cameras and timing lights on whenever that supply is absent. The
behaviour seen from outside is as in the table.

**Camera start-up spacing is done by the I/O board.** At power-up the board
enables the cameras one after another at about 0, 3, 5, 7 and 9 s (C1 to C5),
whether or not HUB is running. After that HUB switches them freely.

**Timing-light current.** Each light's current is trimmed on the board. Below
about 7 µA the light's own switch-on delay passes the 25 µs target (about
8 µs at 20 µA, about 120 µs at 1.4 µA, by calculation). So: run each light at
20 µA or more and reduce brightness at the fibre end, not with the current.

### 9.2 Sensors HUB reads

| Sensor | How | Address or port |
|---|---|---|
| Cloud sensor (MLX90614) | First sensor bus | 0x5A |
| Inside air sensor (SHT45) | First sensor bus | 0x44 |
| Power monitor on the I/O board (INA226 or equivalent): voltage of `V12` and the head's total current | First sensor bus | 0x40 |
| Outside air sensor (SHT45) | Second sensor bus | 0x44 |
| Rain sensor (Hydreon RG-9) | Serial, 9600 baud, plus `RAIN_OC` | Second serial port |

The power monitor is new in 0.5. It measures what the whole head actually
draws, which is the number the choice of power class depends on, and lets
`headctl` refuse to switch a heater on when that would exceed the limit.

### 9.3 What `headctl` does

Settings live in one TOML file; every number below is a default that file can
change.

- **Watchdog.** Kick every 0.5 s, but only after a control-loop pass has
  finished on time. A stuck loop therefore stops the kicks.
- **Sensors.** Read everything every 10 s. A sensor that fails is reported
  as `null`, never as a made-up value, and an event is written when it is
  lost and when it returns.
- **Window heaters.** On when the outside air is within 3 °C of its dew
  point; off when it is more than 5 °C above it; never on when the inside is
  above 40 °C; at least 60 s between changes. If the outside sensor is lost,
  heaters off.
- **Power limit.** Never switch the heaters on if measured power plus the
  heaters' 7 W would pass the limit (default 45 W); switch them off if
  measured power passes it. The monitor measures the 12 V side, so 45 W there
  is about 50 W at the cable end, just under the lower power class. If the
  power monitor is lost, use the estimates in the settings file (defaults:
  the typical clear-night loads). The monitor's sense resistor on the board
  is 12 mΩ; the settings file must say so.
- **Camera power.** When the program brings cameras back (after the daylight
  rule, or at its own start if any are off), it does so one at a time, 2 s
  apart, with heaters held off for 30 s. Spacing at power-up is the I/O
  board's job (9.1). A request to power-cycle one camera (off
  10 s, then on) can be sent to the running program.
- **Cameras off in daylight.** Present as a setting, **off by default**: the
  owner has not decided it. When on, cameras go off when the Sun is more than
  5° above the horizon and come back when it drops below 2°.
- **Fan.** On above 35 °C inside, off below 30 °C; on if the inside sensor is
  lost. This replaces "the fan runs all night" in `head-electronics.md`: with
  each lens in a closed pod the fan cannot reach the windows.
- **Safety switch-offs are immediate.** The 60 s gap applies only to ordinary
  dew-rule changes.
- **On shutdown.** Heaters off; cameras and timing lights left on.
- **Never** does `headctl` touch the cameras' video, GMN's software or the
  light meter. Those are separate programs.

### 9.4 Records `headctl` writes

JSON Lines, one file per UTC day, named `headctl-YYYY-MM-DD.jsonl`. How the
files reach BASE is not yet decided. `heater`, `fan` and `cams` are what the
program asked for; `wdog_ok` may be `null` if it cannot be read. `rain` comes
from the rain flag and `rain_level` from the serial link; a level the sensor
reports while saying it is too cold is written as `null`.

- `{"type":"hub_env","t":...,"sky_c":...,"sensor_c":...,"in_c":...,"in_rh":...,
  "out_c":...,"out_rh":...,"dew_out_c":...,"rain":true|false|null,
  "rain_level":0-7|null}` every 10 s. `sky_c` is what the cloud sensor sees;
  `sensor_c` is the cloud sensor's own temperature. No "clear" or "cloudy"
  verdict is written: that is worked out later from the raw numbers.
- `{"type":"hub_power","t":...,"v12_v":...,"i_a":...,"p_w":...,"heater":bool,
  "fan":bool,"cams":{"C1":bool,...},"wdog_ok":bool}` every 10 s.
- `{"type":"hub_event","t":...,"event":"...","detail":"..."}` when something
  changes: start, stop, heater on or off and why, camera off or on, fan,
  sensor lost or back, power limit reached.

### 9.5 What the nose provides (nose revision 3)

- **Lid pattern.** The plate bolts to the box lid. The nose tool writes the
  lid's cut-out and bolt positions as a table and as a full-size drawing
  (SVG). Four of the bolts are at the tray pillar positions. The plate must
  not cover the lid's own corner screws.
- **Timing-light fibres.** One straight channel per camera (C1–C5) for a
  plastic optical fibre of 2.2 mm outside diameter, from the back of the plate
  to the lip of that camera's visor. The channel passes from the sealed
  inside to the outside, so its outer end is sealed with adhesive at
  assembly. **Corrected in 0.6:** the visor's lip is outside the camera's
  picture at any visor length (the nose tool showed this), so the channel
  alone does not put the light in view. A separate tip piece at the lip must
  carry the light about 20 mm inward and turn it back toward the lens. It is
  not designed and needs a bench photograph first.
- **Window heaters.** A seat for a flexible strip heater round the inside of
  each pod just behind the window, and a wire path from it to the back of the
  plate that stays inside the seal. Seven windows: C1–C5, F1, L1.
- **Grating.** Room and a seat for the spectral camera's grating between the
  C5 lens and its window, turnable to a chosen angle at assembly. The 25 mm
  grating first listed is too small for the 8.5 mm lens (31–45 mm needed);
  grating size and the C5 lens are open.
- **Plate size.** With bolts and gasket the plate is 196 × 250 mm, and the
  lid cut-out 143 × 199 mm.

## 10. Fourth round: mount, timing-light tip, spectral optics, I/O board outline

Nothing here has been tried on hardware. Figures marked *(estimate)* are
working assumptions for design, to be replaced by measurements.

### 10.1 Mounting hardware (`hardware/mount/`)

| Name | What it is |
|---|---|
| BRACKET | Holds the box's base to a pole or wall and sets the aim. |
| SHIELD | Sun shield: a thin plate standing off the top and sides of the box. |
| ARM | Small arm for the outside sensors (rain sensor, outside air sensor in a ventilated shade) and the GPS antenna. |

- BRACKET bolts to the box base's own mounting holes (outside the sealed
  space). Their positions on the Hammond 1590Z233 are **not yet measured**:
  the design carries them as named placeholders in one place.
- Aim: elevation of the centre line adjustable from 20° to 70° with a
  scale readable to 1° and a positive lock that cannot creep; direction set
  by turning on the pole (any direction) with a second lock. Decided aim for
  the first unit: north, 40° up.
- Fits a round pole 38 to 60 mm across, or a flat wall with four fixings.
- Carried weight: design for 9 kg *(estimate: nose 1.9, lenses and boards
  0.6, box 2.7, tray and electronics 1.5, windows and fixings 0.5, margin)*.
- Wind: stays aimed and undamaged at 40 m/s (about 90 mph) on the largest
  face *(design figure chosen here, not from a code; a qualified person must
  check any real installation)*.
- Made from flat aluminium or stainless plate that a laser-cutting service
  can cut and bend, with stainless fixings. No welding on the first unit.
- Provides the earth-bonding path from box to pole, and carries SHIELD and
  ARM. Nothing may enter any camera's view, the cloud sensor's view, or sit
  above the rain sensor.
- The working assembly (lid and nose) must come off forwards without
  loosening BRACKET or losing the aim.

### 10.2 Timing-light tip (study)

The fibre channel ends at the visor lip, outside the picture (9.5). Three
candidate ways to put the light in view are compared, on paper, before any
is chosen:

- **A. Outside tip piece** at the visor lip, carrying the light about 20 mm
  inward and turning it toward the lens.
- **B. Inside the seal**: the fibre ends at the inner face of the window, at
  the top edge of the view, with no outside part.
- **C. Longer outside arm**, further from the lens, for a smaller glow.

For each: where the glow falls in the picture and how large it is, how much
sky is lost to it (including what GMN's software would have to mask), whether
the timing analyser still reaches its precision, sealing and breakage risk,
and what has to be measured on the bench to choose.

### 10.3 Spectral camera optics (C5)

Open: which lens and which grating. The 25 mm grating does not cover the
8.5 mm lens (9.5). Options are compared on coverage, sharpness along the
spectrum (nanometres per pixel), how faint a meteor still gives a usable
spectrum, cost, and what changes in the nose. C5 keeps the same camera board
as C1–C4.

### 10.4 I/O board outline

- Target 95 × 85 mm. If the circuit does not fit, the layout work reports
  the smallest outline that does, and the tray layout is revised to suit.
- All plugs along the two edges that face the cable alley (the top and left
  edges as the board sits on the tray, seen from behind). Nothing taller than
  20 mm.
- Four M3 mounting holes; one is the earth-bonding point.
- The five fibre light sources sit together on the edge nearest the nose.

## 11. Results of the fourth round (these override earlier sections)

All on paper or in simulation. GMN's software was not run; the study
re-implemented its arithmetic from its source.

### 11.1 Timing light (overrides parts of 4, 9.1 and 9.5)

- **Brightness target: the glow's peak about 8 counts above the night sky**
  on the camera's 0–255 scale (workable window about 6 to 10). Fainter, and
  video compression starts to delete it and the analyser gives wrong answers;
  brighter than about 15–20, and it has to be masked out of GMN's detection.
  The figures assume a sky of 25 counts and pixel noise of 3, and were
  tested with the encoder we have, not the camera's.
- **At that brightness nothing is masked.** A meteor crossing the glow has to
  be about 0.1 magnitude brighter to be detected, and star measurement is
  unaffected (simulation). The earlier "two rectangles per camera" rule is
  replaced: the analyser uses the whole glow, weighted by its own shape, from
  a recorded picture of the glow for each camera.
- **The tip needs a way to cut the light down by a large, settable amount**
  (filter, diffuser or adjustable gap), set once and then fixed. The current
  stays at 20 µA or more (9.1).
- **Flashing is continuous all night**, 100 ms pulse. `TL_EN` stays high
  during recording. Switching a light on or off part-way through one of
  GMN's 10-second blocks can make it look like an event.
- **What precision to promise:** 1 ms after 60 s, or 0.1 ms after about ten
  minutes. "0.1 ms in 60 s" was a statement about the light alone.
- **How the light gets into view:** a clear tip piece at the end of each
  visor, a light pipe with two angled faces, carries the light about 22 mm
  inward without bending the fibre. Its exact reach is set from one bench
  photograph, because it depends on a lens property not yet measured. Each
  visor end has a pad with two M2 holes for it. Putting the fibre end inside
  the seal does not fit (2 mm gap). A longer outside arm is the fallback.
- **The spectral camera sees its light twice** through the grating, about
  980 pixels apart.

### 11.2 Spectral camera (settles 10.3 on paper; not an owner decision yet)

- Recommended: a small screw-in 5.9 mm f/1.7 lens (Commonlands CIL059, the
  version without an infrared-blocking filter) with the 25 mm, 600 lines/mm
  grating. This is design choice E as first accepted. C5 then has the same
  board as C1–C4 but a different lens and lens thread (M12 × 0.5).
- About 0.46 nm per pixel; a usable spectrum is estimated to need a meteor of
  about magnitude −2 or brighter.
- The lid pattern is unchanged from nose revision 3.

### 11.3 I/O board (overrides 10.4)

- Outline about **95 × 97 mm, small parts on the back, four copper layers**. Accepted
  (decision 16).
  95 × 85 mm does not fit.
- Plugs: top edge and left edge as planned, but not sixteen separate ones.
  The five camera power outputs share one 10-way plug; the heater, fan and
  over-temperature cut-out share one 6-way plug. **Accepted by the owner
  (decision 16).** Cable runs 10–14, 18 and 19 change at the board end.
- The five fibre light sources are on the **bottom** edge and stand 13.5 mm
  past it. The tray needs a slot there so the fibres can curve forward to the
  nose without a tight bend.
- Four mounting holes; H1 is the earth-bonding point.

### 11.4 Mount (adds to 10.1)

- Elevation is locked by a pin through matched holes, in exact 1° steps.
- The 9 kg design weight is the head alone. The mount itself is about 6.7 kg
  *(estimate)*, so a pole carries about 16 kg plus wind.
- Elevation is measured from the pole: a leaning pole shifts the true aim.
- On a wall, about 215° of directions are reachable, not all.
- **Open conflict:** the nose points the cloud sensor along the cameras'
  centre line (40° up); `head-electronics.md` 7.1 says it should look near
  straight up. Not resolved.
- The box's real mounting holes are still placeholders.

