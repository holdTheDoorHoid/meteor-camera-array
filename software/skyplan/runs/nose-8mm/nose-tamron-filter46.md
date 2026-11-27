# Front piece (nose)

- Lens set: 4 x 8 mm f/1.4 in a two-by-two block
- Overlap between neighbours: 6 degrees at the middle of each shared edge
- Lens body: Tamron M118FM08 (8 mm f/1.4)
- Window: 46 mm screw-in filter (M46 x 0.75), flat gasket under its rim
- Plate: 177 mm wide x 192 mm tall x 8 mm thick; pods and visors stand out 75 mm in front of it
- Needed behind the plate (boards, shrouds and 30 mm cable room per board): 140 wide x 162 tall x 56 deep (mm), measured from the plate's back face
- Spacing of the camera centre lines at the datum faces: 86 mm across, 64 mm up-down
- Nose volume 543 cm3: about 1465 g in aluminium (2.70 g/cm3), 689 g as solid printed PETG (1.27 g/cm3; less at partial infill). Lenses and boards add 268 g
- Thinnest wall between different cameras or ports: 3.0 mm (F1 and S1)

## Cameras and ports

| Name | What | Turn right (deg) | Tilt up (deg) | Datum centre x, z (mm) | Pod diameter (mm) | View needs at the window's outer face (mm) | Opening under the window (mm) |
|---|---|---|---|---|---|---|---|
| C1 | main camera | -23.28 | 12.11 | -43.0, 32.0 | 55.8 | 38.3 | 43.0 |
| C2 | main camera | 23.28 | 12.11 | 43.0, 32.0 | 55.8 | 38.3 | 43.0 |
| C3 | main camera | -23.28 | -12.11 | -43.0, -32.0 | 55.8 | 38.3 | 43.0 |
| C4 | main camera | 23.28 | -12.11 | 43.0, -32.0 | 55.8 | 38.3 | 43.0 |
| C5 | spectral camera (same board, lens and window) | 0.00 | 0.00 | 0.0, -72.0 | 55.8 | 38.3 | 43.0 |
| F1 | window port, 32 mm clear | 0.00 | 0.00 | 0.0, 0.0 |  |  |  |
| L1 | window port, 12 mm clear | 0.00 | 0.00 | 0.0, -30.0 |  |  |  |
| S1 | opening, 14 mm | 0.00 | 0.00 | 0.0, 30.0 |  |  |  |

The opening under the window (the ledge, or the filter's clear aperture) is behind the glass's outer face, where the light is narrower; the ray check below is what shows the view is clear.

## One camera, along its centre line

Distances from the datum face (where the lens flange seats), forward positive.

- Back of the board pocket / circuit board back: -20.93
- Circuit board front (rests on the shims): -19.33
- Sensor surface: -17.526 (C-mount flange distance)
- Pad faces: -19.03 (0.3 mm of shims between pad and board)
- Back of the datum wall: -5.00; lens rear reaches -6.10
- Lens thread bore: 24.54 mm (minor diameter; cut 1"-32 UN-2B (C-mount))
- Lens cavity: 31.0 mm across; lock-screw relief 42.6 mm across from 3.0 to 25.0
- Lens front: 27.30; window inner face 29.30; window outer face 33.30; pod front face 33.30
- Half the diagonal field: 28.84 deg (plus 1.5 deg margin); visor 20 mm long over 200 degrees of the window

## Checks

- **PASS** Wall between different cameras and ports: thinnest 3.0 mm (between F1 and S1), required 3 mm; sampled every 0.75 mm, so good to about 0.3 mm
- **PASS** C1: full view clear: 1100 rays (corners and edges of the view plus 1.35 deg, from every part of the lens front plus 0.45 mm) all leave without touching the nose, its window frame, the visors or a neighbour
- **PASS** C2: full view clear: 1100 rays (corners and edges of the view plus 1.35 deg, from every part of the lens front plus 0.45 mm) all leave without touching the nose, its window frame, the visors or a neighbour
- **PASS** C3: full view clear: 1100 rays (corners and edges of the view plus 1.35 deg, from every part of the lens front plus 0.45 mm) all leave without touching the nose, its window frame, the visors or a neighbour
- **PASS** C4: full view clear: 1100 rays (corners and edges of the view plus 1.35 deg, from every part of the lens front plus 0.45 mm) all leave without touching the nose, its window frame, the visors or a neighbour
- **PASS** C5: full view clear: 1100 rays (corners and edges of the view plus 1.35 deg, from every part of the lens front plus 0.45 mm) all leave without touching the nose, its window frame, the visors or a neighbour
- **PASS** Lenses, lock screws, boards, cable room and windows clear of the nose: no sampled point of any of them is inside the nose
- **PASS** Boards (with their cable room) clear of each other behind the plate: smallest gap 2.1 mm (between C2 and C4), required 2 mm
- **PASS** C1: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 10.7 mm clear of the parts beside the sensor
- **PASS** C1: window opening: the view (plus margins) needs 38.3 mm at the front of the filter; the filter's clear aperture is 43.0 mm, ledge 7.1 mm
- **PASS** C2: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 10.7 mm clear of the parts beside the sensor
- **PASS** C2: window opening: the view (plus margins) needs 38.3 mm at the front of the filter; the filter's clear aperture is 43.0 mm, ledge 7.1 mm
- **PASS** C3: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 10.7 mm clear of the parts beside the sensor
- **PASS** C3: window opening: the view (plus margins) needs 38.3 mm at the front of the filter; the filter's clear aperture is 43.0 mm, ledge 7.1 mm
- **PASS** C4: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 10.7 mm clear of the parts beside the sensor
- **PASS** C4: window opening: the view (plus margins) needs 38.3 mm at the front of the filter; the filter's clear aperture is 43.0 mm, ledge 7.1 mm
- **PASS** C5: sensor at the flange distance: datum face to sensor 17.526 mm with 0.3 mm of shims under the board; lens rear is 10.7 mm clear of the parts beside the sensor
- **PASS** C5: window opening: the view (plus margins) needs 38.3 mm at the front of the filter; the filter's clear aperture is 43.0 mm, ledge 7.1 mm

All sizes marked as placeholders in the README ("To measure on the real part") feed these numbers; re-run with measured values before ordering anything.
