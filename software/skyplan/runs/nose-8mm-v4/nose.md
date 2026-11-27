# Front piece (nose)

- Lens set: 4 x 8.5 mm f/1.5 in a two-by-two block
- Overlap between neighbours: 6 degrees at the middle of each shared edge
- Lens body: Commonlands CIL521 (8.5 mm f/1.5)
- Spectral camera's own lens: Commonlands CIL059 (5.9 mm f/1.7, M12 screw-in; body sizes PLACEHOLDERS)
- Window: 50 mm round glass, 3 mm thick, on an O-ring, held by an M52 x 0.75 retaining ring
- Plate: 196 mm wide x 250 mm tall x 8 mm thick; pods and visors stand out 89 mm in front of it
- Needed behind the plate (boards, shrouds and 30 mm cable room per board): 139 wide x 195 tall x 56 deep (mm), measured from the plate's back face
- Spacing of the camera centre lines at the datum faces: 83 mm across, 63 mm up-down
- Nose volume 670 cm3: about 1810 g in aluminium (2.70 g/cm3), 851 g as solid printed PETG (1.27 g/cm3; less at partial infill). Lenses and boards add 500 g
- Thinnest wall between different cameras or ports: 3.0 mm (S1 and L1)

## Cameras and ports

| Name | What | Turn right (deg) | Tilt up (deg) | Datum centre x, z (mm) | Pod diameter (mm) | View needs at the window's outer face (mm) | Opening under the window (mm) |
|---|---|---|---|---|---|---|---|
| C1 | main camera | -21.82 | 11.26 | -41.5, 31.5 | 58.0 | 43.1 | 41.0 |
| C2 | main camera | 21.82 | 11.26 | 41.5, 31.5 | 58.0 | 43.1 | 41.0 |
| C3 | main camera | -21.82 | -11.26 | -41.5, -31.5 | 58.0 | 43.1 | 41.0 |
| C4 | main camera | 21.82 | -11.26 | 41.5, -31.5 | 58.0 | 43.1 | 41.0 |
| C5 | spectral camera (same board, its own small lens; grating in front of the lens) | 0.00 | 0.00 | 0.0, -86.0 | 58.0 | 27.6 | 40.2 |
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
| C1 | -65.0, -8.0, 58.5 | -87.8, 48.9, 70.7 | 62 | 960, 65 | 960, 65 | 554 | yes, top tenth | no | none up to 200 mm |
| C2 | 65.0, -8.0, 58.5 | 87.8, 48.9, 70.7 | 62 | 2880, 65 | 2880, 65 | 554 | yes, top tenth | no | none up to 200 mm |
| C3 | -65.0, -8.0, -5.0 | -91.6, 58.4, -19.3 | 73 | 960, 65 | 960, 65 | 554 | yes, top tenth | no | none up to 200 mm |
| C4 | 65.0, -8.0, -5.0 | 91.6, 58.4, -19.3 | 73 | 2880, 65 | 2880, 65 | 554 | yes, top tenth | no | none up to 200 mm |
| C5 | -0.0, -8.0, -45.1 | -0.0, 40.6, -45.1 | 49 | 1920, 65 | 1920, 65 | 272 | yes, top tenth | no | none up to 200 mm |

Formulas (thin lens focused at infinity, no distortion):

- Position: column = width/2 + f x (sideways offset / distance) / pixel size, row = height/2 - f x (upward offset / distance) / pixel size, with offsets and distance measured from the entrance pupil's centre along the camera's own axes; f = focal length.
- Blob: an out-of-focus point makes a disc of diameter f x A / s on the sensor, where A = f / N is the entrance pupil's diameter (N the f-number) and s the distance from the pupil to the fibre end along the axis. (A point at distance s focuses f^2 / (s - f) behind the sensor; the light cone of width A is cut by the sensor at that fraction of its length.) Divide by the pixel size for pixels.
- How much the answer depends on the pupil depth (C1): 0 mm: column 455, row -470; 5 mm: column 673, row -238; 15 mm: column 960, row 65; 25 mm: column 1139, row 255; 35 mm: column 1262, row 385.

The channel is 62 mm long and 2.4 mm across, about 26 times as long as it is wide: a deep-hole job (peck drilling, or drilling from both ends). The last 7.9 mm before the lip has less than 1.5 mm of wall towards the inside of the visor, where it opens out as planned.

## Window heater seats

A seat 0.6 mm deep (strip 0.5 mm thick plus 0.1 mm) and 10.2 mm long (strip 10 mm wide plus 0.2 mm) round the inside of each pod or port, just behind the window, so a flexible strip heater lies flush with the bore. A 3 mm wire passage runs from the seat, straight back along the camera's axis at its 6 o'clock side, beside the board pocket, to the back of the pod (inside the box): the wires never cross the seal. No heater part has been chosen; the strip lengths below are what to look for.

| Window | Bore at the seat (mm) | Seat diameter (mm) | Seat from the glass (mm) | Strip length (mm) | Strip width (mm) |
|---|---|---|---|---|---|
| C1 | 41.0 | 42.2 | 2.6 | 131 | 10 |
| C2 | 41.0 | 42.2 | 2.6 | 131 | 10 |
| C3 | 41.0 | 42.2 | 2.6 | 131 | 10 |
| C4 | 41.0 | 42.2 | 2.6 | 131 | 10 |
| C5 | 18.0 | 19.2 | 9.1 | 59 | 4.5 (narrower: no room for more) |
| F1 | 32.0 | 33.2 | 1.5 | 103 | 10 |
| L1 | 12.0 | 13.2 | 1.5 | 40 | 10 |

Total strip length 725 mm for 7 windows (strip length = circumference at the middle of the strip's thickness, ends meeting). At the 1 W per window of `head-electronics.md` 8.1 that is about 0.8 W per 100 mm of strip for the camera windows.

"From the glass" is from the front of the seat to the glass's inner face. For the main cameras that is the O-ring groove depth plus the small-wall rule; the heater sits round the front of the lens, and heat reaches the glass through the aluminium pod and the ledge the glass sits on.
C5's seat is further back, behind the grating's shoulder, because the grating carrier and its lock ring take the space just behind that window.

## Grating seat at C5

Grating: 25 mm square, 3 mm thick (600 lines per mm), held in a round **carrier ring** so it can be turned to any angle about the lens axis and then clamped. The other cameras do not change.

Along the camera's axis, from the datum face (where the lens flange seats):

- Lens front: 6.0
- Shoulder the carrier sits on: 6.5 (0.5 mm in front of the lens)
- Carrier lip under the grating: 6.5 to 7.5, round opening 22.0 mm (the grating's clear opening)
- Grating: 7.5 to 10.5, in a pocket in the carrier
- Carrier front face: 10.6; carrier 39.2 mm across
- Lock ring (a thin threaded ring with two spanner slots): 10.6 to 13.1, M40 x 0.5 thread in the pod, opening 36.0 mm
- Window inner face: 14.1. The lens-to-window gap is 8.1 mm (the other cameras: 2 mm).

Assembly: with the window out, screw in and lock the lens; drop the grating into the carrier (a square grating fits its pocket four ways) and hold it with four small dabs of neutral-cure silicone at its corners; slide the carrier in onto the shoulder; turn it to the chosen angle (pins in two small holes in its face, or a mark on its rim); hold it there with a pin spanner and tighten the lock ring against it; then fit the window. Nothing passes through the pod wall, so the grating seat adds no leak path.

**Does the view pass through the grating?** Assumed clear opening: 1.5 mm in from each edge, so a 22.0 mm circle (the circle matters, not the square, because the grating can be turned to any angle). The rays of the view (the same rays as the view check) need a 17.0 mm circle at the grating's front face, 12.3 mm at the carrier lip and 21.1 mm at the lock ring, assuming light may fill the whole lens front (the entrance pupil position is not known; this is the safe, larger answer).

It fits.

**Sanity figure, first-order image of a 589 nm line** (sodium) for light along the axis: sin(angle) = lines per mm x wavelength = 600 x 0.000589 = 0.3534, so the first-order image is 20.70 degrees from the direct image. On the sensor that is f x tan(angle) / pixel size = 1114 pixels (ideal lens, no distortion; a real wide lens will differ). That fits inside the 3840-pixel width only if the grating's lines run up-down (spreading the colours across the long side), and only when the meteor's direct image is within about 2726 pixels of the edge the spectrum points away from.

**The whole visible spectrum** (5.9 mm f/1.7 lens, from `skyplan spectral`; the same ideal-lens arithmetic, along the picture's middle row): with the direct image at the centre, 400 nm lands 729 px and 800 nm 1614 px from it. The meteor's direct image can be anywhere in columns 0 to 2113 (55% of the picture's width) and still have the whole 400-800 nm first order in the picture, spread over about 885 px at 0.46 nm per pixel (at 589 nm). Rough brightness (ESTIMATE, see `skyplan spectral --help`): the brightest line is about 3.7 magnitudes fainter per pixel than the same meteor in a main camera, so a meteor of about magnitude -0.7 or brighter for that line, and magnitude -2.0 or brighter for a usable spectrum.

## Timing-light tip pieces (revision 4)

The fibre channels stay as in revision 3: straight, from inside the box to the end of each visor, sealed with adhesive at the outer end. A small separate **tip piece** is screwed to a pad on the end of each visor with two M2 screws. Inside it a clear acrylic (PMMA) **light pipe**, 2.5 mm square, with two polished 45-degree faces (a periscope: light reflects off the inside of each face) takes the light from the fibre's end, carries it inwards along an arm and sends it back towards the lens. The pipe's exit face (frosted, facing the lens) is the light the camera sees. The fibre is never bent at the nose. The holder arm is 4.1 mm wide and 4 mm thick along the camera axis and stops 0.5 mm past the pipe; make it black (anodised aluminium, or black printed plastic for trials). It is outside the seal and adds no leak path. The arm is placed so the light is on the line from the entrance pupil to the aim point, at the plane of the visor's end.

| Camera | Pupil depth used (mm) | Arm reaches in (mm) | Light from the axis (mm) | Glow centre (column, row) | Glow across (px) | Glow width on rows 0-8 (px) | Rectangle to mask | Share of the picture | Dimmed more than 2% (flat-field corrects it) | Seen by another camera? |
|---|---|---|---|---|---|---|---|---|---|---|
| C1 | 15 (ASSUMED) | 21.8 | 14.3 | 960, 65 | 554 | 540 | columns 448-1280, rows 0-408 | 4.1% | columns 256-1536, rows 0-648 | no |
| C2 | 15 (ASSUMED) | 21.8 | 14.3 | 2880, 65 | 554 | 540 | columns 2560-3392, rows 0-408 | 4.1% | columns 2304-3584, rows 0-648 | no |
| C3 | 15 (ASSUMED) | 21.8 | 14.3 | 960, 65 | 554 | 540 | columns 448-1280, rows 0-408 | 4.1% | columns 256-1536, rows 0-648 | no |
| C4 | 15 (ASSUMED) | 21.8 | 14.3 | 2880, 65 | 554 | 540 | columns 2560-3392, rows 0-408 | 4.1% | columns 2304-3584, rows 0-648 | no |
| C5 | 3 (ASSUMED) | 27.9 | 12.9 | 1920, 65 | 272 | 244 | columns 1696-2144, rows 0-336 | 1.8% + 0.7% for the grating's copy | columns 1632-2208, rows 0-408 | no |

The rectangle to mask is the glow's part of the picture plus whatever the arm dims by more than 25% (counted as lost sky). Right round the glow the arm blocks the light completely; further out it dims a wider area slightly (by more than 2% inside the rectangle in the next-to-last column, and by less beyond it). That slight dimming is steady vignetting, which GMN's flat field corrects: it costs a little sensitivity there, not sky.

C5's light passes through the grating, so its picture shows the glow twice: the direct glow (only the grating's zero-order share of the light, perhaps a tenth: ESTIMATE) and a brighter first-order copy about 979 px to the side along the spectrum (for a green 525 nm light, ASSUMED colour). Mask both; the timing analyser can use either. Set this light's brightness on the copy the analyser uses.

**The pupil depth is not known**, and it moves the glow. With the arm as drawn:

| Camera | Pupil depth (mm) | Glow centre (column, row) | Glow across (px) | Glow in the picture | Glow width on rows 0-8 (px) | Rectangle to mask | Arm reach that would put the centre back on the aim row (mm) |
|---|---|---|---|---|---|---|---|
| C1 | 5 | 673, -238 | 719 | 0.5% of the picture | 531 | 2.0% | 25.1 |
| C1 | 15 | 960, 65 | 554 | 1.9% of the picture | 540 | 4.1% | 21.8 |
| C1 | 30 | 1206, 325 | 412 | 1.6% of the picture | 0 | 5.8% | 16.8 |
| C2 | 5 | 3167, -238 | 719 | 0.5% of the picture | 531 | 2.0% | 25.1 |
| C2 | 15 | 2880, 65 | 554 | 1.9% of the picture | 540 | 4.1% | 21.8 |
| C2 | 30 | 2634, 325 | 412 | 1.6% of the picture | 0 | 5.8% | 16.8 |
| C3 | 5 | 673, -238 | 719 | 0.5% of the picture | 531 | 2.0% | 25.1 |
| C3 | 15 | 960, 65 | 554 | 1.9% of the picture | 540 | 4.1% | 21.8 |
| C3 | 30 | 1206, 325 | 412 | 1.6% of the picture | 0 | 5.8% | 16.8 |
| C4 | 5 | 3167, -238 | 719 | 0.5% of the picture | 531 | 2.0% | 25.1 |
| C4 | 15 | 2880, 65 | 554 | 1.9% of the picture | 540 | 4.1% | 21.8 |
| C4 | 30 | 2634, 325 | 412 | 1.6% of the picture | 0 | 5.8% | 16.8 |
| C5 | 5 | 1920, 116 | 259 | 0.6% of the picture | 129 | 2.1% | 27.3 |
| C5 | 15 | 1920, 310 | 206 | 0.4% of the picture | 0 | 1.9% | 23.8 |
| C5 | 30 | 1920, 489 | 158 | 0.2% of the picture | 0 | 1.9% | 18.7 |

So the arm's reach has to follow the real pupil depth: measure it on one lens (all four main lenses are the same) and re-run with `--pupil-depth`; the nose itself does not change, only the separate tip piece. A tip piece with a slot instead of two holes would let the reach be set by eye from a bench photograph.

## Timing light: the three candidates compared on C1 (interfaces.md 10.2)

Each light is put on the line from the entrance pupil to the aim point at the pupil depth used above, at its own distance in front of the lens; then the glow is worked out for pupil depths of 5, 15 and 30 mm. "Mask" is the rectangle to take out of GMN's detection (glow plus anything dimmed more than 25%). B and C are not drawn in the nose; their parts are modelled only for these numbers (B: a bare 2.2 mm fibre lying across the gap; C: the same arm as A on a strut that follows the visor's flare forwards).

| Candidate | Where | Light in front of the lens front (mm) | Pupil 5 mm: glow centre, across, mask, strip width | Pupil 15 mm | Pupil 30 mm | Seen by another camera? | Blocks another camera's view? |
|---|---|---|---|---|---|---|---|
| A | tip piece at the visor lip (as drawn) | 28.5 | column 673, row -238, 719 px, mask 2.0%, strip 531 px | column 960, row 65, 554 px, mask 4.1%, strip 540 px | column 1206, row 325, 412 px, mask 5.8%, strip 0 px | no | no |
| B | inside the seal, at the window's inner face | 0.7 | column -724, row -1716, 4225 px, mask 1.6%, strip 502 px | column 960, row 65, 1534 px, mask 17.3%, strip 1529 px | column 1429, row 561, 784 px, mask 16.1%, strip 0 px | no | no |
| C40 | arm 40 mm beyond the visor lip | 68.5 | column 829, row -73, 328 px, mask 0.7%, strip 289 px | column 960, row 65, 288 px, mask 1.3%, strip 262 px | column 1106, row 219, 245 px, mask 2.4%, strip 0 px | no | no |
| C80 | arm 80 mm beyond the visor lip | 108.5 | column 875, row -25, 212 px, mask 0.4%, strip 204 px | column 960, row 65, 195 px, mask 0.8%, strip 152 px | column 1064, row 175, 174 px, mask 1.2%, strip 0 px | no | no |

- A: arm reaches 21.8 mm inwards from the fibre channel.
- B: the fibre would lie across the gap between lens and window, from the bore wall (20.5 mm from the axis) to 5.2 mm from the axis, and turn 90 degrees towards the lens there.
- B: does not fit as drawn: the lens-to-window gap is 2.0 mm, a 2.2 mm fibre needs at least 3.2 mm.
- C40: arm 60 mm long from the pod face, reaching 32.5 mm inwards at its end.
- C80: arm 100 mm long from the pod face, reaching 41.8 mm inwards at its end.

Formula: glow across = f x A / s pixels-worth on the sensor, with A = f / N the entrance pupil's diameter and s the light's distance in front of the pupil. The pupil depth changes s, and s changes the glow's size and where it lands. The nearer the light is to the lens, the larger the glow and the more the unknown pupil depth moves it. Rows above are counted from the top; a negative row means the centre is above the picture. Slight dimming (over 2%) is not counted as lost.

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
- **PASS** C5: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 4.8 mm clear of the parts beside the sensor (this lens has no flange: it is focused by turning it in its M12 thread and locking it with a nut; the board sits where the other boards sit)
- **PASS** C5: window opening: the view (plus margins) needs 27.6 mm at the window's outer face; the opening in the ledge under the glass is 40.2 mm, ledge 4.9 mm, retaining ring 9.4 mm thick at its thinnest
- **PASS** C1: material round the heater seat and its wire passage: thinnest 1.50 mm (heater seat to its own O-ring groove in the ledge under the glass), required 1.5 mm; sampled every 0.5 mm
- **PASS** C1: material round the fibre channel: thinnest 1.50 mm (fibre channel to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C1: material round the tip piece's screw holes: thinnest 1.60 mm (tip-piece screw hole to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C2: material round the heater seat and its wire passage: thinnest 1.50 mm (heater seat to its own O-ring groove in the ledge under the glass), required 1.5 mm; sampled every 0.5 mm
- **PASS** C2: material round the fibre channel: thinnest 1.50 mm (fibre channel to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C2: material round the tip piece's screw holes: thinnest 1.60 mm (tip-piece screw hole to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C3: material round the heater seat and its wire passage: thinnest 1.50 mm (heater seat to its own O-ring groove in the ledge under the glass), required 1.5 mm; sampled every 0.5 mm
- **PASS** C3: material round the fibre channel: thinnest 1.50 mm (fibre channel to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C3: material round the tip piece's screw holes: thinnest 1.60 mm (tip-piece screw hole to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C4: material round the heater seat and its wire passage: thinnest 1.50 mm (heater seat to its own O-ring groove in the ledge under the glass), required 1.5 mm; sampled every 0.5 mm
- **PASS** C4: material round the fibre channel: thinnest 1.50 mm (fibre channel to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C4: material round the tip piece's screw holes: thinnest 1.60 mm (tip-piece screw hole to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C5: material round the heater seat and its wire passage: thinnest 1.50 mm (heater seat to its own grating carrier bore, drawn at the minor diameter of its lock-ring thread; its back is the shoulder the carrier sits on. CUT M40 x 0.5 HERE from 10.1 to 13.6 mm along the axis), required 1.5 mm; sampled every 0.5 mm
- **PASS** C5: material round the fibre channel: thinnest 1.69 mm (fibre channel to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
- **PASS** C5: material round the tip piece's screw holes: thinnest 1.60 mm (tip-piece screw hole to the outside of the nose), required 1.5 mm; sampled every 0.5 mm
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
- **PASS** C5: heater wire passage ends inside the sealed box: its back end is 14.5 mm behind the plate's back face, inside the lid cut-out
- **PASS** F1: heater wire passage ends inside the sealed box: its back end is 2.0 mm behind the plate's back face, inside the lid cut-out
- **PASS** L1: heater wire passage ends inside the sealed box: its back end is 2.0 mm behind the plate's back face, inside the lid cut-out
- **PASS** C1: timing light (from the tip piece) in the picture, in the top tenth: predicted at column 960, row 65 of a 3840 x 2160 picture (rows counted from the top; pupil 15 mm behind the lens front, ASSUMED); in the top tenth
- **PASS** C1: timing-light fibre end not seen by any other camera: no other camera's view (widened by the blob size) has a clear line to it
- **PASS** C1: fibre channel starts inside the lid cut-out: its back end is 3.0 mm inside the cut-out's edge
- **PASS** C2: timing light (from the tip piece) in the picture, in the top tenth: predicted at column 2880, row 65 of a 3840 x 2160 picture (rows counted from the top; pupil 15 mm behind the lens front, ASSUMED); in the top tenth
- **PASS** C2: timing-light fibre end not seen by any other camera: no other camera's view (widened by the blob size) has a clear line to it
- **PASS** C2: fibre channel starts inside the lid cut-out: its back end is 3.0 mm inside the cut-out's edge
- **PASS** C3: timing light (from the tip piece) in the picture, in the top tenth: predicted at column 960, row 65 of a 3840 x 2160 picture (rows counted from the top; pupil 15 mm behind the lens front, ASSUMED); in the top tenth
- **PASS** C3: timing-light fibre end not seen by any other camera: no other camera's view (widened by the blob size) has a clear line to it
- **PASS** C3: fibre channel starts inside the lid cut-out: its back end is 6.5 mm inside the cut-out's edge
- **PASS** C4: timing light (from the tip piece) in the picture, in the top tenth: predicted at column 2880, row 65 of a 3840 x 2160 picture (rows counted from the top; pupil 15 mm behind the lens front, ASSUMED); in the top tenth
- **PASS** C4: timing-light fibre end not seen by any other camera: no other camera's view (widened by the blob size) has a clear line to it
- **PASS** C4: fibre channel starts inside the lid cut-out: its back end is 6.5 mm inside the cut-out's edge
- **PASS** C5: timing light (from the tip piece) in the picture, in the top tenth: predicted at column 1920, row 65 of a 3840 x 2160 picture (rows counted from the top; pupil 3 mm behind the lens front, ASSUMED); in the top tenth
- **PASS** C5: timing-light fibre end not seen by any other camera: no other camera's view (widened by the blob size) has a clear line to it
- **PASS** C5: fibre channel starts inside the lid cut-out: its back end is 71.5 mm inside the cut-out's edge
- **PASS** C5: every ray of the view passes through the grating's clear opening: the view needs a 17.0 mm circle at the grating (light may fill the whole lens front (the entrance pupil position is not known; this is the safe, larger answer)); the 25 mm square, 3 mm thick grating gives a 22.0 mm clear circle (1.5 mm in from each edge, and the grating may be turned to any angle). It fits
- **PASS** C1: timing-light tip piece costs little sky: glow 554 px across, centred at column 960, row 65 (pupil 15 mm behind the lens front, ASSUMED); the rectangle to mask (the glow plus everything the tip piece dims) is columns 448-1280, rows 0-408: 4.1% of the picture (allowed 5%), all in the top 19% of it
- **PASS** C1: timing-light glow wide enough for the analyser's strip: the glow is 540 px wide across rows 0 to 8 (the strip the timing analyser measures). At least 100 px is asked here; timelight's example is 400 x 8, and its precision falls with the square root of the strip's area (540 px: about 0.9 times the noise of 400 px)
- **PASS** C2: timing-light tip piece costs little sky: glow 554 px across, centred at column 2880, row 65 (pupil 15 mm behind the lens front, ASSUMED); the rectangle to mask (the glow plus everything the tip piece dims) is columns 2560-3392, rows 0-408: 4.1% of the picture (allowed 5%), all in the top 19% of it
- **PASS** C2: timing-light glow wide enough for the analyser's strip: the glow is 540 px wide across rows 0 to 8 (the strip the timing analyser measures). At least 100 px is asked here; timelight's example is 400 x 8, and its precision falls with the square root of the strip's area (540 px: about 0.9 times the noise of 400 px)
- **PASS** C3: timing-light tip piece costs little sky: glow 554 px across, centred at column 960, row 65 (pupil 15 mm behind the lens front, ASSUMED); the rectangle to mask (the glow plus everything the tip piece dims) is columns 448-1280, rows 0-408: 4.1% of the picture (allowed 5%), all in the top 19% of it
- **PASS** C3: timing-light glow wide enough for the analyser's strip: the glow is 540 px wide across rows 0 to 8 (the strip the timing analyser measures). At least 100 px is asked here; timelight's example is 400 x 8, and its precision falls with the square root of the strip's area (540 px: about 0.9 times the noise of 400 px)
- **PASS** C4: timing-light tip piece costs little sky: glow 554 px across, centred at column 2880, row 65 (pupil 15 mm behind the lens front, ASSUMED); the rectangle to mask (the glow plus everything the tip piece dims) is columns 2560-3392, rows 0-408: 4.1% of the picture (allowed 5%), all in the top 19% of it
- **PASS** C4: timing-light glow wide enough for the analyser's strip: the glow is 540 px wide across rows 0 to 8 (the strip the timing analyser measures). At least 100 px is asked here; timelight's example is 400 x 8, and its precision falls with the square root of the strip's area (540 px: about 0.9 times the noise of 400 px)
- **PASS** C5: timing-light tip piece costs little sky: glow 272 px across, centred at column 1920, row 65 (pupil 3 mm behind the lens front, ASSUMED); the rectangle to mask (the glow plus everything the tip piece dims) is columns 1696-2144, rows 0-336: 1.8% of the picture (allowed 5%), all in the top 16% of it. Through the grating the light also makes a first-order copy of the glow about 979 px to the side (green light, 525 nm, ASSUMED); masking it too costs 0.7% more, 2.5% in all
- **PASS** C5: timing-light glow wide enough for the analyser's strip: the glow is 244 px wide across rows 0 to 8 (the strip the timing analyser measures). At least 100 px is asked here; timelight's example is 400 x 8, and its precision falls with the square root of the strip's area (244 px: about 1.3 times the noise of 400 px)
- The bolt for the tray pillar at x -80, z 86 moved 1.0 mm to x -80.0, z 87.0 (head or tool access blocked at the original spot). The tray's pillar must move with it.
- The bolt for the tray pillar at x 80, z 86 moved 1.0 mm to x 80.0, z 87.0 (head or tool access blocked at the original spot). The tray's pillar must move with it.

All sizes marked as placeholders in the README ("To measure on the real part") feed these numbers; re-run with measured values before ordering anything.
