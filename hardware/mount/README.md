# Mount for the outdoor head: bracket, sun shield and sensor arm

Draft 0.1, 2026-11-26. **Nothing here has been made, bought, fitted or tested.**
Every strength figure is a design estimate. **A qualified person (a structural or
mechanical engineer, and an electrician for the earthing) must check any real
installation** before the head goes up a pole or on a wall.

This answers `docs/interfaces.md` section 10.1 (BRACKET, SHIELD, ARM).

## What is in this folder

| File | What it is |
|---|---|
| `mount.scad` | The OpenSCAD model. All sizes, and every placeholder, are in the block at the top. |
| `check.py` | Works out masses, moments, wind loads and strength, and checks the geometry at every elevation from 20° to 70°. Writes `check-results.md` and `parts.csv`. |
| `export.py` | Writes the flat patterns (`flat/*.dxf`, `flat/*.svg`) and the pictures (`pictures/*.png`). |
| `check-results.md` | The full calculation, every figure worked out. Generated; do not edit. |
| `parts.csv` | Parts list: plates, fixings, bought items. Generated. |
| `flat/` | One DXF and one SVG per plate part, true size. `flat-files-check.txt` records the checks on them. |
| `pictures/` | The assembly at 40° from four directions, at 20°, and at 70° from two. |
| `NOTES.md` | Findings, including problems in the specification. |
| `work/` | Scratch files the scripts make. Safe to delete. |

To regenerate: `python3 check.py` then `python3 export.py` (both need only
Python 3 and the OpenSCAD flatpak). To see one elevation in OpenSCAD, open
`mount.scad` and change `elev`; to see the cameras' views, set `show_views = true`.

## Words used here

- **Boresight**: the centre line of the four-camera view. **Elevation** is its
  angle above the horizon; **azimuth** is its compass direction.
- **Head**: the box, the nose and everything in them.
- **Tilt joint, pivot**: the left-right axis the head tilts about to change elevation.
- **Trunnion**: a plate fixed to the head that carries the pivot. Here there are
  two, one each side, bolted to the box plate.
- **Cheek**: a plate fixed to the pole that the trunnion turns against. One each
  side, outside the trunnion.
- **Saddle** and **rear clamp**: the two V-shaped plates that squeeze the pole
  between them. A **V** grips any round pole in its range at two lines of contact.
- **Index pin**: a short stainless pin through a hole in the cheek and a hole in
  the trunnion. While it is in, the head cannot tilt at all. This is the
  "positive lock" (one that holds by shape, not by friction).
- **Vernier holes**: two rows of holes with slightly different spacing (every
  5° on the trunnion, every 6° on the cheek), so that at every whole degree
  exactly one pair lines up. Like the vernier on a calliper.
- **Flat pattern**: the shape cut from flat sheet before it is bent. **Bend line**:
  where the press brake folds it. **Inside bend radius**: the radius of the inner
  curve of a fold. **K-factor**: a number the cutting service uses to work out
  how much the metal stretches in a bend; ours is 0.40, theirs will replace it.
- **Self-clinching stud**: a threaded stud pressed permanently into sheet metal by
  the cutting service, with its head flush with the surface.
- **Bonding**: joining metal parts with a low-resistance conductor so they stay at
  the same voltage, and leading that to earth.
- **Safety factor**: how many times the load the part could carry before it
  yields or slips. 1 means just at the limit.

## How it works, in one paragraph

A flat **box plate** bolts to the box base's own four mounting holes. Two bent
**trunnions** bolt to its back and stick out behind the box. Each turns on an M10
**pivot bolt** against a flat **cheek**. The two cheeks run down to a **saddle**
that, with a **rear clamp**, squeezes the pole with four M8 bolts. To set the
elevation you tilt the head until the scale reads the angle, then push an **index
pin** through the one cheek hole that lines up with a trunnion hole (both sides),
and tighten the pivot bolts and the M8 bolt in each cheek's curved **slot**. The
pin cannot creep; the friction takes the slack out of the pin. Direction is set by
turning the whole bracket on the pole; the four clamp bolts lock it. The **shield**
is one bent white plate over the top and both sides, 15 mm off the box, held by
six small clips to the box plate. The **arm** bolts to the right-hand cheek and
carries a **post** with a small **platform** for the rain sensor and GPS antenna,
and the air-temperature shade hangs under the arm. Nothing on the mount is in
front of the lid, so the lid and nose come off forwards with the bracket untouched.

Pictures: `pictures/assembly-40-front-left.png`, `assembly-40-rear-right.png`,
`assembly-40-side.png` (from the left), `assembly-40-views.png` (the camera views
in yellow), `assembly-20-side.png`, `assembly-70-side.png`, `assembly-70-rear-right.png`.

## Materials and how the parts are made

- All plates: **aluminium 5052-H32** (a common bendable sheet grade; the same metal
  family as the die-cast box, so no corrosion between them). Laser cut, then bent
  on a press brake. No welding.
- Thicknesses: box plate 4 mm (flat); trunnions and cheeks 5 mm; saddle and rear
  clamp 6 mm; arm 6 mm; post 4 mm; platform and clips 3 mm; shield 2 mm.
- **Inside bend radius 1.5 × thickness** (7.5 mm for 5 mm, 9 mm for 6 mm, 3 mm for
  2 mm). Ask the service for its minimum for 5052-H32; if theirs differs, they
  adjust the flat patterns, not the bent shape.
- All bends are straight and in one direction across each part, so every part has
  a flat pattern. All bends are 90° except the saddle's and clamp's four 45° folds.
- Fixings: stainless A4-70 (marine grade). Use anti-seize on every stainless
  thread into stainless, or the threads can seize (galling).
- Shield: powder-coat the **outside** white; leave the inside bare aluminium. Bare
  metal radiates little heat inward; white reflects the sun.
- Engraving (the elevation scale, hole numbers, L/R marks) is a laser-marking
  option most cutting services offer. If not, scribe it by hand from the SVG.

Flat-pattern files (`flat/`): each DXF has three layers, **CUT** (outline and
holes), **BEND** (bend centre lines) and **ENGRAVE**. Each SVG shows the same at
true size (black cut, red dashed bends with the fold direction written beside
them, blue engraving). Every drawing is seen from the face that ends up on the
outside of the bends. The left trunnion and left cheek have their own files: they
are mirror images of the right ones, so the engraving reads correctly on the
outside of both. The flat sizes and masses are in `check-results.md` section 1.

## Putting it together

On the bench:

1. Order the plates with the studs pressed in: eight M6 flush-head studs and six
   M5 flush-head studs in the box plate (positions are the small holes in its
   drawing). The flush heads go on the face that sits against the box.
2. Bolt the two trunnions to the box plate's studs (nyloc nuts). Bolt the six
   clips to the M5 studs. Bolt the shield to the clips.
3. With the lid off the box, bolt the box **base** to the box plate through the
   base's own four mounting holes (the holes are outside the sealed space;
   PLACEHOLDER positions, see the list at the end).
4. Bolt the saddle between the two cheeks (four M8 × 25). Bolt the arm to the
   right cheek (three M6), the post to the arm (four M6), the platform to the post
   (two M5). Fit the rain sensor's own arm over the platform's 19 mm tongue, the
   GPS antenna in its hole, and the air-sensor shade under the arm.

On the pole:

5. Offer the saddle and cheeks to the pole, put the rear clamp behind the pole,
   and fit the four M8 × 100 clamp bolts. Snug them so the bracket can still be
   turned by hand. The pole must end no higher than 10 mm above the top of the
   saddle (cap it), or it may be in the way of the head at high elevations.
6. Lift the base, box plate, trunnions and shield between the cheeks and fit the
   two M10 pivot bolts and the two M8 slot bolts, finger tight.
7. Connect the five crossing runs and the bonding (below), then offer up the
   working assembly (lid and nose) and fit the lid's four screws. This is the
   order in `../enclosure-and-wiring.md` section 10.

On a wall: bolt the **wall saddle** to the wall with four M8 anchors (feet
vertical), clamp a 0.5 m stub of 48.3 mm tube in it with a second rear clamp, and
carry on from step 5 on the stub. The stub's axis is 296 mm from the wall
(`wall_flange` sets it). With the arm on the right, everything clears the wall by 15 mm
or more for aim directions from 5° toward the arm's side to 210° the other way
(a 215° range; `check-results.md` section 7). Move the arm to the left cheek to
mirror that range.

## Setting and reading the aim

**Elevation.**

1. Loosen both M10 pivot bolts and both M8 slot bolts a turn. Pull both index pins.
2. Tilt the head until the cheek's **notch** points at the wanted number on the
   trunnion's scale (ticks every 1°, numbers every 10°). Read it from the side.
3. Look up the hole in the table below (or in `check-results.md` section 5).
   Small adjustments of the tilt will bring one cheek hole exactly over a
   trunnion hole; you can see daylight through the pair. Push a pin through on
   each side and fit its split pin. If no hole lines up, the scale is misread by
   a degree: try one either way.
4. Tighten the pivot bolts to about 25 N·m and the slot bolts to about 12 N·m
   (estimates; check them against the nut maker's figures).
5. Check with a digital inclinometer (angle gauge) held on the nose plate's front
   face: it should read 90° minus the elevation from the vertical. The scale is
   measured from the pole, so a pole that leans shifts the true elevation.

| Elevation | Cheek hole | | Elevation | Cheek hole | | Elevation | Cheek hole |
|---|---|---|---|---|---|---|---|
| 20 | 2 | | 37 | 4 | | 54 | 6 |
| 21 | 3 | | 38 | 5 | | 55 | 7 |
| 22 | 4 | | 39 | 6 | | 56 | 8 |
| 23 | 5 | | **40** | **7** | | 57 | 9 |
| 24 | 1 | | 41 | 8 | | 58 | 10 |
| 25 | 2 | | 42 | 4 | | 59 | 11 |
| 26 | 3 | | 43 | 5 | | 60 | 7 |
| 27 | 4 | | 44 | 6 | | 61 | 8 |
| 28 | 5 | | 45 | 7 | | 62 | 9 |
| 29 | 6 | | 46 | 8 | | 63 | 10 |
| 30 | 2 | | 47 | 9 | | 64 | 11 |
| 31 | 3 | | 48 | 5 | | 65 | 12 |
| 32 | 4 | | 49 | 6 | | 66 | 8 |
| 33 | 5 | | 50 | 7 | | 67 | 9 |
| 34 | 6 | | 51 | 8 | | 68 | 10 |
| 35 | 7 | | 52 | 9 | | 69 | 11 |
| 36 | 3 | | 53 | 10 | | 70 | 12 |

Cheek holes are numbered 1–12 on the cheek. For the decided aim of 40°, the pin
goes in cheek hole 7 (trunnion hole E, the fifth).

**Direction (azimuth).** With the clamp bolts snug, turn the whole bracket on the
pole. Sight along the top edge of the box, or lay a phone compass on the shield
(away from the steel pole and correct for magnetic declination), and set north.
Tighten the four clamp bolts evenly, in a cross pattern, to about 6 N·m each
(estimate, with anti-seize). Scribe a line on the pole level with the saddle's
edge so the direction can be found again. Optional positive lock: the saddle's
left V face carries a drill mark; where the pole may be drilled, drill 6.6 mm
through that mark after bending, drill a matching 6.5 mm hole in one wall of the
pole, and fit an M6 bolt locked with two nuts so its tip sits in the pole's hole.
GMN's software measures the real direction from the stars every night, so a
degree or two here only matters for planning.

## Earth bonding path

(Not safety advice. See `../head-electronics.md` section 10. An electrician
decides the real earthing.)

1. Box bonding stud (lower wall) → 16 mm² tinned copper braid → the box plate's
   **service tab** below the box (the 6.6 mm hole), bolted on clean bare metal
   with a toothed stainless washer and anti-oxidant paste.
2. Service tab → a second braid, with a slack loop so the head can tilt from 20°
   to 70° → the cheek's bonding hole (6.6 mm, just below the pin arc). Do not
   rely on the pivot bolt to carry current; the joint is greased and moves.
3. Cheek → saddle through their four M8 bolts on bare metal with toothed washers
   (the second cheek is also joined through the saddle).
4. Cheek → a third braid → a listed earth clamp on the pole, and the pole to the
   building's earth as the electrician directs.

Use tinned copper lugs on aluminium, never bare copper, and keep them out of
standing water.

## Cables from the arm

Rain sensor, outside air sensor and GPS antenna leads run along the underside of
the arm in rubber-lined P-clips (holes in the arm and post), round the back of
the right cheek (P-clip hole at its lower rear edge), across the tilt joint in a
**drip loop** about 300 mm long that hangs below the pivot, then to the two P-clip
holes in the box plate's service tab and forward along the lower wall to the
connectors. Estimated lengths outside the box: rain and air sensor lead about
1.2 m, GPS coax about 1.6 m. These are longer than the 0.4 m inside runs in
`../enclosure-and-wiring.md`; the outside lengths are not in that table.

## The calculations

The full working, with every number, is in **`check-results.md`**, made by
`check.py` from the model itself. The main steps:

**Weights and centre of mass** (section 2). The head is taken at the 9 kg design
weight of interfaces.md 10.1: nose 1.9 kg at the centroid of `nose.stl`
(Y 7.5, Z −19.5), lenses and boards 0.6, box 2.7 at its middle (Y −65.5),
tray and electronics 1.5 (Y −85), windows and fixings 0.5, and the 1.8 kg margin
placed at the nose, the forward and therefore worse place. The plates that tilt
with it add 2.5 kg, so **11.7 kg tilts**, with its centre of mass 98 mm in front
of the pivot and 5 mm above it. Weight moment about the pivot =
mass × 9.81 × horizontal distance:

| Elevation | Horizontal distance | Weight moment |
|---|---|---|
| 20° | 91 mm | 10.4 N·m |
| 40° | 72 mm | 8.3 N·m |
| 70° | 29 mm | 3.3 N·m |

**Wind at 40 m/s** (section 3). Air density 1.30 kg/m³ (cold air; estimate).
Pressure = ½ × 1.30 × 40² = 1040 Pa. Largest face = the head square-on with its
shield, 264 × 297 mm = 0.078 m², taken as 0.085 m² to cover the bracket.
Drag coefficient 1.5 (estimate; a flat plate is about 1.2). Force =
1040 × 1.5 × 0.085 = **133 N**. Assumed to push square to a 133 mm lever from the
pivot (cautious): **17.6 N·m at the tilt joint**; with the 20° weight moment,
**28 N·m worst**. At the pole clamp: overturning **66 N·m**; twisting the aim
round the pole **20 N·m**.

**Does it hold?** (section 4; safety factor = capacity ÷ load)

| What | Load | Capacity | Safety factor |
|---|---|---|---|
| Index pin, 6 mm, one pin taking all 28 N·m at 140 mm | 200 N | 8.5 kN in shear (300 MPa, estimate) | 42 |
| Aluminium beside the pin (bearing) | 6.7 MPa | about 290 MPa | 43 |
| Pivot bolt M10 (one taking all) | 247 N | about 31 kN | over 100 |
| Friction backup at pivot and slot bolts | 28 N·m | about 345 N·m | 12 |
| Weakest plate: cheek just above the saddle, side wind plus fore-aft | 60 MPa | yield 193 MPa | 3.2 |
| Saddle land under a clamp bolt at 4 kN | 62 MPa | 193 MPa | 3.1 |
| Pole clamp turning, 38 mm pole (friction 0.15) | 20 N·m | 129 N·m | 6.4 |
| Pole clamp turning, 60 mm pole | 20 N·m | 204 N·m | 10 |
| Pole clamp sliding down | 0.29 kN | 6.8 kN | 24 |
| Arm, wind on shade, post and sensors | 58 MPa | 193 MPa | 3.3 |
| Box screws M6 (placeholder) | 55 N shear each | far more | large; the box's own cast lugs are not known |

The overturning moment changes each clamp bolt's pull by about 350 N against a
4000 N tightening load, so the clamp does not open. Under the full gust the
cheeks flex enough to turn the aim by about **0.3°**, springing back afterwards
(estimate; check by pushing on a built unit with a spring balance).

**Aiming accuracy** (section 5):

- Steps: exactly 1°, set by the pin, not by eye. The scale (2.8 mm per degree)
  only tells you which pair to use, and reads to about ¼°.
- Hole position tolerance ±0.1 mm (laser cutting, estimate): ±0.08°.
- Play: pin 6.0 in 6.2 mm holes, 0.16°; M10 in 10.5 mm holes, up to 0.2°. Tightening
  the pivot and slot bolts takes this out. **Repeatability about ±0.2°** when the
  pin is pulled and refitted. Reaming the pin holes to 6.0 mm (H8) cuts the pin
  part to 0.02°.
- Absolute elevation: add the pole's lean (directly, up to 1° per degree of lean
  fore-aft) and perhaps ±0.3° from the box and gasket (estimate). Check with an
  inclinometer. GMN's software measures the true pointing from the stars nightly.

**Geometry checks** (section 6), at every whole degree from 20° to 70°:

- Parts hitting each other: **pass**, at least 3 mm everywhere (pole 38 mm and
  60 mm, ending 10 mm above the saddle).
- Camera views C1–C5, taken as the full picture rectangle leaving the whole
  window, with 3° margin: **pass at all elevations**. Everything of the mount,
  pole and sensors is behind the nose plate's face or far outside the views; the
  nearest are the rain sensor and GPS antenna at 70°, 54° and 61° outside C2 and C4.
- Cloud sensor S1, checked as a 90° cone (the chosen part's real field is 35°):
  **pass**; nothing within 92° of its axis.
- Rain sensor: nothing within 30° of straight up from it at any elevation:
  **pass** (nearest is the nose at 72° from vertical, at 69° elevation). It is
  196 mm to the side of the shield's dripping edge.
- GPS antenna: the head hides at most 29° above the horizon over about 70° of
  compass directions (toward the head), about 5 % of the sky above 10°.
- Lid and nose off forwards: **pass**; nothing of the mount in front of the lid joint.

## Placeholders, estimates and unverified items

1. **PLACEHOLDER** – box mounting holes across: 202 mm (`box_hole_dx`).
2. **PLACEHOLDER** – box mounting holes along the 280 mm side: 252 mm (`box_hole_dz`).
3. **PLACEHOLDER** – centre of that pattern at the box's centre (`box_hole_cz`).
4. **PLACEHOLDER** – screw size M6, 6.6 mm holes (`box_hole_d`). Hint only: a
   distributor's listing maps Hammond's pole kit for the sister box 1590Z235 to
   M6 × 40 screws. Not confirmed for the 1590Z233.
5. **PLACEHOLDER** – that the mounting holes go through the base's back face
   outside the gasket and are reached with the lid off; that the back face is
   flat with no ribs or feet. Measure the real box before cutting the box plate.
6. **PLACEHOLDER** – box wall, lid depth and outside size as in the layout model.
7. **PLACEHOLDER** – position of the box's bonding stud (not drawn in the layout).
8. **ESTIMATE** – rain sensor envelope 75 × 70 mm and its strap-hole spacing
   (20 mm used); the maker's drawing was not read.
9. **ESTIMATE** – GPS antenna 65 × 22 mm, screw mount through a 12.7 mm hole.
10. **ESTIMATE** – air-sensor shade 130 × 200 mm and its two bracket holes in the arm.
11. **ESTIMATE** – head masses and their positions (except the nose, from its STL).
12. **ESTIMATE** – mount fixings 0.45 kg, sensors and shade 0.5 kg.
13. **ESTIMATE** – air density 1.30 kg/m³, drag coefficient 1.5, effective area 0.085 m².
14. **ESTIMATE** – 5052-H32 yield 193 MPa (handbook value), bearing allowance
    1.5 × yield, pin shear 300 MPa, bolt shear 400 MPa.
15. **ESTIMATE** – friction 0.15 (aluminium on a galvanised pole) and 0.2
    (aluminium on aluminium); torque-to-tension factor 0.2.
16. **ESTIMATE** – bolt torques: M10 pivot 25 N·m, M8 slot 12 N·m, M8 clamp 6 N·m.
17. **ESTIMATE** – laser hole tolerance ±0.1 mm; K-factor 0.40; inside bend radius 1.5 t.
18. **ESTIMATE** – the cheeks' free bending length (130 mm) behind the 0.3° gust flex.
19. **ESTIMATE** – cable plug and bend room under the lower wall (65 mm), used in
    the clearance check.
20. **ESTIMATE** – outside cable lengths 1.2 m and 1.6 m.
21. **UNVERIFIED** – whether the 38 mm thin-wall pole dents under the clamp
    (16 kN across two Vs). Check with the real pole, or reduce the bolt torque.
22. **UNVERIFIED** – that the self-clinching studs suit 4 mm 5052 (ask the service).
23. **UNVERIFIED** – that the cutting service can bend the saddle's six folds in
    6 mm plate with its tooling (the V folds are close together: 35 mm faces).
24. **UNVERIFIED** – the wind design figure itself: chosen in interfaces.md, not
    from a code. A qualified person must check any real installation.
25. **UNVERIFIED** – heat: that a 15 mm gap with open front, back and bottom
    vents the shield well enough. Measure the box temperature with and without it.
26. **UNVERIFIED** – nothing has been built; no picture shows a real part.
