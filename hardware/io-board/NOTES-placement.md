# Head I/O board — the real placement: 95 × 97 mm, parts on both sides, four layers

2026-11-26. Follows decision 16 (interfaces.md 11.3). Nothing built, bought, routed or measured. The contract
documents (`docs/`, `hardware/*.md`) and the tray model (`hardware/layout/head-layout.scad`) were **not** edited:
section 8 lists what in them is now out of date, with the numbers needed to fix it.

Words: **top** = the component side, which faces you when you look at the tray from behind; **back** = the side that
faces the aluminium tray; **courtyard** = the keep-clear outline round a part; **fill** = how much of the usable board
the parts' courtyards cover; **lane** = the strip of board under a fibre that is kept clear.

## 1. Short answer

- **95 × 97 mm two-sided works.** All 304 parts are on the board, every pad on the right net, and every check
  passes (section 6). **Top 67 % full** (106 parts), **back 27 %** (194 parts). The top is above the 65 % rule of
  thumb, but most of its area is big parts with few pins (plugs, the 40-pin header, the GPS breakout, the five light
  sources), so the routing load on the top is light; the back, where most of the wiring is, has room to spare.
- **The fibres now really have room** (section 3): the five light sources moved 44 mm up the board, pointing down;
  each fibre runs 15 mm straight over the board, then bends forward over the bottom edge into a **notch in the tray's
  bottom strip, 59 × 8 mm** (tray x 36.9 to 96.1, z −155 to −147, open to the tray edge).
- **What it cost:** the sources and their fibre lanes now take the lower right two-thirds of the top; the GPS
  breakout moved up and is turned round (its SMA now points left, so the antenna lead needs a right-angle plug and
  goes up into the cable alley); the four plug-in branch fuses and the eight self-resetting fuses sit **under the GPS
  breakout** — to change F102, F103, F310 or F320, lift the breakout off its sockets (four nylon screws).
- **Standoffs: 6 mm, metal (M3).** Nothing on the back is taller than 2.7 mm (the 10 µF 1210 capacitors), so at
  least 3.3 mm stays between the back parts and the tray. The back keeps clear of the four standoffs, the GPS
  breakout's nylon screw heads and the light sources' M2.5 nuts.
- **Routing (not done): about 20–30 hours by hand** for someone competent (section 7). An automatic router could do
  a useful first pass on the ordinary logic nets only, and none is installed here.

## 2. What went where

| Side | Parts | What |
|---|---|---|
| Top | 106 + 4 holes | 9 plugs and the 40-pin header; GPS breakout; 5 light sources and their 5 trimmers; the power entry (F101, Q101, C101, R102); the hot parts with copper under them (Q101, Q310, R102, R103, R104, U102, U103); all 14 fuses (5 plug-in, 1 blade, 8 self-resetting); the power-good LED and its cut jumper; all 62 test points |
| Back | 194 | 100 resistors, 44 capacitors, 18 small transistors, 13 diodes (BAT54S clamps, the two TVS SMA diodes, zener, Schottky) and 19 small ICs (SOIC-14/16, SSOP-8, TSSOP-10, SOT-23-5/6) |

Rules the placement tool enforces (`tools/pcbgen/twoside.py`, checked again by `tools/pcbgen/placecheck.py` in every
build): only small passives and small ICs on the back, none taller than 3 mm, none through-hole, each at least
0.5 mm from every through-hole pin (so the iron reaches the joint); everything plugged, adjusted or probed, every
fuse, every hot part and everything tall on the top; 0.5 mm between courtyards on both sides (hand soldering);
nothing over 6 mm under the GPS breakout; nothing under a fibre.

**Fine placement, as measured** (`build/layout/placement-check.md`; the build fails if any of these slips):

| Goal | Result |
|---|---|
| Decoupling capacitors at their ICs (31 of them; on the back, under or beside the IC) | median 2.6 mm, worst 7.3 mm pad to supply pin (C407), limit 8 |
| Each sink transistor next to its own light source | collector 6.0 mm from the source's cathode pin, all five the same; emitter resistor 5.7 mm from the emitter |
| Each trimmer next to its own source | right beside its own fibre, just below the source's nut; pin 1 (the microamp node) nearest the source, 21 mm from the cathode; the two ground pins face away |
| Pulse buffers at the GPS pulse pin | U402 input 3.4 mm from the breakout's PPS pin; U403/U404/U405 4.6–9.3 mm from U402 |
| Quiet 5 V regulator U103 next to its plug J504 | 3.7 mm, bottom-left corner, > 25 mm from any switch |
| Shunt R102 with a Kelvin path | INA226 U101 on the back right beside it, IN+/IN− pins 5–6 mm from the shunt pads; the strip of back under R102 is kept clear for the two sense vias |
| Camera switches near the 10-way plug, in channel order | Q210–Q250 on the back in one row along the alley edge under J210/J310, **C1 to C5 from left to right**; C1–C3 5.0–7.1 mm from their own output pins, C4 16.5 mm and C5 20.0 mm (J210 has C1–C3 in its outer row of pins and C4–C5 in its inner row, so a strictly ordered row cannot be next to all five) |
| Power entry in the order the current flows | J101 → F101 → Q101 (reverse-polarity FET) → TVS D101 on the back at Q101's output → C101 → R102 shunt → V12; 64 mm of path |
| Hot parts away from the GPS sockets and the sinks | every hot part ≥ 22 mm from both (limit 10) |

**Pulse fan-out to the five lights.** One gate (U305, on the back under the middle source) drives five 100 Ω base
resistors. Estimated track lengths gate → resistor → transistor base: 13.8 mm (middle channel) to 39.8 mm (outer
channel). **Mismatch 26 mm = about 0.17 ns** at 6.7 ps/mm on FR4 — five orders of magnitude below a microsecond. The
real channel-to-channel spread is the light's own switch-on delay (0.17 µs at 1 mA, about 8 µs at 20 µA, set by each
trimmer; README "Timing-light delay"), so equalising the tracks further buys nothing.

Fill per region (`build/layout/fit-report.md`):

| Region | Top | Back |
|---|---|---|
| Alley edge: four plugs, heater switch | 68 % | 39 % |
| Left edge: four plugs and the 40-pin header | 78 % | 27 % |
| Power entry, shunt, 3.3 V regulator | 72 % | 49 % |
| GPS breakout and what is under it | 64 % | 50 % |
| Light sources (bodies and nuts) | 84 % | 13 % |
| Fibre zone: trimmers and test points between the fibres | 28 % | 1 % |
| Bottom-left: quiet 5 V regulator | 44 % | 10 % |
| **Whole side** | **67 %** | **27 %** |

## 3. The fibres: where they go

**The problem.** In the trial the sources sat on the bottom edge with the fibres pointing down, but only about 6 mm
of box is left beyond the tray there, and 2.2 mm plastic fibre needs a 25 mm bend.

**What was considered.**
- *Pointing sideways along the bottom edge toward the strip under the HUB:* the fibres would have to pass under the
  HUB at tray z below −136, i.e. within the bottom 5.5 mm of the board. One source fits there; five in a row would
  shine into each other, and stacking them pushes the upper ones into the HUB (30 mm tall). Rejected.
- *Pointing up into the cable alley:* the top edge already holds four plugs (55 mm of its 78 mm usable length); the
  five sources need 63 mm. Rejected.
- *Standing vertically:* the IF-E93 is a right-angle housing only; a fibre pointing away from the tray would also need
  a 180° turn (50 mm) in 45 mm of space. Rejected.
- *Board slots (fibre dives through the board and the tray under it):* possible, but needs about 7 mm more fibre over
  the board than the chosen way and cuts the ground plane. Kept as the fallback.
- **Chosen: sources set back, pointing down the board, the bend happening over the bottom edge.**

**The geometry** (board coordinates: y measured down from the top edge; the board's bottom edge is y 97 = tray z
−141.5; heights above the tray's rear face; 6 mm standoffs):

| Point | Board y | Tray z | Fibre centre above the tray |
|---|---|---|---|
| Source origin (row of five, x 30.5 / 43.5 / 56.5 / 69.5 / 82.5 = tray x 40.5 … 92.5, 13 mm apart) | 53.4 | −97.9 | — |
| Nut tip: fibre leaves the source heading down the board | 70.5 | −115.0 | 14.6 (axis 6.98 mm above the board, IF-E93 sheet) |
| 15 mm straight, then the 25 mm bend toward the tray starts | 85.5 | −130.0 | 14.6 |
| Fibre passes the board's bottom edge (its underside 3.1 mm above the board) | 97.0 | −141.5 | 11.8 |
| Fibre crosses the tray's rear face | 108.2 | −152.7 | 0 |
| Fibre crosses the tray's front face, then heads straight forward to the nose | 109.4 / 110.5 | −153.9 / −155.0 | −3 / … |

- **Notch in the tray:** 59.2 × 8 mm, tray x **36.9 to 96.1**, z **−155 (the tray edge) to −147**, open to the edge.
  It covers each fibre ± 3.6 mm across and leaves 4.5 mm above where the fibres meet the tray. 8.9 mm of tray is
  left at the right-hand corner (x 96.1–105).
- **Clearances:** fibre to the box wall about 5 mm (wall assumed 4 mm, not checked); fibre underside 5.9 mm above the
  board along the straight part and 3.1 mm at the board edge; the bend starts 11.5 mm before the edge (the most it
  may be over the board is about 15 mm, or the fibre touches the board). In front of the tray the fibres come out at
  tray z −152 to −155, below the camera zone (which starts at z −115.8), between the tray pillars (x ±80, z −113) and
  the lid — free in the block model; they then turn up toward the visors with plenty of room for a 25 mm bend.
- **What it costs:**
  1. Board space: the source row and the fibre zone take x 25–94, y 45–97 of the top (≈ 3,600 mm²). Under each fibre
     a 3.2 mm lane is kept clear; between the fibres sit the five trimmers and 35 test points.
  2. The fibres lie over the lower board; you probe and adjust between them (9.8 mm gaps). Fit the fibres last.
  3. A fibre left to itself straightens: it needs a **guide on the tray** holding each one on its 25 mm bend through
     the notch (parts list MP9, **not designed**), and the notch needs a **light seal** (MP10, black foam), because the
     tray is the wall between the electronics and the cameras.
  4. The trial's "nuts 13.5 mm past the board edge" is gone: nothing but the fibres goes past the bottom edge now.
- Each source is labelled T1–T5 on the board, under its nut, so the fibres go to the right cameras.

## 4. Mounting

- Four M3 holes 4 mm in from each corner: board (4, 4), (91, 4), (4, 93), (91, 93) = **tray (14, −48.5),
  (101, −48.5), (14, −137.5), (101, −137.5)**. H1 (top left, next to the 12 V input) is the earth-bonding point:
  the run-32 lug goes under its screw.
- Standoffs **M3 × 6 mm, metal** (MP6). The back keeps a 8.9 × 8.9 mm square clear round each hole.
- Heights above the tray: top of C101 25.1 mm, GPS breakout ≈ 23.6, F101 with its fuse ≈ 23.8, the 40-pin plug with
  its ribbon ≈ 22–23 (estimates where the makers' drawings were not read). All inside the 45 mm available.

## 5. Parts-list additions

`mechanical-parts.toml` (appended to `parts-list.csv` by `tools/bom.py`, all UNVERIFIED — no maker page read):
MP1/MP2 the GPS socket strips (1×8 and 1×4, 2.54 mm, 8.5 mm tall), MP3 the male headers for the breakout, MP4 four
11 mm nylon standoffs under the breakout (height to confirm on the real stack), MP5 eight M3 nylon screws, MP6 four
M3 × 6 mm metal board standoffs, MP7 their screws, MP8 five M2.5 screws and nuts for the light sources (length to
confirm: the IF-E93 drawing does not give the tab thickness), MP9 the fibre guide (not designed), MP10 the notch's
light seal.

## 6. Checks (one command: `tools/build.sh`, about 2 minutes)

| Check | Result |
|---|---|
| ERC | 0 errors, 0 warnings |
| Netlist round trip | exact: 172 nets, 750 pin connections |
| Schematic ↔ board (KiCad's parity check) | 0 issues |
| Placement DRC, both sides (courtyards, edge, holes, through-hole pins under back parts) | 0 failing |
| Accepted DRC classes | **one**: `clearance` inside a single package, 4 items — the two ADP7142 regulators (input pin to their exposed ground pad 0.355 mm) and the INA226 (V12 and V12_P on neighbouring pins of a 0.5 mm-pitch package, 0.2 mm) against the 0.4 mm 12 V clearance. The package fixes the pitch; the 0.4 mm is meant for tracks. The silkscreen classes accepted at layout start are gone (removed from the accepted list, so a new silk problem now fails the build) |
| Unrouted connections | reported (≥ 499; there is no routing), never failed |
| Placement goals and two-sided rules (`placecheck.py`) | all pass (table in section 2) |
| Design rules alive (`rulecheck.py`, new) | all five custom rules catch a deliberately wrong track on a copy of the board; the one allowed case stays allowed |

**Two faults found and fixed in the rules carried over from layout start:**
1. The custom rules file (`io-board.kicad_dru`) had never worked: one rule used `B.Net != 0`, which KiCad 10 cannot
   parse, and KiCad then drops the **whole** file without saying so. An unrouted board passes either way, so nothing
   showed it. Fixed, and `rulecheck.py` now proves in every build that each rule fires.
2. The sink net class pattern `*/LED_[TEBR][1-5]` matched nothing (KiCad patterns know only `*` and `?`), so the
   twenty timing-light sink nets were in no class at all. Now four patterns `*/LED_T?`, `*/LED_E?`, `*/LED_B?`,
   `*/LED_R?` (in `hierarchy.toml`).

Also found: saving a board from KiCad's Python rewrites `io-board.kicad_pro` with default net classes. The build
writes the project file again before its DRC, so the build's DRC is the one to trust; `populate.py`'s own DRC right
after placing may show fewer items.

## 7. Routing, honestly assessed (nothing routed)

**Workload** (`build/layout/routability.md`): 172 nets, **612 connections** to make, 144 of them ground (each ground
pad simply gets a via to the inner ground layer: 145 vias). 117 surface-mount pads on the top, 521 on the back, 146
through-hole. 72 nets have surface-mount pads on both sides and need at least one via each. Lower bound on track
length (ground left out): 7.1 m (the one-sided trial was 11 m).

| Net class | Nets | Connections | Notes |
|---|---|---|---|
| Ordinary signals (Default) | 110 | 451 | logic, pull-ups, series resistors, test pads, ground |
| Main 12 V (PWR_HI) | 5 | 26 | copper areas, not tracks |
| 12 V branches (PWR) | 21 | 61 | cameras, heater, fan, switch, regulators, rain sensor |
| Gate ramps (GATE) | 7 | 21 | slow 12 V swings |
| Pulse fan-out and quiet 5 V (QUIET) | 9 | 28 | |
| Timing-light sinks (SINK) | 20 | 25 | microamp nodes |

**Hours by hand in KiCad, for someone competent with its interactive router:** about **20–30 hours** to a board
ready to order (placement is done): ~3 h power copper areas, ground vias and stitching; ~4 h the special nets below;
~12–18 h the remaining ~450 ordinary connections (dense, two-sided, about 30–40 an hour including vias and
clean-up); ~3–5 h DRC clean-up, silkscreen, fabrication outputs and a review pass. Someone new to four-layer boards:
two to three times that. [estimate]

**Automatic router.** KiCad has none (only the interactive push-and-shove router). Freerouting (free, needs Java,
which is **not installed here — nothing was installed**) reads KiCad's Specctra export and handles a board of this
size routinely. It would be useful for **a first pass on the ordinary nets only**, after the nets below are routed
by hand and locked: expect it to finish most of the ~450 ordinary connections and to need tidying (extra vias, odd
detours) — saving perhaps a third of the routing time, not replacing the person. It must **not** be let loose on:
- the **timing-light sinks** (`LED_Tn/En/Bn/Rn`, 1.4 µA–1 mA): short, on the outer layers only, 0.6 mm from every
  other net with a ground guard ring, no other net under them, under solder mask, flux cleaned off;
- the **pulse fan-out** (`PPS`, `PPS_BUF`, `PPS_HUB`, `PPS_L1(_DRV)`, `PPS_LED`, `LED_DRV`): over unbroken ground,
  1 mm from 12 V and gate ramps;
- the **shunt's sense lines**: two thin tracks from the inner ends of R102's pads, through two vias, straight to U101
  pins 10 (IN+) and 9 (IN−) on the back, as a pair, never touched by the 12 V current path;
- the **quiet 5 V** (`V5A`) with its ground return and `PPS_L1` from U103 to J504 (3.7 mm already);
- the **main 12 V path** and the hot parts' copper areas (Q101, Q310, R102–R104, U102, U103: copper on the top and
  vias to the inner layers under each).

**Layer plan** (the stack is a typical 1.6 mm prototype four-layer one; confirm with the chosen maker):

| Layer | Carries | Why |
|---|---|---|
| L1 top (1 oz) | top parts; the main 12 V path as wide copper (J101 → F101 → Q101 → R102) and the hot parts' copper areas; short local tracks; the sink nodes of each channel inside their ground guard | power where the parts are; heat spreads into open air |
| L2 inner (0.5 oz) | **solid ground, one piece, not split.** Only via holes in it | every signal's return current runs right under it; one unbroken ground is the best guard for the pulse and the microamp sinks; a split would force returns round the gap |
| L3 inner (0.5 oz) | the 12 V bus as a copper area from R102 to the fuses under the GPS breakout and to F104; V3P3_T, HUB_3V3, V5A; slow signals where they must cross | power distribution under its own ground; **keep L3 empty (or ground) under the sources, the trimmers and the fibre zone** so no 12 V lies under a sink |
| L4 back (1 oz) | the back parts and most of the logic wiring; ground fill stitched to L2 | the small parts are here |

Ground is **not** split; separation comes from placement (12 V switching at the top edge, the sinks at the bottom,
the quiet 5 V in its own corner). Chassis copper (the four hole rings) meets ground only through R001/C001 at H1.

**Net classes and widths** are written as KiCad design rules in `io-board.kicad_dru` (made by
`tools/pcbgen/stackup.py`; class defaults in `hierarchy.toml`):

| Class | Default width | Minimum | Clearance | Extra |
|---|---|---|---|---|
| Default | 0.25 mm | 0.2 | 0.2 | vias 0.6/0.3 |
| PWR_HI (main 12 V) | 2.5 mm top | 1.5 top, 3.0 inner (0.5 oz); back: only the 0.2–0.4 mm Kelvin pair | 0.4 | vias ≥ 1.0/0.5, several in parallel |
| PWR (12 V branches) | 1.0 mm | 0.6 | 0.4 | vias 0.8/0.4 |
| GATE | 0.3 mm | 0.25 | 0.4 | |
| QUIET | 0.3 mm | 0.25 | 1.0 from 12 V and gate ramps | |
| SINK | 0.25 mm | 0.2 | 0.6 from every net but ground | outer layers only |

## 8. Out of date or wrong in the contract and the tray model (not edited)

1. **Left-edge plugs and the HUB (tray model, enclosure-and-wiring 4; interfaces 10.4/11.3).** The board's left edge
   is at tray x 10 and the HUB block ends at x 4: **6 mm** between them, all the way from z −44.5 to −136 (the HUB is
   exactly beside the board; only the bottom 5.5 mm of the edge faces the spare strip). So **none** of the left edge
   faces the cable alley, although the contract says the top and left edges both do. The four left-edge plugs
   (J101, J503, J502, J504, at tray z −58 to −133) put their mating housings and a wire bend out of that edge; I
   estimate **about 20–25 mm** is needed beyond the edge (Molex drawings not read). Fix (a tray-layout decision): move
   the HUB block about 15–20 mm further left (the tray has no room: the HUB already reaches the tray edge at x −105),
   or lower the HUB block so the plugs and leads pass over it, or turn the left plugs to leave upward toward the
   alley (costs board width), or put the left-edge plugs' leads through flat right-angle plugs. The 40-pin ribbon
   from J501 passes over them toward the HUB.
2. **interfaces.md 11.3 and enclosure-and-wiring 4 and 6:** "the five fibre light sources are on the bottom edge and
   stand 13.5 mm past it" and "runs 27–31 leave the board's bottom edge, 6 mm from the box wall … slot not drawn":
   now the sources are 44 mm inboard and only the fibres pass the edge; the slot is the notch of section 3.
3. **head-layout.scad:** replace the "fibre sources" block (x 34–87, z −155 to −141.5, 12 mm tall) with the notch
   (x 36.9–96.1, z −155 to −147, through the 3 mm tray) and a fibre bundle over the strip (x 39–94, z −141.5 to −155,
   up to 15.7 mm off the tray, sloping to 0 at the notch). The "I/O board + GPS" block is about **25 mm** tall above
   the tray, not 20 (C101 25.1 mm on 6 mm standoffs).
4. **enclosure-and-wiring 4 table** gives the I/O board "about 20" high — about 25 with 6 mm standoffs.
5. **GPS antenna lead (run 21):** the SMA now points left (board −x) at tray (59, −72.5), about 21 mm above the tray;
   use a right-angle SMA plug turning the lead up into the alley, then to the bulkhead.

All positions for the model are in `exports/io-board-mech.csv` (board and tray coordinates for every part, plug,
hole, the GPS body, each fibre's exit and the notch).

## 9. What remains before the board can be ordered

1. Decide item 8.1 (left-edge plugs vs the HUB) — it may move plugs, so do it before routing.
2. Routing (section 7), copper areas, ground stitching; then DRC with routing, and remove "unrouted" from the
   reported-only list.
3. Check the land patterns not yet compared with the makers' drawings (`footprints.toml`: 173 "no", 59 "partly"),
   above all the IF-E93 (low-resolution drawing: check against a real part — it sets the fibre geometry), the ADP7142
   exposed pad, the WSL2512 shunt and the Molex Micro-Fit suffixes.
4. Confirm the heights that are estimates (Molex plugs, the GPS stack, MP4 standoff length) and MP8's screw length.
5. Design the fibre guide (MP9) and get the tray notch onto the tray drawing.
6. Fabrication outputs (Gerbers, drill, pick-and-place for both sides, ordering BOM) and the maker's own design-rule
   check; confirm the four-layer stack with the chosen maker.
7. The 11 UNVERIFIED schematic parts and the 10 mechanical lines.

## 10. How it was made (tools)

`tools/pcbgen/populate.py` now has a two-sided mode (used when the floor plan says `two_sided`):
1. fixed parts from the floor plan (`tools/pcbgen/floorplan.py`: plugs on the edges, header, GPS, sources, trimmers,
   power entry, fuses, regulators — every position worked out there with the reason);
2. through-hole parts that are not fixed (the three Keystone test loops) next, because their pins come out on the back;
3. the back, part by part (`tools/pcbgen/twoside.py`): named ICs at their chosen spots, each followed by its
   decoupling capacitors at its supply pin; then every other small part next to the pins it connects to, always
   taking the part with most connections to what is already placed;
4. the test pads into their sheet's zones on the top, next to what they test.
Then the checks (both sides) and the fit report. Run by hand only (`python3 -m tools.pcbgen.populate io-board`); it
re-places everything, about 100 s. `tools/build.sh` never moves parts: it checks them.
