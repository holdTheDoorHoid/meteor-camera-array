# Notes and findings: mount (BRACKET, SHIELD, ARM)

2026-11-26. Written while designing `mount.scad`. Plain-language summary of what
was decided, what was found, and what is wrong or unclear in the inputs.

## Decisions taken in the design, and why

1. **Positive lock by a vernier row of holes and one pin each side.** Trunnion
   holes every 5°, cheek holes every 6°, both 140 mm from the pivot: at each
   whole degree from 20 to 70 exactly one pair lines up (`check.py` confirms all
   51). A friction clamp alone can creep under vibration and daily heating; the
   pin cannot. The pivot bolts and a bolt in a curved slot clamp the joint so the
   pin's small play does not rattle. A tangent screw was considered and dropped:
   it needs turned parts, not laser-cut plate.
2. **The pivot sits behind the box, and the cheeks hang down to the pole.** The
   head's centre of mass is 98 mm in front of the pivot, so weight moments are
   small (10 N·m at 20°). The hole arcs had to go behind the pivot: anything on
   the cheeks in front of the pivot would hit the box at some elevation.
3. **Pole clamp = two laser-cut V plates and four M8 bolts, not U-bolts.** A
   U-bolt sized for a 60 mm pole cannot reach round a 38 mm pole through the
   same holes. Two Vs close on any pole from 38 to 60 mm. The Vs had to be kept
   shallow (25 mm) so the two plates do not meet before gripping a 38 mm pole;
   at 60 mm the pole touches near the end of the V faces.
4. **The arm is fixed to the cheek, which does not tilt.** So the rain sensor and
   GPS stay level at every elevation. The post lifts them to 100 mm above the
   pivot and 365 mm to the side, clear of the head, the drips and the views.
5. **The shield is held by clips on the box plate,** never through the sealed box,
   and stops flush with the lid's front, 15 mm off the box. Front, back and
   bottom are open, so air can rise through the gap. It runs off water to the
   back, away from the lid joint.
6. **The wall version reuses the pole parts on a short stub of tube.** That is the
   only way found to keep "any direction" on a wall with flat plate.
7. **Aluminium 5052-H32 throughout,** to avoid two different metals touching the
   die-cast box.

## What could and could not be found about the box's mounting holes

- Hammond's own part page for the 1590Z233 refused the request (HTTP 403). As
  instructed, it was not worked around. The maker's PDF drawing exists
  (`hammfg.com/files/parts/pdf/1590Z233.pdf`), but fetching it would save a
  file to disk, so it was not opened.
- A third-party catalogue page also refused (403).
- From search results only: Hammond says its sealed boxes have mounting holes
  outside the sealed area; it sells a stainless pole-mount kit (PMB series) for
  the 1590Z family; a distributor's table maps the sister box 1590Z235 to kit
  PMB180200KIT1 with **M6 × 40** screws. Whether that kit tilts, and the hole
  positions on the 1590Z233, were **not found**.
- So the four holes stay as **named placeholders** at the top of `mount.scad`
  (202 × 252 mm, M6, centred). Everything else on the box plate follows from them.

## Problems in the specification or the layout (not edited, reported here)

1. **The cloud sensor points along the boresight, but head-electronics.md 7.1 says
   point it near the zenith.** The nose's S1 port is at turn 0°, tilt 0°. At 20°
   elevation it would look at sky 20° above the horizon, where haze and warm air
   read as cloud. The mount does not change this. (The field-of-view check used a
   90° cone as asked; the chosen part's field is 35°.)
2. **The 9 kg design weight covers the head only.** The mount adds about 6.7 kg
   (plates 5.7, fixings 0.45, sensors and shade 0.5). The pole and its footing
   carry about 16 kg plus wind. Whoever specifies the pole needs that figure.
3. **"Elevation readable to 1°" is relative to the pole.** The scale and pins set
   the angle between head and pole. A pole that leans changes the true elevation
   by the same amount. The README asks for an inclinometer check on the nose plate.
4. **"Fits a flat wall with four fixings" and "any direction" do not both hold
   on a wall.** With the stub 296 mm out from the wall, everything clears the wall
   over a 215° range of aim directions, limited by the 400 mm sensor arm (see
   `check-results.md` section 7). Moving
   the arm to the other cheek mirrors the range.
5. **"Largest face" for the wind figure grows with the shield,** 230 × 280 mm becomes
   264 × 297 mm. The calculation uses the bigger area.
6. **The base's mounting holes are probably reached only with the lid off.** That
   suits the build order in `enclosure-and-wiring.md` section 10 (base on the
   bracket first, then the working assembly), but it means the box plate cannot
   be refitted without removing the working assembly. Confirm on the real box.
7. **The box's bonding stud is not drawn in the layout model.** Its position is
   needed for the first braid; the mount's service tab is placed beside the
   feed-through row.
8. **Outside cable lengths are not in the cable list.** Rain/air sensor lead
   about 1.2 m and GPS coax about 1.6 m outside the box, including a 300 mm loop
   across the tilt joint. The coax loss for 1.6 m of thin coax is small but should
   be counted.
9. **F1's field of view is not fixed** (no lens chosen). Checked only that
   everything of the mount is behind the nose plate's face (92° or more from its
   axis), which any lens satisfies.

## Things noticed that someone should check

- Thin-wall 38 mm poles could dent under the clamp at the suggested bolt torque.
- The saddle and rear clamp have folds close together; ask the service whether
  their brake can make them in 6 mm, or split the saddle into two angles.
- Mount mass is high for its job (trunnions 0.64 kg each, cheeks 0.61 each). The
  strength checks show safety factors of 3 or more in plate; lightening holes
  could cut 1 kg but would lower the stiffness that keeps the aim under gusts.
- The GPS antenna loses about 5 % of the sky above 10° to the head at the worst
  elevation. If a timing receiver struggles, a taller post is easy.
