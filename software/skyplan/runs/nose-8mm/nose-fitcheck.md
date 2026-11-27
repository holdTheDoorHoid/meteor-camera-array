# Front piece (nose): fit-check version

- Lens set: 4 x 8.5 mm f/1.5 in a two-by-two block
- Overlap between neighbours: 6 degrees at the middle of each shared edge
- Lens body: Commonlands CIL521 (8.5 mm f/1.5)
- Window: 50 mm round glass, 3 mm thick, on an O-ring, held by an M52 x 0.75 retaining ring
- Plate: 176 mm wide x 218 mm tall x 8 mm thick; pods and visors stand out 89 mm in front of it
- Needed behind the plate (boards, shrouds and 30 mm cable room per board): 140 wide x 188 tall x 56 deep (mm), measured from the plate's back face
- Spacing of the camera centre lines at the datum faces: 83 mm across, 63 mm up-down
- Nose volume 597 cm3: about 1611 g in aluminium (2.70 g/cm3), 758 g as solid printed PETG (1.27 g/cm3; less at partial infill). Lenses and boards add 598 g
- Thinnest wall between different cameras or ports: 3.0 mm (S1 and L1)

## Cameras and ports

| Name | What | Turn right (deg) | Tilt up (deg) | Datum centre x, z (mm) | Pod diameter (mm) | View needs at the window's outer face (mm) | Opening under the window (mm) |
|---|---|---|---|---|---|---|---|
| C1 | main camera | -21.82 | 11.26 | -41.5, 31.5 | 59.4 | 43.0 | 43.0 |
| C2 | main camera | 21.82 | 11.26 | 41.5, 31.5 | 59.4 | 43.0 | 43.0 |
| C3 | main camera | -21.82 | -11.26 | -41.5, -31.5 | 59.4 | 43.0 | 43.0 |
| C4 | main camera | 21.82 | -11.26 | 41.5, -31.5 | 59.4 | 43.0 | 43.0 |
| C5 | spectral camera (same board, lens and window) | 0.00 | 0.00 | 0.0, -76.0 | 59.4 | 43.0 | 43.0 |
| F1 | window port, 32 mm clear | 0.00 | 0.00 | 0.0, 60.0 |  |  |  |
| L1 | window port, 12 mm clear | 0.00 | 0.00 | 0.0, 0.0 |  |  |  |
| S1 | opening, 14 mm | 0.00 | 0.00 | 0.0, -20.0 |  |  |  |

The opening under the window (the ledge, or the filter's clear aperture) is behind the glass's outer face, where the light is narrower; the ray check below is what shows the view is clear.

## One camera, along its centre line

Distances from the datum face (where the lens flange seats), forward positive.

- Back of the board pocket / circuit board back: -20.93
- Circuit board front (rests on the shims): -19.33
- Sensor surface: -17.526 (C-mount flange distance)
- Pad faces: -19.03 (0.3 mm of shims between pad and board)
- Back of the datum wall: -5.00; lens rear reaches -7.70
- Lens thread bore: 26.00 mm (minor diameter; cut 1"-32 UN-2B (C-mount))
- Lens cavity: 43.0 mm across; lock-screw relief 53.0 mm across from 4.0 to 29.0
- Lens front: 40.50; window inner face 42.50; window outer face 45.50; pod front face 49.00
- Half the diagonal field: 27.40 deg (plus 1.5 deg margin); visor 20 mm long over 200 degrees of the window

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
- **PASS** C1: window opening: the view (plus margins) needs 43.0 mm at the window's outer face; the opening in the ledge under the glass is 43.0 mm, ledge 3.5 mm, retaining ring 3.2 mm thick at its thinnest
- **PASS** C2: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 9.1 mm clear of the parts beside the sensor
- **PASS** C2: window opening: the view (plus margins) needs 43.0 mm at the window's outer face; the opening in the ledge under the glass is 43.0 mm, ledge 3.5 mm, retaining ring 3.2 mm thick at its thinnest
- **PASS** C3: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 9.1 mm clear of the parts beside the sensor
- **PASS** C3: window opening: the view (plus margins) needs 43.0 mm at the window's outer face; the opening in the ledge under the glass is 43.0 mm, ledge 3.5 mm, retaining ring 3.2 mm thick at its thinnest
- **PASS** C4: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 9.1 mm clear of the parts beside the sensor
- **PASS** C4: window opening: the view (plus margins) needs 43.0 mm at the window's outer face; the opening in the ledge under the glass is 43.0 mm, ledge 3.5 mm, retaining ring 3.2 mm thick at its thinnest
- **PASS** C5: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 9.1 mm clear of the parts beside the sensor
- **PASS** C5: window opening: the view (plus margins) needs 43.0 mm at the window's outer face; the opening in the ledge under the glass is 43.0 mm, ledge 3.5 mm, retaining ring 3.2 mm thick at its thinnest

All sizes marked as placeholders in the README ("To measure on the real part") feed these numbers; re-run with measured values before ordering anything.
