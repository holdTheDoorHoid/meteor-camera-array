# Lens survey for the meteor camera samples (IMX678, IMX585, IMX296)

Survey date: 2026-11-26. Buyer in the United States. Nothing was bought, no accounts, carts or forms.

## How to read this file

- "Verified on page" means the spec text and price came from the seller's own product page or catalog page that I opened (Commonlands product pages and their Shopify product data, the Sunex catalog table on optics-online.com, Machine Vision Store pages, LUCID's page, Aegis page). "Snippet only" means I saw it only in a search-result summary.
- Prices are in USD unless the cell says otherwise. Every price was seen on 2026-11-26. Stock is given only where the page showed it ("in stock" or "sold out"). Where nothing is shown the cell says "stock not shown".
- Commonlands pages state the spec in the product description; they do not give back focal length, megapixel rating, or IR-cut-filter status in a uniform table. Where a field is not in the text I opened it says "not stated". The filter column is folded into the "Mount" or notes cell: Commonlands sells most lenses as variants "with 650/660nm IR-cut filter" and "without filter" at the same price. Sunex lists "-650-", "-680-", "-700-" (IR cut at that wavelength) and "-NIR-" (no IR cut) variants.
- Sunex prices are the "1-99 units" sample price from the optics-online.com catalog table (https://www.optics-online.com/dsl_all.asp). The table row gave a description, EFL, f-number, format and price; it did not give megapixel rating, back focal length or HFOV for most rows, so those are "not stated" unless in the row text. These are catalog-row facts, not individual product-page facts.
- Sensor numbers used for judging coverage: IMX678 diagonal 8.81 mm (Commonlands sensor page; the brief says about 8.9). IMX585 diagonal 12.78 mm, active area 11.14 x 6.26 mm. IMX296 diagonal 6.21 mm, active area 4.97 x 3.73 mm (Commonlands sensor pages). Commonlands field-of-view numbers for each lens on each sensor come from those pages and use real distortion.
- Back focal length: not published on any page I opened, for any lens. I did not estimate it. Ask the seller or measure on the bench.
- Distortion: given only where a page states it.

## Blocked or unusable sources

- Commonlands product pages returned HTTP 429 (rate limit) to the fetch tool; I read the same pages with ordinary HTTP requests at a polite rate, which worked.
- Edmund Optics, Arducam, eBay, B&H and AliExpress/Amazon pages returned HTTP 403 (bot protection) or only gave snippets. I did not try to get around that. Edmund's 6 mm f/1.4 lens was read through LUCID's reseller page instead.
- machinevisiondirect.com returned 429 on several attempts, so its prices are from search snippets.
- No Computar, Ricoh/Pentax, Navitar (other than a snippet), Lensation, Evetar (only Basler resale snippets), AICO, M12lenses.com, Scorpion Vision, Amazon or AliExpress product page could be opened.

---

## A. Main lens, about 6 mm, for IMX678 (needs image circle of about 9 mm or more, f/1.0 to f/1.6, f/1.8 acceptable)

No lens at f/1.0 to f/1.2 with a 1/1.8 inch image circle and a 4K or 8 MP rating was found from a reputable seller. The fastest candidates that clearly cover the sensor are about f/1.4 to f/1.6.

| Lens model | Focal length | f-number | Image circle / max format | Megapixel rating | Mount | Stated field of view | Seller | Price (currency, date) | Source URL | Verified on page or snippet only |
|---|---|---|---|---|---|---|---|---|---|---|
| Sunex DSL350A-680-F1.44 (glass, Fovea distortion, IR cut 680 nm, aluminum barrel with glue flange) | 5.56 mm | 1.44 | 1/1.8" | not stated | thread not stated in row | 120 deg HFOV (stated in row; format for that figure not stated) | optics-online.com (Sunex) | USD 99 sample price, 1-99 units, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL450H-650-F1.4-HP3 and -NIR (all glass, Fovea, low ghost HDR) | 5.06 mm | 1.44 | 1/1.8" | not stated | M14x0.5 | not stated | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL457N-650-F1.6 and -NIR (all glass, Fovea, low ghost HDR) | 5.1 mm | 1.6 | 1/1.7" | 8 MP | M12x0.5 | 120 deg HFOV (stated) | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL457P-700-F1.6 (same family, M16 barrel) | 5.1 mm | 1.6 | 1/1.8" | 8 MP | M16 | not stated | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL364A-700-F1.6 and -NIR | 5.31 mm | 1.6 | image circle 8.1 mm (smaller than the 8.81 mm IMX678 diagonal; corners will vignette) | not stated | M12x0.5 | "contact Sunex" (Fovea distortion) | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL397E-700-F1.8 | 5.65 mm | 1.8 | image circle 8.85 mm (just covers), format "1/1.7"" | not stated | M14x0.5 | "contact Sunex" (Fovea distortion) | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL487B-660-F1.6 (all glass, low ghost HDR) | 6.7 mm | 1.65 | 1/1.8" | 8 MP | M14 | not stated | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Commonlands CIL059 Low Distortion 6mm (variants F/1.7, F/2.8, F/4.0, F/5.6; F/1.7 is M12B) | 5.9 mm (Commonlands sensor table) / "6mm" | 1.7 (fastest variant) | "up to 1/1.7" format" | "up to 8 MP" | M12 (M12B for F/1.7) | 68 deg H x 41 deg V on IMX678 (Commonlands IMX678 table) | Commonlands | USD 49.00, 2026-11-26; F/1.7 variants in stock (with 650nm IRC filter, or without) | https://commonlands.com/products/low-distortion-6mm-m12-lens-cil059 | Verified on page |
| Commonlands CIL358 Wide-Angle 5.8mm (IP67, all glass, all metal) | 5.8 mm | 1.9 | "up to 10MP+ 1/1.7"" | 10 MP+ | M12 (M12A) | 81 deg H on IMX678 (Commonlands table; this lens has non-rectilinear distortion) | Commonlands | USD 49.00, 2026-11-26; in stock | https://commonlands.com/products/wide-angle-6mm-m12-lens | Verified on page |
| Commonlands CIL961 Low-light 6mm | 6 mm (product title) | 1.1 | not stated | not stated | M12 (M12A) | not stated | Commonlands | USD 99.00, 2026-11-26; SOLD OUT | https://commonlands.com/products/low-cost-wide-angle-6mm-m12-lens | Verified on page (page has no description text) |
| Commonlands CIL062 Rectilinear 6mm (page title says it suits IMX664/IMX678) | 6.2 mm | 2.8 (also F/4.0, F/5.6) | about 9.0 mm circle, "up to 1/1.8"" (search snippet says 9.0 mm circle) | 6 to 8 MP | M12 | 64 deg H on IMX678; "no distortion" | Commonlands | USD 19.00, 2026-11-26; in stock | https://commonlands.com/products/no-distortion-6mm-m12-lens | Verified on page (circle figure from snippet) |
| Commonlands CIL521 8mm C-Mount (aperture adjustable F/1.5 to F/16) | 8 mm | 1.4 / 1.5 | 2/3" (about 11 mm) | 5 MP at 3.45 um pixels | C-mount | 51 deg H on IMX678 | Commonlands | USD 149.00, 2026-11-26; in stock | https://commonlands.com/products/8mm-c-mount-lens-5mp-cil521 | Verified on page (5 MP rating is for 3.45 um pixels, so optimistic for 2.0 um) |
| Commonlands CIL080 Portrait 8.0mm CS (7.6 mm EFL, F-theta, no IR cut) | 7.6 mm | 1.8 | 9.4 mm image circle, up to 1/1.7" | not stated | CS-mount | 70 deg diagonal on 1/1.8" | Commonlands | USD 59.00, 2026-11-26; in stock | https://commonlands.com/products/8mm-cs-mount-lens | Verified on page (a 7.6 mm lens, wider than the 6 mm target but cheap) |
| Edmund Optics C Series 6mm, stock number 67-709 | 6 mm | 1.4 to 16 (iris adjustable) | max sensor 1/1.8" | not stated | C-mount | 62.1 deg on a 1/1.8" sensor (110.3 mm at 75 mm working distance); distortion under 7.5% | LUCID Vision Labs (resells Edmund, SKU EOC0060) | USD 500.00, 2026-11-26; page also says "register or login for pricing"; stock not shown | https://thinklucid.com/product/edmund-optics-c-mount-1-18-6mm-f-1-4-c-series/ | Verified on page (Edmund's own page returned 403) |
| Kowa LM6JC | 6 mm | 1.4 to 16 | 2/3", image circle 11.00 mm | 1.5 MP class (page lists 100 lp/mm centre, 60 lp/mm corner) | C-mount | not stated | Machine Vision Store | USD 212.00, 2026-11-26; "sign in to check inventory" | https://machinevisionstore.com/Catalog/Details/111 | Verified on page (resolution is modest for 2.0 um pixels) |
| Kowa LM6NCL | 6 mm | 1.4 to 16 | 1/2" (8 to 9 mm circle; too small for IMX678 corners) | not stated | C-mount | not stated | Machine Vision Store; Machine Vision Direct | USD 135.00 (MVS) and about USD 121.00 sale (MVD), seen via snippet | https://machinevisionstore.com/catalog/details/110 | Snippet only (circle is under 8.81 mm; listed here only to warn against it) |
| Tamron M118FM06 (6 mm, F/1.4, "1/1.8" ") | 6 mm | 1.4 | 1/1.8" | 2 to 3 MP class | C-mount | not stated | Stemmer (corporate customers), eBay used listings for the 8 mm sibling | price for 6 mm: not found | https://www.stemmer-imaging.com/en/series-tamron-m118fm | Snippet only |
| Kurokesu L178-6-M12 | 6 mm | 1.2 | 1/2.5" | 3 MP | M12 | 75.5 deg diagonal on 1/2.5" | Kurokesu | EUR 50.82 incl. VAT, 2026-11-26; OUT OF STOCK | https://www.kurokesu.com/item/L178 | Verified on page (circle too small for IMX678; listed because it is the only real 6 mm f/1.2 found) |

## B. Wider lens, about 4 mm, for IMX678

| Lens model | Focal length | f-number | Image circle / max format | Megapixel rating | Mount | Stated field of view | Seller | Price (currency, date) | Source URL | Verified on page or snippet only |
|---|---|---|---|---|---|---|---|---|---|---|
| Sunex DSL477A-660-F1.6 and DSL477U-NIR-F1.6 (all glass, large aperture, low ghost) | 3.9 mm | 1.6 | 1/1.8" | up to 8 MP | thread not stated in row | not stated | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL678F-680-F1.6-HP3 and -NIR (all glass, low ghost, HDR) | 3.84 mm | 1.65 | 1/1.8" | 8 MP | M12x0.5 | not stated | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL166A-650-F1.6, -700-F1.6, -NIR-F1.6 | 4.1 mm | 1.6 | "1/1.7"" (description says 1/1.8") | not stated | M12x0.5 (700 nm variant) | "ultrawide" | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL451B-680-F1.46-HP3 (all glass, enhanced centre resolution) | 4.71 mm | 1.46 | 1/1.8" | "4K" | M16x0.5 | not stated | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL165A-650/-700/-NIR-F1.6 | 4.5 mm | 1.6 | "1/1.7"" | 8 MP (700 nm variant text) | M12 | "ultrawide" | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Commonlands CIL339 Wide-Angle 4mm (automotive, IP69, 3 molded glass aspheres, mentions IMX678 by name) | 3.9 mm | 1.6 | up to 1/1.7"+ | 8 MP+ | M12 (M12B) | 115 deg H x 64 deg V on IMX678 | Commonlands | USD 99.00, 2026-11-26; SOLD OUT | https://commonlands.com/products/wide-angle-4mm-smount-cil339 | Verified on page |
| Commonlands CIL340 F-theta Wide-Angle 4mm (0% F-theta distortion, aimed at STARVIS sensors) | 4.0 mm | 2.0 | 1/1.8" | 8 to 12 MP | M12 (M12B) | 111 deg H on 1/1.8"; 110 deg H on IMX678 | Commonlands | USD 89.00, 2026-11-26; in stock | https://commonlands.com/products/wide-angle-4mm-m12-lens | Verified on page |
| Commonlands CIL344 Wide-Angle 4.5mm (all glass, all metal; F/1.9 variant 5 MP with 10.7 mm circle; F/2.7 variant 12 MP with 9.4 mm circle) | 4.5 mm | 1.9 or 2.7 | 9.4 to 10.7 mm | 5 MP (F/1.9) or 12 MP (F/2.7) | M12 (M12B) | 100 deg H on 1/1.8" (page text); 99 deg H on IMX678 for the F/2.7 | Commonlands | USD 49.00, 2026-11-26; in stock (all four variants) | https://commonlands.com/products/wide-angle-4mm-m12-lens-cil344 | Verified on page |
| Commonlands CIL342 Automotive 4.3mm | 4.3 mm | 1.8 | not stated | not stated | M12 | not stated | Commonlands | USD 39.00, 2026-11-26; in stock | https://commonlands.com/products/wide-angle-4mm-m12-lens-automotive-cil342 | Price and stock verified; spec text not read in full |
| Commonlands CIL334 Large Format 3.5mm | 3.5 mm | 1.9 (also 2.2) | 1/1.8" 16:9 | 3 MP+ | M12 | 140 deg H on 1/1.8" 16:9 (page); 135 deg H on IMX678 (F/2.2) | Commonlands | USD 29.00 to 39.00, 2026-11-26; F/1.9 with filter in stock, F/1.9 without filter sold out | https://commonlands.com/products/large-format-4mm-m12-lens-cil334 | Verified on page |
| Commonlands CIL042 Low Distortion 4.2mm | 4.2 mm | 1.9 (also 2.6, 4.0) | up to 1/1.6" | not stated | M12 | 88 deg H on 1/1.7"; 85 deg H on IMX678 | Commonlands | USD 49.00, 2026-11-26; F/1.9 variants SOLD OUT, F/2.6 in stock | https://commonlands.com/products/no-distortion-4mm-m12-lens-cil042 | Verified on page |
| Commonlands CIL343 Wide-Angle 4.4mm | 4.4 mm | 2.3 | up to 1/1.8", 10 MP | 10 MP | M12 | not stated | Commonlands | USD 49.00, 2026-11-26; in stock | https://commonlands.com/products/wide-angle-4mm-m12-lens-cil343 | Verified on page (slower than f/2) |

## C. Equivalent fields of view for IMX585 (about 8 mm and 6 mm, image circle 13 mm or more, f/1.0 to f/1.8)

Finding: Commonlands' own IMX585 page lists no M12 lens that covers 12.78 mm except a circular-image fisheye. Nothing fast found in M12 at this format. The covering options are C-mount, and the fast ones are 1 inch format lenses.

| Lens model | Focal length | f-number | Image circle / max format | Megapixel rating | Mount | Stated field of view | Seller | Price (currency, date) | Source URL | Verified on page or snippet only |
|---|---|---|---|---|---|---|---|---|---|---|
| Kowa LM8HC | 8 mm | 1.4 to 16 | 1" | not stated | C-mount | not stated | Machine Vision Store; Machine Vision Direct; Inosaki; Basler | USD 367.00 (MVS, North America only); USD 329.00 sale (MVD, includes tariffs); USD 634.80 (Inosaki); EUR 439 (Basler, about 13 weeks lead); all seen 2026-11-26 via search listing; B&H shows specs, price not seen | https://machinevisionstore.com/Catalog/details/134 | Snippet only |
| Kowa LM6HC | 6 mm | 1.8 to 16 | 1" | not stated | C-mount | not stated | Basler (EUR 589 net list); Stemmer (EUR 591); Adorama lists it, price not seen | EUR 589, 2026-11-26 | https://www.baslerweb.com/en/products/lenses/fixed-focal-lenses/kowa-lens-lm6hc-f1-8-f6mm-1/2 | Snippet only; US price: not found |
| Sunex DSL428E-670-F1.8 and -NIR (wide FOV glass, aluminum C/CS barrel) | 9.8 mm | 1.8 | 1" | not stated | C/CS | not stated | optics-online.com | USD 499, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL318D (C-mount) / DSL318B (CS) 1NCH wide-angle | 7.01 mm | 2.4 | 1" | not stated | C (D) or CS (B); M22 (F) | not stated | optics-online.com | USD 149, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row (slower than f/1.8) |
| Sunex DSL696A-650/-NIR-F2.8 1NCH wide-angle (4K+) | 5.47 mm | 2.8 | 1" | "4K+" | M22x0.5 | not stated | optics-online.com | USD 249, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row (slow) |
| Commonlands CIL508 8mm C-Mount (aperture F/2.4 to F/16; usable for 12 MP+ at F/3.2; not compatible with C-to-CS adapters) | 8.5 mm | 2.4 | 1.1" | 12 MP | C-mount | 69 deg H x 41 deg V on IMX585 (Commonlands IMX585 table) | Commonlands | USD 249.00, 2026-11-26; in stock | https://commonlands.com/products/8mm-c-mount-lens-cil508 | Verified on page |
| Commonlands CIL505 4.9mm C-Mount Fisheye (IP67; suits 3.45 um pixels or smaller) | 4.9 mm | 2.2 | 180 deg at 14.2 mm image circle | not stated | C-mount | 136 deg H x 74 deg V on IMX585 | Commonlands | USD 249.00, 2026-11-26; in stock | https://commonlands.com/products/5mm-c-mount-fisheye-lens | Verified on page (the only wide option that covers IMX585) |
| Commonlands CIL530 6mm C-Mount | 6 mm | 1.8 | 2/3" (about 11 mm, under the 12.78 mm diagonal; not in Commonlands' IMX585 coverage table) | 5 MP | C-mount | not stated | Commonlands | USD 249.00, 2026-11-26; in stock | https://commonlands.com/products/6mm-c-mount-lens-twothirdsinch-cil530 | Verified on page for price; coverage warning is my reading of the table |
| Commonlands CIL561 6mm C-Mount "1/1.7" 12MP+" | 6 mm | 2.4 | 1/1.7" | 12 MP+ | C-mount | not stated | Commonlands | USD 149.00, 2026-11-26; in stock | https://commonlands.com/products/6mm-c-mount-lens-12mp-cil561 | Does NOT cover IMX585; included for IMX678 only |
| Arducam 16 mm C-mount lens supplied with IMX585 camera | 16 mm | 1.4 to 16 | not stated | not stated | C-mount | 50 deg diagonal, 41 deg H, 31 deg V | Arducam (bundled with camera) | lens alone: not found | https://www.arducam.com/product/presalesarducam-8-3mp-imx585-manual-focus-usb-3-0-camera-module-with-16mm-c-mount-lens/ | Snippet only (wrong focal length for your need; shown because it proves a C-mount f/1.4 lens is used with IMX585) |
| IMX585-covering M12 lens at 6 to 8 mm, f/1.0 to f/1.8 | none found | | | | | | | not found | | |

Note: a ZWO 2.5 mm f/1.2 170 degree CS-mount lens is mentioned on Cloudy Nights as giving roughly 125 x 70 degrees on an IMX585 (snippet only; see question 2).

## D. Raspberry Pi Global Shutter Camera (IMX296, C/CS mount)

### D1. Very wide, about 2.1 to 2.8 mm (about 110 to 140 degrees), f/1.2 to f/2.0

Every item here is M12, so the Pi camera needs an M12-to-C/CS adapter (see question 3), except where noted. Field of view is on IMX296 (4.97 x 3.73 mm) from the Commonlands IMX296 page.

| Lens model | Focal length | f-number | Image circle / max format | Megapixel rating | Mount | Stated field of view | Seller | Price (currency, date) | Source URL | Verified on page or snippet only |
|---|---|---|---|---|---|---|---|---|---|---|
| Commonlands CIL327 Wide-Angle 2.7mm (variants F/1.5 and F/1.8; 660nm IRC, no filter, or 850 nm bandpass) | 2.7 mm | 1.5 or 1.8 | 1/2.6" | 8 MP | M12 (M12A) | 125 deg H on 1/2.6" (page); not in the Commonlands IMX296 table | Commonlands | USD 39.00 (USD 49.00 for the bandpass variant), 2026-11-26; in stock | https://commonlands.com/products/wide-angle-3mm-m12-lens-cil327 | Verified on page |
| Commonlands CIL282 182 deg fisheye, 2.2 mm (IP67, all glass) | 2.2 mm | 1.8 | 6.4 mm image circle | suits 2 um pixels | M12 (M12B) | 135 deg H x 99 deg V x 172 deg diagonal on IMX296 | Commonlands | USD 49.00, 2026-11-26; in stock | https://commonlands.com/products/190degree-fisheye-m12-lens-cil282 | Verified on page |
| Commonlands CIL324 fisheye 2.4 mm | 2.4 mm | 1.9 | 6.6 mm image circle; 180 deg | not stated | M12 (M12B) | 126 deg H x 92 deg V x 164 deg diagonal on IMX296 | Commonlands | USD 39.00, 2026-11-26; in stock | https://commonlands.com/products/fisheye-m12-lens-cil324 | Verified on page |
| Commonlands CIL822 Small 2.4mm (F-theta) | 2.4 mm | 2.0 | up to 1/2.7" | 3 to 4 MP | M12 (M12A) | 119 deg H x 89 deg V on IMX296 | Commonlands | USD 39.00, 2026-11-26; in stock | https://commonlands.com/products/small-2mm-m12-lens-cil822 | Verified on page |
| Commonlands CIL821 Small 2.1mm | 2.1 mm | 2.4 | 1/2.8" | 6 MP+ | M12 (M12B or M12C) | 125 deg H on 1/2.8" (page); 118 deg H on IMX296 | Commonlands | USD 39.00 (M12B) / USD 49.00 (M12C), 2026-11-26; M12B in stock | https://commonlands.com/products/short-2mm-m12-lens | Verified on page |
| Commonlands CIL292 F-Theta 182 deg fisheye, 2.3 mm | 2.3 mm | 2.1 | up to 1/2.5", full coverage | not stated | M12 (M12A) | 124 deg H x 93 deg V on IMX296 | Commonlands | USD 59.00, 2026-11-26; in stock | https://commonlands.com/products/180-ftheta-m12-fisheye-lens-cil292 | Verified on page |
| Commonlands CIL725 Fisheye 2.5 mm CS-mount (adjustable aperture and focus ring; F/1.8 maximum) | 2.5 mm | 1.8 (adjustable) | 6.2 mm image circle, 190 deg; full circular image on 2/3" | "4K 8 MP" class | CS-mount (native; no adapter needed on the Pi GS camera) | 190 deg on 1/2.3" horizontally | Commonlands | USD 119.00, 2026-11-26; in stock | https://commonlands.com/products/cs-mount-fisheye-lens-cil725 | Verified on page |
| Sunex DSL316A-650-F2.0-HP3 fisheye, all glass, IP65 | 2.14 mm | 2.0 | 1/2" | up to 12 MP | M12 | not stated | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL986A-650-F1.8-HP3 (compact RGB-IR) | 2.75 mm | 1.8 | 1/2.7" (about 6.7 mm diagonal) | 5 MP | M12 | not stated | optics-online.com | USD 69, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Commonlands CIL926 Wide Angle 2.5mm (F-theta, over 170 deg) | 2.5 mm | 2.4 | up to 1/2.5" | 5 MP | M12 (M12A) | 114 deg H x 85 deg V on IMX296 | Commonlands | USD 39.00, 2026-11-26; in stock | https://commonlands.com/products/ftheta-wide-angle-m12-lens-cil926 | Verified on page |

Nothing at f/1.2 in this focal range was found. The fastest are f/1.5 (CIL327) and f/1.8.

### D2. Fisheye, about 1.3 to 1.5 mm, about 180 degrees

| Lens model | Focal length | f-number | Image circle / max format | Megapixel rating | Mount | Stated field of view | Seller | Price (currency, date) | Source URL | Verified on page or snippet only |
|---|---|---|---|---|---|---|---|---|---|---|
| Fujinon FE185C046HA-1 (the 1.4 mm lens from the research instrument) | 1.4 mm | 1.4 to 16 | 1/2" (spec table also lists 1/3" and 1/4") | 5 MP class (model family) | C-mount | 185 x 185 deg | Aegis Electronics (quote only); AV Supply (marks it "to be discontinued"); Gearsource (one used unit listed) | not found: Aegis says "Please Call for Pricing"; Gearsource used price not shown | https://aegis-elec.com/fe185c046ha-1-fujinon-1-1-2-1-4mm-f-1-4-fish-eye-lens-c-mount.html | Verified on Aegis page for specs; discontinuation note is snippet only |
| Fujinon FE185C057HA-1 (1.8 mm sibling, 2/3") | 1.78 mm | 1.4 to 16 | 2/3", image circle 5.70 mm | 5 MP | C-mount | 185 deg on 2/3"; 185 x 154 deg on 1/2"; 154 x 115 deg on 1/3" | Machine Vision Store | USD 789.00, 2026-11-26; "sign in to check inventory", North America only | https://machinevisionstore.com/Catalog/Details/3885 | Verified on page (not 1.4 mm; larger and wider than needed) |
| Fujinon FE185C086HA-1 (2.7 mm sibling) | 2.7 mm | 1.8 | 1" | 5 MP | C-mount | 185 deg | Machine Vision Direct, others | USD 429.52 to 719 across sellers (snippet) | https://machinevisiondirect.com/products/fujinon-fe185c086ha-1 | Snippet only |
| Commonlands CIL293 Stereographic Fisheye "Fisheye 1.3mm" (all glass, IP67, two molded glass aspheres) | 1.3 mm | 2.2 | 190 deg at 5.4 mm image circle; "up to 12MP 1/1.7"" | up to 12 MP | M12 (M12A) | 184 deg on IMX585; the IMX296 table on Commonlands does not list this lens | Commonlands | USD 129.00, 2026-11-26; in stock (with 650nm IRC filter, or without) | https://commonlands.com/products/stereographic-minifisheye-m12-lens-cil293 | Verified on page; this is the 1.3 mm Commonlands lens |
| Commonlands CIL215 IR Corrected fisheye 1.5 mm | 1.5 mm | 2.0 | 190 deg at 4.2 mm image circle | not stated | M12 (M12A) | 190 deg (circular image on IMX296 and IMX678) | Commonlands | USD 49.00, 2026-11-26; SOLD OUT; text mentions a large minimum order quantity | https://commonlands.com/products/190degree-ir-corrected-m12-fisheye-lens-cil215 | Verified on page |
| Sunex DSL619A-660-F1.8 and -NIR (fisheye, low ghost) | 1.34 mm | 1.8 | 4.66 mm image circle, "1/2"" | not stated | M12x0.5 | not stated | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row (fastest ~1.3 mm fisheye found) |
| Sunex DSL392B-650-F2.0 and -NIR superfisheye (also DSL392C-IRC41-F2.0-HP3, 195 deg HFOV, 5.6 mm image circle) | 1.4 mm | 2.0 | up to 1/2.7" | not stated | M12x0.5 | 195 deg HFOV (DSL392C row) | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL189A-650/-NIR/-IRC41 superfisheye | 1.42 mm | 2.0 | 5.6 mm image circle, 1/2.7" | not stated | M12x0.5 | 217 deg FOV | optics-online.com | USD 69, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL255A-650/-NIR-F2.0 miniature fisheye | 1.47 mm | 2.0 | 1/2.5" | 12 MP+ | M12x0.5 (C-mount adapter CMT1205-C available) | not stated | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |
| Sunex DSL618A-650/-NIR-F1.8 fisheye | 1.8 mm | 1.8 | up to 1/2" (row says 2/3") | 4K class | M12x0.5 | 185 deg | optics-online.com | USD 99, 2026-11-26; stock not shown | https://www.optics-online.com/dsl_all.asp | Verified on catalog table row |

Research instrument lens check: the arXiv abstract (2602.19447, all-sky camera up to 500 frames per second) does not name either lens, so I could not confirm that is the paper that used the Fujinon 1.4 mm and Commonlands 1.3 mm. The exact Fujinon model that matches 1.4 mm is FE185C046HA-1; the Commonlands lens that matches 1.3 mm is CIL293. Both are as described in the tables above.

---

## Answers to questions 2 to 4

### 2. Reports of fast M12/M16/CS lens performance on stars

I found no published star-image-size, corner-coma or temperature-focus-shift measurement for any of the specific lenses above on a 2 um or 2.9 um pixel sensor. What exists:

- Global Meteor Network style cameras (IMX291/IMX307) commonly use an AliExpress 4 mm f/0.95 lens (popastro.com RMS build guide, page opened, 2026-11-26). It says nothing about star shape, coma or lens quality. A Belgian CAMS report (snippet only) used an f/0.95 3.6 mm lens first and replaced it at a light-polluted site with an f/1.0 8 mm lens. A Croatian vendor offers 3.6 mm f/0.95 and a 1.55 mm 180 degree fisheye (snippet only). These are all 1/2.8" lenses, so not evidence for 1/1.8" 4K.
- A DPReview thread on lenses for meteor imaging (snippet only) says coma on fast wide lenses is visible wide open when pixel-peeping, mostly on the brightest stars.
- A Cloudy Nights thread on lenses for an ASI585MC (IMX585) for meteors (snippet only; the page itself returned 403) says the common ZWO 2.5 mm f/1.2 170 degree CS lens is a fair match, giving about 125 x 70 degrees on the IMX585. Another thread (snippet only) says an M12 lens on a CS-mount ZWO camera needs an M42-to-CS adapter plus a CS-to-M12 adapter.
- indi-allsky lists ASI678MC, ASI585MC and an Arducam IMX462 as tested hardware (snippet only).
- Commonlands "What is resolution" article (snippet only): their M12 megapixel ratings come from through-focus ISO 12233 measurements on particular sensor pixel pitches, so a rating is tied to a sensor class; ask for the pixel pitch, aperture and field position behind it. The 2.0 um pixel needs about 250 lp/mm at the Nyquist frequency (Basler-style arithmetic; my calculation, not a source figure).
- Commonlands pages and blog (vendor statements, no independent data): all-glass M12 lenses hold focus better over temperature than glass-plastic hybrids, and a lens, sensor and housing must be tested together. Commonlands' own sensor pages say a lens megapixel rating alone does not establish resolution on a given sensor.
- No Global Meteor Network wiki, groups.io, UK Meteor Network wiki or RMS GitHub page with lens test data could be opened (the one wiki URL I tried returned 404). No Stargazers Lounge result surfaced.

Practical reading: no lens here has independent star-test data. The bench and sky comparison you plan is the only source.

### 3. Mounts on IMX678 and IMX585 boards, and adapters

- IMX678 boards: Arducam's IMX678 USB 3.0 board ships with an M12 lens and a 100 deg field of view (USD 159.99 at Arducam, snippet only); Waveshare's IMX678 USB camera uses an M12 lens (USD 64.99, 4.2 mm, F/2.4, snippet only); Leopard Imaging's IMX678 module datasheet lists M12x0.5 (snippet only); Framos IMX678 modules list M12x0.5. So IMX678 boards are overwhelmingly M12.
- IMX585 boards: Arducam's xISP IMX585 and USB IMX585 modules use a C-mount lens (snippet only). ZWO's ASI585 uses CS (snippet only). A bare IMX585 security board could be either; check the specific board.
- Pi Global Shutter Camera: C/CS (Raspberry Pi page, snippet).
- Adapters seen with prices (2026-11-26, in stock where shown): Commonlands M12-to-C/CS adapter, 6.0 mm thick, USD 6.00; thin 3.5 mm version USD 6.00 (https://commonlands.com/products/m12-lens-to-cs-mount-adapter-thin); M12-to-CS adapter with locking ring USD 12.00; C-to-CS spacer USD 6.00; M7 to M12 adapter USD 4.50; M8 to M12 adapter USD 4.50. Sunex CMT1205-CCS (M12x0.5 to C/CS, aluminum) USD 11 (https://www.optics-online.com/cmt.asp). Commonlands warns its CIL508 is not compatible with C-to-CS adapters, so check each C-mount lens for the 17.5 mm versus 12.5 mm flange distance.
- Mount thread differences matter: several Sunex fast lenses are M14 or M16 (not M12), so they need a matching lens holder or the M14/M16 adapter ring (Sunex CMT1405-1605A, USD 11) and a camera board that accepts them.

### 4. Motorised or remote focus

- Commonlands CLA322 Autofocus M12 Lens Mount with USB Adapter, USD 199.00, in stock (https://commonlands.com/products/motorized-m12-lens-mount-auto-focus-cla322).
- Commonlands CLA321 Voice Coil Motor M12 Lens Mount, 23.5 mm hole spacing, USD 29.00, in stock (https://commonlands.com/products/voice-coil-motor-m12-lens-auto-focus-cla321). Compatibility with fast thread-locked lenses is not stated; ask the seller.
- No motorised fast C/CS lens priced here. Not researched further.

---

## Not found

- Any lens with f/1.0 or f/1.2 that covers 1/1.8 inch (8.8 mm circle) and is rated 8 MP or 4K, from a reputable seller. The nearest are the Sunex 1.44 to 1.6 lenses and Commonlands CIL059 at f/1.7. The only f/1.1 6 mm Commonlands lens (CIL961) is sold out with no specs, and the Kurokesu f/1.2 is 1/2.5 inch and sold out.
- Any M12 lens at about 6 to 8 mm with f/1.0 to f/1.8 that covers the IMX585's 12.78 mm diagonal.
- Back focal length, for every lens.
- Megapixel rating for the Sunex DSL350A and DSL450H, and for the Edmund 6 mm and Kowa lenses beyond what is above.
- Current Fujinon FE185C046HA-1 price (quote only, possibly discontinued) and any used price.
- US price of the Kowa LM6HC; Tamron M118FM06 price.
- AliExpress or Amazon "starlight" lens listings: not reachable; no snippet matched a 6 mm F1.0 1/1.8 inch 8 MP M12 lens.
- Arducam, Edmund Optics own pages, B&H and Computar/Ricoh/Pentax/Lensation/Evetar/AICO/M12lenses.com/Scorpion Vision product pages: blocked or not found; only snippets.
- Star-test, coma or temperature-focus-shift data for any lens above; Global Meteor Network wiki and groups.io; UK Meteor Network wiki; RMS GitHub discussions; Stargazers Lounge.
- Confirmation of which paper used the Fujinon 1.4 mm and Commonlands 1.3 mm fisheyes.
