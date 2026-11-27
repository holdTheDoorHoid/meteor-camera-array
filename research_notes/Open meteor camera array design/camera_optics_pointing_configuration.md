# Optical meteor and fireball camera configuration: what the literature says (late 2026)

Scope note: research done 2026-11-26 with a limited tool budget (~20 calls). Primary sources actually read in full or in large part: Vida et al. 2020 MNRAS II (results tables), Kukić et al. 2018 WGN (full text), Vida et al. 2022 GMN flux paper (arXiv 2206.11365, key sections), Kozłowski et al. 2019 OmniSky (ESA NEO-SST conf., full text), Chen, Rambaux & Vaubaillon (arXiv 2010.06702). Others are from abstracts/search excerpts and are flagged as such. Several requested topics (Egal velocity work, Borovička calibration models, Blaauw/Campbell-Brown flux, STARVIS 2 and Pregius S meteor tests, dual-gain/HDR, event cameras, daytime fireballs) were not reached or turned up nothing primary; they are listed under Gaps rather than filled from memory.

## 1. Field of view / pixel scale versus trajectory, velocity, radiant and orbit precision

### Takeaway
The only controlled head-to-head is Vida et al. 2020 (MNRAS 491): going from an all-sky video system (~20 arcmin/px, 2 arcmin centroid precision) to a moderate-FOV system (~64°×48°, <3 arcmin/px, 30 arcsec precision) improves radiant error ~2.5–4x (≈0.25° → ≈0.1°) and velocity error ~2.5x (≈500 → ≈200 m/s); a narrow-field tracker (1 arcsec) reaches ≈0.01°. Deceleration is generally not measurable from low-resolution all-sky video, becomes visible at moderate FOV, and is well measured only by narrow-field systems. Real networks: GMN (88°×48°, ~1 arcmin astrometry) median radiant error 0.47° (0.32° with ≥4 stations); fisheye networks reach 0.7–1 arcmin (~0.1 px) after careful calibration.

### Cited Findings
- Vida et al. 2020 II simulated three systems: all-sky (3 stations in a 100 km equilateral triangle, 120°×120° FOV, 30 fps, 2 arcmin measurement precision, limiting mag −0.5); moderate FOV CAMS-like (64°×48°, 30 fps, 30 arcsec precision, LM +5.0); CAMO tracker (2 stations 45 km apart, 30°×30°, 100 fps, 1 arcsec precision, LM +5.5). Conclusion gives all-sky ≈20 arcmin/px and moderate FOV <3 arcmin/px. — [Vida et al. 2020 MNRAS 491, 3996 (arXiv 1911.11734)](https://ar5iv.labs.arxiv.org/html/1911.11734); [PDF](https://physics.uwo.ca/~pwiegert/papers/2019_MNRAS_Vida_II.pdf)
- Headline expected accuracies (Vida 2020 II): all-sky, best solver (multi-parameter fit, constant velocity): radiant ≈0.25° (0.5° for Perseids), velocity ≈500 m/s (≈250 m/s with empirical pre-detection deceleration correction). Moderate FOV: radiant ≈0.1°, velocity ≈200 m/s (≈100 m/s corrected; Geminids ~2x worse). CAMO: radiant ≈0.01°, velocity ≈50–150 m/s. — [Vida et al. 2020 II](https://ar5iv.labs.arxiv.org/html/1911.11734)
- Example per-solver numbers (σ radiant, σ velocity km/s) — all-sky Monte Carlo: DRA 0.52°/0.36, GEM 0.24°/0.47, PER 0.80°/0.38; moderate FOV Monte Carlo: 0.08°/0.15, 0.06°/0.28, 0.09°/0.15; CAMO Monte Carlo: 0.02°/0.15, 0.01°/0.27, 0.01°/0.11. — [Vida et al. 2020 II, Tables 5–7](https://ar5iv.labs.arxiv.org/html/1911.11734)
- Long-duration fireballs seen by all-sky systems are a special case: velocity errors drop to ~20–30 m/s and radiant ~0.07–0.09° (LoS / Monte Carlo), because the long track compensates for coarse pixels; MPF constant-velocity fails in 92% of these cases because fireballs decelerate. Gravity compensation needed for fireballs longer than ~4 s (omitting it shifts radiant ~0.15° toward zenith). — [Vida et al. 2020 II, Table 8](https://ar5iv.labs.arxiv.org/html/1911.11734)
- Deceleration: "generally not measurable" in all-sky video except long fireballs; visible at moderate FOV; well observed by CAMO. Pre-detection deceleration biases initial velocity low by ~200 m/s (Draconids) to ~300 m/s (asteroidal) even for CAMO. — [Vida et al. 2020 II](https://ar5iv.labs.arxiv.org/html/1911.11734)
- Required accuracy for shower science: radiant accuracy of 3–6 arcmin (0.05–0.1°) is the minimum to resolve the true radiant dispersion of young showers such as the 2011 Draconids; resolving the Taurid resonant branch needs systems approaching or better than 1 arcmin/px and velocity error <0.1 km/s; low-resolution all-sky cannot. — [Vida et al. 2020 II](https://ar5iv.labs.arxiv.org/html/1911.11734)
- Formal uncertainties are optimistic: radiant errors are underestimated by ~2x for all-sky and CAMS-like systems and 2–4x for CAMO. — [Vida et al. 2020 II](https://ar5iv.labs.arxiv.org/html/1911.11734)
- Solver recommendation by system class: all-sky → MPF constant velocity + empirical deceleration correction; moderate FOV → Monte Carlo operationally (IP/LoS also fine); narrow-field → Monte Carlo or LoS. — [Vida et al. 2020 II](https://ar5iv.labs.arxiv.org/html/1911.11734); theory in [Vida et al. 2020 I, MNRAS 491, 2688 (arXiv 1911.02979)](https://arxiv.org/pdf/1911.02979)
- GMN (88°×48° FOV, LM +6.0 ± 0.5 at 25 fps): >220,000 orbits Dec 2018–Jun 2021; median radiant precision 0.47°, 0.32° for the ~20% of meteors seen from ≥4 stations; for a meteorite-dropping fireball, trajectory fit residuals ~40 m, radiant ~3 arcmin, velocity tens of m/s. — [Vida et al. 2021 MNRAS 506, 5046 (arXiv 2107.12335)](https://arxiv.org/abs/2107.12335)
- GMN 3.6 mm lens configuration: average astrometric accuracy ~1 arcmin, photometric uncertainty ±0.2 mag; camera pointing drifts up to 10 arcmin during a night from thermal expansion of the housing bracket, so GMN re-fits pointing and photometric offset for every detected meteor (distortion and vignetting held fixed). — [Vida et al. 2022 GMN flux paper (arXiv 2206.11365)](https://arxiv.org/pdf/2206.11365)
- FRIPON fisheye calibration (Jeanne et al. 2019, A&A 627, A78): 9th-degree odd polynomial radial distortion (5 params) + 3 geometry params + 2 non-symmetric distortion params; internal measurement error 0.7 arcmin (<1/10 px) on a 2017 test fireball, external error ~0.8 arcmin; usable to 5° elevation with ~1 arcmin / 0.1 px accuracy. Abstract versions differ (2 arcmin vs 1 arcmin 1σ model accuracy) — check the published PDF. — [Jeanne et al. 2019](https://www.aanda.org/10.1051/0004-6361/201834990); [abstract page](https://www.aanda.org/articles/aa/abs/2019/07/aa34990-18/aa34990-18.html)
- Barghini et al. 2019 (A&A 626, A105, PRISMA): new explicit all-sky parametrisation that handles the optical-axis/zenith offset (two nearby centres of symmetry) and avoids parameter crosstalk/local minima; with a few months of star data, random projection indeterminacy ~10 arcsec — negligible vs single bolide measurement errors. PRISMA uses FRIPON hardware, grid spacing ~60–100 km. — [Barghini et al. 2019](https://www.aanda.org/10.1051/0004-6361/201935580); [ADS](https://ui.adsabs.harvard.edu/abs/2019A%26A...626A.105B)
- A 2026 arXiv paper on automatic astrometric calibration of low-cost all-sky cameras builds on Barghini's method (not read in detail). — [arXiv 2609.15724](https://arxiv.org/pdf/2609.15724)
- Historical comparators listed in the OmniSky review: Czech/European Fireball Network film fisheye (Zeiss Distagon 3.5/30 mm on 9×12 cm film) gives ~0.01° per-position precision but reaches only about −3 to −4 mag and the lens costs ~€6,000; CAMS ~1 arcmin astrometry from 70–200 stars brighter than mag 8 per averaged frame, good photometry from +5 to −5 mag; SPMN ~1.5 arcmin. — [Kozłowski et al. 2019 OmniSky, Proc. 1st NEO & Debris Detection Conf. (ESA)](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)
- Analytical error model (Chen, Rambaux & Vaubaillon): per-pixel angular error σφ = θ_FOV / N_px; for FRIPON (180° over ~1000 px) the ground camera dominates the error budget; upgrading to 2048×2048 lowers minimum position error to ~1 km in that space–ground geometry. Cross-track error scales with distance squared. — [Chen et al. arXiv 2010.06702](https://ar5iv.labs.arxiv.org/html/2010.06702)

### Inferences
- Rule of thumb consistent with all of the above: per-measurement precision ≈ 0.1–0.3 px after good calibration, so pixel scale sets the floor. At 100 km range 1 arcmin ≈ 29 m; 10 arcmin ≈ 290 m (geometry, my arithmetic).
- A 7-camera hemisphere where each camera has ~2–4 arcmin/px sits squarely in Vida's "moderate FOV" class (radiant ≈0.1°, velocity ≈0.1–0.2 km/s, deceleration visible), materially better than a single fisheye (~10–20 arcmin/px). A 4-camera "detail" unit at ≤1 arcmin/px approaches the Taurid-branch / young-shower-dispersion requirement.
- Meteorite recovery needs good end-point position and deceleration more than radiant; Vida's results show long fireballs are forgiving even at coarse scale, which is why fisheye networks (DFN, FRIPON) still recover meteorites — but they rely on high-res stills (DFN 36 Mpx) or careful calibration.
- Thermal pointing drift (up to 10 arcmin) is larger than the astrometric precision itself: per-event recalibration from stars is essential for any multi-camera housing.

### Gaps
- Egal et al. (velocity measurement, e.g. 2017 Draconid/CAMO velocity bias work) not retrieved this session — quantitative velocity-bias numbers missing.
- Borovička fisheye models (Borovička 1995; Borovička et al. Ondřejov/EN digital autonomous fireball observatory papers, 2022 A&A Žďár/EN overview) not retrieved; EN DAFO precision figures (often quoted ~1 arcmin) not verified here.
- No retrieved paper gives an explicit strewn-field accuracy requirement in arcmin; dark-flight uncertainty is usually dominated by winds and end-point velocity/mass, not astrometry (OmniSky explicitly says its 50 m target excludes dark flight).

## 2. Detection rate versus field of view and limiting magnitude

### Takeaway
GMN's flux methodology provides the operational formulas: collection area is computed at a reference height on a 20×11 block grid, with per-block corrections for range (100/r)², radiant elevation (sin^1.5 ε) and angular velocity (θ_block/θ0); limiting stellar magnitude follows Ms = 0.83·p0 − 2.59 (±0.25 mag). Low-elevation sky has much larger area per block but larger sensitivity penalties. No primary paper retrieved gives an explicit "optimal focal length for max counts" result.

### Cited Findings
- GMN typical configuration: Sony IMX291 + 3.6 mm f/0.95, 88°×48°, LM +6.0 ± 0.5 at 25 fps; 3.6 mm used at dark sites, 8 mm f/0.9 (≈40°×22°) in heavily light-polluted areas, 16 mm f/1.0 for very precise trajectories. A 2018 test with IMX291 + 4 mm f/1.2 (~90°×45°) reached LM ~+5.5 at 25 fps in a light-polluted city. — [Vida et al. 2021 (arXiv 2107.12335)](https://arxiv.org/pdf/2107.12335); [Vida et al. 2022 flux](https://arxiv.org/pdf/2206.11365)
- Stellar LM from photometric zero point: Ms = 0.83 p0 − 2.59, fit across GMN lenses from all-sky to narrow field, σ = ±0.25 mag; the RMS star detector threshold is 1.2 mag brighter than this. Photometric offset varies up to 1 mag over a night with sky conditions. — [Vida et al. 2022](https://arxiv.org/pdf/2206.11365)
- Collection area: FOV divided into 20×11 blocks projected to the reference height (mean of model begin/end heights, Gaussian σh = 2 km), blocks below 20° elevation excluded; corrections c_range = (100/r)², c_ε = sin^γ ε with γ = 1.5 (Zvolankova 1983; γ can range 1–2 and is hard to measure per Molau & Barentsen 2013), c_θ = θ_block/θ0 with θ = v0·sin η / r (angular-velocity loss of sensitivity). Partial-trail correction ignored because GMN fields are large relative to trail length — "for narrower field of view this correction may need to be added (Blaauw et al. 2016)". — [Vida et al. 2022](https://arxiv.org/pdf/2206.11365)
- Blocks pointing to lower apparent elevations "are significantly larger in area than those near the zenith, but they also have larger bias corrections." — [Vida et al. 2022, Fig. 7](https://arxiv.org/pdf/2206.11365)
- Mass–magnitude limit used: 2.25 log10(m_lim) = −8.75 log10(v0) − M_lim + 11.59 (m in g, v in km/s); population index conversion s = 1 + 2.5 log10 r. — [Vida et al. 2022](https://arxiv.org/pdf/2206.11365)
- Older wide-angle analogue video (1/3" 768×576, 4 mm f/1.2, 62°×48°) reached meteor LM only ~+1 to +2, and a full-sky station needed 7–8 such cameras — cited as the drawback that drove most Polish (PFN) stations to 2–3 cameras. — [Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)
- Video arrays versus photographic all-sky: OmniSky claims video gives a limiting magnitude "a factor of several hundred" better in flux terms than EN/DFN photographic fisheye, plus fragment-level temporal resolution. — [Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)

### Inferences
- Because c_range ∝ 1/r² and c_θ penalises high angular velocity, wide low-elevation fields buy area at the cost of sensitivity; the net optimum depends on the population index (more faint meteors favour sensitivity). This is the classic Koschack–Rendtel / Molau argument, but I could not retrieve those papers to quote their numbers.
- For a fireball-oriented product, area wins (fireballs are bright, sensitivity is not limiting), favouring full-hemisphere coverage down to ~10–20° elevation; for meteor counts, ~3.6–6 mm on 1/2.8" STARVIS (~60–90° fields) is the GMN-proven sweet spot.

### Gaps
- Koschack & Rendtel 1990, Molau effective collecting area work, Blaauw et al. 2016, Campbell-Brown flux work: not retrieved; no quantitative "counts vs focal length" curve obtained.

## 3. Sensors, shutter type, dynamic range

### Takeaway
The only meteor-specific primary study on shutter type found is Kukić et al. 2018: rolling shutter is negligible for all-sky systems but must be corrected for moderate and narrow FOV systems; a threshold formula T = nrows·FPS·k / 3600′/s tells you when. Sensor-by-sensor meteor comparisons of STARVIS/STARVIS 2/Pregius were not found in peer-reviewed literature; available numbers are vendor figures.

### Cited Findings
- Kukić, Gural, Vida, Šegon, Merlak 2018 (WGN 46:5): two corrections — temporal (correct the centroid time using its row; requires only row coordinate and nrows; gives non-uniform time sampling) and spatial (shift centroid position; needs meteor angle and speed on the focal plane; keeps uniform sampling). Residuals after correction < 0.2 px, comparable to centroid accuracy, robust to noise and deceleration. — [Kukić et al. 2018](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2018/11/Kukic-et-al-2018-Rolling-shutter.pdf)
- Threshold: T = ω_ref/ω_max = nrows × FPS × k / 3600′/s (worst case: 72 km/s meteor, 90° from radiant, overhead at 70 km range, ω_max ≈ 60°/s, moving vertically on the sensor). Correction is needed when T < (100% − ω_err)/ω_err, i.e. T < 19, 49, 99 for 5%, 2%, 1% angular-velocity error tolerance. — [Kukić et al. 2018](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2018/11/Kukic-et-al-2018-Rolling-shutter.pdf)
- Table 1 thresholds T: all-sky Full HD (1080 rows, 25 fps, 10′/px) T = 75; RMS 720p 35° vertical (2.9′/px) T = 15; CAMS 720p 22° (1.8′/px) T = 9; CAMS Full HD 22° (1.2′/px) T = 9; Kowa 55 mm 4° (0.5′/px) T = 2.5; 50 mm ASI120 (0.16′/px) T = 1.3. Conclusion: all-sky rolling-shutter systems need no correction except at 1% tolerance; moderate and narrow FOV systems do. — [Kukić et al. 2018](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2018/11/Kukic-et-al-2018-Rolling-shutter.pdf)
- Field test: IMX225 rolling shutter, 4 mm lens (64°×35°) beside CAMO's 80 fps global-shutter wide-field camera; corrections moved angular velocities toward CAMO's but the difference was small because moderate-FOV angular rates are low. Two RMS stations 45 km apart (convergence only 10–15°): radiants stable but geocentric velocity differed by up to 1 km/s between corrected/uncorrected solutions. — [Kukić et al. 2018](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2018/11/Kukic-et-al-2018-Rolling-shutter.pdf)
- GMN reports the IMX291 (IR-cut removed) has a second sensitivity peak near 850 nm and that its response roughly matches Gaia G, which GMN uses as its photometric band. — via search excerpt of [Vida et al. 2021](https://arxiv.org/pdf/2107.12335) (not verified in full text)
- AllSky7 network stations: seven IMX291 STARVIS cameras with 4 mm f/1.0 lenses; 2022 "AllSky7+" added an 8th camera with a 1.13 mm fisheye on top; a 2024 HS edition moved to IMX307. IMO product page describes an older 6×IMX290 module under a 250 mm acrylic dome — sources disagree on count and sensor. — [allsky7.net](https://allsky7.net/); [IMO products](https://imo.imo.net/products) (non-peer-reviewed)
- Vendor (not meteor) sensitivity: e-con Systems lists relative G sensitivity 5486 (IMX290) vs 10741 (IMX327, IMX462); IMX462 ~2x NIR sensitivity at 850/940 nm vs IMX290/327. EMVA 1288 for a LUCID IMX585 mono camera gives absolute sensitivity threshold 7.35 e−. — [e-con IMX290/327/462](https://www.e-consystems.com/blog/camera/tag/imx290/amp/); [LUCID STARVIS 2](https://thinklucid.com/?p=195344) (vendor data, treat with caution)
- DFN dynamic range approach: 36 Mpx full-frame DSLR, 8 mm stereographic fisheye, 25 s exposures every 30 s with liquid-crystal shutter chopping the trail. — [Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf); [Howie et al. 2017 Exp. Astron. 43, 237](https://dx.doi.org/10.1007/s10686-017-9532-7)
- Saturation: OmniSky review notes that in bright fireballs saturation in video "causes many problems" with centroid determination, producing serious trajectory errors. — [Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)

### Inferences
- Applying Kukić's formula to a modern 7-camera hemisphere (e.g. 1080 rows across ~50° vertical ≈ 2.8′/px at 25 fps → T ≈ 21): correction needed for ≤5% tolerance; a 4-camera detail unit at ~1′/px will be T ≈ 7–10 and must correct or use global shutter. Higher frame rate raises T linearly.
- Global-shutter Pregius sensors remove the problem but are generally less sensitive per pixel than STARVIS; I found no published meteor head-to-head to quantify the trade.

### Gaps
- No peer-reviewed meteor characterisation found for IMX462, IMX485, IMX585, IMX678, IMX662, IMX415, IMX455, IMX533, or global-shutter IMX174/249/273/296/392/432 or Pregius S.
- No published paper found on dual-gain / HDR / clear-HDR STARVIS modes for fireball saturation; radiometer pairing (e.g. DFN/EN radiometers) not retrieved.
- sCMOS/EMCCD faint-meteor systems (e.g. CAMO, Canadian EMCCD work) not retrieved.

## 4. Frame rate and timing

### Takeaway
DFN's de Bruijn-coded liquid-crystal shutter achieves ±0.4 ms absolute timing at 20 points/s from still cameras; NTP keeps video clocks within a frame, NTP+PPS ~10 µs. Velocity requirement analyses tie frame rate to position accuracy (e.g. 10 fps needs ~1.1 km precision for an 11 km/s meteor).

### Cited Findings
- Howie et al. 2017 (MAPS 52, 1669): de Bruijn sequence drives the LC shutter so the absolute time is encoded in the trail breaks, removing the need for a separate timing subsystem; title claims submillisecond timing. — [Howie et al. 2017 ADS](https://ui.adsabs.harvard.edu/abs/2017M%26PS...52.1669H); [PDF](https://dfn.gfo.rocks/documents/papers_reprints/Howie_de_bruijn_2017.pdf)
- Murrili paper: 10-elements-per-second PWM mode gives 20 data points/s accurate to ±0.4 ms. Shutter ran at 10 Hz; from June 2017 DFN switched to shorter equal-length pulses keeping de Bruijn encoding. — [Bland et al./Murrili arXiv 2006.07151](https://arxiv.org/pdf/2006.07151); [Devillepoix et al. metre-scale impactors arXiv 1808.09195](https://arxiv.org/pdf/1808.09195); [DFN clear-sky survey arXiv 2603.10778](https://arxiv.org/pdf/2603.10778)
- CAMS-style video timing: NTP adjusts the clock rate to keep time "accurate to better than one frame time"; with a PPS signal NTP reaches ~10 µs. — [Kozłowski et al. 2019 (review section on CAMS)](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)
- Frame-rate requirement example: at 10 fps and slowest meteor 11 km/s, positional accuracy better than 1.1 km is required (i.e. position per frame must be finer than distance travelled per frame). — [Chen et al. arXiv 2010.06702](https://ar5iv.labs.arxiv.org/html/2010.06702)
- Typical frame rates in studies: GMN 25 fps; Vida simulations 30 fps (all-sky, moderate), 100 fps (CAMO); CAMO wide-field 80 fps; FRIPON 30 fps (ICX445, 1288×964). — [Vida 2020 II](https://ar5iv.labs.arxiv.org/html/1911.11734); [Kukić 2018](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2018/11/Kukic-et-al-2018-Rolling-shutter.pdf); [Kozłowski 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)

### Inferences
- For multi-station velocity, a relative clock offset Δt between stations maps to a velocity-dependent along-track error of v·Δt (e.g. 1 ms at 30 km/s = 30 m, comparable to GMN's 40 m fit residuals) — so GPS-PPS (sub-ms) is warranted for the precision unit; NTP to ~1 frame is adequate for the hemisphere unit if solvers fit timing offsets. (Arithmetic inference; Vida's Monte Carlo / MPF solvers are designed to absorb inter-station timing offsets, per Vida 2020 I.)

### Gaps
- No published full timing error budget retrieved for GMN (Raspberry Pi + NTP) or for LED timing beacons.

## 5. Pointing and network geometry

### Takeaway
Convergence angle is the key geometric variable: radiant errors grow ~10x below ~10° (Gural), CAMS/GMN quality cuts use ≥15° (≥10° for moderate FOV in Vida's sims), and three stations usually give >30°. Station spacing used in practice is 45–150 km (GMN/CAMS ~50–130 km; PRISMA 60–100; FRIPON ~100; DFN 100–150 for DSLR fisheyes; SOMN 50–100). CAMS aimed 20 cameras at 41° and 62° elevation plus one zenith; BeNeLux analysis recommends aiming at the 80 km level rather than 100 km.

### Cited Findings
- CAMS concept of operations (Gural/Jenniskens 2010): 20 cameras per site — 11 at 41° elevation, 8 at 62°, 1 at 90°; 12 mm f/1.2 (21.0°×27.4°) for the 19 tilted, 6 mm f/1.4 (28.6°×36.9°) at zenith; focal length matched to elevation. — [Gural IMC 2010 talk](https://www.imo.net/imcs/imc2010/talks/Gural.pdf) (search excerpt)
- CAMS original California sites 54–64 km apart (Kozłowski review) / two sites 132 km apart (search excerpt) — sources differ by site pair. — [Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf); [Vida 2020 II via search](https://arxiv.org/pdf/1911.11734)
- BeNeLux CAMS analysis: majority of meteors detected below 100 km; 80 km recommended as the reference level for aiming cameras to avoid biasing against slower meteors. — [MeteorNews 2017, "Variation in heights of CAMS meteor trajectories"](https://www.meteornews.net/2017/05/02/variation-in-heights-of-cams-meteor-trajectories/)
- Convergence: factor of ~10 increase in radiant error at Qc < 10° (Gural); CAMS quality cut ≥15°; with a third station, max convergence usually >30°. — search excerpts of [Gural IMC 2011](https://www.imo.net/imcs/imc2011/presentations/Pete%20Gural%20(D.Segon)%20-%20New%20trajectory%20estimation%20software.pdf) and [Vida 2020 II](https://arxiv.org/pdf/1911.11734)
- Vida 2020 II: IP and LoS give errors of degrees for Qc < 15° in all-sky systems; Monte Carlo and MPF keep radiant <1° even at very low Qc; moderate FOV ~0.1° for Qc > 10°; CAMO solvers stable to Qc ≈ 1°. GMN uses 20 Monte Carlo runs (vs 10) when Qc < 15°. — [Vida 2020 II](https://ar5iv.labs.arxiv.org/html/1911.11734); [Vida 2021](https://arxiv.org/pdf/2107.12335)
- Triangulation is best when the two lines of sight are near 90°; in a space–ground study best accuracy occurred near 30° meteor elevation, and meteors above ~65° elevation formed a "singular geometry" with large errors for that configuration. — [Chen et al. arXiv 2010.06702](https://ar5iv.labs.arxiv.org/html/2010.06702)
- DFN: DSLR resolution allows ~100–150 km spacing, chosen so every point is seen by 3 cameras down to the end height (~200 km slant range). — search excerpts of [Howie et al. 2017 Exp. Astron.](https://dx.doi.org/10.1007/s10686-017-9532-7) and [Devillepoix 2018](https://arxiv.org/pdf/1808.09195)
- FRIPON ~100 cameras, average 100 km spacing; PRISMA 60–100 km; SOMN all-sky 50–100 km; Polish PFN 2×(2.4 mm f/1.2, 127°×83°) cameras per station gave insufficient angular resolution with fisheyes. — [Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf); [Barghini 2019](https://www.aanda.org/10.1051/0004-6361/201935580)
- OmniSky simulation: 16 four-camera stations optimally cover Poland for ≥1 cm re-entries; most trajectories reach 20–30 m precision, network target 50 m average. — [Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)

### Inferences
- The commonly quoted "point at 35–50° elevation" is consistent with CAMS's 41° ring and the Chen et al. 30–40° optimum, but no retrieved paper derives it generally; treat as well-supported practice rather than a proven optimum.
- The "aim at 90–100 km" folklore is challenged by the BeNeLux finding that 80 km is better for counting slow meteors.

### Gaps
- No explicit published recommendation for overlap between adjacent cameras within one housing found (CAMS tiles with small overlaps; numbers not retrieved). SIMCAM, Molau's optimisation, GMN coverage tool papers not retrieved.

## 6. All-sky fisheye versus multi-camera mosaic

### Takeaway
No rigorous peer-reviewed head-to-head found; the closest is the OmniSky design rationale (4×FullHD 8 mm cameras, ~2′/px, 8 MP combined, LM +4 to +6) versus fisheyes, plus Vida's simulated all-sky vs moderate-FOV comparison (section 1).

### Cited Findings
- OmniSky: 4 FullHD cameras, 8 mm f/1.4 lenses, ~2 arcmin/px "comparable to best fireball networks", up to 30 fps, LM ≥+4 (to +6) for re-entries, combined 8 MP; claims astrometric precision comparable to CAMS/SonotaCo with much larger FOV, and better astrometry than fisheye video because many more stars are imaged. — [Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)
- Housing: OmniSky rejected a clear acrylic dome for an opaque dome with flat UV-filter windows per camera — less solar heating inside, flat plane-parallel windows avoid dome-induced image distortion, and fewer internal reflections. — [Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)
- AllSky7 puts 7 IMX291/4 mm cameras (originally 6 under a 250 mm acrylic dome) to cover the sky, adding a fisheye later. — [allsky7.net](https://allsky7.net/); [IMO](https://imo.imo.net/products)
- Kozłowski review notes a mosaic's drawback: 7–8 cameras per station for full sky with 62°×48° fields. — [Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)

### Inferences
- The housing evidence (flat window per camera > shared dome) is design reasoning in a conference paper, not a measured comparison.

### Gaps
- No published measurement of dome-induced aberration, focus drift with temperature (beyond GMN's 10′ pointing drift), vignetting or IR-cut choice impact for meteor cameras was retrieved.

## 7. Daytime/twilight detection and new imaging approaches

### Takeaway
Little primary literature found. FRIPON attempts daytime operation but daytime detection "appears somewhat challenging"; no dedicated event-camera meteor paper found, only a SpaceOps 2025 neuromorphic paper reusing a meteor stacking algorithm.

### Cited Findings
- DFN paper notes FRIPON tries to operate day and night but daytime fireball detection is challenging. — [arXiv 1909.11883](https://www.arxiv.org/pdf/1909.11883)
- OmniSky designed for day and night operation (no daytime results given). — [Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)
- BOCOSUR (Uruguay, 2026 preprint): 20 all-sky stations with ZWO ASI178MM. — [arXiv 2605.08917](https://arxiv.org/html/2605.08917v1)
- Neuromorphic: Stack-CNN event-stream detection (SpaceOps 2025) adapts an algorithm originally from meteor detection; a neuromorphic astronomy perspective mentions meteor imaging and high dynamic range. — [arXiv 2506.16436](https://arxiv.org/html/2506.16436v1); [arXiv 2503.15883](https://arxiv.org/html/2503.15883v1)
- Distance-independent refraction correction for fireball trajectories (2026) is relevant for low-elevation fields. — [arXiv 2601.15805](https://arxiv.org/html/2601.15805v2) (not read)

### Gaps
- No primary results found on SWIR/NIR meteor cameras, polarisation sensors, light-field or single-station stereo, or high-frame-rate fragmentation imaging beyond CAMO. Daytime detection thresholds not quantified in any retrieved source.
