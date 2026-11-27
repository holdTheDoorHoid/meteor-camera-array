# Sample shopping list — four-camera unit

Prices seen 2026-11-26, in US dollars unless marked. **Nothing has been
ordered.** Full findings and every source link are in
`../research_notes/Sample shopping list prices/` (four files).

How far to trust each price:

- **Page** — read from the seller's own page today.
- **Listing** — read from a marketplace search page today; the item's own page
  was not opened, shipping not shown.
- **Snippet** — seen only in a search-result summary; could be out of date.
- **Quote** — the seller gives prices only on request.
- **Not found** — no price found. Nothing in this list is a guess.

## Updated 2026-11-26 after the first build round

- **Lenses are now 8 mm** (owner decision 13), with one 16 mm sample. The
  6 mm and wide Sunex lenses are off the list.
- **Windows are larger**: about 40–45 mm clear opening for these lenses.
- **GPS receiver changed** to the u-blox MAX-M10S; the Adafruit unit's pulse
  voltage does not suit the design.
- **Camera boards must send H.264 at 4K and 25 frames a second.** Ask each
  seller to confirm this in writing before ordering.
- **The cable power converters listed in stage 3 are too small.** The head
  needs the highest power class. One suitable converter was identified
  (Planet IPOE-176S); no price found.
- **The indoor computer needs far more memory and storage** than the small
  16 GB PC listed: roughly 4.3 GB of memory and 115 GB of files per camera
  per night at 4K (arithmetic, not measured). Not re-priced yet.

## Added 2026-11-26 after the second build round

Prices from `research_notes/Sample shopping list prices/round2_prices.md`.
Many are search snippets; confirm before ordering.

| Item | Finding | Price | Trust |
|---|---|---|---|
| Indoor computer | Needs 48 GB of memory or more. Geekom IT12 (takes 64 GB), price depends on memory fitted. | $469–699 | Page |
| Indoor computer, alternative | Beelink SER8 with 32 GB (short of the 48 GB needed). | $819–939 | Snippet |
| Storage | WD Purple Pro 8 TB hard disk, rated for 550 TB written a year. | about $240–306 | Snippet |
| Storage, solid-state alternative | WD Red SN700 2 TB (rated 2,500 TB written in total; about six years at this load). | about $600 | Snippet |
| Power converter, highest class | Planet IPOE-176S, 12 V up to 70 W, −40 to +75 °C, not weather-sealed. | not found | — |
| Power sender, 90 W | Tripp Lite NPOEI-90W-1G or StarTech POEINJ1G90W. | $225–255 | Snippet |
| Network switch for the head, cold-rated | Antaira LNX-C800G-T; Planet IGS-801T on quote. | $369 | Snippet |
| Helper computer, cold-rated | Raspberry Pi Compute Module 5 (−20 to +85 °C) with a carrier board. | about $130–136 | Earlier notes |
| Heater | Stego CSK 060, 10 W. | $34.98 | Snippet |
| Desiccant | Eva-Dry E-500, renewable. | $32.50 | Page |
| Window for the CIL521 lens | Must be the 50 mm glass; the 46 mm filter is too small for that lens. | $103 each | Page |
| Mounting bracket with lockable tilt and turn | Nothing suitable found. | — | — |
| Cold-rated fan | Sanyo Denki 9GT0612P4G001; 16-week lead time, no US price. | — | — |

The box in stage 3 (Hammond 1590Z162) is too small for the 8 mm nose and has
to be replaced by a larger one; not yet chosen.

## What the prices say about the budget

With 8 mm lenses and larger windows, one complete unit now adds up to **about
$2,500 to $4,000 in parts** at the prices found (it was $1,900 to $3,600 with
6 mm). The owner has accepted about $2,500–3,000 for the first unit
(decision 14), which means taking the cheaper option wherever one exists. The
range still leaves out the machined front nose, heater, fan, desiccant, mounting
bracket, indoor computer, the larger power converter and shipping.

My earlier estimate of $1,000–1,400 was too low. The main reasons:

| What changed | Earlier assumption | What was found |
|---|---|---|
| 4K camera boards | about $55 each | $63–134 each |
| Getting power up one cable safely (power sender, weatherproof converter, surge protector) | about $70 | $315–690 |
| Seven coated glass windows | not priced | $143 (camera-filter glass) to $651 (optical-supplier glass) |
| Helper computer (Raspberry Pi 5, 4 GB) | not priced | $130; prices rose several times in 2026 |
| Network switch for inside the head, rated for outdoor temperatures | not priced | about $229, against about $25 for an indoor-rated one |

This means the dome's $1,000–1,500 target (decision 4) does not look reachable
with 4K cameras and all four extra sensors. The largest savings available are
in the power-and-surge parts, the windows, and the switch.

## Stage 1 — bench samples: cameras, lenses, windows

Answers tests T1 to T5 in the specification. **About $1,060 plus shipping**,
plus one quote.

| Item | Why | Qty | Each | Seller | Trust |
|---|---|---|---|---|---|
| Camera board SIP-K678K5 (IMX678 sensor, Hi3519DV500 processor) | Main candidate. This processor is stated to handle 4K at 30 frames a second. | 2 | $90–94 | Alibaba | Listing |
| Camera board SIP-K678C6 (IMX678 sensor, Hi3516CV610 processor) | Cheaper. Its processor family is the one an open-source camera firmware project has begun supporting, which would give more control. Whether it reaches 25 frames a second at 4K is unconfirmed. | 2 | $63–65 | Alibaba | Listing |
| Camera board Videology 801-IP-678 | US maker with a proper datasheet: standard 38 mm board, up to 30 frames a second at 4K, 2.7 W. | 1 | — | Videology | Quote |
| Lens Commonlands CIL521, 8.5 mm, f/1.5, C-mount | Main candidate. Made for a larger sensor, so we use the middle of its image. 110 g. In stock. Maker rates it for larger pixels than ours. | 2 | $149 | Commonlands | Page |
| Lens Tamron M118FM08, 8 mm, f/1.4, C-mount | Slightly faster, lighter (44 g). Maker rates it at only 2 megapixels and −10 to +60 °C. Stock not confirmed. | 1 | about $165 | cctvvideo.com | Snippet |
| Lens Commonlands CIL523, 16 mm, f/1.4, C-mount | The 16 mm sample, to try on one camera. In stock. | 1 | $149 | Commonlands | Page |
| Thread adapter, small board holder to C-mount | For the bench only, so these lenses fit the holder the boards ship with. Too weak for outdoor use. | 3 | $6–12 | Commonlands | Page |
| Window, Edmund 50 mm coated glass (#26-586) | The optical-supplier option. Stock shown as "contact us". | 1 | $103 | Edmund Optics | Page |
| Window, K&F 46 mm coated camera filter (KF01.2459) | The cheap option, in a threaded ring. Glass thickness not stated; the page shows two prices and it is unclear which applies. | 1 | $32.99 | K&F Concept | Page |

A reference point: a third Alibaba listing for the same sensor and processor,
opened and read in full, was **$134 each** for 2 to 399 pieces. A search
summary had shown it as $84, so marketplace prices must be confirmed on the
listing before ordering.

Notes on the 8 mm and 16 mm lenses:

- An 8.5 mm f/1.5 lens has an opening about 5.7 mm across against about
  4.2 mm for the standard GMN lens, so it gathers roughly 1.8 times the
  starlight *(arithmetic)*.
- An 8.5 mm lens sees slightly less than a true 8 mm: about 49° × 29° per
  camera instead of 51° × 30°. The nose angles are set for the lens actually
  chosen.
- The only 8 mm and 16 mm lenses a major maker rates for pixels this small
  cost about $1,000 each (Kowa). The affordable ones above are unproven on
  this sensor.
- These lenses need a larger thread than the boards' own holder. For the
  outdoor unit the thread is cut into the machined nose; no ready-made holder
  was found.

No report was found of how any of these lenses performs on stars.

## Stage 2 — timing and extra sensors

About **$700–730**, plus the light sensor, which needs a quote.

| Item | Why | Qty | Each | Seller | Trust |
|---|---|---|---|---|---|
| Raspberry Pi 5, 4 GB | Helper computer in the head. In stock, two per customer. | 1 | $130 | Adafruit | Page |
| Raspberry Pi 5 cooler | | 1 | $13.50 | Adafruit | Page |
| GPS receiver, SparkFun u-blox MAX-M10S board | Pulse at the voltage the design needs. Confirm the pulse pin is brought out; stock status on the page is unclear. | 1 | $45.95 | SparkFun | Page |
| GPS antenna, 5 m lead, weather-rated | | 1 | $21.50 | Adafruit | Page |
| Raspberry Pi Global Shutter Camera | Fast bright-event camera experiment. Stock status unclear. | 1 | $63.75 | SparkFun | Page |
| Wide lens for it, Commonlands CIL282, 2.2 mm, f/1.8 | About 135° across. Needs a $6–12 thread adapter. | 1 | $49 | Commonlands | Page |
| Grating, 600 lines/mm, 25 mm square (Edmund #49-580) | Spectral camera. US price not re-confirmed today. | 1 | about $105–126 | Edmund Optics | Snippet |
| Light meter: converter board (Waveshare, ADS1256 chip) | Reads the light meter 1,000+ times a second. | 1 | $34.99 | Waveshare | Page |
| Light meter: wide-range amplifier test board (ADL5304-EVALZ) | Ready-made board, so no circuit board has to be designed for the first test. The bare chip is about $26–33. | 1 | about $145 | Digi-Key | Snippet |
| Light meter: Raspberry Pi Pico 2 controller | Out of stock at Adafruit today. | 1 | $6.25 | Adafruit | Page |
| Light meter: light sensor (Hamamatsu S1337-1010BR) | **Hard to get.** One distributor no longer stocks it. A close sibling is £90.35 in the UK. | 1 | — | Hamamatsu | Quote |
| Cloud sensor (Melexis MLX90614, narrow-view version) | Ready-made boards from Adafruit are discontinued; the bare part is available. | 1 | about $22–27 | Arrow / Mouser | Snippet |
| Rain sensor, Hydreon RG-9 | | 1 | $49 | Hydreon | Page |
| Temperature and humidity sensor (SHT45 board) | For the dew-point heater control. | 1 | $12.50 | Adafruit | Page |

The research-grade fast camera (Allied Vision Alvium 1800 U-052) was found
only as a colour version at $505 and in New Zealand dollars; the right
black-and-white version needs a quote.

## Stage 3 — outdoor head and cable

Not needed until the bench tests pass. Ranges show the cheapest and the
weather-rated choice.

| Item | Qty | Each | Seller | Trust |
|---|---|---|---|---|
| Weatherproof metal box, Hammond 1590Z162, 260 × 159 × 90 mm | 1 | $99.41 | Newark | Page |
| Remaining camera boards | 3 | $63–94 | Alibaba | Listing |
| Remaining lenses (8 mm) | 3 | about $149–165 | as stage 1 | Page |
| Remaining windows (about 46–50 mm) | 5 | $33–103 | as stage 1 | Page |
| Water-shedding glass coating, Gtechniq G1 | 1 | $19.95 | Car Supplies Warehouse | Page |
| Breather vent (Amphenol VENT-BJ005) | 1 | about $4–6 | Digi-Key | Snippet |
| Weatherproof network-cable entry (L-com WPBHC6) | 1 | $38.59 | L-com | Page |
| Converter in the head: cable power to 12 V, weatherproof (L-com POESOD1GBT-LC) | 1 | $211.99 | L-com | Page |
| Cheaper converter found earlier (Linovision, not re-checked today) | — | $69 | Linovision | Earlier research |
| Power sender for the indoor end, 90 W | 1 | $127 (Cudy) to $225–230 (StarTech, wide-temperature) | Newegg / CDW | Snippet |
| Network switch for inside the head | 1 | about $25 (TP-Link, indoor-rated) to $229 (Tripp Lite, −40 to +75 °C) | CDW | Snippet |
| Surge protector for the cable | 1 | $119 (TRENDnet, snippet) to $246.99 (L-com, page) | — | Mixed |
| Outdoor shielded network cable, 100 ft | 1 | $49.99 | Lorex | Page |
| 12 V to 5 V converter for the helper computer (Pololu D36V50F5) | 1 | $44.95 | Pololu | Page |
| Indoor computer, small Intel N150 PC with 16 GB | 1 | about $158–189 | Amazon / Best Buy | Snippet, may be out of date |
| 2 TB storage drive (WD Blue SN5100) | 1 | about $280 | — | Snippet |

**Not found — no price for any of these:**

- Machining the front nose. No service gives a price without a drawing.
- A 12 V heater and a fan rated to −30 °C.
- Desiccant cartridges (quote only).
- A mounting bracket with lockable tilt and turn.
- Any network-output camera board with the larger 4K sensor (IMX585). Every
  one found was USB or a direct-to-computer type.

## Things this list cannot settle

- Shipping, import duty and delivery time for the Alibaba boards.
- Whether each board reaches 25 frames a second at 4K and lets exposure be
  locked for night use. Only a bench test answers this.
- Which window to standardise on. The $20 filter and the $93 optical window
  need to be compared on real star images.
- The one published multi-camera design using this newer sensor generation
  ran its cameras at ordinary HD, not 4K. So there is still no published
  evidence of these sensors recording meteors at 4K.

## Added after decision 15 (−20 °C, no heated compartment), 2026-11-26

Source: `../research_notes/Sample shopping list prices/round3_cold_box.md` and
the Hammond maker page read the same day. Layout: `../hardware/enclosure-and-wiring.md`.
**Nothing has been ordered.**

| Part | Replaces | Price | Trust | Note |
|---|---|---|---|---|
| Raspberry Pi Compute Module 5, 4 GB, 32 GB storage, no wireless (CM5004032) | Raspberry Pi 5 4 GB ($130) | $105 (SparkFun) to $135 (PiShop.us) | Page | Out of stock at both today. Rated −20 to +85 °C. |
| Waveshare CM5-DUAL-ETH-BASE carrier board | Pololu 5 V converter ($44.95) | $54.99–69.99 | Page | Takes 7–36 V, so 12 V directly. No temperature rating stated. |
| Compute Module 5 passive cooler (SC1752) | Pi 5 Active Cooler ($13.50) | $6.85 | Page | |
| TRENDnet TI-G80 switch, 8 ports | Tripp Lite NGI-U08 ($228.99), Antaira ($369) | about $122 | Snippet (undated) | −40 to +75 °C and 143 × 104 × 36 mm from the maker's datasheet. |
| Hammond 1590Z233 box, die-cast aluminium, 280 × 230 × 111 mm | Hammond 1590Z162 ($99.41), which is too small | Not found | Maker page for size | Proposed. Wall thickness not read. |
| Polycase WQ-66 box, polycarbonate, about 254 × 254 × 173 mm inside | — | $98.35 | Snippet | Fallback if a deeper box is needed. |
| Outside sealed power converter, lower class (L-com POESOD1GBT-LC) | — | $211.99 | Page | Only if the bench power test shows the lower class is enough. |
| Breather vent, M12 | — | $5.99–9.64 | Snippet | |
| Window heater film | — | Not found | — | No US seller with a price. |

Not needed any more on the first unit: the 10 W enclosure heater and its
thermostat, and the 5 V converter. Helper computer cost is about the same as
before (about $167–212 against about $188).

## Added after the third build round, 2026-11-26

| Part | Change | Price | Trust | Note |
|---|---|---|---|---|
| Grating, 600 lines/mm, 25 mm square (Edmund #49-580) | Superseded by the fourth-round rows below: it suits a smaller lens. | — | — | |
| Window for the spectral camera | 55 mm glass in place of 50 mm, if the grating sits in front of the 8.5 mm lens | Not found | — | From the nose model. |
| Timing-light source: Industrial Fiber Optics IF-E93, 5 needed | New | Not looked up | Maker datasheet for ratings | Rated −40 to +60 °C. |
| Plastic optical fibre, 2.2 mm jacket, 1 mm core | 5 runs of about 0.4 m | about £5.75 per metre | Snippet (earlier) | |
| Strip heater, 10 mm wide, about 0.8 m in all | New size from the nose model | Not found | — | Still no part found. |
| I/O board parts | 311 parts listed in `../hardware/io-board/parts-list.csv` | Not priced | — | 78 not yet checked against a datasheet. |
| M5 bolts with sealing washers, 14 | New | Not priced | — | Nose to lid. |

## Added after the fourth build round, 2026-11-26

| Part | Change | Price | Trust | Note |
|---|---|---|---|---|
| Spectral camera lens: Commonlands CIL059, 5.9 mm f/1.7, version without infrared-blocking filter | Recommended for the spectral camera only (owner to confirm) | $49 | Page | Dimensions in the nose model are placeholders. |
| Grating, 600 lines/mm, 25 mm square (Edmund #49-580) | Back on the list with the lens above | about $140 | Snippet | A 300 lines/mm version (#49-579, about $140, snippet) is the alternative. A 50 mm grating for the 8.5 mm lens is about $265 (snippet). |
| Timing-light tip pieces, clear acrylic, 5 | New, custom | Not priced | — | Reach set from a bench photograph. |
| Dimmer for each timing light (filter or diffuser) | New | Not chosen | — | |
| Mount plates, 13 parts, laser-cut and bent aluminium | New, custom; patterns in `../hardware/mount/flat/` | Not priced | — | About 5.7 kg of plate. |
| Mount fixings and bought items | Listed in `../hardware/mount/parts.csv` | Not priced | — | |
| Camera fuse: Bourns MF-MSMF110/24X, 5 | Replaces the first choice | Not priced | Maker datasheet | |
| I/O board, bare, 95 × 97 mm, four layers | New, custom | Not priced | — | Not routed yet. |

