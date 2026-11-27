# Notes on `docs/interfaces.md` (version 0.7) from the glow study

2026-11-26. Things the glow study (`STUDY-timing-light-glow.md` in this
folder) shows to be wrong, out of date or missing in `interfaces.md`.
`interfaces.md` itself has not been edited. Everything below rests on
simulation; RMS was not run. Numbers refer to the tables in this folder.

## Wrong or out of date

1. **Section 4, "a short, wide strip along the top edge (few rows tall), so
   it has one well-defined row position."** For a soft glow hundreds of
   pixels across, summing the *whole* glow, each pixel weighted by how bright
   the glow is there, lets the light be 2.6 to 8 times fainter than an
   8-row strip on the same glow, for 0.1 ms or 1 ms in 60 s
   (`faintest.csv`). The "one row position" worry is handled by telling the
   analyser how the summed light is spread over rows (it now models the
   rolling shutter across the glow, `Settings::row_profile`). Without that
   modelling a tall sum adds an error of about 0.03 to 0.1 ms that the
   stated uncertainty does not include (for the 1300 px glow, 0.1 ms in
   60 s was then out of reach). Suggested wording: "The analyser sums the whole glow with
   the glow's own shape as weights, told the sensor readout time; a strip is
   the fallback when the glow is bright."
2. **Section 4, "Two rectangles are recorded per camera: the strip the
   analyser measures, and a larger one masked out of GMN's detection."**
   (a) The analyser's region is now a weight map, not a rectangle: record a
   short daytime or bench picture of the glow (an average of many lit frames
   minus unlit ones) per camera and derive the weights from it. (b) Whether
   anything needs masking depends on the glow's brightness: at the
   brightness the study recommends (peak about 8 counts above the sky), a
   meteor in the glow must be under 0.1 magnitude brighter to be detected,
   no glow pixel passes RMS's thresholds, and nothing needs masking; above
   about 15 to 20 counts the glow must be masked (`sky-cost.csv`). (c) `mask.bmp` is a picture, so the mask can follow the
   disc's shape; it need not be a rectangle, which would waste the corners.
3. **Section 9.1, "Timing-light current ... reduce brightness at the fibre
   end, not with the current."** Right in principle, but the size of the
   reduction is now known to be large: the recommended glow is about 8
   counts above the sky at its peak (2 to 3 times the pixel noise; window
   about 6 to 10), while a 20 µA LED into a fibre a few centimetres from the
   lens may well saturate the picture. The tip needs an attenuation that can be set
   over a wide range (orders of magnitude) and then fixed: a neutral filter
   or a diffuser stack at the tip, or an adjustable gap. This is a
   requirement on the tip design (10.2), not stated anywhere.
4. **README / section 4 implied precision "about 0.1 ms in 60 s".** The
   `rms` command adds a compression allowance of 0.3 % of the exposure
   (0.12 ms at 40 ms) to every stated uncertainty, so through `rms` no
   stated uncertainty can be below about 0.12 ms whatever the brightness.
   Separately, RMS's own timestamp scatter (2 ms assumed) alone gives
   0.05 ms in 60 s. "0.1 ms in 60 s" is therefore a statement about the
   light, not a deliverable of the whole chain; the deliverable is 1 ms in
   60 s, or 0.1 ms over about 10 minutes.

## Missing

5. **What `TL_EN` does during the night.** Section 9.1 defines the line and
   its resting state (lights flashing); section 9.3 says only that the lights
   are left on at shutdown. Proposed: `headctl` holds `TL_EN` high all night
   (continuous flashing at the faint recommended level). It goes low only for
   a deliberate, logged check (a `hub_event` record), and otherwise never
   toggles during RMS's capture: switching a light of more than about 15
   counts on or off part-way through an FF block makes it stand out as a
   single bright event (`burst-edges.csv`). Short calibration runs instead
   of continuous flashing save no sky at the recommended brightness and
   miss sessions that start after an unplanned reconnection. If a calibration-run scheme
   is ever used instead, the switch times must be logged so they can be
   matched to FF blocks.
6. **Pulse length rule (section 4)** says "a whole number of frame periods
   plus about half". Add: at least 2.5 frames (100 ms at 25 fps). RMS leaves
   out the four brightest frames of every 256 when it computes its average
   and spread, so a light lit in very few frames looks more like an event;
   longer pulses make a bright glow less detectable as an event but raise
   the average more (`pulse-length.csv`). G1's pulse length is set in the
   GPS receiver's configuration (u-blox time pulse), so it is a setting, not
   a hardware change; record it.
7. **Camera noise reduction.** Section 3 should say: temporal ("3D") noise
   reduction in the camera must be off. It blends each frame with earlier
   ones, which smears the flash in time and moves the measured time; it
   would also smooth away a faint glow. (GMN's own settings turn it off,
   `gmn-software-notes.md` 8, but our interface does not require it.)
8. **Bit rate and the faint glow.** Section 3 prefers a fixed bit rate but
   gives no number. With the openh264 encoder (not the camera's), a glow
   below about 2 counts was partly deleted by compression and gave answers
   wrong by 2 to 19 ms with small stated uncertainties; from 4 to 8 counts
   it survived, with errors of 0.1 to 0.45 ms (`compression.csv`). This
   sets the lower limit of the glow's brightness and is the main open
   question; the "confidently wrong" warning in section 4 should name
   compression of a too-faint light as a second cause, next to gamma. Add to
   section 8, known unknowns: the sky's level and noise at night settings,
   the glow's real profile, and how much of a faint glow the camera's
   encoder keeps at the chosen bit rate.
9. **Section 10.2 asks "how much sky is lost to it (including what GMN's
   software would have to mask)".** Answered in `geometry.csv` and
   `sky-cost.csv`: the disc covers 0.3 % (300 px, half a radius above) to
   12 % (1300 px centred on the edge) of the picture to 1 % of its peak; at
   the recommended brightness nothing needs masking; a bright glow costs
   that whole area, and the largest glow at 100 counts or more would make
   RMS discard whole FF blocks (passing pixels near or above its 5 %
   `max_white_ratio`) unless masked.
10. **The analyser record (section 5)** should say which region method was
    used (`weighted glow` or `strip`) and the row the light was referred
    from, since the readout correction now uses a weighted row.

## Found in the analyser while doing this (not in `interfaces.md`)

- The estimator's convergence tolerances are partly absolute: the same
  recording with all brightness values multiplied by 100 failed to give a
  result (`phase_did_not_move`) at very high signal-to-noise, while the
  unscaled one was fine. Real data are in counts, so this does not bite
  today, but it should be made scale-free.
