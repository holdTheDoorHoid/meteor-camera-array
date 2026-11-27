# Spectral camera (C5): which lens and which grating

2026-11-26. Nose revision 4, problem 1 (`docs/interfaces.md` 10.3). Everything
here is worked out on paper. Nothing has been bought, fitted or tried.

**Words used.** *Grating*: a glass plate ruled with fine parallel lines that
spreads light into its colours. *Lines per mm*: how fine the ruling is; more
lines spread the colours further. *Direct image* (zero order): the meteor as an
ordinary camera would see it. *First order*: the meteor's spectrum, beside the
direct image. *Entrance pupil*: the opening the light appears to pass through,
seen from in front of the lens; its *depth* is how far behind the lens's front
it appears. *nm per pixel*: how many nanometres of wavelength one pixel of the
spectrum covers (smaller is finer). *Magnitude*: the astronomers' brightness
scale; smaller (or more negative) is brighter, 5 magnitudes is a factor of 100.
*ESTIMATE*, *ASSUMPTION*, *PLACEHOLDER*: a number that has not been measured.

## Recommendation

**Put the small screw-in 6 mm-class lens (Commonlands CIL059, 5.9 mm f/1.7,
the NIR version without an infrared-cut filter) on C5, and keep the 25 mm
square, 600 lines/mm grating (Edmund #49-580) already on the list.** This is
option B1 below. It is what specification choice E asked for in the first
place (a 6 mm lens and a 600 lines/mm grating).

- The 25 mm grating covers every ray of its view with room to spare: the view
  needs a 17.0 mm circle at the grating, the grating gives 22.0 mm (the nose
  tool, with light filling the whole lens front, the safe case).
- 0.46 nm per pixel at 589 nm, and the meteor's direct image may be anywhere
  in the left 55% of the picture (columns 0 to 2113) with the whole
  400-800 nm spectrum still on the sensor.
- Rough limit (ESTIMATE): the brightest line shows for meteors of about
  magnitude −0.7 or brighter, a usable spectrum (several lines) about −2.0.
  That is 0.7 magnitude worse than the 8.5 mm lens would give, but the view is
  about twice as large (66 x 40 degrees instead of 49 x 29), so the number of
  usable spectra is probably about the same (see "Brightness" below).
- Cost: about $189 (lens $49, read from the Commonlands page 2026-11-26 in the
  lens notes; grating $140, US price read from a search snippet of Edmund's
  page). The cheapest of the options that work.
- The nose gets simpler, not bigger: C5 goes back to the main cameras' 50 mm
  window and 58 mm pod (revision 3 needed a 55 mm window and a 63 mm pod), and
  **the lid pattern does not change** (same plate, cut-out and bolts as
  revision 3: C5's position is set by the boards behind the plate, not the pod).

**The single bench measurement that would most change this:** the entrance
pupil depth of the CIL521 (the 8.5 mm main lens). If it is **8 mm or less**
behind the lens front, the 25 mm grating already covers that lens too
(the tool: 20.5 mm needed at 8 mm, 22.7 mm at 10 mm, against 22.0 mm
available), and C5 could keep the main cameras' lens, which is 0.7 magnitude
better for faint meteors and needs no second lens type. How to measure it:
look into the lens front from about 1 m with the iris closed down a little so
its edge is sharp, move your eye or a phone camera sideways by a measured
amount, and see how far the iris edge shifts against a pin held at the front
rim; the depth is about (shift x viewing distance / sideways move). The same
number is needed for the timing light (see `OPTIONS-timing-light.md`), so it
is worth doing first. The next most useful test is the CIL059 itself on the
board: a star field to see whether its corners are sharp on the IMX678 (its
image circle is 9.0 mm against the sensor's 8.81 mm diagonal, so the corners
are marginal).

## The options in one table

Numbers from `skyplan spectral` (table in `spectral.md`) and from `skyplan
nose` runs with each lens and grating (light allowed to fill the whole lens
front unless a pupil depth is given). Brightness figures are ESTIMATES; see
below for how they are made.

| | Option | Grating covers the view? (needed / available at the grating) | 589 nm from the direct image | 400 nm / 800 nm | Direct image may be in | nm per pixel at 589 | Meteor needed, brightest line / usable spectrum (ESTIMATE) | Cost (lens + grating) | What changes in the nose |
|---|---|---|---|---|---|---|---|---|---|
| A1 | CIL521 8.5 mm f/1.5, **50 mm** square 600/mm (Edmund #49-584), turnable | yes: 42.3 / 47.0 mm | 20.7 deg, 1606 px | 1051 / 2325 px | 42% of the width | 0.32 | −0.1 / −1.4 | $0 extra lens + $265 (snippet) | C5 needs an **85 mm window**, 93 mm pod, M75 lock ring; C5 moves 26 mm lower; plate 250 mm tall even before the lid; **lid pattern changes** |
| A2 | CIL521, 50 mm grating **cut round to 48 mm** | yes: 42.3 / 45.0 mm | as A1 | as A1 | 42% | 0.32 | −0.1 / −1.4 | $265 + cutting (price not found; Edmund does not offer it) | 60 mm window, 68 mm pod, C5 4 mm lower; lid pattern probably changes a little |
| A3 | CIL521, **50 mm 300/mm** (Edmund page 10096; stock number not read) | yes: 42.3 / 47.0 mm | 10.2 deg, 763 px | 514 / 1051 px | 69% | 0.75 | 0.0 / −1.3 | $265 (snippet) | as A1 |
| A4 | CIL521, the 25 mm grating, **if its pupil is 8 mm or less behind the front** | yes only then: 20.5 / 22.0 mm at 8 mm; 22.7 / 22.0 at 10 mm | as A1 | as A1 | 42% | 0.32 | −0.1 / −1.4 | $140 (snippet) | as revision 3 (55 mm window on C5) |
| **B1** | **CIL059 5.9 mm f/1.7 (M12), 25 mm 600/mm (#49-580)** | **yes: 17.0 / 22.0 mm** | 20.7 deg, 1114 px | 729 / 1614 px | **55%** | **0.46** | **−0.7 / −2.0** | **$49 + $140 = $189** | **C5 back to 50 mm window and 58 mm pod; M12 thread in C5's datum wall; lid unchanged** |
| B2 | Tamron M118FM08 8 mm f/1.4 (29 mm body), 25 mm 600/mm | **no**: 31.1 / 22.0 mm; still 23.7 / 22.0 if its pupil were 10 mm deep | 20.7 deg, 1511 px | 989 / 2189 px | 45% | 0.34 | 0.0 / −1.3 | about $165 (snippet) + $140 | would need a 34 mm grating, which is not sold; also rated only −10 °C and 2 MP |
| C1 | CIL059, **25 mm 300/mm** (Edmund #49-579) | yes: 17.0 / 22.0 mm | 10.2 deg, 530 px | 357 / 729 px | **75%** | 1.08 | −0.6 / −1.9 | $49 + $140 (snippet) | as B1 |
| C2 | CIL059, 25 mm **1200/mm** (Edmund page 10095) | yes | 45.0 deg, 2947 px | 1614 / (800 nm at 73.7 deg, off the sensor unless the meteor is at the far edge) | 15% | 0.10 | −1.0 / −2.3 | $49 + price not found | as B1 |
| C3 | CIL521, 1200/mm, any size | — | 45.0 deg, 4246 px | the 800 nm end never fits on the sensor | 0% | — | — | — | — |

"Direct image may be in": the share of the picture's width where the meteor's
direct image can be with the whole 400-800 nm first order still on the sensor
(spectrum spread along the long side; the rest of the width loses one end of
the spectrum, not all of it). Positions are along the picture's middle row for
an ideal lens.

## In words

**A. Keep the 8.5 mm lens, larger grating.** Transmission gratings in the
30-50 mm range are hard to find: Edmund's visible blazed transmission gratings
come in 12.7, 25 and 50 mm squares only, in 300, 600, 830 and 1200 lines/mm.
The 50 mm ones are $265 each in the US (300, 600 and 1200 lines/mm; read from
search snippets of Edmund's pages, which refuse automated reading), 3 mm
thick. Thorlabs makes 25 and 50 mm visible transmission gratings (GT25-06V,
GT50-06V) but no price could be read. No 30-45 mm part was found. A 50 mm
square that can be turned to any angle needs a 71 mm circle to turn in, so C5
grows to an 85 mm window and a 93 mm pod; the plate gets taller and the lid
pattern changes. Cutting the 50 mm grating down to a 48 mm disc (A2) keeps the
growth small (60 mm window) but is a job for a glass shop on a $265 part, and
nobody has been asked. Option A4 needs no new parts but depends entirely on
the unmeasured pupil depth.

**B. A smaller lens the 25 mm grating covers.** The CIL059's front is small
and close to its aperture, so the light is narrow where the grating sits.
It screws straight into an M12 x 0.5 thread, which is the camera board's own
lens-holder thread, so the board takes it. In the nose, C5's datum wall gets
an M12 x 0.5 thread instead of the C-mount; the lens is focused by turning it
in that thread and locking it with a thin M12 nut (the shims do not set its
focus). The Tamron 8 mm (B2) does not work: its 25.5 mm filter thread is about
as wide as the grating. Other M12 lenses of 4-6 mm would also be covered (the
grating covers wider views close to the lens), but only the CIL059 has a
known price and an image circle that covers the IMX678 at f/1.7.

**C. A different density.** Fewer lines (300/mm) put the spectrum closer to
the direct image, so more of the picture is usable (75% of the width instead
of 55%) at 1.08 nm per pixel. That is still well within what published systems
use (0.4 to 2.5 nm per pixel) and enough to separate the sodium, magnesium and
iron lines used to classify meteors; a meteor's own image is a few pixels
wide, so the real resolution is about 3 pixels' worth (about 1.4 nm at
600/mm, 3 nm at 300/mm). 1200/mm spreads the colours so far that the 800 nm end
of the spectrum leaves the picture unless the meteor is right at one edge: not
useful with these short lenses. Line brightness hardly depends on the density
(a spectral line's image is the size of the direct image wherever it falls).
600/mm is recommended because it is the part already found, matches
specification E and what the amateur programmes use (Dubs, Ward, the GMN
plan: 500-600/mm); **300/mm (#49-579, same price, same size, same seat) is a
good alternative** if the first months show many spectra running off the edge.

## Brightness: how much fainter the spectrum is (ESTIMATE)

Per pixel, compared with the same meteor's direct image in a main camera:

    ratio = E x L x (f/N^2 of the spectral lens) / (f/N^2 of the main lens)
    magnitudes fainter = −2.5 log10(ratio)

- E, the share of the light the grating puts into the first order:
  **ESTIMATE 0.6** for a blazed 600/mm grating near the middle of its band
  (0.65 at 300/mm, 0.45 at 1200/mm). The real curve is on the maker's data
  sheet, which could not be read.
- L, the share of the camera's signal in one line: **ESTIMATE 10%** for the
  brightest line (sodium, magnesium or oxygen), **3%** for the faintest of the
  several lines a usable spectrum needs. A line's image is as small as the
  direct image, so it is fainter only by L and E, not spread out.
- f/N^2: a moving meteor's light per pixel grows with the lens's area and
  falls with how fast it crosses the pixels; together that goes as focal
  length / f-number squared. CIL521: 8.5/2.25 = 3.8; CIL059: 5.9/2.89 = 2.0,
  so **0.7 magnitude** fainter per pixel.
- The faintest meteor a main camera detects: **ESTIMATE +3** (the
  specification's star target is +6; a moving meteor is typically about
  3 magnitudes harder). Not measured for any 4K board.

For B1: E x L = 0.06 → 3.1 magnitudes, plus 0.7 for the lens = 3.7 for the
brightest line, 5.0 for a usable spectrum: meteors of about **−0.7** and
**−2.0** or brighter. Compare the published systems (research notes,
`spectroscopy_photometry_auxiliary_sensors.md`): video spectra generally need
meteors brighter than about −1; AMOS-Spec (intensified, 1000/mm, 1.3 nm/px)
reaches −1, AMOS-Spec-HR (6 mm f/3.5, 1000/mm, 0.5 nm/px) about −1.5; the
European network's DSLR spectra need −7. So the estimate is in the same range
as the published unintensified-to-intensified video systems, which is all a
paper estimate can say.

**Yield.** The wider view of the 5.9 mm lens (66 x 40 degrees against 49 x 29,
about twice the area) roughly makes up for its 0.7 magnitude: bright meteors
become about 2 to 2.5 times rarer per magnitude, so 0.7 magnitude costs about
a factor 2 in numbers. Both are ESTIMATES. The specification's "a handful to a
few tens of usable spectra a year" stands.

## What the nose tool now does for this

- `--c5-lens cil059` gives C5 its own lens body (with `--rev4` this is the
  default), with its own f-number and focal length for C5's view, and its own
  pupil depth: `--c5-pupil-depth` (the main lenses keep `--pupil-depth`). Each
  lens body carries an assumed pupil depth used only for predictions (15 mm for
  the C-mount lenses, 3 mm for the CIL059; both ASSUMPTIONS).
- The CIL059's sizes are PLACEHOLDERS (no drawing was read): lens front 6 mm in
  front of the datum face, 16 mm across with its lock nut, 9 mm clear front,
  12 mm behind the datum face. Measure them before cutting.
- C5's window heater: behind the grating's shoulder there is room for only a
  **4.5 mm wide strip** with this short lens (the 10 mm strip would cut into
  the datum wall). The tool fits the narrower strip and reports it; it is
  9.1 mm behind the glass. No heater part has been chosen for any window.
- `skyplan spectral` prints the comparison table above for any lenses and
  densities, with the formulas and the estimates spelled out.
- The report's grating section now also gives the 400 and 800 nm positions,
  the usable part of the picture and nm per pixel for C5's actual lens.

## Open points

- CIL059 dimensions and its real focus position in an M12 thread at the
  C-mount board position (PLACEHOLDERS); its corner sharpness on the IMX678;
  its distortion (−4% stated) must be calibrated, which the free meteor
  spectrum software does.
- Grating efficiency curve, and the grating's real unusable border (1.5 mm
  ASSUMED).
- The brightness estimates above.
- The 50 mm grating's thickness is given as 3.00 ± 0.5 mm (search snippet of
  Edmund's listing); option A's numbers assume 3 mm.

Sources (read 2026-11-26; prices labelled as read): Edmund Optics product pages
for #49-580, #49-579, #49-584, #49-586 (search snippets; the pages refuse
automated reading); Thorlabs GT50-06V description (3DOptix catalogue page,
no price); Commonlands CIL059 page (via the lens notes and a search snippet);
`research_notes/Sample shopping list prices/` (lenses.md,
lenses_8mm_16mm.md, electronics_sensors.md);
`research_notes/Open meteor camera array design/spectroscopy_photometry_auxiliary_sensors.md`.
