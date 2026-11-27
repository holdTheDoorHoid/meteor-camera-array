# Lens set comparison

Made by skyplan. Sensor: Sony IMX678: 3840 x 2160 pixels of 2 micrometres (7.68 x 4.32 mm). Ideal lenses with no distortion. Frame rate for the readout index: 25 per second.

Overlap "auto" is 8 degrees for 6 mm lenses and scales with the longest lens in the set (6 for 8 mm, 3 for 16 mm). It is met exactly at the middle of each shared edge; the smallest overlap anywhere along a shared edge (at a corner) is listed too.

## Sky covered and sharpness

| Set | Overlap (deg) | Field along centre lines (deg) | Field to farthest corners (deg) | Flat-arithmetic estimate (deg) | Smallest overlap at a corner (deg) | Sharpness at image centre (arcmin per pixel) | Sky covered (square degrees) | Share of a hemisphere |
|---|---|---|---|---|---|---|---|---|
| 4 x 8.5 mm block, CIL521 (decided) | 6.0 | 91 x 48 | 95 x 51 | 91 x 51 | 3.7 | 0.81 | 4502 | 22% |
| 4 x 8 mm block, Tamron M118FM08 (alternative) | 6.0 | 97 x 51 | 102 x 54 | 97 x 54 | 3.2 | 0.86 | 5065 | 25% |
| 4 x 6 mm block (former choice A) | 8.0 | 124 x 63 | 133 x 71 | 122 x 71 | 1.8 | 1.15 | 8247 | 40% |
| 4 x 8 mm block | 6.0 | 97 x 51 | 102 x 54 | 97 x 54 | 3.2 | 0.86 | 5065 | 25% |
| 4 x 8 mm row | 6.0 | 187 x 28 | 187 x 30 | 187 x 30 | 5.8 | 0.86 | 5444 | 26% |
| 4 x 16 mm block | 3.0 | 51 x 27 | 52 x 28 | 51 x 28 | 2.6 | 0.43 | 1399 | 7% |
| 4 x 16 mm row | 3.0 | 99 x 15 | 99 x 15 | 99 x 15 | 3.0 | 0.43 | 1506 | 7% |
| 2 x 8 + 2 x 16 mm block (8 mm on top) | 3.0 | 100 x 40 | 102 x 43 | 100 x 43 | 1.6 | 0.43 to 0.86 | 3522 | 17% |
| 2 x 8 + 2 x 16 mm row (16 mm in the middle) | 3.0 | 148 x 15 | 148 x 30 | 148 x 30 | 2.9 | 0.43 to 0.86 | 3654 | 18% |

## Light and readout, per lens

Starlight is the light from a star gathered by one lens compared with the standard GMN lens (4 mm at f/0.95, opening 4.21 mm): the ratio of the opening areas. The readout index is vertical field (degrees) x frames per second / 60; Kukic et al. (2018) found row-by-row readout must be corrected below 19, 49 and 99 to keep meteor speeds within 5, 2 and 1 percent.

| Lens | One camera sees (deg) | Sharpness centre / average / corner (arcmin per pixel) | Opening (mm) | Starlight vs GMN lens | Readout index | Readout correction |
|---|---|---|---|---|---|---|
| 8.5 mm f/1.5 | 48.6 x 28.5 (diagonal 54.8) | 0.81 / 0.76 / 0.64 | 5.67 | 1.81x | 11.9 | correction needed even for 5% speed accuracy |
| 8 mm f/1.4 | 51.3 x 30.2 (diagonal 57.7) | 0.86 / 0.80 / 0.66 | 5.71 | 1.84x | 12.6 | correction needed even for 5% speed accuracy |
| 6 mm f/1.7 | 65.2 x 39.6 (diagonal 72.6) | 1.15 / 1.02 / 0.74 | 3.53 | 0.70x | 16.5 | correction needed even for 5% speed accuracy |
| 8 mm f/1.6 | 51.3 x 30.2 (diagonal 57.7) | 0.86 / 0.80 / 0.66 | 5.00 | 1.41x | 12.6 | correction needed even for 5% speed accuracy |
| 16 mm f/1.6 | 27.0 x 15.4 (diagonal 30.8) | 0.43 / 0.42 / 0.40 | 10.00 | 5.64x | 6.4 | correction needed even for 5% speed accuracy |

## Patch of atmosphere watched at 100 km height

Centre line 40 degrees above the horizon; sky below 15 degrees is left out. On a spherical Earth these figures do not depend on the compass direction. Distances are along the ground from the site to the point below.

| Set | Lowest to highest elevation seen (deg) | Near (km) | Far (km) | Width across (km) | Area (km^2) | Sky above the cut (square degrees) |
|---|---|---|---|---|---|---|
| 4 x 8.5 mm block, CIL521 (decided) | 15 to 64 | 47 | 335 | 500 | 103099 | 4150 |
| 4 x 8 mm block, Tamron M118FM08 (alternative) | 15 to 66 | 44 | 335 | 525 | 111159 | 4505 |
| 4 x 6 mm block (former choice A) | 15 to 73 | 31 | 335 | 622 | 149075 | 6293 |
| 4 x 8 mm block | 15 to 66 | 44 | 335 | 525 | 111159 | 4505 |
| 4 x 8 mm row | 15 to 54 | 71 | 335 | 680 | 118349 | 3823 |
| 4 x 16 mm block | 23 to 54 | 72 | 227 | 212 | 20694 | 1399 |
| 4 x 16 mm row | 18 to 48 | 90 | 279 | 450 | 27804 | 1506 |
| 2 x 8 + 2 x 16 mm block (8 mm on top) | 15 to 60 | 57 | 326 | 460 | 69886 | 3522 |
| 2 x 8 + 2 x 16 mm row (16 mm in the middle) | 15 to 49 | 84 | 335 | 672 | 98459 | 3081 |

## Notes

- Ideal (distortion-free) lenses. Cheap lenses are often a little wider than this. The fast Sunex lenses on the shopping list are strongly distorted and see far more (about 120 degrees across), so these numbers do not apply to them.
- f-numbers: 6 mm at f/1.7 matches the Commonlands CIL059 on the shopping list. 8 mm and 16 mm at f/1.6 are assumptions; no lens has been chosen. Starlight figures scale with the square of the opening, so check them against the lens actually bought.
- A four-camera row of 6 mm lenses is left out: it would span about 237 degrees, wrapping round behind the unit. Rows wider than 180 degrees are marked below.
- 4 x 8 mm row: spans 187 degrees side to side, more than half way round; the end cameras look out to the sides and partly behind the unit.
- Nothing here is a meteor count. The tool does not model meteor rates.
