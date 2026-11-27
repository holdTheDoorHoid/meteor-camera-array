# Nose revision 3: what was built and what it found

2026-11-26. Made with `skyplan nose --rev3` (see `nose.md` for every number
and every check). Lens set: 4 x CIL521 8.5 mm f/1.5 in the decided two-by-two
block, 50 mm glass windows, extras `C5=camera below; F1=window:32;
L1=window:12; S1=opening:14`. Nothing here has been made, fitted, or tried
with a real lens, lid or heater.

Words used: **cut-out** = the hole milled in the box lid; **gasket land** =
the strip of flat face a gasket is squeezed on; **entrance pupil** = the
opening the light appears to pass through, seen from in front of the lens;
**PLACEHOLDER** = a value typed in because the real one has not been
measured; **ASSUMPTION** = a value chosen because the real one is unknown.

## Result in one paragraph

The lid pattern and the heater seats work on paper. The grating seat works
mechanically, but the 25 mm grating is too small for the lens unless its
entrance pupil turns out to be close to its front. The timing-light fibre
channels can be made as asked, but **as asked they cannot work**: a fibre
end at the visor lip is outside the camera's picture, by design of the
visor, for any visor length. That part of `interfaces.md` 9.5 needs
changing (suggestions below). The tool exits with "6 checks failed": the five
fibre-in-picture checks and the grating check. Everything else passes.

## 1. Lid pattern

| | |
|---|---|
| Lid | 230 x 280 mm, PLACEHOLDER (Hammond 1590Z233, long side up) |
| Plate | 195.5 x 250.4 mm, corners R32.3 (revision 2: 175 x 215, square corners) |
| Cut-out in the lid | 143.0 x 198.9 mm, corners R38.0 |
| Bolts | 14 x M5, largest gap between neighbours 71 mm |
| Pillar bolts | (+-80, -113) where asked; (+-80, 86) moved 1.0 mm up to z = 87 (straight tool access was blocked at the exact spot; what blocked it was not identified) |
| Gasket land | 10.0 mm at the tightest bolt (exactly the minimum, by construction) |
| Corner screws | the plate stays 5.5 mm clear of the 12 mm keep-outs (both PLACEHOLDERS) |

Of the 14 bolts: 4 at the tray pillars (in from the front, into the pillars),
8 from the front with a nut inside the lid, and **2 (B4 and B12, low on each long
side, beside C3 and C4) from inside the lid into a blind M5 thread in the plate**,
6.5 mm deep. A tool cannot reach those two straight from the front: the
tilted C1/C3 and C2/C4 pods and visors hang over them. Pushing them outwards
until a tool fits made the plate 233 mm wide, wider than the lid, so the
tool puts them in from behind instead. The holes in the lid are the same
either way. Every front bolt needs a bonded sealing washer under its head.

Files: `nose-lid.csv` and `nose-lid.svg`, both viewed **from outside the
lid** and measured from its lower-left corner as seen from there.

**What this shows to be wrong in the enclosure documents:**

- The plate grows from 175 x 215 to 196 x 250 mm. Gasket land plus bolt holes
  add about 25 mm to each side of the cut-out, and C5 sits 10 mm lower (its
  pod is longer and wider, see section 4).
- `enclosure-and-wiring.md` section 5 gives a 144 x 189 mm cut-out; it needs
  to be **143 x 199 mm** with R38 corners (C5 is lower).
- With the plate top still 8 mm below the lid top, the lid sits **12.7 mm
  higher on the nose** than in `head-layout.scad` (lid top at z = 114.9
  instead of 102.2). The tray pillars were kept where asked, in the nose's
  coordinates. But the tray hangs inside the lid: if it keeps its place
  relative to the pillars (z -168 to 92), its bottom edge would be about
  7 mm past the lid's inside bottom wall (z -161, taking the 4 mm wall
  thickness the layout ASSUMES). So either the tray and its pillars move up
  by at least 7 mm (about 13 mm keeps the old margins; then re-run with, for
  example, `--pillars "-80,99; 80,99; -80,-100; 80,-100"`), or the plate's
  top gap is reduced (that re-run has not been tried). The owner or the
  layout's author should choose.
- The plate is 21.6 mm above the lid's bottom edge, not 57 mm.

Possible saving not tried: a cut-out with a raised tab only round the F1
port (rectangle plus notch) would let the top bolts come down about 7 mm.

## 2. Timing-light fibre channels: the main finding

Built as asked: one straight 2.4 mm channel per camera (62 to 83 mm long),
parallel to the camera's centre line, from the plate's back face to the inner
lip of the visor, in a rib on the outside of the pod, with a 4 mm x 3 mm
adhesive counterbore at the outer end. Walls: at least 1.5 mm everywhere
except the last 7.9 mm before the lip, where the channel deliberately opens
into a groove on the inside of the visor. No other camera can see any of the
five ends.

**Predicted position in the picture** (entrance pupil ASSUMED 15 mm behind
the lens front, thin lens, pixels counted from the top-left):

| Camera | Aimed at (column, row) | Predicted (column, row) | Blob across |
|---|---|---|---|
| C1 / C3 | 960, 65 | -502, -1481 | 554 px |
| C2 / C4 | 2880, 65 | 4342, -1481 | 554 px |
| C5 | 960, 65 | -351, -1321 | 486 px |

Negative rows are above the top of the picture: the ends are about 1,500
rows above it, far more than the blob's 277-pixel radius, so not even the
blob's edge reaches in. Blob size: diameter on the sensor = f x A / s, with
A = f / N = 5.67 mm and s the distance from the pupil to the fibre end.
Changing the pupil depth from 0 to 35 mm moves C1's predicted row from -2829
to -674: still outside.

**Why, and why no visor length fixes it.** The visor is drawn to stay out of
the view: its inside flares with the view plus a margin. Its lip, and a fibre
end flush with it, is therefore outside the view, and the gap does not close
with length, because visor and view flare at nearly the same angle. The tool
tried every visor from 0 to 200 mm: none works. A straight channel cannot
reach further in either: a straight line from behind the plate to a point
inside the view has to pass through the window. To sit at the aim point the
fibre end would have to stand about 22 mm in from the visor's inner face.
Also, a channel parallel to the camera points the fibre end forwards, away
from the lens. The lens would see only light scattered from the cut end.

**Suggested change to `interfaces.md` 9.5** (not edited here): keep the
straight channel to the lip (it carries the fibre through the seal well),
but add a small separate **tip piece** at the lip: a clip or short light
pipe that carries the light about 20 mm inwards to just outside the top edge
of the view and points it back at the lens. That is the arrangement
`head-electronics.md` 4.6 recommends, with only the edge of the blob in the
picture. This needs a bench photograph with a real board and lens first.

## 3. Window heater seats

| Window | Seat (mm across) | Seat to glass (mm) | Strip length (mm) |
|---|---|---|---|
| C1-C4 | 42.2 | 2.6 | 131 each |
| C5 | 42.2 | 9.1 | 131 |
| F1 | 33.2 | 1.5 | 103 |
| L1 | 13.2 | 1.5 | 40 |

Total 798 mm of 10 mm-wide strip. Seats are 0.6 mm deep (0.5 mm strip), so
the strip lies flush. A 3 mm wire passage runs straight back from each seat,
beside the board pocket, to the inside of the box; it never crosses the
seal. Narrow passes: the seat to the O-ring groove is exactly 1.5 mm (the
rule, by construction); a ring 0.7 mm long (0.3 mm on C5) separates each seat
from the lens's lock-screw relief. C5's seat is 9 mm behind its glass
because the grating carrier takes the space just behind that window; heat
should still reach the glass through the aluminium, but that is not
calculated. No heater part has been found; at 1 W per window that is about
0.8 W per 100 mm of strip.

## 4. Grating seat at C5

A shoulder 0.5 mm in front of the lens. On it, a round carrier ring (47.2 mm
across) with a square pocket for the grating and a 22 mm opening. In front of
that, a threaded lock ring (M48 x 0.5, cut in the pod). The carrier can be
turned to any angle and then clamped by the lock ring. Nothing passes
through the pod wall. C5's lens-to-window gap grows from 2.0 to 8.1 mm. The
lock ring has to pass in through the opening under the glass, so **C5
needs a 55 mm window with an M57 x 0.75 retaining ring**; the other cameras
do not change. C5's pod is 63 mm across instead of 58 mm, and C5 moved down
from z = -76 to -86.

**The 25 mm grating is too small.** Assumed clear opening: 1.5 mm in from each
edge, a 22 mm circle, because it can be turned to any angle. Two cases:

- If light may fill the whole lens front (the safe answer while the pupil
  position is unknown), the view needs a 42.3 mm circle at the grating. That
  means a **45.3 mm square** (or round) grating: 20.3 mm too small. Even
  used square to the picture, it would need 44.7 mm.
- If the entrance pupil is 15 mm behind the lens front (ASSUMPTION), it
  needs 31.2 mm: still too small. A test with a 32 mm grating and a known
  15 mm pupil depth passes.

The model keeps the 25 mm grating; nothing was enlarged. Measuring the
CIL521's entrance pupil position settles which case applies.

**589 nm sanity figure** (600 lines/mm): sin(angle) = 600 x 0.000589 =
0.3534, so the first order is 20.70 degrees from the direct image. That is
f x tan(angle) / pixel = 8.5 x 0.378 / 0.002 = **about 1606 pixels**, for an
ideal lens. It fits in the picture only if the grating's lines run up-down,
so the spectrum spreads along the 3840-pixel side.

## 5. A bug fixed for every nose

The light-bundle envelope (used to size cavities, rings and visors) added
the field margin to the diagonal. The view check adds it to each axis, which
is slightly wider at the corners. With the 2 mm gap the difference was about
0.05 mm. But `--pupil-depth` with the glass window made the corner rays
graze the retaining ring: revision 2 failed with spacing run up to 203 mm.
Fixed by using the wider of the two. The default nose changes by 0.1 mm in
"view needs at the window" (43.0 to 43.1 mm) and 1 g. `runs/nose-8mm/` was
made before the fix and is left as it was.

## 6. OpenSCAD export and pictures

`nose.stl` was exported with OpenSCAD 2021.01 (8 min 44 s). The log has no
WARNING or ERROR lines and reports "Simple: yes". `skyplan stl-info` finds
**one closed solid**: 36,592 triangles, 709.1 cm3 (skyplan's own grid
estimate: 707 cm3, about 1.9 kg in aluminium, up from 1.6 kg). Details in
`nose.check.txt` and `nose.openscad.log`.

Pictures (I looked at each one): `nose-front.png` and `nose-back.png`
(rounded plate, 14 bolt holes, C5 below the main cameras); `nose-assembly.png`;
`nose-section-C1-fibre.png` and `nose-section-C5.png` (whole-model cuts with
the lenses, boards, windows and fibres shown uncut, which makes them busy);
and closer cuts: `nose-cut-C1-fibre-nose.png` (the fibre channel runs as a
thin line along the top of the rib, from the plate to the visor lip; the
heater seat is the shallow step just behind the window) and
`nose-cut-C5-nose.png` (shoulder, carrier bore, larger window seat, and the
heater-wire passage along the bottom), each also with parts in colour
(`*-assembly.png`). The 0.6 mm heater seat is hard to see at this scale. The
lid drawing `nose-lid.svg` was checked in a browser: labels clear, scale bar
present.

## 7. What remains unverified

- Every PLACEHOLDER: lid size, corner screw positions and keep-out, the lid's
  flat area, wall thickness and inside ribs, the tray pillar positions.
- The entrance pupil depth (15 mm ASSUMED); the fibre and blob predictions
  (thin-lens arithmetic, no distortion, upright board assumed).
- Whether a cut fibre end scatters enough light backwards to be seen at all.
- The grating's real clear border, and its holding (silicone dabs, lock ring
  tightened against a held carrier) under temperature cycling.
- Heater strip size and part; heat flow from a seat 2.6 to 9.1 mm behind the
  glass.
- Bolt tool access was checked as straight lines only; hand room for nuts
  inside the lid, and the M5 thread depth in the 8 mm plate, are not checked.
- The deep 2.4 mm channels (26 to 35 times their width) have not been
  discussed with a machinist.
