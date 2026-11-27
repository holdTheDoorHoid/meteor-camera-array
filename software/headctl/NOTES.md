# headctl notes: where the contract was unclear, and how it was read

2026-11-26, first build. `docs/interfaces.md` was not edited; these are for
whoever revises section 9.

## Problems with the contract

1. **The start-up stagger cannot stagger anything at power-up.** 9.1 makes
   `CAM_PWR_Cn` rest high (camera on) so that losing HUB never loses video. So
   when the head gets power, every camera starts at once, long before Linux and
   headctl are up. 9.3's "switch cameras on one at a time, 2 s apart" then only
   releases lines that are already released. headctl does exactly that (and
   records it), and the stagger does real work only when cameras come back after
   the daylight rule. If the inrush of five cameras at once matters, it needs a
   power-up delay on the I/O board itself. Hardware question.
2. **Fan rule vs head-electronics.md 7.4/8.1.** Those sections say the fan runs
   all night and does most of the anti-dew work; 9.3 says on above 35 °C inside,
   off below 30 °C. The corrections block at the top of head-electronics.md says
   the lenses sit in closed pods, so the fan cannot reach the windows. headctl
   follows 9.3.
3. **Where the power limit applies.** The power monitor measures the 12 V side;
   the power classes (51 W / 71 W) are at the cable end. headctl compares the
   measured 12 V power with `limit_w` (45 W ≈ 50 W at the cable at 90 %
   conversion, just under the lower class), which seems to be the intent.
4. **"Use the estimates in the settings file"** names no figures. Defaults are
   the clear-night ("typical") loads from head-electronics.md 3.1: 12.5 W base +
   3.5 W per camera + 1 W fan. With the peak figures instead (about 47 W without
   heaters) the heaters could never come on while the monitor is lost. Owner's
   choice; it is a setting.

## Readings of things the contract leaves open

- **60 s between changes** applies to ordinary dew-rule changes. Switching off
  for safety (sensor lost, inside over 40 °C, power over the limit, camera
  start-up hold, shutdown) is immediate.
- **Inside sensor lost** (not covered): heaters off, because the 40 °C ceiling
  cannot be checked; fan on.
- **Inside ceiling**: no hysteresis specified; none added. The 60 s gap damps it.
- **Heater hold while cameras start** is also applied when the daylight rule
  brings the cameras back.
- **"Kick only after a pass finished on time"**: "on time" = within
  `pass_deadline_s` (1 s) of when the pass was due.
- **`hub_power.heater`, `fan`, `cams`** are what headctl commands. Whether the
  heaters really have power also depends on `WDOG_OK` and the cut-out; both are
  visible (`wdog_ok`, `in_c`).
- **`wdog_ok`** is `null` if the pin cannot be read, by the "never a made-up
  value" rule, although the contract shows a plain bool.
- **`rain`** comes from the `RAIN_OC` flag (works without the serial link),
  **`rain_level`** from the serial link. When the RG-9 says "TooCold" it forces
  its level to 0; that 0 is not a measurement, so it is recorded as `null` (same
  for "LensBad").
- **Dew point below 0 °C** is over water (Magnus constants for water); the frost
  point is slightly higher, so in frost the heaters may come on slightly late.
- **Event names** are not fixed by the contract; the README lists them. A `rain`
  event on flag changes is added (not in 9.4's list).
- **File name**: `headctl-YYYY-MM-DD.jsonl` (9.4 only says one file per UTC day).
- **Manual camera off** (`cam C3 off`) lasts until `cam C3 on` or a restart; on
  shutdown every line is released, so a manually switched-off camera comes back on.
- **I2C reads are tried twice** before a sensor counts as lost, so one disturbed
  transfer does not produce a lost/back pair of events.
- **Cameras**: the unit is "four-camera" but the pin plan has five switches (C5 =
  spectral camera). All five are listed by default.

## Design notes

- One thread. The pass, the sensor round and request handling all happen in the
  loop that kicks, so anything that hangs stops the kicks. Request handling is
  bounded (two per pass, 0.1 s each).
- GPIO lines are requested one by one so each can switch between driven and
  released on its own. Released = input, bias disabled.
- If a sensor bus or the serial port cannot be opened, `run` keeps going with
  those readings `null` (event `hardware_missing`). Without GPIO it stops: it
  could not feed the watchdog.
- The simulator's sensors answer with exact bytes (checksums computed the same
  way as the chips), so the real drivers are exercised; the SHT45 model refuses to
  answer earlier than 8.3 ms after the command, as the chip would.
