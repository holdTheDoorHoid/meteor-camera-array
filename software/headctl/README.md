# headctl

The control program for **HUB**, the small helper computer (Raspberry Pi Compute
Module 5) inside the outdoor head of the four-camera meteor unit. Follows
`docs/interfaces.md` version 0.5, section 9.

While it runs it:

- keeps the **watchdog** fed (changes `WDOG_KICK` every 0.5 s, but only after a
  control pass has finished on time, so a hung program stops the kicks and the
  I/O board then cuts the window heaters and runs the fan);
- reads the **cloud, inside air, outside air, power and rain sensors** every 10 s;
- switches the **window heaters** from the outside dew point, within an inside
  temperature ceiling and a power limit;
- switches the **fan** from the inside temperature;
- switches **camera power** (staggered start, power-cycle on request, an optional
  cameras-off-in-daylight rule that is OFF by default);
- writes **records** of everything it reads and does, one file per UTC day.

It never touches the cameras' video, GMN's software or the light meter.

**Nothing here has run on real hardware.** The program has been built and tested
only against a simulated head. Everything that still needs a real board is listed
under "Not verified" below.

## Build and test

```
cd software/headctl
cargo build --release            # the program is target/release/headctl
cargo test                       # no hardware, no network, no root
```

For HUB it must be built for 64-bit ARM (`aarch64-unknown-linux-gnu`); that has
not been tried. Incremental compilation stays off (machine-wide rule).

Exit status: 0 done, 1 refused (bad settings, or a request the running program
refused), 2 could not run.

## Commands

| Command | What it is for |
|---|---|
| `headctl example > headctl.toml` | Print a fully commented settings file with every default. |
| `headctl check --config FILE` | Check a settings file; explain mistakes and what the settings mean. |
| `headctl run --config FILE` | The control program itself. Normally started by systemd (`headctl.service`). Stops cleanly on Ctrl-C or `systemctl stop`: heaters off, cameras and timing lights left on. |
| `headctl status` | Plain-language summary from the running program: latest readings, what is on and why, sensors not answering. |
| `headctl cam-cycle C3` | Camera C3 off for 10 s, then on. |
| `headctl cam C3 off` / `on` | C3 off until switched on again (or until headctl restarts). |
| `headctl lights off` / `on` | Timing lights off / on. |
| `headctl selftest --config FILE` | For the day hardware arrives: reads every sensor, then steps through every output one at a time, saying what a person should see or hear. Refuses while `headctl run` is active. `--pause N` holds each step N seconds (default 5); `--simulated` practises on the pretend head. |
| `headctl simulate --config FILE --scenario NAME --out DIR` | Runs the same control code against a pretend head and clock, hours in a second, writing the same records. |

Request commands (`status`, `cam-cycle`, `cam`, `lights`) find the running
program's socket from `--config FILE`, or use the default
`/run/headctl/headctl.sock`.

### How requests reach the running program

`headctl run` listens on a **Unix-domain socket**: a special file
(`files.socket`) that programs on the same machine can connect to; nothing
travels over the network. A request is one line of text (`status`,
`cam-cycle C3`, `cam C3 off`, `lights on`); the answer is text starting with `ok`
or `error`, then the connection closes. The control loop checks for requests
once per pass, takes at most two per pass and gives each 0.1 s, so a stuck
client cannot delay the watchdog kicks. The socket file is readable and
writable by its owner and group only (mode 0660).

Only one headctl may drive the pins. `run` and `selftest` both take an exclusive
lock on `files.lock` (the operating system releases it if the program crashes),
and `selftest` also refuses if the socket answers.

## The settings file

TOML, every number with a default, so an empty file is valid. Unknown names are
refused (catches typing mistakes). `headctl example` prints it with a note on
every line. Sections:

| Section | Holds | Defaults |
|---|---|---|
| `[station]` | `latitude`, `longitude` (east positive); only for the daylight rule and status | Philadelphia in the example |
| `[files]` | `records_dir`, `socket`, `lock` | `/var/lib/headctl/records`, `/run/headctl/headctl.sock`, `/run/headctl/headctl.lock` |
| `[timing]` | `kick_every_s`, `pass_deadline_s`, `sensors_every_s`, `sync_every_s` | 0.5, 1.0, 10, 10 |
| `[heater]` | `on_within_c`, `off_above_c`, `inside_max_c`, `min_gap_s`, `heater_w`, `startup_hold_s` | 3, 5, 40, 60, 7, 30 |
| `[power]` | `limit_w`, `shunt_ohm`, `check_id`, `estimate_base_w`, `estimate_camera_w`, `estimate_fan_w` | 45, 0.01 (placeholder: set the real resistor), true, 12.5, 3.5, 1.0 |
| `[cameras]` | `stagger_s`, `cycle_off_s`, `daylight_off`, `off_above_deg`, `on_below_deg` | 2, 10, **false**, 5, 2 |
| `[fan]` | `on_above_c`, `off_below_c` | 35, 30 |
| `[gpio]` | `chip`, `wdog_kick`, `wdog_ok`, `heat_en`, `fan_en`, `tl_en`, `rain_oc`; `[gpio.cameras]` name = line | `/dev/gpiochip0`; 22, 21, 17, 27, 25, 6; C1 12, C2 13, C3 16, C4 19, C5 20 (pin plan, `enclosure-and-wiring.md` §7) |
| `[i2c]` | `bus1`, `bus2`, `cloud_addr`, `inside_addr`, `power_addr`, `outside_addr` | `/dev/i2c-1`, `/dev/i2c-3`, 0x5A, 0x44, 0x40, 0x44 |
| `[rain]` | `use_serial`, `port`, `baud`, `reply_wait_ms` | true, `/dev/ttyAMA2`, 9600, 300 |

A camera left out of `[gpio.cameras]` is never switched.

## The control rules, exactly as implemented

- **Watchdog.** Every 0.5 s a pass runs (requests, camera timers, and every 10 s
  the sensor round). The kick happens after the pass, and only if the pass ended
  within `pass_deadline_s` (1 s) of when it was due. Kicks stopping and resuming
  are both recorded as events.
- **Sensors.** Each I2C reading is tried twice; if both fail the value is `null`
  and a `sensor_lost` event names the sensor and the reason (no answer, checksum
  wrong, chip reports an error). `sensor_back` when it answers again. A value is
  never carried over from an earlier round.
- **Window heaters.** Off immediately (no waiting) when: cameras are starting
  (30 s), the outside sensor is lost, the inside sensor is lost, the inside is
  above 40 °C, or they are on and measured power passes 45 W. Otherwise: on when
  outside temperature minus dew point is 3 °C or less, off when it is more than
  5 °C, unchanged between; ordinary changes at least 60 s apart. Not switched on
  if power + 7 W would pass 45 W (event once per refusal).
- **Power.** Measured on the 12 V side by the power monitor: V12 × (shunt voltage
  ÷ `shunt_ohm`). If the monitor is lost: `estimate_base_w` + `estimate_camera_w`
  per camera on + `estimate_fan_w` if the fan is on + 7 W if the heaters are on.
  The record still says `null`; the estimate only appears in event text.
- **Fan.** On above 35 °C inside, off below 30 °C, unchanged between. On if the
  inside sensor is lost.
- **Cameras.** At start the camera lines are released one at a time, 2 s apart,
  heaters held off 30 s. `cam-cycle` drives one low for 10 s. With
  `daylight_off = true`: all off when the Sun is above 5°, back one at a time
  (heaters held off again) when below 2°.
- **Shutdown** (SIGTERM / Ctrl-C): heaters off, then every line released, so the
  board's resting states apply: cameras on, timing lights on, heaters off, and the
  fan starts about 10 s later when the watchdog notices.

### Pin handling (interfaces.md 9.1)

"Released" means the pin is an input with no pull of its own, so the I/O board's
resistor decides. `CAM_PWR_Cn` and `TL_EN` (low = off) are only ever driven low to
switch something off, and released otherwise. `HEAT_EN` and `FAN_EN` (high = on)
are driven both ways while the program runs, and released on exit.

## Records

JSON Lines, one object per line, in `records_dir/headctl-YYYY-MM-DD.jsonl` (UTC
date; a restarted program appends to the day's file). Written as they happen,
handed to the operating system after every pass and forced onto the storage card
every `sync_every_s` (10 s), so a power cut loses at most about 10 s. Times are
ISO 8601 UTC with milliseconds. Temperatures °C, humidity %, rounded to 0.01.

| Type | Fields |
|---|---|
| `hub_env` (every 10 s) | `t`; `sky_c` (what the cloud sensor sees), `sensor_c` (the cloud sensor's own temperature), `in_c`, `in_rh`, `out_c`, `out_rh`, `dew_out_c`, `rain` (from the `RAIN_OC` flag: true = raining), `rain_level` (0–7 from the serial link) — each `null` when not read |
| `hub_power` (every 10 s) | `t`; `v12_v`, `i_a`, `p_w` (measured; `null` if the monitor is lost); `heater`, `fan` (what headctl has commanded); `cams` (`{"C1":true,...}`, commanded); `wdog_ok` (the `WDOG_OK` input; `null` if unreadable) |
| `hub_event` | `t`, `event`, `detail` (plain words, with the numbers that led to the decision) |

Event names: `start`, `stop`, `heater_on`, `heater_off`, `fan_on`, `fan_off`,
`camera_on`, `camera_off`, `lights_on`, `lights_off`, `sensor_lost`,
`sensor_back`, `power_limit`, `watchdog` (WDOG_OK changed), `watchdog_kick`
(kicks stopped / resumed), `rain` (flag changed), `rain_sensor` (restart or status
words from the rain sensor), `daylight`, `hardware_missing` (a bus or port could
not be opened at start), `output_error`, `output_back`.

## Simulation

`headctl simulate` uses a pretend I/O board (10 s watchdog window, heater cut when
not fed, 45 °C cut-out, resting states), pretend sensors that answer **byte for
byte** as the datasheets describe (checksums included), a pretend rain sensor
replying in its documented text, a simple heat model of the box (inside rises
0.3 K per watt, 30-minute time constant; made up, not measured), and a clock that
jumps instead of waiting. The real drivers and control code run unchanged.

| Scenario | What it shows (result of the current build) |
|---|---|
| `clear-dry` | 8 h, heaters never on; C3 power-cycle request: off 23:00:00, on 23:00:10; lights off/on by request; `status` answer. |
| `humid-night` | 8 h; heaters on/off 5 times, each switch-on at ≤ 3 °C spread, switch-off at > 5 °C. |
| `hot-day` | 12 h summer day; fan on at 35 °C inside (11:46); heaters off at the 40 °C ceiling (12:38), back on in the evening. |
| `power-limit` | +10 W from hour 2–4; power 47.5 W → heaters off, then refused (40.5 + 7 > 45), back on when the load goes. |
| `outside-sensor-fault` | Bad checksums then no answer for an hour: 360 null readings, heaters off at once, back on when it returns. |
| `rain` | Rain flag on at 23:00, off at 00:30; below freezing the rain sensor says "TooCold": 840 `rain_level` nulls, not zeros. |
| `loop-stall` | Bus hangs 30 s: kick gap 31 s, WDOG_OK low for about 20 s, heaters cut by the board for about 20 s, then everything resumes. |
| `daylight` | Rule switched on: cameras off at 18:00 UTC (Sun 26.7°), back one at a time at 21:21 (Sun 2°), off at 12:34 next morning (Sun 5°). |

## Where the sensor details come from

| Part | Source | What was taken |
|---|---|---|
| Melexis MLX90614 | Datasheet DOC#3901090614, rev 021, 02-Jun-2026: §4.1.3.4 Table 14, §4.1.4.3.1, §4.1.4.3.6 Table 15, §4.1.4.3.7 Fig. 6, §4.1.8 | RAM 0x06 (own temp), 0x07 (object); read word = command, repeated start, LSB, MSB, PEC; PEC = CRC-8 poly 0x07 over both address bytes; top bit = error flag; 0.02 K/count; 10–100 kHz. Tested against the datasheet's own example bytes (D2 3A, PEC 30 → 28.01 °C). |
| Sensirion SHT45 | Datasheet SHT4x v7.3, June 2026: §3.1, §4.4 Table 7, §4.5 Table 8, §4.6 | Command 0xFD (high precision), ≤ 8.3 ms; 6-byte reply; CRC-8 poly 0x31 init 0xFF (CRC(0xBEEF) = 0x92 tested); T = −45 + 175·S/65535; RH = −6 + 125·S/65535, cropped to 0–100 % as the datasheet advises. |
| TI INA226 | Datasheet SBOS547C (rev. Aug 2026): §7.1 Table 7-1, §7.1.1 Tables 7-2…7-6, §7.1.2, §7.1.3 and the worked example table | Registers 00h/01h/02h/FEh; reset 4127h; we write 4527h (16 averages, 1.1 ms, continuous); 2.5 µV and 1.25 mV per count, big-endian; maker ID 5449h. Tested against the datasheet's example (1F40h → 20 mV, 2570h → 11.98 V). No checksum on this chip. |
| Hydreon RG-9 | "Rain Gauge Model RG-9 Instructions", manual for SW rev 1.000, "RS232 Communication" | 9600 baud default; lines end CR LF; commands `R` ("R 0"…"R 7", "TooCold" forces 0), `P` ("p", polling), `C` ("c"), `K`; "Reset N/M/W/O/U/B/D"; `;` lines carry no data; LensBad, EmSat. |
| Dew point | Sensirion dew-point application note; NPL | Magnus over water: β = 17.62, λ = 243.12 °C, valid −45 to +60 °C. Below 0 °C this is the dew point over water; the frost point is a little higher, so in frost the heaters may come on slightly late. |
| Sun height | Astronomical Almanac low-precision Sun formulas | About 0.01°; tested against the 2026 equinox and solstices (USNO times) and noon heights from geometry. Refraction ignored. |
| GPIO / I2C | Linux kernel headers `uapi/linux/gpio.h` (v2), `i2c.h`, `i2c-dev.h` | Structure layouts (sizes checked at compile time) and ioctl numbers. |

**UNVERIFIED** (could not be confirmed from the documents, or depends on the
actual part): how fast the RG-9 answers `R` (we wait up to 300 ms); whether it
stays in polling mode after a restart (we re-send `P` after any "Reset" line);
whether status words such as LensBad appear on the same line as R (the parser
accepts either); the meaning of the RG-9's open-collector output for each
DIP-switch setting; whether the INA226 "or equivalent" part actually fitted
identifies as TI (set `check_id = false` if not) and its shunt value; the
MLX90614 repeated-start read on the Pi 5's I2C controller.

## Dependencies

No system packages. Crates:

| Crate | Why |
|---|---|
| `clap` | The command line and its `--help`. |
| `serde` | Reading the settings file into typed values; writing records. |
| `toml` | The settings file format. |
| `serde_json` | Writing the JSON Lines records (and reading them back in tests). |
| `libc` | The Linux calls for GPIO, I2C and the serial port (`ioctl`, termios), the file lock (`flock`) and catching stop signals. Avoids one crate per interface. |

## Not verified (needs the real hardware)

1. The GPIO code at all: the kernel's v2 character-device calls, `/dev/gpiochip0`
   being the header on the CM5, that "input, no pull" lets the I/O board's
   resistor win on the RP1 chip, and what the pins do between the program
   exiting and the next start.
2. The I2C code at all: `/dev/i2c-1` at 100 kHz; the software bus on GPIO 23/24
   appearing as `/dev/i2c-3`; the MLX90614 repeated-start read.
3. The serial port: UART2 on GPIO 4/5 as `/dev/ttyAMA2` on the CM5 (the pin plan
   itself says this is not confirmed); the RG-9 items listed above.
4. Every sensor reading against a reference (thermometer, hygrometer, multimeter).
5. The I/O board's watchdog (window about 10 s), `WDOG_OK`, the heater override,
   the fan override and the over-temperature cut-out.
6. The resting states (cameras and lights on, heaters off) when HUB is off.
7. Real pass timing on the CM5 (sensor round with the RG-9 wait must stay well
   under 1 s), and that a hung bus really blocks the pass (the simulator assumes
   it does).
8. `fsync` every 10 s on the CM5's storage (wear, delay), and records surviving a
   power cut.
9. The systemd unit: user, groups (`gpio`, `i2c`, `dialout` exist on Raspberry Pi
   OS; not checked on the system that will be installed), socket permissions.
10. Building for 64-bit ARM.
11. The simulator's heat and power model (invented numbers chosen to match the
    estimates in `head-electronics.md`).
12. The power limit itself: 45 W measured on the 12 V side is a reading of the
    contract (see NOTES.md), and the estimates used when the monitor is lost.

## First day with real hardware

1. Build for ARM, copy to `/usr/local/bin/headctl` on HUB.
2. In the boot settings, switch on the first sensor bus, the second (software)
   bus on GPIO 23/24 and the second serial port on GPIO 4/5. Restart. Check that
   `/dev/gpiochip0`, `/dev/i2c-1`, `/dev/i2c-3` and `/dev/ttyAMA2` exist; if names
   differ, put the real ones in the settings file.
3. `headctl example > /etc/headctl.toml`; set `shunt_ohm` to the resistor on the
   I/O board; `headctl check --config /etc/headctl.toml`.
4. With the head on the bench and a meter to hand:
   `sudo headctl selftest --config /etc/headctl.toml --pause 10`. Watch and listen
   at each step (fan, heater rings warm, timing lights stop and restart, each
   camera's lights go out and return). Compare V12 with the meter. Write down
   every PROBLEM line and anything that did not happen as described.
5. Breathe on each air sensor (humidity rises); put a hand over the cloud sensor
   (reads about 30 °C); drip water on the rain sensor (flag goes low, level rises).
6. Install `headctl.service`, start it, run `headctl status` a few times.
7. `headctl cam-cycle C3`: C3 goes dark for 10 s and comes back.
8. `sudo systemctl stop headctl`: heaters off, cameras and lights stay on; the fan
   starts by itself within about 10 s. Start it again.
9. `sudo kill -9` the running headctl (simulates a hang without cleanup): within
   about 10 s the fan runs and the heaters lose power. systemd restarts it.
10. Pull the power with headctl running; afterwards the day's records file should
    end no more than about 10 s before the cut, every line readable.
11. Leave it a night; read the records; compare the dew point with a local weather
    station.

## Files

`src/control.rs` (rules and loop), `src/sensors/` (one driver per chip),
`src/linux/` (real GPIO, I2C, serial, clock, signals), `src/sim/` (pretend head
and scenarios), `src/records.rs`, `src/requests.rs` (socket), `src/selftest.rs`,
`src/settings.rs`, `src/example.rs`, `src/dew.rs`, `src/sun.rs`, `src/crc.rs`,
`src/lock.rs`, `src/timefmt.rs`, `src/hw.rs` (the traits), `src/main.rs`.
Tests: unit tests in each module, `tests/control.rs` (control rules),
`tests/cli.rs` (the program). `headctl.service` (sample systemd unit, not
installed). `NOTES.md` (where the contract was unclear and how it was read).
