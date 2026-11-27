# Lens options for the four-camera unit: 6 mm, 8 mm, 16 mm and mixed

2026-11-26. Written after the owner asked to explore tighter lenses. Numbers
come from our own layout tool (`software/skyplan`; its outputs are in
`software/skyplan/runs/`) and from the lens price survey
(`research_notes/Sample shopping list prices/lenses_8mm_16mm.md`).

**Decided on 2026-11-26 (owner decision 13): the first build uses 8 mm lenses,
facing north, with one 16 mm sample lens.** The comparison below is kept as
the record of why.

What the tool does and does not know: it assumes ideal lenses with no
distortion, it does not model how many meteors a camera catches, and the
station files it compares against do not say which stations are still running.

## The options side by side

Sensor: Sony IMX678 at 3840 × 2160. Four cameras.

| Lens set | Sky covered | Share of the whole sky | Sharpness (arcmin per pixel) | Starlight per lens vs the standard GMN lens |
|---|---|---|---|---|
| 4 × 6 mm block (current choice) | 124° × 63° | 40% | 1.15 | 0.7× (at f/1.7) |
| 4 × 8 mm block | 97° × 51° | 25% | 0.86 | 1.4× at f/1.6; 1.9× at f/1.4 |
| 4 × 16 mm block | 51° × 27° | 7% | 0.43 | 5.6× at f/1.6; 7.4× at f/1.4 |
| 4 × 16 mm row | 99° × 15° | 7% | 0.43 | as above |
| 2 × 8 mm on top, 2 × 16 mm below | 100° × 40° | 17% | 0.86 and 0.43 | as above |

For comparison, a standard GMN camera is about 2.5–3 arcminutes per pixel, so
every option here is at least twice as sharp, and 16 mm is about six times as
sharp.

The patch of upper atmosphere each one watches, at 100 km height with the unit
aimed 50° up:

| Lens set | Distance from the site (km) | Width (km) | Area (km²) |
|---|---|---|---|
| 4 × 6 mm block | 14 to 335 | 621 | 152,000 |
| 4 × 8 mm block | 25 to 335 | 512 | 86,000 |
| 4 × 16 mm block | 49 to 158 | 160 | 11,500 |
| 8 mm + 16 mm mixed block | 36 to 216 | 360 | 37,500 |

## What each option gains and loses

**6 mm (current).** Widest view. But it is the weak one for light: no fast
4K-rated lens exists at this focal length, and the one that fits gathers only
about 0.7 of the starlight of the standard GMN lens. Facing north, the Sun
still gets into the two upper cameras from May to August.

**8 mm.** Gives up about a third of the sky area and gains on almost
everything else: sharper, and about 1.4 to 1.9 times the starlight of the
standard GMN lens instead of 0.7. Lenses from established makers are in stock.
Facing north at 40° up, the Sun never enters any camera.

**16 mm.** Very sharp and very sensitive to faint stars, but it watches a patch
only about 160 km wide. It only produces meteor paths when another station is
watching that same patch. The partner stations around Philadelphia are
standard GMN cameras at 2.5–3 arcminutes per pixel, and a path worked out from
one sharp station and several coarse ones is limited by the coarse ones
(general knowledge of how these solutions work, not something our tool
computes). The full benefit of 16 mm needs two sharp units aimed at the same
patch.

**Mixed, 8 mm above and 16 mm below.** The idea behind Project Luciole's
layout: long lenses look low, where meteors are far away and appear smaller
and fainter; shorter lenses look high, where they are close. It gives a wide
upper band plus a very sharp lower band. It is the most complicated to build
and calibrate: two lens types, two window sizes, uneven overlap.

**Common to all.** Every option needs the row-by-row readout correction; the
need grows as the view narrows. GMN's newest software has a setting for it
(see `gmn-software-notes.md`).

## Which way to point

Around Philadelphia nearly every direction is already watched by other GMN
stations, so overlap does not force the choice:

- **West (about 260–285°) has the most overlap** for every lens set, and
  south-east (about 130°) the least. The difference is modest: for the 6 mm
  block, about 152,000 km² shared at best against about 139,000 at worst.
- **North is Sun-free for 8 mm, 16 mm and the mixed set**, with 77–100% of the
  view shared with other stations. With no sun flap on the first unit, that is
  a strong reason to face north.
- **Facing west puts the afternoon Sun in two or three cameras** for much of
  the year, for every lens set.

## Lenses you can buy

Prices seen 2026-11-26. None of these has a published test on stars.

| Lens | Speed | Price | Note |
|---|---|---|---|
| 6 mm, Commonlands CIL059 | f/1.7 | $49 | Rated up to 8 megapixels. Small screw-in type. |
| 8.5 mm, Commonlands CIL521 | f/1.5 | $149 | Rated 5 megapixels on larger pixels; not proven at this sensor's pixel size. In stock. |
| 8 mm, Tamron M118FM08 | f/1.4 | about $165 | Maker rates it at only 2 megapixels. |
| 8 mm, Commonlands CIL531 | f/2.8 | $149 | The only 8 mm rated near this pixel size, but slow. |
| 16 mm, Commonlands CIL523 | f/1.4 | $149 | Rated 5 megapixels on larger pixels. In stock. |
| 16 mm, Tamron M118FM16 | f/1.4 | $143 | Maker rates it at 2 megapixels. |
| 16 mm, Sunex DSL467S | f/1.65 | $99 | Rated 8 megapixels. |
| 8 mm and 16 mm, Kowa 10-megapixel series | f/1.8 | $973–1,108 | The only ones rated for it by a major maker. |

Two practical points:

- The 8 mm and 16 mm lenses are the larger "C-mount" type made for a bigger
  sensor than ours. That should help: we would use only the sharp middle of
  each lens's image. It is not proven.
- They weigh 39–110 g and screw into a different, larger thread than the
  holder the camera boards ship with. No ready-made holder for these boards
  was found. The natural answer is to cut the lens thread into the machined
  nose itself and mount the bare board behind it at the right distance. That
  would also hold the lens more rigidly than a plastic holder. It is a design
  idea, not yet drawn or tested.

## Recommendation (opinion, separate from the numbers above)

Move the first build from 6 mm to **8 mm**, facing north at about 40° up, and
buy **one 16 mm sample lens** to try on a single camera.

Why: 8 mm fixes the 6 mm option's biggest weakness (light), is sharper, keeps
the Sun out of every camera with no flap, and still covers a quarter of the
sky. It costs about $100 more per camera in lenses and makes the lens thread
part of the nose. The 16 mm lens is cheap to evaluate on the bench before
committing a whole unit to it, and the nose is a separate part, so a 16 mm or
mixed front can follow.

What would change this advice: if the sample 8 mm lenses turn out soft on this
sensor's small pixels, or if the 4K boards cannot be made to work and the unit
falls back to ordinary HD, the comparison has to be redone.

## Not yet verified

- No lens has been tested on this sensor. Sharpness figures assume the lens
  is as sharp as the pixels.
- The 3D nose files the tool writes have never been opened in a 3D program.
  The tool also reports that the 6 mm nose plate (about 233 × 207 mm) is
  larger than the 260 × 159 mm box on the shopping list; the box choice has to
  be revisited once the lens set is fixed.
- Whether nearby GMN stations are active, and where exactly they are.
