# Front piece (nose)

- Lens set: 4 x 8.5 mm f/1.5 in a two-by-two block
- Overlap between neighbours: 6 degrees at the middle of each shared edge
- Lens body: Commonlands CIL521 (8.5 mm f/1.5)
- Window: 50 mm round glass, 3 mm thick, on an O-ring, held by an M52 x 0.75 retaining ring
- Plate: 196 mm wide x 250 mm tall x 8 mm thick; pods and visors stand out 89 mm in front of it
- Needed behind the plate (boards, shrouds and 30 mm cable room per board): 139 wide x 195 tall x 56 deep (mm), measured from the plate's back face
- Spacing of the camera centre lines at the datum faces: 83 mm across, 63 mm up-down
- Nose volume 707 cm3: about 1909 g in aluminium (2.70 g/cm3), 898 g as solid printed PETG (1.27 g/cm3; less at partial infill). Lenses and boards add 598 g
- Thinnest wall between different cameras or ports: 3.0 mm (S1 and L1)

## Cameras and ports

| Name | What | Turn right (deg) | Tilt up (deg) | Datum centre x, z (mm) | Pod diameter (mm) | View needs at the window's outer face (mm) | Opening under the window (mm) |
|---|---|---|---|---|---|---|---|
| C1 | main camera | -21.82 | 11.26 | -41.5, 31.5 | 58.0 | 43.1 | 41.0 |
| C2 | main camera | 21.82 | 11.26 | 41.5, 31.5 | 58.0 | 43.1 | 41.0 |
| C3 | main camera | -21.82 | -11.26 | -41.5, -31.5 | 58.0 | 43.1 | 41.0 |
| C4 | main camera | 21.82 | -11.26 | 41.5, -31.5 | 58.0 | 43.1 | 41.0 |
| C5 | spectral camera (same board and lens; grating in front of the lens) | 0.00 | 0.00 | 0.0, -86.0 | 63.0 | 49.9 | 48.2 |
| F1 | window port, 32 mm clear | 0.00 | 0.00 | 0.0, 58.0 |  |  |  |
| L1 | window port, 12 mm clear | 0.00 | 0.00 | 0.0, 0.0 |  |  |  |
| S1 | opening, 14 mm | 0.00 | 0.00 | 0.0, 20.0 |  |  |  |

The opening under the window (the ledge, or the filter's clear aperture) is behind the glass's outer face, where the light is narrower; the ray check below is what shows the view is clear.

## One camera, along its centre line

Distances from the datum face (where the lens flange seats), forward positive.

- Back of the board pocket / circuit board back: -20.93
- Circuit board front (rests on the shims): -19.33
- Sensor surface: -17.526 (C-mount flange distance)
- Pad faces: -19.03 (0.3 mm of shims between pad and board)
- Back of the datum wall: -5.00; lens rear reaches -7.70
- Lens thread bore: 24.54 mm (minor diameter; cut 1"-32 UN-2B (C-mount))
- Lens cavity: 41.0 mm across; lock-screw relief 51.0 mm across from 4.0 to 29.0
- Lens front: 40.50; window inner face 42.50; window outer face 45.50; pod front face 49.00
- Half the diagonal field: 27.40 deg (plus 1.5 deg margin); visor 20 mm long over 200 degrees of the window

## Lid pattern

- Lid: 230 x 280 mm (Hammond 1590Z233, long side upright; **PLACEHOLDER** until the real lid is measured). In the nose's coordinates it runs x -115.5 to 114.5, z -165.1 to 114.9: the plate's top edge is 8 mm below the lid's top edge, centred left-right.
- Plate outline: 195.5 x 250.4 mm with 32.3 mm corner radius (x -98.3 to 97.3, z -143.5 to 106.9).
- Cut-out in the lid: 143.0 x 198.9 mm, corner radius 38.0 mm (x -71.5 to 71.5, z -117.8 to 81.1). It is the smallest rounded rectangle that leaves 2 mm round everything that passes through: boards with their cable room, light shrouds, port bosses, and the back ends of the fibre channels and heater-wire passages. Nearest of those: 2.0 mm.
- Bolts: 14 x M5 (5.5 mm clearance holes in the lid, ISO 273 medium fit), largest gap between neighbours 71 mm. 4 at the tray pillars: in from the front through plate, gasket and lid, threading into the pillars. 8 in from the front with a nut and washer inside the lid. 2 put in from inside the lid into a blind M5 thread in the plate (6.5 mm deep, tap drill 4.2 mm), because a pod or visor overhangs them and a tool cannot reach them straight from the front. Every bolt from the front needs a bonded sealing washer under its head: the hole through the plate and lid is otherwise a path for water into the box.
- Gasket land: at least 10 mm of flat gasket between the cut-out and the plate edge and round every hole (the "land" is the strip of flat face the gasket is squeezed on).
- The lid's own corner screws are assumed 10 mm in from each edge with a 12 mm keep-out: both **PLACEHOLDERS**.
- Files: the same table as CSV (`*-lid.csv`) and a full-size drilling drawing (`*-lid.svg`, true millimetres, 100 mm scale bar, plate outline dashed). Both are **viewed from outside the lid**.

Viewed from **OUTSIDE** the lid (the side the nose plate sits on). Measured from the lid's **lower-left corner as seen from outside**: u to the right, v up, mm. Seen from outside, the unit's left and right are swapped.

| Item | What | u (mm) | v (mm) | Size (mm) | Note |
|---|---|---|---|---|---|
| Cut-out | rounded rectangle through the lid | 43.0 to 186.0 | 47.3 to 246.2 | 143.0 x 198.9, corners R38.0 | |
| B1 | M5 clearance hole | 114.5 | 34.3 | 5.5 | from the front; nut inside |
| B2 | M5 clearance hole | 73.5 | 34.9 | 5.5 | from the front; nut inside |
| B3 | M5 clearance hole | 34.5 | 52.1 | 5.5 | tray pillar |
| B4 | M5 clearance hole | 30.0 | 118.1 | 5.5 | from inside, into a blind thread in the plate |
| B5 | M5 clearance hole | 30.0 | 181.5 | 5.5 | from the front; nut inside |
| B6 | M5 clearance hole | 34.5 | 252.1 | 5.5 | tray pillar; moved 1.0 mm |
| B7 | M5 clearance hole | 77.0 | 259.1 | 5.5 | from the front; nut inside |
| B8 | M5 clearance hole | 114.5 | 259.2 | 5.5 | from the front; nut inside |
| B9 | M5 clearance hole | 152.0 | 259.1 | 5.5 | from the front; nut inside |
| B10 | M5 clearance hole | 194.5 | 252.1 | 5.5 | tray pillar; moved 1.0 mm |
| B11 | M5 clearance hole | 200.0 | 182.5 | 5.5 | from the front; nut inside |
| B12 | M5 clearance hole | 199.0 | 118.1 | 5.5 | from inside, into a blind thread in the plate |
| B13 | M5 clearance hole | 194.5 | 52.1 | 5.5 | tray pillar |
| B14 | M5 clearance hole | 155.5 | 34.9 | 5.5 | from the front; nut inside |
| S1 | lid's own corner screw: do not drill | 220.0 | 10.0 | keep-out R12 | PLACEHOLDER |
| S2 | lid's own corner screw: do not drill | 10.0 | 10.0 | keep-out R12 | PLACEHOLDER |
| S3 | lid's own corner screw: do not drill | 10.0 | 270.0 | keep-out R12 | PLACEHOLDER |
| S4 | lid's own corner screw: do not drill | 220.0 | 270.0 | keep-out R12 | PLACEHOLDER |
| Plate | nose plate outline, for reference | 17.2 to 212.8 | 21.6 to 272.0 | 195.5 x 250.4, corners R32.3 | |

## Timing-light fibre channels

One straight channel per camera, 2.4 mm across for a 2.2 mm plastic optical fibre, parallel to that camera's centre line, from the plate's back face (inside the box) to the inner lip of the camera's visor. The channel runs inside a rib on the outside of the pod. Its last few millimetres open into a groove on the inside of the visor, and the outer end has a 4 mm counterbore, 3 mm deep, to be filled with adhesive round the fibre: that end is outside the seal, so the channel is a leak path until it is sealed.

Where it would show in the picture is worked out from the centre of the lens's entrance pupil (the opening the light appears to come through), taken as 15 mm behind the lens front **(an ASSUMPTION: the real depth is not known; give `--pupil-depth` when it is)**. Pixel columns are counted from the left and rows from the top of the picture, assuming the board is mounted upright (row 0 at the top of the sky picture).

| Camera | Channel starts at (x, y, z) | Ends at the visor lip (x, y, z) | Length (mm) | Aimed at (column, row) | Predicted (column, row) | Blob across (px) | In the picture? | Seen by another camera? | Shortest visor that works |
|---|---|---|---|---|---|---|---|---|---|
| C1 | -65.0, -8.0, 58.5 | -87.8, 48.9, 70.7 | 62 | 960, 65 | -502, -1481 | 554 | **no** | no | none up to 200 mm |
| C2 | 65.0, -8.0, 58.5 | 87.8, 48.9, 70.7 | 62 | 2880, 65 | 4342, -1481 | 554 | **no** | no | none up to 200 mm |
| C3 | -65.0, -8.0, -5.0 | -91.6, 58.4, -19.3 | 73 | 960, 65 | -502, -1481 | 554 | **no** | no | none up to 200 mm |
| C4 | 65.0, -8.0, -5.0 | 91.6, 58.4, -19.3 | 73 | 2880, 65 | 4342, -1481 | 554 | **no** | no | none up to 200 mm |
| C5 | -26.5, -8.0, -58.0 | -26.5, 75.1, -58.0 | 83 | 960, 65 | -351, -1321 | 486 | **no** | no | none up to 200 mm |

Formulas (thin lens focused at infinity, no distortion):

- Position: column = width/2 + f x (sideways offset / distance) / pixel size, row = height/2 - f x (upward offset / distance) / pixel size, with offsets and distance measured from the entrance pupil's centre along the camera's own axes; f = focal length.
- Blob: an out-of-focus point makes a disc of diameter f x A / s on the sensor, where A = f / N is the entrance pupil's diameter (N the f-number) and s the distance from the pupil to the fibre end along the axis. (A point at distance s focuses f^2 / (s - f) behind the sensor; the light cone of width A is cut by the sensor at that fraction of its length.) Divide by the pixel size for pixels.
- How much the answer depends on the pupil depth (C1): 0 mm: column -1776, row -2829; 5 mm: column -1224, row -2245; 15 mm: column -502, row -1481; 25 mm: column -49, row -1002; 35 mm: column 261, row -674.

**The fibre ends are outside the pictures.** The visor is shaped to stay out of the view (it flares with the view plus a margin), so its lip, and a fibre end flush with it, is outside the view whatever its length. To be at the aim point, the end of C1's fibre would have to stand 21.8 mm in from the visor's inner face at the lip. A straight channel cannot take it there: a straight line from behind the plate to a point inside the view has to pass through the window. Also, a channel parallel to the camera points the fibre's end forwards, away from the lens, so the lens would see only light scattered from the cut end.

The channel is 62 mm long and 2.4 mm across, about 26 times as long as it is wide: a deep-hole job (peck drilling, or drilling from both ends). The last 7.9 mm before the lip has less than 1.5 mm of wall towards the inside of the visor, where it opens out as planned.

## Window heater seats

A seat 0.6 mm deep (strip 0.5 mm thick plus 0.1 mm) and 10.2 mm long (strip 10 mm wide plus 0.2 mm) round the inside of each pod or port, just behind the window, so a flexible strip heater lies flush with the bore. A 3 mm wire passage runs from the seat, straight back along the camera's axis at its 6 o'clock side, beside the board pocket, to the back of the pod (inside the box): the wires never cross the seal. No heater part has been chosen; the strip lengths below are what to look for.

| Window | Bore at the seat (mm) | Seat diameter (mm) | Seat from the glass (mm) | Strip length (mm) |
|---|---|---|---|---|
| C1 | 41.0 | 42.2 | 2.6 | 131 |
| C2 | 41.0 | 42.2 | 2.6 | 131 |
| C3 | 41.0 | 42.2 | 2.6 | 131 |
| C4 | 41.0 | 42.2 | 2.6 | 131 |
| C5 | 41.0 | 42.2 | 9.1 | 131 |
| F1 | 32.0 | 33.2 | 1.5 | 103 |
| L1 | 12.0 | 13.2 | 1.5 | 40 |

Total strip length 798 mm for 7 windows (strip length = circumference at the middle of the strip's thickness, ends meeting). At the 1 W per window of `head-electronics.md` 8.1 that is about 0.8 W per 100 mm of strip for the camera windows.

"From the glass" is from the front of the seat to the glass's inner face. For the main cameras that is the O-ring groove depth plus the small-wall rule; the heater sits round the front of the lens, and heat reaches the glass through the aluminium pod and the ledge the glass sits on.
C5's seat is further back, behind the grating's shoulder, because the grating carrier and its lock ring take the space just behind that window.

## Grating seat at C5

Grating: 25 mm square, 3 mm thick (600 lines per mm), held in a round **carrier ring** so it can be turned to any angle about the lens axis and then clamped. The other cameras do not change.

Along the camera's axis, from the datum face (where the lens flange seats):

- Lens front: 40.5
- Shoulder the carrier sits on: 41.0 (0.5 mm in front of the lens)
- Carrier lip under the grating: 41.0 to 42.0, round opening 22.0 mm (the grating's clear opening)
- Grating: 42.0 to 45.0, in a pocket in the carrier
- Carrier front face: 45.1; carrier 47.2 mm across
- Lock ring (a thin threaded ring with two spanner slots): 45.1 to 47.6, M48 x 0.5 thread in the pod, opening 36.0 mm
- Window inner face: 48.6. The lens-to-window gap is 8.1 mm (the other cameras: 2 mm).
- **C5's window is larger**: 55 mm glass with an M57 x 0.75 retaining ring, because the lock ring must pass in through the opening under the glass, and with the longer gap the view is wider at the window.

Assembly: with the window out, screw in and lock the lens; drop the grating into the carrier (a square grating fits its pocket four ways) and hold it with four small dabs of neutral-cure silicone at its corners; slide the carrier in onto the shoulder; turn it to the chosen angle (pins in two small holes in its face, or a mark on its rim); hold it there with a pin spanner and tighten the lock ring against it; then fit the window. Nothing passes through the pod wall, so the grating seat adds no leak path.

**Does the view pass through the grating?** Assumed clear opening: 1.5 mm in from each edge, so a 22.0 mm circle (the circle matters, not the square, because the grating can be turned to any angle). The rays of the view (the same rays as the view check) need a 42.3 mm circle at the grating's front face, 39.0 mm at the carrier lip and 45.2 mm at the lock ring, assuming light may fill the whole lens front (the entrance pupil position is not known; this is the safe, larger answer).

- **Too small.** Needed: a 45.3 mm square grating if it may be turned to any angle (or 45.3 mm round), 20.3 mm larger than the 25 mm given. If it were only ever used square to the picture, a 44.7 mm square would do. The model keeps the 25 mm grating as given; nothing was enlarged.
- If the lens's entrance pupil were 15 mm behind its front (an ASSUMPTION, not known), the light would be narrower and a 31.2 mm square would be needed.

**Sanity figure, first-order image of a 589 nm line** (sodium) for light along the axis: sin(angle) = lines per mm x wavelength = 600 x 0.000589 = 0.3534, so the first-order image is 20.70 degrees from the direct image. On the sensor that is f x tan(angle) / pixel size = 1606 pixels (ideal lens, no distortion; a real wide lens will differ). That fits inside the 3840-pixel width only if the grating's lines run up-down (spreading the colours across the long side), and only when the meteor's direct image is within about 2234 pixels of the edge the spectrum points away from.

## Checks

- **PASS** Wall between different cameras and ports: thinnest 3.0 mm (between S1 and L1), required 3 mm; sampled every 0.75 mm, so good to about 0.3 mm
- **PASS** C1: full view clear: 1100 rays (corners and edges of the view plus 1.35 deg, from every part of the lens front plus 0.45 mm) all leave without touching the nose, its window frame, the visors or a neighbour
- **PASS** C2: full view clear: 1100 rays (corners and edges of the view plus 1.35 deg, from every part of the lens front plus 0.45 mm) all leave without touching the nose, its window frame, the visors or a neighbour
- **PASS** C3: full view clear: 1100 rays (corners and edges of the view plus 1.35 deg, from every part of the lens front plus 0.45 mm) all leave without touching the nose, its window frame, the visors or a neighbour
- **PASS** C4: full view clear: 1100 rays (corners and edges of the view plus 1.35 deg, from every part of the lens front plus 0.45 mm) all leave without touching the nose, its window frame, the visors or a neighbour
- **PASS** C5: full view clear: 1100 rays (corners and edges of the view plus 1.35 deg, from every part of the lens front plus 0.45 mm) all leave without touching the nose, its window frame, the visors or a neighbour
- **PASS** Lenses, lock screws, boards, cable room and windows clear of the nose: no sampled point of any of them is inside the nose
- **PASS** Boards (with their cable room) clear of each other behind the plate: smallest gap 2.0 mm (between C1 and C2), required 2 mm
- **PASS** C1: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 9.1 mm clear of the parts beside the sensor
- **PASS** C1: window opening: the view (plus margins) needs 43.1 mm at the window's outer face; the opening in the ledge under the glass is 41.0 mm, ledge 4.5 mm, retaining ring 2.4 mm thick at its thinnest
- **PASS** C2: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 9.1 mm clear of the parts beside the sensor
- **PASS** C2: window opening: the view (plus margins) needs 43.1 mm at the window's outer face; the opening in the ledge under the glass is 41.0 mm, ledge 4.5 mm, retaining ring 2.4 mm thick at its thinnest
- **PASS** C3: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 9.1 mm clear of the parts beside the sensor
- **PASS** C3: window opening: the view (plus margins) needs 43.1 mm at the window's outer face; the opening in the ledge under the glass is 41.0 mm, ledge 4.5 mm, retaining ring 2.4 mm thick at its thinnest
- **PASS** C4: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 9.1 mm clear of the parts beside the sensor
- **PASS** C4: window opening: the view (plus margins) needs 43.1 mm at the window's outer face; the opening in the ledge under the glass is 41.0 mm, ledge 4.5 mm, retaining ring 2.4 mm thick at its thinnest
- **PASS** C5: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 9.1 mm clear of the parts beside the sensor
- **PASS** C5: window opening: the view (plus margins) needs 49.9 mm at the window's outer face; the opening in the ledge under the glass is 48.2 mm, ledge 3.4 mm, retaining ring 1.5 mm thick at its thinnest
- **PASS** C1: material round the heater seat and its wire passage: thinnest 1.50 mm (heater seat to its own O-ring groove in the ledge under the glass), required 1.5 mm; sampled every 0.5 mm
- **PASS** C1: material round the fibre channel: thinnest 1.50 mm (fibre channel to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C2: material round the heater seat and its wire passage: thinnest 1.50 mm (heater seat to its own O-ring groove in the ledge under the glass), required 1.5 mm; sampled every 0.5 mm
- **PASS** C2: material round the fibre channel: thinnest 1.50 mm (fibre channel to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C3: material round the heater seat and its wire passage: thinnest 1.50 mm (heater seat to its own O-ring groove in the ledge under the glass), required 1.5 mm; sampled every 0.5 mm
- **PASS** C3: material round the fibre channel: thinnest 1.50 mm (fibre channel to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C4: material round the heater seat and its wire passage: thinnest 1.50 mm (heater seat to its own O-ring groove in the ledge under the glass), required 1.5 mm; sampled every 0.5 mm
- **PASS** C4: material round the fibre channel: thinnest 1.50 mm (fibre channel to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C5: material round the heater seat and its wire passage: thinnest 1.50 mm (heater seat to its own grating carrier bore, drawn at the minor diameter of its lock-ring thread; its back is the shoulder the carrier sits on. CUT M48 x 0.5 HERE from 44.6 to 48.1 mm along the axis), required 1.5 mm; sampled every 0.5 mm
- **PASS** C5: material round the fibre channel: thinnest 1.50 mm (fibre channel to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** F1: material round the heater seat and its wire passage: thinnest 1.50 mm (heater seat to its own F1: window seat (glass bonded in with neutral-cure silicone)), required 1.5 mm; sampled every 0.5 mm
- **PASS** L1: material round the heater seat and its wire passage: thinnest 1.50 mm (heater seat to its own L1: window seat (glass bonded in with neutral-cure silicone)), required 1.5 mm; sampled every 0.5 mm
- **PASS** Lid: material round the bolt holes: thinnest 14.9 mm (bolt B4: M5 blind thread to C4 (relief for the lens lock screws as the lens is screwed in)), required 1.5 mm
- **PASS** Lid: plate lies on the lid: the plate is 196 x 250 mm; its nearest edge is 8.0 mm inside the lid's outline (the flat area of the real lid has not been measured)
- **PASS** Lid: corner screws left uncovered: the plate stays 5.5 mm outside the 12 mm keep-out round each corner screw (screws assumed 10 mm in from each lid edge; both PLACEHOLDERS, not measured)
- **PASS** Lid: cut-out clear of the corner screws: 44.1 mm outside the keep-outs
- **PASS** Lid: cut-out clears everything behind the plate: cut-out 143.0 x 198.9 mm with 38.0 mm corners; boards, shrouds, cable room, port bosses, fibre and heater-wire ends all 2.0 mm or more inside it (asked for 2 mm)
- **PASS** Lid: full gasket land at every bolt: least land 10.0 mm (B1 to the plate edge), required 10 mm
- **PASS** Lid: gasket land between the cut-out and the plate edge: least 25.8 mm, required 10 mm
- **PASS** Lid: number and spacing of bolts: 14 bolts (M5), largest centre-to-centre gap between neighbours 71 mm; asked for at least 8 bolts and gaps of no more than 80 mm
- **PASS** Lid: bolts clear of each other: closest two bolts 37.5 mm apart centre to centre; heads with sealing washers need 11.5 mm
- **PASS** Lid: a bolt at every tray pillar: B3 at (80, -113); B6 moved 1.0 mm from (80, 86) to (80.0, 87.0); B10 moved 1.0 mm from (-80, 86) to (-80.0, 87.0); B13 at (-80, -113)
- **PASS** Lid: bolt heads clear of pods, bosses and visors, with straight tool access: a 12.5 mm circle round each bolt is clear straight out in front of the plate
- **PASS** C1: heater seat clear of the lock-screw relief: the seat starts 0.7 mm in front of the relief (a ring of the lens cavity's own size separates them)
- **PASS** C1: heater wire passage ends inside the sealed box: its back end is 8.6 mm behind the plate's back face, inside the lid cut-out
- **PASS** C2: heater seat clear of the lock-screw relief: the seat starts 0.7 mm in front of the relief (a ring of the lens cavity's own size separates them)
- **PASS** C2: heater wire passage ends inside the sealed box: its back end is 8.6 mm behind the plate's back face, inside the lid cut-out
- **PASS** C3: heater seat clear of the lock-screw relief: the seat starts 0.7 mm in front of the relief (a ring of the lens cavity's own size separates them)
- **PASS** C3: heater wire passage ends inside the sealed box: its back end is 16.4 mm behind the plate's back face, inside the lid cut-out
- **PASS** C4: heater seat clear of the lock-screw relief: the seat starts 0.7 mm in front of the relief (a ring of the lens cavity's own size separates them)
- **PASS** C4: heater wire passage ends inside the sealed box: its back end is 16.4 mm behind the plate's back face, inside the lid cut-out
- **PASS** C5: heater seat clear of the lock-screw relief: the seat starts 0.3 mm in front of the relief (a ring of the lens cavity's own size separates them)
- **PASS** C5: heater wire passage ends inside the sealed box: its back end is 14.5 mm behind the plate's back face, inside the lid cut-out
- **PASS** F1: heater wire passage ends inside the sealed box: its back end is 2.0 mm behind the plate's back face, inside the lid cut-out
- **PASS** L1: heater wire passage ends inside the sealed box: its back end is 2.0 mm behind the plate's back face, inside the lid cut-out
- **FAIL** C1: timing-light fibre end in the picture, in the top tenth: predicted at column -502, row -1481 of a 3840 x 2160 picture (rows counted from the top; pupil 15 mm behind the lens front, ASSUMED); OUTSIDE the picture: the visor lip is outside the view by design. No visor length up to 200 mm puts it in view, because the visor flares with the view
- **PASS** C1: timing-light fibre end not seen by any other camera: no other camera's view (widened by the blob size) has a clear line to it
- **PASS** C1: fibre channel starts inside the lid cut-out: its back end is 3.0 mm inside the cut-out's edge
- **FAIL** C2: timing-light fibre end in the picture, in the top tenth: predicted at column 4342, row -1481 of a 3840 x 2160 picture (rows counted from the top; pupil 15 mm behind the lens front, ASSUMED); OUTSIDE the picture: the visor lip is outside the view by design. No visor length up to 200 mm puts it in view, because the visor flares with the view
- **PASS** C2: timing-light fibre end not seen by any other camera: no other camera's view (widened by the blob size) has a clear line to it
- **PASS** C2: fibre channel starts inside the lid cut-out: its back end is 3.0 mm inside the cut-out's edge
- **FAIL** C3: timing-light fibre end in the picture, in the top tenth: predicted at column -502, row -1481 of a 3840 x 2160 picture (rows counted from the top; pupil 15 mm behind the lens front, ASSUMED); OUTSIDE the picture: the visor lip is outside the view by design. No visor length up to 200 mm puts it in view, because the visor flares with the view
- **PASS** C3: timing-light fibre end not seen by any other camera: no other camera's view (widened by the blob size) has a clear line to it
- **PASS** C3: fibre channel starts inside the lid cut-out: its back end is 6.5 mm inside the cut-out's edge
- **FAIL** C4: timing-light fibre end in the picture, in the top tenth: predicted at column 4342, row -1481 of a 3840 x 2160 picture (rows counted from the top; pupil 15 mm behind the lens front, ASSUMED); OUTSIDE the picture: the visor lip is outside the view by design. No visor length up to 200 mm puts it in view, because the visor flares with the view
- **PASS** C4: timing-light fibre end not seen by any other camera: no other camera's view (widened by the blob size) has a clear line to it
- **PASS** C4: fibre channel starts inside the lid cut-out: its back end is 6.5 mm inside the cut-out's edge
- **FAIL** C5: timing-light fibre end in the picture, in the top tenth: predicted at column -351, row -1321 of a 3840 x 2160 picture (rows counted from the top; pupil 15 mm behind the lens front, ASSUMED); OUTSIDE the picture: the visor lip is outside the view by design. No visor length up to 200 mm puts it in view, because the visor flares with the view
- **PASS** C5: timing-light fibre end not seen by any other camera: no other camera's view (widened by the blob size) has a clear line to it
- **PASS** C5: fibre channel starts inside the lid cut-out: its back end is 45.0 mm inside the cut-out's edge
- **FAIL** C5: every ray of the view passes through the grating's clear opening: the view needs a 42.3 mm circle at the grating (light may fill the whole lens front (the entrance pupil position is not known; this is the safe, larger answer)); the 25 mm square, 3 mm thick grating gives a 22.0 mm clear circle (1.5 mm in from each edge, and the grating may be turned to any angle). TOO SMALL by 20.3 mm: a 45.3 mm square (or 45.3 mm round) grating would be needed
- The bolt for the tray pillar at x -80, z 86 moved 1.0 mm to x -80.0, z 87.0 (head or tool access blocked at the original spot). The tray's pillar must move with it.
- The bolt for the tray pillar at x 80, z 86 moved 1.0 mm to x 80.0, z 87.0 (head or tool access blocked at the original spot). The tray's pillar must move with it.

All sizes marked as placeholders in the README ("To measure on the real part") feed these numbers; re-run with measured values before ordering anything.
