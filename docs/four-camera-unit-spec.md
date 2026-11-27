# Four-camera directional unit — specification, draft 0.1

> **Changed on 2026-11-26 (owner decision 13): the first build uses 8 mm
> lenses, facing north, centre line about 40° up.** Where this document says
> 6 mm, read the figures below instead. Everything else stands until the next
> full revision.
>
> | | 6 mm (as written below) | 8 mm (now decided) |
> |---|---|---|
> | Sky covered | about 120° × 70° | about 97° × 51° |
> | Sharpness | 1.15 arcmin per pixel | 0.86 |
> | Camera angles | ±28.6°, ±15.8° | turn ±23.3°, tilt ±12.1°, 6° overlap |
> | Lowest view | about 15° | about 15° along the centre line |
> | Starlight per lens vs the standard GMN lens | about 0.7× | about 1.6× at f/1.5 |
> | Window clear opening | 25–35 mm | about 40–45 mm |
> | Lens | small screw-in type, $49 | larger "C-mount" type, about $149–165, threaded into the nose |
>
> Also from the first build round (see `../DECISIONS.md`): video must be
> H.264; the head needs the highest class of cable power; the helper computer
> needs a heated compartment or a narrower temperature range; the GPS
> receiver is the u-blox MAX-M10S.

> **Changed on 2026-11-26 (owner decision 15): the first unit is designed for
> −20 °C to +50 °C, with no heated compartment.** Where this document says
> −30 °C, read −20 °C for the first unit. The helper computer is the
> Raspberry Pi Compute Module 5 (rated −20 to +85 °C). The layout of the box
> and its wiring is in `../hardware/enclosure-and-wiring.md`.

2026-11-26. First draft, written from the research report and the owner
decisions in `../DECISIONS.md`. **Nothing here has been built, bought or
measured.** Figures marked *(estimate)* or *(arithmetic)* are mine, not from a
published source.

## 1. What this unit is

An outdoor camera head that watches one large patch of night sky with four 4K
video cameras, for people whose view is limited or who want sharper coverage in
one direction. It records meteors and fireballs for the Global Meteor Network
(GMN), keeps accurate GPS time, and carries four extra sensors. A supplied
computer sits indoors; one network cable joins the two.

It is also the proving ground for the seven-camera dome: the camera, window,
clock, wiring and sensors proven here are reused there.

## 2. Design choices A to G

**All seven were accepted by the owner on 2026-11-26.**

| | Proposal | Why | The alternative |
|---|---|---|---|
| A | **First build uses 6 mm lenses, four cameras in a two-by-two block**, covering about 120° wide by 70° tall, at about 1.15 arcminutes per pixel *(arithmetic)*. The front "nose" that sets the camera angles is a separate part, so a wider nose can follow. | This is the "more detail in one direction" unit. It is more than twice as sharp as a standard GMN camera and covers more sky than one. | 4 mm lenses: about 165° by 103°, nearly half the sky, at about 1.7 arcminutes per pixel. Wider but less sharp. |
| B | **Buy samples of two or three different 4K camera boards before committing to one.** First candidate: the IMX678 network board listed at about $55. | No 4K board has published meteor results. GMN found that two boards with the same sensor can perform very differently at night. | Commit to one board unseen. |
| C | **Put a small helper computer inside the outdoor head.** The main computer stays indoors as you decided. | The fast camera, GPS clock, light meter and cloud sensor all need something local to plug into; they cannot run down one long network cable by themselves. Adds about 5–8 W of heat *(estimate)*. | No helper computer: the fast camera drops out of the first version. |
| D | **Fast bright-event camera: start with the $50–64 Raspberry Pi global-shutter camera as an experiment**, and get a price for the camera used in the published research. | The published camera has no stated price. The cheap one has never been tried on meteors, so this is a test, not a promise. | Go straight to the published research camera once priced. |
| E | **One spectral camera**, the same 4K board with a 6 mm lens and a 600 lines/mm grating, aimed at the middle of the block. | One is enough to learn what a backyard site yields. About 0.56 nanometres per pixel *(arithmetic, if the lens is sharp enough)*, finer than the published professional systems. | Two spectral cameras with gratings turned at different angles, to catch more meteors cleanly. |
| F | **No moving sun flap on the first unit.** Use fixed sun-and-rain lips and sensible pointing, and inspect the cameras for sun damage. | GMN's cameras run fixed with no shutters, the research found no measured sun-damage data, and moving parts are what fail outdoors. This revises my earlier suggestion of a flap. | Fit a motor-driven flap that closes in daylight. |
| G | **Design for −30 °C to +50 °C and for heavy rain and dust (rating IP66).** | Covers most places people live. Hotter or colder sites would need a variant. | A narrower range, cheaper to build. |

Two things I need from you that are not yes-or-no:

- **A parts-cost target for this unit.** See section 10: with all four extra
  sensors it lands near the dome's budget.
- **Where the first unit will be tested.** It needs existing GMN cameras within
  range so its meteors can be matched to theirs.

## 3. Already fixed by your decisions

- Assembled product, not a kit (decision 1).
- This unit is built before the dome (2).
- GMN's software used as it is, plus a small add-on program of ours (3).
- A flat glass window for each camera (5).
- 4K camera boards, no older reference camera (6, 9).
- Light meter, fast bright-event camera, cloud sensor and spectral camera all
  in the first version; GPS timing standard (7).
- Supplied computer, indoors, one cable to the head (8).

## 4. Performance targets

| Target | Value | Where it comes from |
|---|---|---|
| Sharpness | About 1.15 arcminutes per pixel | Arithmetic for proposal A. Standard GMN cameras are about 2.5–3. |
| Sky covered | About 120° × 70° | Arithmetic for proposal A, with about 8° overlap between cameras. |
| Lowest view | At least 15° above the horizon | GMN leaves sky below 20° out of its rate work; also keeps neighbours out of view. |
| Frame rate | 25 frames per second at full 4K | GMN and AllSky7 both run at 25. Must be confirmed for each board. |
| Faintest stars | At least magnitude +6 | Matches the standard GMN camera (+6.0 ± 0.5). Unknown for 4K boards. |
| Star-position fit | 1 arcminute or better | Matches GMN's published figure. |
| Frame time known to | 1 millisecond (goal); 10 milliseconds (minimum) | The Desert Fireball Network's meteorite-search requirement is 0.01 s or better. AllSky7 is off by up to 0.3 s. |
| Weather | IP66, −30 °C to +50 °C | Proposal G. |
| Cable | One network cable, up to 100 m | Standard limit for power over a network cable. |
| Radio | None. Wired only | Avoids the European radio and radio-cybersecurity rules. |
| Service | Any one camera can be swapped without moving the others | So one failure does not mean recalibrating everything. |

## 5. Sky coverage and lenses

Field of view and sharpness for the first-candidate sensor (IMX678: 3840 × 2160
pixels, each 2.0 thousandths of a millimetre). All values are arithmetic from
the lens focal length; cheap lenses often come out a little wider than marked.

| Lens | One camera sees | Sharpness | Four in a block see |
|---|---|---|---|
| 4 mm | 88° × 57° | 1.7 arcmin per pixel | about 165° × 103° |
| **6 mm (proposed)** | **65° × 40°** | **1.15** | **about 120° × 70°** |
| 8 mm | 51° × 30° | 0.86 | about 97° × 54° |

For proposal A the four cameras are angled about 29° left and right and 16° up
and down from the unit's centre line *(arithmetic)*. With the centre line aimed
about 50° above the horizon, the view runs from about 15° to about 85°.

Three cautions about 4K that the first unit has to settle:

- **The lens may be the limit, not the sensor.** Pixels this small need a lens
  made for 4K and for this larger sensor size. Many cheap fast lenses are
  neither. If the lens blurs a star across several pixels, the extra sharpness
  is lost. No prices or quality reports were found for suitable lenses.
- **Smaller pixels may see fewer faint, fast meteors.** GMN's own equations say
  a meteor's light is spread over more pixels as sharpness increases. Stars
  should be unaffected. How large the loss is in practice is unknown.
- **The row-by-row readout must be corrected.** Published work says the
  correction is needed at this sharpness for speeds to be right to within a few
  percent. Whether GMN's software applies it correctly to a new board has to be
  checked with the GMN team.

## 6. What is in the outdoor head

1. Four 4K camera boards, each with its lens, behind its own flat glass window.
2. One spectral camera: a fifth identical board with a grating in front of the
   lens, behind its own window.
3. One fast bright-event camera behind its own window.
4. The light meter behind its own small window.
5. The cloud sensor and a rain sensor, each in its own opening to the air.
6. A GPS receiver with its antenna.
7. A small timing light (LED) at the edge of each camera's view.
8. The helper computer (proposal C) and a small controller chip for the light
   meter.
9. A network switch joining the cameras and helper computer to the one cable.
10. A power converter that takes power from the network cable.
11. A fan, a heater, a temperature-and-humidity sensor, a breather vent and a
    desiccant cartridge.

## 7. Timing

- The GPS receiver puts out a pulse at the exact start of every second.
- The helper computer uses that pulse to keep its own clock right and passes
  the time to the indoor computer over the cable. A published setup of this
  kind held a computer clock within about 20 millionths of a second; over our
  cable it should stay well under a millisecond *(estimate, to be measured)*.
- The timing lights are wired straight to the GPS pulse, with no software in
  between. Each camera sees its light switch on at the start of each second, so
  the delay between "the camera took this frame" and "the computer received it"
  can be measured for every camera. This delay is what left AllSky7 up to
  0.3 seconds out.
- The timing light is my proposal. A 2026 paper asked for something like it,
  but no network has published a working one, so it has to be proven.
- The light meter's readings are stamped using the same GPS pulse.

## 8. Extra sensors

**Light meter.** Follows the published open design: one light sensor read
through a part that compresses a very wide brightness range, so a fireball
far brighter than the full Moon does not overload it. Changes from the
published design: GPS time-stamping, and at least 2,000 readings a second
(the published one took 1,000) to stay clear of streetlight flicker.
Published parts cost: under €100.

**Fast bright-event camera.** Records very bright fireballs many times faster
than the main cameras and adjusts itself as the fireball brightens, so the
peak is not lost. The published version covered brightness from Venus-like to
far brighter than the full Moon. Our first attempt uses a much cheaper camera
(proposal D) and may not reach that.

**Cloud sensor.** An infrared thermometer that compares the sky's temperature
with the air's: a clear sky reads much colder. It cannot work through glass,
so the sensor's own metal face looks out through a sealed port, with a rain
sensor beside it. GMN's software already judges clear sky from how many stars
it sees; this sensor is a second opinion that also works at dusk and dawn.

**Spectral camera.** A grating in front of the lens spreads each meteor's
light into its colours, which shows what it is made of (mainly sodium,
magnesium and iron). Expect a handful to a few tens of usable results a year
at one site *(estimate)*. Free published software handles the calibration.

## 9. Housing, windows, moisture, power

**Housing.** For the first units: a bought-in weatherproof metal box for the
body, with a custom machined front nose that holds the cameras at their
angles. This is how the Desert Fireball Network built theirs (about six hours'
assembly each). Light-coloured outside, matt black inside, with a black shade
around each lens. Any infrared lamps on the camera boards are removed.

**Windows.** Each window sits square to its camera, recessed under a lip that
sheds rain and blocks high sun. About 25–35 mm clear opening for 6 mm lenses
*(arithmetic)*. Coated glass; the water-shedding coating is treated as a
wearing part, since one published array's coating degraded within a year.

**Moisture.** The fan blows the electronics' waste heat across the inside of
the windows, as the Desert Fireball Network does. A small heater switches on
only when the glass is near the dew point. A breather vent stops the daily
warm-cool cycle sucking damp air past the seals. The desiccant cartridge is
replaced at each service.

**Mounting.** A rigid bracket for a wall or pole with marked tilt and compass
settings. Aimed about 50° up, toward a region other GMN cameras also watch.

**Power** *(all estimates)*. Five camera boards about 20 W, helper computer
5–8 W, switch 3–5 W, fast camera and sensors about 4 W, heater up to 15 W when
on. About 35 W typically, about 50 W at worst. That needs the higher-power
kind of network-cable power (51–71 W available at the head); converters for it
were found at $69–172.

**Indoor computer.** Probably a small Intel-class PC (these idle at 6–12 W).
No published GMN setup at 4K was found, so whether such a PC can keep up with
five 4K streams is unknown and must be measured before a model is chosen.

## 10. Cost picture

Only prices found in the research are listed. None is a quote.

| Part | Price found |
|---|---|
| Five 4K camera boards (four plus spectral) | about $275 at $52–57.50 each, overseas marketplace, unverified |
| Grating | $105–126 |
| GPS receiver | about $36–46 |
| Light meter parts | under €100 (2019 paper) |
| Fast camera (cheap experiment) | $50–64 |
| Power converter for the cable | $69–172 |
| **Subtotal of priced parts** | **about $650–800** |
| Not priced: six lenses, seven windows, housing and machined nose, helper computer, switch, heater and fan, cables, mount, indoor computer, assembly labour | — |

**Superseded 2026-11-26:** the priced list in `sample-shopping-list.md` puts
one complete unit at about $1,900–3,600 in parts. The estimate below was too
low and is kept only as a record.

My estimate is that parts for this unit with all four extra sensors come to
roughly **$1,000–1,400**, before the indoor computer and labour. That matters
for the dome: seven 4K cameras plus the same sensors would probably exceed the
$1,000–1,500 you set for it. Real quotes are needed before either number is
relied on.

## 11. What the first unit has to prove

| | Question | How it is answered |
|---|---|---|
| T1 | Does the chosen 4K board deliver 25 frames a second at full 4K, with settings that can be locked for night use? | Bench test of sample boards. |
| T2 | How faint a star does it record, and how sharp are star images across the view? | A clear night with each sample board and lens. |
| T3 | Do star positions fit to 1 arcminute or better after calibration? | GMN's calibration tool on the same footage. |
| T4 | Does GMN's software run on 4K video from this board, and will GMN accept the data? | Ask the GMN team; trial run. |
| T5 | Can the indoor computer keep up with five 4K streams? | Measure on a candidate PC. |
| T6 | Does the timing light give frame times to 1 millisecond? | Compare against a second, independent timing check. |
| T7 | Do meteors match those seen by nearby GMN cameras, at a similar or better rate? | Several weeks on the sky at the test site. |
| T8 | Do the windows stay clear through dew, frost and rain without the heater running all night? | Outdoor soak test across seasons. |
| T9 | Does the light meter record the full Moon and lightning without overloading, with correct time stamps? | Outdoor test; calibrate on the Moon. |
| T10 | Does the cheap fast camera record anything useful on bright events? | Outdoor test; compare with the main cameras. |
| T11 | Any sun damage after a summer with no flap? | Inspect images and boards at intervals. |

## 12. Not covered in this draft

- Regulatory testing and paperwork for selling assembled units.
- Licence for the published design files.
- The add-on program's detailed design.
- Drawings. This draft fixes what the unit must do and contain, not its shape.
- The seven-camera dome.
