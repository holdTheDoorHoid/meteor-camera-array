# Meteor camera array — decision log

Open-science multi-camera station for meteors, meteorite-dropping fireballs and
other things that cross the night sky. Two units are planned: a four-camera
directional unit and a seven-camera full-sky dome.

Research report: `reports/Open meteor camera array design.md`.
Research notes: `research_notes/Open meteor camera array design/` (ten files).

This file is the source of truth for what has been decided. Nothing here has
been built or bench-tested.

## Owner decisions, 2026-11-26 (interview after the research pass)

| # | Question | Decision |
|---|---|---|
| 1 | Product form | **Assembled product.** Finished, tested units are built and shipped. Not a kit, not plans only. |
| 2 | What gets built first | **The four-camera directional unit.** It is the proving ground for the camera, window, clock and wiring. The seven-camera dome follows as the larger version. |
| 3 | Network and software | **Global Meteor Network (GMN) plus extras.** GMN's open software is used as it is and data goes to GMN's open archive. A small add-on program of our own handles what GMN does not: the GPS timing light and the extra-sensor data. |
| 4 | Dome parts cost, excluding the indoor computer | **$1,000–1,500.** |
| 5 | Windows | **A flat glass window for each camera**, under a rain and sun lip. No shared clear dome. |
| 6 | Cameras | **4K boards from the start.** No first version on the older GMN-approved board. |
| 7 | Extra sensors in the first version | **All four**: light meter, fast bright-event camera, cloud sensor, spectral camera. GPS timing is standard on every unit. |
| 8 | Computer | **Supplied with the unit and kept indoors.** One outdoor network cable carries power and data to the camera head. |
| 9 | Reference camera on the first unit | **No. 4K cameras only.** The first four-camera unit does not carry an older GMN-approved camera for side-by-side comparison. |
| 10 | Parts-cost target for the four-camera unit | **Set after real quotes.** No number until lenses, windows, housing and sample boards have actual prices. |
| 11 | Where the first unit is tested | **At the owner's home near Philadelphia.** GMN coverage checked the same day; see the coverage section below. |
| 13 | Lens set and pointing for the first unit | **8 mm lenses, four in a two-by-two block, facing north, centre line about 40° up. Buy one 16 mm sample lens to try on a single camera.** Decided after the lens comparison (`docs/lens-options.md`). This replaces design choice A (6 mm). Layout from our tool: cameras turned 23.3° left and right and tilted 12.1° up and down, 6° overlap; about 97° × 51° of sky, a quarter of the hemisphere; 0.86 arcminutes per pixel. |
| 14 | Parts cost for the first unit, raised | **About $2,500–3,000 accepted, for the first unit only**, after decision 13 (8 mm lenses, larger windows) pushed the total up. Replaces the $2,000–2,500 of decision 12. Found prices span $2,500–4,000, so staying inside this means taking the cheaper option where one exists (for example camera-filter glass for windows) and it does not yet include the machined nose, heater, fan, bracket, indoor computer or the larger power converter. Product cost targets and the dome's target (decision 4) remain open. |
| 15 | Cold range for the first unit | **Design the first unit for −20 °C to +50 °C, with parts rated for it and no heated compartment.** The helper computer becomes the Raspberry Pi Compute Module 5 (rated −20 to +85 °C) on a carrier board, in place of the Raspberry Pi 5 (0 to 70 °C). The "warm bay", its 15 W heater and the cold-start lock-out are dropped from the first unit. This narrows design choice G for the first unit only; −30 °C and the heated compartment are left for the product version. Layout: `hardware/enclosure-and-wiring.md`. |
| 16 | I/O board size, build and plugs | **Accepted: about 95 × 97 mm, small parts on the back, four copper layers; the five camera power outputs share one 10-way plug, and the heater, fan and over-temperature cut-out share one 6-way plug.** Replaces the 95 × 85 mm target and the sixteen separate plugs. Cable runs 10–14, 18 and 19 change at the board end only. |
| 17 | Licences | **Software GPL-3.0-or-later; hardware designs CERN-OHL-S-2.0 (strongly reciprocal); documents and data CC BY 4.0.** Decided 2026-11-27 when the project went public on GitHub. The folder-by-folder map is in `LICENSE.md`. The research had suggested a lawyer's check; none has been done. |
| 12 | Parts cost for the first four-camera unit | **About $2,000–2,500 accepted, for the first unit only**, with all four extra sensors kept. Decided after the priced shopping list. This is not a product cost target; that, and the dome's target (decision 4), are revisited once the first unit has been tested. |

## Four-camera unit specification, draft 0.1 (2026-11-26)

`docs/four-camera-unit-spec.md` sets out what the first unit must do and
contain. It makes seven proposals, A to G, **all accepted by the owner on
2026-11-26**:

- A. ~~First build uses 6 mm lenses in a two-by-two block.~~ **Replaced by
  decision 13 (8 mm) on 2026-11-26.**
- B. Buy samples of two or three 4K boards before committing to one.
- C. A small helper computer inside the outdoor head; main computer indoors.
- D. Fast camera starts with the $50–64 global-shutter camera as an experiment.
- E. One spectral camera, not two.
- F. No moving sun flap on the first unit (revises the earlier proposed default).
- G. Design for −30 °C to +50 °C and rating IP66. **Narrowed for the first
  unit to −20 °C to +50 °C by decision 15 (2026-11-26).** The −30 °C figure
  stays as the aim for the product version.

It also estimates this unit's parts at roughly $1,000–1,400 with all four extra
sensors (an estimate, not quotes), which suggests the dome would exceed the
$1,000–1,500 set in decision 4.

## Owner direction, 2026-11-26: start building; explore tighter lenses

- **Skip the quote requests and the note to GMN for now** and start on the
  hardware and software that do not need parts in hand, so work can begin the
  day parts arrive.
- **Explore tighter lenses for the four-camera unit: 8 mm and 16 mm.** Design
  choice A (6 mm) stays as accepted until the owner chooses otherwise; the
  lens set is now treated as an open input everywhere.

Work started the same day (see `docs/interfaces.md` for how the pieces fit):
`software/camcheck` (camera board bench tester), `software/timelight`
(timing-light analyser), `software/skyplan` (layout, coverage and pointing
tool, including 8 mm and 16 mm), `hardware/head-electronics.md` (electronics
design on paper), `docs/gmn-software-notes.md` (what GMN's software does and
does not support). The project folder is now a git repository; nothing has
been committed.

## First build round: what was made and what it found (2026-11-26)

Made (details and limits in each README):

| Piece | State |
|---|---|
| `docs/interfaces.md` v0.2 | The agreement between hardware and software. |
| `docs/gmn-software-notes.md` | What GMN's software supports, from reading its source. Nothing was run. |
| `software/camcheck` | Camera board bench tester. Built; tested only against a pretend camera. |
| `software/timelight` | Timing-light analyser. Built; tested only against simulated data. |
| `software/skyplan` | Layout, coverage, pointing and nose tool. Built; its 3D nose files have never been opened in a 3D program. |
| `hardware/head-electronics.md` | Electronics design on paper. Nothing measured. |
| `docs/lens-options.md` | 6 mm, 8 mm, 16 mm and mixed lens sets compared. |

Findings that strain earlier decisions. **None of these has been decided; they
are for the owner.**

1. **Lens set (choice A).** Settled by decision 13: 8 mm, facing north, one
   16 mm sample. Knock-on effects: lenses cost about $100 more per camera;
   windows grow to about 40–45 mm clear opening; the lens thread becomes part
   of the machined nose; and the first unit's parts now add up to about
   $2,500–4,000 at found prices, above the $2,000–2,500 accepted in
   decision 12. The owner accepted about $2,500–3,000 the same day
   (decision 14).
2. **Cold (choice G) against the helper computer (choice C).** The Raspberry
   Pi 5 is rated only 0 to 70 °C; the Pico 2 and the proposed light sensor to
   −20 °C; a consumer network switch to 0 °C. The electronics design proposes
   an insulated, heated "warm bay" with a lock-out that keeps the computer off
   until it is warm. Alternatives: narrow the temperature range, or find an
   industrial-rated helper computer.
3. **Power class.** With heaters the head peaks at about 77 W (estimate), so
   it needs the highest class of cable power. Both converters on the shopping
   list are the lower class. One suitable converter was identified (Planet
   IPOE-176S); no price found.
4. **Video format.** The cameras must send H.264 at 4K and 25 frames a second.
   This is now a pass/fail test for the sample boards.
5. **Storage and memory at 4K.** About 4.3 GB of memory and 115 GB of files
   per camera per night (arithmetic from the source, not measured). The indoor
   computer needs to be sized for this; the small PC on the shopping list with
   16 GB of memory is not enough for five cameras.
6. **GPS receiver.** The Adafruit unit on the shopping list gives a 2.8 V
   pulse; the design needs 3.3 V. Use the u-blox MAX-M10S instead.
7. **Light meter at a suburban site.** Sky glow probably limits it to
   fireballs of about magnitude −6 to −7 and brighter, not the published −4
   (estimate).
8. **Timing light.** It works well (better than 0.1 ms in a minute in
   simulation) at 25 frames a second with a full-frame exposure and a known
   pulse length. It cannot detect a clock that is wrong by whole seconds, and
   it gives a wrong answer if the camera's brightness response is not known.
   It will show as a soft glow hundreds of pixels wide.
9. **Box size.** The 6 mm nose plate comes out larger than the box on the
   shopping list. The box is chosen after the lens set.
10. **Camera control.** GMN's tool for setting exposure and gain speaks one
    maker's protocol. Whether the candidate boards answer it is unknown until
    samples are on the bench.

## Second build round: what was made and what it found (2026-11-26)

Made:

| Piece | State |
|---|---|
| `software/lightmeter` | Controller firmware, logger and simulator for the light meter. Firmware compiles for the controller; never run on one. |
| `software/timelight` (extended) | Now reads the video and frame-time files GMN's software saves, splits a night into sessions, prints the correction to enter into GMN's software. Tested on synthetic files only. |
| `software/skyplan` (extended) | New nose model for 8 mm lenses, lens threaded into the nose, board behind it, window seats, rain visors. Exports from OpenSCAD as one valid solid. A concept, not a manufacturing drawing. Pictures in `software/skyplan/runs/nose-8mm/`. |
| `software/stationkit` | From one site file: settings per camera, masks, time setup, resource estimate, 18-step day-one checklist. Nothing tried on hardware. |
| `research_notes/Sample shopping list prices/round2_prices.md` | Indoor computer, storage, power, cold-rated parts. |
| `docs/interfaces.md` v0.3 | Updated with everything above. |

OpenSCAD (a free 3D program) was installed for this user, and the Rust build
target for the light meter's controller was added. Nothing else was installed.

Findings for the owner. **None is decided.**

1. **Cold (still open from round one).** *Settled by decision 15: option (a).*
   Options are now clearer: the
   Raspberry Pi 5 is rated 0 to 70 °C; the Compute Module 5 version of the
   same computer −20 to +85 °C; only an older Compute Module 4 variant
   reaches −40 °C. So: (a) design the first unit for −20 °C with parts rated
   for it and no heated compartment, (b) keep −30 °C and build the heated
   compartment, or (c) keep −30 °C with the older module.
2. **Indoor computer.** Five 4K cameras need about 33 GB of memory normally
   and 47 GB worst case, so 48 GB or more. A suitable small PC is roughly
   $470–940; memory is expensive at present. Nobody has verified one can
   decode five 4K streams at once.
3. **Storage and drive wear.** The longest night writes about 1.4 TB; GMN's
   default of keeping 8 nights needs about 10 TB; about 400 TB is written a
   year, above ordinary drive ratings. A surveillance-grade 8 TB hard disk
   rated 550 TB a year is about $240–310. Keeping fewer nights and less raw
   video reduces all three numbers.
4. **Windows and lens choice are linked.** The main candidate lens
   (Commonlands CIL521, 39 mm body) needs the 50 mm glass window ($103 each);
   the cheap 46 mm camera filter is too small for it. The lighter Tamron lens
   (29 mm body) works with the 46 mm filter (about $33). The bench comparison
   of the two lenses therefore also decides the window.
5. **Box.** *Proposal now made: see the layout section below.* The nose plate is about 175 × 215 mm and needs about
   139 × 185 × 56 mm of room behind it. The box on the shopping list
   (260 × 159 × 90 mm) is too short one way. A larger box has to be chosen.
6. **Power converter.** Only one converter is confirmed for the highest power
   class (Planet IPOE-176S): no US price found and not weather-sealed, so it
   would sit inside the box. The alternative is to stay within the lower class
   by never running heaters and cameras at full power together; that is a
   design option, not yet worked through.
7. **Spectral camera.** The nose model has a port for it but no room yet for
   the grating in front of its lens, and its lens is not chosen (the earlier
   choice of 6 mm predates the move to 8 mm).
8. **Mounting bracket.** No bracket with lockable tilt and turn rated for the
   weight was found. The head is about 2.2 kg for nose, lenses and boards
   alone, before the box and its contents.
9. **Light meter controller speed.** The electronics design asked for a speed
   above the controller's rating; corrected to half that, which works equally
   well. Recorded at the top of `hardware/head-electronics.md`.

## Enclosure and wiring layout (2026-11-26, after decision 15)

Made:

| Piece | State |
|---|---|
| `hardware/enclosure-and-wiring.md` | How nose, box and tray go together; where each part sits; every cable; the helper computer's pin plan; fuses; the temperature rating of each part. On paper only. |
| `hardware/layout/` | A block model of the box with the parts in place, and three pictures. Bought parts are plain boxes at catalogue sizes. |
| `research_notes/Sample shopping list prices/round3_cold_box.md` | Prices and sizes for the cold-rated helper computer, switch, boxes, small parts. |
| `docs/interfaces.md` v0.4 | Updated for decision 15. |

Proposals in the layout. **None is decided.**

1. **Everything that works hangs on the box's lid; the base stays on the
   mast.** Nose outside the lid, tray of electronics inside it. Four screws
   and four plugs release the whole working assembly for the desk, or for a
   swap. Nothing can be reached while it is closed and running.
2. **Box: Hammond 1590Z233**, die-cast aluminium, 280 × 230 × 111 mm, read
   from the maker's page. No price found. Its wall thickness was not read,
   and the fit depends on it.
3. **Power converter outside the box, on the mast.** With the other parts
   laid flat there is no room for it inside this box. Sealed outside
   converters with a known price are the lower power class only, so this
   holds only if the bench power test shows the head stays within the lower
   class (estimated worst case about 52–60 W against a limit of about 51 W:
   not yet shown). If it does not, the deeper box and an inside converter.
4. **Helper computer:** Compute Module 5 (4 GB, 32 GB storage, no wireless;
   $105–135, out of stock at both sellers checked) on a Waveshare
   CM5-DUAL-ETH-BASE carrier (about $55), which takes 12 V directly and so
   replaces the separate $45 converter. About the same total as the
   Raspberry Pi 5 it replaces.
5. **Switch:** TRENDnet TI-G80, rated −40 to +75 °C by its maker, about $122
   (snippet), in place of the $229–369 ones.

Findings:

- **Six parts have no stated cold rating or fall short:** both sample camera
  boards, the helper computer's carrier board, the fast camera, and both
  lenses (the Tamron is rated only to −10 °C). A freezer run at about −18 °C
  on the samples settles most of it and should come before the box is
  bought.
- **Summer heat is now the tighter limit.** Inside the sealed box, rough
  estimates give +36 to +60 °C on a +30 °C night and up to +80 °C at +50 °C
  outside with everything running. Switching the cameras off in daylight
  (the wiring allows it) roughly halves the heat. To be measured.
- **Still not designed:** mounting bracket, the path for the timing-light
  fibres to each visor, window heater rings, room for the spectral camera's
  grating, the nose plate's bolt pattern for the lid, the I/O board's
  schematic, and the program that runs on the helper computer.

## Third build round: what was made and what it found (2026-11-26)

Made:

| Piece | State |
|---|---|
| `software/headctl` | The program for the helper computer: watchdog, sensors, window heaters, fan, camera power, records, a self-test for the day hardware arrives, and a simulator with eight scenarios. 65 tests pass. Run only against a simulated head. |
| `hardware/io-board/` | The circuit of our one custom board, drawn in KiCad from plain spec files: 311 parts, 172 connections. KiCad's rule check gives 0 errors and 6 warnings (two part outlines not yet drawn). 78 parts not yet checked against a datasheet. No board layout. |
| `hardware/tools/` | The schematic generator, copied from the wildlife station project and adapted. It is Python; the rest of our software stays Rust. |
| `software/skyplan` (nose revision 3) | Lid bolt pattern with a full-size drilling drawing, fibre channels, window heater seats, grating seat. 80 tests pass. Exports as one valid solid. Pictures and notes in `software/skyplan/runs/nose-8mm-v3/`. |
| `docs/interfaces.md` v0.6 | Section 9: how every control signal works and rests; corrections from this round. |
| `hardware/enclosure-and-wiring.md` draft 0.2, `hardware/layout/` | Updated for the larger nose plate. |

Added to the design this round, without being asked for: a **power monitor**
on the I/O board, so the head measures its own real power draw; and a fixed
**start-up delay per camera** on the board (about 0, 3, 5, 7, 9 seconds),
because the cameras are wired to stay on when the helper computer is off and
would otherwise all start at the same instant.

Findings for the owner. **None is decided.**

1. **The timing lights cannot work as planned.** The plan put each fibre's
   end at the lip of its camera's visor. The visor is shaped to stay out of
   the picture, so the lip is outside the picture at any visor length. A
   small tip piece is needed to carry the light about 20 mm further in and
   turn it back toward the lens. It is not designed, and it needs a
   photograph with a real camera board and lens before it can be.
2. **The 25 mm grating is too small for the spectral camera's lens.** It
   needs 31 to 45 mm, depending on a property of the lens that has to be
   measured. Options: a larger grating (no price found yet), or a smaller,
   cheaper lens on that one camera. The spectral camera's lens was already
   open (round two, finding 7).
3. **The nose plate grew to 196 × 250 mm** once bolts and gasket were drawn.
   It still fits the proposed box's lid, with 8 mm to spare at the top, and
   that rests on unmeasured guesses about the lid. Nose weight is now about
   1.9 kg in aluminium.
4. **Timing-light brightness cannot be set by current alone.** Below about
   7 millionths of an amp the light's own switch-on delay passes the 0.025 ms
   target (calculated). So the lights run at a fixed higher current and are
   dimmed at the fibre end.
5. **The fibre light source found (IF-E93) is rated only to +60 °C**, which
   the inside of the box may pass in summer.
6. **Camera fuse margin is thin when hot:** the self-resetting fuse holds
   0.49 A at +70 °C against an estimated 0.42 A per camera. All fuse sizes
   wait on the bench power test.
7. **Whether the I/O board fits 95 × 85 mm is unchecked.**
8. **Rain sensor:** its serial replies and what its rain flag means at each
   switch setting could not be fully confirmed from the maker's documents.

## Fourth build round: what was made and what it found (2026-11-26)

The owner chose more design before ordering bench samples.

Made:

| Piece | State |
|---|---|
| `hardware/mount/` | Bracket, sun shield and sensor arm: model, cut-and-bend patterns for 13 plate parts, calculations, pictures. Geometry checks pass from 20° to 70°. Strength figures are estimates. |
| `software/skyplan` (nose revision 4) | Timing-light tip piece, a separate lens for the spectral camera, a new `spectral` command. 87 tests pass; all 83 checks on the nose pass; exports as one valid solid. Options written up in `software/skyplan/runs/nose-8mm-v4/`. |
| `software/timelight` (glow study) | How faint the timing light can be and what it costs in sky. 58 tests pass. Simulation only. Write-up in `software/timelight/runs/glow-study/`. |
| `hardware/io-board/` (layout start) | Datasheets checked for 229 of 240 real parts; part outlines drawn; every part placed in a trial; placement checks clean. Not routed. |
| `docs/interfaces.md` v0.8 | Section 11 records this round's results. |

Waiting for the owner's yes or no:

*Items 1 and 2 were accepted on 2026-11-26 (decision 16).*

1. **I/O board plugs.** Merge the five camera power plugs into one 10-way
   plug and the heater, fan and cut-out plugs into one 6-way plug. Changes
   three cable runs at the board end. Without it the plugs do not fit the
   board's edges.
2. **I/O board size and build.** About 95 × 97 mm, small parts on the back,
   four copper layers, in place of 95 × 85 mm.
3. **Spectral camera lens.** A small 5.9 mm lens (about $49) on that one
   camera, keeping the 25 mm grating (about $140, snippet). This is choice E
   as first accepted, so it only needs confirming.
4. **Permission to download Hammond's dimensional drawing** for the box, to
   replace the guessed hole positions in the lid drawing and the mount.

Findings. **None is decided.**

1. **The timing light can be faint enough to need no masking.** In
   simulation a glow peaking about 8 counts above the night sky (on the
   camera's 0–255 scale) gives 1 ms timing in a minute, costs a meteor in
   that patch about a tenth of a magnitude, and never trips the detection
   software. Fainter than about 4 counts, video compression deletes it and
   the analyser gives confidently wrong answers. So the lower limit is set
   by the camera's compression, which has to be tested on the real board.
2. **What timing precision to promise:** 1 ms after a minute, or 0.1 ms
   after about ten minutes.
3. **The tip piece needs a strong, settable dimmer.** The light source run
   at its minimum sensible current is far too bright.
4. **Spectral camera reach.** A usable spectrum is estimated to need a
   meteor of about magnitude −2 or brighter; published video systems report
   about −1 to −1.5.
5. **The mount weighs about 6.7 kg** against a 9 kg head. A pole has to carry
   about 16 kg plus wind.
6. **Cloud sensor direction conflict.** The nose points it 40° up; the
   electronics notes say near straight up.
7. **Fibres and the tray.** The tray needs a slot where the fibres leave the
   I/O board.
8. **Camera fuse corrected.** The first choice held only 0.45 A when hot
   against about 0.42 A per camera; replaced by one that holds 0.73 A.

## After decision 16: the I/O board placed on both sides (2026-11-26)

- All 304 parts are placed at 95 × 97 mm: 106 on top (67% full), 194 small
  ones on the back (27%). Circuit check, board-against-circuit check and
  placement check all clean. **Nothing is routed.**
- **Routing is estimated at 20–30 hours by hand** for someone competent in
  KiCad. KiCad has no automatic router; the usual free one needs Java, which
  is not installed on this machine. Some connections (timing lights, the
  pulse, the current-sense pair, the quiet 5 V, the main 12 V) should be
  routed by hand whatever is used for the rest.
- **Fibres:** the five light sources sit part-way up the board pointing
  down; the fibres curve forward through a 59 × 8 mm notch in the tray's
  bottom edge. A guide for the fibres and a light seal at the notch are not
  designed.
- **Tray change:** the helper computer's carrier is turned upright to leave
  room for the I/O board's left-hand plugs. Unchecked against the real
  carrier's socket positions.
- **Service cost:** four plug-in fuses and the camera fuses are under the GPS
  board.
- Two faults in the first layout pass were found and fixed: the custom
  design-rules file was being ignored whole because of one unreadable rule,
  and the timing-light connections had no rule class.
- My recommendation: **leave the board unrouted until the bench tests.**
  Fuse sizes, the timing-light dimmer and the camera currents all wait on
  real parts, and each could change the circuit.

## Sample shopping list (2026-11-26)

`docs/sample-shopping-list.md` lists the parts with prices found today, in
three stages: bench samples (about $742 plus shipping and one quote), timing
and extra sensors (about $680–710 plus one quote), and the outdoor head and
cable. **Nothing has been ordered.**

Findings that bear on earlier decisions:

- **Cost.** One complete four-camera unit adds up to about $1,900–3,600 in
  parts from the prices found, before the machined nose, heater, fan,
  desiccant, bracket, indoor computer and shipping. The $1,000–1,400 estimate
  in the specification was too low. The dome's $1,000–1,500 target
  (decision 4) does not look reachable with 4K cameras and all four sensors.
  Decision 4 has not been changed; this is for the owner to weigh.
- **Lenses.** No lens faster than about f/1.4 exists for this sensor size at
  4K. The low-distortion lens that fits the plan (Commonlands CIL059, f/1.7,
  $49) gathers roughly two-thirds of the starlight of the standard GMN lens.
- **Camera boards.** Candidates are $63–134 each on Alibaba, not about $55.
  No network-output board with the larger IMX585 sensor was found, so the
  IMX678 is the only practical 4K sensor for this design today.
- **Light meter.** The published design's light sensor (Hamamatsu
  S1337-1010BR) is hard to obtain and needs a quote or a substitute.
- **Evidence.** Project Luciole ran its newer-generation cameras at ordinary
  HD, not 4K, so there is still no published meteor result at 4K.

## Test-site coverage check (2026-11-26)

Checked against GMN's public field-of-view files for its 257 United States
stations (`globalmeteornetwork.org/data/kml_fov/`, the 100 km height files).

- 27 stations' views cover sky within about 250 km of Philadelphia at 100 km
  height. Four cover the point straight overhead.
- Every compass direction has at least one overlapping station at each
  distance tested (85, 150 and 250 km). At 85 km out, where a unit aimed 50° up
  looks, the counts are: south 6, south-west 5, south-east 4, north 3,
  north-east 3, east 2, west 2, north-west 2.
- So the site works for matching meteors in any pointing direction, with the
  most overlap toward the south and south-west.

Limits of this check: the files do not say which stations are still running,
and they do not give station positions, so how good the viewing angles are
between this site and each station is not known. Pointing direction is still
open; south has the most overlap, north keeps the Sun out of view.

## What these decisions commit the design to

These follow from the answers above. They are consequences to plan for, not new
decisions.

- **The first unit is also the first meteor test of the 4K boards (from 6).**
  Nobody has published meteor results for these boards, and GMN's parts list
  approves only specific older boards with specific firmware. GMN acceptance of
  data from 4K boards is therefore not guaranteed and has to be earned with
  evidence. With no reference camera on the unit (decision 9), that evidence
  has to come from measurements the unit can make on its own: the faintest
  stars it records, how closely star positions fit after calibration, and
  whether its meteors match those seen by existing GMN stations nearby. The
  last of these only works where the test site is within range of other GMN
  cameras.
- **Talk to the GMN team early (from 3 and 6).** There is no published
  procedure for getting new hardware accepted; the route is to contact them.
  Nobody has been contacted yet.
- **Sharper pixels need a software correction (from 6).** These sensors read
  the image row by row. At the sharpness 4K gives, published work says the
  resulting timing skew must be corrected or speeds come out wrong. Whether
  GMN's software applies this correctly for a new board has to be checked.
- **Computer sizing is open (from 6 and 8).** Four to seven 4K video streams is
  a heavier load than any published GMN setup. How many streams a Raspberry
  Pi 5 can carry under GMN's software is unconfirmed even at the older
  resolution, so the supplied computer is probably a small Intel-class PC.
  This needs a bench measurement before a model is chosen.
- **Selling assembled units means compliance work before the first sale
  (from 1).** United States: emissions testing and a supplier's declaration
  (quoted test costs about $660–2,500). European Union: CE marking, a named
  responsible person in the EU, and cybersecurity rules whose main obligations
  begin 11 December 2027. Shipping wired-only (no Wi-Fi in the product) avoids
  the radio rules. Whether low-light cameras raise export-control questions was
  not settled by the research. Professional advice is needed here.
- **The budget in 4 is not yet checked against the sensor list in 7.** The
  research-grade fast camera has no published price, and no current prices
  were found for 4K boards in single quantities from a reliable seller, fast
  lenses, or window glass. The $1,000–1,500 figure needs real quotes.
- **Each extra sensor has a known catch (from 7).**
  - Light meter: the published open design (under €100 in parts) lacks GPS
    time-stamping; ours must add it. Streetlight flicker has to be filtered out.
  - Fast bright-event camera: the published version uses a specific
    industrial camera; the $50–64 alternative has never been tested on meteors.
  - Cloud sensor: cannot sit behind glass or plastic, so it needs its own
    opening to the air, and a separate rain sensor.
  - Spectral camera: expect a handful to a few tens of usable results a year
    at one site (an estimate, not a sourced figure), and results depend on how
    the grating is turned relative to the meteor's path.
- **Our own software stays small and separate (from 3).** GMN's software is
  used unmodified. The add-on program is ours to write and maintain; by the
  owner's standing preference it is written in Rust.
- **Do not build on AllSky7 code.** Its contributor licence gives its owner
  exclusive commercial rights and bars competing products.

## Still open

Proposed defaults are marked; none has been agreed.

- **Product cost targets.** The first unit's parts cost is accepted
  (decision 12). The cost target for the four-camera unit as a product, and
  whether the dome's $1,000–1,500 (decision 4) stands, are still to be set.
- **Quotes still needed:** the Videology camera board, the Hamamatsu light
  sensor (or a substitute), the research-grade fast camera, and machining of
  the front nose (needs a drawing first).
- **Which 4K board.** Candidates from the research: IMX678 network boards
  (about $55 in small quantities from an overseas marketplace, unverified) and
  IMX585 boards. Needs samples in hand.
- **Lens plan for the four-camera unit.** The report proposed swappable front
  plates (wide window, balcony strip, detail window). Those figures were worked
  out for the older camera board and must be redone for 4K.
- **Housing material and how it is made** at small volume.
- ~~**Hardware licence.**~~ Settled by decision 17 (2026-11-27). A lawyer's
  check has not been done.
- ~~**Whether "assembled product" also means publishing full open design files.**~~
  Yes in practice: the repository went public on 2026-11-27 with all design
  files.
- **Who the first customers are** and how units reach under-covered regions
  (GMN's own list: Brazil, Mexico, Southern Africa, the Mediterranean, western
  Scotland).
- **Privacy guidance** shipped with the unit (default mask below the horizon,
  siting advice). No meteor network publishes any today.
- **A project name.**
