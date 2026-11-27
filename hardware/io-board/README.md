# Head I/O board — schematic and two-sided placement (first unit)

**Status, 2026-11-26: schematic done; every part placed on the real 95 × 97 mm, four-layer outline, on both sides
(decision 16); nothing routed.** Nothing has been bought, built, powered or measured. Every number below is either
read from a maker's datasheet (and the parts list says which) or worked out by hand and marked as an estimate.

This is the one small custom circuit board in the outdoor head. It takes the 12 V from the outside
power converter and shares it out through fuses, switches the five cameras, the window heaters and
the fan, keeps a hardware watchdog on the helper computer (HUB), carries the GPS receiver, and
flashes the five timing lights from the GPS pulse with no software in the way.

## The placement in short (details: `NOTES-placement.md`)

- **95 × 97 mm, parts on both sides, four copper layers: it fits.** Top 67 % full (106 parts: plugs, header, GPS
  breakout, light sources, trimmers, fuses, hot parts, test points), back 27 % (194 small resistors, capacitors,
  transistors, diodes and logic ICs, none taller than 2.7 mm). Board on four **M3 × 6 mm metal standoffs**.
- **The fibres have room now.** The five light sources sit 44 mm up the board, pointing down. Each fibre runs 15 mm
  straight, then bends (25 mm radius) forward over the board's bottom edge through a **59 × 8 mm notch in the tray's
  bottom strip** (tray x 36.9–96.1, z −155 to −147, open to the edge). The notch needs a fibre guide and a light
  seal (not designed).
- **The GPS breakout** is in the top right, turned round: its SMA points left (use a right-angle SMA plug, lead up
  into the cable alley). **Four plug-in fuses (F102, F103, F310, F320) and the eight self-resetting fuses are under
  it**: lift the breakout off its sockets to change one.
- **Checks:** ERC 0, netlist exact, board = schematic, DRC 0 failing with one accepted class (4 pad gaps inside one
  package), every fine-placement goal measured and met, every custom design rule proven to fire.
- **Routing not done:** about 20–30 hours by hand; layer plan and net-class rules are ready (`io-board.kicad_dru`).
- **Contract/tray items to fix** (`NOTES-placement.md` §8): the left-edge plugs face the HUB with only 6 mm to spare;
  the tray model still shows the sources past the bottom edge; the board stands about 25 mm off the tray, not 20.

The one-sided trial of layout start (95 × 108 mm, two layers) is described in `NOTES-layout-start.md`; its board file
is no longer kept (rebuild it with `tools/pcbgen/explore.py` if wanted).

## What is in this folder

| File | What it is |
|---|---|
| `pdf/io-board.pdf` | **Schematic, start here.** All six pages as a PDF. `svg/` has one SVG per page. |
| `exports/io-board-placement-front.pdf` (`.svg`) | **The placed board, top side**, as it sits on the tray seen from behind: outline, every top part's outline with its reference, zones and keep-outs (fibre lanes, GPS breakout). |
| `exports/io-board-placement-back.pdf` (`.svg`) | **The back**, drawn mirrored so it reads as you see it when you turn the board over: every back part with its reference, and the back keep-outs (standoffs, screw heads, the shunt's sense pair, the timing-light sinks). |
| `exports/io-board-3d-top.png`, `-3d-bottom.png` | KiCad's 3D pictures of both sides. The GPS breakout and the fibre light sources have no 3D model, so only their pads show. |
| `exports/io-board.step` | 3D model of the board with KiCad's stock part models, for the mechanical model. |
| `exports/io-board-mech.csv` | Outline, the four holes, every part (side, position, box, height, distance from the tray) in board **and tray** coordinates, the GPS body, each fibre's exit and path, and the tray notch: everything needed to update `hardware/layout/head-layout.scad`. |
| `pdf/io-board-floorplan.pdf` | The top as drawn by the placement tool (with zone labels). |
| `io-board.kicad_pcb`, `io-board.kicad_dru` | The board file (four layers) and its design rules for routing (net-class widths and separations; `NOTES-placement.md` §7). Open in KiCad to look. Parts are placed but **not routed**. |
| `mechanical-parts.toml` | Parts without a schematic symbol (GPS socket strips, standoffs, screws, fibre guide, light seal); `parts-list.csv` lists them at the end. |
| `specs/*.toml` | The pin tables. **These are the source** for the schematic. |
| `footprints.toml` | One row per footprint: was its land pattern checked against the maker's drawing (yes / partly / no / n/a), and against what. |
| `lib/mca_io.pretty/` | The two footprints drawn for this board (GPS breakout on sockets, IF-E93 fibre LED), made by `../tools/fpgen/fpgen.py`. `lib/mca_io.kicad_sym` has their two symbols. |
| `parts-list.csv` | One row per part: maker, part number, package, temperature range, key rating, datasheet link, verified or UNVERIFIED, why this part, land pattern checked. |
| `NETS.md` | Every contract signal name: on the board, which plug or header pin it leaves on. |
| `erc/erc-result.txt` | Electrical rules check result. `drc/drc-result.txt` is the board's design rules check with every accepted item explained; `drc/drc-kicad-report.txt` is KiCad's own report. |
| `NOTES.md` | Capture findings (schematic pass). `NOTES-layout-start.md`: layout start — datasheets, footprints, the one-sided fit trial. **`NOTES-placement.md`: this pass** — the two-sided placement, the fibres, checks, routing plan, contract findings. |
| `build/` | Scratch output of the last check (netlist, JSON, `build/layout/fit-report.md`, `placement-check.md`, `routability.md`, the fit experiments in `build/layout/explore/`). Can be deleted. |

Words used below: **rail** = a supply voltage on the board; **net** = one electrical connection; **courtyard**
= the keep-clear outline around a part that no other part may enter; **ERC/DRC** = KiCad's electrical / design
rules checks; **routing** = drawing the copper tracks (not done yet).

## How to regenerate and check

From the `hardware/` folder: `tools/build.sh`. One command: tests, the two footprints, the schematic, ERC,
netlist round trip, the footprint-check table, the board's design rules check **including a check that the
board matches the schematic part for part and pin for pin**, the parts list, the net table, the placement checks
(two-sided rules and the fine-placement goals), a proof that each custom design rule fires, the routing workload
count and the exports. Any new error, unexplained warning, unaccepted DRC item, board/schematic difference, missed
placement goal or dead design rule fails it. About two minutes. Needs only the KiCad 10 flatpak and plain Python 3.

The build never moves parts. To place them again (after a schematic change, or a change in
`../tools/pcbgen/floorplan.py`): `python3 -m tools.pcbgen.populate io-board` (re-places every part, both sides,
about 100 s), then `tools/build.sh`.

**Last result (2026-11-26):** ERC 0 errors, 0 warnings. Netlist round trip exact: 172 nets, 750 pin connections.
Board: 304 of 304 parts placed (106 top, 194 back, 4 holes), every pad on the right net, schematic parity 0 issues,
**DRC 0 failing**; accepted: 4 pad gaps inside one package below the 0.4 mm 12 V clearance (ADP7142 ×2, INA226);
unrouted connections reported (≥ 499, there is no routing). Placement checks: all goals met. Parts list: 229
verified, 11 UNVERIFIED, 64 pads/holes/jumper, plus 10 mechanical lines (UNVERIFIED).

## What each block does (one sheet each)

**1. Power (sheet 01).** The 12 V lead from the outside converter (run 3) plugs into a latching
Mini-Fit Jr plug. Then, in order: the 7.5 A blade fuse; a P-channel MOSFET that blocks power if
the plug is ever wired backwards (it loses about 0.25 W instead of the 2.5 W a diode would); a
surge clamp (TVS) and a 470 µF bulk capacitor; a 12 milliohm current-sense resistor read by the
INA226 power monitor at address 0x40 on the first sensor bus. After that comes `V12`, shared
out through replaceable plug-in fuses: HUB 2 A (plug J102, run 16), network switch 1 A (J103,
run 15), and this board's own 0.5 A branch, which feeds the two regulators and the rain sensor.
`V3P3_T` (always-on 3.3 V for the GPS, pulse buffers, LED drivers, watchdog and logic) and
`V5A` (quiet 5 V for the light meter) each come from an ADP7142 regulator that accepts up to
40 V in, with a resistor in front to take some of the heat.

**2. Cameras (sheet 02).** Five high-side switches, one per camera (runs 10–14), each with
a self-resetting fuse and a 3 ms soft turn-on. Since layout start all five leave on **one 10-way
latching plug, J210** (pin 1/2 = camera C1 12 V/ground, 3/4 = C2, … 9/10 = C5), because five 2-pin
plugs did not fit the edge. The HUB's line `CAM_PWR_Cn` high = on. If the HUB
is off, restarting, or has not set its pin, the camera stays on (interfaces.md 9.1).
**Start-up stagger (added on request):** at power-up the cameras start at
**C1 0 s, C2 ≈ 3 s, C3 ≈ 5 s, C4 ≈ 7 s, C5 ≈ 9 s**, each within about ±20 % (so C5 lands somewhere
between about 7 and 11 s; neighbours always stay 2 s ± 0.4 s apart because one oscillator times
them all). A small counter and shift register do this; once a camera's slot has passed, its flag
stays set for as long as the board has power, so afterwards the HUB switches any camera off and on
freely. The delay happens only when the 12 V itself comes on, not when the HUB reboots.

**3. Watchdog, heater, fan (sheet 03).** The watchdog counts about 10 s; any change on
`WDOG_KICK` (rising or falling) restarts the count. `WDOG_OK` is high while it is being fed. At
power-up it starts **not satisfied** (low) until the first kick. The window heaters get power only
while `HEAT_EN` is high **and** the watchdog is fed **and** the external over-temperature cut-out
(pins 1–2 of the 6-way plug J310) is closed; with nothing in J310 the heaters can never run.
J310 also carries the heater feed (pins 3–4, run 18) and the fan (pins 5–6, run 19): one plug instead of
three, again to fit the edge. They switch on over
about 1 s and off over about 3–4 s, so the 12 V supply sees no sudden step. The fan runs when
`FAN_EN` is high **or** the watchdog is not fed. Also on this sheet: the power-on reset and the
"HUB is off" detector (it watches the HUB's own 3.3 V on header pins 1 and 17).

**4. GPS and timing lights (sheet 04).** The SparkFun MAX-M10S breakout plugs into sockets on the
board and is always powered from `V3P3_T`; its antenna stays on its own SMA lead. Its pulse goes
through one clean-up buffer, then one buffer per user: `PPS_HUB` (to the HUB), `PPS_L1` (to the
light meter) and the LED drivers. The five timing lights are transistor current sinks, each
adjustable from about 1 mA down to about 1.4 µA with a 25-turn trimmer, gated by `TL_EN`
(HUB low = lights off; HUB off = lights flash). **The LED is the Industrial Fiber Optics IF-E93**:
a green (522 nm) LED already inside a plastic housing that takes 1 mm-core, 2.2 mm-jacket plastic
optical fibre with no connector — cut the fibre square, push it in, tighten the nut.
Before fitting the breakout, **cut its PWR and PPS LED jumpers** (stray light).

**5. Connectors (sheet 05).** The 40-pin box header for the ribbon from the HUB, pin for pin as
`enclosure-and-wiring.md` section 7, with a 100 Ω resistor in series with every signal. The 5 V
pins are not connected: this board does not power the HUB through the header. The resting
resistors from interfaces.md 9.1 are here. Plugs for the inside sensors (run 25), the outside
sensors (run 26: second sensor bus, rain sensor serial, rain flag, 12 V and 3.3 V) and the light
meter (run 24: `V5A`, ground, `PPS_L1`, screen). Every line that leaves through a plug has a series
resistor and clamp diodes.

Root page: four M3 mounting holes on the chassis net; **H1 (next to the power entry) is also the
earth-bonding point** — the run-32 ring lug goes under its screw (interfaces.md 10.4; the separate fifth
bonding hole H5 was removed at layout start) — and the one link (R001, 0 Ω) that joins board ground to
chassis.

## Worst-case arithmetic

Conditions: `V12` up to 12.6 V (and 15 V, the surge clamp's stand-off, for a check), +70 °C air
inside the box. Datasheet values are named; everything else is my estimate.

**Regulator heat.**
- `V3P3_T`, 45 mA budget (GPS module 15 mA typical in acquisition per u-blox Table 15, plus the
  breakout's backup-battery charge, five LED sinks at 1 mA, logic, power light; generous). R103
  (100 Ω) drops 4.5 V and takes 0.20 W. U102 sees 8.1 V and takes (8.1 − 3.3) × 0.045 = 0.22 W.
  With the datasheet's 52.7 °C/W that is +11 K; assuming twice that on our two-layer board, +22 K →
  **about 92 °C** at +70 °C inside (ambient rating 125 °C, junction max 150 °C). At 15 V in:
  0.32 W → about 104 °C.
- `V5A`, 50 mA: R104 (47 Ω) drops 2.35 V (0.12 W); U103 takes (12.6 − 2.35 − 5) × 0.05 = 0.26 W →
  **about 96 °C**. At a 9 V dip on `V12` it still has 1.65 V of headroom (dropout 0.2 V).

**Shunt and power path.** 12 mΩ shunt: INA226 full scale 81.92 mV → **6.8 A full scale**,
0.21 mA per count. At the 4.5 A worst-case head load: 54 mV, **0.24 W** in a 1 W part; at the 7.5 A
fuse rating 0.68 W. Reverse-polarity MOSFET Q101: 8.1 mΩ at −10 V (datasheet), call it 12 mΩ hot:
4.5² × 0.012 = 0.24 W, × 50 °C/W = +12 K.

**Heater switch (Q310, DPAK).** On: 0.58² × 0.012 = 4 mW. While ramping, a switch feeding a
resistor averages one-sixth of the load power: 7 W / 6 = 1.2 W, for about 1 s on (≈ 1.2 J) and
about 3–4 s off (≈ 4 J). headctl changes the heater at most once a minute. The DPAK on copper
takes this with a rise of tens of K at most (estimate; the transient thermal curve was not read).
The 1 s depends on the 4.7 µF gate capacitor, which keeps only about 60 % of its value at 12 V
(ceramic DC-bias loss): expect 0.6–1.4 s.

**Camera switches.** 0.42 A × 0.42 A × ~0.1 Ω = 18 mW each. Soft start 3 ms → a camera with
100 µF of input capacitance draws about 0.4 A while starting. **Self-resetting fuse (changed at
layout start):** the old 1812L075/24 held only **0.45 A** at +70 °C (Littelfuse table; the 0.49 A
figure here before was the 13.2 V version's) against an estimated 0.42 A camera. Now **Bourns
MF-MSMF110/24X**: holds 0.73 A at +70 °C (1.7 × the camera), trips at 2.2 A (at 23 °C), in 0.5 s
at most at 8 A; 24 V maximum, which is the TVS clamp level; up to 0.18 Ω, so about 32 mW at 0.42 A.
Bourns says it should not be hand-soldered: fit these five with hot air or a hotplate. In a dead
short the Si2319 carries the trip current until the fuse opens (2.2 A × 0.12 Ω hot ≈ 0.6 W for
a few seconds in a SOT-23: hot but brief; check on the bench).

**LED current range.** (3.3 − 0.65 V) / 2.7 kΩ = **0.98 mA** with the trimmer at zero;
(3.3 − 0.5 V) / 2.0027 MΩ = **1.4 µA** at full trim.

**Watchdog timing.** Oscillator 1/(2.2 × 100 kΩ × 5.6 nF) = 812 Hz (TI's formula for the
74HC4060); timeout = 8192 counts = **10.1 s nominal**, about **8–12 s** allowing ±20 % for the
oscillator at 3.3 V (estimate, not measured). headctl kicks every 0.5 s, so there is about 16 times
margin. If headctl hangs, the heaters are commanded off 8–12 s later and are fully off about 3–4 s
after that.

**Start-up stagger.** 1/(2.2 × 47 kΩ × 4.7 nF) = 2.06 kHz; 4096 counts = 1.99 s per step; first step
after 1.0 s. Cameras at 0, 3.0, 5.0, 7.0, 9.0 s nominal, ±20 % (estimate).

**Timing-light delay.** Logic: two buffers (4.6 ns max each) plus one AND gate (4.1 ns max) =
**under 15 ns**. The LED itself must charge its capacitance (65 pF, IF-E93 datasheet, plus about
5 pF) by about 2.4 V before it lights: t = 70 pF × 2.4 V / I.

| LED current | 1 mA | 100 µA | 20 µA | 10 µA | 1.4 µA |
|---|---|---|---|---|---|
| Added delay (estimate) | 0.17 µs | 1.7 µs | 8 µs | 17 µs | 120 µs |

So the 25 µs target holds only for about 7 µA and up. **Recommendation: run every light at 20 µA
or more and do the rest of the dimming optically** (fibre end angle, a neutral-density gel), as
head-electronics 4.3 already suggests. The channel-to-channel spread is then set by how differently
the five trimmers are turned: at 20–40 µA it is a few µs. Measure each channel once on the bench.

`PPS_HUB` adds under 10 ns of buffer delay; `PPS_L1` adds about 0.1 µs (1 kΩ into the cable).

## Layout rules (for whoever routes it)

Full reasoning in `NOTES-placement.md` §7 (and `NOTES-layout-start.md` §5); the minimums are enforced by
`io-board.kicad_dru`, and `tools/pcbgen/rulecheck.py` proves in every build that each of them fires.

| What | Rule |
|---|---|
| Layers | L1 top: parts, main 12 V copper, hot parts' copper; L2: **solid ground, one piece, not split**; L3: 12 V bus area, V3P3_T, HUB_3V3, V5A, slow signals — nothing on L3 under the light sources, trimmers or fibre zone; L4 back: small parts and most logic wiring, ground fill |
| Main 12 V path: J101 → F101 → Q101 → R102 shunt → `V12` bus → branch fuses (4.5 A worst case, 7.5 A fuse) | Copper areas on L1 and L3, via-stitched; tracks ≥ 1.5 mm on the top (2.5 mm aimed), ≥ 3 mm on the 0.5 oz inner layer; never on the back |
| HUB branch `V12_HUB` (2 A fuse) | 1.0 mm (0.8 mm gives +10 °C at 2 A) |
| Camera, heater, fan, switch feeds | 0.8–1.0 mm, never below 0.6 mm (0.5 mm only where a track must pass between J210's pins) |
| 12 V copper to anything else | 0.4 mm (outdoors, condensation; IPC asks only 0.1 mm below 30 V) |
| Shunt R102 | Kelvin: two thin tracks (0.2–0.4 mm) from the inner ends of the shunt pads, two vias, to U101 pins 10 (IN+) and 9 (IN−) on the back, as a pair; the strip of back under R102 is kept clear for them |
| Hot parts (Q101, Q310, R102, R103, R104, U102, U103) | Copper area under and around each on the top, vias to the inner layers; all are ≥ 22 mm from the GPS sockets and the sinks |
| Timing-light sinks (`LED_T/E/B/R1..5`, 1.4 µA–1 mA) | Outer layers only; 0.6 mm from any other net; a ground guard ring round each sink node; no other net under them; solder-mask-covered, cleaned of flux (leakage). The test pad TP4n0 is 22 mm from its source: keep its track guarded too |
| Pulse fan-out (`PPS…`, `LED_DRV`) and the quiet 5 V `V5A` | 1 mm from 12 V copper and from the camera/heater/fan gate ramps; over unbroken ground; `PPS_L1` and `V5A` straight to J504 (U103 is 3.7 mm from it) |
| Ground | Solid on L2; GND to chassis only through R001/C001 at H1 (the four hole rings are chassis) |

## Provisional or unverified — the full list

1. **Fit and placement:** done on 95 × 97 mm, both sides, four layers (`NOTES-placement.md`). Top 67 % full.
2. **Plug consolidation** (cameras on one 10-way plug J210; cut-out, heaters and fan on one 6-way J310): accepted
   (decision 16). **Left-edge plugs face the HUB with 6 mm to spare** (`NOTES-placement.md` §8.1): to be decided.
3. **Fibres:** sources set back 44 mm, fibres bend over the bottom edge into a 59 × 8 mm tray notch. The fibre guide
   (MP9) and the notch's light seal (MP10) are not designed; the tray drawing does not have the notch yet.
4. **J501 (40-pin)** stands just inboard of the left plugs (x 14–24 mm), from 22 mm below the top edge.
5. Molex Micro-Fit plugs J102, J103, J210, J310, J502, J503, J504: part numbers, temperature range and the
   land patterns not confirmed (Molex pages timed out); check the exact suffix (pegs or metal clips).
6. Keystone 5005/5006 test points (TP107, TP108, TP591): temperature range not found.
7. C001 (10 nF 100 V 1206): only a distributor listing read.
8. DC-bias loss not read for the 2.2 µF and 1 µF capacitors; the 10 µF 16 V part is Murata's named
   successor (GRM31CR71C106KAC7) of the sheet that was read.
9. Footprints whose land pattern was not compared with the maker's drawing: see `footprints.toml`
   (8 parts yes, 59 partly, 173 no — mostly standard resistors, capacitors and plugs). The IF-E93 footprint
   is from a low-resolution drawing: check it against a real part before ordering. The ADP7142's exposed
   pad and the WSL2512 shunt's Kelvin land are the two most worth checking.
10. The SparkFun breakout's socket strips, male headers, standoffs, the board's standoffs and the light sources'
    screws are now in the parts list (`mechanical-parts.toml`), all UNVERIFIED (no maker page read).
11. Heights of the Molex plugs, the fuse holder with fuse and the GPS stack are estimates (all under 20 mm).
12. Camera fuse MF-MSMF110/24X: 24 V maximum equals the surge clamp's level; Bourns advises against hand
    soldering (use hot air).
13. Fuse sizes, shunt value, watchdog and stagger timing, heater soft start, LED delays and regulator
    temperatures: bench values, as before (old items 11–17, 19).
14. First-bus pull-ups R541/R542: fit only if the CM5 carrier has none.
15. The IF-E93 is rated only to +60 °C (box may reach +56 to +80 °C).
16. The 1812 self-resetting fuses' range (−40 to +85 °C) is read from the maker's derating table.
17. Not done: routing, copper areas and ground pour, fabrication outputs (Gerbers, drill, pick-and-place for both
    sides), and any check of the board against the real tray. Done this pass: two-sided fine placement (each
    decoupling capacitor at its pin, sinks at their sources, buffers at the pulse pin), silkscreen clean-up.
18. Fuses F102, F103, F310, F320 and the eight self-resetting fuses are under the GPS breakout: lift it to reach them.
