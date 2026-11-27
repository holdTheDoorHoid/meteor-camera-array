# Nose revision 4: what was built and what it found

2026-11-26. Made with `skyplan nose --rev4` (every number and check is in
`nose.md`). Revision 4 is revision 3 plus answers to the two problems it left
open (`docs/interfaces.md` 10.2 and 10.3). The comparisons the owner can decide
from are in `OPTIONS-spectral-camera.md` and `OPTIONS-timing-light.md`; this
file says what changed in the part and what was checked. Nothing here has been
made, fitted or looked at through a real lens.

Words used: **entrance pupil** = the opening the light appears to pass through,
seen from in front of the lens; its **depth** is how far behind the lens's
front it appears (not known for any of the lenses); **glow** = the timing light
as the camera sees it, a soft evenly lit disc; **PLACEHOLDER** = a value typed
in because the real one has not been measured; **ASSUMPTION** / **ESTIMATE** =
a value chosen because the real one is unknown.

## Result in one paragraph

**Every check passes** (83 of 83; revision 3 had 6 failures), so the tool no
longer exits with an error. The two answers: **(1)** the spectral camera C5
gets the small screw-in Commonlands CIL059 (5.9 mm f/1.7) and keeps the 25 mm,
600 lines/mm grating already found; the grating now covers every ray of its
view (17.0 mm needed, 22.0 mm available), at 0.46 nm per pixel, for roughly
$189 in parts. **(2)** the timing light comes from a small separate **tip
piece** on the end of each visor, with a clear acrylic light pipe that carries
the light 21.8 mm inwards and shines it back at the lens; at the assumed 15 mm
pupil depth the glow is 554 px across, centred on row 65, and costs 4.1% of
each main camera's picture. Its reach depends on the unknown pupil depth, which
one bench photograph settles. **The lid pattern does not change.**

## What changed in the part

| | Revision 3 | Revision 4 |
|---|---|---|
| C5 lens | CIL521 8.5 mm f/1.5, C-mount | CIL059 5.9 mm f/1.7, **M12 x 0.5 thread** in C5's datum wall (the board's own lens-holder thread), focused by turning it and locking it with a nut |
| C5 window, pod | 55 mm glass, M57 ring, 63 mm pod | 50 mm glass, M52 ring, 58 mm pod (same as C1-C4) |
| C5 grating seat | carrier 47.2 mm, M48 x 0.5 lock ring, 8.1 mm lens-to-window gap | carrier for the same 25 mm grating, **M40 x 0.5** lock ring, window 8.1 mm in front of the lens |
| C5 heater seat | 10 mm strip, 9.1 mm behind the glass | **4.5 mm strip** (no room for 10 mm behind the shoulder with this short lens), 9.1 mm behind the glass, wire passage beside the board pocket |
| Visor ends | fibre channel opens at the lip | plus a **pad (13 x 8 mm) with two M2 tapped holes, 6 mm deep** on each of C1-C5 for the tip piece |
| Separate parts | grating carrier, lock ring | plus five **tip pieces** (black holder arm 4.1 x 4 mm, acrylic light pipe 2.5 mm square with two 45-degree faces) |
| Plate, cut-out, bolts | 196 x 250 mm, 143 x 199 mm, 14 x M5 | **unchanged** (`nose-lid.csv` and `nose-lid.svg` are identical to revision 3's) |
| Volume (skyplan's grid) | 707 cm3, 1.9 kg aluminium | 670 cm3, 1.8 kg aluminium |
| Lenses and boards | 598 g | 500 g (the CIL059 is 10.5 g against 110 g) |

C5 stays where it was (z = −86 mm): its position is set by its board clearing
the boards of C3 and C4 behind the plate, not by its pod.

## What was checked

All the revision 3 checks, plus: C5's view through the grating with light
filling the whole (placeholder) front of the CIL059; each timing light in the
top tenth of its own picture; no camera sees another's light or has its view
blocked by another's tip piece (ray checks, all five cameras); the rectangle
to mask at most 5% of the picture and in its top 30%; the glow at least 100 px
wide on the top 8 rows (the strip the timing analyser measures); at least
1.5 mm of material round the new screw holes; the tip pieces clear of the
nose. The study of candidates A, B and C (`OPTIONS-timing-light.md`) is in
the report too.

## OpenSCAD export and pictures

`nose.stl` was exported with OpenSCAD 2021.01 (22 min 46 s, longer than
revision 3's 8 min 44 s partly because the test suite was running at the same
time). The log has no WARNING or ERROR lines and reports "Simple: yes".
`skyplan stl-info` finds **one closed solid**: 36,558 triangles, 673.0 cm3
(skyplan's own grid estimate: 670 cm3), no open edges, one piece. Details in
`nose.check.txt` and `nose.openscad.log`. After the export one comment in
`nose.scad` was corrected (C5's lens-thread note said C-mount; it now says
M12 x 0.5); the file was regenerated and every non-comment line is identical
to the one exported.

Pictures (each one looked at): `nose-front.png` (the five new pads with their
two small holes show at the visor ends), `nose-back.png`, `nose-assembly.png`
(the grey tip-piece arms reach in across the top outer corner of C1-C4's
windows and down from the top of C5's), `nose-section-C1-fibre.png` and
`nose-section-C5.png` (whole-model cuts, busy because the parts of the
neighbouring cameras are drawn uncut), and closer cuts:
`nose-cut-C1-fibre-assembly.png` (the gold fibre runs straight along the top
of C1's pod to the visor end, where the grey tip piece hangs down into the
view; C3's fibre and tip are seen below), `nose-cut-C1-fibre-nose.png` (the
nose alone: the channel along the top and the pad at the visor end),
`nose-cut-C5-assembly.png` (C5's short pod: window, retaining ring, the grey
grating carrier and lock ring, the red 4.5 mm heater strip, the small orange
CIL059, the green board; C5's own tip piece is partly hidden behind C3's
window ring in this view) and `nose-cut-C5-nose.png` (the M12 bore in the
datum wall and the heater-wire passage along the bottom). The light pipe
(cyan) is inside its holder and does not show at this scale.

## What remains unverified

- The entrance pupil depth of the CIL521 (15 mm ASSUMED) and of the CIL059
  (3 mm ASSUMED). It sets the tip piece's reach (16.8 to 25.1 mm over 30 to
  5 mm) and decides whether the 8.5 mm lens could have kept the 25 mm grating
  (only if 8 mm or less).
- Every CIL059 dimension except thread, focal length, f-number and mass
  (PLACEHOLDERS), its focus position at the C-mount board position, and its
  sharpness in the IMX678's corners (image circle 9.0 mm against an 8.81 mm
  diagonal).
- That an acrylic periscope pipe this small carries enough light, and how its
  frosted exit face behaves with dew and frost; the light pipe and holder are
  drawn, not designed for manufacture.
- The brightness estimates in `spectral.md` (grating efficiency, share of light
  in a line, the main cameras' meteor limit).
- Whether a 4.5 mm heater strip, 9 mm behind C5's glass, keeps it clear of
  dew. No heater part has been found for any window.
- Everything listed as unverified in revision 3 (lid, bolts, heaters, deep
  fibre channels) still is.

## Problems found in the documents (not edited)

- `interfaces.md` 9.5: the tip piece needs 22 mm of reach at a 15 mm pupil
  depth (17 to 25 mm over 30 to 5 mm), and a pad with two screw holes on the
  visor end; say that the reach is set from a bench photograph.
- `interfaces.md` 4 and 9.5: the spectral camera's timing light appears twice
  through its grating (direct glow and first-order copy, about 980 px apart);
  both must be masked.
- `interfaces.md` 10.3 / `four-camera-unit-spec.md` E: the recommendation
  returns to the specification's own 6 mm lens; the shopping list's grating line
  ("Do not order yet") and its 55 mm C5 window line no longer apply if the owner
  agrees, and the CIL059 must be the NIR (no infrared-cut filter) version.
