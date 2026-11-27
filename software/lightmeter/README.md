# Light meter (L1) software

Software for the fast light meter in the outdoor head: the firmware for its
small controller (a Raspberry Pi Pico 2), the logger that runs on the head's
helper computer (HUB, a Raspberry Pi Compute Module 5), and a simulator that pretends to be
the controller so everything can be tested without hardware.

**State on 2026-11-26: nothing here has touched real hardware.** The firmware
compiles; it has never run on a board. The logger and simulator are tested
against each other only. See "What is untested" at the end.

---

## 1. The programs

| Program | Runs on | What it does |
|---|---|---|
| `firmware/` (`lm-firmware`) | Pico 2 | Clocks the converter, reads 2,000 brightness readings a second, times each GPS second pulse against the readings, and sends it all to the HUB over USB. |
| `lm-host` | HUB | Reads the controller (or a recording), gives every reading its UTC time, and writes one-second blocks into one file per hour. A second command makes a light curve for a chosen moment, with street-lamp flicker removed. |
| `lm-sim` | any Linux computer | Pretends to be the controller: the same bytes, made from a model of the night sky, lamps, a fireball and every fault the logger must survive. |
| `lm-proto` | (library) | The wire format and the controller's packet logic, shared by all three, so the firmware and the simulator send identical streams. |

## 2. Building and running (no hardware needed)

Everything below is run from this folder, `software/lightmeter`.

```
cargo build --release          # builds lm-host and lm-sim into target/release/
cargo test                     # all tests, about 15 seconds, no hardware or network
```

### The simulator

```
target/release/lm-sim --seconds 60 --out night.lmcap               # 60 s with a fireball at 20.3 s
target/release/lm-sim --seconds 60 --faults --out bad-night.lmcap  # plus every fault
target/release/lm-sim --help                                       # all the knobs
```

The same `--seed` always gives exactly the same stream. Ways to feed the logger:

1. **A file:** `lm-sim ... --out night.lmcap`, then `lm-host log --input night.lmcap`.
2. **A pipe:** `lm-sim --seconds 60 --stdout | lm-host log --input - --out test-output`
3. **A fake serial port, in real time:** `lm-sim --pty --seconds 600` prints a name
   such as `/dev/pts/7`; in another window run `lm-host log --port /dev/pts/7 --out test-output`.
   This exercises exactly the code path used with the real controller.

### The logger

```
target/release/lm-host log --port /dev/ttyACM0 --out /data/lm      # the real light meter
target/release/lm-host log --input night.lmcap --out test-output   # a recording
target/release/lm-host inspect night.lmcap                         # what is in a recording
```

- On the HUB, use the stable device name under `/dev/serial/by-id/` (it will
  contain `L1_light_meter`) rather than `/dev/ttyACM0`.
- If the controller is unplugged or restarts, `lm-host` waits and carries on.
- `--save-capture FILE` keeps an exact copy of everything received, with
  arrival times, so a night can be replayed through a later version.
- Start `lm-host` after the HUB clock is synchronised (for example
  `chronyc waitsync` first, or a systemd `After=chrony-wait.service`). If it
  is started on a wrong clock it still corrects itself, but the first
  minute or so is labelled with the wrong seconds (section 5).
- Linux's ModemManager sometimes probes new USB serial devices. The
  firmware ignores anything it receives, but to stop the probing add a udev
  rule `ATTRS{idVendor}=="2e8a", ATTRS{idProduct}=="000a", ENV{ID_MM_DEVICE_IGNORE}="1"`.

### Light curve for a moment of interest

```
target/release/lm-host example-calibration > my-cal.txt     # then edit with the bench results
target/release/lm-host curve --data /data/lm \
    --from 2026-11-26T13:33:38Z --to 2026-11-26T13:33:43Z \
    --cal my-cal.txt --mains 60 --out fireball
```

This writes `fireball.csv` (one row per reading: UTC, raw count, current,
flicker-removed current, light above the sky, and lux and magnitude if the
calibration file has them) and `fireball.md`, a short summary: peak, time of
peak, rise time (10 % to 90 % of the peak), time above 10 %, how much
flicker was removed. The 3 seconds before `--from` (change with
`--train-seconds`) must be free of the event: they are used to learn the
flicker and the sky level.

Raw records always keep the converter's counts. Light units come only from
the calibration file (`example-calibration.txt` here matches the simulator,
**not** a real unit).

## 3. What the HUB writes

One file per UTC hour, `lm-YYYY-MM-DDTHH.jsonl`, one JSON object per line
(`interfaces.md` section 5).

| `type` | When | Fields |
|---|---|---|
| `lm` | every second | `t` UTC of the first reading; `rate` 2000 (nominal, as in interfaces.md); `rate_meas` readings per second measured between the pulses; `n0` controller counter of the first reading; `boot` controller start id; `pps` `"ok"` (both ends of the second were measured pulses), `"missing"` (an end was predicted from the last alignment) or `"none"` (no pulse yet: HUB clock only, a few ms); `lost` readings missing; `adc_gap` the converter stopped inside this second; `raw` the counts, `null` where lost. Reading *k* is at `t + k / rate_meas`. |
| `lm_pps` | every pulse | `t` the UTC second the pulse marks; `sample` last reading before it; `after_ms` from that reading's data-ready to the pulse; `lead_us` from the pulse to the next reading; `pos` the pulse's position on the counter; `rate_meas`; `numbered_by` (`count`, `clock` or `clock_step`); `group_delay_ms` applied. |
| `lm_event` | when something happens | `event` (below), `sample`, `detail`, `message` in plain words. |
| `lm_status` | each minute, and when health changes | controller uptime, counters, `adc_ok`, `pps_ok`. |

Events: `pps_missing`, `pps_restored`, `pps_predicted`, `pps_rejected`,
`pps_glitch`, `no_pps`, `controller_restart`, `watchdog_reset`,
`adc_not_ready`, `adc_recovered`, `adc_config_mismatch`, `overrun`,
`packets_lost`, `output_dropped`, `stream_damaged`, `clock_step`,
`version_mismatch`, `bad_packet`, `converter_own_clock`.

**Which time is `t`?** The converter averages light over about 0.63 ms and
reports it at its data-ready edge. `t` is the data-ready time minus the
converter's group delay (default 0.3167 ms, the middle of that averaging
window; change with `--group-delay-ms` once measured).

## 4. Timing accuracy achieved in simulation

Measured by the tests against the simulator's true times, for every reading:

| Case | Error |
|---|---|
| Normal running (pulse every second) | **0.07 µs worst, 0.03 µs RMS** |
| Pulses missing for 5 s (blocks flagged `missing`) | 0.08 µs worst |
| All faults at once | 0.06 µs worst in blocks flagged `ok` |
| No pulse at all (HUB clock only, flagged `none`) | 1.6 ms worst, 1.2 ms RMS |

The 1 ms goal is met with a wide margin **in simulation**. The simulation
models the GPS pulse jitter (30 ns), the 26 ns pulse counter, the Pico's
crystal error (12 ppm) and drift. It cannot model what is unknown: the real
converter's group delay (an error there shifts every time by the same
amount; it must be measured, bench step 4c), the delay of the pulse buffer
(nanoseconds), and the log amplifier's own lag at low light.

## 5. How it copes with trouble

- **Missing pulse:** the second is placed by the last known alignment; the
  block says `"pps":"missing"`; events `pps_missing`/`pps_restored`.
- **Controller restart** (power, watchdog): detected by the new start id;
  a new alignment begins with the first pulse after it.
- **Lost or damaged bytes:** every packet has a CRC-32; the logger throws
  away damaged bytes until it finds the next good packet. Missing readings
  are written as `null`, never guessed. A missing packet costs 50 ms.
- **HUB clock wrong by whole seconds:** the seconds are numbered by the
  clock once and then by counting pulses. If clock and count disagree for
  three pulses running, the clock is believed (chrony stepped it) and a
  `clock_step` event says by how much; earlier blocks are not rewritten.
  A clock that stays wrong cannot be noticed (the same limit as the timing
  lights, `interfaces.md` section 4).
- **Converter stops:** `adc_not_ready`; the firmware resets and
  reconfigures it once a second until it answers; the block is marked
  `adc_gap` (times inside it may be off by up to one reading, 0.5 ms).
- **HUB not reading:** the controller keeps about 2 s in its queue, then
  drops whole packets and reports `output_dropped`.

## 6. Wire format (controller to HUB)

USB serial (CDC-ACM; the baud-rate setting is ignored). Every packet:

| Bytes | Field |
|---|---|
| 2 | Start marker `A5 5A` |
| 1 | Protocol version, now 1. The logger refuses other versions. |
| 1 | Packet kind (table below) |
| 2 | Sequence number, +1 per packet (gaps show lost packets) |
| 2 | Payload length N (at most 512) |
| N | Payload |
| 4 | CRC-32 (as used by zip) of everything before it |

Numbers are little-endian (least significant byte first).

| Kind | Name | Payload | When |
|---|---|---|---|
| 1 | Hello | firmware version (3 bytes), start id (4), reset cause (1: 0 power-on, 1 watchdog), nominal rate in mHz (4), pulse-counter rate in Hz (4), converter registers STATUS MUX ADCON DRATE as read back (4), clock source (1), measured rate (4) | at start and every 10 s |
| 2 | Samples | counter of the first reading (8), count (2), then each reading as a 3-byte signed number | every 100 readings (50 ms) |
| 3 | Pulse | pulse number (4), counter of the first reading after the pulse (8), pulse-to-reading time in counter ticks (4), flags (1: bit 0 not trustworthy, bit 1 too soon) | each pulse |
| 4 | Status | uptime ms (8), next counter (8), readings lost (4), packets dropped (4), pulses (4), faults (4), flags (1), readings in the last second (4) | every second |
| 5 | Fault | code (1), counter (8), detail (4) | when it happens |

Fault codes: 1 converter not ready, 2 overrun (readings lost), 3 pulse
missing, 4 pulse back, 5 packets dropped, 6 converter set-up wrong, 7 last
run ended in a watchdog reset, 8 converter back, 9 pulse glitch.

Capture files (`.lmcap`, written by `--save-capture` and `lm-sim`): the
8 bytes `LMCAP 00 01 0A`, then repeated: arrival time (8 bytes, ns since 1970 by
the HUB clock), length (4 bytes), that many received bytes.

## 7. Wiring the firmware assumes

Pico 2 pins (physical pin numbers from the Pico 2 datasheet RP-008299-DS-3,
pinout figure p. 4; check against the board's printed pinout).

| Pico 2 | Pin | Goes to | Direction |
|---|---|---|---|
| GP16 (SPI0 RX) | 21 | ADS1256 DOUT | in |
| GP17 | 22 | ADS1256 CS | out |
| GP18 (SPI0 SCK) | 24 | ADS1256 SCLK | out |
| GP19 (SPI0 TX) | 25 | ADS1256 DIN | out |
| GP20 | 26 | ADS1256 DRDY | in (pull-up) |
| GP21 (PWM 2B) | 27 | ADS1256 XTAL1/CLKIN, 7.68 MHz | out |
| GP22 | 29 | `PPS_L1` from the head I/O board (3.3 V) | in (pull-down) |
| GP14 | 19 | ADS1256 RESET | out |
| GP15 | 20 | ADS1256 SYNC/PDWN (held high) | out |
| GND | 23, 28 | converter digital ground | |
| VBUS / USB | | HUB USB port (power and data) | |

Converter inputs: AIN0 = log amplifier output, AINCOM = log amplifier
analogue ground. AIN1 is free for the photodiode thermistor (not read yet).

**With the Waveshare ADS1256 board:** set its logic supply to 3.3 V (the
converter's DVDD maximum is 3.6 V, SBAS288K p. 4, and the Pico's pins are
3.3 V only). To let the Pico supply the clock, the board's own 7.68 MHz
crystal must be removed and GP21 wired to XTAL1/CLKIN, with XTAL2 left
open (p. 23). If the board is used unmodified, leave GP21 unconnected: the
logger still works, because it measures the sample rate between pulses,
but the samples are then timed by the converter's crystal (head-electronics.md 6.6).

## 8. Flashing the Pico 2 (not done; nothing was installed)

Build (this works on this machine):

```
cd firmware
cargo build --release --target thumbv8m.main-none-eabihf
# result: firmware/target/thumbv8m.main-none-eabihf/release/lm-firmware  (an ELF file)
```

To put it on the board you need **picotool** (Raspberry Pi's tool, version 2.0 or
later, which knows the RP2350). It is **not installed** here.

1. Unplug the Pico 2, hold its BOOTSEL button, plug it in, let go
   (Pico 2 datasheet p. 14). It appears as a USB drive.
2. Either `cargo run --release` in `firmware/` (runs
   `picotool load -u -v -x -t elf` on the result), or convert to UF2 with
   `picotool uf2 convert <elf> lm-firmware.uf2 --family rp2350-arm-s` and copy
   that file onto the USB drive.
3. The board restarts and shows up as a serial device (`/dev/ttyACM0`).

Because the firmware runs a watchdog, a stuck board restarts itself within a
second and reports `watchdog_reset`.

## 9. Firmware assumptions, with sources

Converter: TI ADS1255/ADS1256 datasheet **SBAS288K** (Sept 2013). Controller:
Raspberry Pi Pico 2 datasheet **RP-008299-DS-3** and the `rp235x-hal` 0.4.0
library. The RP2350 datasheet itself (over 10 MB) could not be fetched in
this session; the RP2350 facts below come from the HAL's source (which
checks pin functions and PLL limits when compiling) and are marked so.

| Assumption | Value used | Source |
|---|---|---|
| Rust support for the RP2350 | `rp235x-hal` 0.4.0 (rp-rs), with `usb-device` 0.3, `usbd-serial` 0.2, `pio` 0.3. Embassy's `embassy-rp` 0.10 (feature `rp235xa`) also supports it; the plain HAL was chosen for fewer moving parts (no async executor). | crates.io, 2026-11-26 |
| RP2350 top speed | 150 MHz, so the 153.6 MHz in head-electronics.md 6.6 is **over** the rating | Pico 2 datasheet p. 4 |
| System clock | 12 MHz crystal × 128 = 1536 MHz VCO, ÷5 ÷4 = **76.8 MHz** | Pico 2 datasheet p. 4 (12 MHz crystal); VCO and divider limits from rp235x-hal `pll.rs` (VCO ≤ 1600 MHz, feedback divider 16–319) |
| Converter clock | PWM slice 2 channel B on GP21, top 9, compare 5: 76.8 MHz ÷ 10 = 7.68 MHz, 50 % duty | GP21 → PWM 2B checked by the HAL at compile time; external clock 0.1–10 MHz allowed, SBAS288K p. 3 |
| SPI | SPI0 on GP16/18/19, mode 1 (CPOL 0, CPHA 1), 1.477 MHz (limit 1.92 MHz = 4 clock periods) | SBAS288K p. 26 (data in on falling edge, out on rising), p. 6 (t1) |
| Reading | RDATA (01h), wait ≥ 50 clock periods (6.5 µs; 7.8 µs used), clock out 3 bytes, most significant first | SBAS288K p. 34 (RDATA, t6 on p. 6) |
| Register setup | one WREG 50h 03h: STATUS 02h (buffer on, auto-cal off, MSB first), MUX 08h (AIN0 vs AINCOM), ADCON 00h (clock-out off, sensor detect off, gain 1), DRATE B0h (2,000/s); read back with RREG 10h 03h and compared | SBAS288K pp. 30–32, 34 |
| Calibration | SELFCAL (F0h) after set-up, 2.0 ms at 2,000/s | SBAS288K p. 25 (Table 21), p. 27 |
| Reset | RESET pin low 10 µs (≥ 4 clock periods), then wait for DRDY (self-calibration after reset) | SBAS288K p. 7 (t16), p. 27 |
| Data format | 24-bit two's complement, +full scale 7FFFFFh = +2·VREF | SBAS288K p. 23 |
| Group delay | 0.3167 ms = sinc⁵ stage centre (2.5 × 33.3 µs) + 15-point average centre (7 × 33.3 µs) + ½ step | derived from the filter description, SBAS288K pp. 18–20; settling 0.68 ms (Table 13, p. 20) is consistent. **Must be measured.** |
| Pulse capture | PIO0 state machine 0 at full speed, 2 cycles per count = 26.04 ns ticks, from the pulse's rising edge to the next DRDY falling edge | program in `firmware/src/main.rs` |
| Data-ready interrupt | GPIO bank 0 interrupt on DRDY falling edge | rp235x-hal |
| USB identity | VID 2E8A, PID 000A (the Pico SDK's serial-port pair), product "L1 light meter" | choice |
| Watchdog | 1 s; start counter in watchdog scratch register 0 | rp235x-hal |
| On-board LED (GP25) | always off: it would reach the photodiode | Pico 2 datasheet p. 8 (GP25 = LED); head-electronics.md 4.6 |
| Operating temperature | Pico 2 −20 to +85 °C, meets the first unit's −20 °C (decision 15); short of the −30 °C product aim | Pico 2 datasheet p. 12 |

## 10. Bench checks before trusting the firmware

In this order (bench plan step 4 in head-electronics.md):

1. **Does it start?** After flashing, `ls /dev/serial/by-id/` shows the
   light meter; `lm-host log --port ... --out bench` prints no
   `adc_config_mismatch`; `lm-host inspect` on a `--save-capture` file
   shows Hello packets with registers `x2 08 00 B0`.
2. **Clock output:** an oscilloscope or frequency counter on GP21 reads
   7.680 MHz, clean square wave (the converter is sensitive to clock
   glitches, SBAS288K p. 23). Check the system clock really is 76.8 MHz.
3. **Sample rate:** `lm_status` shows `samples_last_second` 2000 (± a few
   per 100,000 from the crystal) and `samples_lost` stays 0 over an hour.
4. **DRDY timing:** with a scope on DRDY, SCLK and CS, check that each read
   finishes well before the next DRDY (expected about 30 µs of 500 µs), and
   that there are no reads during the 16-clock update window (p. 7, t17).
5. **Pulse capture:** feed `PPS_L1`; `lm_pps` records appear every second,
   `rate_meas` is 2000 ± 0.1, and consecutive `after_ms` values drift
   slowly and smoothly (crystal offset), never jumping.
6. **PIO reads both pins** without them being handed to the PIO (true on the
   RP2040; to be confirmed for the RP2350 in its datasheet's GPIO chapter).
7. **Group delay and end-to-end timing:** flash a timing LED at the
   photodiode (head-electronics.md 6.7 step 5) and compare its edge in the
   data with the pulse. Put the result in `--group-delay-ms`.
8. **Converter stall:** pull the converter's power briefly: expect
   `adc_not_ready`, then `adc_recovered` within a few seconds.
9. **Watchdog:** confirm a forced hang resets the board and the HUB sees
   `controller_restart` and `watchdog_reset`.
10. **Range of the input:** the log amplifier output (0.5–2.5 V) must stay
    within the buffered input range, AGND to AVDD − 2 V (p. 3).
11. **USB throughput** while the HUB is busy (cameras running): no
    `output_dropped` over a night.

## 11. Decisions made here

These were open, or disagreed, in `interfaces.md` and `head-electronics.md`.

1. **System clock 76.8 MHz, not 153.6 MHz.** head-electronics.md 6.6 asks
   for 153.6 MHz to make 7.68 MHz; that is above the RP2350's 150 MHz
   rating. 76.8 MHz ÷ 10 gives exactly 7.68 MHz with the same PLL setting.
   Pulse ticks become 26 ns instead of 13 ns, which is irrelevant to a 1 ms goal.
2. **Pulse measured forward, reported both ways.** The hardware counts from
   the pulse to the *next* data-ready edge (that is what a PIO can measure
   exactly). The `lm_pps` record also gives the form head-electronics.md
   6.7 asks for: last reading before the pulse and the time from it to the pulse.
3. **`lm` blocks line up with UTC seconds:** each holds the readings from one
   pulse to the next (1,999–2,001 readings), not a fixed 2,000.
4. **`t` = data-ready time minus a group delay of 0.3167 ms** (default,
   from the filter structure). head-electronics.md 6.6 estimated "about half
   of 0.68 ms" (0.34 ms).
5. **Lost readings are `null`** in `raw`, so the position of every reading
   is still its time.
6. **Extra fields and two new record types** (`lm_event`, `lm_status`);
   the `rate` field stays the nominal 2000 as in interfaces.md, the measured
   value is `rate_meas`.
7. **`PPS_L1` on GP22**, converter on SPI0 (pins in section 7). No pin
   was assigned in the documents.
8. **RDATA per reading** rather than continuous-read mode: one more byte
   per reading, but each read is self-contained, and chip-select can be
   raised between reads to re-align the interface after any glitch.
9. **Wire format:** start marker + length + CRC-32, 3-byte readings, 100
   readings per packet; resynchronisation by searching for the marker.
10. **Seconds are numbered by the HUB clock once, then by counting**, and a
    disagreement that lasts three pulses is resolved in favour of the clock
    (it was stepped). Earlier records are not rewritten; an event says so.
11. **Flicker removal** learns a 64-bin template over one flicker cycle from
    3 s before the window, at the measured flicker frequency (refined to
    0.0025 Hz), and keeps adapting it slowly except during the event. The
    alternative 2,400 samples/s clock (head-electronics.md 6.8) was not used.
12. **Calibration file** is plain `name = value` text (no extra library).
13. **On-board LED off** in the firmware, because of stray light.
14. **rp235x-hal over Embassy** (both support the RP2350).

## 12. What should change in the documents (not edited)

- `interfaces.md` 5: add `lm_event` and `lm_status` to the record types; list
  the `lm` fields above (`rate_meas`, `n0`, `boot`, `pps`, `lost`, `adc_gap`,
  `null` for lost readings); define `lm_pps` fields; state that `t` is
  data-ready time minus the group delay and that blocks are aligned to UTC
  seconds.
- `head-electronics.md` 6.6: 153.6 MHz exceeds the RP2350 rating; use
  76.8 MHz. Its question whether the exact clock is reachable is answered:
  yes (12 MHz × 128 ÷ 20).
- `head-electronics.md` 6.6: group delay estimate 0.34 ms → 0.317 ms from the
  filter structure, still to be measured.
- `head-electronics.md` 6.3: the "tens of milliseconds" stretch of a falling
  edge does not follow from its own figures (about 7.5 kHz at 1 nA is a time
  constant of tens of *microseconds*); worth re-checking.
- `head-electronics.md` 6.7 / 11.2: give `PPS_L1` a pin (GP22 here) and note
  that the Pico's own LED must be off or covered.

## 13. What is untested

- **The firmware has never run.** Clock set-up, PWM clock output, SPI
  timing, the converter set-up, the PIO pulse program, USB enumeration, the
  watchdog and the stall recovery are all unverified. Only its packet logic
  (`lm-proto`) is tested, on this computer.
- Whether the RP2350's PIO reads GP20/GP22 without owning them (bench 6).
- The real converter's group delay, the log amplifier's speed, and the
  Waveshare board's clock and supply jumpers.
- The real `lm-host --port` against a real USB device (tested only through
  a pseudo-terminal), on a Raspberry Pi 5, and over a whole night.
- The simulator is a model: its log amplifier law, noise, flicker shape and
  fireball are plausible, not measured.
- Light units: only the example calibration exists.
- The photodiode thermistor on AIN1 is not read.

## 14. Tests

`cargo test` runs 60 tests: the wire format (round trips, every kind
of damage, resynchronisation), the controller logic, the converter command
bytes, time formatting, the end-to-end runs above for each fault, the
`lm-host` program as a pipe, through a pseudo-terminal, with hourly file
rotation and with bad input (plain error messages, no crashes), and flicker
removal on synthetic data (95–99 % removed at 100 and 120 Hz, including
mains frequency off by 0.02 Hz).
