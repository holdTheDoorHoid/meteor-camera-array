# Camera layout

- Sensor: Sony IMX678: 3840 x 2160 pixels of 2 micrometres (7.68 x 4.32 mm)
- Lens set: 2 x 8 mm f/1.6 + 2 x 16 mm f/1.6
- Arrangement: two-by-two block
- Overlap between neighbours: 3.00 degrees, met exactly at the middle of each shared edge
- Offsets are applied like a pan-and-tilt head: turn right by the first number, then tilt up by the second. Negative means left or down. Looking out from behind: C1 upper left, C2 upper right, C3 lower left, C4 lower right.

## Each camera

| Camera | Lens | Turn right (deg) | Tilt up (deg) | Flat-arithmetic offsets (deg) | Field across x up (diagonal), deg | Sharpness, arcmin per pixel: centre / average / corner | Opening (mm) | Starlight vs GMN lens | Readout index |
|---|---|---|---|---|---|---|---|---|---|
| C1 | 8 mm f/1.6 | -24.32 | 6.19 | -24.1, 6.2 | 51.3 x 30.2 (57.7) | 0.86 / 0.80 / 0.66 | 5.00 | 1.41x | 12.6 (correction needed even for 5% speed accuracy) |
| C2 | 8 mm f/1.6 | 24.32 | 6.19 | 24.1, 6.2 | 51.3 x 30.2 (57.7) | 0.86 / 0.80 / 0.66 | 5.00 | 1.41x | 12.6 (correction needed even for 5% speed accuracy) |
| C3 | 16 mm f/1.6 | -12.37 | -13.61 | -12.0, -13.6 | 27.0 x 15.4 (30.8) | 0.43 / 0.42 / 0.40 | 10.00 | 5.64x | 6.4 (correction needed even for 5% speed accuracy) |
| C4 | 16 mm f/1.6 | 12.37 | -13.61 | 12.0, -13.6 | 27.0 x 15.4 (30.8) | 0.43 / 0.42 / 0.40 | 10.00 | 5.64x | 6.4 (correction needed even for 5% speed accuracy) |

Sharpness "corner" is along the line to the image centre; a distortion-free lens packs more pixels per degree towards the corners. Starlight is the light from a star gathered by the lens compared with the standard GMN lens (4 mm at f/0.95), by opening area. Readout index = vertical field x 25 frames per second / 60; Kukic et al. (2018) give 19, 49 and 99 as the points below which row-by-row readout must be corrected for 5, 2 and 1 percent speed accuracy.

## Overlap between neighbours

| Pair | Angle between centre lines (deg) | Overlap at the middle of the shared edge (deg) | At the two ends of the shared edge (deg) | Note |
|---|---|---|---|---|
| C1-C2 | 48.34 | 3.00 | 4.01 and 1.61 | less at the corners than at the middle (by 1.39) |
| C1-C3 | 23.08 | 3.40 | 2.31 and 3.16 | less at the corners than at the middle (by 1.09) |
| C2-C4 | 23.08 | 3.40 | 3.16 and 2.31 | less at the corners than at the middle (by 1.09) |
| C3-C4 | 24.03 | 3.00 | 2.15 and 3.65 | less at the corners than at the middle (by 0.85) |

Why the overlap is less at the corners: the facing edges of two views are great circles that converge, like lines of longitude, so the shared strip narrows towards its ends. For side-by-side cameras that are also tilted up or down, the strip is a wedge: turning a camera and then tilting it leans its upright edges (the keystone effect of a pan-and-tilt mount), so the shared strip is wider at its outer end and narrower towards the unit's centre line. Rolling each camera slightly about its own centre line would even this out; this tool does not apply any roll.

## The whole unit

- Along the unit's centre lines: 99.7 degrees across (49.8 left, 49.8 right) by 40.4 degrees up and down (19.6 up, 20.8 down)
- Out to the farthest corners: 101.5 degrees across (turn -50.8 to 50.8) by 42.6 degrees up and down (tilt -21.3 to 21.3)
- Flat-arithmetic estimate (angles simply added): 99.6 x 42.6 degrees
- Difference, proper spherical minus flat: +0.1 across and -2.2 up-down along the centre lines; +2.0 and +0.0 to the farthest corners
- Sky covered: 1.073 steradians = 3522 square degrees = 8.5% of the whole sky = 17.1% of a hemisphere (overlaps counted once)
- No uncovered gaps inside the combined view

## Why the spherical numbers differ from flat arithmetic

Flat arithmetic adds angles as if the sky were a flat sheet. On the sky, three things change. (1) Cameras tilted up or down sit closer together side to side than their turn angles suggest, so to keep the chosen overlap the turns must be larger than flat arithmetic says. (2) The top and bottom edges of each camera's view bow towards the view's own centre line at their ends, so a block is shorter along its vertical centre line than its tilts suggest. (3) The outer corners of tilted views reach further out than the edge centres, so the block is wider at its corners. Cameras in one column share the same left-right axis here, so the tilts between rows are exactly the flat values; their shared strip still narrows towards its ends, because the two facing edges are great circles that meet on that axis.

## Lens note

Lenses are treated as ideal (no distortion). Cheap lenses often come out a little wider than this. The fast Sunex lenses on the shopping list (DSL350A, DSL457N) are strongly distorted and squeeze about 120 degrees onto the sensor, so their real fields are much wider than these figures and four of them would overlap far more.
