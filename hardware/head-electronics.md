# Outdoor head electronics, draft 0.1

2026-11-26. First electronics design document for the outdoor head of the
four-camera unit. **This is a design on paper.** No schematic has been drawn, no
board laid out, nothing bought, nothing measured.

Read first: `../DECISIONS.md` (owner decisions, not reopened here),
`../docs/four-camera-unit-spec.md` (what the unit must do) and
`../docs/interfaces.md` (names and conventions used below).

How to read the numbers:

- A figure followed by a source tag such as **[S3]** comes from that source,
  listed in section 15.
- *(estimate)* means my own working or judgement. *(arithmetic)* means it is
  calculated from sourced figures, with the working shown.
- **Not confirmed** means I looked and could not settle it.
- **Bench** means a desk measurement is needed because datasheets do not settle
  it. Section 12 collects these.

---

## Corrections after the second build round (2026-11-26)

Found while the light meter software and the nose model were being built.
These override the text below where they differ.

- **Light meter controller clock (section 6.6).** The 153.6 MHz system clock
  asked for there is above the Pico 2's 150 MHz rating. Use **76.8 MHz**;
  dividing by 10 still gives the converter exactly 7.68 MHz.
- **Converter delay (section 6.6).** The fixed delay through the converter's
  filter works out to about **0.317 ms** at this setting. It must be measured
  on the bench.
- **Pulse pin.** The buffered pulse to the light meter (`PPS_L1`) goes to
  Pico pin **GP22**; the converter is on SPI0. Neither was assigned before.
- **Stray light.** The Pico's own indicator light must be off or covered so it
  cannot reach the photodiode.
- **Section 6.3.** The statement that a flare's decay is stretched by "tens of
  ms" does not follow from the bandwidth figures in the same section. Treat it
  as unsettled until measured.
- **Windows and airflow (section 8).** In the nose model each lens sits in its
  own closed pod behind its window, so a fan cannot blow across the inside of
  the windows. Window clearing has to rely on the heater rings.
- **Lens set.** The owner chose 8 mm lenses (decision 13) after this document
  was written; window sizes and heater ring sizes follow the 50 mm windows.

## Changes after owner decision 15 (2026-11-26): −20 °C, no warm bay

The owner chose to design the first unit for −20 °C to +50 °C with parts
rated for it and no heated compartment. These override the text below.

- **HUB is a Raspberry Pi Compute Module 5** (rated −20 to +85 °C) on a
  carrier board, not a Raspberry Pi 5. Same main chip, so sections 4 and 5
  (pulse input, time service) stand as written, unverified on hardware.
- **Dropped from the first unit:** the warm bay, the 15 W bay heater
  (`HEAT_BAY`), the cold-start lock-out that held the HUB's 5 V off, and the
  bay's summer air-exchange vent (sections 3.6, 8.1 second half, 8.3 item 2).
- **Kept:** the window heaters (`HEAT_EN`, about 7 W), the over-temperature
  cut-out in series with them, the watchdog, the per-camera power switches.
- **Power (sections 3.1–3.3).** Without the bay heater, case C disappears and
  case D falls from about 77 W to about 60 W at the cable end *(arithmetic:
  69 − 15 = 54 W of loads, ÷ 0.9)*. That is between the lower class (51 W) and
  the highest (71 W). If the window heaters are held off while the cameras
  start, the worst case is about 52 W *(arithmetic: 47 ÷ 0.9)*, still a
  little over the lower class on these estimates. The camera boards' real
  draw is the largest unknown. So: keep the cable, the indoor power sender
  and the surge protector at the highest class, and choose the head's
  converter after bench step 1.
- **Switch.** A consumer switch (0 °C) is not acceptable outdoors; the switch
  must be rated to −20 °C or colder.
- **New binding limit: summer.** With about 31–38 W inside a sealed box the
  inside runs roughly 9–22 K above outdoor air *(estimate from section 3.6)*,
  before sunlight on the box is counted. At +50 °C outside that is about
  +59 to +72 °C inside. Parts rated only to +60 °C (the Tamron lens, the
  rain sensor, the Hamamatsu photodiode) are then at or over their limit.
  A sun shield and a light-coloured metal box matter more than they did.
- Layout, cable list and the per-part temperature table are in
  `enclosure-and-wiring.md`.

---

## 0. Summary of conclusions

1. **Specify IEEE 802.3bt Type 4 (about 71 W at the head), not Type 3 (about
   51 W).** Steady night running fits inside Type 3, but a cold start with
   heaters, or camera start-up peaks with heaters on, does not. Both PoE
   splitters on the shopping list are Type 3 devices, so one of them cannot
   draw Type 4 power even from a 90 W injector. A Type 4 splitter exists
   (Planet IPOE-176S, 12 V up to 6.8 A, 70 W, −40 to +75 °C [S20]). Its price
   was not found.
2. **The Raspberry Pi 5 is rated 0 °C to 70 °C [S9]**, not −30 °C. So do
   three things. Put the HUB and the switch in a small insulated **warm bay**
   inside the box. Add a **hardware cold-start interlock** that keeps the
   HUB's 5 V supply off until the bay is warm. Run the bay heater from a
   thermostat, not from software. Several other parts also stop short of
   −30 °C: the Hamamatsu photodiode (−20 °C [S5]), the Pico 2 board (−20 °C
   [S13]) and any consumer network switch (0 °C [S23]).
3. **Timing lights.** Buffer the GPS pulse once, then give each of its users
   its own driver output. Each LED gets a transistor current sink with a
   trimmer, set to microamps. The delay this adds is well under 0.1 ms, and
   nearly all of it is a fixed offset that can be measured. **I recommend one
   board of five LEDs in the warm bay, feeding plastic optical fibres to the
   five camera shades.** The alternative is a bare LED in each shade.
4. **Optics warning.** An LED or fibre end a few centimetres from the lens is
   badly out of focus. It makes a soft blob roughly 200 to 1,000 pixels across,
   not a "small patch" (section 4.6). It still works for timing, but the
   wording in `interfaces.md` should change, and the blob must be kept off the
   star field.
5. **Time service:** gpsd plus chrony with the kernel pulse-per-second driver
   on a Pi 5 GPIO is a known, working combination. Expect the HUB to hold
   about 1 µs of GPS time and BASE to hold tens of microseconds over one switch
   *(estimate)*. Both are far inside the 1 ms goal.
6. **Light meter:** keep the published chain: a large silicon photodiode, the
   **ADL5304** logarithmic amplifier and an ADS1255/1256 converter. Run the
   converter at 2,000 samples a second with its clock supplied by the Pico 2,
   so that all sample timing comes from one crystal. The weakest point is the
   amplifier's speed at dark-sky currents when a 1,100 pF photodiode is
   connected. Datasheets do not settle this; it has to be measured. Mainstream
   substitute for the hard-to-get photodiode: **an array of about 13 Vishay
   BPW34** (rated −40 to +100 °C), or the S1337-1010BQ sibling.
7. **Fail-safe rule:** if the HUB hangs, the heater falls back to a hardware
   thermostat and the fan turns on. Both are enforced by a watchdog the HUB
   must keep kicking.

Points that strain the existing specification or `interfaces.md` are collected
in section 13.

---

## 1. Terms used

| Term | Meaning |
|---|---|
| PoE | Power over Ethernet: power sent down the same network cable as the data. |
| 802.3bt | The IEEE standard for high-power PoE. **Type 3** delivers up to 51 W at the device, **Type 4** up to 71.3 W [S14]. |
| PSE | Power sourcing equipment: the indoor injector (INJ). |
| PD | Powered device: the part in the head that takes power off the cable. Here a "PoE splitter", which outputs plain 12 V DC plus a data-only network port. |
| PPS | Pulse per second from the GPS receiver G1. |
| Buffer | A small logic chip that copies a signal and can drive more load, so one faulty branch cannot pull the original signal down. |
| Current sink | A transistor circuit that sets a fixed LED current, whatever the LED voltage. |
| Log amp | Logarithmic amplifier: its output voltage rises by a fixed step for every tenfold rise in input current. That squeezes about ten decades of light into a few volts. |
| TIA | Transimpedance amplifier: turns a photodiode current into a voltage in a straight-line (linear) way. |
| Photocurrent | The current a photodiode produces under light. |
| Dew point | The temperature at which air of a given humidity starts to deposit water. Glass colder than this fogs. |
| Warm bay | A proposed small insulated compartment inside the head box, holding the HUB, switch and timing board. |
| Watchdog | A hardware timer the computer must reset regularly. If it stops doing so, the hardware takes a safe action. |

---

## 2. Block diagrams

### 2.1 Power

```mermaid
flowchart LR
  INJ["INJ indoors<br/>802.3bt Type 4 injector<br/>90 W"] -- "V_CABLE on 4 pairs<br/>up to 100 m shielded Cat6<br/>surge protector at building entry" --> PD
  subgraph HEAD["Outdoor head"]
    PD["PWR stage 1: PoE splitter (PD)<br/>Type 4, 12 V out"] --> V12(("V12 bus<br/>fused branches"))
    V12 --> CAM["C1–C5 camera boards<br/>each via own load switch CAM_PWR_Cn"]
    V12 --> SW["SW network switch<br/>12–56 V DC input"]
    V12 --> HEATW["Window ring heaters<br/>HEAT_EN, ~7 W"]
    V12 --> HEATB["Warm-bay heater<br/>HEAT_BAY, ~15 W<br/>hardware thermostat"]
    V12 --> FAN["Fan<br/>FAN_EN"]
    V12 --> RG9["Rain sensor RG-9"]
    V12 --> BUCK5["12 V to 5 V buck<br/>EN held by cold-start interlock"]
    BUCK5 --> V5(("V5")) --> HUB["HUB Raspberry Pi 5<br/>+ F1 global-shutter camera"]
    V12 --> LDO5A["Low-noise 5 V LDO"] --> V5A(("V5A")) --> L1["L1 light meter<br/>Pico 2, ADL5304, ADS1256"]
    V12 --> LDO33["3.3 V LDO, always on"] --> V3T(("V3P3_T")) --> TIM["G1 GPS + PPS buffer<br/>+ LED drivers T1–T5"]
  end
```

`V3P3_T`, `V5A`, `HEAT_BAY` and `CAM_PWR_C1`…`CAM_PWR_C5` are **proposed new
names**. They are not yet in `interfaces.md` (see section 13).

### 2.2 Signals

```mermaid
flowchart LR
  G1["G1 GPS<br/>u-blox MAX-M10S"] -- "PPS (raw)" --> BUF["PPS buffer<br/>74LVC1G17 then fan-out"]
  G1 -- "UART NMEA/UBX" --> HUB
  BUF -- "PPS_HUB" --> HUB["HUB GPIO18<br/>kernel PPS"]
  BUF -- "PPS_L1" --> PICO["L1 Pico 2<br/>timer capture"]
  BUF -- "PPS_LED" --> DRV["5 x current sink<br/>trim each"]
  DRV -- "LED_T1..LED_T5" --> LEDS["5 LEDs on timing board"] -- "plastic fibre" --> SHADES["C1–C5 shades"]
  PICO -- "SPI + DRDY + CLKIN" --> ADC["ADS1256"] --- LOG["ADL5304"] --- PDIODE["Photodiode"]
  PICO -- "USB" --> HUB
  S1M["MLX90614 cloud"] -- "I2C/SMBus" --> HUB
  SHT["SHT45 inside + outside"] -- "I2C" --> HUB
  S1R["RG-9 rain"] -- "UART 3.3 V + RAIN_OC" --> HUB
  HUB -- "HEAT_EN, FAN_EN, WDOG_KICK, CAM_PWR_Cn, TL_EN" --> IO["Head I/O board<br/>watchdog + MOSFETs"]
  F1["F1 GS camera"] -- "CSI ribbon" --> HUB
  HUB --- SW
  C15["C1–C5"] --- SW
  SW -- "data via PoE splitter" --> UP["Cable to BASE"]
```

---

## 3. Power

### 3.1 Load list

Power at each load's own input. Typical is a clear night with everything
running. Peak is the worst short-term case.

| Load | Typical | Peak | Basis |
|---|---|---|---|
| C1–C5 camera boards (5) | 13.5–17.5 W (2.7–3.5 W each) | 21–25 W (4.2–5 W each) | Videology 801-IP-678: 2.7 W typical, 4.2 W maximum at 12 V, from a reseller listing [S16]. Alibaba boards (Hi3519DV500 / Hi3516CV610): **not confirmed**, so I allow up to 3.5 W typical and 5 W peak *(estimate)*. |
| HUB Raspberry Pi 5 | 4–6 W | 10–12 W | About 2.7–3.3 W idle and about 9–10 W under a full CPU stress test, measured by reviewers [S10]. The HUB runs gpsd, chrony, the F1 camera and logging, so I assume partial load *(estimate)*. |
| F1 global-shutter camera | 0.5–1 W | 1 W | **Not confirmed** *(estimate)*. |
| G1 GPS + active antenna | ≈0.1 W | 0.15 W | MAX-M10S about 8–10 mA at 3 V [S11]. Active antenna current **not confirmed** (PA1616S antenna supply is limited to about 25–31 mA [S12]). |
| L1 light meter | ≈0.3 W | 0.4 W | ADL5304 13.5 mA at 5 V [S2]; ADS1256 13 mA analogue (buffer on) [S4]; Pico 2 **not confirmed** (about 0.1 W *(estimate)*). |
| S1 cloud + rain | <0.1 W | 0.1 W | MLX90614 1.3 mA [S6]; RG-9 110 µA dry, 2–4 mA in rain [S8]. |
| SHT45 sensors (2) | negligible | negligible | |
| T1–T5 LEDs | <0.01 W | 0.05 W | Microamps to 1 mA each, on 10% of the time. |
| SW network switch | 3–4 W | 4–6 W | TP-Link TL-SG108: 3.75 W maximum [S23]. Wide-temperature switches: **not confirmed** *(estimate)*. |
| Fan | 0.5–1 W | 1.2 W | No part chosen. Typical small 12 V fan *(estimate)*. |
| Window ring heaters (7) | 0–7 W | 7 W | Sizing in section 7 *(estimate)*. |
| Warm-bay heater | 0 W (cold start only) | 15 W | Sizing in section 7 *(estimate)*. |

### 3.2 Totals and conversion losses

Losses: the Planet IPOE-175S splitter draws 65.6 W at full load for 60 W out
[S19], so it is about 91% efficient *(arithmetic: 60/65.6)*. Other splitters'
efficiency is **not confirmed**; I use 90%. The Pololu 5 V buck is 80–95%
efficient [S17]; I use 90% on the HUB branch.

| Case | Loads | At the cable input (÷0.9) |
|---|---|---|
| **A. Clear night, no heat** | 17.5 + 6 + 1 + 0.1 + 0.3 + 0.1 + 4 + 1 + 0.7 (HUB buck loss) ≈ **30.7 W** | **≈34 W** |
| **B. Dewy night, window heaters on** | A + 7 ≈ **37.7 W** | **≈42 W** |
| **C. Cold start, HUB held off** | cameras 17.5 + switch 4 + bay heater 15 + window heaters 7 + fan 1 + small loads 0.5 ≈ **45 W** | **≈50 W** |
| **D. Worst short-term peak** | cameras 25 + HUB 12 + F1 1 + switch 6 + fan 1.2 + L1/S1/G1 0.6 + both heaters 22 + buck loss 1.3 ≈ **69 W** | **≈77 W** |

### 3.3 Type 3 or Type 4, including 100 m of cable

The two levels guaranteed at the device are 51 W (Type 3) and 71.3 W
(Type 4). The PSE has to put out 60 W and 90 W to deliver them [S14]. The
difference is heat in the cable. Working for a 100 m channel:

- The standard allows 12.5 Ω loop resistance per pair-set [S15]. Type 3 and 4
  use both pair-sets (four pairs) in parallel, so the effective loop
  resistance is 12.5 / 2 = **6.25 Ω** *(arithmetic)*.
- Type 3: 60 W at about 52 V draws I ≈ 60/52 = 1.15 A. Cable loss is
  I² × R = 1.15² × 6.25 ≈ **8.3 W**, leaving about 51.7 W *(arithmetic)*. That
  agrees with the 51 W figure.
- Type 4: 90/52 = 1.73 A, loss 1.73² × 6.25 ≈ **18.7 W**, leaving about 71.3 W
  *(arithmetic)*. That also agrees.
- These figures assume solid copper of the gauge the standard models (24 AWG
  at 0.0938 Ω/m [S15]). **Copper-clad aluminium cable has much higher
  resistance and must not be used.** Whether the $49.99 Lorex cable on the
  shopping list is solid copper is **not confirmed**.

**Verdict.**

- Case A (34 W) and case B (42 W) fit inside Type 3.
- Case C (about 50 W) sits right at Type 3's 51 W limit.
- Case D (about 77 W) exceeds even Type 4, unless the HUB staggers loads.

A PoE device that draws more than its class allows is switched off by the
injector, which reboots the whole head. That is the real "brown-out" risk
(section 3.5).

Recommendation:

1. **Use Type 4 end to end.** The 90 W injectors on the shopping list
   ($126.99–254.99) are already Type 4 devices. The head's splitter must also
   be Type 4. The L-com POESOD1GBT-LC and Planet IPOE-175S are both Type 3
   [S19, shopping list]. Candidate: Planet IPOE-176S, Type 4, 12 V at up to
   6.8 A, 70 W, −40 to +75 °C, but only IP30, so it must sit inside the sealed
   box. Price **not found** [S20].
2. **Still manage loads in software and hardware** so case D never happens.
   Never run the bay heater and the window heaters together once the HUB is
   up. Start cameras one at a time, 2 s apart. Keep peak demand under about
   60 W at the splitter, which leaves about 10 W of margin under Type 4.
3. Type 3 remains a fallback for sites with a weak injector. The head would
   then run with the bay heater and window heaters interlocked off while the
   cameras start up.

### 3.4 Rails and converters

| Rail | Source | Feeds | Notes |
|---|---|---|---|
| `V_CABLE` | Network cable, 50–57 V | PoE splitter only | Never leaves the splitter. The splitter isolates it from everything after it. |
| `V12` | PoE splitter output, 12 V | Cameras (each through a load switch), switch, heaters, fan, rain sensor, the converters below | Each branch fused (blade fuse or resettable fuse). Bulk capacitor near the heater feed *(value: bench)*. |
| `V5` | 12 V to 5 V buck, Pololu D36V50F5 for the first unit: 5.5–50 V in, 5 V ±4% out, about 5.5 A typical at 36 V in [S17] | HUB (and F1 through it) | Its enable pin (low below 1.2 V turns it off [S17]) is held by the cold-start interlock (section 8.3). Soft start is built in [S17]. Its output current at 12 V input is **not confirmed** (the page gives a 3.5–8 A range depending on input voltage). |
| `V5A` (proposed) | Low-noise linear regulator from `V12` | ADL5304 (needs 4.5–5.5 V [S2]), ADS1256 analogue supply (4.75–5.25 V [S4]), Pico 2 | Kept apart from the noisy HUB supply. Regulator part **not chosen**. |
| `V3P3_T` (proposed) | Small 3.3 V linear regulator from `V12`, always on | G1, the PPS buffer, LED drivers, watchdog | So the timing lights keep working while the HUB is off, rebooting or held off by the interlock. |

The HUB is fed 5 V through its GPIO header power pins, or through a USB-C
lead from the buck. Telling the Pi 5 that it has a 5 A supply on a
non-negotiating input needs a firmware setting; the exact setting is **not
confirmed** in this pass. **Bench:** check that the HUB reports no
under-voltage while the F1 camera streams.

### 3.5 Inrush and brown-out when the heater switches

- **A step of about 2 A on `V12`** happens when 22 W of heater switches on at
  12 V *(arithmetic: 22/12 = 1.8 A)*. The splitter's response to a load step is
  **not confirmed**. Ramp the heater MOSFET in over about one second (a slow
  gate drive, or soft PWM from the HUB) and keep a bulk capacitor on the
  heater branch.
- **The HUB is protected by its own buck.** The buck regulates down from 12 V,
  so a dip on `V12` to as low as about 7 V *(estimate)* still leaves `V5`
  steady. The cameras take 12 V directly. The Videology board accepts 5–15 V
  [S16]. The Alibaba boards' input range is **not confirmed**.
- **Camera start-up.** Many network camera boards pulse an infrared-cut filter
  solenoid at power-on. Those solenoids should be removed anyway (the spec
  removes the IR lamps). Starting cameras in sequence, through the
  `CAM_PWR_Cn` load switches, also spreads the start-up current.
- **Overload means a full reboot.** If total demand exceeds the class power,
  the injector cuts the port and the whole head restarts. The HUB therefore
  keeps a power ledger: it never enables a heater that would take the
  estimated total past about 60 W.
- **Bench:** step loads from 0 to 25 W on `V12` with power resistors, with and
  without the bulk capacitor. Record the `V12` dip and recovery, and find the
  load at which the injector cuts power.

### 3.6 Cold start at −30 °C

| Item | Rated range | Source |
|---|---|---|
| Raspberry Pi 5 (HUB) | **0 to +70 °C** | Product brief [S9] |
| Raspberry Pi Pico 2 (L1 controller) | **−20 to +85 °C** | Product brief [S13] |
| Hamamatsu S1337-1010BR photodiode | **−20 to +60 °C** | Datasheet [S5] |
| Videology 801-IP-678 camera | −30 to +80 °C | Videology blog via search [S16] |
| Alibaba camera boards | **not confirmed** | |
| Global shutter camera F1 | **not confirmed** | |
| u-blox MAX-M10S GPS | −40 to +85 °C | Datasheet [S11] |
| PA1616S GPS | −40 to +85 °C | Datasheet [S12] |
| ADL5304 | −40 to +85 °C | Datasheet [S2] |
| ADS1255/6 | −40 to +105 °C operating | Datasheet [S4] |
| MLX90614 ESF | −40 to +85 °C | Datasheet [S6] |
| RG-9 | −40 to +60 °C (no rain detection when freezing) | Hydreon [S8] |
| Planet IPOE-175S / 176S splitters | −40 to +75 °C | Planet [S19, S20] |
| TP-Link consumer switch (TL-SG108S) | **0 to +40 °C** | TP-Link datasheet [S23] |
| Tripp Lite NGI-U08 switch | −40 to +75 °C | Price notes |

Can the electronics' own heat keep the box warm? Working:

- **Box heat loss** *(estimate)*. The Hammond 1590Z162 box is 260 × 159 ×
  90 mm. Its surface area is 2 × (0.26 × 0.159 + 0.26 × 0.09 + 0.159 × 0.09)
  ≈ 0.158 m². A bare metal box outdoors loses heat at roughly 10–25 W/m²K by
  wind plus radiation. That gives a loss of UA ≈ 1.6–4 W/K.
- **Interior temperature rise** with about 35 W inside: ΔT = 35/UA ≈ 9–22 K
  *(arithmetic)*.
- **At −30 °C outside** the box interior would sit at about −21 °C to −8 °C.
  **That is below the Pi 5's 0 °C rating even with everything running.**

Hence the warm bay. Put a small foam-lined compartment (about 0.05 m² of
wall) around the HUB, switch and timing board:

- 10 mm foam conducts roughly 0.035 W/mK, so the bay's loss is
  UA ≈ (0.035/0.01) × 0.05 ≈ 0.18 W/K *(estimate)*.
- The HUB plus switch dissipate about 8 W inside it. That holds the bay about
  8/0.18 ≈ 45 K above the box interior once running *(arithmetic)*.

That warmth is useful in winter and dangerous in summer, when the box interior
can exceed +50 °C under sun. **The bay therefore needs a fan-driven air
exchange with the main box**, opened by the HUB (or by a hardware thermostat)
above about +35 °C. Sizing the foam and the vent is a bench and outdoor job.

Heating the bay up from cold:

- Assume the bay contents act like about 0.5 kg of aluminium-equivalent mass
  at about 900 J/kg·K, or 450 J/K *(estimate)*.
- Raising that by 30 K needs about 13.5 kJ.
- A 15 W bay heater, losing a few watts, does that in about **15–30 minutes**
  *(arithmetic on estimates)*.

**Must the heater run before the computer starts? Yes, below 0 °C.** The
cold-start interlock (section 8.3) holds the HUB's 5 V buck off until the bay
reads above about 0 °C. Meanwhile:

- the bay heater runs under hardware thermostat control;
- the cameras may start, since the Videology board is rated to −30 °C (the
  Alibaba boards are **not confirmed**);
- the GPS and timing lights run from `V3P3_T`;
- a −40 °C-rated switch can start. A consumer switch cannot; that is one more
  reason not to use one.

**Bench and outdoor items that datasheets do not settle:**

- Does a Pi 5 actually boot and run at −20 °C and −30 °C? Many people report
  Pis running below 0 °C, but that is outside the rating and is not evidence.
  Test in a freezer; a domestic chest freezer reaches roughly −18 to −20 °C,
  not −30 °C.
- How long does the warm bay take to reach 0 °C from −20 °C, and what does it
  reach at full summer sun?
- The camera boards' real start-up current and their behaviour below 0 °C.

---

## 4. The pulse and the timing lights

### 4.1 Which GPS receiver

`interfaces.md` lists the Adafruit PA1616S and the u-blox MAX-M10S.
**I recommend the MAX-M10S** (SparkFun breakout GPS-18037, $45.95):

| | PA1616S | MAX-M10S |
|---|---|---|
| Pulse accuracy | ±20 ns RMS [S12] | 30 ns RMS, 60 ns at 99% [S11] |
| Pulse logic level | **2.8 V CMOS** [S12] | V_IO, 3.3 V when V_IO is set to 3.3 V [S11] |
| Pulse settings | Programmable duration, frequency, polarity [S12] | Programmable, default 1 pulse per second [S11]. Separate settings for "locked" and "not locked" exist in u-blox receivers; the M10's defaults are **not confirmed**. |
| Event input to time-stamp an external edge | not found | EXTINT pin present [S11] |
| Operating range | −40 to +85 °C | −40 to +85 °C |

Reasons for the MAX-M10S:

- It runs at 3.3 V logic, which matches the `PPS` definition in
  `interfaces.md`. The PA1616S's 2.8 V high level leaves little margin on a
  3.3 V input.
- Its event input lets the HUB time-stamp one of its own GPIO edges with GPS
  time. That is a way to measure the HUB's own interrupt delay on the bench
  without an oscilloscope (section 12).

Whether the SparkFun breakout brings the time-pulse pin out to a pad is
**not confirmed** from its page; check the schematic before ordering.

### 4.2 Buffer and distribution

Circuit (on the head I/O board):

1. `PPS` (raw) from G1 runs into **one Schmitt-trigger buffer**, a
   74LVC1G17 on `V3P3_T`. At 3.0 V supply its switch-on threshold is 1.48–1.92 V
   and its hysteresis 0.51–0.83 V. Its delay is **4.6 ns maximum** at
   3.3 V, −40 to +85 °C, with a 15 pF load [S7]. The hysteresis cleans up a
   slow or noisy edge.
2. That buffer feeds **separate outputs**, one per user, so a fault on one
   branch cannot load the others:
   - `PPS_HUB`: to the HUB's GPIO18 through a 33–100 Ω series resistor.
   - `PPS_L1`: to a Pico 2 GPIO through a 33–100 Ω series resistor.
   - `PPS_LED`: to the five LED current sinks.

   Each branch gets one more 74LVC1G17 (or one gate of a multi-gate part).
3. Both the Pi 5 and the Pico 2 have 3.3 V inputs that will not take 5 V.
   Running the whole PPS tree from 3.3 V removes that risk.

### 4.3 LEDs, current and brightness trim

How bright must the patch be? An order-of-magnitude check *(arithmetic,
estimates flagged)*:

- A magnitude 0 star gives 2.54 × 10⁻⁶ lux above the atmosphere [S24].
- The lens aperture of the CIL059 (5.9 mm, f/1.7) is about 3.5 mm across, an
  area of 9.6 × 10⁻⁶ m². So a magnitude 0 star puts about 2.4 × 10⁻¹¹ lumens
  into the lens.
- An ordinary indicator LED at 1 mA gives something like 1–10 millicandela
  *(estimate)*. At 20 mm from a 3.5 mm aperture it puts about
  10⁻³ × 0.024 sr ≈ 2.4 × 10⁻⁵ lumens into the lens.
- That is **about a million times a magnitude 0 star**. Night camera settings
  would saturate it hopelessly.

So the brightness must be cut by roughly 10⁴–10⁶, and in a way that does not
switch on and off within the second (that rules out PWM dimming):

- **Current trim.** Each channel is an NPN current sink. The buffer output
  (3.3 V) drives the base. The emitter resistor is a fixed resistor plus a
  multi-turn trimmer. The current is about (3.3 − 0.65 V)/R_e, so 2.7 kΩ
  gives about 1 mA and 1 MΩ about 2.6 µA *(arithmetic)*. LED anodes go to
  `V3P3_T` or `V5`. The current then does not depend on the LED's forward
  voltage, which changes with temperature.
- **Optical attenuation.** A fibre end pointed obliquely at the lens, a small
  neutral-density gel, or light bounced off a matt surface. Fix this once in
  the mechanical design, so the trimmer only does fine adjustment.
- **Target:** the brightest pixels of the patch at about 50–70% of full scale
  at the cameras' locked night gain and exposure. Linear, not clipped, so the
  analyser can interpolate the row where the light switches on. Set at the
  factory in a dark room with the camera at night settings.
- **LED colour:** green, which falls on the colour sensor's most numerous
  pixels *(choice, not a measured requirement)*. No part chosen yet; it needs
  only to light reliably at a few microamps, and that should be checked on
  the bench.

An optional `TL_EN` (proposed name) lets the HUB switch all five lights off,
for example for dark frames. It gates the drivers' supply. It is an on/off
switch, not part of the timing path, so the rule "no software in the path"
still holds.

### 4.4 Delay and jitter added by the driver

| Stage | Delay | Variation | Basis |
|---|---|---|---|
| GPS pulse itself | — | 30 ns RMS | [S11] |
| Two 74LVC1G17 stages | ≤ 9.2 ns | a few ns | [S7] |
| NPN current sink switching at 0.1–1 mA | < 1 µs | small | *(estimate)* |
| LED turning on at 1–10 µA (its own capacitance charged by the set current: about 20–100 pF × 2 V / 10 µA) | 4–20 µs | changes with the trim setting and with temperature | *(estimate; the LED capacitance is not confirmed)* |
| Light in 1 m of plastic fibre | about 5 ns | none | *(arithmetic)* |
| **Total** | **under about 25 µs** | **under about 1 µs within a night** | |

**About 25 µs is roughly 1/40 of the 1 ms goal**, and most of it is a constant
offset that is measured once per unit and subtracted. **Bench:** measure the
optical rise directly. A fast photodiode at the fibre end, read by the Pico
timer or an oscilloscope, against `PPS`. Do this at the chosen trim setting
and at −20 °C and +40 °C.

### 4.5 Before GPS has a fix, and line protection

- **No pulse until locked.** Configure the receiver to give no pulse while it
  has no time fix. u-blox receivers have separate "locked" and "not locked"
  pulse settings; the M10's default for the not-locked case is **not
  confirmed**. If a pulse did appear before lock, it would come from the
  receiver's free-running clock and would quietly mis-time every camera.
- **A second safeguard in software.** The HUB records fix status from gpsd
  alongside the video. The analyser rejects any second in which G1 did not
  report a valid time fix.
- **Protection.** Series resistors on every branch. A low-capacitance ESD
  diode on any line that leaves the board (the fibre design keeps all LED
  lines on the board; the LED-in-shade design does not). The GPS antenna lead
  enters the box through a grounded bulkhead. An antenna surge arrester is
  **not chosen**; see section 9.

### 4.6 Fibre or light pipe versus an LED in each shade

The optics matter more than the wiring. An emitter close to a lens focused at
infinity is far out of focus. Blur diameter on the sensor ≈ A × (v − f)/v,
where A is the aperture diameter, f the focal length, d the emitter distance
and v = f·d/(d − f) *(thin-lens arithmetic)*. For A = 3.5 mm and f = 5.9 mm:

| Emitter distance d | Blur on sensor | In 2.0 µm pixels |
|---|---|---|
| 10 mm | about 2.0 mm | about 1,000 px |
| 20 mm | about 1.0 mm | about 500 px |
| 50 mm | about 0.4 mm | about 200 px |

So a light in the shade makes a **soft blob hundreds of pixels across**,
centred where the emitter's direction falls. Put just outside the corner of
the field, only the edge of the blob reaches the image: a glow in one corner.
That is workable. The glow spans many rows, which gives the row-by-row timing
the analyser needs. But the masked area is larger than "a small patch", and
stray light may raise the background over part of the star field. **Bench:**
photograph the glow with a real board and lens before fixing the shade design.

| | Fibre from one 5-LED board | Bare LED in each shade |
|---|---|---|
| Wiring near windows | None. Only a passive fibre. | Two wires per shade, close to the window heaters. |
| Matching the five lights | All LEDs, drivers and trimmers on one board, in the warm bay. Same temperature, set in one place. | Five separate places, each at window temperature. |
| Repair | Swap the board; fibres stay. | Open each shade. |
| Light level | Fibre coupling wastes light, which helps here because we need far less. | Needs more optical attenuation. |
| Cold | The LED stays warm. Plastic fibre's cold rating is **not confirmed**. | The LED runs at outdoor temperature. |
| Cost | Flexible light pipe about £5.75 per metre; 3 mm rigid pipe $0.78 [price notes] | A few cents per LED |

**Recommendation: fibre.** Five short lengths (about 1 mm plastic optical
fibre, or the 1 m flexible light pipe) run from the timing board to holders in
each shade. Each ends just outside its camera's corner field and points
obliquely at the lens. The rigid 3 mm light pipe is the fallback if the fibre
proves too fragile in the cold.

**Stray light.** The switch, Pi, splitter and camera boards all carry
indicator LEDs. Inside a box with seven windows, their blinking can reach the
cameras and the light meter. Cover or remove every indicator LED in the head.
The timing-light board itself must be light-tight apart from its fibres.

---

## 5. Time service

### 5.1 HUB from G1

The usual Raspberry Pi setup is:

- the kernel `pps-gpio` driver on GPIO18 (`dtoverlay=pps-gpio,gpiopin=18`);
- gpsd reading the receiver's serial messages;
- chrony using the serial time to number the seconds and the PPS edge to
  place them precisely.

A 2025 write-up uses exactly this on a **Raspberry Pi 5**. It reports
chrony offsets "almost always within 1 µs" against the PPS source, averaging
about 17 ns. It also reports a mean offset of 363 ns RMS for a board left out
in the open, against 48.5 ns indoors [S21]. Those are self-consistency
figures from one hobbyist. They are not an independent accuracy measurement.

A Pi 5-specific `pps-rp1` overlay, using the RP1 chip's Schmitt-trigger input
option, is recommended in one community guide [S22]. Whether it is in the
current Raspberry Pi kernel is **not confirmed**. Try both on the bench.

One Pi 5 user reports a **constant** offset of about 58 µs in the PPS
interrupt path, corrected with a fixed offset in chrony [S22]. Whether that
comes from the Pi or their source is not isolated. **Bench:** measure the HUB's
own PPS delay with the receiver's event input (section 12, step 2).

Configuration outline (to be written as a file in `software/` later):

```
# /etc/chrony/chrony.conf on HUB (sketch)
refclock SHM 0 refid NMEA offset <measured> noselect     # serial time, numbers the seconds
refclock PPS /dev/pps0 refid PPS lock NMEA prefer          # pulse places the second
allow <head LAN subnet>                                     # serve BASE and cameras
local stratum 10 orphan                                    # keep serving if GPS is lost
```

So gpsd and chrony **suit the Pi 5**, with three caveats: one fixed offset to
measure, the overlay choice, and a known history of PPS breaking after kernel
updates on earlier Pis [S22]. Updates to the HUB's operating system must
therefore be tested before they are rolled out.

### 5.2 Serving BASE and the cameras

- **NTP (chrony) over the LAN.** BASE runs chrony with the HUB as its only
  server. Software time-stamping over one gigabit switch typically gives
  **tens of microseconds** *(estimate)*.
- **Queueing on the shared uplink.** Five 4K streams share the uplink with the
  time packets. At gigabit speed one queued full-size frame adds 12 µs
  *(arithmetic: 1,500 bytes × 8 / 10⁹ bit/s)*. Light load means the
  occasional extra 10–100 µs, which chrony's filtering mostly removes.
- **Hardware time-stamping.** The Pi 5's Ethernet supports it [S25, S26].
  chrony can use it on the HUB side (`hwtimestamp eth0`). Whether BASE's
  network chip supports it depends on the PC chosen.
- **PTP** (Precision Time Protocol, IEEE 1588) through `ptp4l` also works on
  the Pi 5 [S25, S26], and can reach sub-microsecond accuracy with hardware
  time-stamps at both ends. It is unnecessary for a 1 ms goal. Keep it as a
  later option.
- **Expected accuracy:** HUB to UTC about 1 µs after the fixed offset is
  calibrated. BASE to HUB about 10–100 µs *(estimate)*. **Either is at least
  ten times better than the 1 ms goal.**
- **The cameras** should take NTP from the HUB directly. The timing lights then
  measure whatever offset remains between each camera's frame stamps and true
  time.

---

## 6. The light meter (L1)

### 6.1 The chain

```
Photodiode (10x10 mm or BPW34 array), behind its own window, short guarded leads (< 5 cm)
   -> ADL5304 log amp, single 5 V supply, 200 mV per decade, photodiode held near 0 V
   -> optional RC filter
   -> ADS1256 24-bit converter, input buffer on, gain 1, 2.5 V reference, 2,000 samples/s
   -> SPI -> Pico 2 (RP2350), which also supplies the converter's 7.68 MHz clock
             and captures PPS_L1 and each data-ready edge on one timer
   -> USB serial -> HUB, which writes the lm / lm_pps records in interfaces.md
```

Why this shape:

- **One log amp, no range switching.** A fireball can brighten by several
  decades in tens of milliseconds. A log amp follows that without any range
  change, and range changes are what cause gaps and glitches (section 6.4).
- **Analogue parts right behind the photodiode.** The input current is
  picoamps to nanoamps at night. Long leads pick up noise from the switching
  converters and the network switch.
- **The Pico supplies the converter's clock.** Then the sample instants are a
  fixed fraction of the Pico's crystal, and capturing the GPS pulse on the same
  timer converts every sample to UTC (section 6.7).

### 6.2 (a) Expected photocurrent range

The diode: **S1337-1010BR**, area 10 × 10 mm. Responsivity 0.62 A/W at its
960 nm peak and 0.4 A/W at 633 nm. **Short-circuit current 95 µA typical at
100 lux** from a 2,856 K tungsten lamp [S5]. So:

> **About 0.95 µA per lux** (tungsten light) *(arithmetic: 95 µA / 100 lx)*.

Tungsten light is rich in near infrared, where silicon is most sensitive.
Moonlight and a hot fireball have relatively less, so the true figure for
those sources is likely **0.5–1× this** *(estimate)*. The table uses 1×.

Brightness to illuminance (light falling on a surface, in lux):

- A point source of magnitude m gives E = 2.54 × 10⁻⁶ × 10^(−0.4 m) lux
  above the atmosphere [S24]. Under a clear sky about 82% of that arrives
  [S24].
- Sky surface brightness in mag/arcsec² converts to luminance by
  L = 10.8 × 10⁴ × 10^(−0.4 m) cd/m² [S27].
- A uniform sky filling a hemisphere gives a horizontal surface E = π L. The
  light meter's view is narrower and tilted, so this is an upper-end figure
  *(simplification)*.

| Scene | Working | Illuminance | Photocurrent |
|---|---|---|---|
| Natural dark sky, 21.5–22 mag/arcsec² | L = 1.7–2.7 × 10⁻⁴ cd/m², ×π | 5–9 × 10⁻⁴ lx (plus starlight; up to about 0.002 lx is quoted for a clear moonless sky with airglow [S24]) | **0.5–2 nA** |
| Suburban Philadelphia sky, 18.5–19.5 mag/arcsec² *(estimate; the owner should measure)* | L = 1.7–4.3 × 10⁻³ cd/m², ×π | 5–14 × 10⁻³ lx | **5–13 nA** |
| Venus, magnitude −4.5 | 2.54e-6 × 10^1.8 | 1.6 × 10⁻⁴ lx | 0.15 nA (below the sky) |
| Fireball, magnitude −8 | 2.54e-6 × 10^3.2 | 4.0 × 10⁻³ lx | **3.8 nA** |
| Full Moon high in the sky, magnitude about −12.5 | 2.54e-6 × 10^5 | about 0.25 lx (0.05–0.3 lx quoted [S24]) | **about 0.25 µA** |
| Fireball, magnitude −17 | 2.54e-6 × 10^6.8 | 16 lx | **15 µA** |
| Fireball, magnitude −20 | 2.54e-6 × 10^8 | 254 lx | **240 µA** |
| Superbolide, magnitude −24 | 2.54e-6 × 10^9.6 | 1.0 × 10⁴ lx | **about 9.6 mA** |
| Daylight / direct Sun | about 10⁵ lx for the Sun | | **up to about 95 mA** |

All fireball rows assume the source straight in front of the diode. At 45° off
axis, multiply by about 0.7 (cosine response, *estimate*).

What this means:

- **The night-time working range is about 0.5 nA to 10 mA**, roughly seven
  decades. The ADL5304 covers 1 pA to 10 mA. With a single 5 V supply it is
  specified to 3 mA [S2]. That puts the ceiling near magnitude −23 on axis
  *(arithmetic)*, close to the published design's claim.
- **In the suburbs the sky is the floor, not the electronics.** A −8 fireball
  adds about 30–80% to a 5–13 nA suburban sky. A −5 fireball (0.24 nA) adds
  only 2–5%. So at this test site the meter is likely useful from about
  magnitude −6 or −7 and brighter *(estimate)*, not from −4 as at the
  published dark site.
- **Daylight is far beyond range.** The ADL5304's absolute maximum input is
  20 mA [S2]. A 10 × 10 mm diode in direct sun could try to deliver about
  95 mA *(arithmetic)*. Fit a series resistor of about 47–100 Ω between the
  diode and the amplifier input. Above a few milliamps its voltage drop
  forward-biases the diode, which then shunts its own excess current
  internally. The cost is compression above roughly 1–5 mA (magnitude −21 to
  −23). **Bench:** confirm the input current stays under 20 mA in full sun.
  There is no moving shutter (decision F).

### 6.3 (b) Speed of a log amp at dark-sky currents

Log amps slow down at low current, because their gain element is a
transistor whose effective resistance is kT/qI. That is about 26 MΩ at 1 nA
and 260 MΩ at 100 pA [S2]. Datasheet figures:

| Part | Small-signal bandwidth | Source |
|---|---|---|
| ADL5304 | **25 kHz at 1 nA, 350 kHz at 10 nA, 1.2 MHz at 100 nA, 4 MHz above 1 µA.** Model: f = qI/(2πkT·C_J), about 2 kHz at 100 pA. Falling-edge settling: 10 µs from 100 nA to 10 nA. | [S2] |
| LOG114 | 5 kHz at 1 nA, 12 kHz at 10 nA, 120 kHz at 100 nA, 2.3 MHz at 1 µA | [S1] |
| ADL5303 | about 2 kHz at 1 nA, rising in proportion to current | [S3] |
| AD8304 | about 2 kHz at 1 nA, rising in proportion to current | [S28] (datasheet statement via search; PDF not read) |

**The catch: the photodiode's capacitance.** The ADL5304 figures were
measured with a 10 MΩ resistor as the source, which has almost no capacitance
[S2]. The datasheet warns that "a few picofarads" on the reference input
"reduce the bandwidth significantly for currents below approximately 1 µA"
[S2]. The S1337-1010BR has **1,100 pF** at zero bias [S5].

With a large source capacitance, a transimpedance stage's bandwidth falls to
roughly √(GBW / (2π · R · C_D)). GBW is the internal amplifier's
gain-bandwidth product, R the transistor's 26 MΩ at 1 nA, and C_D the diode
capacitance. The ADL5304's internal GBW is not published. If it is about
10 MHz *(estimate)*:

- at 1 nA: √(10⁷ / (2π · 26 × 10⁶ · 1.1 × 10⁻⁹)) ≈ **7.5 kHz**
- at 100 pA: ≈ **2.4 kHz** *(arithmetic on an estimate)*

What that means for 2,000 samples a second, where the useful bandwidth is up
to 1 kHz:

- **In the suburbs** (5–13 nA background) the chain should be fast enough,
  even allowing for the diode capacitance *(estimate)*.
- **At a natural dark site** (0.5–2 nA) it is marginal. The first milliseconds
  of a flare's rise are still captured, because the current rises and the
  amplifier speeds up as it does. Rising edges settle about twice as fast as
  falling edges [S2]. **The slow part is the fall back to sky level after a
  flare.** It may be stretched by tens of milliseconds, which would distort
  the light curve's decay.
- **Stability is also in question.** A large input capacitance can make the
  amplifier ring. The published design worked with this diode at
  1,000 samples a second [S29], which is encouraging but not a measurement of
  bandwidth.

**Bench (essential):** set a steady background of 1 nA, 10 nA and 100 nA from
a dim lamp. Superimpose a step or a 10–1,000 Hz modulated LED. Measure the
response of the real chain with the real diode. If it is too slow:

- apply the datasheet's 0.5 V reverse bias option [S2], which lowers
  capacitance but adds dark current (worse when warm; section 6.9);
- use a smaller-capacitance diode;
- or accept a slower response at dark sites.

### 6.4 (c) Which amplifier: recommendation

| Option | For | Against |
|---|---|---|
| **ADL5304** | Widest range (1 pA–10 mA) and fastest at low current (25 kHz at 1 nA) [S2]. −40 to +85 °C [S2]. Holds the photodiode at nearly 0 V, which keeps dark current low [S2]. Used in the published design. Evaluation board exists (about $145, snippet). | Most expensive chip ($26–32.59, snippets). Small lead-frame package, hard to hand-solder. |
| LOG114 | Cheap ($11.73, snippet). 100 pA–3.5 mA specified (7.5 decades), 0.375 V per decade [S1]. Can operate −40 to +85 °C [S1]. | 5× slower at 1 nA (5 kHz) [S1]. Specified only from −5 to +75 °C [S1]. Dual ±5 V supply preferred. 18-week lead time (snippet). |
| ADL5303 | Cheaper ($14, snippet). 100 pA–10 mA [S3]. | About 12× slower than the ADL5304 at 1 nA (2 kHz) [S3]. Built for fibre-optic power monitors. |
| AD8304 | 100 pA–10 mA, 2 kHz at 1 nA [S28]. | Slow at low current. 25-week lead time (snippet). Older part. |
| Switched-gain linear TIA | Linear, simple to calibrate, low noise, bandwidth set by its own components. | Covering seven decades needs three or four ranges. Each switch causes a glitch and a settling gap, and switching happens exactly when a fireball brightens fast. It also needs control logic in the fast path. |
| (Variant) Two fixed linear TIAs on two diodes, a large one for faint light and a small one for bright | No switching. Both channels always recording. Linear. | Two optical paths to match and calibrate. Twice the front end. Each channel still covers only about three to four useful decades *(estimate)*. |

**Recommendation: ADL5304**, on the evaluation board for the first unit and
then on the head board. **The LOG114 is the fallback** if the ADL5304 becomes
hard to obtain, accepting a slower response at dark sites. The two-diode
linear variant is worth one bench experiment later, as a cross-check on the
log amp's calibration, not as the main design.

### 6.5 (d) Alternatives to the S1337-1010BR

The price notes found the S1337-1010BR marked "no longer stocked" at Farnell,
with no confirmed seller. Its datasheet also says **−20 to +60 °C** operating
[S5], short of the −30 °C target.

| Option | Area | Sensitivity | Capacitance at 0 V | Temperature | Availability | Trade-off |
|---|---|---|---|---|---|---|
| S1337-1010BR (baseline) | 100 mm² | 95 µA at 100 lx [S5] | 1,100 pF [S5] | −20 to +60 °C [S5] | Quote only | Reference design. |
| S1337-1010BQ (quartz window) | 100 mm² | 78 µA at 100 lx typ.; 0.33 A/W at 633 nm [S5] | 1,100 pF [S5] | −20 to +60 °C [S5] | £90.35 at RS UK, 25 in stock (snippet); listed at element14 AU | About 18% less light. Same cold limit. UV response is unused here. |
| **Vishay BPW34, array of about 13 in parallel** | 7.5 mm² each [S18]; 13 × 7.5 ≈ 98 mm² | 70 µA at 1 klx each [S18], so 13 give about 0.91 µA/lx *(arithmetic)* | 70 pF each [S18], so 13 give about 910 pF | **−40 to +100 °C** [S18] | A mainstream part. Stocked widely; price **not confirmed** in this pass. | Nearly the same sensitivity and capacitance as the baseline, a wider temperature range and no supply risk. Thirteen parts to place and match; acceptance ±65° each [S18]. A thermal "hot spot" on one diode skews nothing important. |
| OSI Optoelectronics PIN-10D family | 100 mm² (not confirmed from a datasheet in this pass) | not confirmed | not confirmed | not confirmed | PIN-10D £131.13 at RS UK; PIN-10DP/SB about $82.72 at Digi-Key with 41 in stock (snippets) | Costlier, and the variant differences are unread. |
| Thorlabs FDS1010 | 10 × 10 mm | not confirmed (page not readable) | not confirmed | not confirmed | Thorlabs direct | Not a mainstream distributor. |

**Recommendation:** buy one S1337-1010BQ for the first bench test as the
closest match to the published design. **Plan the head board around a BPW34
array**, which removes both the supply problem and the −20 °C limit. Both go
side by side on the bench and on the sky for comparison.

### 6.6 (e) Converter settings and noise

- ADS1256 (8 inputs) or ADS1255 (2 inputs); otherwise identical [S4]. The
  Waveshare board on the shopping list uses the ADS1256.
- **Data rate 2,000 samples/s:** register DRATE = `10110000`, which averages
  15 results of the 30 kHz first filter stage, with a 7.68 MHz clock [S4].
- **Input buffer on.** The input then accepts AGND to AVDD − 2 V, which is
  0–3 V at 5 V supply [S4]. The ADL5304 output spans 0.5–2.5 V over its full
  range [S2], so it fits.
- **Gain 1, 2.5 V reference.** Measure single-ended between the input and the
  ADL5304's analogue ground. Leave a spare input for a thermistor at the
  photodiode (section 6.9).
- **Noise at these settings: 4.17 µV RMS** (buffer on, gain 1, 2,000
  samples/s), equal to 21.2 effective bits [S4].
- In light units: at 200 mV per decade, 4.17 µV is 2.1 × 10⁻⁵ decade, or about
  **0.00005 magnitude** *(arithmetic)*. The converter's own noise is
  negligible.
- The ADL5304's output noise is below 6 µV/√Hz for inputs above 1 nA [S2].
  Over about 900 Hz that is about 180 µV RMS, or about **0.002 magnitude per
  sample** *(arithmetic)*.
- Shot noise of the photocurrent itself is about 0.05% at 1 nA in 900 Hz
  *(arithmetic)*.
- **Electronic noise is not the limit.** Sky variation, scintillation and
  lamp flicker are.
- **Filter.** The averaging filter's response falls 3 dB at roughly 0.44 ×
  2,000 ≈ 880 Hz, with its first zero at 2,000 Hz *(arithmetic from the sinc
  response in [S4])*. Settling time after a restart is 0.68 ms at 2,000
  samples/s [S4]. Its group delay, the fixed lag between light arriving and
  the sample that reports it, is about half that *(estimate; measure)*.
- **Clock: supply CLKIN from the Pico** (an external clock of 0.1–10 MHz is
  allowed [S4]) instead of the Waveshare board's own crystal. The RP2350 can
  produce exactly 7.68 MHz if its system clock is 153.6 MHz, which is 12 MHz ×
  128 / 10 *(arithmetic)*. That this exact setting is reachable with the
  RP2350's clock dividers is **not confirmed**. Then sample timing and pulse
  capture share one crystal. If the Waveshare board is used unmodified for the
  first test, the Pico instead time-stamps every data-ready edge, which also
  works.

### 6.7 (f) Time-stamping against the pulse

In the Pico 2 firmware (Rust):

1. One timer, at the system clock (about 6.5 ns resolution at 153.6 MHz)
   through a PIO state machine, or the 1 µs system timer as a simpler start.
   It captures the rising edge of `PPS_L1` and the falling edge of the
   converter's data-ready line (`DRDY`) for every sample.
2. Each sample gets a running sample number. Once per second the Pico sends
   the sample number of the last sample before the pulse, plus the timer
   interval between that sample's data-ready edge and the pulse. That is
   exactly the `lm_pps` record in `interfaces.md`.
3. The HUB numbers the second from gpsd's time. It writes `lm` blocks with the
   UTC time of the first sample, computed as data-ready time minus the
   converter's group delay. The group delay is a calibration constant from the
   bench (step 4 in section 12).
4. Expected timing accuracy per sample: the pulse jitter of 30 ns, plus timer
   resolution, plus group-delay uncertainty. Well under 0.1 ms *(estimate)*,
   against a sample spacing of 0.5 ms.
5. **Self-check:** one timing LED aimed at the light meter's photodiode
   inside the head would make a 100 ms flash every second in the data, and
   hence an end-to-end timing check. But that flash also contaminates the
   science data. Use it only on the bench, or fit a sixth LED with its own
   enable.

Rust support: the Embassy and `rp235x-hal` crates are the usual routes for
the RP2350. Their support for PIO, clock output and USB is believed adequate
but is **not confirmed** in this pass.

### 6.8 (g) Rejecting 100/120 Hz lamp flicker

- Philadelphia mains is 60 Hz, so lamps flicker at 120 Hz with harmonics. The
  published design saw 50 Hz streetlamp flicker [S29].
- **Do not filter it in hardware.** Fireball flares have real content near
  100 Hz, and a hardware notch would also eat that.
- **Sampled flicker repeats exactly.** At 2,000 samples/s a 120 Hz flicker
  pattern repeats every 50 samples (25 ms) *(arithmetic: 120 × 25 ms = 3
  cycles)*. That holds even for harmonics above 1 kHz that fold back.
- **Software removal** on the HUB or BASE:
  1. Convert the log output to linear current.
  2. Build a 120 Hz template by averaging the preceding few seconds, locked to
     the measured mains phase. (Mains frequency wanders by small amounts, so
     the template follows it.)
  3. Subtract the template.
  4. Freeze template updates while an event is in progress.

  The work must be done in linear units, because flicker is added light, not
  multiplied.
- LED streetlights may flicker at hundreds of hertz to kilohertz from their
  drivers. That would alias and cannot be removed cleanly. **Outdoor test:**
  record an hour at the site and look at the spectrum.
- An optional variant is 2,400 samples/s, an exact multiple of both 100 and
  120 Hz. It needs a 9.216 MHz converter clock *(arithmetic: 2,400 × 256 ×
  15)*, which is inside the allowed external-clock range [S4]. It is not
  needed for the first unit and would change `interfaces.md`.

### 6.9 (h) Temperature and calibration against the Moon

Temperature effects:

| Effect | Size | Source |
|---|---|---|
| ADL5304 slope drift | 195–205 mV/dec at 25 °C, −2 to +3 mV/dec over −40 to +85 °C (about 1.5%) | [S2] |
| ADL5304 offset drift | 25 µV/°C, plus reference current −70 pA/°C | [S2] |
| Photodiode sensitivity | Near 0%/°C in the visible, rising toward +1%/°C or more near 1,000 nm (read from a graph) | [S5] |
| Dark current at the 10 mV test voltage | 200 pA maximum at 25 °C, rising 1.15 times per °C | [S5] |

The last row is the one that matters. At +50 °C inside the head the dark
current could reach 200 pA × 1.15²⁵ ≈ 6.6 nA *(arithmetic)*, the same size as
the sky signal. So:

- **Keep the photodiode at zero bias.** The ADL5304's adaptive bias holds the
  diode within about ±0.6 mV typical (±2 mV maximum) of 0 V [S2]. The
  remaining leakage is that voltage divided by the shunt resistance: 2 mV /
  0.05 GΩ ≈ **40 pA worst case at 25 °C** *(arithmetic from [S2, S5])*. It
  grows as the shunt resistance falls with heat. **Bench:** dark reading with
  the diode covered at −20 °C, +25 °C and +50 °C.
- **Put a thermistor on the photodiode mount**, read on a spare converter
  input (interleaved slowly) or by the HUB. Apply temperature corrections in
  the calibration file, never in the raw records (`interfaces.md`).

Calibration:

1. **Bench, electrical.** Inject known currents (a precision voltage through
   decade resistors, 1 nA to 1 mA) into the amplifier input without the diode.
   This fits slope and intercept at three temperatures. It is independent of
   optics.
2. **Moon, optical.** The published design calibrated against the Sun and the
   Moon using JPL Horizons predictions [S29]. For the head:
   - fit the Moon's predicted brightness on clear nights across phases and
     altitudes;
   - correct for atmospheric extinction (airmass) and the diode's off-axis
     cosine response;
   - remove the sky background, using the cameras' sky brightness or nights
     either side;
   - the cleanest single moment is moonrise or moonset over a clean horizon,
     when the step size is the Moon alone.
3. **Fireballs.** Compare with the main cameras' photometry of bright events
   below saturation, and with satellite (GLM) light curves for rare very
   bright events. The research notes record GLM's threshold as about −14.

---

## 7. Cloud, rain and climate sensors

### 7.1 Cloud sensor: MLX90614 variant

Melexis variant codes from the datasheet [S6]:

- first letter: A = 5 V, B = 3 V, D = 3 V medical grade;
- second letter: A = single zone, B = dual zone, C = gradient compensated;
- third letter: A = 90°, C = 35°, F = 10°, H = 12°, I = 5°, K = 13° field of
  view.

**Use the MLX90614ESF-BCC: 3 V, gradient compensated, 35°** ($21.88 at Arrow,
snippet). Why:

- **35°** looks at one useful patch of sky. The 90° versions (BAA/AAA, as sold
  on the discontinued Adafruit boards) would also see the sensor's own hood,
  the rain lip and low hazy sky, all much warmer than the zenith. The 5–13°
  versions see too small a patch to judge cloud cover and cost more.
- **Gradient compensated (xCx)**: the sensor measures temperature gradients
  across its own package and corrects for them [S6]. Outdoors the package is
  hit by wind, rain, sun and the head's own heat, so this matters more than in
  a lab.
- **3 V** matches the HUB's 3.3 V bus directly.
- Rated −40 to +85 °C, supply current 1.3 mA typical [S6].

Mounting: the sensor must see the sky directly, not through glass [research
notes]. Point it near the zenith, not along the camera boresight. Use its own
short hood with a drip edge, and seal the metal can to the housing with an
O-ring. Water on the lens reads as "cloudy". The rain sensor's flag
(section 7.2) is used to discard those readings.

**Bus and cable.** SMBus at 10–100 kHz; each pin is 10 pF [S6]. Standard I2C
allows about 400 pF of total bus capacitance, so a short cable is fine. Keep
the lead **under about 0.5 m**, all inside the head, on the HUB's I2C bus with
ordinary pull-ups *(estimate; long runs would need a bus extender)*. Default
address 0x5A, which does not clash with the SHT45 at 0x44 [S6, SHT45 search
summary]. The MLX90614's read sequence with a repeated start working on the
Pi 5's I2C is **not confirmed**; check on the bench.

### 7.2 Rain sensor: Hydreon RG-9

From Hydreon's page [S8]:

- **Supply:** 5–15 V, or 3.3 V on a second connector. Feed it from `V12`.
- **Current:** 110 µA dry, 2–4 mA raining.
- **Outputs:** an open-collector output (500 mA, 80 V maximum), and a 3.3 V
  serial port at 1,200–57,600 baud giving eight rain-intensity levels and
  status.
- **Range:** −40 to +60 °C, but it "will not detect rain when freezing".
- **Wiring:** serial to a spare HUB UART (`RAIN_TX`/`RAIN_RX`, proposed names).
  The open-collector output goes to a HUB GPIO with a pull-up (`RAIN_OC`,
  proposed). The hardware flag still works if the serial link is unused.

### 7.3 Temperature and humidity

- **SHT45** (Sensirion): ±1.0 %RH, ±0.1 °C, I2C address 0x44 [S30]. Adafruit
  board $12.50.
- Dew on the windows forms on the **outside** surface. It is set by the
  **outdoor** dew point. One sensor inside the box is not enough:
  - **SHT45 #1 outside**, in a small radiation-shielded, ventilated pocket
    under the head (out of the sun and sky view), measuring outdoor air.
  - **SHT45 #2 inside**, measuring box air, to watch the desiccant and catch
    a seal failure early.
  - Both have address 0x44, so they go on two different I2C buses on the Pi 5,
    or a different-address variant is used. Whether such a variant exists is
    **not confirmed**.
- **Window glass temperature:** two or three small temperature sensors bonded
  to window bezels (for example 1-Wire sensors on one HUB GPIO). Part and
  accuracy **not chosen**.

### 7.4 Dew-point control (HUB software, with hardware backstop)

1. From outdoor temperature T and humidity RH, compute the dew point T_d with
   the Magnus approximation, γ = ln(RH/100) + a·T/(b + T) and
   T_d = b·γ/(a − γ). Common constants are a = 17.62 and b = 243.12 °C
   *(standard formula; the exact constants should be taken from Sensirion's
   application note, not re-read here)*.
2. **Window heaters on** when the coldest bezel is below T_d + 3 K. **Off**
   above T_d + 5 K. The 2 K gap stops rapid cycling. The margins are a
   starting point *(estimate)* to tune in the soak test (spec T8).
3. The fan runs all night regardless. It carries the electronics' 30 W or so
   to the windows. That is the main defence (section 8.1), and the heaters are
   the top-up.
4. Every decision is logged as JSON Lines with all inputs, for tuning.

---

## 8. Heater and fan

### 8.1 Sizing: keeping seven windows above the dew point

Heat balance on the window glass, per square metre *(estimate)*:

- **Sky loss.** A window facing a clear sky loses heat by radiation; the clear
  sky is far colder than the air. Take a net radiative loss of about
  q ≈ 60 W/m² at night *(estimate)*.
- **Inside.** Warm box air at T_i heats the glass with a coefficient h_in:
  about 15 W/m²K with the fan blowing across it, about 3 W/m²K in still air
  *(estimates)*.
- **Outside.** Outdoor air at T_a with light wind: h_out ≈ 10 W/m²K
  *(estimate)*.
- **Balance:** h_in(T_i − T_g) = h_out(T_g − T_a) + q. With x = T_g − T_a and
  the box interior 10 K above outdoor air:
  - **with the fan**: 15(10 − x) = 10x + 60, so x = **+3.6 K**. The glass
    sits above air temperature and therefore above the dew point. No dew.
  - **without the fan**: 3(10 − x) = 10x + 60, so x = **−2.3 K**. The glass is
    below air temperature, and dews whenever humidity is above roughly 85%.

**So the fan does most of the work. The window heaters cover calm, humid,
clear nights, and the period after a cold start.** Each window (about 35 mm
clear) has an area of about 9.6 × 10⁻⁴ m². At 60 W/m² that is about 0.06 W
of sky loss per window *(arithmetic)*. A ring heater of **about 1 W per
window** therefore gives a wide margin, for about **7 W** across seven
windows. Seven is the spec's count: four cameras, spectral, fast camera and
light meter. Use resistive rings or flexible heater film around each bezel,
on one switched 12 V channel (`HEAT_EN`). The part is **not found** in the
price notes.

**Warm-bay heater: about 15 W**, matching the spec's "up to 15 W". Sizing is
in section 3.6. It is switched by hardware (section 8.3), with the HUB able
to inhibit it but not to force it on.

**Outdoor test (spec T8):** log glass, air and dew-point temperatures with the
heaters disabled for a few nights to check the balance above.

### 8.2 Control by the HUB, and failing safe if the HUB hangs

- **Outputs:** `HEAT_EN` (window heaters), `FAN_EN` (fan), and a proposed
  `WDOG_KICK`. Each heater or fan output is a logic-level MOSFET on the head
  I/O board, switching the 12 V branch, with a slow gate for soft switching.
- **Watchdog:** a hardware retriggerable timer, about 10 s *(estimate)*. The
  HUB's control program must toggle `WDOG_KICK` at least once a second. If the
  program hangs, the kernel hangs, or the HUB is off:
  - `HEAT_EN` is overridden **off**, and the window heaters fall back to the
    hardware thermostat (section 8.3). A stuck-on heater in summer is the
    dangerous failure; a stuck-off heater only costs dewy images.
  - `FAN_EN` is overridden **on**. Fan running is always safe; fan stopped
    risks hot spots and dewed windows.
- **Reset:** the watchdog may also pulse the HUB's power off and on through
  the buck enable, after a longer timeout (several minutes). That gives remote
  recovery from a hang without anyone climbing the mast. Whether to do this
  is an owner question (section 14).

### 8.3 Thermostat backstop

Two independent hardware limits, needing no software:

1. **Over-temperature cut-out.** A normally-closed bimetal thermal switch in
   series with **every** heater feed, mounted on the warm bay wall. It opens
   at about +45 °C *(setpoint estimate; part not chosen)*. This protects
   against a failed-on MOSFET as well as against software.
2. **Cold-start thermostat.** A thermistor and comparator on the head I/O
   board does two jobs:
   - turns the warm-bay heater **on** whenever the bay is below about +5 °C;
   - **holds the HUB's 5 V buck off** (enable pin below 1.2 V [S17]) until the
     bay is above about 0 °C.

   It has hysteresis, so the HUB does not cycle on and off near the
   threshold. The thresholds are set by the Pi 5's 0 °C rating [S9] and
   should be revised after the freezer test.

---

## 9. Network inside the head

### 9.1 Which switch

Ports needed: uplink + C1–C5 + HUB = **7**, so an 8-port gigabit switch.

| | Consumer (TP-Link TL-SG108, about $25) | Wide-temperature (Tripp Lite NGI-U08, $228.99, snippet) |
|---|---|---|
| Rated range | 0 to +40 °C (TL-SG108S datasheet; TL-SG108 page not explicit) [S23] | −40 to +75 °C (price notes) |
| Power input | Wall adapter, 3.75 W max [S23] | 12–56 V DC typical of this class (not confirmed for this model) |
| Mounting | Desk | DIN rail |

**The risk of a consumer switch outdoors.** The head box will reach about
+50 °C or more on a summer day and stay near outdoor temperature on winter
nights until warmed. A consumer switch would be outside its rating at both
ends. The switch is a **single point of failure**: if it locks up, all five
cameras and the HUB are lost at once, and there is no way in remotely to
reset it. Unless it is also on a HUB-controlled power switch, which cannot
help if the HUB itself is behind the locked-up switch.

**Recommendation:**

- First bench unit: a consumer switch on the desk is fine.
- First outdoor unit: a wide-temperature 12 V DC switch.
- Head board: a switch chip on the board (later; part not chosen).

The PoE splitter passes data through on its own network port [S19, S20], so
the switch sees an ordinary uplink.

### 9.2 Cameras on 12 V directly, or by PoE from a PoE switch

| | 12 V direct, a load switch per camera (recommended) | PoE switch in the head |
|---|---|---|
| Conversions | One (cable PoE to 12 V) | Two or three (cable PoE to 48–56 V for a PoE switch, then each camera's own PoE converter). Roughly 10% loss per stage, about 2 W more heat *(estimate)* |
| Remote camera reset | HUB switches `CAM_PWR_Cn` | A managed PoE switch can power-cycle ports |
| Parts | Load switches on the head I/O board | PoE switch (63 W Tenda $70.55, 10/100 ports only, indoor) plus PoE modules on cameras |
| Wiring | Two power wires plus a network cable per camera | One cable per camera |
| Temperature | Load switches are easy to rate to −40 °C | Wide-temperature PoE switches cost more (none priced) |

**Recommendation: 12 V direct**, with a HUB-controlled load switch per camera.
This gives the same remote reset for less money, power and heat.

### 9.3 Cabling and connectors inside the head

- **Network:** short shielded patch leads with latching RJ45, or the camera
  boards' own pigtails (the Videology board uses a supplied cable, 60C5030
  [S16]). Tie down every plug: daily thermal cycling works loose connectors.
- **12 V:** 18–20 AWG to cameras, heavier for heaters. Lever-clamp or screw
  terminals on a fused distribution strip. Inline fuse holders (IP67 blade
  type $3.89, snippet) only outside the sealed box.
- **Signals:** latching connectors (JST-GH style) for PPS, UART, I2C and the
  watchdog. Qwiic/STEMMA QT boards use non-latching JST-SH; acceptable on the
  bench, but glue or clip them in the head.
- **Through the wall:** the network cable through the L-com WPBHC6 bulkhead
  ($38.59). GPS antenna by a bulkhead coaxial connector. Cloud and rain
  sensors on sealed circular connectors (M8/M12 class, not chosen).
- **Light meter front end:** the photodiode and ADL5304 on one small board
  behind the L1 window, leads under 5 cm, guard ring around the input. Only
  `V5A`, ground and the 0.5–2.5 V output (plus the thermistor) leave that
  board.

---

## 10. Lightning and surge

> **Not safety or certification advice.** This section records what
> manufacturers and the trade literature say is normally done. Installation
> earthing and lightning protection are governed by local codes (in the
> United States, the National Electrical Code, NFPA 70, and for lightning
> protection systems NFPA 780 / UL 96A). **A qualified electrician or engineer
> must review the installation design**, and the product's instructions must
> be reviewed as part of the compliance work in `DECISIONS.md`.

What is normally done for a wall- or mast-mounted device fed by one network
cable:

1. **Surge protector where the cable enters the building**, bonded with a
   short, direct conductor to the building's grounding electrode system.
   - Axis: a protector "placed where the Ethernet cable is about to enter the
     building" diverts surges to ground [S31].
   - Bosch: protectors at the building entrance **and** at the camera [S32].
   - i-PRO: connect multiple protectors to the same earth ground, and replace
     a protector after it has taken a strike [S33].
2. **Shielded cable with an unbroken shield**, carried through to a grounded
   injector or switch at the indoor end. A shield helps only if it has that
   continuous path to ground [S31]. Bosch also calls for cables in grounded
   metal conduit along the whole run [S32].
3. **Bond the head and its mast.** The metal enclosure and bracket are bonded
   to the mast, and the mast to the same grounding system. Separate earths at
   the two ends of a cable create a voltage difference during a strike; that
   is the common way such equipment is damaged.
4. **The single biggest factor is the ground connection.** A protector with a
   poor ground does nothing [S34]. Protection reduces damage; it does not
   prevent it in a direct or near strike [S34]. Field reports describe cameras
   destroyed even with grounding in place [S35].
5. **Building-entry protectors on communications circuits.** In the United
   States, NEC Article 800 deals with protectors on communications circuits
   entering buildings. A 2025 NEC revision proposal moves grounding, bonding
   and overvoltage protection for limited-energy systems into a new article
   and requires primary and secondary protectors to be listed (UL 497A for
   secondary protectors) [S36]. **Which article applies to a PoE network cable
   run from an outdoor mast, and what it requires, is a question for the
   electrician.**

What it means for this design:

- The protector at the building entry must be rated for **802.3bt four-pair
  power** (90 W) and gigabit data. Whether the TRENDnet ($119) and L-com
  ($246.99) protectors on the shopping list carry four-pair 802.3bt is **not
  confirmed**.
- A second protector at the head is advised by Bosch [S32]. The Planet
  splitters state 6 kV surge protection [S19]; the IPOE-176S's rating was not
  read.
- The head's metal box has a bonding stud. The PoE splitter's DC output is
  isolated from the cable by design, so the head's 0 V can be tied to the box.
- The GPS antenna is the other conductor reaching outside. Its coaxial shield
  is bonded at the box wall. A coaxial surge arrester for it is **not chosen**.

---

## 11. First-unit build approach

### 11.1 Bought modules now, one custom board later

| Function | First unit (bought modules joined by wiring) | Later, on one custom "head board" |
|---|---|---|
| PoE to 12 V | Type 4 splitter module (Planet IPOE-176S class) | PoE controller chip plus DC/DC on the board |
| 12 V to 5 V for HUB | Pololu D36V50F5 | On board |
| Low-noise 5 V and 3.3 V timing rail | **Small head I/O board** (see below) | On board |
| HUB | Raspberry Pi 5 4 GB + cooler | Possibly Compute Module 5 on the head board (production lifetime and fit to be checked; Pi 5 is in production until at least January 2036 [S9]) |
| GPS | SparkFun MAX-M10S breakout + IP66 antenna | GPS module on board |
| PPS buffer, LED sinks, fibre holders | **Head I/O board** | On board |
| Heater/fan MOSFETs, watchdog, cold-start interlock, camera load switches | **Head I/O board** | On board |
| Light meter | ADL5304-EVALZ + photodiode + Waveshare ADS1256 board + Pico 2 | ADL5304 + ADS1256 + RP2350 on a small board behind the L1 window, cabled to the head board |
| Switch | Wide-temperature 8-port 12 V DC switch | Switch chip on board |
| Sensors | MLX90614ESF-BCC on a small carrier, RG-9, two SHT45 boards | Unchanged (they are remote by nature) |

The **head I/O board** is the only custom electronics in the first unit. It
is a small two-layer board, or hand-wired perfboard for the very first
prototype, carrying:

- the 3.3 V timing regulator;
- the PPS buffer tree (four 74LVC1G17);
- five LED current sinks with trimmers and fibre holders;
- three MOSFET outputs (window heaters, bay heater, fan) and five camera load
  switches;
- the watchdog;
- the cold-start comparator and its thermistor;
- connectors.

### 11.2 Connector and wiring list

Names from `interfaces.md` in **bold**. *Proposed* names are additions this
document asks to have added there (section 13).

| Signal | From | To | Type | Notes |
|---|---|---|---|---|
| **V_CABLE** | Bulkhead WPBHC6 | PoE splitter input | Shielded RJ45 | Never anywhere else |
| **V12** | Splitter output | Fused distribution strip | Screw or lever terminals, 16–18 AWG | |
| **V12** branches | Strip | C1–C5 (via *CAM_PWR_C1…C5*), SW, heaters, fan, RG-9, buck, regulators | 18–20 AWG | One fuse per branch |
| **V5** | Pololu buck | HUB 5 V input | 18 AWG, short | Buck enable from cold-start interlock |
| *V5A* | I/O board regulator | L1 board | 3-wire with ground | Analogue supply |
| *V3P3_T* | I/O board regulator | G1, PPS buffers, LED sinks, watchdog | On board | Always on |
| **PPS** | G1 time-pulse pad | I/O board buffer input | Twisted pair with ground, under 0.3 m | 3.3 V logic |
| *PPS_HUB* | I/O board | HUB GPIO18 (pin 12) | JST-GH | Series resistor |
| *PPS_L1* | I/O board | Pico 2 GPIO | JST-GH | Series resistor |
| **LED_T1…LED_T5** | Current sinks | LEDs on the I/O board | On board | Light leaves by fibre |
| *TL_EN* | HUB GPIO | I/O board | JST-GH | Optional lights-off |
| GPS_TX / GPS_RX | G1 UART | HUB UART0 (GPIO14/15) | JST-GH | 3.3 V |
| I2C_SDA / I2C_SCL bus 1 | HUB | MLX90614, SHT45 inside | JST-GH, under 0.5 m | Pull-ups at HUB |
| I2C bus 2 | HUB | SHT45 outside | JST-GH via sealed connector | Second bus because both SHT45 are 0x44 |
| *RAIN_TX / RAIN_RX*, *RAIN_OC* | RG-9 | HUB spare UART and GPIO | Sealed circular connector | 3.3 V serial, open-collector flag |
| **HEAT_EN** | HUB GPIO | I/O board window-heater MOSFET | JST-GH | Overridden off by watchdog |
| *HEAT_BAY* | Cold-start comparator | Bay-heater MOSFET | On board | HUB may inhibit, cannot force on |
| **FAN_EN** | HUB GPIO | I/O board fan MOSFET | JST-GH | Overridden on by watchdog |
| *WDOG_KICK* | HUB GPIO | I/O board watchdog | JST-GH | Toggle at least 1 Hz |
| *CAM_PWR_C1…C5* | HUB GPIO | I/O board load switches | JST-GH | Default on at power-up |
| L1 USB | Pico 2 | HUB USB | USB, short | Data and firmware updates |
| L1 SPI, DRDY, CLKIN | Pico 2 | ADS1256 board | Short ribbon | Same board stack |
| F1 CSI | GS camera | HUB camera connector | Ribbon (Pi 5 needs its own smaller connector cable) | Keep short |
| Network | C1–C5, HUB, splitter data port | SW | Shielded patch, latching | |
| GPS antenna | Bulkhead | G1 | Coaxial | Shield bonded at box wall |
| Bonding | Box stud | Mast and building ground | Heavy copper | Electrician's design |

### 11.3 Parts table (first unit)

Prices from `../docs/sample-shopping-list.md` and the price notes. "—" means
no price was found; nothing here is a quote or an order.

| Part | Qty | Each | Trust | Note |
|---|---|---|---|---|
| PoE injector, 90 W 802.3bt (Cudy POE350 / StarTech POEINJ1G90W / Tripp Lite NPOEI-90W-1G) | 1 | $126.99 / $224.99–229.99 / $254.99 | Snippet | Already Type 4 |
| PoE splitter, Type 4, 12 V (Planet IPOE-176S) | 1 | — | Not found | Replaces the Type 3 L-com POESOD1GBT-LC ($211.99) and Planet IPOE-175S (£156.63) |
| Surge protector, building entry | 1 | $119–246.99 | Mixed | Confirm four-pair 802.3bt rating |
| Outdoor shielded cable, 100 ft | 1 | $49.99 | Page | Confirm solid copper |
| Bulkhead L-com WPBHC6 | 1 | $38.59 | Page | |
| Pololu D36V50F5 | 1 | $44.95 | Page | |
| Raspberry Pi 5 4 GB + Active Cooler | 1 | $130 + $13.50 | Page | |
| SparkFun MAX-M10S breakout | 1 | $45.95 | Page | Check the time-pulse pad |
| Adafruit GPS antenna, 5 m, IP66 | 1 | $21.50 | Page | |
| 74LVC1G17 buffers, LEDs, transistors, trimmers, MOSFETs, comparator, regulators | set | — | Not priced | Small parts for the I/O board |
| Plastic fibre / flexible light pipe | 5 | about £5.75 per metre | Snippet | Or 3 mm rigid pipe $0.78 |
| ADL5304-EVALZ | 1 | about $145 | Snippet | 10-week lead time noted |
| Waveshare ADS1256 board | 1 | $34.99 | Page | |
| Raspberry Pi Pico 2 | 1 | $6.25 | Page (out of stock) | |
| Photodiode S1337-1010BQ | 1 | £90.35 | Snippet | For the first test |
| Photodiode BPW34 ×13 | 13 | — | Not priced | For the head-board path |
| MLX90614ESF-BCC | 1 | $21.88 | Snippet | 16-week lead time noted |
| Hydreon RG-9 | 1 | $49 | Page | |
| Adafruit SHT45 | 2 | $12.50 | Page | |
| Switch, wide-temperature (Tripp Lite NGI-U08) | 1 | $228.99 | Snippet | Consumer TL-SG108 about $25 for the bench only |
| Window ring heaters, bay heater, fan, thermal cut-out | set | — | Not found | |
| IP67 inline fuse holders | as needed | $3.89 | Snippet | |

---

## 12. Bench plan

Everything here happens on a desk before any enclosure exists. Each step says
what it proves.

| Step | What | Proves |
|---|---|---|
| 1. Power | Injector + 100 m of the real cable on a reel + PoE splitter + power-resistor loads. Step loads 0 → 25 W; run to cut-off; measure `V12` dip, cable temperature and splitter efficiency. Repeat with a Type 3 setting if the injector allows it. | The power budget (3.2–3.5), real class limits, brown-out behaviour, bulk capacitor value. |
| 2. Clock | HUB + MAX-M10S on the desk window sill. gpsd + chrony + `pps-gpio` (and `pps-rp1` if present). `ppstest`, `chronyc sourcestats` over 24 h. Feed a HUB GPIO toggle into the receiver's event input to measure the HUB's own PPS delay. Then BASE (or any PC) as a chrony client over one switch, with `camcheck` loading the link. | The 1 µs and tens-of-µs claims in section 5. Fixed offsets to configure. |
| 3. Timing lights | I/O board timing section (perfboard first) + one camera board and lens in a dark room. Trim range from 1 µA to 1 mA. Measure the optical rise against PPS with a fast photodiode. Photograph the blob from LED-in-shade and from fibre, at 10, 20, 50 mm. | Brightness trimmable to "bright but not saturated" (4.3), the delay figure (4.4), the blob size (4.6), fibre versus LED choice. |
| 4. Light meter | ADL5304-EVALZ + photodiode + Waveshare ADS1256 + Pico 2, Rust firmware v0. (a) Inject decade currents 1 nA–1 mA for slope and intercept. (b) Bandwidth at 1, 10, 100 nA background with a modulated LED. (c) A timing LED flash onto the diode for an end-to-end check of the time stamps. (d) An indoor lamp for flicker removal. (e) Dark reading at −20, +25, +50 °C (freezer and warm box). (f) Full sun on a covered diode window, with a current meter in series, to check input protection. | Sections 6.2–6.9, especially the low-current speed with a real diode (the main unknown). |
| 5. Sensors | MLX90614-BCC, RG-9, two SHT45 on the HUB. A clear night and a cloudy night outdoors; watering-can test for the rain flag. | Bus works on the Pi 5 at the chosen cable lengths; cloud signal size at this site. |
| 6. Cold and control | HUB, switch, I/O board, cameras on a plate in a chest freezer (about −18 °C) inside a foam box, as a mock warm bay. Cold-start interlock, bay heater warm-up time, watchdog behaviour (kill the control program, unplug the HUB), thermal cut-out. | Section 3.6 and section 8; whether the Pi 5 boots below 0 °C (outside rating). |
| 7. Everything at once | All modules on one plate, 48-hour run. Check the light meter data for converter noise or switch noise, light leaks from indicator LEDs, and power totals. | Integration before metalwork. |
| 8. Then the enclosure | Box, warm bay, windows, heaters, outdoor soak (spec T8). | Section 8.1's heat balance in reality. |

---

## 13. Where this strains the specification or `interfaces.md`

These files were **not edited**; the owner or whoever maintains them should
decide.

1. **Type 3 versus Type 4.** The spec says "51–71 W available". This document
   recommends Type 4, and the splitters on the shopping list are Type 3 only.
2. **−30 °C (proposal G).** The Pi 5 (0 °C), Pico 2 (−20 °C), S1337 photodiode
   (−20 °C) and any consumer switch (0 °C) are rated short of it. A warm bay
   and a cold-start interlock are needed, and the spec does not mention them.
3. **"Heater up to 15 W"** becomes two heaters: about 7 W of window rings
   (`HEAT_EN`) plus a 15 W warm-bay heater that the HUB does not control.
4. **`PPS` is "3.3 V logic"**: true for the MAX-M10S at 3.3 V, false for the
   PA1616S (2.8 V). This document recommends the MAX-M10S.
5. **"A small fixed patch of pixels near one corner"**: physically a soft blob
   about 200–1,000 pixels across (4.6). "Each LED sits inside its camera's
   shade" changes to "a fibre end in each shade" if the recommendation is
   accepted.
6. **Light meter clock:** `interfaces.md` says samples are "counted from the
   controller's own clock". With the bought converter board the sample timing
   comes from the converter's crystal unless the Pico supplies its clock.
   Recommended: the Pico supplies it.
7. **Proposed new names** for `interfaces.md` section 6: `V5A`, `V3P3_T`,
   `PPS_HUB`, `PPS_L1`, `TL_EN`, `HEAT_BAY`, `WDOG_KICK`, `CAM_PWR_C1…C5`,
   `RAIN_TX`, `RAIN_RX`, `RAIN_OC`.
8. **Site detection limit.** The spec's light meter test (T9) holds, but at a
   suburban site the useful threshold is likely about magnitude −6 to −7, not
   the published −4 (6.2).

---

## 14. Open risks and owner questions

Risks, largest first:

1. **Log-amp speed with a large photodiode at dark-sky currents** is
   unmeasured (6.3).
2. **Cold:** the Pi 5 below 0 °C, and whether the warm bay reaches temperature
   in wind at −30 °C (3.6).
3. **Timing-light glow** spreading into the star field (4.6).
4. **Type 4 splitter** price and availability unknown. Only one candidate
   found, IP30, so it must be inside the sealed box (3.3).
5. **Camera boards' power and temperature range** are unknown for the Alibaba
   candidates.
6. **The surge protector's** four-pair 802.3bt rating is unknown (10).

Questions for the owner:

- Accept Type 4 end to end? It mostly changes the head splitter.
- Accept the warm bay and cold-start delay? On a −20 °C night the head would
  take roughly 15–30 minutes before the HUB starts *(estimate)*.
- Fibre-fed timing lights instead of LEDs in the shades?
- May the watchdog power-cycle a hung HUB automatically?
- Use a BPW34 array instead of the Hamamatsu diode for the product?
- Measure the sky brightness at the test site (a sky quality meter, or the
  cameras themselves) to settle the light meter's useful threshold?

---

## 15. Sources

| Tag | Source | Used for |
|---|---|---|
| S1 | Texas Instruments, LOG114 datasheet, SBOS301C (rev. Dec 2025), https://www.ti.com/lit/ds/symlink/log114.pdf | LOG114 range, slope, bandwidth table, temperature |
| S2 | Analog Devices, ADL5304 datasheet Rev. A (copy via chipsmall.com mirror, https://datasheet.chipsmall.com/ADL5304ACPZ-RL/522208.pdf; analog.com timed out) | ADL5304 range, bandwidth, noise, bias, temperature, supplies, settling |
| S3 | Analog Devices, ADL5303 datasheet Rev. 0 (via https://cdn.components.ru/media/PDF/2547331.pdf and https://pdf.jiepei.com/adl5303-21979869.html) | ADL5303 range and about 2 kHz at 1 nA |
| S4 | Texas Instruments, ADS1255/ADS1256 datasheet, https://www.ti.com/lit/ds/symlink/ads1256.pdf | Noise tables, data rates, DRATE code, settling, input range, clock |
| S5 | Hamamatsu, S1337 series datasheet KSPD1032E, https://www.hamamatsu.com/content/dam/hamamatsu-photonics/sites/documents/99_SALES_LIBRARY/ssd/s1337_series_kspd1032e.pdf | Area, responsivity, Isc at 100 lx, capacitance, dark current, shunt resistance, −20 to +60 °C |
| S6 | Melexis, MLX90614 datasheet Rev 021 (2 Jun 2026), https://media.melexis.com/-/media/files/documents/datasheets/mlx90614-datasheet-melexis.pdf | Variant codes, FOV, gradient compensation, SMBus limits, supply current, temperature |
| S7 | Texas Instruments, SN74LVC1G17 datasheet SCES351Y, https://www.ti.com/lit/ds/symlink/sn74lvc1g17.pdf | Propagation delay, thresholds |
| S8 | Hydreon, RG-9 product page, https://rainsensors.com/products/rg-9/ | Supply, current, outputs, serial, temperature |
| S9 | Raspberry Pi, Raspberry Pi 5 product brief RP-008348-DS, https://pip-assets.raspberrypi.com/categories/892-raspberry-pi-5/documents/RP-008348-DS-10-raspberry-pi-5-product-brief.pdf | 0–70 °C, 5 V 5 A, production to January 2036 |
| S10 | Pi 5 power measurements: Tom's Hardware review, https://www.tomshardware.com/reviews/raspberry-pi-5 ; Jeff Geerling, https://jeffgeerling.com/node/3401 ; raspberry.tips, https://raspberry.tips/en/faq/raspberry-pi-power-consumption-update-2026-all-models-compared (via search summary) | HUB power range |
| S11 | u-blox, MAX-M10S datasheet UBX-20035208, https://content.u-blox.com/sites/default/files/MAX-M10S_DataSheet_UBX-20035208.pdf | Time-pulse accuracy, temperature, currents, V_IO |
| S12 | CDtop, PA1616S datasheet v03, https://cdn.shopify.com/s/files/1/1560/1473/files/CD_PA1616S_Datasheet.v03.pdf | PPS accuracy and level, temperature, current |
| S13 | Raspberry Pi, Pico 2 product brief and product page, https://www.raspberrypi.com/products/raspberry-pi-pico-2/ (via search summary) | −20 to +85 °C |
| S14 | TI TPS23731 PoE overview, https://www.ti.com/document-viewer/lit/html/SLVSER7/GUID-BCD10938-C807-42CB-A573-E01336120831 ; Cisco UPOE+ white paper | Type 3/4 PSE and PD power |
| S15 | IEEE 802.3bt task force materials: https://www.ieee802.org/3/bt/public/sep15/dwelley_2_0915.pdf ; Annex 145C draft, https://grouper.ieee.org/groups/802/3/bt/public/nov17/Annex_145C_markup.docx | 12.5 Ω per pair-set, 0.0938 Ω/m (drafts, not the final published standard) |
| S16 | Videology 801-IP-678: datasheet https://www.videologyinc.com/hubfs/pdfs/pds_801-IP-678-xyzp.pdf ; blog https://www.videologyinc.com/blog/ndaa-and-onvif-compliant-4k-ip-camera-videology-801-ip-678 ; reseller https://aegis-elec.com/videology-801-ip-678.html (via search summary) | 2.7 W typical, 4.2 W max, 5–15 V, −30 to +80 °C |
| S17 | Pololu D36V50F5 product page, https://www.pololu.com/product/4091 | Input range, current, efficiency, enable, protections |
| S18 | Vishay, BPW34 datasheet rev. 2.1, https://www.vishay.com/docs/81521/bpw34.pdf | Area, Ik at 1 klx, capacitance, temperature |
| S19 | Planet IPOE-175S product page, https://www.planet.com.tw/en/product/ipoe-175s | Type 3 PD, 12 V 5 A, 65.6 W input at full load, 6 kV, −40 to +75 °C |
| S20 | Planet IPOE-176S product page, https://www.planet.com.tw/en/product/ipoe-176s | Type 4 PD, 12 V 6.8 A, 70 W, −40 to +75 °C, IP30 |
| S21 | Austin's Nerdy Things, "Revisiting microsecond accurate NTP for Raspberry Pi with GPS PPS in 2025", https://austinsnerdythings.com/2025/02/14/revisiting-microsecond-accurate-ntp-for-raspberry-pi-with-gps-pps-in-2025/ | Pi 5 gpsd/chrony/PPS configuration and observed offsets |
| S22 | Community sources via search: Jeff Geerling time-pi, https://github.com/geerlingguy/time-pi ; austinsnerdythings PTP posts; Raspberry Pi kernel issue https://github.com/raspberrypi/linux/issues/5430 | `pps-rp1` overlay mention, a 58 µs fixed offset report, PPS breakage after updates |
| S23 | TP-Link: TL-SG108 page https://www.tp-link.com/us/service-provider/unmanaged-switch/tl-sg108/ ; TL-SG108S v3.0 datasheet https://static.tp-link.com/upload/product-overview/2026/202609/20260924/TL-SG108S_v3.0_Datasheet.pdf (via search summary) | 3.75 W max, 0–40 °C |
| S24 | Wikipedia, "Lux" and "Orders of magnitude (illuminance)", https://en.wikipedia.org/wiki/Orders_of_magnitude_(illuminance) | 2.54 µlx for magnitude 0, 82% through clear air, Moon and night-sky illuminance |
| S25 | Canonical, "How to synchronize two Raspberry Pi 5s using LinuxPTP", https://canonical-industrial-documentation.readthedocs-hosted.com/en/latest/iot-communication-protocols/how-to/rpi5-ptp-time-sync | Pi 5 hardware time-stamping |
| S26 | IETF list post, "Rpi5 and hardware PTP", https://mailarchive.ietf.org/arch/msg/l4s-discuss/0_vtoK0rMDapNUxcptmrYyD2Y9A/ | Pi 5 ptp4l and `ethtool -T` |
| S27 | Unihedron, magnitude conversion, https://unihedron.com/projects/darksky/magconv.php | mag/arcsec² to cd/m² |
| S28 | Analog Devices AD8304 datasheet statement via search (product page https://www.analog.com/en/products/ad8304.html); PDF not read | About 2 kHz at 1 nA |
| S29 | Buchan et al., arXiv 1907.12807, as summarised in `../research_notes/Open meteor camera array design/spectroscopy_photometry_auxiliary_sensors.md` | Published radiometer design, 1 kS/s, Moon/Sun calibration, 50 Hz flicker |
| S30 | Sensirion SHT4x datasheet, https://sensirion.com/resource/datasheet/sht4x (via search summary) | SHT45 accuracy and address |
| S31 | Axis Communications, "Power surges" white paper, https://whitepapers.axis.com/en/power-surges | Building-entry protector, shield continuity |
| S32 | Bosch Security, IP cameras application note, https://cdn.commerce.boschsecurity.com/public/documents/IP_cameras_Application_note_enUS_9007223897984523.pdf | Protectors at both ends, grounded conduit, NFPA 780 / UL 96A |
| S33 | i-PRO, "Countermeasure for lightning surge", https://i-pro.com/products_and_solutions/en/surveillance/learning-and-support/knowledge-base/technical-information/surge-protection | Common earth, replace after strike |
| S34 | IPVM, "Lightning Protection for Surveillance Cameras", https://ipvm.com/reports/lightning-protection | Grounding is the main factor; limits of protection |
| S35 | Cisco community thread, https://community.cisco.com/t5/physical-security/surge-protection-for-outdoor-cameras-ipc-6030-and-ipc-6930/m-p/2792728 | Anecdotal failures with grounding in place |
| S36 | NFPA 70 (NEC) 2025 revision ballot draft, https://docinfofiles.nfpa.org/files/AboutTheCodes/70/70_A2025_NEC_P05_SD_BallotFinal.pdf | Listed protectors, proposed reorganisation |
| — | `../research_notes/Sample shopping list prices/electronics_sensors.md` and `../docs/sample-shopping-list.md` | All prices |
