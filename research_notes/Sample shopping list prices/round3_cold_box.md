# Round 3: cold-box parts (checked 2026-11-26, US buyer, USD unless stated)

## Method note

- Tools: web search (snippets) and page fetch with a small summariser. About 55 searches/fetches were used, a little over the 40 budget, because seven items were asked for.
- Sites that REFUSED the fetch (HTTP 403): polycase.com (WQ series page and WQ-77), hammfg.com (Hammond 1554 page), cdn.sparkfun.com (Global Shutter product brief PDF). Those that 404 on the URL I guessed: PiShop (guessed slug), trendnet.com (guessed slug). Raspberry Pi PDFs redirected and gave raw PDF streams; I read them locally with pdftotext (that counts as "Datasheet").
- No wide-press prices were estimated. "not found" means not found.
- Trust labels: Page = opened and read; Snippet = search-result summary only; Datasheet = maker PDF/page.
- Caution: this price level is odd. SparkFun's search snippet said $85 for DEV-27489, but the page read says $150. Memory prices have moved a lot; treat all CM5 prices as volatile.

---

## 1. Raspberry Pi Compute Module 5 (no wireless)

| Part | Key specification | Seller | Part number | Price and date | Stock | Source URL | Trust |
|---|---|---|---|---|---|---|---|
| CM5 4 GB RAM, 32 GB eMMC, no wireless | LPDDR4X 4 GB, 32 GB eMMC | PiShop.us | CM5004032 (PiShop SKU 5368-SC1565) | $135.00, 2026-11-26 | Out of stock | https://www.pishop.us/product/raspberry-pi-compute-module-5-4gb-ram-32gb-emmc-cm5004032/ | Page |
| CM5 4 GB, 32 GB (title does not say wireless) | SparkFun lists wireless versions as separate products (27495 etc.), so this is probably the non-wireless one, but the page does not say so | SparkFun | DEV-27486 | $105.00, 2026-11-26 | Out of stock (notify me) | https://www.sparkfun.com/products/27486 | Page (wireless status = inference) |
| CM5 8 GB, 32 GB (title does not say wireless) | same caveat | SparkFun | DEV-27489 | $150.00, 2026-11-26 (a search snippet said $85 pre-order; page says $150) | Out of stock | https://www.sparkfun.com/products/27489 | Page |
| CM5 8 GB, 32 GB wireless (for comparison only) | wireless | SparkFun | DEV-27498 | $155.00 | not read | https://www.sparkfun.com/products/27498 | Snippet |
| CM5 4 GB, 32 GB wireless (comparison only) | wireless, CM5104032 | Newark | CM5104032 | $97.30, 28 in stock | | https://canada.newark.com/raspberry-pi/cm5104032/system-on-mod-rpi-compute-mod/dp/20AM3787 (Canada site) | Snippet |
| CM5 4 GB, 32 GB | | Farnell FR | CM5004032 | EUR 60.00 ex VAT (not US) | 273 incoming | https://fr.farnell.com/en-FR/raspberry-pi/cm5004032/cm5-4gb-32gb-single/dp/4575868 | Snippet |
| CM5 variants, official page | "Available now from $67.50"; no per-variant table on the page | Raspberry Pi | all | from $67.50 | "available now" | https://www.raspberrypi.com/products/compute-module-5/ | Page |
| CM5 8 GB / 16 GB eMMC (CM5008016, CM5004016) | | | | not found (US) | | | |
| Adafruit, CanaKit, Digi-Key, Mouser CM5 listing | | | | not found | | | |
| Operating temperature | -20 to +85 C (earlier round read the product brief; this round the raspberrypi.com page does not state it) | Raspberry Pi | | | | https://pip-assets.raspberrypi.com/categories/944-raspberry-pi-compute-module-5/documents/RP-008181-DS-10-cm5-product-brief.pdf | Datasheet (from round 2, not re-read) |
| Typical power idle/load, throttling note | not stated on the product page; not found | | | | | | |
| Official CM5 passive cooler | | PiShop.us | SC1752 | $6.85, 2026-11-26 | not stated | https://www.pishop.us/product/raspberry-pi-compute-module-5-4gb-ram-32gb-emmc-cm5004032/ (listed as related item) | Page (related-products block) |

---

## 2. CM5 carrier boards

| Board | Size (mm) | Price | Stated operating temp | DC input | Camera (CSI/DSI) connectors | 40-pin GPIO | Ethernet | USB | RTC holder | Cooling | Source | Trust |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Raspberry Pi CM5 IO Board (SC1751 / SC1967) | 160 x 90 | SparkFun DEV-27251 $31.00 in stock, 2026-11-26; Waveshare snippet $24.99; Pi Hut GBP 19.20 | not stated (the datasheet text I extracted has no temperature) | 5 V only (USB-C PD 5 V 5 A, or PoE+ HAT+); NOT 12 V | 2 x 22-pin 0.5 mm, CSI or DSI | Yes (plus HAT+ connector) | 1 x GbE RJ45, PoE+ HAT+ support | 2 x USB 3.0 Type-A, 1 x USB 2.0 Type-C | Yes, CR2032 socket | 4-pin fan header, no cooler supplied | https://www.raspberrypi.com/products/compute-module-5-io-board/ ; https://www.sparkfun.com/products/27251 ; datasheet https://pip-assets.raspberrypi.com/categories/1097-raspberry-pi-compute-module-5-io-board/documents/RP-008182-DS-3-cm5io-datasheet.pdf | Page + Datasheet |
| Waveshare CM5-NANO-A | 55 x 40 (CM5 size) | $14.99 (qty discounts) | not stated | 5 V on the page (a search snippet claimed 5 V or 7-36 V; page does not confirm) | 2 x 22-pin 0.5 mm | Yes | none on carrier (module's own GbE not broken out as RJ45) | 1 x USB 3.2 Gen1 Type-A | Yes, 2-pin JST-SH | 4-pin JST-SH PWM fan header | https://www.waveshare.com/product/raspberry-pi/boards-kits/cm5/cm5-nano-a.htm | Page |
| Waveshare CM5-IO-BASE-A | 85 x 56 (90 x 68 with metal case) | $19.99 to $37.99 (base vs kit) | not stated | 5 V DC up to 5 A | 2 x 22-pin 0.5 mm | Yes | 1 x GbE | 2 x USB 3.2 Gen1 A + 2 x USB 2.0 (FFC) | Yes, CR/ML1220 | 5 V fan header; kit has fan | https://www.waveshare.com/product/raspberry-pi/boards-kits/cm5/cm5-io-base-a.htm | Page |
| Waveshare CM5-IO-BASE-B (SKU 30703) | 85 x 56 (90 x 68 with case) | $23.99 to $41.99 | not stated | 5 V 5 A | 2 x 22-pin 0.5 mm | Yes | 1 x GbE | 2 x USB 3.2 Gen1 A + 2 x USB 2.0 (FFC) | Yes, CR1220/ML1220 | 5 V fan header; case kit has fan | https://www.waveshare.com/product/raspberry-pi/hats/cm5-io-base-b.htm | Page |
| Waveshare CM5-PoE-BASE-A | 160 x 90 (200.5 x 97.5 x 31.0 with case) | $31.99 to $44.99 (snippet) | not stated | 5 V 5 A USB-C; PoE input 37-57 V (802.3af/at, board makes 5 V; it has a 12 V 2 A output header, not input) | not read | not read | GbE with PoE | not read | not read | not read | https://www.waveshare.com/cm5-poe-base-a.htm ; https://www.waveshare.com/wiki/CM5_PoE_BASE_A | Snippet |
| Waveshare CM5-DUAL-ETH-BASE | 109.0 x 91.5 (kit 114.6 x 91.5 x 32.9) | $54.99 to $69.99 | not stated | **7-36 V DC** (takes 12 V directly; kit includes 12 V 4 A adapter) | 2 x 22-pin 0.5 mm | Yes | 1 x 1000M + 1 x 2500M | 1 x USB 3.2 Gen1 + 2 x USB 2.0 | Yes, ML/CR1220 header | 5 V fan header; kit has fan | https://www.waveshare.com/cm5-dual-eth-base.htm | Page |
| Waveshare IPCBOX-CM5-A (industrial box) | not read | not read | not stated | 7-36 V screw terminal | not read | not read | dual (1G/2.5G) | not read | not read | not read | https://www.waveshare.com/ipcbox-cm5-a.htm | Snippet |
| EDATEC ED-IPC3100 (CM5 industrial PC) | not read | not found | -25 to 60 C | 9-36 V | not read | not read | dual | not read | not read | not read | https://www.cnx-software.com/2024/12/11/edatec-ed-ipc3100-raspberry-pi-cm5-based-industrial-computers/ | Snippet (fails -20? no, passes -20 but not a bare carrier) |
| Paisley Microsystems PMC-C-CMX (CM4/CM5 DIN carrier) | not read | $149.99 shipped (2024 article) | -30 to +80 C | 7-55 V | not read | not read | not read | not read | not read | not read | search snippet, article from cnx-software 2024 | Snippet (old) |
| Seeed, Pimoroni, Kunbus CM5 carriers | | | | | | | | | | | not found | |

Reading: the only carriers confirmed to take 12 V directly are the Waveshare CM5-DUAL-ETH-BASE (7-36 V, 109 x 91.5 mm, $54.99 board-only per the price range) and, per snippet, the IPCBOX and EDATEC. None of the Waveshare or official boards state an operating temperature, so none can be called cold-rated by its maker. Every board has two CSI/DSI ports, a 40-pin header and an RTC socket. For a PoE-fed 12 V rail the usable route is a 12 V splitter into the DUAL-ETH-BASE; the PoE-BASE makes only 5 V.

---

## 3. Camera, Pico 2 and IP camera temperature ratings

| Part | Key specification | Seller | Part number | Price/date | Stock | Source URL | Trust |
|---|---|---|---|---|---|---|---|
| Raspberry Pi Global Shutter Camera | Operating temperature NOT stated on the product page (page gives size 38 x 38 x 19.8 mm, 34 g); product brief PDF at SparkFun blocked (403); a search snippet said the brief has only qualitative advice ("normal ambient temperatures", avoid rapid temperature changes) | Raspberry Pi | | | | https://www.raspberrypi.com/products/raspberry-pi-global-shutter-camera/ | Page: no range given. Number not found |
| Arducam IMX296 mono module (third party, for contrast) | 0 to +50 C | Arducam | | | | https://www.arducam.com/1-58mp-imx296-mono-global-shutter-camera-module-with-m12-lens-for-raspberry-pi.html | Snippet (not the Raspberry Pi board) |
| Raspberry Pi Pico 2 | **-20 to +85 C** | Raspberry Pi | Pico 2 | not read | | https://pip-assets.raspberrypi.com/categories/1005-raspberry-pi-pico-2/documents/RP-008302-DS-2-pico-2-product-brief.pdf | Datasheet (product brief read locally with pdftotext) |
| SIP-K678K5 / SIP-K678C6 (Hi3519DV500 / Hi3516CV610, IMX678) | No page or datasheet found for these names. Closest sibling "SIP K678U 3611" (Hi3519DV500 per listing) has no temperature found. | not found | | | | | not found |
| Other IMX678 modules for context | Leopard LI-IMX678-MIPI-124H -30 to +85 C; Shenzhen SENSING JV8-IMX678C -30 to +85 C; e-con e-CAM810 -30 to +75 C; Videology 801-IP-678 -30 to +80 C; Leopard LI-IMX678-RV-GigE-124H (RV1126 IP camera) operating temp "TBD" | various | | | | https://leopardimaging.com/wp-content/uploads/2026/06/LI-IMX678-MIPI-124H_Datasheet.pdf ; https://www.videologyinc.com/hubfs/pdfs/pds_801-IP-678-xyzp.pdf | Snippet |

---

## 4. Unmanaged 8-port gigabit switches, 12 V DC, -20 C or colder

| Part | Temp range | DC input | Power draw | Dimensions (mm) | Mounting | US price | Seller | Source | Trust |
|---|---|---|---|---|---|---|---|---|---|
| TRENDnet TI-G80 (v2.xR hardware) | **-40 to 75 C** | 12-56 V DC, dual redundant; PSU sold separately (TI-M6024) | **max 3.36 W at 48 V** | **143 x 104 x 36** | DIN rail + wall brackets included; IP50 metal | $121.99 (CDW, earlier note, undated; SHI $143) ; B&H lists it, price not read | CDW / B&H | https://downloads.trendnet.com/ti-g80_v2/datasheet/en_datasheet_ti-g80_(v2.xr).pdf ; https://www.cdw.com/product/trendnet-ti-g80-switch-8-ports-unmanaged/4012855 | Datasheet (spec, read locally); price Snippet. Note: an older v1 hardware exists; confirm v2 when buying |
| Planet IGS-801T | -40 to 75 C | 12-48 V DC redundant (+24 V AC) | 6.72 W | **32 x 87.8 x 135** (smallest by volume: about 0.38 L) | DIN rail kit or wall ears | not found (no US price on page; Newegg listing price not read) | Planet | https://www.planet.com.tw/en/product/igs-801t | Datasheet / Page |
| Eaton / Tripp Lite NGI-U08 | -40 to 75 C (-40 to 167 F) | 9-57 V DC, 6-pin terminal block | max 5 W | about 116 x 99.6 x 50 (4.56 x 3.92 x 1.97 in, depth x height x width) | DIN mount | list $349.17, sale $228.99 (CDW, snippet) | CDW | https://www.eaton.com/us/en-us/skuPage.NGI-U08.html ; https://www.cdw.com/product/tripp-8-port-gbe-switch-unmanaged/6652301 | Snippet |
| Antaira LNX-C800G-T | -40 to 75 C | 12-48 V DC redundant | not on page | not on page ("30% smaller than previous model" only) | DIN rail + wall | $369.00 (earlier round) | Antaira | https://www.antaira.com/products/unmanaged-gigabit/LNX-C800G-T | Page |
| MokerLink 8-port unmanaged (Newegg) | -40 to 185 F (about -40 to 85 C) per snippet; 24 W AC adapter in the box (not 12 V DC native?) | adapter | | not found | DIN clip (rail not included) | price not shown | Newegg | https://www.newegg.com/p/0XP-06K4-005Z3 (one of the listings returned) | Snippet; unconfirmed which listing |
| Linovision, StarTech industrial 8-port | | | | | | not found | | | |

Cheapest credible: TRENDnet TI-G80 v2 at about $122 (price is an undated CDW snippet; temperature now confirmed by the maker datasheet). Smallest: Planet IGS-801T (32 x 87.8 x 135 mm) but no US price found. Runner-up for size and a US price: Eaton NGI-U08, about 50 x 116 x 100 mm, $229 sale snippet.

---

## 5. Sealed outdoor enclosures

Requirement: internal at least about 180 x 230 mm footprint, internal depth 130 to 180 mm, one face at least about 190 x 230 mm flat.

Honest summary: this round could not read Hammond or Polycase pages (both 403), and distributor snippets mostly give external sizes. Only the rows below have enough data to judge. I found no fully verified fit.

| Maker, series, part | External (mm) | Internal (mm) | Material | Rating, temp | Lid | Mount kit / panel | US price | Source | Trust |
|---|---|---|---|---|---|---|---|---|---|
| Polycase WQ-66 | 11 x 11 x 7.1 in = about 279 x 279 x 180 | 10 x 10 x 6.8 in = about 254 x 254 x 173 (fits: 180 x 230 x 130-180) | UV-stable polycarbonate, fibreglass-reinforced base | NEMA 4X, IP67 (series claim); temperature not read | Hinged | Pole mount kit PK-121A (listed on the WQ-66 page); internal panel WQ-66P (assumed from the WQ-62P/WQ-57P naming, not read) | $98.35 (1) | https://www.polycase.com/wq-66 ; https://www.polycase.com/pk-121a | Snippet (page 403 to me) |
| Polycase WQ-62 | 13 x 9.8 x 7.2 in = about 330 x 249 x 183 | 12 x 8.4 x 6.8 in = about 305 x 213 x 173 (213 mm side is just under 230; marginal) | same | NEMA 4X, IP67 | Hinged | internal panel WQ-62P exists | $92.33 (1) | https://www.polycase.com/wq-62 ; https://www.polycase.com/wq-62p | Snippet |
| Polycase WQ-77 | 23 x 15 x 7.1 in = about 584 x 381 x 180 (far too big) | not read | same | NEMA 4X | Hinged | surface-mount kit, internal panel, DIN kit options; pole kit not seen | $217.87 | https://www.polycase.com/wq-77 | Snippet |
| Fibox ARCA 403015 (variants S, NO MP, W) | 400 x 300 x 150 (1 of several sizes; 302015 = 300 x 200 x 150) | not found | polycarbonate | IP66, IK10, UL 4/4X | screws or door, depending on suffix | some variants include a mounting plate | $352.19 AUD (element14 Australia, not US); UK 155 GBP ex VAT; no US price | https://au.element14.com/fibox/arca-403015s/enclosure-multipurpose-grey-pc/dp/4140438 | Snippet |
| Hammond 1554X2GY | 299.97 x 199.90 x 89.92 | not read | polycarbonate | IP68 | screw lid | not read | CAD 101.46 (Digi-Key Canada), not US | https://www.digikey.ca/en/products/detail/hammond-manufacturing/1554X2GY/11498222 | Snippet. Depth only 90 mm so it does NOT fit the 130 mm requirement |
| Hammond 1590Z250 / 1590Z250BK (die-cast aluminium) | 400 x 230 x 180 per RS (Buerklin says 260 x 160 x 180; conflict) | not found | die-cast aluminium | IP68, IK08; temperature not read | screws | not read | GBP 264.85 (RS UK black); no US price | https://uk.rs-online.com/web/p/general-purpose-enclosures/2345977 | Snippet |
| Hammond 1590Z (260 x 160 x 160, 1590Z160 family) | 260 x 160 x 160 | not found | die-cast aluminium | IP68 | screws | not read | not found | https://uk.rs-online.com/web/p/general-purpose-enclosures/2345974 | Snippet; too narrow (160 mm) for a 180 mm width |
| RS PRO die-cast aluminium 250 x 250 x 100 | 250 x 250 x 100 | not found | die-cast aluminium | IP66 | screws | | GBP 77.27 ex VAT | https://uk.rs-online.com/web/p/general-purpose-enclosures/5174314 | Snippet; depth under 130, fails |
| Bud AN-series (AN-2823-A 260 x 160 x 90; AN-2810-A 160 x 160 x 100) | too small | | aluminium | NEMA 4X | | | | https://www.digikey.com.br/en/products/detail/bud-industries/AN-2823-A/5775337 | Snippet; too small |
| Bud NBF, Hammond PJ/PCJ, Altelix, Integra, Rose/Bopla | | | | | | | not found | | |

Result: one polycarbonate candidate that appears to fit on paper (Polycase WQ-66), one marginal (WQ-62), one aluminium candidate in the right zone (Hammond 1590Z250, 400 x 230 x 180 mm, bigger than needed and no US price). I did NOT find three aluminium candidates or three polycarbonate candidates that meet the size, and I could not confirm any stated temperature range.

---

## 6. Small parts

| Part | Key spec | Seller | Part number | Price/date | Stock | Source | Trust |
|---|---|---|---|---|---|---|---|
| (a) M12 x 1.5 vent, Amphenol LTW metal | IP67/IP68/IP69K by style; hydrophobic membrane | Zoro | BJ005 (Amphenol M12 x 1.5 metal vent) | $5.99 each, sold in multiples of 2 | not stated | https://www.zoro.com/amphenol-breathable-vent-m12-15-metal-vent-bj005/i/G211364356 | Snippet |
| (a) M12 x 1.5 vent, Bud | M12 x 1.5 with O-ring, black; IP rating not shown | Future Electronics | IPV-67121-B | $9.64 at 3, $9.28 at 75+ | 8-week lead | https://www.futureelectronics.com/p/5120181 | Snippet |
| (a) M12 x 1.5 vent, Remke polyamide | IP68 | Zoro | RVP15-M12-NM | $7.99 each, multiples of 11 | | https://www.zoro.com/remke-vent-plug-m12-thread-polyamide-6-rvp15-m12-nm/i/G7204701/ | Snippet |
| (a) Gore Screw-In M12 x 1.5 | IP68 | RS UK (GBP 6.50 per unit 1-249; not US) | | not US | | https://uk.rs-online.com/web/p/enclosure-ventilation/0760089 | Snippet |
| (b) Split-insert gland for a cable with plug fitted | McMaster-Carr sells split-gland cord grips for Ethernet cables with RJ45 attached, M25 IP68 size; no price visible | McMaster-Carr | not found | not found | | https://www.mcmaster.com/products/terminated-cable-cord-grips | Snippet |
| (b) Pflitsch USG-22554-PC split gland (M25 x 1.5, splittable polycarbonate) | | Digi-Key | USG-22554-PC / -PCN | GBP 27.26 at 10 (UK site, not US); US price not found | | https://www.digikey.co.uk/en/products/detail/pflitsch/USG-22554-PC/13148530 | Snippet |
| (c) 12 V polyimide heater 2 W, 25 x 75 mm and 50 mm round | "183 series" by IHP; self-adhesive part 183-4005 for 25 x 75 mm; also a 2 W 12 V round 50 mm | IHP (maker); no US seller found | 183-4005 | price not found | | https://www.directindustry.com/prod/ihp/product-4623880-2870919.html | Snippet |
| (c) Same, hobby | 12 V 12 W 10 x 93 mm (too many watts), 6 for $14.97 | eBay / Tindie (ICStation) | | $14.97 for 6 | | https://www.ebay.com/itm/136830706559 | Snippet; wrong power |
| (c) Omega PLM-series | self-adhesive polyimide, -40 C to +149 C | Omega | PLM-408-5 etc. | about $118.51 each (snippet); KHLVA series $76-90 per round 2 | | https://www.omega.com/p/PLM-408-5 | Snippet |

---

## 7. PoE splitters with 12 V output

| Part | PoE Type | 12 V output | Size (mm, W x D x H) | Operating temp | Rating | US price | Source | Trust |
|---|---|---|---|---|---|---|---|---|
| Planet IPOE-176S | **Type 4** (802.3bt, backward compatible with at) | 12 / 19 / 24 V DIP; 12 V up to 6.8 A / about 70 W per round 2 | **32 x 87.8 x 135**, 433 g | -40 to 75 C | IP30 metal | not found ("price on request" at IPC2U; EUR/GBP elsewhere) | https://www.planet.com.tw/en/product/ipoe-176s | Page (read this round) |
| Planet IPOE-175S | **Type 3** PD (802.3bt, at-compatible) | 12 V, 5 A, 60 W | **150.5 x 43.8 x 72.93** (169.85 with gland), 424 g | -40 to 75 C | IP67, IK10 aluminium | not found on the page (RS UK GBP 156.63 earlier); Digi-Key lists IPOE-175S, price not read | https://www.planet.com.tw/en/product/ipoe-175s ; https://azcus.digikey.com/en/products/detail/planet/IPOE-175S/21356231 | Page |
| L-com POESOD1GBT-LC | **Type 3** PD per title (max 60 W) | 12 V DC 5 A | not on the page (links a 2D drawing PDF and a STEP file) | not on the page | IP67 per title | $211.99 (1-9), $207.75 (10-24), $203.51 (25-99), 2026-11-26; 80 in stock | https://www.l-com.com/poe-splitter-metal-industrial-ip67-outdoor-gigabit-802.3bt-802.3at-plus-1-port-60w-12v-type-3-pd-end-span-mid-span-poesod1gbt-lc | Page |
| Other 12 V Type-4 splitter with a US price | | | | | | not found this round (round 2 rows: Procet PT-PD208GBH-12 $179.99, Staples POESLT1G48V $172.13 are snippets with no temperature/Type read) | | |

Note: Planet IPOE-175S is both the smaller outdoor-sealed unit (IP67) and Type 3. The 12 V Type 4 splitter is IP30 only.

---

## Not found

1. US price for CM5 8 GB/16 GB and 4 GB/16 GB variants at PiShop, Adafruit, CanaKit, Digi-Key, Mouser; CM5 idle/load power draw; CM5 throttling statement.
2. Operating temperature for any Waveshare CM5 carrier, the official CM5 IO board, the CM5-PoE-BASE-A connector and USB details; Seeed, Pimoroni and EDATEC bare-carrier prices; any carrier stated to -20 C or colder that also takes 12 V and is small.
3. Numeric operating temperature for the Raspberry Pi Global Shutter Camera (page silent; product brief PDF blocked); any datasheet for SIP-K678K5 / SIP-K678C6 / SmartIPC.
4. US price for Planet IGS-801T; MokerLink specific 12 V 8-port model, Linovision, StarTech industrial 8-port; Antaira dimensions and power draw; a current price page for TI-G80 and Eaton NGI-U08 (only CDW snippets).
5. Enclosures: internal dimensions, temperature ratings and US prices for Hammond 1554/1555/1590Z, Fibox ARCA, Bud, Altelix, Integra, Rose/Bopla; verified pole-mount and panel part numbers/prices for Polycase WQ-66 (PK-121A named, price not read); three aluminium and three polycarbonate fits.
6. Vent plug US price from Hammond/Polycase; a US price for a split-insert Ethernet gland; a US seller and price for a 12 V 2-3 W polyimide heater of about 50 mm.
7. L-com POESOD1GBT-LC dimensions and temperature; US price for Planet IPOE-176S and IPOE-175S; any other Type 4, 12 V, cold-rated splitter with a US price on a page.
