# Head I/O board — capture notes and findings

2026-11-26, schematic capture, first pass. Nothing built or measured. Contract documents were not
edited; each problem below says how it was read in the schematic.

## A. Places the contract or pin plan was ambiguous or wrong

1. **`CAM_PWR_C1`…`C5` means two different things.** `interfaces.md` section 7 and
   enclosure-and-wiring runs 10–14 use it for the *switched camera power*; section 9.1 and the
   40-pin plan use it for the HUB's *control line*. Read as the control line (9.1 is newer and the
   pin plan needs it). The switched 12 V outputs are named `CAM_V12_C1`…`C5`. Same pattern for the
   heater and fan: `HEAT_EN`/`FAN_EN` are control lines, outputs are `V12_HEATER`/`V12_FAN`.
2. **Section 7 still says that when `WDOG_KICK` stops "heaters fall back to a thermostat".**
   Section 9.1 says there is no thermostat fallback in the first unit. Captured 9.1: heaters simply
   off. Section 7's text should be brought into line.
3. **Resting pull-ups and an unpowered HUB.** 9.1 asks for a board pull-up (4.7 kΩ or stronger) that
   keeps cameras and timing lights on when the HUB is off. A pull-up to an always-on 3.3 V would
   push about 0.6 mA per line (about 3.6 mA for six lines) into the pins of a switched-off Compute
   Module through its protection diodes, which Raspberry Pi advises against. Captured instead: the
   4.7 kΩ pull-ups go to the HUB's own 3.3 V (header pins 1/17), which beats the ~50 kΩ pin
   pull-down whenever the HUB is powered, and a detector forces cameras and lights ON whenever that
   3.3 V is absent. Same outcome as 9.1 in every state; please confirm this reading.
   The same idea is used for every board-to-HUB signal (`PPS_HUB`, GPS TX, `WDOG_OK`, rain serial):
   their buffers run from the HUB's 3.3 V, so the always-on GPS and timing logic never feed a dead HUB.
   The board does draw a few mA from those pins (sensor supply, pull-ups, INA226, buffers); it does
   not supply the HUB.
4. **Start-up stagger vs resting-on.** 9.3 says headctl switches cameras on one at a time, 2 s
   apart, at start-up; but with the 9.1 resting state the cameras are already on before headctl
   runs. Added on the coordinator's request: a hardware stagger at 0/3/5/7/9 s from board power-up.
   headctl's start-up stagger only matters if it first switches cameras off.
5. **First sensor bus pull-ups.** head-electronics 11.2 says "pull-ups at HUB"; the task says on
   this board. The Pi 5 board has 1.8 kΩ on GPIO2/3; whether the CM5 or its Waveshare carrier does
   is not known. Captured: 4.7 kΩ on this board (R541/R542), to be removed if the carrier has its own.
6. **`PPS_L1` series resistor.** head-electronics 4.2 says 33–100 Ω. The light meter's controller
   is powered from the HUB's USB (run 23), so it can be off while this always-on pulse runs, and a
   100 Ω resistor would push up to ~25 mA into it. Captured 1 kΩ (about 3 mA worst case, 0.1 µs
   edge delay, which the light meter's pulse capture does not care about). Which end of run 24
   `PPS_L1` reaches (front board, or the Pico's GP22 on the tray per the corrections block) is
   not settled; the board only provides it on the run-24 plug.
7. **Run 24 is "4 wires, screened" but carries three signals** (`V5A`, ground, `PPS_L1`). Read the
   fourth pin as the screen, bonded to ground at this end only through R558 (0 Ω).
8. **What `V5A` feeds.** head-electronics 3.4 lists ADL5304, ADS1256 analogue supply and the Pico 2;
   the cable list sends `V5A` only to the front board, and the Pico is USB-powered. Sized for the
   task's 50 mA. The converter board's supply path should be settled in the light-meter design.
9. **LED anode supply.** head-electronics 4.3 offers `V3P3_T` or `V5`. A green LED (about 3 V) plus
   the sink's 2.7 V emitter voltage cannot work from 3.3 V, and there is no `V5` on this board.
   Captured: anodes on 12 V through a 100 Ω + 10 µF filter (`V_LED`).
10. **1 µA trim vs the 25 µs delay target.** head-electronics 4.4 estimates "under about 25 µs";
    the task asks for trim down to about 1 µA. With the fibre LED's 65 pF the delay is about
    120 µs at 1.4 µA and passes 25 µs below about 7 µA. Both are kept: the range reaches 1.4 µA,
    and the README recommends running at ≥ 20 µA with optical dimming.
11. **`RAIN_*`** is a wildcard in section 7. Board names: `RAIN_TX` (HUB to sensor, pin 7),
    `RAIN_RX_H` (sensor to HUB, pin 29), `RAIN_OC` (pin 31). The RG-9's serial is 3.3 V TTL
    (Hydreon manual rev 1.200), so no level shifting was needed.
12. **Outside plug uses all eight wires** of run 26's "6–8": 12 V, ground, 3.3 V, two bus lines,
    rain flag, rain TX, rain RX. No spare; a second ground needs a 10-way plug.
13. **Second serial port on GPIO4/5** is "not confirmed" for the CM5 in the pin plan; captured as
    planned.
14. **Header 5 V pins (2, 4)** left unconnected because the HUB is powered by its own 12 V lead (run
    16). If anyone plugs a ribbon that bridges them to something, nothing on this board is affected.

## B. Design findings

1. **Watchdog chip rejected.** The MAX6369 family (pin-selectable timeouts, any-edge input) gives a
   100 ms *pulse* on timeout, not a "still fed" level, and starts "satisfied" during its start-up
   delay. Used a counter (74HC4060, 10 s by counting an RC oscillator) plus a latch (74LVC1G74)
   cleared at power-up and preset by every kick edge. No large timing capacitors.
2. **Integrated load switches rejected** for the cameras: the common ones (e.g. 18–20 V parts)
   have too little margin over a 12 V rail whose surge clamp reaches 24 V. Discrete 40 V P-MOSFETs
   with a gate-drain capacitor give a controlled 3 ms ramp.
3. **Heater switch is high-side** so the heater wires in the nose sit at 0 V when off.
4. **INA226 powered from the HUB's 3.3 V**: its SCL pin may not go above its own supply + 0.3 V,
   and the bus pull-ups are on the HUB's 3.3 V. It measures only while the HUB is up, which is
   the only time anything reads it.
5. **Camera self-resetting fuse margin at +70 °C** is thin (0.49 A hold vs ~0.42 A estimated).
6. **IF-E93 is the only fibre LED found** that takes the 2.2 mm / 1 mm plastic fibre without a
   connector and is green; it is rated only to +60 °C. Fallbacks: IF-E96E (red, 660 nm, 30 pF, same
   housing; temperature not read) or Broadcom Versatile Link (needs crimped connectors).
7. **GPS breakout pin-out** read from SparkFun's schematic V10 (8-way J5: GND, 3.3V, SAFE, TXO, RXI,
   PPS, INT, RESET; 4-way J3: GND, VCC, SDA, SCL). The product page says the antenna is an SMA on
   the breakout. Its PWR and PPS LEDs must be disabled by cutting their jumpers.
8. **Board area is not checked** (see README item 21).

## C. How the tooling was used

The generator is a copy of the owner's wildlife-station `tools/schgen` (see `../tools/README.md`
for what changed). Python standard library only; nothing installed. KiCad 10.0.6 flatpak.
