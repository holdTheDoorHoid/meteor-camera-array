# Remaining networks and observing techniques: gap-filling pass (late 2026)

Reading-depth key, used on every finding:
- **[FULL]**: I read the paper or page text. This includes extracted PDF text and fetches summarised by the tool from the full HTML.
- **[ABS]**: I read only the abstract or a landing page.
- **[SNIP]**: search-engine snippet only. Treat these as leads, not verified facts.

Date of this pass: 2026-11-26.

## 1. PRIORITY: Multi-camera station layouts in the literature

### Takeaway
Most multi-camera stations tile the sky above about 30° elevation with medium-field cameras:
- **CAMS:** 20 Watec cameras of about 21° x 27° each per station, at about 2.8′/px.
- **Western/DRDC Luciole (2024):** 8 STARVIS 2 cameras at 57° x 30° with 8 mm lenses, plus a 6-camera 25 mm "fence".
- **CAMS today:** two ZWO ASI678MM 4K cameras (about 97° x 51° each) are said to replace a 16-camera Watec station.

All-sky intensified systems trade resolution for coverage. AMOS runs 1600x1200 px at 20 fps and reaches +4 for meteors. Faint-meteor work uses EMCCDs: Nüvü HNü 1024 cameras with 50 mm f/1.2 lenses over about 15° fields reach stars to +10.5 and meteors to about +7. CAMO's mirror tracker reaches about 1″ effective resolution at 100 fps.

### Cited Findings

**CAMS (original California design and current hardware)**
- CAMS overview paper: Jenniskens et al. 2011, Icarus 216, 40–61. I could not open the full text; the ADS page returned an empty JS shell. Secondary [SNIP]: "60 identical narrow-angle field-of-view cameras at three locations in California", detecting mostly +4 to −2 meteors. — [Seti CAMS / ResearchGate listing](https://www.researchgate.net/publication/229309499_CAMS_Cameras_for_Allsky_Meteor_Surveillance_to_establish_minor_meteor_showers)
- A 2025 arXiv paper describes the three original stations (Fremont Peak, Lick, Mountain View): "sixty video cameras in total, all above 31° elevation … narrow-angle field-of-view of 30°" [SNIP]. — [arXiv 2503.16157](https://arxiv.org/pdf/2503.16157)
- Gural's IMC 2010 CAMS trade-study talk lists a "12mm (21.0° x 27.4°) f/1.2" configuration with a pixel scale of 2.8 arcmin/pixel and Watec Wat-902H2 Ultimate cameras [SNIP; the PDF now returns 404]. — [imo.net IMC2010 Gural.pdf](https://www.imo.net/imcs/imc2010/talks/Gural.pdf)
- Inference from the above: 20 cameras of about 21 x 27° (about 575 deg² each) give about 11,500 deg² with overlap. The hemisphere above 30° elevation is about 10,300 deg². That fits the 20-cameras-per-station design and implies roughly 10% overlap. This is my arithmetic, not a published statement.
- CAMS BeNeLux station hardware [FULL]:
  - Camera: Watec 902H Ultimate 1/2″ PAL with a Pentax 12 mm f/1.2 lens wide open.
  - Settings: shutter setting 8, AGC LO, gamma off, BLC set to the full chip; EzCap frame grabber.
  - Stations run 3–8 cameras each, for example Oostkapelle with 8 and Ooltgensplaat with 8.
  - The page gives no FOV, limiting magnitude or pointing.
  — [eMeteorNews CAMS camera guide](https://www.emeteornews.net/cams/6-cams-camera/)
- Current CAMS hardware [FULL, cams.seti.org news through 9 Oct 2026]:
  - Upgrades: CAMS California and UACN moved to Watec 902H2 Ultimate in 2021, which "doubled UACN's yield".
  - RMS feed: Gural modified Coincidence in 2021 to accept GMN/RMS cameras with ≥3.6 mm lenses. LO-CAMS stations had 6 RMS cameras each (2021), and CAMS New Zealand had over 100 RMS cameras by 2024.
  - New camera: ZWO ASI678MM (STARVIS 2, 3840x2160 at 30 fps) with 4–5 mm f/1.0 lenses covers about 97° x 51° per camera. "Two of these with a mini-PC can replace a 16-camera Watec station."
  - Calibration: reference stars to V +6.5, with 500–800 stars per calibration.
  - ZCAMS: 2 cameras per station in Arkansas, fully automated in 2026, and one added at Mountain View on 1 Oct 2026.
  - Orbit totals by year: about 360k (2019), 418k (2020), 470k (2021), 510k (2022), 490k (2023), 570k (2024), 520k (2025). The top networks in 2025 were New Zealand (159,894), BeNeLux (102,836) and Arizona (62,653).
  — [cams.seti.org](https://cams.seti.org/)
- Lowell (LO-CAMS) at Meteoroids 2025 [ABS]: "nearly 100 cameras at 8 sites in Arizona", about 100,000 orbits per year, about 300 clear nights per year (Moskovitz #52). — [Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html)
- CAMS total of more than 2.7 million orbits (Jenniskens #41, Meteoroids 2025) [ABS]. — [Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html)

**Luciole: a published single-site "fly's-eye" battery built from GMN-type STARVIS 2 cameras (directly relevant template)**
- Source: Vida, Mazur, Brown, Metchev, Clark, Do, Zhang (Western) and Scott (DRDC), AMOS Conference 2024 poster paper, "Project Luciole" [FULL, PDF text extracted].
- Layout: 14 cameras "cover the entire sky above 30 degrees elevation from a single site in a fly's eye configuration".
  - Dome: 8 wide-field cameras, each with an 8 mm lens, 57° x 30° field and 1.6′/px. Astrometric accuracy 13″, stellar limit +8 (SNR 3, dark sky).
  - Fence: 6 narrow-field cameras with 25 mm lenses, 17° x 10° and 0.5′/px. Astrometric accuracy 5″, stellar limit +10.5. The 25 mm lenses have custom remote focusers.
  - The wide-field cameras sit in the centre of the battery and the narrow-field ones at the edges.
- Sensors and video: commercial low-light security cameras with Sony STARVIS 2 sensors, 1920x1080 at 25 fps. Gamma is set to 0.45 to stretch the 8-bit dynamic range.
- Photometry: photometric fit ±0.15 mag. Vignetting is modelled as cos⁴ and the corners are about 1.5 mag less sensitive.
- Timing: GPS plus chrony gives a maximum computer-clock deviation of about 20 µs over 3 days, mostly under 1 µs. Frames are timestamped on arrival at the buffer, not at the sensor.
- Purpose: designed for LEO satellites. It also runs GMN software for meteor flux, and the narrow-field cameras are meant to track faint meteors.
- Source: [AMOS 2024 Vida et al. Luciole](https://amostech.com/TechnicalPapers/2024/Poster/Vida.pdf)

**AMOS (Comenius University, Slovakia)**
- Current page [FULL, modified 25 Nov 2025]:
  - Optics and sensor: fisheye lens, image intensifier, projection lens and digital video camera. 1600x1200 px at 20 fps over 180° x 140°.
  - Limits: +5.5 for stars and +4 for meteors.
  - Housing: 30 kg, 30–70 W at 24 V, wind-tested to 190 km/h. It includes temperature, humidity and sky-illumination sensors.
  - AMOS-Spec: grating spectrograph with a 140° circular field, 350–900 nm, 2.4 nm/px.
  - Sites listed: 4 in Slovakia (Modra since 2007), 2 in the Canary Islands (La Palma, Tenerife) and 2 in Chile.
  — [Comenius University AMOS](https://fmph.uniba.sk/en/microsites/daa/division-of-astronomy-and-astrophysics/research/amos)
- Older AMOS generation [SNIP]:
  - 180° x 140° at 8.4′/px and 15 fps, astrometric precision 0.03–0.05°.
  - Parts: Sigma 15 mm f/2.8 fisheye, Photonis XX1332 intensifier, DMK41AU02 camera.
  - Another paper names a 30 mm f/3.5 fisheye with a Mullard XX1332 intensifier.
  — [IMC 2014 Tóth](https://www.imo.net/imcs/imc2014/2014-17-toth-final.pdf); [IMC 2012 Zigo](https://www.imo.net/imcs/imc2012/sites/default/files/zigo-1-2012preview.pdf); [arXiv 1704.06482](https://arxiv.org/pdf/1704.06482)
- Status at Meteoroids 2025 (Tóth #65) [ABS]: "17 all-sky and 17 spectral stations", sensitivity to about +4 mag, mostly −3 to +2. Vörös #67 says AMOS operates in six countries. Hawaii hosts AMOS units. — [Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html); [UH news](https://hawaii.edu/news/?p=108020)

**Spain: SPMN and SMART (Madiedo, Trigo-Rodríguez)**
- SMART spectrographs [SNIP from several papers]:
  - Slitless; Watec 902H2 and 902H2 Ultimate cameras with 500 or 1000 lines/mm holographic transmission gratings on the objective.
  - Operating since 2006. 1000 lines/mm slow-scan CCD units have run since 2011–2012 at Sevilla and Cerro Negro.
  - Reported "55 spectrographs … at 10 different locations in Spain" (2017 PSS paper).
  - Spectra come from meteors brighter than about −4/−5 mag. Software: MetControl and CHIMET.
  — [Madiedo 2014 EPS](https://link.springer.com/doi/10.1186/1880-5981-66-70); [EPSC2014-370](https://meetingorganizer.copernicus.org/EPSC2014/EPSC2014-370.pdf); [JAXA 2013 poster](https://curation.isas.jaxa.jp/symposium/abstract/2013/POSTER-P209_Madiedo.pdf)
- SPMN daylight operation [SNIP]: high-sensitivity CCD cameras with auto-iris lenses run shortly before sunset and after sunrise, about 1–2 h depending on orientation, at limiting magnitude about +3/+4. Ebre Observatory recorded a daylight bolide in February 2015. — [Univ. Huelva repository](https://ariasmontano.uhu.es/bitstreams/91923603-80cf-4b63-8412-a13c3e546ebf/download); [Ramon Llull Univ. record](https://merit.url.edu/en/publications/detection-of-nocturnal-and-daylight-bolides-from-ebre-observatory-4/)

**Western University systems**
- Southern Ontario all-sky (ASGARD) network, Weryk et al. 2008 [ABS/SNIP]:
  - 5 cameras with 2 planned; the field reaches down to about 30° elevation at about 0.25°/px.
  - Stellar sensitivity about +1; meteor limit about −2 with the detection algorithm.
  - Trajectory precision about 300 m, no worse than 1 km. Its role is to trigger the multi-instrument SOMN.
  — [Weryk et al. 2008 EMP](https://www.doi.org/10.1007/S11038-007-9183-1); [ASGARD page](https://aquarid.physics.uwo.ca/research/allsky/asgard.html)
- EMCCD pairs (Nüvü HNü 1024) [SNIP across several papers]:
  - Optics and rate: 50 mm f/1.2 Nikkor lenses, about 15x15° fields, 32 fps.
  - Limits: single-frame stellar limit +10.5 (Gural et al. matched-filter paper). Meteor limit quoted variously as +7.0, +7.5, +8 to +9 depending on angular velocity, or +6 peak / +8 per-point.
  - Meteoroids 2025 (Vovk #68) [ABS]: EMCCD limit about +7, about 50 m/px at 100 km, 32 fps.
  — [Gural et al., arXiv 2112.15507](https://arxiv.org/pdf/2112.15507); [arXiv 2007.04200](https://arxiv.org/pdf/2007.04200); [Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html)
- CAMO mirror tracking (Vida et al. 2021, arXiv 2009.01372) [SNIP/ABS]:
  - Mirror tracking gives "an effective angular resolution of 1 arc second and a temporal resolution of 100 frames per second".
  - Fields: 34°x34° wide-field guide camera; about 1.5° narrow field through an 80 mm telescope.
  - Data: more than 20,000 two-station meteors at metre-level spatial and 10 ms resolution, with about 6 m/px at 100 km (Vovk #68).
  - Fragmentation: one shallow (~8°) 4 s meteor showed 12 fragments in the narrow-field video and was used to constrain compressive strength. "the main limitation on the precision of CAMO metric measurements is the extended meteor morphology".
  - CAMO-S (2020): a coupled tracking spectrograph, with a 150 lp/mm grating and EMCCD giving about 1 nm/px.
  — [arXiv 2009.01372](https://arxiv.org/abs/2009.01372v1); [CAMO-S arXiv 2410.17346](https://arxiv.org/html/2410.17346v1)

**Other networks**
- SonotaCo (Japan) [SNIP]: more than 100 video cameras at 25 sites run by amateurs, using UFOCapture. The shower catalogue is SonotaCo 2009, WGN 37:55–62, and about 39,000 orbits were cited in 2009. — [APOD 2009-05-11](https://apod.nasa.gov/rjn/apod/ap090511.html); [CBET 1771](https://tamkin3.eps.harvard.edu/cbet/001700/CBET001771.txt)
- Japanese student spectrograph (JpGU 2026, O12-P85) [ABS]:
  - Hardware: IMX462 camera plus diffraction grating on a Raspberry Pi 5.
  - Results: spectra of 18 meteors (Mg/Na/Fe ratios; one Geminid at about 3103 K) and light curves of more than 1,200 meteors.
  — [JpGU 2026 O12-P85](https://pub.confit.atlas.jp/en/event/jpgu2026/presentation/O12-P85)
- Polish Fireball Network [SNIP]:
  - Size over time: 24 stations with 46 CCTV cameras and 3 DSLRs (2012); 27 stations with 56 video and 3 photo cameras (2014); 36 stations with 57 analogue video and 7 digital cameras (2016).
  - Cameras: mainly Tayama C3102 (about 768x288 real resolution, "PFN 1.0"), plus Mintron 12V6, Watec 902H and Imaging Source DMK digital units.
  - A 2014 plan called for 10–12 megapixel two-camera stations and 6–8 spectral stations.
  - No 2024–2026 status was found.
  — [EPSC2014-732](https://meetingorganizer.copernicus.org/EPSC2014/EPSC2014-732.pdf); [EPSC2012-497](https://meetingorganizer.copernicus.org/EPSC2012/EPSC2012-497.pdf); [IMC2015 Wiśniewski](https://www.imo.net/imcs/imc2015/2015-51-wisniewski-final.pdf)
- Finnish Fireball Network (Ursa) [SNIP]:
  - Coordinated by Ursa with station owners. The Taivaanvahti database held about 20,000 fireball reports by May 2025, most without video.
  - Annama (2014) was imaged from Kuusamo, Mikkeli and Muhos and recovered a few hundred metres from the prediction.
  - The network co-recorded the 2020 Swedish iron fall.
  - No camera hardware specs were found.
  — [ADS 2014pim4.conf..162G](https://ui.adsabs.harvard.edu/abs/2014pim4.conf..162G/abstract); [arXiv 2602.15440](https://arxiv.org/pdf/2602.15440)
- MORP 2.0 (Alberta and Saskatchewan) [SNIP/ABS]:
  - Launched in 2018 on DFN hardware with Australian Research Council support. Each observatory has "two cameras – one for taking video and another for taking still photos".
  - Listed as a GFO partner in 2020.
  - The original MORP ran 1971–1985 with 60 cameras at 12 stations.
  - No 2024–2026 status was found.
  — [UAlberta 2018](https://www.ualberta.ca/en/folio/2018/11/new-fireball-network-to-help-find-meteorites-more-quickly.html); [GFO arXiv 2004.01069](https://arxiv.org/pdf/2004.01069)
- Hungary three-system comparison (Deme et al. 2024, WGN) [FULL]:
  - MetRec analogue cameras: about 80° x 56° fields, limiting magnitude 4.0–4.5, sporadic hourly rates 26–32.
  - KoMON DSLR system: triggered by a video camera; an LCD shutter encodes a de Bruijn sequence; it catches only meteors brighter than about 0 mag.
  - AllSky7: about +4 mag. AllSky7 counts declined over time for software reasons, and the authors judged them "less suitable for statistics at present".
  — [arXiv 2402.09578](https://arxiv.org/html/2402.09578v1)
- DFN and GFO at Meteoroids 2025 (Sansom #58) [ABS]: more than 2,000 fireballs, 8 meteorites recovered in Australia and 17 across the GFO. Oman: 6 DFN cameras cover about 200,000 km² with 2 falls recovered (#73). UKFAll has about 40 sites (#23). — [Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html)

### Inferences
- Two published single-site battery templates exist: CAMS (20 x 21°x27°) and Luciole (8 x 57°x30° plus 6 x 17°x10°). The CAMS ZWO-4K note suggests 4K STARVIS 2 sensors now let 2–4 cameras do the work of 16–20 analogue ones at similar pixel scale. At about 97°x51° over 3840 px, the scale is about 1.5′/px, which is better than CAMS's 2.8′/px.
- All three newer designs (Luciole, ZCAMS, GMN) cut coverage at about 30° elevation, the same as CAMS and ASGARD.

### Gaps
- Jenniskens 2011 Icarus full text was not read, so the exact elevation rings, the per-ring azimuth layout, the official limiting magnitude and the overlap percentage are unverified. The "21.0° x 27.4°, 2.8′/px" figures are from a snippet of a now-404 talk.
- No general published "hemisphere tiling" optimisation (number of cameras versus FOV versus overlap) was found beyond these layouts. OmniSky (ESA NEOSST1 paper 398) exists, and earlier notes cover it.
- SPMN current station and camera counts, SonotaCo's current hardware, the Finnish network's camera models, and MORP 2.0's current status: not found.

## 2. PRIORITY: Field of view and collection area versus meteor count

### Takeaway
The GMN flux methodology (Vida et al. 2022, MNRAS) gives the working equations. Meteor limiting magnitude (Blaauw et al. 2016) gets brighter with plate scale F in px/deg as 2.5 log10(F) for a given angular speed, while stellar depth improves with aperture. Collection area is the FOV projected at about 100 km, corrected for sensitivity, range, angular velocity and radiant elevation. Counts then scale as roughly A_eff × r^(Mm). No source found gives a closed-form "best focal length" for counts or for orbits. The IMO states that raw hourly counts are often nearly independent of focal length.

### Cited Findings
- GMN standard camera (Vida et al. 2022) [FULL, PDF text]:
  - Hardware: "a Sony IMX291 CMOS sensor is paired with a 3.6 mm f/0.95 lens to provide a field of view of 88° × 48° and a stellar limiting magnitude of +6.0 ± 0.5M at 25 frames per second".
  - Accuracy: about 1′ astrometry and ±0.2 mag photometry. Pointing drifts up to 10′ per night from thermal expansion of the bracket.
  — [Vida et al. 2022 arXiv 2206.11365](https://arxiv.org/pdf/2206.11365)
- Same paper [FULL]:
  - Stellar limiting magnitude: an empirical relation Ms = 0.83 p0 − 2.59 (±0.25 mag), fitted across GMN lenses from all-sky to narrow field. The RMS star detector is 1.2 mag brighter than this.
  - Meteor limiting magnitude follows Blaauw et al. (2016): Mm = Ms − 5 log10(r_mid/100) − 2.5 log10( v0 F sinθ / (FPS · r_mid · FWHM) ), with F the plate scale in px/deg.
  - Effective area: Ae = Σ w(h) A(x,y,h) c_sensitivity c_range c_ε c_θ. Partial-trail correction is ignored because GMN fields are large; "for narrower field of view this correction may need to be added (Blaauw et al. 2016)".
  - Mass and magnitude: 2.25 log10(m_lim) = −8.75 log10(v0) − M_lim + 11.59. Fluxes are normalised to +6.5 using the population index.
  — [arXiv 2206.11365](https://arxiv.org/pdf/2206.11365)
- Molau's IMO Video Network method [SNIP]: per-frame limiting magnitude; each pixel's solid angle is corrected for limiting magnitude and multiplied by time, then summed into km²·h normalised to LM 6.5 with population index r (2.5 in 2010, 3.0 in 2012, later per minute). Worked example: AVIS2, a 50 mm f/1.4 intensified lens, covers about 1,800 deg² (6,100 km²) with an effective area of about 6,048 km²·h, falling to 4,400 km² after distance and extinction corrections. — [Molau IMC2010](https://www.imo.net/imcs/imc2010/talks/Molau.pdf); [Molau 2010 WGN](https://adsabs.harvard.edu/pdf/2010JIMO...38..167M); [IMC2014 Molau](https://www.imo.net/imcs/imc2014/2014-28-molau-final.pdf)
- IMO guidance [SNIP]: "the plain number of meteors recorded per hour is often independent from the focal length, only the percentage of sporadic meteors is increasing with the limiting magnitude". Longer lenses give more partial trails. — [IMO video observation page](https://www.imo.net/observations/methods/video-observation/observation/)
- SPA guidance [SNIP]:
  - Lenses: typical 3.8–12 mm (80°–20° FOV). f/1.0 versus f/1.6 at the same focal length is about 1 mag deeper and can mean "20 meteors per night" versus "50–60".
  - Astrometry: for GMN a 16 mm lens is about 4x more precise than 3.6 mm but covers about 5% of its field.
  — [SPA video meteor page](https://www.popastro.com/meteor/observing-meteors-with-a-video-camera/)
- A forum summary of a lens-selection reference says detection efficiency scales with aperture² × sky area and falls with focal length to a power between about 1 and 2 [SNIP, secondary, weak]. — [DPReview thread](https://www.dpreview.com/forums/threads/some-references-for-selecting-lenses-for-meteor-imaging.3770822/)
- The Chinese M3 system chose a 6.5 mm f/1.4 lens because longer lenses gain depth and astrometry but let bright fireballs leave the frame and saturate [SNIP]. — [arXiv 2409.19503](https://arxiv.org/pdf/2409.19503)
- Hawkes (1993) gives a limiting-magnitude formula in terms of FOV and resolution, cited in a Leonid video-techniques paper [SNIP; the formula itself was not extracted]. — [Cambridge Core, Leonid video techniques](https://core-prod.cambridgecore.org/core/services/aop-cambridge-core/content/view/576610983A624252C1EC3938D5137B86/S1539299600019493a.pdf/video-techniques-for-observation-of-the-leonid-storms.pdf)

### Inferences
- From the Blaauw/Vida equation, doubling focal length at a fixed sensor doubles F. That costs 0.75 mag of meteor limiting magnitude through angular-velocity smearing (2.5 log10 2), against a stellar-depth gain only if aperture grows (same f-number means aperture doubles, so about +1.5 mag on stars). The net gain is about +0.75 mag deeper for meteors.
- Area falls about 4x. With r ≈ 2.5–3, a 0.75 mag gain multiplies counts by about 2.0–2.3, so doubling focal length roughly halves counts. That matches the IMO's "roughly independent" statement only loosely; it is a first-order estimate that ignores range and partial trails.
- For useful orbits, the binding constraint is the multi-station overlap volume. Wider lenses maximise overlap with fixed station spacing; narrower lenses improve astrometry roughly in proportion to F.

### Gaps
- The Koschack & Rendtel 1990 (WGN 18) equations, Blaauw et al. 2016 itself, Campbell-Brown & Braid, and any Gural "MeteorSim"/CAMS lens trade-study numbers (count versus focal length curves) were not retrieved. The Gural IMC2010 PDF is 404.
- No source states which focal length maximises orbits per station pair.

## 3. PRIORITY: Daytime and twilight fireball detection

### Takeaway
No network has published a routine daytime optical fireball detection rate or limiting magnitude. Here is what exists:
- FRIPON/FreeTure: designed "day and night" with short-exposure GigE, but daytime detection is described as "somewhat challenging".
- SPMN: cameras run about 1–2 h into twilight, reaching about +3/+4.
- EN (Ondřejov): video cameras that run "also during the daylight", plus radiometers.
- Giancono et al. 2026: lists daytime evaluation as future work for the 500 fps adaptive-gain camera.

Most daytime falls are reconstructed from casual dashcam and security video, calibrated afterwards with on-site star or landmark images.

### Cited Findings
- FreeTure requirements included "continuous real time meteor detection, day and night". FRIPON uses "digital Gige camera allowing short exposure time for day time observations"; multi-camera coincidence confirms events [SNIP]. — [IMC2014 Audureau](https://www.imo.net/imcs/imc2014/2014-34-audureau-final.pdf); [ESA Colas talk](https://www.cosmos.esa.int/documents/653713/1000954/07_ORAL_Colas.pdf/8fb5478e-f5d5-48f9-94f8-5217671086b7)
- DFN paper: FRIPON runs day and night, but fireball detection on daytime frames "appears somewhat challenging" [SNIP]. — [arXiv 1808.09195](https://arxiv.org/pdf/1808.09195)
- Ondřejov, 29 Jan 2021 (−16 mag, 07:04 CET, dawn and clouds) [FULL page]:
  - "none of our cameras, including video cameras that are in operation also during the daylight" captured it, because of weather.
  - Radiometers at Šindelová and Přimda gave the light curve.
  - The trajectory came from 7 Czech security cameras and from Polish and German dashcam, security and weather cameras calibrated on stars.
  — [ASU CAS news](https://www.asu.cas.cz/en/departments/interplanetary-matter-department/atmospheric-trajectory-of-bright-fireball-from-the-morning-of-29-january-2021)
- EN radiometers detect fireballs brighter than about −5 on moonless nights [SNIP]. — [arXiv 2209.11186](https://arxiv.org/pdf/2209.11186)
- Giancono et al. 2026 lists "evaluation for daytime fireball detection" as future work [FULL]. — [arXiv 2602.19447](https://arxiv.org/html/2602.19447v1)
- Blue-sky background: measured 3.9 ± 0.1 mag/arcsec² in V and 3.4 in Sloan g, with r/i/z fainter at 4.5–5.6. That supports red/NIR filtering for daytime. Brightness depends mainly on angular distance from the Sun [SNIP]. — [arXiv 1809.05546](https://arxiv.org/pdf/1809.05546)
- NIR: a 2023 Brazilian superbolide was recorded at night by an all-sky camera with a 715–930 nm filter. SWIR has extended lunar-impact-flash work into daytime [SNIP]. — [Frontiers 2025](https://www.frontiersin.org/journals/astronomy-and-space-sciences/articles/10.3389/fspas.2025.1689801/full); [arXiv 2308.00510](https://arxiv.org/pdf/2308.00510)
- Satellite complement: the GOES GLM detects bolides day and night against cloud. A 2026 daily public pipeline is "Finding Fireballs in Lightning" (Smith et al., ESS 2026; Meteoroids 2025 #63) [ABS]. — [Smith 2026 ESS](https://agupubs.onlinelibrary.wiley.com/doi/10.1029/2025EA004896); [Jenniskens 2018 MAPS](https://onlinelibrary.wiley.com/doi/full/10.1111/maps.13137)
- Calibrating casual footage [SNIP]:
  - Novo Mesto (2020, daylight): 2 static security cameras and 4 moving dashcams. Vida's radial-distortion method plus SkyFit calibration on houses and lampposts; locals' photos with stars fixed camera positions.
  - Photometry: the team bought the same dashcam model and calibrated it against a known light source.
  - Maribo and Flensburg: on-site stellar calibration images of security cameras (Borovička 2014 method).
  — [EarthSky](https://earthsky.org/space/daylight-fireball-tracked-earth/); [arXiv 1902.01112](https://arxiv.org/pdf/1902.01112)
- Alaska, 24 Apr 2025 daytime fireball (Scamfer, Silber, Fries, Vida, Šegon, Jenniskens et al., JGR Planets; arXiv 2603.22630) [ABS]:
  - Data: an optical trajectory from video, 37 seismic stations, 16 infrasound sensors plus 4 arrays, and a Doppler-radar terminal point.
  - Results: 25.3 km/s, 19° entry, about 38 t TNT, about 0.7 m, likely L chondrite.
  - From a snippet: a dashcam was calibrated with images from a tripod 1.2 m high in a left-turn lane; a school camera could not be calibrated.
  — [arXiv 2603.22630](https://arxiv.org/abs/2603.22630)

### Inferences
- A practical daytime mode probably needs three things: very short exposures (the 500 fps camera's 20 µs minimum), a red or NIR long-pass filter to drop the 3.4–3.9 mag/arcsec² blue background by about 1–2 mag, and multi-station coincidence. Expected sensitivity is only for very bright events (≤ −10?). This is unverified; no published number exists.

### Gaps
- No published daylight limiting fireball magnitude for any ground optical system.
- No DFN or Western or NASA daytime trial results were found. FreeTure daytime statistics were not found.

## 4. PRIORITY: Saturation and high dynamic range

### Takeaway
Giancono et al. (PASA 2026) is the key paper. A global-shutter Sony IMX426 camera at about 470–500 fps uses "Detection Localised Auto-brightness Control" (DLAC) to adjust gain and exposure on the fireball's own peak pixel. That adds about 8.5 mag of dynamic range, for about 13.9 mag total, apparent −3 to −17. A −15 absolute fireball was recorded with only 4 saturated points.

Older practice corrects saturation with these methods:
- lab-calibrated saturation curves (Kikwaya et al. 2010)
- planet and Moon calibration curves (AMOS)
- unsaturated lens reflections (Winchcombe)
- matching to radiometers (EN, Žďár)
- PSF fitting

### Cited Findings
- Giancono, Devillepoix, Howie, Vida, Rollinson, "Photometry of Fireballs using High Frame Rate Cameras", arXiv 2602.19447 (23 Feb 2026), PASA, doi 10.1017/pasa.2026.10162 [FULL via HTML]:
  - **Camera:** Allied Vision Alvium 1800 U-052 (USB3). Sony IMX426 global shutter, Type 1/1.7, 9 µm pixels, 816x624, 73% QE at 529 nm, 8/10/12-bit.
  - **Prototype 1 (Perenjori, WA):** Fujinon FE185C046HA 1.4 mm fisheye (>180°, about 22′/px). 470 fps, 1925.475 µs exposure (90.5% duty cycle), solar and battery powered.
  - **Prototype 2 (Forrest, Nullarbor):** Commonlands CIL293 1.3 mm stereographic fisheye, IP-rated, ROI crop for a fixed 500 fps. Gain 1–30 dB, exposure 20–1800 µs.
  - **Compute:** under 10% of one core of an i7-12700K. Timing by NTP; GNSS is planned.
  - **Cost:** only "relatively affordable"; no figure is given.
  - **DLAC:**
    1. Background is built from summed masked frames, then normalised differencing and sigma thresholding with contours.
    2. When triggered, it runs every 250 ms, finds the maximum pixel in the fireball contour and sets new gain and exposure toward a target.
    3. It lowers gain before exposure when dimming, and raises exposure before gain when brightening.
    4. Duty cycle falls from more than 90% to about 1%.
  - **Dynamic range:** full well 3,162 e⁻ at 30 dB and read noise about 21.8 e⁻ give an intrinsic about 5.4 mag. DLAC adds 8.51 mag, for about 13.91 mag in total.
  - **Validation:**
    - Moon at 1800 µs/0 dB measured −11.23 against JPL −11.195 (Δ0.035 mag).
    - 6 May 2024 fireball (peak about −8 absolute): agreement within ±0.5 mag of an IMX249 30 fps camera, FRIPON (ICX445) and GMN cameras in unsaturated parts.
  - **DN250711_02 (11 Jul 2025):**
    - Gain and exposure stepped from 30 dB/1800 µs to 1 dB/750 µs; only 4 saturated points; peak about −15 absolute.
    - Model fit: 80 kg, 15.91 km/s, fragmentation starting at 0.82 MPa, dust release at 30.7 km at about 2.08 MPa, surviving main mass 1.54 kg.
  - **Limits:** DLAC lags abrupt flares. The model runs at 50 Hz, so the 500 Hz data were averaged. Only 2 events were analysed.
  - **Role:** a core component of the GFO next-generation hybrid with a high-resolution astrometric camera.
  — [arXiv 2602.19447](https://arxiv.org/html/2602.19447v1)
- Same group at IMC 2024: "RadCam, a high-frame-rate fireball camera" (Giancono, Devillepoix, Howie). At Meteoroids 2025 (#31): a "Real-time All-Sky Fireball Camera Array Prototype for the DFN" with GNSS sync, sub-arcminute astrometry, 450 Hz photometry and sub-ms timing [SNIP/ABS]. — [IMO IMC2024 report](https://www.imo.net/international-meteor-conference-2024-report/); [Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html)
- Saturation corrections in practice [SNIP]:
  - 2022 WJ1: lab saturation curve following Kikwaya et al. 2010. Only the first 3 s and the last 1 s of 16 s were unsaturated; errors up to ±1 mag brighter than −9.
  - AMOS: a calibration curve for saturated pixels from planets and the Moon.
  - Winchcombe: an unsaturated lens reflection scaled to SCAMP.
  - Žďár: slope change in the signal-versus-magnitude curve to match radiometers.
  - Arpu Kuilpu: PSF photometry "mitigates the saturation issue to some extent".
  — [arXiv 2411.14595](https://arxiv.org/pdf/2411.14595); [arXiv 2212.06812](https://arxiv.org/pdf/2212.06812); [arXiv 2303.12126](https://arxiv.org/pdf/2303.12126); [arXiv 1912.11784](https://arxiv.org/pdf/1912.11784); [arXiv 2202.07185](https://arxiv.org/pdf/2202.07185)
- 20 May 2023 Australian bolide: "ground cameras saturated" (Silber #62) [ABS]. — [Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html)
- Hungary KoMON: a DSLR exists to catch bright, slow meteors that video saturates on [FULL]. — [arXiv 2402.09578](https://arxiv.org/html/2402.09578v1)

### Inferences
- An IMX426 USB3 machine-vision camera plus a fisheye is now a published, validated HDR fireball photometer. It is the most direct answer to "dedicated bright-event camera" in a multi-camera station.
- Luciole's gamma 0.45 trick is a cheap partial HDR for 8-bit STARVIS cameras.

### Gaps
- No published meteor work on STARVIS 2 dual-gain or "Clear HDR" modes, ND-filtered secondary cameras, or Anghel PSF-wing photometry was found.
- Devillepoix DSLR saturation work was not retrieved.
- The Giancono camera cost is not stated.

## 5. Event-based (neuromorphic) cameras

### Takeaway
Event cameras have been characterised for satellite and SSA tracking: Gen-3 sensors reach about +9.8 on small telescopes when sidereally tracking, losing about 1.5 mag at faster scan rates. A first meteor test was presented at Meteoroids 2025 (Vaubaillon), but no published sensitivity exists. The Prophesee EVK4 HD (IMX636) costs about €5,000 (€4,000 academic), so these sensors do not fit a low-cost station in 2026.

### Cited Findings
- Ralph, Marcireau, Afshar, Tothill, van Schaik, Cohen (2022): the limiting magnitude of third-generation event-based cameras is about 9.8 with small telescopes (model 9.6). It drops about 1.5 mag as scan rate rises from 0.01 to 0.1 °/s [SNIP/ABS]. — [arXiv 2211.09939](https://arxiv.org/pdf/2211.09939)
- Astrosite (Western Sydney University ICNS) is a mobile SSA module using EVK4-HD data. A 2024 noise-filtering paper says event-camera limiting magnitude "remains an open research question" [SNIP]. — [WSU Astrosite](https://westernsydney.edu.au/icns/astrosite); [arXiv 2411.11233](https://arxiv.org/html/2411.11233v1)
- Meteoroids 2025 #66, Vaubaillon et al., "Use of event-based camera for meteor science" [ABS]: first tests of event cameras for meteors, with a potentially "high signal rate (up to 10 kHz in theory)" and spatial resolution similar to regular cameras. No sensitivity results were in the abstract. — [Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html)
- A 2025 lunar event-camera paper reports a serendipitous possible meteor near the Moon's limb [SNIP]. — [arXiv 2503.15883](https://arxiv.org/html/2503.15883v1)
- Prophesee EVK4 HD: €5,000 list, €4,000 academic offer [SNIP from the vendor shop]. — [Prophesee shop](https://www.shop.prophesee.ai/products/metavision%C2%AE-evaluation-kit-4); [Prophesee academic offer](https://www.prophesee.ai/?p=95740)
- The 2026 review of event vision in space (Capogrosso, Bonazzi, Magno, arXiv 2606.01280) does not mention meteors [ABS]. — [arXiv 2606.01280](https://arxiv.org/abs/2606.01280)

### Gaps
- No published meteor limiting magnitude for event cameras. No IMX646 (Gen-4 VGA) meteor test. No bare-sensor module price for IMX636 or IMX646 was found.

## 6. Newer sensor tests (STARVIS 2, global shutter, sCMOS)

### Takeaway
There are still no peer-reviewed meteor characterisations of the IMX585, IMX678 or IMX662. The practical evidence comes from Luciole (STARVIS 2 security cameras, stellar +8 at 57°x30°, +10.5 at 17°x10°), CAMS's ZWO ASI678MM 4K adoption, the IMX426 global-shutter fireball camera, the M3 system's IMX174, and an IMX291 characterisation talk at IMC 2024.

### Cited Findings
- Luciole STARVIS 2 figures (section 1) [FULL]. — [AMOS 2024 Vida et al.](https://amostech.com/TechnicalPapers/2024/Poster/Vida.pdf)
- CAMS ASI678MM 4K (section 1) [FULL]. — [cams.seti.org](https://cams.seti.org/)
- IMX426 (section 4) and the IMX249 30 fps comparison camera [FULL]. — [arXiv 2602.19447](https://arxiv.org/html/2602.19447v1)
- The M3 system tested a QHY174 (IMX174, global shutter) during the 2021 Geminids [SNIP]. — [arXiv 2409.19503](https://arxiv.org/pdf/2409.19503); [M3 II arXiv 2410.08103](https://arxiv.org/html/2410.08103v1)
- IMC 2024 programme items [SNIP from the programme listing]: "IMX291 camera characterization" (Koschny, Gruber, Frühauf); "preparing AllSky7 for photometry" (Frühauf, Koschny); RadCam (Giancono et al.). — [IMO IMC2024 page](https://www.imo.net/conference-imc/past-conferences/kutna-hora-czech-republic-19-22-september-2024/)
- CEMeNt upgraded to "FHD" CMOS cameras in July 2024 [SNIP]. — [MeteorNews CEMeNt](https://meteornews.net/news/perseids-2024-installation-of-fhd-meteor-cameras-in-the-cement-network/)
- GMN Australia: Raspberry Pi plus IMX291 under $500 per camera, 120 cameras nationally (Poulton #114) [ABS]. Tajik and Russian GMN systems use IMX307 with 4 mm lenses at 87°x45° (#42) [ABS]. — [Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html)
- Caution: one secondary source calls the IMX462 "STARVIS 2". Sony classes the IMX462 as first-generation STARVIS, so that claim is likely wrong [SNIP]. — [openastrodocs](https://openastrodocs.pages.dev/NewOpenAstro/Science/Projects/Security%20cameras%20SSA)

### Gaps
- No published limiting-magnitude comparison of IMX585, IMX678 or IMX662 against IMX291/307 for meteors. No IMX273, IMX296 or IMX432 meteor tests. No sCMOS meteor system papers.
- DFN next-generation observatory specs beyond the hybrid concept were not found.

## 7. IMC 2024, 2025 and 2026; LPSC and PDC

### Takeaway
IMC 2024 (Kutná Hora, 19–22 Sep 2024) had 53 talks and 16 posters, including hardware talks on IMX291 characterisation, AllSky7 photometry and RadCam. IMC 2025 (Soest, 18–21 Sep 2025; 114 participants) included a spectroscopy workshop with home-built grating spectroscopes and talks on ML and light-curve databases; videos are on YouTube. IMC 2026 is in Barcelonnette (24–27 Sep 2026; on-site capped at 80); no programme was retrieved. Meteoroids 2025 (Perth, 7–11 Jul 2025) is the richest recent instrumentation source (section 1).

### Cited Findings
- IMC 2024: Ondřejov organised it; about 100 on site and 38 online; 53 talks and 16 posters; talks on the IMO YouTube channel [SNIP]. — [IMO IMC2024 report](https://www.imo.net/international-meteor-conference-2024-report/); [Ondřejov news](https://meteor.asu.cas.cz/en/post/2024_10_09_imc_2024/)
- IMC 2025 [SNIP]:
  - 114 participants from 23 countries (82 on site); sessions on ML meteor identification, a light-curve database and artificial meteoroids.
  - The spectroscopy workshop built spectroscopes "with various optical cameras and transmission gratings".
  - Poster: "Multi-instrument detection and study of a Taurid fireball over Hungary".
  — [IMO IMC2025 wrap-up](https://www.imo.net/imc2025-is-over-thanks-to-all/); [HUN-REN EPSS report](https://epss.hun-ren.hu/en/beszamolo-az-international-meteor-conference-imc-2025-rendezvenyrol/)
- IMC 2026: Barcelonnette, 24–27 Sep 2026; no excursion; on-site limit of 80 [SNIP]. — [IMO registration](https://www.imo.net/imc-2026-registration-is-now-open/)
- ESA Planetary Defence Office (Ocaña #54, Meteoroids 2025): Flyeye under test, 3 AMS (AllSky7) cameras, and an MTG-LI (Meteosat lightning imager) fireball algorithm [ABS]. — [Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html)
- DFN machine-learning reprocessing of archived images (Saniel #115) recovered all 38 known fireballs plus 243 new ones [ABS]. DFN clear-sky survey: 33 cameras, Oct–Dec 2015, 1.58×10¹² km²·h, 141 detections (54 Southern Taurids) (Servis et al. 2026, arXiv 2603.10778) [ABS]. — [Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html); [arXiv 2603.10778](https://arxiv.org/abs/2603.10778)

### Gaps
- No IMC 2026 programme, no IMC 2025 talk list beyond the summaries, and no IMC proceedings PDFs for 2024–2026. The imc2024.imo.net TLS certificate is broken.
- LPSC 2025/2026 and PDC 2025 fireball-network abstracts were not searched, for lack of budget.

## 8. Spectroscopy hardware gaps

### Takeaway
Visible 25 mm transmission gratings cost about US$100–130, for example Edmund #49-580 (600 g/mm, 28.7° blaze, 400–700 nm) at about £112 or €122. Thorlabs' 300 g/mm 25 mm NIR and UV variants list at $96–114, but the GT25-03 visible price could not be retrieved. Production meteor spectrographs use 500–1000 g/mm (SMART), 150 g/mm (CAMO-S) or wide-field gratings (AMOS-Spec at 2.4 nm/px). No published yield-versus-orientation study was found.

### Cited Findings
- Edmund Optics #49-580: 600 g/mm, 25 mm square, 28.7° blaze, 400–700 nm. US volume price $126 (10–24) and $105 (25+); UK £112 (1–9); EU €122 (1–9) [SNIP from vendor pages]. — [Edmund US](https://www.edmundoptics.com/p/600-grooves-25mm-sq-287deg-blaze-angle-grating/10093/); [Edmund UK](https://www.edmundoptics.co.uk/p/600-grooves-25mm-sq-287deg-blaze-angle-grating/10093/)
- Edmund also sells a 300 g/mm 25 mm, 17.5° blaze grating (#10092; price not retrieved) [SNIP]. — [Edmund 300 g/mm](https://www.edmundoptics.com/p/300-grooves-25mm-sq-175deg-blaze-angle-grating/10092/)
- Thorlabs GT25-03 is 25x25x3 mm B270, 300 g/mm, visible (price not retrieved). Catalogue pages list GTU25-03 (UV) at $114.30 and GTI25-03 (NIR) at $95.90 [SNIP; catalogue pages may be dated]. — [3DOptix GT25-03](https://www.3doptix.com/catalog/optics/grating/thorlabs/GT25-03); [Thorlabs catalogue p.748](https://www.thorlabs.de/catalogpages/v20/748.pdf)
- SMART uses 500 or 1000 g/mm holographic gratings on Watec cameras and gets spectra above about −4/−5 mag. AMOS-Spec covers 140° at 350–900 nm and 2.4 nm/px, with 17 spectral stations. CAMO-S uses 150 lp/mm with an EMCCD at about 1 nm/px. A Japanese student build uses IMX462 plus a grating on a Raspberry Pi 5 (sections 1 and 7).

### Gaps
- No published statement on how grating orientation or the number of spectral cameras affects yield. No GMN spectral camera specification. No price for holographic replica film.

## 9. Small auxiliary sensors

### Takeaway
The published auxiliary-sensor evidence is thin:
- AMOS housings carry temperature, humidity and sky-illumination sensors.
- The Galileo Project's 8-camera FLIR Boson 640 LWIR all-sky array uses ADS-B for calibration and validation.
- Western's 2-year VLF survey found no VLF emission from more than 80 fireballs down to −7.8.
- Infrasound and seismic networks are standard for daytime bolides.

I found nothing published on AS3935, TSL2591/TSL237 or MLX90614 in meteor stations.

### Cited Findings
- AMOS sensors: inside and outside temperature, humidity, sky illumination [FULL]. — [Comenius AMOS](https://fmph.uniba.sk/en/microsites/daa/division-of-astronomy-and-astrophysics/research/amos)
- Dominé et al. (Galileo Project), "Commissioning an All-Sky Infrared Camera Array for Detection of Airborne Objects", Sensors 2025, 25(3), 783: 8 uncooled LWIR FLIR Boson 640 cameras; extrinsic calibration from ADS-B aircraft positions; about 500,000 trajectories over 5 months. A snippet gives aircraft detection efficiency of about 36% per frame, depending on weather, range and size [ABS/SNIP]. — [arXiv 2411.07956](https://arxiv.org/abs/2411.07956)
- Sung, Brown, Marshall (2020, PSS): AWESOME VLF receiver at Elginfield with two orthogonal loops and GPS-synced all-sky video, May 2017–Mar 2019. More than 80 fireballs brighter than −5 (brightest −7.8) showed "no definitive evidence of VLF emission"; NLDN was used to exclude lightning [ABS]. — [arXiv 2002.03870](https://arxiv.org/abs/2002.03870)
- Infrasound: Perth array of 4 INF04 sensors (2022). The Hayabusa2 re-entry was covered by 7 arrays with 28 INF04 sensors. Alaska 2025 used 37 seismic stations, 16 infrasound sensors and 4 arrays [ABS]. — [Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html); [arXiv 2603.22630](https://arxiv.org/abs/2603.22630)
- False-positive practice: DFN removes known single-camera false positives at the multi-camera level. Masks and bright-object masking handle the Moon and the horizon [SNIP]. — [arXiv 1909.11883](https://arxiv.org/pdf/1909.11883)
- Luciole software rejects aircraft by their strobe "dotted lines" [FULL]. — [AMOS 2024 Vida et al.](https://amostech.com/TechnicalPapers/2024/Poster/Vida.pdf)

### Gaps
- Not found: ADS-B-based aircraft rejection inside a meteor pipeline; AS3935, TSL2591, TSL237 or MLX90614 use; magnetometers or microphones for sonic booms in meteor stations; 2021–2026 electrophonic instrument studies; NIR/thermal meteor imaging results (beyond the night-time 715–930 nm Brazilian all-sky).
