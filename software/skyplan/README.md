# skyplan

Geometry for a multi-camera meteor camera unit. It answers:

- where each camera must point for a given set of lenses (`layout`);
- how much sky that covers, how sharply, and how the options compare (`compare`);
- where the views land on the meteor layer 100 km (and 70 km) up (`footprint`);
- which existing stations already watch the same patch, and which way to aim
  for the most overlap (`overlap`);
- how big each flat window must be (`windows`);
- the front piece that holds the cameras (`nose`): an OpenSCAD model, checked
  by calculation, plus a printable fit-check version (`stl-info` checks the
  solid OpenSCAD exports);
- a sky chart of the views, with the Sun's yearly range (`chart`);
- the spectral camera's options on paper: where the spectrum lands, nanometres
  per pixel and a rough brightness limit (`spectral`).

**Defaults are the decided first build (owner decision 13,
`docs/interfaces.md` 0.2):** four Sony IMX678 boards with 8 mm-class C-mount
lenses in a two-by-two block, 6 degrees overlap, facing north (azimuth 0)
with the centre line 40 degrees up. The default lens is the main candidate,
the Commonlands CIL521 (8.5 mm f/1.5): `--lenses 4x8.5/1.5`. The alternative
Tamron M118FM08 is `--lenses 4x8/1.4`. Any other lens set still works.

Recomputed for the real focal lengths, keeping 6 degrees overlap at the middle
of each shared edge:

| Lens | Turn | Tilt | Covers (along centre lines / to corners) | Sharpness |
|---|---|---|---|---|
| CIL521, 8.5 mm f/1.5 | +-21.82 | +-11.26 | 91 x 48 / 95 x 51 deg | 0.81 arcmin per pixel |
| M118FM08, 8 mm f/1.4 | +-23.28 | +-12.11 | 97 x 51 / 102 x 54 deg | 0.86 |

(The decision's "+-23.3, +-12.1" is the 8 mm case; 8.5 mm sees a little less
and needs a little less turn and tilt.)

The lens set, sensor, number of cameras and arrangement are always inputs.
Nothing about meteor counts is computed: the tool does not model meteor rates.

The comparison of lens sets for the Philadelphia test site is in
`runs/compare.md` (decided set first) and the other files in `runs/`.

## Build and test

```
cd software/skyplan
cargo build --release          # the program is target/release/skyplan
cargo test                     # no hardware, no network
```

One dependency: `clap` (command-line parsing). Incremental compilation stays
off (machine-wide rule); sccache is used as configured. No system packages.

The OpenSCAD check is separate and is not part of `cargo test` (see "The
front piece" below). It needs OpenSCAD; on this machine that is the user
flatpak `org.openscad.OpenSCAD` (2021.01).

## Quick start

```
skyplan layout                                   # the decided case
skyplan layout --lenses 4x8/1.4                  # the Tamron alternative
skyplan layout --lenses 4x6/1.7 --overlap auto   # the earlier 6 mm choice
skyplan compare --out-dir results
skyplan footprint --out-dir results              # north, 40 degrees up
skyplan overlap --stations ../../refs-local/gmn_kml_fov_us_100km --az 0 --out-dir results
skyplan windows
skyplan nose --out results/nose.scad --report results/nose.md
skyplan nose --fit-check --out results/nose-fitcheck.scad
skyplan nose --rev4 --out results/nose.scad --report results/nose.md   # the latest revision
skyplan spectral
skyplan stl-info results/nose.stl
skyplan chart --sun --out results/chart.svg
```

Every command has `--help`. The site defaults to the example near
Philadelphia (latitude 39.95, longitude -75.16); change it with `--lat` and
`--lon`.

### Writing lenses and arrangements

- `--lenses 4x6/1.7` means four 6 mm f/1.7 lenses. `2x8/1.6,2x16/1.6` is two
  8 mm then two 16 mm. Cameras are numbered in that order.
- `--arrangement block` (two-by-two), `row` (one-by-four), `pair` (two side by
  side), `stack` (two one above the other), or `grid:ROWSxCOLUMNS`.
- `--offsets "-28.6,15.8; 28.6,15.8; -28.6,-15.8; 28.6,-15.8"` gives each
  camera's offset directly (degrees right, degrees up).
- `--overlap 8` sets the overlap between neighbours in degrees; the default is
  6, as decided. `auto` is 8 for 6 mm lenses, scaled with the longest lens in
  the set (6 for 8 mm, 3 for 16 mm), which reproduces the earlier reference
  layouts.
- `--sensor imx678` (default), `imx585`, `imx291`, or `3840x2160@2.0`.

## Conventions (from docs/interfaces.md)

- Looking out from behind the unit: C1 upper left, C2 upper right, C3 lower
  left, C4 lower right. Grids are numbered row by row from the upper left.
- Camera offsets are (right-left, up-down) in degrees from the boresight, right
  and up positive. **This tool applies an offset like a pan-and-tilt head: turn
  right by the first number, then tilt up by the second.** The camera's long
  image side stays level in the unit. `docs/interfaces.md` 0.2 adopted this
  convention.
- Boresight azimuth is degrees east of true north; elevation is degrees above
  the horizon. The unit is assumed level side to side (no roll).
- Angles in degrees, lengths in millimetres, distances over ground and heights
  in kilometres.

## How the geometry is done

- **Ideal lenses.** Each lens is a perfect rectilinear (distortion-free) lens.
  Cheap lenses often come out a little wider. The fast Sunex lenses on the
  shopping list (DSL350A, DSL457N) are strongly distorted and squeeze about 120
  degrees onto the sensor, so their real fields are much wider than anything
  computed here.
- **Views on the sphere.** A camera's view is a spherical rectangle bounded by
  four great circles. Corners are worked out properly, not by adding angles.
  Overlap between neighbours is solved so that it equals the chosen value at
  the middle of each shared edge (measured along the great circle joining the
  two centre lines); the overlap at both ends of the shared edge is reported,
  and the output says when the corners overlap less than the middle.
- **Sky area** of the whole unit is exact: inclusion-exclusion over the
  intersections of the camera views (each intersection is a convex spherical
  polygon), so overlaps are counted once.
- **Earth.** A sphere of radius 6371 km; the site is at ground level. A line
  of sight meets the meteor layer (a shell at the chosen height) where the ray
  crosses it. Sky below `--min-elev` (default 15 degrees) is left out.
- **Overlap with other stations** is counted on an equal-area map of the shell
  centred on the site, in 2 km cells, so areas are true areas on the shell.
  Pointings whose shared areas differ by less than 0.5% of the largest view are
  treated as equal.
- **Sun.** Simple solar model (declination formula, solar time, -0.833 degree
  horizon), good to about a degree.

## Other stations' files (untrusted input)

`overlap` reads a folder of KML field-of-view files, such as the Global Meteor
Network files in `refs-local/gmn_kml_fov_us_100km/` (257 United States
stations at 100 km). These are downloaded data, so the reader:

- is a small purpose-made text scanner, not an XML library: no entity
  expansion, no DTDs, no network, nothing executed;
- skips files over 4 MB, symbolic links, and anything that is not a regular
  file; caps points per file (200,000) and polygons per file (1,000);
- never fails on one bad file: it reports the file and the reason and carries on.

**The files do not say which stations are still active and do not contain
station positions.** The output says so every time.

## The front piece (`nose`)

`skyplan nose` writes an OpenSCAD model of the front piece, checks it by
calculation, and prints a report (sizes, mass, every check). The same solid
model is used for the file and for the checks: skyplan builds it from boxes and
cones placed with explicit matrices, writes it out, and also evaluates it
itself (inside/outside tests and distances), so the checks are on the shape
that is written, not on a separate set of numbers. Threads are not modelled as
turns: each threaded hole is drawn at the thread's minor (tap-drill) diameter
and marked `CUT ... HERE` in the file.

Default case, in `runs/nose-8mm/`: four CIL521 lenses, 50 mm glass windows,
and the four extra ports. Pictures (front, back, assembly, cut through C1) are
in the same folder.

### The design, in plain words

- **Plate.** A flat plate, 8 mm thick, square to the unit's centre line. It
  closes the front of the enclosure.
- **Pods.** Each camera has a round pod along its own centre line, standing out
  of the plate at that camera's angle. The pods splay outwards, so they are
  furthest apart in front and closest behind the plate, where the boards are;
  the boards are what set the spacing (2 mm between boards with their cable
  room, 83 x 63 mm between centre lines).
- **The lens screws into the nose.** Inside each pod is a wall with the C-mount
  thread (1"-32 UN-2B) through it. The lens is screwed in until its flange sits
  on the front face of that wall, the **datum face**. That face is the
  reference for everything: it must be flat and square to the thread.
- **The bare board sits behind it.** Behind the datum wall is a square pocket
  (open to the back, inside a round light shroud) with four pads at the
  board's corner holes. The board is screwed onto the pads from behind with M2
  screws (tapped holes in the pads). The pads are placed so that, with
  **0.3 mm of shim washers** under each corner, the sensor surface is exactly
  17.526 mm behind the datum face.
- **Focusing: shims, not the focus ring.** The lens is set to infinity and full
  aperture on the bench and both lock screws tightened, then screwed in.
  Focus is then trimmed by changing the shim stack under the board (stainless
  M2 shim washers, 0.05 and 0.1 mm), checked on stars or a distant light.
  Removing shims moves the sensor towards the lens; if the lens's infinity
  stop does not quite reach, the focus ring can still take up a sensor that is
  slightly too close, never one that is too far, which is why the nominal
  stack is 0.3 mm and not zero. This avoids reaching into the pod: the lock
  screws cannot be reached through the window opening.
- **Room for the lens.** The lens cavity is the lens diameter plus 1 mm all
  round. Where the focus and iris lock screws sweep round as the lens is
  screwed in, the cavity is wider (a relief groove). Because the window ledge
  in front is narrower than that groove, the groove is an **undercut**: cut
  with a T-slot (keyseat) cutter on a CNC mill; no problem when printed.
- **Window.** Square to the camera. Two options:
  - `--window glass50` (default): 50 mm round coated glass (3 mm assumed) on
    an O-ring in a groove in the ledge, held by an M52 x 0.75 threaded
    retaining ring. The ring's inside is coned to follow the view. The light
    needs about 43 mm at the glass's outer face (view plus margins).
  - `--window filter46`: a 46 mm screw-in camera filter (M46 x 0.75) with a
    flat gasket under its rim. **This does not work with the CIL521** under the
    safe assumption that light can fill the lens's whole front: the view needs
    about 49 mm at the filter's front and the filter gives about 43. It works
    with the Tamron (smaller front), or with the CIL521 if its entrance pupil
    is shown to be no more than about 15 mm behind its front (give
    `--pupil-depth`).
- **Visor.** Over the upper part of each window (200 degrees round it),
  20 mm long, flaring at the view's angle plus margin so it never enters the
  view. It sheds rain off the window and shades it from high sun.
- **Extra ports** (`--extras`, default
  `C5=camera; F1=window:32; L1=window:12; S1=opening:14`; `--extras none` to
  leave them out): C5, a fifth camera of exactly the main kind (spectral);
  F1, a 32 mm window for the fast camera; L1, a 12 mm light-meter window; S1,
  a 14 mm opening for the cloud sensor with a counterbore behind for its holder
  and O-ring. Small windows are bonded in with neutral-cure silicone. Each
  port is placed automatically at the first spot (centre first, then outwards
  along the centre lines) where it clears every other bore by the minimum wall,
  every board, and every camera's view. With the defaults: L1 in the middle of
  the block, S1 just below it, F1 above, C5 below. They point along the unit's
  centre line unless given `@TURN,TILT`.

### What is checked, by calculation (in `cargo test` and in every report)

- **Each camera's full view is clear.** 1,100 rays per camera: the edges and
  corners of an ideal 8.5 mm lens's view on the IMX678, widened by
  1.35 degrees, starting from every part of the lens front (plus 0.45 mm), are
  marched out past everything. None may touch the nose, the window frame or
  retaining ring, its own visor, or any neighbour's pod or visor. (The stated
  margins are 1.5 degrees and 0.5 mm; rays use 90% of them so that surfaces
  designed exactly on the margin do not count as hits.)
- **Walls between cameras and ports.** The surfaces of every bore and pocket
  are sampled every 0.75 mm; the distance to every other camera's or port's
  bores must be at least 3 mm. Thinnest: 3.0 mm (between the cloud-sensor
  opening and the light-meter window); between the four main cameras, 14.5 mm.
  Inside one camera the walls are set by construction: pod wall 3 mm round
  the largest bore, light shroud 2.5 mm, retaining ring 2.4 mm at its
  thinnest, glass ledge 4.5 mm.
- **Nothing collides.** Lenses (and the circle the lock screws sweep), boards,
  the parts behind each board, 30 mm of cable room behind each board, windows
  and rings are sampled; no point may be inside the nose. Boards with their
  cable room must be at least 2 mm apart.
- **Sensor at the flange distance** (17.526 mm with the nominal shims), and the
  lens's rear (7.7 mm behind its flange) clears the parts beside the sensor by
  9.1 mm.
- **Mass** by counting 1 mm grid cells inside the solid; the OpenSCAD export's
  volume agrees to within 1% (see below).
- **Size of enclosure needed behind the plate**: the box round all shrouds,
  boards and cable room.

What the checks do not cover: tolerances (all are nominal sizes), how the real
lenses differ from ideal ones (the CIL521 is rated 1% distortion), and the
real light bundle (assumed to fill the lens front, which is safe but large).

### Headline numbers (default case)

| | |
|---|---|
| Plate | 175 x 215 mm, 8 mm thick (without extras: 174 x 151) |
| Pods and visors stand out in front | 89 mm |
| Needed behind the plate | 139 wide x 185 tall x 56 deep (mm), boards plus 30 mm cable room |
| Nose volume / mass | 589 cm3: about 1.6 kg in aluminium, 0.75 kg as solid printed PETG |
| Lenses and boards | 5 x (110 + 9.5) g = about 0.6 kg more |
| Window clear opening needed | about 43 mm at the glass's outer face |
| Thinnest wall | 3.0 mm between ports; 14.5 mm between main cameras |

The 260 x 159 mm box on the shopping list is too short for this plate even
without the extra ports (151 mm tall plus a flange to fix it); see the note at
the end.

### Revision 3: lid pattern, timing-light fibres, window heaters, grating (`--rev3`)

`docs/interfaces.md` section 9.5 asks the nose for four more things. They are
**off unless asked for**, so `skyplan nose` on its own still draws revision 2.
`--rev3` switches all four on with their defaults; `--lid`, `--fibres`,
`--heaters` and `--grating SPEC` switch them on one at a time. With `--rev3`
(or `--grating`) and no `--extras`, the extra ports default to
`C5=camera below; F1=window:32; L1=window:12; S1=opening:14`: the word
`below` keeps the spectral camera under the main cameras, as the enclosure
layout assumes (its grating makes its pod longer, and the nearest free place
would otherwise be above them). Example: `runs/nose-8mm-v3/`, with its own
`NOTES-revision-3.md`.

**Lid pattern** (`--lid`). Works out the hole in the box lid ("cut-out"): the
smallest rounded rectangle that leaves `--cutout-clear` (2 mm) round
everything behind the plate (boards with their cable room, light shrouds, port
bosses, the back ends of the fibre channels and heater-wire passages). Puts
bolt holes round it: first at the tray pillars (`--pillars`, default x +-80,
z +86 and -113 in the nose's coordinates), moved the shortest distance needed
if a pillar spot is too close to the cut-out, a pod or another bolt (each move
is reported), then more bolts until there are at least `--min-bolts` (8) and no
two neighbours are more than `--bolt-spacing` (80 mm) apart. Each bolt has at
least `--gasket-land` (10 mm) of flat gasket to the cut-out and to the plate
edge. A bolt that a tool cannot reach straight from the front, because a pod
or visor hangs over it, goes in from inside the lid into a blind thread in the
plate; the lid hole is the same either way. The plate becomes a rounded
rectangle just big enough for the pods, the bolts and the gasket. The lid is
placed by the plate's top edge (`--lid-top-gap`, 8 mm) and centred
(`--lid-shift`). Checks: plate on the lid, the lid's own corner screws
uncovered, gasket land, bolt count and spacing, bolts clear of each other and
of every bore, straight tool access for front bolts. Writes `NAME-lid.csv`
(table) and `NAME-lid.svg` (full-size drilling drawing in true millimetres,
100 mm scale bar, plate outline dashed); both are **viewed from outside the
lid**, measured from the lid's lower-left corner as seen from there.

**Timing-light fibre channels** (`--fibres`). For each of C1-C5 one straight
`--fibre-bore` (2.4 mm) hole parallel to the camera's centre line, from the
plate's back face to the inner lip of its visor, inside a rib on the pod, with
a 4 mm x 3 mm counterbore at the outer end for adhesive (that end is outside
the seal). It is aimed between the top centre and a top corner of the picture
(`--fibre-across`, `--fibre-row`). The report predicts where the fibre end
appears in the picture and how big its out-of-focus blob is, with the
formulas, and searches for the shortest visor that would put it in view.
Checks: at least `--small-wall` (1.5 mm) of material round the channel; end in
the picture's top tenth; no other camera sees it; channel starts inside the
lid cut-out.

**Window heater seats** (`--heaters`). For C1-C5, F1 and L1, a seat
(`--heater`, strip 10 x 0.5 mm, so 10.2 mm long and 0.6 mm deep) round the
inside of the pod or port just behind the window, and a `--heater-wire`
(3 mm) passage straight back from it, beside the board pocket, to the inside
of the box. Reports each seat's distance from the glass and the strip length.

**Grating seat** (`--grating 25x25x3`, or `round:25x3`). C5 gets a shoulder
in front of its lens, a round carrier ring that holds the grating and can be
turned to any angle, and a threaded lock ring that clamps it. C5's gap to its
window grows; if the lock ring no longer passes through the opening under the
50 mm glass, C5 alone gets the next larger glass. Checks that every ray of
C5's view passes through the grating's clear opening (`--grating-border`,
1.5 mm in from each edge; a circle, because the grating may be turned) and
says what size would be needed if not; the grating is never enlarged
silently. Reports where the first order of a 589 nm line lands for
`--grating-lines` (600 per mm).

**Placeholders in revision 3** (measure before cutting anything): lid size
230 x 280 mm; the lid's corner screw positions (10 mm in) and keep-out
(12 mm); the lid's flat area and wall thickness; the tray pillar positions;
the entrance pupil depth (15 mm is ASSUMED for the fibre predictions when
`--pupil-depth` is not given); the grating's unusable border (1.5 mm); the
heater strip size (no part found). **Not verified**: nothing of revision 3
has been made, fitted or looked at through a real lens; the fibre and blob
predictions are thin-lens arithmetic; the bolt pattern has not been checked
against the real lid's ribs and bosses.

**Also changed in revision 3, for every nose:** the light-bundle envelope now
uses the wider of "diagonal plus margin" and "margin on each axis" (what the
view check uses). Before, the corner rays could graze the retaining ring,
which made a known `--pupil-depth` with the glass window fail and drove the
camera spacing to 203 mm. The default nose changes by 0.1 mm in "view needs
at the window" (43.0 to 43.1 mm) and 1 g; `runs/nose-8mm/` was made before
this and has not been redone.

### Revision 4: timing-light tip piece, spectral camera lens (`--rev4`)

`docs/interfaces.md` 10.2 and 10.3 left two problems open after revision 3.
Revision 4 settles both on paper. `--rev4` switches on everything in revision 3
plus the two additions below; on their own they are `--tip` (needs
`--fibres`) and `--c5-lens NAME`. Without these the nose is drawn exactly as
before. Example, with the two comparisons the owner can decide from:
`runs/nose-8mm-v4/` (`OPTIONS-spectral-camera.md`, `OPTIONS-timing-light.md`,
`NOTES-revision-4.md`).

**Timing-light tip piece** (`--tip`). The revision 3 fibre ends outside the
picture. A small separate part, the **tip piece**, screws onto a pad on the end
of each visor (two M2 tapped holes, now in the nose). Inside it a clear acrylic
**light pipe** with two 45-degree mirror faces (a periscope) takes the light
from the fibre end, carries it inwards along an arm and shines it back at the
lens from the top edge of the picture; the fibre is never bent. The arm's reach
is worked out from the entrance pupil depth (`--pupil-depth`, 15 mm ASSUMED for
the main lenses). The report gives, per camera: where the glow lands, its size,
the rectangle to mask out of GMN's detection (the glow plus whatever the arm
blocks by more than 25%), the area the arm dims slightly (ordinary vignetting,
corrected by GMN's flat field), and the same at pupil depths of 5, 15 and 30 mm
with the reach that would recentre the glow. It also compares the three
candidate places for the light (A at the visor lip, as drawn; B inside the seal;
C on a longer arm 40 or 80 mm further out) on C1. Checks: the light in the top
tenth of its own picture; no other camera sees it, and no other camera's view is
blocked by any tip piece; the masked rectangle at most `--tip-max-mask` (5%) of
the picture and in its top 30%; the glow at least 100 px wide on the top 8 rows
(the analyser's strip); 1.5 mm of material round the screw holes; the tip piece
clear of the nose. The 5% and 100 px limits are choices made here, not
requirements in the documents.

**Spectral camera lens** (`--c5-lens`). C5 can have its own lens body:
`cil059` (Commonlands CIL059, 5.9 mm f/1.7, M12 screw-in; the default with
`--rev4`), `cil521`, `m118fm08`, or `same`. Its view, its pupil (each lens body
has its own assumed pupil depth; `--c5-pupil-depth` gives the real one) and the
grating check use that lens. An M12 lens screws into an M12 x 0.5 thread cut in
C5's datum wall (the board's own lens-holder thread) and is focused by turning
it and locking it with a nut, not by the shims. With the CIL059 the 25 mm
grating covers C5's view (17.0 mm needed, 22.0 mm available), C5 goes back to
the 50 mm window, and the lid pattern is the same as revision 3. With a short
lens there is no room behind the grating's shoulder for the 10 mm heater strip;
the tool fits a narrower strip there (4.5 mm for the CIL059) and says so, or, if
even 4 mm will not fit, moves the heater in front of the grating's lock ring.

**`skyplan spectral`** compares lenses and grating densities: where the first
order of 400, 589 and 800 nm lands, how much of the picture the meteor's direct
image may be in with the whole 400-800 nm spectrum still on the sensor,
nanometres per pixel, and a rough estimate of how bright a meteor must be, with
every assumption printed (`--lens`, `--lines`, `--main`, `--out`).

**Placeholders and assumptions in revision 4**: the CIL059's dimensions (front
6 mm in front of the datum face, 16 mm across with its lock nut, 9 mm clear
front, 12 mm behind the datum face) and its focus position; both pupil depths
(15 mm main, 3 mm CIL059); the light's colour (green, 525 nm) for C5's grating
copy of the glow; every brightness figure in `spectral` (grating efficiency,
share of light in a line, the main cameras' meteor limit of +3). **Not
verified**: nothing of revision 4 has been made or photographed; the glow
predictions are thin-lens arithmetic.

### Checking in OpenSCAD (separate from `cargo test`)

```
cargo build --release
scripts/check-openscad.sh runs/nose-8mm/*.scad     # export STL, check the log, run stl-info
scripts/render-pictures.sh runs/nose-8mm/nose.scad # front, back, assembly, cut through C1
```

`check-openscad.sh` fails if OpenSCAD reports any WARNING or ERROR, if its
log does not say `Simple: yes`, or if `skyplan stl-info` does not find exactly
one closed solid (every edge shared by exactly two faces, one piece). Results
for `runs/nose-8mm/` are in the `*.check.txt` files there. An export takes
several minutes per file (CGAL).

Results on 2026-11-26 (OpenSCAD 2021.01 flatpak, about 3.5 to 5 minutes per
file with three running at once):

| File | OpenSCAD | stl-info | Volume, OpenSCAD / skyplan |
|---|---|---|---|
| `nose.scad` (CIL521, 50 mm glass, extras) | Simple: yes, no warnings | one closed solid, 27,812 triangles | 589.2 / 589 cm3 |
| `nose-tamron-filter46.scad` | Simple: yes, no warnings | one closed solid, 21,884 triangles | 540.1 / 543 cm3 |
| `nose-fitcheck.scad` | Simple: yes, no warnings | one closed solid, 23,460 triangles | 596.6 / 597 cm3 |

The first export of an earlier version was not a valid solid (OpenSCAD:
"Simple: no", 6 open edges). The cause was surfaces that only touched (board
pads exactly tangent to the pocket walls, visor root exactly on the pod's
surface) and camera frames that were mirror images; all three were fixed and
the exports above are clean.

The pictures in `runs/nose-8mm/`: `nose-front.png` (windows, ledges, visors and
the small ports), `nose-back.png` (board pockets with their four pads, the
lens threads seen through them, the shrouds), `nose-assembly.png` (glass and
retaining rings in place), `nose-section-C1.png` (C1 and C3 cut through C1's
centre line: window and ring under the visor, the lens in orange screwed down
on the datum face, the board in green on its pads behind the datum wall, the
parts and cable room behind it). The same four for the fit-check version.

`skyplan stl-info FILE.stl` is the independent check: it welds the STL's
vertices, counts edges that are not shared by exactly two opposite faces, and
counts separate pieces.

In OpenSCAD itself: open the file, set `part = "assembly"` to see lenses,
boards, windows and rings in colour, and `section = "C1"` to cut through a
camera. The preview (F5) shows the solid through `render()`, which takes as
long as a full render the first time.

### The fit-check version (`--fit-check`)

`runs/nose-8mm/nose-fitcheck.scad` / `.stl`: the same layout with every thread
replaced by a plain hole slightly over the thread's outside diameter, no O-ring
groove, clearances doubled (lens 2 mm all round, board 1 mm, glass 0.5 mm),
1.8 mm holes for self-tapping M2 screws into the pads. Print it in PETG or
ASA, about 0.2 mm layers, four walls, 30-40% infill, supports for the visors
and the lock-screw relief.

Good for: checking that the real lenses, boards, windows, screws and cables
fit; that the lock screws clear; that fingers and tools reach the board
screws; seeing the angles and the size of the whole thing in the hand; trying
the shims; trying it against the chosen enclosure.

Not good for: focus or star images (plastic creeps and moves with temperature;
the lens is not held by a thread), anything outdoors (not sealed, not
UV-stable unless ASA), the angles to better than about half a degree (print
accuracy), or judging the strength of the aluminium part.

### Where every size comes from

Confirmed from a standard or a maker's document:

| Size | Value | Source |
|---|---|---|
| C-mount thread | 1"-32 UN-2A on the lens (32 threads per inch, 0.794 mm pitch); the nose takes 1"-32 UN-2B | ANSI/ASME B1.1 unified thread designation as given for the C mount, https://en.wikipedia.org/wiki/C_mount ; CIL521 drawing ("1"-32UNF (C-Mount)"); Tamron data sheet ("1-32 UNF") |
| C-mount flange distance | 17.526 mm (0.690 in) | same Wikipedia page; Tamron data sheet ("17.526 (in air)"); CIL521 drawing ("17.5 C-Mount") |
| Thread hole size | 24.54 mm = basic minor diameter, D - 1.082532 P (basic 60-degree profile, ASME B1.1 / ISO 68-1) | arithmetic from the standard profile; take the 2B minor-diameter limits from ASME B1.1 when drawing |
| CIL521 body | diameter 39.0, length 40.0 +/- 0.5 (reference) from flange to front, filter M37 x 0.5, rear 6.8 (close focus) to 7.7 (infinity) behind the flange, 110 g, aluminium 6061 barrel; note "must use at least 1 mm total glass, including sensor cover glass and protective window" | Commonlands drawing CIL521-F1.5-CMANIR rev 1, 2024-09-09 (via https://pdf.bomkeyelectronics.com/pdf/42/CIL521-F1_5-CMANIR.pdf); product page https://commonlands.com/products/8mm-c-mount-lens-5mp-cil521 |
| M118FM08 body | maximum diameter 29, optical overall length 27.3 (27 at infinity), filter M25.5 x 0.5, 44 g, back focus 11.726 mm, focus and iris with lock; drawing shows 20.3 from the axis to the lock screw and 6.1 at the mount end | Tamron data sheet, https://1stvision.com/lens/tamron/dataman/M118FM08.pdf |
| 38 mm board | 38 x 38 mm; four corner holes 2.20 mm in from each edge, so on a **33.6 mm square**; sensor centred (19.00 / 19.00 mm); lens-holder holes 23.5 mm apart; 38 x 38 x 10 mm overall, 9.5 g | Videology 801-IP-678 (an IMX678 network board) data sheet rev D, https://www.videologyinc.com/hubfs/pdfs/pds_801-IP-678-xyzp.pdf |
| 46 mm filter thread | M46 x 0.75 | the usual photographic filter thread for 46 mm; check the filter bought |

Could not be confirmed (placeholders, all parameters):

- **The common "34 mm square" corner-hole pattern and the 20 or 22 mm
  lens-holder spacing** on generic 38 mm boards. No drawing found. 20 and
  22 mm holder spacings exist as products (Commonlands M12 holders), but the
  only board drawing found (Videology) uses 33.6 mm corners and 23.5 mm holder
  holes. The nose uses the corner holes only (the holder is removed), default
  33.6 mm, `--hole-square` to change.

### To measure on the real part

| What | Placeholder | Parameter |
|---|---|---|
| Height of the sensor's light-sensitive surface above the front of the circuit board (includes the sensor package; the cover glass shifts focus by about a third of its thickness) | 1.8 mm | `--sensor-height` |
| Circuit-board thickness | 1.6 mm | code |
| Depth of parts behind the board, and tallest part beside the sensor | 8.0 mm, 2.5 mm | code |
| Board corner holes, and the screw size they take | 33.6 mm square, M2 | `--hole-square` |
| Cable and connector room behind each board | 30 mm | `--cable-room` |
| Where the lens lock screws are (distance in front of the flange) and how far they stick out | CIL521: 4 to 24 mm, tips 24.5 mm from the axis; Tamron: 3 to 20 mm (tips 20.3 from the drawing) | code |
| Length of the lens's male thread (sets how thick the datum wall may usefully be) | datum wall 5 mm | code |
| CIL521 length: the drawing gives 40.0 +/- 0.5 as reference; 40.5 is used | 40.5 mm | code |
| Widest the light can be at the lens front (taken as the inside of the lens's filter thread) and the entrance pupil's position | 36.5 mm, pupil unknown | `--pupil-depth` |
| Window glass thickness; the 46 mm filter's clear aperture, rim size and thread length | 3 mm; 43, 49 and 4 mm | code |
| CIL059 (C5's lens in revision 4): front in front of the datum face, diameter with its lock nut, clear front, length behind the datum face, focus position in the M12 thread | 6, 16, 9 and 12 mm | code (`LensBody::cil059`) |
| Entrance pupil depth of each lens (sets the timing-light tip piece's reach and the grating's coverage) | assumed 15 mm (C-mount lenses), 3 mm (CIL059) | `--pupil-depth`, `--c5-pupil-depth` |
| Tip piece light pipe, arm and pad sizes | 2.5 mm pipe, 4.1 x 4 mm arm, 13 x 8 mm pad, M2 screws | code (`TipSpec`) |

"code" means the value is a named field in `src/nose.rs` (`LensBody`,
`BoardSpec`, `WindowSpec`, `NoseParams`) but not yet a command-line option.

### What a machinist or a 3D-print service would still need from us

The `.scad` and `.stl` files are a shape, not a manufacturing drawing. Before
anyone can quote or make the aluminium part they need:

- **A drawing with tolerances**: the datum faces flat to about 0.02 mm and
  square to their thread to about 0.02 mm; the pad faces parallel to the datum
  face and at the stated distance to about +/- 0.05 mm (the shims take up the
  rest); the angle of each pod to about 0.1 degree; everything else to a
  general tolerance (for example ISO 2768-m).
- **Thread call-outs**: 1"-32 UN-2B for each lens (depth = datum wall), M52 x
  0.75 for the retaining rings (or the M46 x 0.75 filter thread), M2 x 0.4
  tapped 6 mm deep in each pad; the tap-drill sizes and thread depths written
  out, because the model shows plain holes. Revision 4 adds M12 x 0.5 in C5's
  datum wall, M40 x 0.5 for C5's grating lock ring, and two M2 x 0.4 holes,
  6 mm deep, in each visor-end pad.
- **The undercut** for the lock-screw relief, called out as an internal
  groove.
- **Material and finish**: for example 6061-T6 or 6082-T6 aluminium,
  black anodised (matt black inside, as the specification asks; a light
  colour outside means painting or a second finish); stainless fasteners.
- **The O-ring** size and groove dimensions for the chosen O-ring (the model
  uses a 1.5 mm cross-section, 2.0 mm wide and 1.1 mm deep groove).
- **The separate parts**: the retaining rings (with spanner slots), the shims,
  the gasket between nose and enclosure, as their own drawings.
- **For a print service**: the fit-check STL, material (PETG or ASA), layer
  height, wall count and infill, and which faces must not have support marks
  (the datum faces and the pad faces).

### What the model does not yet consider

- **Fixing the nose to the enclosure**: revision 2 has no bolt holes and a
  plain 15 mm border; revision 3 (`--lid`) adds them (see above). The gasket
  itself is still not drawn.
- **Sealing in general**: the O-ring under the glass is modelled; the lens
  thread, the board pockets and the small port windows are not sealed (they are
  inside the enclosure's sealed volume only if the plate seals to the box).
- **Heat**: no path for heat from the boards (each up to about 4 W), no window
  heaters, no airflow over the inside of the windows (the specification wants
  the fan to blow across them, but the windows are at the front of closed
  pods), no thermal expansion.
- **Cable routing**: only 30 mm of empty room behind each board; no clips, no
  bend radii, no space for the hub, switch or power parts.
- **The timing lights (T1 to T5)**: revision 3 adds fibre channels, but they
  end at the visor lip, which is outside the view; revision 4 adds the tip
  piece, whose reach depends on the unmeasured pupil depth.
- **The spectral camera's grating**: revision 3 adds a seat, but the 25 mm
  grating is too small for the 8.5 mm lens unless its pupil is within about
  8 mm of its front; revision 4 gives C5 the small 6 mm-class lens instead.
- **The fast camera, light meter and cloud sensor themselves**: only their
  openings; nothing behind them is modelled.
- **Strength, stiffness and weight on the mount**: about 2.2 kg for nose,
  lenses and boards before the box.
- **Drainage**: whether water collects between the pods.
- **Real lenses**: distortion, the real light bundle, stray light from the
  bright cavity walls (they should be blackened).

## Example outputs

`runs/` holds example outputs for the Philadelphia site. Remade on 2026-11-26
for the decided case (8.5 mm CIL521, north, 40 degrees up):

- `layout-8.5mm-block-decided.md`, `layout-8mm-block-tamron.md`
- `compare.md` / `.csv` (decided set first, patch of atmosphere at 40 degrees)
- `chart-8.5mm-block-north.svg`, `sun-8.5mm-block-north.txt` (the Sun never
  enters any view)
- `footprint-8p5mm-block-north-*` (GeoJSON and KML at 100 and 70 km)
- `overlap-8.5mm-block-decided/` (86% of the view also watched by at least one
  GMN station, 17 stations sharing at least 500 km2; the files do not say
  which stations are active)
- `windows.md` (about 45 mm by the simple formula with a 1.5 mm margin)
- `nose-8mm/`: `nose.scad` (default), `nose-tamron-filter46.scad` (the
  alternative lens with the 46 mm filter), `nose-fitcheck.scad`, each with its
  report (`.md`), OpenSCAD export (`.stl`), OpenSCAD log and check result
  (`.check.txt`); pictures `nose-front.png`, `nose-back.png`,
  `nose-assembly.png`, `nose-section-C1.png`, and the same for the fit-check.

- `nose-8mm-v4/` (revision 4, `--rev4`): `nose.scad`, `nose.md`,
  `nose-lid.csv`, `nose-lid.svg` (unchanged from revision 3), `nose.stl` with
  its OpenSCAD log and `nose.check.txt`, `spectral.md` (`skyplan spectral`),
  pictures (front, back, assembly, a cut through C1 along its fibre channel
  and tip piece, a cut through C5), `OPTIONS-spectral-camera.md`,
  `OPTIONS-timing-light.md` and `NOTES-revision-4.md`.

- `nose-8mm-v3/` (revision 3, `--rev3`): `nose.scad`, `nose.md`,
  `nose-lid.csv`, `nose-lid.svg`, `nose.stl` with its OpenSCAD log, pictures
  (front, back, assembly, cuts through C1 along its fibre channel and through
  C5 showing the grating seat: `nose-section-*.png` and the closer
  `nose-cut-*.png`), `nose.check.txt`, and `NOTES-revision-3.md` (what it
  found).

The other files in `runs/` (6, 8 and 16 mm and mixed sets, facing west or
north at 50 degrees) are kept as the record of the comparison that led to the
decision; they were made with the earlier defaults. The earlier M12-lens nose
files were removed: that design no longer applies.

```
B=target/release/skyplan; S=../../refs-local/gmn_kml_fov_us_100km; D=runs/nose-8mm
$B layout --out runs/layout-8.5mm-block-decided.md
$B layout --lenses 4x8/1.4 --out runs/layout-8mm-block-tamron.md
$B compare --out-dir runs
$B chart --sun --out runs/chart-8.5mm-block-north.svg > runs/sun-8.5mm-block-north.txt
$B footprint --out-dir runs --name footprint-8p5mm-block-north
$B overlap --stations $S --rank-by two --az 0 --out-dir runs/overlap-8.5mm-block-decided
$B windows > runs/windows.md
$B nose --out $D/nose.scad --report $D/nose.md
$B nose --fit-check --out $D/nose-fitcheck.scad --report $D/nose-fitcheck.md
$B nose --lenses 4x8/1.4 --lens-body m118fm08 --window filter46 --out $D/nose-tamron-filter46.scad --report $D/nose-tamron-filter46.md
scripts/check-openscad.sh $D/*.scad
scripts/render-pictures.sh $D/nose.scad; scripts/render-pictures.sh $D/nose-fitcheck.scad
V=runs/nose-8mm-v3
$B nose --rev3 --out $V/nose.scad --report $V/nose.md     # exits with an error: some checks fail by design (see the notes)
scripts/check-openscad.sh $V/nose.scad
scripts/render-pictures.sh $V/nose.scad C1-fibre; scripts/render-pictures.sh $V/nose.scad C5
W=runs/nose-8mm-v4
$B nose --rev4 --out $W/nose.scad --report $W/nose.md     # every check passes
$B spectral --out $W/spectral.md
scripts/check-openscad.sh $W/nose.scad
scripts/render-pictures.sh $W/nose.scad C1-fibre; scripts/render-pictures.sh $W/nose.scad C5
```

## Suggested changes to the documents (not edited here)

- `docs/interfaces.md` section 2 gives the 8 mm offsets (+-23.3, +-12.1). If the
  CIL521 (8.5 mm) is bought, the offsets for 6 degrees overlap are
  **+-21.82 and +-11.26**; the document should say the offsets follow the lens
  actually fitted, and give both.
- `four-camera-unit-spec.md` section 9: the "custom machined front nose" now
  has a concrete shape; its plate is about 175 x 215 mm with the extra ports
  (174 x 151 without), about 1.6 kg in aluminium, and needs about
  140 x 185 x 56 mm behind it. The 260 x 159 mm box on the shopping list is too
  short; the box choice should follow the nose.
- Section 9 says the fan blows across the inside of the windows. With the
  lenses screwed into closed pods, the inside of each window faces a sealed
  lens cavity, not the enclosure air. Either the window heaters do all the
  anti-dew work, or the pods need vent paths; the owner should choose.
- The 46 mm filter is too small for the CIL521 unless its entrance pupil is
  measured; the 50 mm glass is the window that works with both lenses.
- Spec E puts a 6 mm lens on the spectral camera. Revision 4 agrees: the
  CIL059 (5.9 mm f/1.7, M12) with the 25 mm, 600 lines/mm grating; the
  shopping list's "Do not order yet" on the grating can become "order with the
  CIL059 NIR lens" once the owner decides (`runs/nose-8mm-v4/OPTIONS-spectral-camera.md`).
- `interfaces.md` 9.5: the tip piece needs about 22 mm of reach (17 to 25 mm
  over pupil depths of 30 to 5 mm) and a pad with two screw holes on the visor
  end; the spectral camera's timing light shows twice through its grating and
  both glows must be masked (`runs/nose-8mm-v4/OPTIONS-timing-light.md`).
- The specification's power and heat figures should count up to 4.2 W per
  IMX678 board (Videology's maximum at 12 V).

## Tests

`cargo test` runs 87 checks with no hardware, no network and no OpenSCAD
(about three to five minutes; the revision 4 nose with its ray tracing is the slow
part), including: the reference numbers (6, 8 and 16 mm fields and
sharpness; flat-arithmetic blocks); the recomputed 8.5 mm offsets (+-21.82,
+-11.26 at 6 degrees overlap); spherical identities; polygon area and overlap;
the KML reader on malformed, oversized, binary and entity-laden input;
equal-area map accuracy; sunrise directions; the C-mount numbers (minor
diameter 24.54 mm, flange 0.690 inch); the solid modeller (frames are proper
rotations, inside tests, distances, grid volume of a cylinder to 1%, matrix
written as OpenSCAD reads it); the STL checker on a closed cube, two cubes and
a cube with a missing face, in ASCII and binary; the default nose passing
every check; the same checks catching a wall made too thin, a visor that
blocks the view and a lens too wide for its cavity; the variants (Tamron with
the 46 mm filter, CIL521 with the filter and a known pupil, fit-check, no
extras) all passing; the CIL521 with the 46 mm filter being refused; the
revision 3 parts (lid pattern with gasket land, spacing, keep-outs and the
outside-view table and drawing; the lid checks catching a lid too small, a
covered corner screw and a pillar inside the cut-out; fibre channel walls and
the blob formula; the small-bore check catching a channel into a lens cavity;
heater seats and strip lengths; the grating stack, the too-small 25 mm
grating, a 32 mm grating that fits with a known pupil, and the 589 nm figure);
revision 2 unchanged when revision 3 is off; revision 4 (every check
passing, the lid pattern unchanged from revision 3, C5's CIL059 with the
grating covering it and its narrower heater strip, each tip piece putting the
light at the top of its picture with little sky lost and no neighbour seeing
it, the candidates A, B and C ordered as the formula says, a stricter mask
limit being caught, the glow and vignetting arithmetic against hand-worked
cases, and the spectral numbers: 589 nm at 20.70 degrees, nm per pixel,
usable columns, 1200/mm not fitting the 8.5 mm lens, the f/N^2 brightness
term); and the command line end to end, including revisions 3 and 4 and
`spectral`. One test reads the real GMN files if they are present
and is skipped otherwise.
