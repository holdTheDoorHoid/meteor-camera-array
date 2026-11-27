# Head I/O board — layout start: datasheets, footprints, placement, fit, layout rules

2026-11-26. Follows the schematic capture (`NOTES.md`). Nothing built, bought or measured. The contract
documents (`docs/interfaces.md`, `hardware/enclosure-and-wiring.md`) were **not** edited; section C lists what
this work shows to be wrong or unclear in them. Method copied from the owner's wildlife-station project
(`docs/17-kicad-workflow.md` §15, `docs/capture-notes/layout-start.md`); tool changes in `../tools/README.md`.

## 1. Plain-language summary

- **Datasheets:** 78 parts were UNVERIFIED; now **11** (229 verified, 64 are bare pads/holes/jumper; the part
  count fell from 311 to 304 because of the plug and hole changes below). What is left: the Molex Micro-Fit
  plugs (Molex's site timed out every time), three Keystone test points, one 100 V capacitor.
- **Footprints:** every part has one. The two that KiCad lacks were drawn from the makers' drawings (GPS
  breakout from SparkFun's own board file; IF-E93 fibre LED from its data-sheet drawing). The six ERC warnings
  are gone. Each footprint says whether its land pattern was checked against the maker (`footprints.toml`).
  Small parts now use KiCad's "hand solder" pads (longer pads, easier with an iron).
- **Fit: 95 × 85 mm does not hold the parts on one side.** About 213 of 304 go on. The smallest 95 mm-wide
  board that takes them all on one side is **95 × 108 mm**, 78 % full — too full to route well. With the small
  parts on the back, **95 × 97 mm** is 64 % / 23 % (tight but workable) and still fits the tray if the I/O
  board takes over the spare strip. Recommended: that, on **four layers**.
- **Plugs:** sixteen separate plugs do not fit along the two alley edges of a 95 mm board. Five camera plugs
  became one 10-way, three heater/cut-out/fan plugs one 6-way. **Needs the owner's yes.**
- **The board file** (`io-board.kicad_pcb`) is the one-sided 95 × 108 result: every part placed, every pad on
  the right net, DRC 0 failing, schematic parity 0 issues, no routing.

## 2. Datasheet pass (task step 1)

Read 2026-11-26 through the web (three parallel research agents plus my own checks). Where a maker page
refused, a distributor's copy of the maker's PDF was used and is named. Nothing was downloaded on purpose.

| Part | Before | Now | What was read / changed |
|---|---|---|---|
| Vishay Si2319CDS (Q210–Q250, Q320) | UNVERIFIED | YES | Vishay doc 66709 rev A: −40 V, VGS ±20 V, −4.4 A (Tc) / −3.1 A (Ta, 1 in² FR4), 77 mΩ max at −10 V, Ciss 595 pF, Tj −55…150 °C, pin 1 G / 2 S / 3 D = the symbol. Gate sees −8.2 V (−16.6 V at the clamp): inside ±20 V. |
| onsemi BAT54S (D501–D508) | UNVERIFIED | YES | BAT54SLT1/D rev 18: 30 V, 200 mA, Tj −55…150 °C, pin 1 anode, 2 cathode, 3 common = the symbol. Leakage rises to ~1–10 µA at 85 °C (graph). |
| Panasonic EEU-FR1V471 (C101) | UNVERIFIED | YES | FR sheet 2016 (LCSC copy): 10 × 16 mm (17.5 max), 5.0 mm pitch, −40…+105 °C, 1.79 A ripple, 8000 h. Under 20 mm. Do not accept the "L" variant (8 × 20, 3.5 mm pitch). |
| **Camera self-resetting fuse** (F210–F250) | 1812L075/24DR | **Bourns MF-MSMF110/24X** | The old part holds **0.45 A** at +70 °C (Littelfuse table; the README's 0.49 A was the 13.2 V part). Candidates read: 1812L110 (0.63 A at 70 °C), 1812L150/24 (0.77 A, trips 3 A), MF-MSMF110/24X (**0.73 A**, trips **2.2 A**), MF-SM100/33 (0.64), MF-SM150/33 (0.87 A but 3 A trip and a larger body). Chosen: MF-MSMF110/24X — the lowest trip current among parts holding ≥ 0.7 A at 70 °C, same 1812 pads. Caveats: 24 V maximum = the clamp level; Bourns says no hand soldering (use hot air). No part read reaches both ≥ 0.7 A at 70 °C and ≥ 30 V in 1812. |
| Littelfuse MINI 7.5 A + Keystone 3568 (F101) | UNVERIFIED | YES | Part number spelling 029707.5WXNV is right. 32 V DC, 1000 A interrupt, −40…+125 °C, opens in 0.75–600 s at 135 %. Holder: Keystone catalogue M65 p42 says **30 A** (the 20 A in some listings is an older page), −50…+145 °C, 4 pins on 9.9 × 3.40 mm. |
| Molex 39-30-1020 (J101) | UNVERIFIED | YES, **footprint changed** | Molex spec sheet: it is the **right-angle** 5569-02A2 (pegs), 13 A with HCS terminals on 16 AWG, −40…+105 °C. The schematic had KiCad's *vertical* 5566 footprint; now `Molex_Mini-Fit_Jr_5569-02A2…Horizontal`, so the plug goes in from the board edge. |
| Würth 61204021621 (J501) | UNVERIFIED | YES | Datasheet rev 002.001: straight 2 × 20 box header, −40…+105 °C, 3 A, body 58.46 × 9.0 × 9.1 mm, hole 1.1. |
| Molex Micro-Fit 43650 / 43045 (J102, J103, J210, J310, J502–J504) | UNVERIFIED | **UNVERIFIED** | Every Molex page and drawing timed out. Sister parts 43650-0204 and 43045-0807 (read) use metal clips, not pegs: confirm the suffix at ordering. 43030 crimp terminals read: 20–24 AWG, 8.5 A. |
| Keystone 5005/5006 test points | UNVERIFIED | UNVERIFIED | Keystone pages unreachable. |
| Ceramic capacitors (generic) | UNVERIFIED | YES except C001 | Real parts chosen and their maker pages read (Samsung product pages; Murata sheets via RS/mirrors): 100 nF 50 V CL21B104KBCNNNC, 47 nF CL21B473KBCNNNC, C0G timing caps CL21C472/102/562J, 2.2 µF 50 V 1206 CL31B225KBHNNNE, 1 µF 16 V CL21B105KOFNNNE, 4.7 µF 50 V 1206 CL31B475KBHNNNE. **Changed:** C102 and C111 (10 µF on 12 V) → Murata GRM32ER7YA106KA12, **35 V** 1210 (8.6 µF left at 12 V; the 25 V part on C111 had too little margin against the 24 V clamp); C106 4.7 µF → 25 V part (the 16 V one is NRND); C109 and C401 10 µF → GRM31CR71C106KAC7 1206 (**C401 was a 16 V 0805**: that size exists only as Murata's own "X7R" grade with a large bias loss, so it moved to 1206). C001 10 nF 100 V: only a distributor listing (Samsung page errored). |
| Littelfuse 154 OMNI-BLOK | (YES) | YES | Confirmed it is **surface-mount** (KiCad footprint is too): 9.73 × 5.03 × 3.81 mm, pads 4.24 × 3.81, 2.13 gap. |
| Bourns 3296W | (YES) | YES | 10.03 mm tall, pins in line 2.54 mm. |

## 3. Footprints (task step 2)

- `mca_io:SparkFun_GPS-18037_Sockets`, **checked: yes** (pad positions from SparkFun's Eagle board file v10,
  read as text from GitHub). The breakout's 8-way J5 runs down its left edge and its 4-way J3 along its top
  edge — **at right angles, not two parallel rows** as one might assume. Four 3.2 mm holes under the
  breakout's own holes for M3 nylon standoffs. Only the sockets and standoffs have courtyards, so low parts
  (≤ 6 mm) may sit under the breakout: the breakout stands about 11 mm up on 8.5 mm sockets (estimate).
  The socket strips, headers and standoffs are not in the parts list yet.
- `mca_io:IFO_IF-E93_ConnectorLess`, **checked: partly**. From the data sheet's Fig. 5 (rev 1/18), read at
  400 dpi: two square leads 2.54 mm apart, two positioning feet (Ø1.52–1.63, 5.08 apart, 2.54 ahead of the
  leads), a tab hole 7.62 behind the feet, overall length 23.2–25.3 mm, height 10.4 mm, fibre axis 7.0 mm
  above the board, pin 1 cathode. The scan is coarse and the maker gives no PCB hole sizes: holes chosen
  1.0 mm (leads), 1.9 mm (feet), 3.0 mm NPTH for an M2.5 screw through the tab. **Check against a real part.**
- All other footprints are KiCad stock. Passives, LED and 1812 fuses now use the hand-solder variants.
- `footprints.toml` gives every footprint a verdict: 8 parts yes, 59 partly, 173 no (stock pattern for a
  standard package, not compared with that maker's own land drawing), 64 n/a. The build fails if a footprint
  is missing from the table.
- The pad check (symbol pins against footprint pads) finds nothing: no pin without a pad, no stray pad.

## 4. Placement and fit (task step 3)

### 4.1 Floor plan (seen from behind, as on the tray; KiCad y downward)

| Edge / region | What |
|---|---|
| Top edge (cable alley) | J102 HUB 12 V (x 12.9–23.7), J103 switch 12 V (28.1–38.8), J210 cameras 10-way (43.2–63.5), J310 cut-out/heaters/fan 6-way (67.9–82.1); all right-angle, mating face out of the edge |
| Left edge (alley / HUB side) | J101 12 V in (y 12.4–18.8, next to H1), J503 outside sensors (28.8–46.1), J502 inside sensors (56.1–72.8), J504 light meter (82.8–99.6, furthest from the power entry) |
| Just inboard of the left plugs | J501 40-pin box header, x 24.8–34.7, y 12.9–72.4; the ribbon leaves toward the HUB |
| Bottom edge (tray spare strip) | the five IF-E93 at x = 24.5, 37.5, 50.5, 63.5, 76.5 (13 mm pitch), housing face on the edge; the nuts reach 13.5 mm past it (to y = 121.8) |
| Bottom right | GPS breakout, its board at x 49.8–94.0, y 64.1–94.6, SMA pointing right (toward the tray edge) |
| Holes | H1 (4, 4) = earth-bonding point, H2 (91, 4), H3 (4, 104), H4 (91, 104) |
| Regions | power (x 36–57), cameras (57–73), heater/fan/watchdog (73–95) behind the top plugs; connector protection and series parts between the left plugs and J501; timing-light sinks and the five trimmers left of the GPS; low logic under the GPS |

Hand-assembly gaps: 0.5 mm between courtyards (courtyards already add 0.25–0.5 mm), 1.5 mm between blocks,
1 mm from the edge, 1 mm extra around the M3 pads. Nothing is taller than 20 mm: the tallest are C101
(17.5 mm, read), F101 with its fuse (≈16 mm, estimate), the GPS stack (≈16 mm, estimate).

### 4.2 Fill (courtyard area ÷ usable area; guide [rule of thumb]: ≤ 45 % comfortable, 45–65 % tight, > 65 % overfull)

Board file, 95 × 108, one side: **78 %** (7,530 of 9,633 mm²).

| Region | Usable mm² | Parts | Fill | Fill if small parts go on the back |
|---|---|---|---|---|
| power | 1081 | 31 | 75 % | 62 % |
| cameras | 830 | 27 | 70 % | 49 % |
| heater / fan / watchdog | 1076 | 44 | 65 % | 35 % |
| connector protection | 1170 | 68 | 66 % | 23 % |
| timing-light sinks + trimmers | 426 | 8 | 70 % | 64 % |
| under the GPS breakout (sockets counted) | 1263 | 57 | 82 % | 46 % |
| LED strip | 587 | 7 | 99 % | 95 % |

Fit experiments (same floor plan scaled; `tools/pcbgen/explore.py`, results in `build/layout/explore/`):

| Outline | Parts placed (top only) | Top fill |
|---|---|---|
| 95 × 85 | 213 of 304 | — (does not fit) |
| 95 × 105 | 293 of 304 | — |
| **95 × 108** | **304** | 78 % |
| 95 × 85, GPS off the board | 231 (earlier floor-plan order) | — |
| 95 × 100, GPS off the board | 287 | — |
| 95 × 85, 235 small parts on the back | all 69 top parts | **74 %** top, 27 % back (by area) |
| 95 × 85, small parts on the back, GPS off | all | 68 % top |
| **95 × 97, small parts on the back** | all | **64 %** top, 23 % back |

"Small parts" = 0805 resistors and capacitors, test pads, SOT-23/SOD-123/SSOP/TSSOP parts (235 parts). The
back-side figures are area arithmetic; the tool places on the top only.

**Answer:** it does not fit 95 × 85 on two layers with parts on one side. Smallest one-sided outline: about
**95 × 108**. Parts on both sides rescue 95 × 85 only barely (74 % top); moving the GPS breakout off the board
on its own saves only about 5 mm. Recommended **95 × 97, both sides, four layers**.

## 5. Routability, without routing (task step 4)

`tools/pcbgen/routability.py` → `build/layout/routability.md`: 172 nets, 784 pads on nets. Per region:

| Region | Parts | Pads on nets | Nets | Nets leaving the region |
|---|---|---|---|---|
| plugs, LEDs, GPS, holes | 20 | 124 | 60 | 60 |
| cameras | 27 | 97 | 43 | 29 |
| connector protection | 67 | 133 | 59 | 56 |
| sinks + trimmers | 8 | 21 | 10 | 9 |
| heater / fan / watchdog | 44 | 120 | 42 | 24 |
| power | 31 | 68 | 29 | 26 |
| under the GPS | 55 | 141 | 66 | 57 |
| between the top plugs, corners | 49 | 77 | 46 | 41 |

Biggest nets: GND 145 pads, `V3P3_T` 51, `HUB_3V3` 29, `V12` 14. Sum of half-perimeters (a lower bound on track
length) 11.0 m excluding GND: about 1.1 mm of track per mm² of board before detours.

### 5.1 High-current paths and track widths

Formula: IPC-2221 external conductors, I = 0.048 · ΔT^0.44 · A^0.725 (I in A, ΔT in °C, A = cross-section in
mil²); 1 oz copper = 35 µm. Chosen rise **ΔT = 10 °C** (the air inside the box may already be +70 °C).

| Path | Current | Width for +10 °C (1 oz) | Rule set |
|---|---|---|---|
| 12 V in → F101 → Q101 → R102 → `V12` bus | 4.5 A worst case (fuse 7.5 A: 4.8 mm for +10 °C, 3.2 mm for +20 °C) | 2.4 mm | 2.5 mm class width, 1.5 mm minimum in DRC; better: copper areas on both layers, via-stitched |
| `V12_HUB` (2 A fuse) | 2 A | 0.8 mm | 1.0 mm |
| Switch branch (1 A fuse), heaters (0.6 A, 1 A fuse), camera feeds (0.42 A; the fuse can hold 1.1 A) | ≤ 1.1 A | 0.34 mm | 0.8–1.0 mm (0.6 mm DRC minimum) |
| Ground return of all of it | 4.5 A | — | the ground area; J101/J210/J310 ground pins tied straight into it |

### 5.2 Sensitive nets and their rules

- **Timing-light sinks** (`LED_T1..5`, `LED_E`, `LED_B`, `LED_R`): currents 1.4 µA to 1 mA. 1 µA of leakage is a
  70 % error at the low end. Keep each sink (Q4n0, its emitter resistor, the trimmer) next to its LED, nodes
  short, 0.6 mm from every other net (DRC rule), a ground guard trace around the collector node, solder mask
  over everything, no track of another net under them on either layer, clean the flux. In the current
  placement the sinks sit under the GPS breakout and the trimmers left of it, 10–25 mm from the LEDs: fine
  placement should pull them closer.
- **Pulse fan-out** (`PPS`, `PPS_BUF`, `PPS_HUB`, `PPS_L1`, `PPS_LED`, `LED_DRV`): fast 74LVC edges carrying the
  time. Over unbroken ground, short, 1 mm from 12 V copper and from the gate ramps (DRC rule), series resistors
  at the driver end, nothing switching routed alongside.
- **Quiet 5 V for the light meter** (`V5A`): currently 171 mm half-perimeter because U103 sits in the power
  region and J504 at the bottom-left: **move U103 and its capacitors next to J504** at fine placement; route
  `V5A`, its ground and `PPS_L1` together to J504, away from the 12 V branches.
- **Switching edges on this board** are slow (camera gates ramp over 3 ms, the heater over ~1 s) — there is no
  switching converter. The fast edges are the logic and the pulse buffers themselves. The 0.5 A–2.2 A steps on
  the 12 V branches when a camera starts are the main ground-noise source: keep their return currents off the
  timing ground (star the 12 V returns at J101/C101).
- **Shunt:** Kelvin sense pair from the inner ends of R102's pads to U101.

## 6. Two layers or four?

**Four.** Reasons:
1. Density: even at 95 × 97 with parts on both sides the top is 64 % full, and about 11 m of connections must
   cross it. On two layers the back would have to carry most of the crossings, which breaks up the ground
   area exactly where the microamp sinks and the pulse buffers need it.
2. A solid inner ground under the pulse fan-out and the sinks is the simplest guard there is; an inner 12 V /
   3.3 V layer gives the heat from the regulators, shunt, DPAKs and P-FETs somewhere to spread (the regulator
   temperature estimates in the README assumed double the datasheet's four-layer figure on two layers).
3. Cost: at prototype board houses a 4-layer board of this size costs a few tens of dollars more than 2-layer
   (judgement, not a quote). Hand assembly is the same.
Two layers stays possible only on the bigger one-sided outline (95 × 108 or more) with careful routing — which
does not fit the tray.

Suggested stack: L1 parts + signals, L2 solid GND, L3 power (`V12` area, `V3P3_T`, `V5A`) + slow signals,
L4 parts (back) + signals.

## 7. ERC and DRC results, and what is accepted

- **ERC:** 0 errors, 0 warnings (nothing accepted).
- **DRC** (`drc/drc-result.txt`; KiCad 10, `--severity-all --schematic-parity`): 0 failing, schematic parity 0.
  Accepted classes (`DRC_ACCEPTED` in `tools/schgen/build.py`; each removed when its cause is fixed):
  - `silk_overlap`, `silk_over_copper` (≥ 199 each: kicad-cli stops counting there): reference texts of a packed
    floor plan; moving texts is fine placement, not a placement error.
  - `silk_edge_clearance` (14): texts and silk of parts next to the edge, and of the LEDs whose outline meets
    the edge by design.
  - `clearance`, both items in **one** footprint (4): pad gaps inside a package below a 12 V routing clearance
    (e.g. the ADP7142's input pin next to its exposed pad, 0.355 mm against the 0.4 mm class rule). The package
    pitch is fixed by the part.
  - `unconnected_items` (≥ 499): no routing yet; counted, never failed.
- **Always failing** (none present): courtyard overlaps, missing/malformed courtyards, copper to edge, hole
  clearances, hole to hole, a footprint missing, extra or different from the schematic.

## 8. Findings: contract and tray layout (A = wrong/unclear in a document; B = design decisions made here)

A1. **interfaces.md 10.4, "95 × 85 mm":** too small for this circuit on one side (§4). Needs either both
    sides, or about 95 × 108. The tray layout in enclosure-and-wiring §4 has 111 mm from the alley to the tray
    edge in the I/O board's column (260 − 104 − 45), of which the board plus the LED nuts need 97 + 13.5 at
    the recommended size: the I/O board must take over the 19 mm spare strip under it.
A2. **10.4, "all plugs along the two edges that face the cable alley":** sixteen 2-pin to 8-pin right-angle
    plugs plus a 59 mm 40-way header need about 190 mm of edge; a 95 × 85 board offers about 150 mm on its top
    and left edges after the corner holes. Consolidated (B1) and J501 moved 13 mm inboard (B2).
A3. **10.4, "the edge nearest the nose":** the nose is in front of the whole tray, so no edge of the board is
    nearer to it; the fibres must in any case go round the tray's edge into the camera zone. The right edge is
    flush with the tray edge with only about 6 mm to the box wall (box 1590Z233, 4 mm wall assumed), too little
    for the 13.5 mm nuts. **Chosen: the bottom edge**, nuts over the tray's spare strip. Plastic fibre needs a
    bend radius of roughly 25 mm (typical; check the chosen fibre's sheet), so the route from the nuts round
    the tray edge needs room the tray drawing does not show yet.
A4. **10.4, "four M3 mounting holes; one is the earth-bonding point"** disagreed with the schematic (four holes
    plus a fifth bonding hole H5). H5 removed; H1 is the bonding point (run-32 lug under its screw).
A5. **enclosure-and-wiring §4** says the I/O board stands "about 20" high; the tallest parts are 16–17.5 mm,
    plus the 40-way ribbon's plug about 15 mm (estimates): consistent. The GPS antenna lead now leaves the
    breakout's SMA toward the tray's right edge.
A6. **Cable list runs 10–14, 18, 19** (enclosure-and-wiring §6) assume a plug per run at the board; after B1 the
    board end is one 10-way and one 6-way plug with 2-wire tails. Runs 10–14 at 0.5 mm² (20 AWG) fit the
    Micro-Fit crimps (20–24 AWG).
A7. **enclosure-and-wiring §9** lists the IF-E93 as "meets, exactly at the hot limit"; with the box at +56 to
    +80 °C on a hot day it is an exception (unchanged from the schematic notes).

B1. Plug consolidation: J210 (10-way 43045-1000) for the five cameras, J310 (6-way 43045-0600) for cut-out,
    heaters and fan. ERC and netlist round trip re-run: exact (172 nets, 750 pin connections).
B2. J501 parallel to the left edge, 13 mm in, its key toward the HUB.
B3. Camera fuse, J101 footprint, five capacitor changes (§2).
B4. Hand-solder footprints for all passives.
B5. If parts go on the back: the back faces the aluminium tray. Use standoffs of at least 6 mm and keep the back
    free of anything taller than 3 mm; test pads on the back can only be probed with the board off the tray.

## 9. What is not done

Routing, copper areas, ground pour, fine placement (decoupling at each pin, the sinks beside their LEDs, U103
beside J504, silk clean-up), the back-side pass, four-layer stackup, fabrication outputs (Gerbers, drill,
pick-and-place, BOM for ordering), 3D models for the GPS breakout and the IF-E93, and a check of the board
against the real tray and box.
