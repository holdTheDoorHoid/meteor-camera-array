# Enclosure and wiring, first unit — draft 0.4

2026-11-26. How the outdoor head of the first four-camera unit goes together:
the nose, the box, the tray of electronics, every cable, and the temperature
rating of every part. Written after owner decision 15 (design for −20 °C to
+50 °C, no heated compartment).

Draft 0.2 (same day) follows nose revision 3: the nose plate grew to
196 × 250 mm once the lid bolts and gasket were drawn, and the lid cut-out
and tray moved to suit.

**This is a layout on paper.** Nothing has been bought, cut, wired or
measured. Sizes of bought parts come from maker pages or search results and
are labelled; sizes of our own parts come from the nose model
(`../software/skyplan/runs/nose-8mm/`).

Read first: `../DECISIONS.md`, `../docs/interfaces.md` (names used here) and
`head-electronics.md` (the circuits; this document does not repeat them).

How to read the numbers: *(estimate)* is my judgement, *(arithmetic)* is
worked from figures given here, **not confirmed** means I looked and could not
settle it.

## 1. Names

| Name | What it is |
|---|---|
| NOSE | The machined front piece. It holds the five camera boards and lenses (C1–C5) at their angles, plus the ports for the fast camera (F1), light meter (L1) and cloud sensor (S1). |
| BOX | The bought weatherproof box behind the nose. |
| TRAY | A flat plate inside the box that carries the helper computer (HUB), network switch (SW), power parts (PWR) and the small boards. It comes out in one piece. |
| Lid | The box's removable lid. Here it is the **front**: the nose bolts to its outside and the tray hangs from its inside. |
| Base | The deep half of the box. It bolts to the mounting bracket and stays on the mast. |
| Working assembly | Lid + nose + tray + everything on them. It comes off the base as one piece. |
| Lower wall | The side wall of the base that faces the ground when the unit is aimed. All cable entries go through it. |

Directions are given looking out from behind the unit, as in
`interfaces.md`: right, up, forward (out of the windows).

## 2. How it goes together

Pictures: `layout/layout-side.png` (the stack, seen from the left) and
`layout/layout-rear.png` (the tray, seen from behind with the base removed).
Model: `layout/head-layout.scad`.

Front to back:

1. **Nose pods and visors**, outside, standing 89 mm in front of the plate.
2. **Nose plate**, 196 × 250 × 8 mm with rounded corners, bolted to the
   outside of the box's **lid** over a cut opening, with a flat gasket
   between them. Fourteen M5 bolts.
3. **Camera zone**, just inside the lid: the five camera boards and their
   plugs. Needs 139 × 195 mm and reaches 56 mm behind the nose plate (from the
   nose model).
4. **Tray**, a 3 mm aluminium plate on four pillars. The pillars are threaded
   and double as the nuts for four of the bolts that hold the nose to the lid.
5. **Electronics**, lying flat on the rear face of the tray.
6. **Base** of the box, closing over all of it.

Four choices are built into that, with the reasons:

- **Everything that works is on the lid; the base is an empty shell on the
  mast.** The nose, cameras, tray and wiring between them are built and tested
  on a desk as one piece. On the mast, four lid screws and four plugs release
  that whole working assembly, so it can be carried indoors, or swapped for
  another, without disturbing the bracket's aim. The lid seats in the box's
  own tongue-and-groove joint, so it goes back in the same place; and GMN's
  software re-measures each camera's pointing from the stars every night, so
  a fraction of a millimetre does not matter.
- **The big seal is the maker's own.** The only joint we cut is flat lid to
  flat plate, which is the easy kind to gasket. The lid-to-base joint is used
  exactly as the box maker tested it.
- **The bracket uses the box maker's mounting holes**, which are in the base,
  outside the sealed space. No bracket holes through the wall.
- **Every cable entry is in the base's lower wall.** Water runs down and away
  from the seals instead of sitting on them.

Aimed 40° up, the windows face partly skyward; the visor over each window
covers its upper 200°.

The cost of this arrangement: nothing inside can be reached while the unit is
closed and running on the mast. Work is done on the removed assembly.

## 3. The box

### What it has to be

- A flat lid at least about 230 × 280 mm (the 196 × 250 mm nose plate, plus
  room for the lid's corner screws to stay uncovered).
- Inside depth of at least about 100 mm for one layer of electronics, or
  about 160 mm for two.
- Rated for rain and dust (IP66 or better), with a replaceable gasket.
- Metal preferred: it can be earth-bonded, it screens the electronics, and
  hot parts can be bolted to it to shed heat.

### What was found

| Box | Outside size (mm) | Material | Fits? | Price | Trust |
|---|---|---|---|---|---|
| **Hammond 1590Z233** | 280 × 230 × 111 (lid 20 deep) | Die-cast aluminium; tested by the maker to IP66/67/68; gasket rated −40 to +150 °C; maker sells a pole kit and an inner panel for it; ships at 2.99 kg | **One layer of electronics, only if the power converter is outside the box** (below) | Not found | Maker's page, read today |
| Hammond 1590Z231 | 200 × 230 × 110 | Same | No: smaller than the nose plate | Not found | Maker's page |
| Hammond 1590Z250 | 400 × 230 × 180 | Same | Yes, two layers, with a lot to spare; large and heavy | No US price | Maker's page for size |
| Polycase WQ-66 | about 279 × 279 × 180; inside about 254 × 254 × 173 | Polycarbonate, hinged lid | Yes, two layers; the plate fits its lid with about 14 mm to spare top and bottom | $98.35 | Search snippet only; the maker's site refused to load |
| Hammond 1590Z162 (on the first shopping list) | 260 × 160 × 90 | Die-cast aluminium | No: too narrow for the nose plate | $99.41 | Page |

The Hammond box's wall thickness was not read. The fit below assumes 4 mm
*(estimate)*; the maker's drawing has to be checked before anything is cut.

### Proposal

**Hammond 1590Z233, with the 280 mm side upright.** The nose plate then has
17 mm of lid either side, 8 mm above and 22 mm below. That is a close fit,
and it rests on two guesses about the real lid (where its corner screws are
and how much of it is flat), so the lid must be measured before the nose is
made. **The power converter goes outside
the box, on the mast**, as a sealed unit of its own.

Why the converter moves out: laid flat, the switch, helper computer, our I/O
board and the light meter's boards fill the tray (next section). A converter
of the kind found (135 × 88 × 32 mm) does not fit beside them, and there is
only 45 mm of height, so nothing can be stacked.

That ties the box to the open power question:

- Sealed outdoor converters with a known price are all the **lower** power
  class (L-com POESOD1GBT-LC, $211.99; Planet IPOE-175S).
- The one **highest**-class converter found (Planet IPOE-176S) is not sealed
  and would have to be inside, which needs the deeper box.

So the bench power test (section 8.2) decides both at once: if the head fits
the lower class, this box and an outside converter; if not, a deeper box with
the converter inside. Nothing about the nose, tray or wiring changes between
the two except the tray's size.

## 4. Where each part sits

The tray is 210 × 260 mm. Positions are on its rear face, looking from
behind. Heights are how far each part stands off the tray; 45 mm is
available.

| Part | Size on the tray (mm) | Height (mm) | Where | Size from |
|---|---|---|---|---|
| SW, network switch (TRENDnet TI-G80) | 143 × 104 | 36 | Top left | Maker datasheet |
| L1 converter board (Waveshare ADS1256) | 57 × 65 | about 18 | Top right | Estimate from the board's type; not read |
| L1 controller (Pico 2) | 51 × 21 | about 8 | Right, under the converter board | Maker |
| Cable alley | 210 × 45 | — | Across the middle | — |
| HUB (Compute Module 5 on a Waveshare CM5-DUAL-ETH-BASE carrier) | 91.5 × 109, turned upright | about 30 with cooler *(estimate)* | Bottom left, down to the tray's bottom edge | Maker page for the carrier. Turned upright so 23.5 mm is left beside it for the I/O board's left-hand plugs. Which way its own sockets then face is unchecked. |
| I/O board, ours, with the GPS receiver and the fuses on it | 95 × 97 | about 25 | Bottom right | Placed on both sides (`io-board/`, decision 16): 106 parts on top, 194 small ones on the back, on 6 mm standoffs. |
| Fibre notch in the tray | 59 × 8, open to the tray's bottom edge | — | Under the I/O board's lower edge | From the board placement: each fibre runs 15 mm straight on the board, then curves forward through the notch at 25 mm radius. About 5 mm to the box wall. Needs a light seal, not designed. |

The switch's sockets, the HUB's sockets and the I/O board's plugs all face the
cable alley, so every lead on the tray starts and ends in one 45 mm strip.
The five camera leads come round the tray's edge into the same strip.

In the camera zone, on the nose itself: the fast camera F1 behind its window,
the light meter's sensor board behind the L1 window, and the cloud sensor in
the S1 port.

What this fit rests on, and has not been checked: the box's wall thickness;
which edge of each bought board its sockets are on; the real height of the
HUB with its cooler; and room for network plugs to bend inside 45 mm
(right-angle plugs may be needed).

## 5. Holes through the box

| Hole | Where | What goes through | Seal |
|---|---|---|---|
| Nose opening, 143 × 199 mm with rounded corners, and 14 bolt holes | Lid | Camera boards, the F1, L1 and S1 ports | Flat gasket under the nose plate. Four bolts go into the tray pillars, eight take a nut inside the lid, and two go in from inside the lid because a pod overhangs them. Sealing washer under every bolt head. Full-size drilling drawing: `../software/skyplan/runs/nose-8mm-v3/nose-lid.svg`. |
| Data | Base, lower wall | Network lead from the outside power converter | Sealed network feed-through (L-com WPBHC6 on the shopping list) |
| 12 V | Base, lower wall | Two-wire lead from the outside power converter | Cable gland |
| GPS antenna | Base, lower wall | Coaxial lead to the antenna | Sealed coaxial bulkhead connector; its metal shell is bonded to the box |
| Rain sensor and outside air sensor | Base, lower wall | One 6-to-8-wire lead to a small outside sensor bracket | Sealed circular connector (part not chosen) |
| Breather vent | Base, lower wall | Air only | Screw-in membrane vent, M12 thread (about $6–10, snippet) |
| Bonding stud | Base, lower wall | Earth bonding wire to the mast | Sealing washer both sides |

Seven openings in all, six of them small round holes in one wall of the base. The lid is the only part that needs milling. The cloud sensor needs no
hole of its own: it sits in the nose's S1 port.

Not included: any opening for a fan. With each lens in its own closed pod, a
fan cannot blow across the inside of the windows (see the corrections in
`head-electronics.md`), and a fan that pulls outside air through the box
would bring in damp and dust. A small fan inside the box, stirring the air so
no part sits in a hot pocket, stays on the list as an option (`FAN_EN`).

## 6. Cable list

Lengths are estimates from the layout, to be measured on the desk build.
"Latching" means a plug that clicks in and cannot shake loose.

| # | From | To | Carries | Cable and plugs | Length |
|---|---|---|---|---|---|
| 1 | Outside power converter | Data feed-through and 12 V gland in the lower wall | Data; `V12` | The converter's own two leads. `V_CABLE` never enters the box. | on the mast |
| 2 | Data feed-through, inside | SW port 8 | Data | Network lead with slack to lift the assembly out | 0.4 m |
| 3 | 12 V gland, inside | I/O board power input, main fuse | `V12` | 2 wires, 1.5 mm² (16 AWG), one latching plug | 0.4 m |
| 4–8 | SW ports 1–5 | C1–C5 | Data | The camera boards' own leads, or slim network leads | 0.25 m each |
| 9 | SW port 6 | HUB network socket | Data | Network lead | 0.15 m |
| 10–14 | I/O board camera plug (one 10-way) | C1–C5 power plugs | Switched 12 V (`CAM_V12_C1`…`C5`) | 2 wires each, 0.5 mm² (20 AWG) | 0.3 m each |
| 15 | I/O board fuses | SW power terminals | `V12` | 2 wires | 0.15 m |
| 16 | I/O board fuses | HUB carrier's 12 V input | `V12` | 2 wires, 1.0 mm². The carrier makes the HUB's 5 V itself, so the separate 5 V converter on the shopping list is not needed. | 0.15 m |
| 18 | I/O board | Window heater rings, joined in the nose | `V12`, switched (`HEAT_EN`), through the over-temperature cut-out | 2 wires, 0.5 mm², one plug at the nose | 0.3 m |
| 19 | I/O board | Inside fan (optional) | `V12`, switched (`FAN_EN`) | 2 wires | 0.2 m |
| 20 | HUB 40-pin header | I/O board | The control signals in section 7 | One 40-way ribbon, or grouped latching leads | 0.15 m |
| 21 | GPS receiver (on the I/O board) | GPS bulkhead connector | Antenna signal | Thin coaxial lead, with slack | 0.4 m |
| 22 | HUB camera socket | F1 fast camera | Picture data | Flat camera ribbon | 0.2 m |
| 23 | HUB USB socket | L1 controller (Pico 2) | Data, and power for the controller | USB lead, latching or tied down | 0.2 m |
| 24 | I/O board | L1 front board behind its window | `V5A`, ground, `PPS_L1` | 4 wires, screened | 0.2 m |
| 25 | I/O board | Cloud sensor in the S1 port, inside air sensor | First sensor bus (2 signal wires, 3.3 V, ground) | 4 wires, latching | 0.25 m |
| 26 | I/O board | Outside sensor connector | Second sensor bus; rain sensor serial and flag; 12 V | 6–8 wires to the circular connector, with slack | 0.4 m |
| 27–31 | I/O board timing lights | Each camera's visor | Light only | Plastic optical fibre, one per camera | 0.3 m each |
| 32 | Base bonding stud | Tray and nose plate | Earth bonding | Braid or 2.5 mm² wire, with slack, one bolted lug | 0.4 m |

Thirty-one runs (number 17 is no longer used). Twenty-six of them stay
entirely on the working assembly and are never unplugged in service. Five
cross to the base: 2 (data), 3 (12 V), 21 (GPS antenna), 26 (outside sensors)
and 32 (bonding). Each of those has 0.4 m of slack and one plug or lug, so
taking the assembly off the mast is four lid screws, four plugs and one
bonding bolt.

Accepted by the owner (decision 16): at the I/O board, runs 10–14 share one
10-way plug (a small harness fans out to the five cameras) and runs 18–19,
with the over-temperature cut-out, share one 6-way plug. The board has no
edge left for sixteen separate plugs. The far ends are unchanged.

Runs 27–31 (fibres): the five light sources sit part-way up the I/O board,
pointing down. Each fibre runs straight for 15 mm, then curves forward
through a notch in the tray's bottom edge at its minimum bend of about
25 mm. The notch is in the tray model.

Rules for all of it:

- Every plug latches or is tied down. Daily warming and cooling works loose
  plugs out.
- Power wires and network leads are kept away from run 24 (the light meter's
  small signals) and run 21 (GPS antenna).
- No indicator light may shine into a camera pod or the light meter port.
  The camera zone is closed off from the electronics zone by the tray itself;
  any light on the tray side that still shows is covered with black tape.

## 7. HUB pin plan

The helper computer's 40-pin header. "GPIO" numbers are the chip's own pin
names; "pin" is the position on the header. This plan is **proposed and
unverified**: it follows the Raspberry Pi 5's published pin functions, which
the Compute Module 5 shares, but nothing has been tried.

| Signal | GPIO | Header pin | Direction | Notes |
|---|---|---|---|---|
| GPS serial, HUB to G1 | 14 | 8 | out | 3.3 V |
| GPS serial, G1 to HUB | 15 | 10 | in | |
| `PPS_HUB` | 18 | 12 | in | The once-a-second pulse. Already assumed by `stationkit`. |
| First sensor bus, data | 2 | 3 | both | Cloud sensor and inside air sensor |
| First sensor bus, clock | 3 | 5 | out | |
| Second sensor bus, data | 23 | 16 | both | Outside air sensor. A second bus is needed because both air sensors answer to the same address. Run as a software-driven bus, which works on any two pins. |
| Second sensor bus, clock | 24 | 18 | out | |
| Rain sensor serial, HUB to sensor | 4 | 7 | out | Second serial port. **Not confirmed** that this port can be put on these pins on the Compute Module 5. |
| Rain sensor serial, sensor to HUB | 5 | 29 | in | |
| `RAIN_OC` (rain flag) | 6 | 31 | in | |
| `HEAT_EN` | 17 | 11 | out | High = window heaters on. Forced off by the watchdog. |
| `FAN_EN` | 27 | 13 | out | |
| `WDOG_KICK` | 22 | 15 | out | Must change at least once a second. |
| `TL_EN` | 25 | 22 | out | Left unconnected = timing lights on. |
| `CAM_PWR_C1` | 12 | 32 | out | Left unconnected = camera on. HUB drives it to switch that camera off. The switched 12 V itself is named `CAM_V12_C1`. |
| `CAM_PWR_C2` | 13 | 33 | out | |
| `CAM_PWR_C3` | 16 | 36 | out | |
| `CAM_PWR_C4` | 19 | 35 | out | |
| `CAM_PWR_C5` | 20 | 38 | out | |
| `WDOG_OK` | 21 | 40 | in | High while the watchdog is being fed. Added in `interfaces.md` 0.5. |
| Spare | 26, 7–11 | 37, 26/24/21/19/23 | | Left free. Pins 7–11 are kept clear in case a second converter board is ever added. |

Which way each signal works, and what the I/O board does when the HUB is
off, is fixed in `../docs/interfaces.md` section 9.1. The power monitor on
the I/O board shares the first sensor bus.

Two rules behind the "left unconnected" notes: if the HUB is off, hung or
restarting, the cameras keep running and the timing lights keep flashing.
Losing the helper computer must not lose the night's video.

The light meter's controller connects by USB and the fast camera by its own
ribbon, so neither uses header pins.

## 8. Power: fuses and totals

### 8.1 Branches

The fuses sit on the I/O board, fed by run 3. Fuse sizes are *(estimates)* from
the load figures in `head-electronics.md` section 3.1 and must be re-set
after the bench power test.

| Branch | Load at worst | Fuse | Switched by |
|---|---|---|---|
| Main, at the converter's 12 V output | about 4.5 A | 7.5 A blade | — |
| HUB (and through it F1 and the L1 controller) | 13 W, 1.1 A | 2 A | — |
| Network switch | 6 W, 0.5 A | 1 A | — |
| I/O board: timing rail, light meter rail, sensors, rain sensor | under 0.2 A | 0.5 A | — |
| Cameras C1–C5 | 5 W, 0.42 A each | 0.75 A self-resetting, one per camera, on the I/O board | `CAM_PWR_C1`…`C5` |
| Window heaters | 7 W, 0.6 A | 1 A | `HEAT_EN`, then the over-temperature cut-out |
| Inside fan (optional) | 1.2 W, 0.1 A | 0.25 A | `FAN_EN` |

### 8.2 Totals without the warm bay heater

Same working as `head-electronics.md` section 3.2, with the 15 W bay heater
removed. Figures are at the head's end of the cable.

| Case | Loads | At the cable end (÷ 0.9) |
|---|---|---|
| Clear night | about 31 W | about 34 W |
| Dewy night, window heaters on | about 38 W | about 42 W |
| Every load at its own peak at once | about 54 W | about 60 W |
| The same, with window heaters held off while cameras start | about 47 W | about 52 W |

The two classes of cable power deliver about 51 W and about 71 W at the
head. So:

- Normal running fits the lower class with room to spare.
- The worst case sits just above the lower class, on estimates in which the
  camera boards' real draw is the largest unknown.

**Proposal:** keep the cable, the indoor power sender and the surge protector
at the highest class (they are already on the shopping list at that class),
and choose the converter in the head after the bench power test measures the
camera boards. If the measured worst case is under about 45 W with heaters
held off during start-up, a lower-class sealed converter with a known price
becomes possible. If not, the highest-class one is needed.

## 9. Temperature rating of each part

The rule for the first unit (`interfaces.md` section 7): rated to −20 °C or
colder and +60 °C or hotter, or listed here as an exception.

| Part | Rated range | From | Verdict |
|---|---|---|---|
| HUB module (Compute Module 5) | −20 to +85 °C | Maker's product brief (read in round two) | Meets, exactly at the cold limit |
| HUB carrier board (Waveshare CM5-DUAL-ETH-BASE) | not stated | Maker page | **Exception: unknown.** No carrier board found states a range. Freezer test. |
| Camera boards (SIP-K678K5, SIP-K678C6) | not found | — | **Exception: unknown.** Freezer test on the samples. The Videology board is −30 to +80 °C. |
| Lens, Tamron M118FM08 | −10 to +60 °C | Lens notes | **Exception: 10 °C short at the cold end**, and it sits in a pod at outdoor temperature. |
| Lens, Commonlands CIL521 | not stated | — | **Exception: unknown.** |
| Fast camera F1 (Raspberry Pi Global Shutter Camera) | not found; a third-party board with the same sensor says 0 to +50 °C (snippet) | — | **Exception: unknown, and possibly well short.** |
| Network switch (TRENDnet TI-G80) | −40 to +75 °C | Maker datasheet | Meets |
| GPS receiver (u-blox MAX-M10S) | −40 to +85 °C | Datasheet | Meets |
| Light meter controller (Pico 2) | −20 to +85 °C | Datasheet | Meets, at the cold limit |
| Light meter amplifier and converter chips | −40 to +85 °C and −40 to +105 °C | Datasheets | Chips meet. The bought boards that carry them state nothing. |
| Light sensor, Hamamatsu S1337-1010BR | −20 to +60 °C | Datasheet | At both limits. The substitute (BPW34 array) is −40 to +100 °C. |
| Cloud sensor (MLX90614) | −40 to +85 °C | Datasheet | Meets |
| Rain sensor (Hydreon RG-9) | −40 to +60 °C; does not detect rain when freezing | Maker | Meets; it is outside the box |
| Outside power converter | Planet IPOE-175S −40 to +75 °C; L-com POESOD1GBT-LC not stated on its page | Maker pages | Planet meets; L-com unknown |
| Timing-light LED in its fibre housing (Industrial Fiber Optics IF-E93) | −40 to +60 °C | Maker datasheet (read by the I/O board builder) | Meets, exactly at the hot limit; the inside of the box may pass +60 °C in summer |
| Box gasket | −40 to +150 °C | Hammond page | Meets |
| Air sensors, window seals, plugs, fibre, wire | not checked in this pass | — | To check when parts are chosen |

Six exceptions, five of them "nobody states a figure". They turn into one
bench job: a freezer run at about −18 to −20 °C of the camera boards, the HUB
on its carrier, the fast camera and both lenses, before the box is ordered.


### What the inside of the box will reach *(estimates)*

A sealed box with heat being made inside runs warmer than the air around it.
With the power converter outside, about 31 W is made inside at night:

| Outdoor air | What is running | Heat inside | Inside the box, roughly |
|---|---|---|---|
| −20 °C, night | Everything | about 31 W | −14 to +10 °C |
| +30 °C, hot summer night | Everything | about 31 W | +36 to +60 °C |
| +50 °C, day | Everything | about 31 W | +56 to +80 °C |
| +50 °C, day | Cameras switched off | about 12 W | +52 to +62 °C |

The range is wide because one number is not known: how well still air inside
passes heat to the walls. If it does so freely the box sheds about 5 W for
each degree and the low figures apply; if the air inside is stagnant it may
shed only about 1 W per degree and the high figures apply *(estimates; box
surface 0.24 m² by arithmetic)*. This is what the inside fan is for, and why
the hottest parts (HUB and switch) should be bolted to the metal tray. It has
to be measured on the first unit.

The last row is an option the wiring already allows: the HUB can switch the
cameras off in daylight, when they record nothing that is used. Not decided.


Sunlight on the box adds to the summer figure and is not counted here. The
lenses and windows sit out in the pods and stay close to outdoor air
temperature at both ends.

So with no heated compartment the cold end is comfortable for everything
inside the box, and **the hot end is now the tighter one.** Measures, in order
of value: a metal box with the hottest parts bolted to it (metal carries their heat to the whole surface; plastic does not); a
light-coloured finish; a simple sun shield standing 10–20 mm off the top and
the sun-facing side; the inside fan.

## 10. Building and servicing order

Building, on a desk:

1. Mill the opening and the bolt holes in the lid. Drill the six round holes
   in the base's lower wall and fit the feed-throughs.
2. Bolt the nose to the lid on its gasket; four of the bolts screw into the
   tray pillars.
3. Fit lenses, boards and windows to the nose. Focus each camera.
4. Fit the tray to the pillars, fit the parts to the tray, wire everything
   (section 6).
5. Run the working assembly on the desk from the real cable, power sender
   and converter. This is bench step 7 in `head-electronics.md`: a 48-hour
   run before the base is involved.
6. Water test the closed box with nothing powered.
7. On the mast: bolt the base to the bracket, connect the five crossing runs,
   offer up the assembly, fit the four lid screws with fresh drying agent
   inside.

Servicing:

- On the mast: undo four lid screws, draw the assembly forward, unplug four
  plugs and the bonding lug, carry it indoors. A spare assembly can go
  straight on.
- On the desk: everything on the tray's rear face is in the open. To reach a
  camera board, undo the four tray nuts and lay the tray back on its leads;
  the board's four screws are then in front of you. The other cameras are
  not disturbed. This meets the specification's "any one camera can be
  swapped without moving the others", with the unit off the mast.

## 11. Not designed yet

State after the fourth build round.

1. **Mounting bracket, sun shield, sensor arm.** Now designed on paper
   (`mount/`): cut-and-bend plate patterns, calculations, pictures. Pin-locked
   tilt in 1° steps. About 6.7 kg, which is heavy. Rests on guessed positions
   for the box's mounting holes and on strength estimates nobody qualified
   has checked.
2. **Timing lights.** A clear tip piece at each visor end is drawn in the
   nose model (revision 4). Its reach depends on a lens property to be
   measured from one bench photograph. It also needs a way to dim the light
   by a large, settable amount; that is not designed. The tray slot for the
   fibres is not drawn.
3. **Window heaters.** Seats and wire paths are in the nose. No heater part
   has been found to buy. The spectral camera's seat takes a narrower strip
   (4.5 mm).
4. **Spectral camera.** Recommended on paper: a small 5.9 mm lens with the
   25 mm grating (`../software/skyplan/runs/nose-8mm-v4/OPTIONS-spectral-camera.md`).
   The lens's real dimensions are placeholders.
5. **Cloud sensor direction.** The nose points it 40° up with the cameras;
   the electronics notes say near straight up. Not resolved.
6. **The real box.** Lid size, corner screws, flat area, ribs and the base's
   mounting holes are all placeholders until the maker's drawing or a box is
   in hand.
7. **I/O board.** Circuit drawn and checked; every part placed on both
   sides at 95 × 97 mm, placement checks clean. Not done: routing (estimated
   20–30 hours by hand), a guide for the fibres, fabrication files. Four
   plug-in fuses and the camera fuses sit under the GPS board, which has to
   be lifted to reach them.
8. **The program on the HUB** is written and tested against a simulated
   head. Never run on hardware. How its records reach the indoor computer is
   not decided.
9. **Fast camera program.** Nothing written.
