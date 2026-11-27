# Timing light: where to put it so the camera sees it

2026-11-26. Nose revision 4, problem 2 (`docs/interfaces.md` 10.2 and 4).
All numbers are thin-lens arithmetic done by `skyplan nose --rev4`
(`nose.md`, sections "Timing-light tip pieces" and "the three candidates
compared"). Nothing has been made or looked at through a real lens.

**Words used.** *Glow*: the timing light as the camera sees it. The light is
far too close to the lens to be in focus, so it shows as a soft, evenly lit
disc hundreds of pixels across. *Entrance pupil*: the opening the light
appears to pass through, seen from in front of the lens; *pupil depth* is how
far behind the lens's front it appears. It is **not known** for the CIL521,
so every result is given for 5, 15 and 30 mm. *Mask*: the rectangle taken out
of GMN's meteor detection (`mask.bmp`). *Strip*: the short wide rectangle
along the top rows that the timing analyser (`timelight`) measures; its
example is 400 x 8 pixels. *Vignetting*: a part in front of the lens dimming
some of the picture. *ASSUMED*: not measured.

## Recommendation

**Candidate A, the tip piece at the visor lip, is the least bad, and is what
`--rev4` draws.** It is not clearly good: where its glow lands depends on the
unmeasured pupil depth, so the arm's reach must be set after one bench
measurement. Candidate C (a longer arm further out) gives a smaller, steadier
glow but hangs a 60-100 mm arm in front of every window. Candidate B (inside
the seal) does not work.

**What A is.** The revision 3 fibre channel stays as it is: straight, from
inside the box to the end of the visor, sealed with adhesive at its outer end.
A small separate tip piece screws onto a new pad on the end of the visor with
two M2 screws. In it a clear acrylic light pipe, 2.5 mm square, with two
polished 45-degree faces (a periscope) takes the light from the fibre end,
runs it 21.8 mm inwards along an arm 4.1 mm wide and 4 mm thick, and sends it
back at the lens from just outside the top edge of the view. The fibre itself
is never bent at the nose. The nose part only gains the pad and two tapped
holes; the tip piece can be remade with a different reach without touching
the nose.

**The bench photograph that settles it.** One real CIL521 on one real IMX678
board at the night settings, the visor's end and a light 28.5 mm in front of
the lens front and 14.3 mm from its axis (a printed fit-check nose with the
tip piece, or just a fibre end held there), photographed in the dark with the
LED at its lowest current. Read off: the glow's centre row, its diameter, the
width of its evenly lit part on the top rows, and any ghost images elsewhere.
**The glow's diameter gives the pupil depth directly** (diameter in pixels =
f x A / s / pixel size, so s, and so the depth, follows), and with it the
arm's reach (25.1 mm at a 5 mm depth, 21.8 at 15, 16.8 at 30). If that photo
shows A's glow bigger than about 700 pixels or a ghost in the sky, C (about
40 mm further out) is the fallback.

## The three candidates, worked out on C1

The light is put on the line from the entrance pupil to the aim point (the
picture's top edge, 65 rows down, halfway between the top centre and the
outer top corner) for a 15 mm pupil depth, then the result is worked out for
5, 15 and 30 mm. Columns and rows are pixels of the 3840 x 2160 picture,
counted from the top left.

| | A: tip piece at the visor lip | B: inside the seal, at the window's inner face | C: arm 40 mm beyond the lip | C: arm 80 mm beyond the lip |
|---|---|---|---|---|
| Light in front of the lens front | 28.5 mm | 0.7 mm | 68.5 mm | 108.5 mm |
| Glow centre (column, row) at pupil 5 / 15 / 30 mm | (673, −238) / (960, 65) / (1206, 325) | (−724, −1716) / (960, 65) / (1429, 561) | (829, −73) / (960, 65) / (1106, 219) | (875, −25) / (960, 65) / (1064, 175) |
| Glow diameter, 5 / 15 / 30 mm | 719 / 554 / 412 px | 4225 / 1534 / 784 px | 328 / 288 / 245 px | 212 / 195 / 174 px |
| Width on the top 8 rows (the analyser's strip), 5 / 15 / 30 mm | 531 / 540 / 0 px | 502 / 1529 / 0 px | 289 / 262 / 0 px | 204 / 152 / 0 px |
| Rectangle to mask, share of the picture, 5 / 15 / 30 mm | 2.0 / **4.1** / 5.8% | 1.6 / **17.3** / 16.1% | 0.7 / **1.3** / 2.4% | 0.4 / **0.8** / 1.2% |
| How far the unknown depth moves the glow (rows) | 563 | 2277 | 292 | 200 |
| Part dims the lens opening for | the top-left corner region: fully just round the glow, more than 2% over columns 256-1536, rows 0-648 (steady, so GMN's flat field corrects it) | the fibre lies across the lens front, close to the pupil, so it shades the whole lens opening a little rather than one patch (not traced in detail) | a small patch round the glow | a smaller patch |
| Seen by a neighbouring camera? | no (checked by ray, all five cameras) | no (inside the pod) | no | no |
| Blocks a neighbouring camera's view? | no | no | no | no |
| Sealing, leak paths | none new: the channel's outer end is sealed with adhesive as in revision 3; the tip piece and its screw holes are outside the seal | none to the outside, but the fibre must enter the sealed space in front of the lens | as A | as A |
| What breaks or ices up | a 25 mm long, 4 mm thick arm under the visor: stiff; dew or frost on the pipe's exit face (it faces back towards the window, under the visor) changes the glow's brightness and softness; in the way when wiping the window | nothing outside; but its light would reflect off the window and lens surfaces inside the pod (ghosts expected, not traced) | a 60 mm arm: a perch for birds, catches snow and ice, can be knocked, can shake in wind (a shaking light makes the brightness flicker, which the analyser reads as noise) | a 100 mm arm: all of C40, worse |
| Can the 2.2 mm fibre (bend radius about 25 mm) get there? | yes, straight; the light pipe makes the two 90-degree turns | **no**: the gap between lens and window is 2.0 mm and the fibre must turn 90 degrees in it; even a 45-degree cleaved end or a tiny prism needs at least 3.2 mm (the lens would have to move back) | yes, with a longer light pipe or the fibre run along the strut; at the end the same periscope | as C40 |
| Timing analyser's precision | as timelight's 400 x 8 example (540 px strip) | as good or better, but the mask costs 17% of the picture | about 1.2 times its noise (262 px) | about 1.6 times its noise (152 px) |

## In words

**A.** At the assumed 15 mm pupil depth everything fits: the glow is 554 px
across, centred on row 65, 540 px wide along the top rows, and masking it
(with the part of the picture the arm blocks by more than a quarter) costs
4.1% of the picture, all in the top fifth. No other camera sees it or is
blocked by it. The weakness is the unknown pupil depth: at 5 mm the glow's
centre is above the picture and only its lower edge shows (still a 531 px
strip, mask 2.0%); at 30 mm it sits lower, on rows 119-531, so it no longer
touches the top rows and its mask grows to 5.8%. In both cases the fix is a
tip piece with a different reach (the table in `nose.md` gives it for each
depth), not a different nose. The arm dims a wider area slightly (more than
2% over about 10% of the picture in the top-left corner of C1); that is fixed
vignetting, which GMN's flat field corrects, so it costs a little sensitivity
there, not sky.

**B.** A light inside the seal is protected from the weather, but it sits
only 0.7 mm in front of the lens, so its glow is enormous (1534 px across at
15 mm, 4225 px at 5 mm) and the unknown pupil depth moves it by more than the
height of the picture. Masking it costs about 17% of the sky. The fibre would
lie across the front of the lens, dimming the whole picture slightly, and its
light would reflect off the inside of the window and the lens's own surfaces,
which would be expected to make ghost images elsewhere in the sky (reasoning, not traced). Physically it does not fit: a
2.2 mm fibre cannot turn 90 degrees in a 2 mm gap. **Not recommended.**

**C.** Further from the lens the glow is smaller and the unknown depth moves
it less (40 mm further out: 288 px, mask 1.3%; 80 mm: 195 px, mask 0.8%). But
the arm becomes a 60-100 mm cantilever in front of each window, reaching
32-42 mm inwards at its end, exposed to snow, ice, birds and knocks, and any
shake of the arm shows up as flicker in the timing light. It is the fallback
if the bench shows A's glow too large or a ghost in the sky. Below about
150 px the strip gets short for the analyser.

**C5 (the spectral camera).** Its tip piece is drawn the same way, aimed at
its top centre, with its own small lens (pupil ASSUMED 3 mm behind the front):
glow 272 px, mask 1.8%. Its light passes through the grating, so the glow
appears twice: a faint direct glow and a brighter first-order copy about
980 px to the side along the spectrum (green light, 525 nm ASSUMED). Both must
be masked (2.5% in all); the analyser can use either.

## Formulas and assumptions

- Position: column = 1920 + f x (sideways offset / s) / pixel, row = 1080 −
  f x (upward offset / s) / pixel, offsets measured from the entrance pupil's
  centre in the camera's own frame; s = distance from the pupil to the light
  along the axis; f = 8.5 mm, pixel = 0.002 mm. Ideal lens, no distortion,
  board mounted upright.
- Glow diameter: f x A / s on the sensor (A = f / N = 5.67 mm, the entrance
  pupil's diameter), divided by the pixel size. For A at a 15 mm depth:
  8.5 x 5.67 / 43.5 / 0.002 = 554 px. The disc is evenly lit (a lens
  defocusing a small source evenly lights a disc the shape of its aperture).
- Mask: the glow's part of the picture plus every direction the part blocks
  by more than 25%, traced from 49 points spread over the entrance pupil, on a
  grid every 32 columns and 24 rows. Up to 5% of the picture is allowed by the
  tool's check (`--tip-max-mask`; a choice made here, not a requirement in the
  documents).
- Strip width: the glow's width across rows 0 to 8. The tool's check asks for
  at least 100 px; timelight's precision falls with the square root of the
  strip's area.

## What the nose tool now does

`--rev4` (or `--fibres --tip`) draws the pad and two M2 tapped holes at the
end of every visor, the tip piece and its light pipe as separate coloured
parts (`part = "assembly"`), and checks: the light in the top tenth of its
own picture; no other camera sees it or has its view blocked by it; the
masked rectangle at most 5% and in the top 30% of the picture; the glow at
least 100 px wide on the top rows; 1.5 mm of material round the screw holes;
the tip piece clear of the nose. It reports the glow at 5, 15 and 30 mm
depths with the reach that would recentre it, and the A/B/C comparison above.
`--pupil-depth` (main lenses) and `--c5-pupil-depth` (C5) move the arm to the
measured depth.

## What is wrong or missing in `docs/interfaces.md` (not edited)

- 9.5 says the tip piece carries the light "about 20 mm inward": at a 15 mm
  pupil depth it is 21.8 mm (16.8 to 25.1 mm over 5-30 mm), and it also needs
  a pad with two screw holes on the visor end, which is now in the nose.
- Section 4 asks for the light "at the top edge of each camera's picture". At
  a deep pupil (30 mm) A's glow lands on rows 119-531 unless the arm is
  shortened; the document could say the reach is set from a bench photograph.
- The spectral camera's light appears twice through the grating; 4 and 9.5
  should say both glows are masked.
- 10.3 says C5 keeps the same camera board: still true, but with
  revision 4's recommendation it does not keep the same lens; the M12 thread
  is the board's own.
