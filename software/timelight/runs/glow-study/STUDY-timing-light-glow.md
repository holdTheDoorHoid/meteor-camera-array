# Study: how big and how bright may the timing light's glow be?

2026-11-26. For `docs/interfaces.md` 10.2 (timing-light tip). Simulation
only: nothing here was measured on a camera, and **GMN's station software
(RMS) was not run**. Where this study says what RMS "does", it means our own
re-implementation of RMS's arithmetic, written from reading its source (list
in section 8). Every table here can be regenerated:

```
cd software/timelight
cargo build --release
./target/release/timelight glow-study --out runs/glow-study      # about 35 minutes on 8 cores
```

That writes the CSV files, `tables.md` (all tables in full) and the pictures
in this folder. This write-up was written by hand from those tables; after a
re-run, check its numbers against `tables.md`.

---

## 0. The answer in plain language

**Words used.** A *count* is one step of the camera's 8-bit brightness scale
(0 = black, 255 = white). The *sky background* is what a pixel reads from the
night sky alone (assumed 25 counts). The *pixel noise* is how much a single
pixel's reading jumps about from frame to frame with nothing changing
(assumed 3 counts). The glow's *peak brightness* is what the light adds at
the middle of the glow when it is on for a whole frame. *σ* means "one pixel
noise" (3 counts here). A *magnitude* is the astronomers' brightness step:
1 magnitude is a factor of 2.5 in brightness.

1. **The analyser can use an extremely faint glow, if it adds up the whole
   glow.** Hundreds of thousands of pixels each carry a tiny piece of the
   signal; added together (each weighted by how bright the glow is there)
   the noise averages away. In the simulation, 0.1 ms in 60 s needs a peak
   of only 0.25 to 1.6 counts (a tenth to half of the pixel noise), and 1 ms
   in 60 s only 0.02 to 0.13 counts, depending on the glow's size and where
   it sits (section 3). The bigger the glow, the fainter it may be.
2. **But the camera's video compression is likely to throw such a faint
   glow away.** In a check with the H.264 encoder we have here (not the
   camera's), a glow peaking at 1 count kept only 30 to 95 % of its
   brightness change, unevenly; at 1 count or less the timing came out
   *confidently wrong* by 2 to 19 ms where it was not refused. From about 4 counts up the glow came through whole, and from
   8 counts the answer was within about 0.5 ms (section 6). **This, not the
   analyser, sets the lower limit.**
3. **RMS barely notices a glow below about 10 counts.** A light that flashes
   every second, all night, raises the "spread" RMS measures at each pixel,
   which raises its own detection threshold there. At 6 counts a meteor in
   the middle of the glow must be 0.06 magnitudes brighter to be detected
   (nobody would notice that); at 10 counts 0.13; at 30 counts 0.6; at 100
   counts 1.6 magnitudes, over up to 10 % of the picture. Above about 20
   counts single glow pixels start to pass RMS's meteor threshold, and for
   the largest glow at 100 counts so many do that RMS would throw away
   whole 10-second blocks as "too messy" (section 4).
4. **Recommendation: aim for a peak of about 8 counts (between 6 and 10;
   2 to 3 times the pixel noise), flashing all night (`TL_EN` held on),
   pulse 100 ms, no mask, and sum the whole glow.** That is bright enough to
   survive compression in our check and to give about 0.06 ms in 60 s
   before compression (0.2 to 0.5 ms after compression in our check, so the
   1 ms goal is met, 0.1 ms only over longer recordings), and faint enough
   that RMS's meteor and star detection are unchanged to within 0.1
   magnitude, so nothing needs masking and no sky is lost. Any of the four
   glow sizes works at that brightness; the size matters for sky only if
   the glow ends up brighter than planned.
5. **Do not switch the light on and off during the night**, unless it is
   faint (under about 10 counts). A bright light switched on part-way through
   one of RMS's 10-second blocks looks like a single bright event at every
   glow pixel (section 5). Continuous flashing also measures every RMS
   session, including ones that start unexpectedly after a reconnection.
6. **What to measure first** (section 7): the real sky level and pixel noise
   at night settings; whether the camera's encoder keeps a glow of a few
   counts at the chosen bit rate; the glow's real shape; row noise; readout
   time.

---

## 1. What was simulated

**The glow.** A uniform disc of diameter D (the lens's opening seen out of
focus) whose edge is blurred by a Gaussian of width 0.05 D (the fibre end is
not a point; lens aberrations). Centred on the middle column, either on the
top edge of the picture (half the disc in the picture) or half a radius
above it (about a third in). The picture's edge cuts it. D = 300, 500, 800,
1300 pixels in a 3840 x 2160 picture. `src/glow.rs`.

**What the analyser sums.** Two ways:

- *whole glow*: every pixel where the glow is at least 5 % of its peak,
  each weighted by the glow's own shape (a "matched filter": the best sum
  when every pixel is equally noisy);
- *strip*: an 8-row rectangle at the top edge, as wide as the part of the
  glow that is at least half as bright as the peak (what `timelight rms
  --light` does today).

The reference ("unlit") value is taken from the same rows, left and right of
the glow, so noise common to a row or a frame cancels.

**The rolling shutter.** The sensor reads its rows one after another (30 ms
from top to bottom assumed), so lower rows of the glow are exposed later. The
simulator computes every row's own lit fraction. The estimator is now told
how the summed light is spread over rows (`Settings::row_profile`, new) and
models it; without this, a glow 750 rows tall gives an extra error of up to
0.1 ms that the stated uncertainty misses (section 3, sensitivity).

**Noise.** The simulator works out the sum's brightness and noise frame by
frame without drawing all 8 million pixels; a unit test checks this
against a pixel-by-pixel picture (`noise_of_the_sum_matches_a_brute_force_picture`).

**Timing.** As the rest of `timelight`: 25 frames a second, exposure = the
whole frame time (40 ms), pulse 100 ms, both told to the estimator; camera
clock 30 ppm off; 1 % of frames lost; RMS's frame times scattered by 2 ms.

**RMS.** Each pixel's 256-frame block is packed into RMS's FF statistics
(maximum, average and spread with RMS's rules) and put through RMS's two
detection thresholds; 1,500 blocks per brightness (`rms-pixel.csv`).

## 2. Assumptions (all to be replaced by bench measurements)

| Quantity | Value used | Why this value | How much it matters |
|---|---|---|---|
| Sky background | 25 counts | typical of GMN 8-bit night frames; not measured | little (RMS uses differences) |
| Pixel noise (σ) | 3 counts per frame | typical; not measured | the faintest glow scales with it: 1.5 → half, 6 → double (`sensitivity.csv`) |
| Row noise (common to a row) | 0.3 counts | 10 % of σ, a guess for a Sony sensor | none with a same-row reference; large without one (below) |
| Frame noise (whole picture) | 0.5 counts | guess | cancels in the reference |
| Photon noise of the glow | 0.25 counts² per count | makes sky noise mostly photon noise | small at these brightnesses |
| Rounding to whole counts | yes | 8-bit video | small (adds 1/12 count²) |
| Readout time | 30 ms, known | IMX678 row time not known (`interfaces.md` 8) | none if known and modelled; 15 ms or 0 changes nothing |
| Edge blur | 0.05 D | guess; real profile unknown | 0.02 D → 4 % fainter allowed, 0.15 D → 11 % brighter needed |
| RMS frame-time scatter | 2 ms per frame | as in the rest of `timelight` | sets the error floor: 0.062 ms in 60 s; at 4 ms the 0.1 ms target is not reached at any brightness |
| Camera clock | +30 ppm | `timelight` default | none (fitted) |
| Video compression | **none** in sections 3-5; openh264 in section 6 | the camera's encoder is unknown | **dominant** (section 6) |
| Camera noise reduction | off | GMN settings (`gmn-software-notes.md` 8, lines 363-364) | if on, unknown and probably harmful |

Two noise results worth knowing (`sensitivity.csv`, D = 800 on the edge):
taking the reference from a separate block of 100 rows instead of the same
rows makes the faintest glow 4 times brighter (1.79 instead of 0.43 counts),
and with a row noise of 1 count 13 times brighter (5.75). **The reference
must come from the same rows as the glow.**

## 3. Question 1: timing precision against brightness

### Typical timing error (ms), whole glow summed, before video compression

Peak brightness in counts above the sky (σ = 3 counts). 24 recordings per
point for 60 s, 6 for 10 minutes (`precision.csv`, full grid in `tables.md`).

**60 s:**

| D (px) | centre | 0.04 | 0.16 | 0.64 | 2.56 | 10.2 |
|---|---|---|---|---|---|---|
| 300 | on edge | 2.19 | 0.56 | 0.149 | 0.071 | 0.063 |
| 300 | r/2 above | 3.42 | 0.90 | 0.229 | 0.084 | 0.064 |
| 500 | on edge | 1.33 | 0.35 | 0.106 | 0.066 | 0.063 |
| 500 | r/2 above | 2.26 | 0.56 | 0.151 | 0.072 | 0.063 |
| 800 | on edge | 0.90 | 0.23 | 0.086 | 0.065 | 0.063 |
| 800 | r/2 above | 1.42 | 0.36 | 0.110 | 0.067 | 0.062 |
| 1300 | on edge | 0.58 | 0.16 | 0.074 | 0.064 | 0.062 |
| 1300 | r/2 above | 0.97 | 0.25 | 0.088 | 0.065 | 0.063 |

**10 minutes:**

| D (px) | centre | 0.01 | 0.04 | 0.16 | 0.64 | 2.56 |
|---|---|---|---|---|---|---|
| 300 | on edge | 1.74 | 0.41 | 0.109 | 0.033 | 0.016 |
| 300 | r/2 above | 4.27 | 0.64 | 0.175 | 0.048 | 0.019 |
| 500 | on edge | 1.00 | 0.26 | 0.073 | 0.024 | 0.015 |
| 500 | r/2 above | 1.74 | 0.41 | 0.107 | 0.031 | 0.016 |
| 800 | on edge | 0.68 | 0.18 | 0.050 | 0.020 | 0.014 |
| 800 | r/2 above | 1.08 | 0.27 | 0.072 | 0.025 | 0.015 |
| 1300 | on edge | 0.52 | 0.14 | 0.040 | 0.017 | 0.014 |
| 1300 | r/2 above | 0.69 | 0.19 | 0.053 | 0.020 | 0.014 |

Error falls in proportion to 1 / brightness until it reaches a floor of
0.062 ms (60 s) or 0.013 ms (10 min). The floor is RMS's own frame-time
scatter (2 ms / √1500 frames), not the light.

### The faintest workable glow (`faintest.csv`)

"Workable": at least 90 % of recordings give an answer, and both the typical
error and the stated uncertainty are within the target. Before compression.

| D (px) | centre | effective pixels | 0.1 ms in 60 s | 1 ms in 60 s | 0.1 ms in 10 min | strip: 0.1 ms in 60 s | strip: 1 ms in 60 s |
|---|---|---|---|---|---|---|---|
| 300 | on edge | 31,704 | 1.02 (0.34 σ) | 0.080 (0.026 σ) | 0.24 | 3.90 | 0.30 |
| 300 | r/2 above | 11,525 | 1.64 (0.55 σ) | 0.134 (0.045 σ) | 0.39 | 4.25 | 0.33 |
| 500 | on edge | 88,066 | 0.62 (0.21 σ) | 0.050 (0.017 σ) | 0.15 | 3.00 | 0.24 |
| 500 | r/2 above | 32,015 | 1.02 (0.34 σ) | 0.083 (0.028 σ) | 0.24 | 3.28 | 0.26 |
| 800 | on edge | 225,448 | 0.40 (0.13 σ) | 0.032 (0.011 σ) | 0.10 | 2.37 | 0.19 |
| 800 | r/2 above | 81,959 | 0.63 (0.21 σ) | 0.052 (0.017 σ) | 0.16 | 2.58 | 0.21 |
| 1300 | on edge | 595,324 | 0.25 (0.083 σ) | 0.021 (0.007 σ) | 0.066 | 1.95 | 0.16 |
| 1300 | r/2 above | 216,422 | 0.40 (0.13 σ) | 0.033 (0.011 σ) | 0.11 | 2.08 | 0.17 |

Counts are the peak brightness above the sky; in brackets, as a fraction of
the pixel noise. *Effective pixels* E: the summed glow has the
signal-to-noise of E pixels lit fully at the peak brightness. The faintest
glow goes roughly as 1 / √E: the largest glow on the edge may be 6.6 times
fainter than the smallest one half a radius above. Summing the whole glow
allows a glow 2.6 to 8 times fainter than the 8-row strip on the same glow
(the bigger the glow, the bigger the gain). A 0.1 ms answer needs about 12
to 13 times the brightness of a 1 ms answer, not 10, because the error floor
of 0.062 ms is close to 0.1 ms.

**Sensitivity** (D = 800 on the edge, `sensitivity.csv`): pixel noise 1.5 or
6 counts halves or doubles the counts (the fraction of σ stays 0.14);
global shutter, 15 ms readout, no row noise: no change; rolling shutter not
modelled (one row assumed): about the same for this size, but in a run made
before the modelling was added, D = 1300 on the edge never reached 0.1 ms
(an unmodelled error of about 0.1 ms; that run's tables were not kept); glow in the top-left
corner (a quarter disc): 0.57 counts; 32-row strip: 1.32; reference elsewhere:
1.79; RMS frame-time scatter 1 ms: 0.34, 4 ms: not reached.

**What this does not include:** the video compression (section 6), and RMS's
own changes of offset over time (section 5).

## 4. Question 2: what the glow costs RMS

### How RMS sees one glow pixel (`rms-pixel.csv`)

RMS packs every 256 frames (10.24 s) into four pictures: the brightest value
of each pixel, the frame it happened in, and the average and spread
("standard deviation") of the other values after leaving out the four
largest (`gmn-software-notes.md` (b)1, lines 120-128; source:
`RMS/CompressionCy.pyx`, `compressFrames`). A pixel counts towards a meteor
when its brightest value exceeds its average by more than
3.5 x spread + 12 counts (template `.config`, `[MeteorDetection] k1, j1`;
`RMS/Routines/Image.py`, `thresholdImg` / `applyImgThreshold`).

With the light flashing 2.5 frames in every 25, a glow pixel is lit in about
25 of the 256 frames. Leaving out the top four does not remove them, so they
raise the pixel's average by about a tenth of the peak and, more, its
spread. That raises the threshold: the flashing hides itself, but it also
hides meteors.

| glow at this pixel (counts) | average raised by | spread (no glow 3.98) | brightest raised by | glow pixel passes meteor threshold | meteor must be brighter by |
|---|---|---|---|---|---|
| 1.3 | 0.10 | 4.07 | 0.26 | never | 0.02 mag |
| 3.1 | 0.29 | 4.07 | 1.1 | never | 0.02 mag |
| 7.1 | 0.67 | 4.29 | 4.7 | never | 0.07 mag |
| 10.8 | 0.97 | 4.81 | 8.5 | never | 0.15 mag |
| 16.5 | 1.46 | 5.62 | 14.5 | 0.07 % of blocks | 0.27 mag |
| 25.1 | 2.17 | 7.31 | 23.5 | 1.3 % | 0.46 mag |
| 38.1 | 3.29 | 10.1 | 37.2 | 6.3 % | 0.73 mag |
| 58.0 | 4.99 | 14.8 | 57.9 | 27 % | 1.07 mag |
| 88.2 | 7.57 | 22.2 | 89.4 | 57 % | 1.46 mag |
| 134 | 11.5 | 33.7 | 137 | 80 % | 1.88 mag |

(The spread without glow is 3.98, not 3: RMS subtracts a rounded-down
average in its arithmetic, which inflates the spread. That is RMS's
behaviour as read from its source, reproduced here.)

The fireball detector (`[FireballDetection]`: brightest > 40 counts and
brightest ≥ average + 7 x spread + 5; `RMS/Routines/Grouping3Dcy.pyx`,
`thresholdAndSubsample`) is never triggered by steady flashing below
saturation (`p_fireball_threshold` 0 up to 134 counts; it fires only within a
few counts of 255).

### Each glow, flashing all night, unmasked (`sky-cost.csv`)

| D (px) | centre | at the faintest 0.1 ms glow | 6 counts | 10 counts | 30 counts | 100 counts |
|---|---|---|---|---|---|---|
| 300 | on edge | 0.01 mag, 0 % | 0.06 mag, 0 % | 0.13 mag, 0.34 % | 0.57 mag, 0.48 % | 1.6 mag, 0.55 % (0.26 % white) |
| 500 | on edge | 0.01 mag, 0 % | 0.06, 0 % | 0.13, 0.95 % | 0.57, 1.3 % | 1.6, 1.5 % (0.73 %) |
| 800 | on edge | 0.01 mag, 0 % | 0.06, 0 % | 0.13, 2.4 % | 0.57, 3.4 % | 1.6, 3.9 % (1.9 %) |
| 800 | r/2 above | 0.01 mag, 0 % | 0.06, 0 % | 0.13, 0.8 % | 0.57, 1.4 % | 1.6, 1.8 % (0.7 %) |
| 1300 | on edge | 0.01 mag, 0 % | 0.06, 0 % | 0.13, 6.4 % | 0.57, 9.0 % | 1.6, 10.3 % (4.9 %) |
| 1300 | r/2 above | 0.01 mag, 0 % | 0.06, 0 % | 0.13, 2.1 % | 0.57, 3.8 % | 1.6, 4.7 % (1.8 %) |

Each cell: how much brighter a meteor must be at the glow's middle; the
share of the picture where meteors must be at least 0.1 magnitude brighter;
in brackets, the share of the whole picture taken up by glow pixels that pass
the meteor threshold in an average block. RMS gives up on a whole block when
more than 5 % of the picture passes (`max_white_ratio`, template `.config`;
`RMS/Detection.py`, `checkWhiteRatio`). The largest glow at 100 counts is at
4.9 % on its own, and at 200 counts 7.4 %: RMS would then find no meteors
*anywhere in the picture* in most blocks. All the other rows are in
`sky-cost.csv`.

**(a) Meteor detection.** Below about 7 counts the loss is under 0.1
magnitude everywhere. A slight *gain* is possible in a ring at the glow's
edge, from RMS's rounding (`tables.md` section 4); it is too small to matter.

**(b) Star detection for calibration** uses the *average* picture and looks
for local bumps of more than a set height within 10 pixels
(`RMS/ExtractStars.py`, `extractStars`: maximum minus minimum over the
neighbourhood > `intensity_threshold`, 18 counts in the template, down to 5
in automatic mode). The glow raises the average by about a tenth of its
peak, smoothly: 0.6 counts at 6 counts, 8.6 counts at 100. The steepest
change at the glow's edge over 10 pixels is about 0.15 counts at 6 counts
and about 2.3 counts at 100 counts for the 300 px glow (the sharpest edge),
below the lowest threshold RMS tries (5 counts), so no false stars; real
stars inside the glow sit on a slightly brighter, slightly noisier
background (spread up by about 6 % at 6 counts). Star extraction is unaffected in the simulation. Masking would
cost stars: RMS ignores stars within 5 pixels of the mask edge
(`gmn-software-notes.md` (b)5, lines 263-264).

**(c) The brightest-value picture** (shown in RMS's thumbnails, uploaded
with detections) shows the glow at almost its full peak: +3.6 counts at 6
counts (hard to see against noise of 3), +100 at 100 counts (a bright half
disc in every FF file; picture `glow-D800-too-bright-120counts-ff-maxpixel.png`).

**Can the flash itself be taken for a meteor or a fireball?** With steady
flashing: not below about 15 counts (no glow pixel passes either
threshold); from about 20 counts some pixels pass the meteor threshold in
some blocks. They sit at the same place in many frames, so RMS's line finder
would see a "line" along the time axis; nothing in its line search rejects a
stationary source (`Grouping3Dcy.pyx`, `find3DLines`: only a minimum number
of points and a minimum span of frames, 4 to 6), so false detections of a
stationary object are possible and must be masked. The fireball detector is
not triggered except near saturation. See also section 5 for the light
switching on or off inside a block, which is the real risk.

**Is masking needed?** Not at or below about 10 counts. Above about 15 to 20
counts, yes: mask the disc (pixels at 1 % of the peak or more: 0.32 % of
the picture for D = 300 half a radius above, 0.65 % on the edge, 1.8 / 0.9 %
for 500, 4.6 / 2.3 % for 800, 12.2 / 6.1 % for 1300; `geometry.csv`). A
mask is a picture, so it can follow the disc; a rectangle would waste more.

## 5. Question 3: alternatives

### (i) Flash only for short calibration runs?

**How much does the offset drift in a night?** What the project knows:

- RMS's time for each frame is the computer's clock read once when the
  camera connects, plus smoothed arrival times, minus a fixed latency
  (`gmn-software-notes.md` (b)3, lines 171-189). It is re-read at every
  reconnection, so the offset can jump at each one, and the maintainers
  mention "a slight step error after reconnects" (line 212).
- On the experimental `alpha2` branch, RMS's own authors measured stock
  RMS timestamps against a camera that stamps its own frames: a rate error
  of 13.1 ppm, 20 ms peak to peak over 25 minutes (line 210). If that is a
  steady rate, the offset moves 0.8 ms per minute, 47 ms per hour.
- Issue #1120: over TCP the timestamps were synthetic and drifted (lines
  157-160).
- `timelight` follows a steady drift within a session and reports it; a
  sudden change of 3 ms or less is not always caught (README, "Known limits").

**Unknown:** whether that drift is steady (then a run every N minutes plus
interpolation would follow it) or wanders (then it would not), how often RMS
reconnects on our network, and how big the steps are. A 13 ppm drift that
changed by only 1 ppm over an hour would already move the offset by more
than 1 ms between runs 10 minutes apart if not interpolated.

**What short runs would cost.** The light must be just as bright during a
short run as when it flashes all night (the precision per minute is the
same), so a short run saves sky only for the minutes it is off. And the
blocks where it switches on or off are worse than steady flashing: the few
lit frames are mostly removed by RMS's "leave out the top four" rule from
the average and spread, so the glow stands out (`burst-edges.csv`):

| glow peak | 0.5 s lit in a block | 1 s | 2 s | 3 s | 5 s | whole block |
|---|---|---|---|---|---|---|
| 10 counts | 0 % | 0.1 % | 0 % | 0 % | 0 % | 0 % |
| 15 counts | 0.5 % | 1.6 % | 2.3 % | 1.6 % | 0.9 % | 0 % |
| 20 counts | 8 % | 16 % | 20 % | 18 % | 7 % | 0.1 % |
| 30 counts | 49 % | 92 % | 96 % | 91 % | 70 % | 1.9 % |
| 60 counts | 57 % | 100 % | 100 % | 100 % | 100 % | 28 % |

(share of blocks in which a pixel at that glow brightness passes the meteor
threshold; the fireball threshold behaves alike at about half the rate.) A
30-count glow switched on mid-block makes almost every glow pixel pass, all
within a second or two: a flash event of hundreds of thousands of pixels,
enough to blank the block for meteor detection (white ratio) and a
candidate for the flash and fireball logic. Below 10 counts, switching is
harmless.

**Verdict:** at the recommended brightness the light costs no measurable
sky, so switching it off saves nothing; continuous flashing measures every
session, including the ones that begin after an unplanned reconnection, and
follows any drift. The analyser need not decode the whole night: it can
sample, say, one minute in every ten (`--from`/`--to`), which is a decoding
cost question, not a light question.

### (ii) A much fainter continuous glow, below RMS's notice

The faintest workable glows (section 3) are all far below RMS's notice
(0.01 magnitude). Summing over 10 minutes instead of 60 s allows a glow
about 4 times fainter again for 0.1 ms. **But** section 6: below about
2 to 4 counts the video encoder is likely to distort or delete the glow,
which makes the answer wrong rather than merely less precise. So "fainter"
is limited by compression, not by RMS or the analyser.

### (iii) More or fewer frames lit per second (`pulse-length.csv`)

D = 800 on the edge, peak 0.40 counts (the faintest for 0.1 ms with 100 ms):

| pulse | frames lit | timing error (60 s) | brightest glow RMS does not notice | worst meteor-threshold rate (any brightness) | meteor loss at 10 counts |
|---|---|---|---|---|---|
| 60 ms | 1.5 | 0.103 ms | 12.5 counts | 100 % | 0.06 mag |
| 100 ms | 2.5 | 0.111 ms | 8.2 counts | 88 % | 0.12 mag |
| 180 ms | 4.5 | 0.095 ms | 5.4 counts | 0 % | 0.22 mag |
| 340 ms | 8.5 | 0.127 ms | 3.5 counts | 0 % | 0.36 mag |
| 500 ms | 12.5 | 0.119 ms | 3.1 counts | 0 % | 0.43 mag |

Timing precision hardly depends on the pulse length (the information is in
the two edges of each pulse). A longer pulse raises RMS's average and spread
more, so the "unnoticed" brightness falls, but a bright glow then never
passes RMS's meteor threshold by itself. A shorter pulse is the opposite.
For a faint glow (the recommendation), 60 or 100 ms are best; 100 ms
(2.5 frames, the current rule) is a good middle and keeps the existing
analyser settings. Only if the glow had to be bright and unmasked would a
long pulse (4.5 frames or more) help, at the price of 0.2 to 0.4 mag over
the glow.

### Recommendation

- **Brightness:** peak about **8 counts above the sky** (6 to 10; 2 to 3
  times the pixel noise), set once on the bench with the real camera at
  night settings, by attenuation at the fibre end (current stays ≥ 20 µA,
  `interfaces.md` 9.1).
- **Flashing:** continuous, all night, every second; pulse 100 ms (2.5
  frames).
- **Analysis:** sum the whole glow with its own shape as weights, reference
  from the same rows, readout time told and the row spread modelled; sample
  one minute every few minutes.
- **Mask:** none, as long as the glow stays below about 10 counts. Check
  this on the first real night (section 7, step 6).
- **Size:** any of the four. At the recommended brightness the size makes
  no difference to sky lost (none) and little to precision (all reach the
  floor). If the tip cannot be attenuated reliably, prefer the *smallest*
  glow, because a bright glow costs sky in proportion to its area (0.3 %
  of the picture for 300 px half a radius above, up to 12 % for 1300 px on
  the edge).
- **`TL_EN`:** held high (lights on) all night. Low only for a deliberate,
  logged check, and preferably not during capture. If it must be switched,
  log the time so FF blocks containing the switch can be identified.

## 6. Video compression: does a faint glow survive? (`compression.csv`)

The camera sends H.264; RMS saves exactly that stream; the analyser decodes
it. A glow far below the pixel noise is exactly what an encoder discards as
noise. Our only encoder is openh264 (built into `timelight`), not the
camera's, so this is **indicative only**: a 640 x 360 picture (4K scaled
down 6 times) with a 217 px glow, 60 s, bit rate scaled to 4K by pixel
count, encoded, decoded, summed exactly as at 4K. One recording per cell.

| peak (σ) | 4 Mbit/s | 8 Mbit/s | 16 Mbit/s | 32 Mbit/s |
|---|---|---|---|---|
| 0.5 (0.17 σ) | kept 9 %, **wrong by 14 ms** (claims ±2.4) | 9 %, **wrong by 19 ms** | 21 %, **wrong by 6 ms** | 43 %, **wrong by 2 ms** |
| 1 (0.33 σ) | 29 %, **wrong by 17 ms** | 55 %, **wrong by 12 ms** | 79 %, refused | 95 %, refused |
| 2 (0.67 σ) | 88 %, refused | 93 %, refused | 96 %, refused | 98 %, 1.6 ms off (claims ±0.08) |
| 4 (1.3 σ) | 100 %, refused | 100 %, refused | 100 %, refused | 100 %, 0.63 ms |
| 8 (2.7 σ) | 100 %, 0.45 ms | 100 %, 0.30 ms | 100 %, 0.19 ms | 100 %, 0.12 ms |
| 16 (5.3 σ) | 100 %, 0.36 ms | 100 %, 0.39 ms | 100 %, 0.36 ms | 100 %, 0.16 ms |
| 32 (10.7 σ) | 100 %, 0.18 ms | 100 %, 0.11 ms | 100 %, 0.07 ms | 100 %, 0.02 ms |

"Kept": how much of the light's true brightness change survived. "Refused":
the analyser saw that the brightness was not proportional to the light
(`brightness_response_mismatch`) and withheld the answer, which is the right
reaction. Without compression every cell was within 0.25 ms.

What it shows:

- Below about 2 counts (two thirds of σ) the encoder keeps only part of the
  glow, and keeps more of it in some frames than in others. That bends the
  brightness scale, and the analyser either refuses or, worse, gives an
  answer several milliseconds wrong with a small stated uncertainty. This is
  the "confidently wrong" failure of `interfaces.md` 4, caused by
  compression instead of gamma.
- From about 4 counts the glow is kept whole, and from 8 counts every bit
  rate gave an answer, wrong by 0.1 to 0.45 ms, more than the 0.05 ms it
  claims. `timelight rms` adds 0.12 ms for compression by default; that is
  not quite enough here, but the 1 ms goal is met with a wide margin.
- Higher bit rate helps at every brightness.

**Therefore the recommended peak is about 8 counts, not the sub-count
minimum of section 3.** The camera's own encoder must be tested (section 7);
if it is gentler, a fainter glow becomes possible; if harsher, brighter is
needed, up to about 10 counts before RMS starts to notice.

## 7. Question 4: what to measure on the bench, in order

1. **Sky level and pixel noise at night settings** (exposure 40 ms, the
   chosen gain, noise reduction off): record a minute of a dark scene, or the
   night sky, with RMS's `raw_video_save`; per-pixel average and frame-to-
   frame spread. Also the **row noise** (spread of each row's average across
   frames, minus what pixel noise explains) and whole-frame flicker. All the
   counts in this study scale with the pixel noise; row noise decides how
   the reference must be taken.
2. **Does the camera's encoder keep a faint glow?** With the real camera
   and fibre tip, at the planned bit rate: record 60 s at three
   attenuations giving peaks of roughly 2, 5 and 10 counts. Run
   `timelight rms` with a whole-glow region on each and check the light's
   measured amplitude against an uncompressed reference (a long average of
   lit minus unlit frames from the same stream at high bit rate, or the
   camera's still-picture output if it has one). Gain below 0.98 or a
   `brightness_response_mismatch` means: brighter, or a higher bit rate.
3. **The real glow profile**: an average of many fully lit frames minus
   unlit ones, with the tip in its final place. Gives D, where the centre
   sits, the edge softness, and any cat's-eye clipping by the lens. This is
   also the analyser's weight map.
4. **Attenuation range and stability of the tip**: what peak the light
   gives at 20 µA without attenuation, and how much attenuation is needed
   for about 8 counts; then whether that stays put from −20 °C to +50 °C.
5. **Readout time** of the IMX678 at 25 fps (second light at the bottom edge,
   or the sensor's row time × rows); the analyser needs it to model the
   rolling shutter across a tall glow.
6. **First real night, unmasked:** run RMS normally and check its FF files
   over the glow: average raised by about a tenth of the peak, spread barely
   raised, no detections centred on the glow, no blocks rejected as too
   white. This replaces section 4's re-implementation with RMS itself.
7. **Camera temporal noise reduction off** (check, do not assume): with it
   on, a single lit frame would leak into the next ones.

## 8. What RMS source was read

`CroatianMeteorNetwork/RMS`, branch `prerelease`, commit
`b680dd842370634647d46870444caab6ca57d5b9` (the commit
`gmn-software-notes.md` used), read on 2026-11-26 through the web as
untrusted data. Line numbers were not obtained for these; the functions are:

- `.config` (template): `[MeteorDetection]` k1 3.5, j1 12, max_white_ratio
  0.05; `[FireballDetection]` k1 7.0, minimal_level 40 (j1 not set there:
  code default 5 from `RMS/ConfigReader.py`); `[StarExtraction]`
  intensity_threshold 18, neighborhood_size 10.
- `RMS/CompressionCy.pyx`, `compressFrames`: top four values left out of
  mean and spread; mean rounded down; spread from Σx² − Σx·mean over n−5,
  rounded down, at least 1.
- `RMS/Routines/Image.py`, `thresholdImg`, `applyImgThreshold`: max − ave >
  int(k1·std + j1); masked pixels set to false.
- `RMS/Detection.py`, `getLines`, `checkWhiteRatio`: a block is skipped when
  passing pixels exceed `max_white_ratio` of the picture.
- `RMS/Routines/Grouping3Dcy.pyx`, `thresholdAndSubsample` (fireball
  threshold above), `find3DLines` (no test for a stationary source; minimum
  frame span `line_minimum_frame_range`).
- `RMS/ExtractStars.py`, `extractStars`: average picture, local
  maximum − minimum over the neighbourhood against `intensity_threshold`;
  mask eroded by 5 pixels.

These were read through a summarising web tool, not as raw files, so small
details (for example whether a division is whole-number) should be checked
against the source before anything depends on them.

## 9. What changed in the code

- `src/glow.rs` (new): the glow model, the analyser's weighted sum and its
  noise, the rolling shutter per row, RMS's FF statistics and thresholds per
  pixel, example pictures. 6 unit tests.
- `src/sim.rs`: `SimParams::glow` (off by default; existing behaviour and
  random numbers unchanged when off).
- `src/estimate.rs`, `src/model.rs`: `Settings::row_profile` (empty by
  default = as before) lets the estimator model a light spread over many
  rows under a rolling shutter. 1 unit test.
- `src/glowstudy.rs` (new): the `glow-study` command. 3 unit tests.
- `src/main.rs`: the `glow-study` subcommand.
