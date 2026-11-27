# Meteor spectroscopy, fast photometry/radiometry and auxiliary sensors for a low-cost open meteor camera station (as of late 2026)

Scope note: ~25 tool calls of research. Spectroscopy and radiometry are covered best. Radio, infrasound, GLM and cloud sensors are covered at a summary level. Several items in the brief (AS3935 lightning sensor, ADS-B, TSL2591/TSL237, magnetometers, polarimetry, thermal/UV imaging, VLF, electrophonics, SPMN and Japanese hardware specs) were not reached or found no primary source. They are listed under Gaps rather than asserted.

## 1. Meteor spectroscopy in practice: hardware, resolution, calibration, science, and the main programmes

### Takeaway
In practice almost all meteor spectroscopy is slitless: a transmission grating (blazed or holographic) is mounted directly in front of a video or still camera lens, perpendicular to the optical axis, and the meteor itself acts as the "slit". Professional and amateur systems use 150 to 1379 lines/mm and reach 0.4 to 2.5 nm/pixel. First-order spectra need meteors brighter than about magnitude −1 (video) or −7 (DSLR fireball cameras). The workhorse science is the Na/Mg/Fe ternary classification of Borovička et al. (2005), now joined to orbits. A free MIT-licensed Python calibration pipeline exists (Dubs), and the hardware cost to add a spectral channel is roughly a second camera plus a $50–$270 grating.

### Cited Findings

**Optical geometry and calibration**
- Standard amateur and professional layout: "Video camera with wide angle lens, transmission grating mounted perpendicular to optical axis!" Worked dispersion example from the grating equation: f = 7 mm, pixel 8.6 µm, 600 L/mm gives 2.1 nm/pixel. — [Dubs, Meteor Spectroscopy, Falera 2022 slides](http://meteorastronomie.ch/images/20220611_MeteorMeeting_MeteorSpectroscopy.pdf)
- Meteor spectra are nonlinear in two ways, and meteors crossing the grating at an angle produce hyperbolic curvature of the spectrum. Dubs' conclusion is that an orthographic image transformation gives linear spectra. — [Dubs slides 2022](http://meteorastronomie.ch/images/20220611_MeteorMeeting_MeteorSpectroscopy.pdf); [calibrate-spectrum repo](https://github.com/meteorspectroscopy/calibrate-spectrum)
- Wavelength calibration in the amateur workflow: record a HeNe laser (633 nm) or spectral lamp through the grating (example: f = 4 mm with 300 L/mm). A least-squares fit then gives dispersion (nm/pixel) and lens-distortion terms (r = r'(1 + a3 r'^2 + a5 r'^4)). — [Dubs slides 2022](http://meteorastronomie.ch/images/20220611_MeteorMeeting_MeteorSpectroscopy.pdf)
- Spectral sensitivity: an "instrument response" (signal per incident power per nm) is applied to correct for grating efficiency, lens transmission, CCD QE and optionally atmospheric extinction. Corrected spectra are then fitted with synthetic spectra for plasma temperature and element abundances. — [Dubs slides 2022](http://meteorastronomie.ch/images/20220611_MeteorMeeting_MeteorSpectroscopy.pdf)
- Software: a free, MIT-licensed Python GUI (meteor-spectrum-calibration) handles laser calibration through to a calibrated, plotted spectrum from a video file. — [GitHub meteorspectroscopy/meteor-spectrum-calibration](https://github.com/meteorspectroscopy/meteor-spectrum-calibration); [meteorspectroscopy.org announcement](https://meteorspectroscopy.org/2020/11/12/unified-python-script-for-calibration-and-processing-of-meteor-spectra/); older full workflow (ISIS etc.) in [Dubs 2016 "Processing meteor spectra"](http://www.meteorastronomie.ch/images/20161112_Processing_meteor_spectra_V15.pdf)
- Dubs states that standard astronomical spectroscopy software is only partially useful for moving meteors. — [Dubs OHP 2016](http://www.meteorastronomie.ch/images/MeteorSpectroscopy_OHP_2016_Dubs.pdf)
- A blaze on the grating reduces 2nd and 3rd order intensity to under 0.5%. The same paper covers correcting grating nonlinearity and lens distortion. — [Dubs & Schlatter 2015, WGN 43:4, "A practical method for the analysis of meteor spectra"](https://arxiv.org/pdf/1509.07531)
- AMOS-Spec calibration: wavelength is scaled from recognised lines with a 2nd-order or higher polynomial, then refined in line fitting. Spectral response comes from a lab halogen calibration lamp, later re-measured with several lamps. — [Matlovič et al. 2019, A&A, arXiv 1908.01565](https://ar5iv.labs.arxiv.org/html/1908.01565)

**AMOS-Spec / AMOS-Spec-HR (Comenius University, Matlovič, Tóth et al.)**
- AMOS-Spec hardware: Imaging Source DMK 51AU02 camera behind a Mullard XX1332 image intensifier, 30 mm f/3.5 fisheye and Opticon 1.4/19 mm projection lens, 100° circular FOV, 1600×1200 at 12 fps. A 1000 gr/mm blazed holographic grating sits above the lens. Dispersion is about 1.3 nm/px, R ≈ 200, range 370–900 nm with peak sensitivity at 470 nm. — [Matlovič et al. 2019](https://ar5iv.labs.arxiv.org/html/1908.01565)
- Limiting magnitude: about +4 for zero-order meteors and −1 for first-order spectral events. — [Matlovič et al. 2019](https://ar5iv.labs.arxiv.org/html/1908.01565)
- AMOS-Spec-HR: 2048×1536 Point Grey camera, 6 mm f/3.5 lens, 1000 gr/mm holographic grating, 60×45° FOV, 0.5 nm/px, R ≈ 500. Spectral-event limit is about −1.5 mag. Deployed since Nov 2016 alongside the AMOS stations in the Canary Islands, Chile and Hawaii. — [Matlovič et al. 2020, Na enhancement, arXiv 2004.11109](https://arxiv.org/html/2004.11109.pdf)
- Measured AMOS-Spec-HR line width is typically 1.1–1.3 nm FWHM. A 2024 meteorite-ablation paper quotes R ≈ 550. — [A&A 2026, Achondrites in meteor data](https://www.aanda.org/articles/aa/full_html/2026/02/aa58248-25/aa58248-25.html); [arXiv 2408.12276](https://arxiv.org/pdf/2408.12276)
- Standard AMOS-Spec is quoted as R ≈ 165 in the 2020 paper and R ≈ 200 in the 2019 paper (a minor inconsistency between papers). — [arXiv 2004.11109](https://arxiv.org/html/2004.11109.pdf); [arXiv 1908.01565](https://ar5iv.labs.arxiv.org/html/1908.01565)

**Yield and survey science (AMOS-Spec)**
- 202 usable spectra were collected Dec 2013 to Aug 2017; about 10% were rejected for quality, and 146 of the 202 had multi-station orbits. That works out to roughly 50 usable spectra per year from an intensified, professionally operated system at a few sites. — [Matlovič et al. 2019](https://ar5iv.labs.arxiv.org/html/1908.01565)
- Classification follows Borovička et al. (2005), using relative intensities of the Mg I-2, Na I-1 and Fe I-15 multiplets on a ternary diagram. Classes are normal, Na-poor, Na-enhanced, Na-rich, Na-free, Fe-poor, Fe-rich (new class) and iron. — [Matlovič et al. 2019](https://ar5iv.labs.arxiv.org/html/1908.01565)
- Results: Na-poor plus Na-free make up 11.5% of the sample, against 34% in Borovička 2005 (which was fainter/smaller meteoroids). Only one iron meteor (0.5%) was found, against about 14% previously. Mean Na/Mg is 4.29 for asteroidal orbits and 1.68 for Halley-type. Higher Na in larger meteoroids is attributed to weaker space-weathering depletion. — [Matlovič et al. 2019](https://ar5iv.labs.arxiv.org/html/1908.01565)
- Newer science directions: sodium enhancement in slow meteors and the origin of Na-rich meteoroids ([arXiv 2004.11109](https://arxiv.org/pdf/2004.11109)); hydrogen emission tracing H2O and organics ([MNRAS 513, 3982](https://academic.oup.com/mnras/article/513/3/3982/6572843)); laboratory-ablated meteorite spectra as composition templates ([arXiv 2408.12276](https://arxiv.org/pdf/2408.12276)); candidate aubrite and eucrite (achondrite) impactors identified from spectra plus dynamics ([A&A 2026 / arXiv 2602.01887](https://arxiv.org/html/2602.01887)); stream characterisation, e.g. June epsilon Ophiuchids ([arXiv 2004.02447](https://arxiv.org/html/2004.02447v1))

**European Fireball Network (Ondřejov; Borovička, Spurný)**
- SDAFO spectral units use two Canon EOS 6D DSLRs with holographic transmission gratings. They record fireballs brighter than −7 mag over 380–900 nm at 0.4 nm/px with 14-bit depth, and give especially precise data for events brighter than −10. — [Borovička et al. 2019, "New spectroscopic program of the EN", ADS](https://ui.adsabs.harvard.edu/abs/2019pimo.conf...28B/abstract)
- The first SDAFO was installed around 2015. A 2025 paper places SDAFOs at 11 of 20 DAFO stations. A 2026 paper says DAFOs are at 20 stations in CZ/SK/AT, with SDAFOs at half of them plus one in Germany. — [arXiv 2511.04373 (H and Si in fireball spectra)](https://arxiv.org/html/2511.04373); [arXiv 2601.21646 (eta-Virginids)](https://arxiv.org/pdf/2601.21646)
- A DAFO is an all-sky digital camera paired with a radiometer, and combining the two improves photometry. — [Borovička et al. 2022, A&A, 824 fireballs, catalog paper](https://www.aanda.org/articles/aa/full_html/2022/11/aa44184-22/aa44184-22.html)
- Recent EN spectral science covers hydrogen and silicon in bright fireballs (2025) and an asteroidal meteoroid stream, the eta-Virginids (2026). — [arXiv 2511.04373](https://arxiv.org/html/2511.04373); [arXiv 2601.21646](https://arxiv.org/pdf/2601.21646)
- Reduction methods paper: [Improvements in digital meteor spectra reduction (ResearchGate)](https://www.researchgate.net/publication/378772208_Improvements_in_digital_meteor_spectra_reduction)

**CAMSS (Jenniskens, SETI Institute / CAMS)**
- 16 cameras at Sunnyvale with 1379 lines/mm gratings, covering 410–900 nm. The pipeline fits strong Mg, Na and O lines. The first period (June 2012 to Aug 2013) gave 1005 spectra, 462 assigned to showers, and analysis covers Sept 2013 to Sept 2024. — [Beck, Jenniskens et al., IMC 2024 Kutná Hora talk](https://imc2024.imo.net/presentations/4-Sunday/9.1%20Kutna%20Hora%202024_Beck.pdf)
- Aim: a year-round survey of Mg, Fe and Na in meteoroids. — [Gural et al. IMC 2015](https://www.imo.net/imcs/imc2015/2015-04-gural-final.pdf); original description [IMC 2013 poster](https://www.imo.net/imcs/imc2013/sites/default/files/s11.pdf)

**CAMO-S (Western, Canada)**
- A meteor-tracking spectrograph. Engineering tests in 2020–2023 led to a 150 lp/mm transmission grating (44 mm, 8° blaze) on a Nuvu HNü1024 EMCCD (15-bit), giving about 1 nm/px. It reports relative Mg, Fe and Na abundances. — [Mazur et al. 2024, arXiv 2410.17346](https://arxiv.org/html/2410.17346v1)

**Vojáček et al. (Ondřejov video spectra)**
- Catalogued meteor spectra in the +2 to −3 mag range, which corresponds to meteoroids about 1–10 mm. — [Vojáček et al. 2015, A&A](https://www.aanda.org/articles/aa/abs/2015/08/aa25047-14/aa25047-14.html); 2019 follow-up [A&A aa36093-19](https://www.aanda.org/articles/aa/full_html/2019/09/aa36093-19/aa36093-19.html); ESA poster [Vojáček](https://www.cosmos.esa.int/documents/653713/1000951/03_POSTER_Vojacek.pdf/df984505-6729-407e-bb9b-e7e71ea74c0e)
- Earlier Ondřejov catalogue work used a 600 grooves/mm grating, per a search summary that could not be pinned to a specific paper. Treat as unverified.

**SPMN (Spain; Madiedo, Trigo-Rodríguez)**
- Gratings of 500 or 1000 lines/mm are fitted to CCD video cameras, typical resolution about 2.5 nm/pixel. — search-result snippet from [Earth Planets Space 66:70 (Springer)](https://link.springer.com/doi/10.1186/1880-5981-66-70); not independently verified.

**ESA CILBO (Canary Islands)**
- One station has a dedicated camera with a spectral grating for the brightest meteors. — [Geosci. Instrum. 12, 91 (2023)](https://gi.copernicus.org/articles/12/91/2023/)

**Amateur work (UK, Switzerland, Japan)**
- Bill Ward (Kilwinning, linked with NEMETODE) used two Watec 902H2 Ultimate and one Watec 910HX/RC, each with a 12 mm f/0.8 lens and a 600 gr/mm grating. Later he tested plastic grating film for HD, compared a Watec with a ZWO ASI174MM on the same meteor, and caught a second-order spectrum with a 600 gr/mm fused-silica grating. NEMETODE then had 57 cameras across the UK, Ireland and France. — [Ward IMC 2015](https://www.imo.net/imcs/imc2015/2015-17-ward-final.pdf); [Ward PhD thesis, Glasgow 2017](https://theses.gla.ac.uk/8193/1/2017wardphd.pdf); [BAA HD video meteor spectroscopy forum](https://britastro.org/forums/topic/hd-video-meteor-spectroscopy); [BAA Fireball Spectroscopy](https://britastro.org/node/6757)
- Martin Dubs (FMA / Swiss amateur astronomical society) uses a Watec 902H2 Ultimate with a Computar 2.6 mm f/1 lens. A newer Imaging Source DMK 33GX249 (1920×1200) with a Kowa LM16HC 16 mm f/1.4 lens (39° horizontal FOV) is paired with a second camera carrying a Thorlabs 600 L/mm grating. Koji Maeda contributes HD colour spectra, and Dubs compared his 2021 Geminid sodium results with Abe and Maeda. — [Dubs 2022 slides](http://meteorastronomie.ch/images/20220611_MeteorMeeting_MeteorSpectroscopy.pdf)
- Dubs notes that UFOCapture/UFOAnalyzer (SonotaCo) are widely used in Europe for video capture. — [Dubs OHP 2016](http://www.meteorastronomie.ch/images/MeteorSpectroscopy_OHP_2016_Dubs.pdf)
- Amateur comparisons: a blazed 300 l/mm grating on a zoom-lens camera worked, and 600 l/mm doubles resolution within the same field and still gives usable spectra. — search snippet, source among [arXiv 1509.07531](https://arxiv.org/pdf/1509.07531) / [IMC 2013 s11](https://www.imo.net/imcs/imc2013/sites/default/files/s11.pdf) (attribution uncertain)

**GMN / RMS**
- The GMN methodology paper describes a *planned* configuration of two stations, one positional and one recording meteor spectra with a 500–600 grooves/mm grating, under the RMS software. — [Vida et al. 2021, MNRAS 506, 5046 (GMN methodology)](https://academic.oup.com/mnras/article/506/4/5046/6347233); [ResearchGate copy](https://www.researchgate.net/publication/363364796_The_Global_Meteor_Network_-_Methodology_and_first_results)
- Standard GMN camera: Sony IMX291 CMOS with a 3.6 mm lens on a Raspberry Pi 4. — same GMN source as above (search snippet)

**What amateurs buy, and the price**
- Paton Hawksley Star Analyser 100: 100 lines/mm blazed, 1.25" filter cell, about €187 (Lacerta) or $203–$217 (Astroshop). Star Analyser 200: about $270. — [Lacerta](https://en.lacerta-optics.com/StarAn100); [Astroshop SA100](https://www.astroshop.eu/spectroscopes/paton-hawksley-spectroscope-star-analyser-100/p,14616); [Astroshop SA200](https://www.astroshop.eu/spectroscopes/paton-hawksley-spectroscope-star-analyser-200/p,44255)
- Thorlabs 600 L/mm transmission grating used by Dubs (price not retrieved: the Thorlabs page failed to load). — [Dubs 2022 slides](http://meteorastronomie.ch/images/20220611_MeteorMeeting_MeteorSpectroscopy.pdf)
- Plastic/film replica gratings have been used (Ward) for HD tests. — [BAA forum](https://britastro.org/forums/topic/hd-video-meteor-spectroscopy)

### Inferences
- **Recommended configuration for a low-cost station:** a dedicated "spectral camera" identical to the positional camera (same IMX291/IMX462-class sensor), with a 500–600 L/mm blazed transmission grating in front of a 4–16 mm lens. That gives roughly 1–3 nm/px, enough for Na/Mg/Fe classification, and is what GMN planned and what Dubs and Ward run. 1000+ L/mm (AMOS-HR, CAMSS) improves resolution but spreads light. With small apertures it pushes the limiting magnitude brighter and the field of view smaller.
- The Star Analyser 100 (100 L/mm) is designed for telescopes and its dispersion is too low for wide-field meteor work. It is not the right buy for this application despite its popularity. This is inferred from the dispersion maths in Dubs' slides, not stated by any source.
- **Orientation:** spectra are well dispersed only when the meteor's motion is roughly perpendicular to the dispersion direction. A meteor moving along the dispersion direction smears zero order into the spectrum. This is the standard reason networks run multiple grating orientations (CAMSS uses 16 cameras), though I did not find a source quantifying the yield gain. A neighbouring unfiltered camera gives the zero-order position and trajectory, which is the AMOS-Spec and EN pairing model.
- **Yield:** the only hard numbers found are AMOS-Spec at about 50 usable spectra per year from several intensified stations (limit −1 mag) and CAMSS at about 1000 spectra in 14 months from 16 cameras (about 60 per camera per year). A single unintensified CMOS camera with a grating at a light-polluted backyard site would plausibly get from a handful to a few tens of usable spectra per year, concentrated in major showers. This is an extrapolation, not a sourced figure.
- **Data consumers:** academic groups (Comenius, Ondřejov) and the Dubs/FMA amateur community. GMN has no established spectral data standard (see Gaps).

### Gaps
- No primary source found for the Borovička et al. 2005 Icarus paper itself (only cited through Matlovič 2019). Exact Vojáček 2019 grating, camera and limit were not retrieved.
- No evidence was found that GMN/RMS has a deployed spectral pipeline or camera standard as of 2026. Only the "planned" description was found. UKMON spectroscopy was not found.
- Japanese programmes (Abe, Maeda): no hardware specs retrieved beyond Maeda's HD colour spectra mention. SPMN figures come from a snippet only.
- Koen Miskotte's spectral work was not found. No source found for all-sky spectrographs specifically.
- Thorlabs and Edmund grating prices were not retrieved (page fetch failed). From memory, Thorlabs visible transmission gratings are on the order of $100–$300, but this is unverified.
- No quantitative comparison found of yield vs. number of grating orientations, or wide vs. narrow field.

## 2. Fast photometers and radiometers (light curves without saturation)

### Takeaway
Fireball radiometers are single-pixel photodiode or PMT sensors sampled at 500–5000 Hz that record total sky brightness. They catch flares and fragmentation at millisecond resolution over 10+ magnitudes without saturating, which video cannot do. A published open design (DFN/Curtin, Buchan et al.) costs under €100 and uses commodity parts: a Hamamatsu S1337-1010BR photodiode, an ADL5304 log amp, an ADS1255 24-bit ADC and an Arduino Micro. It is among the most cost-effective add-ons for a backyard station, provided GNSS timestamping is added.

### Cited Findings
- **Buchan et al. (IMC 2018, arXiv 1907.12807) design goals:** 24-bit resolution, large dynamic range and at least 1 kHz sampling, following Vida et al. (IMC 2015, "Low-cost meteor radiometer"). Target range is mV −4 to −20. — [Buchan et al., arXiv 1907.12807](https://arxiv.org/abs/1907.12807)
- **Parts:**
  - Detector: Hamamatsu S1337-1010BR silicon photodiode (about €50), UV to NIR.
  - Amplifier: Analog Devices ADL5304 log amplifier, 10 decades from 1 pA to 10 mA, configured at 200 mV/decade, chosen because a fixed-gain amp would saturate early.
  - ADC: TI ADS1255 24-bit sigma-delta, capable of 30 kS/s, run at 1 kS/s because of readout limits.
  - Readout: Arduino Micro over USB serial; Python/PySerial logging, first to CSV then to FITS tables.
  - Power: 6–36 V, under 3 W.
  - Total cost under €100.
  - Measured range: unsaturated over mV +0.4 to −26.9 (theoretical); a lightning strike peaking near −20 was recorded unsaturated over 10 magnitudes.
  - Calibration: from datasheet equations, then checked against the Sun (−24.5) and Moon (−11.2) using JPL HORIZONS.
  - Timing: the system clock for now, with GNSS timing planned.
  - Noise: 50 Hz mains flicker from a streetlamp (about −10 mag) was visible.
  - Planned: a photodiode array.
  — [Buchan et al. full text](https://arxiv.org/pdf/1907.12807)
- **Older DFN observatories** record the level and time of sudden brightness increases at 500 measurements/s. — [DFN metre-scale impactors paper, arXiv 2012.00616 / ResearchGate](https://www.researchgate.net/publication/344877733_Observation_of_metre-scale_impactors_by_the_Desert_Fireball_Network)
- **European Fireball Network:** radiometric recording at 5000 samples/s alongside spectral photography and 24-h video, focused on fireballs of absolute magnitude −3 and brighter. Station count on that page is 16 CZ + 4 SK + 1 AT + 1 DE. — [ESA EU–ESA Workshop on Meteor Observations for Planetary Defence, Nov 2026, Indico](https://indico.esa.int/event/658/contributions/12996/) (single source for 5000 Hz; papers say 20 stations)
- **DAFO** pairs the all-sky camera with a radiometer to improve photometry. — [Borovička et al. 2022 A&A](https://www.aanda.org/articles/aa/full_html/2022/11/aa44184-22/aa44184-22.html)
- **Alternative:** a high-frame-rate camera photometry approach. — [Photometry of Fireballs using High Frame Rate Cameras (ResearchGate)](https://www.researchgate.net/publication/400833869_Photometry_of_Fireballs_using_High_Frame_Rate_Cameras)

### Inferences
- **Science value:**
  - A calibrated, high-cadence light curve gives the radiated energy, so photometric mass via the luminous efficiency.
  - Flare timing and amplitude constrain fragmentation models.
  - Millisecond timestamps let networks cross-match with infrasound and seismic arrivals.
  - Radiometers have no spatial information, so they need the cameras to identify which event they saw.
- **Design challenges:**
  - Background: twilight, the Moon, city lights and mains flicker (50/60 Hz), which needs notch filtering or sampling at well above 120 Hz.
  - Daytime: the sky is far brighter than most fireballs, so the radiometer is effectively night-only unless the field is restricted.
  - Calibration: the Sun and Moon serve as references.
  - Timing: GNSS PPS is needed.
- A modern build could swap the Arduino for an RP2040 or ESP32 with a GNSS PPS input. The Buchan bill of materials maps directly onto an open-hardware module. This is my inference.
- Sky-quality-meter-type chips (TSL2591, TSL237) are slow (integration times from ms to s) and are suited to sky-brightness logging, not kHz light curves. This is inferred from general knowledge; not verified in this research.

### Gaps
- The Vida et al. IMC 2015 "Low-cost meteor radiometer" paper was not retrieved (only cited by Buchan). Production EN radiometer specs (PMT model, dynamic range) and published DFN production radiometer specs were not found.
- No FRIPON or PRISMA radiometer plans found. Silicon-photomultiplier fireball designs not found.
- Western/CAMO radiometry not covered.

## 3. "Maximum intensity" capture and satellite comparison

### Takeaway
Networks avoid saturation mainly with radiometers (section 2), high-bit-depth DSLRs (SDAFO 14-bit, especially for events brighter than −10), and high-frame-rate cameras. Space-based GLM provides an independent light curve for very bright bolides (brighter than about −14) at 500 Hz in a 1.1 nm band at 777.4 nm.

### Cited Findings
- GLM on GOES-16 images Earth at 500 Hz through a 1.1 nm passband at 777.4 nm (the O I line) and detects bolides. — [Jenniskens et al. 2018, MAPS, "Detection of meteoroid impacts by the GLM"](https://lightningdev.umd.edu/aert/Public/Referencepage/Papers/maps.13137.pdf); [NOAA repository](https://repository.library.noaa.gov/view/noaa/64553/)
- The GLM detection threshold is roughly −14 visual magnitude. — [Rumpf et al. 2019, "An Algorithmic Approach for Detecting Bolides with the GLM", PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC6427282)
- A NASA summary describes GLM seeing a bolide when it is brighter than the full Moon. Automated detection uses a random forest classifier, with light curves published on a NASA site. — [NOAA NESDIS feature](https://www.nesdis.noaa.gov/news/flashes-the-sky-how-the-lightning-sensor-weather-satellite-can-also-track-meteoroids); [Smith et al. 2021 Icarus, arXiv 2106.09189](https://web3.arxiv.org/pdf/2106.09189)
- SDAFO 14-bit DSLRs give precise spectra especially for events brighter than −10 mag. — [Borovička et al. 2019](https://ui.adsabs.harvard.edu/abs/2019pimo.conf...28B/abstract)
- Event-based (neuromorphic) cameras are advocated for high dynamic range in astronomy. One serendipitous possible meteor near the Moon has been reported, but no dedicated event-camera fireball study was found for 2024–2025. — [Thakur et al. 2025, arXiv 2503.15883](https://arxiv.org/html/2503.15883v1); [Event-based vision in space review, arXiv 2606.01280](https://arxiv.org/pdf/2606.01280)

### Inferences
- For a low-cost station, the cheapest anti-saturation strategies are a radiometer plus short-exposure or ND-filtered secondary exposures from the existing camera. GLM and CNEOS serve as external comparison sources for the rare very bright events.
- GLM's single narrow band means its light curves need a spectral conversion to broadband magnitudes. This is a cross-calibration opportunity for ground radiometers.

### Gaps
- No sources found on ND-filtered secondary cameras, scattered-light/sky-glow photometry or blooming-based peak estimation. The CNEOS (US Government sensor) calibration literature was not retrieved.

## 4. Acoustic and seismic sensing

### Takeaway
Citizen Raspberry Shake/Boom stations are now contributing to peer-reviewed bolide localisation. For the 30 May 2026 Cape Cod Bay superbolide, citizen sensors were among 199 usable sensors. Infrasound mainly pays off for bright, nearby (roughly 50–100 km) events and is a low-rate but high-value add-on. Seismic coupling occurs only for large events.

### Cited Findings
- **Cape Cod Bay superbolide, 30 May 2026:** citizen-operated Raspberry Shake/Boom stations were among 199 usable sensors. A nearby cluster gave an independent short-range direction fix, extending multi-station localisation with single-sensor stations. — [arXiv 2610.24566, "Radar and Infrasound Observations of the 2026 May 30 Cape Cod Bay Superbolide"](https://arxiv.org/html/2610.24566v1)
- A dedicated study of the same event uses Raspberry Boom infrasound sensors in the Boston area. — [arXiv 2610.31742](https://arxiv.org/pdf/2610.31742)
- Meteor sonic booms appear directly on the Raspberry Boom infrasound channel, and on a Shake's seismic channel only when strong enough to couple into the ground. Infrasound is more reliable for smaller events. A July 2021 Norway fireball was seen on vertical seismic channels. — [Raspberry Shake blog, Part 2](https://raspberryshake.org/news/things-you-might-find-with-your-raspberry-shake-part-2/); [To Catch a Meteor](https://raspberryshake.org/news/to-catch-a-meteor/)
- Community experience: infrasound detection is far rarer than optical, and the best chance is for near-zenith meteors about 50–100 km away. (Hobbyist forum, unverified.) — [Raspberry Shake community thread](https://community.raspberryshake.org/t/identification-of-meteor-infrasound-signatures/2787?page=2); [IceInSpace thread](https://www.iceinspace.com.au/forum/archive/index.php/t-197020.html)
- Infrasound literature: yield estimates from a dense acoustic network ([arXiv 2502.14232](https://arxiv.org/pdf/2502.14232)); a review of bolide infrasound processing, Silber et al. ([arXiv 2409.19537](https://arxiv.org/pdf/2409.19537))

### Inferences
- Integrating a Raspberry Boom-class infrasound channel or a cheaper MEMS barometric sensor gives energy and yield estimates and timing for bright fireballs. Optical trajectories in turn improve infrasound source localisation. Data would flow to the Raspberry Shake/FDSN ecosystem, which is a mature standard (miniSEED).
- Wind noise and the low event rate mean infrasound is best as an optional module, not a core sensor.

### Gaps
- No pricing retrieved for the Raspberry Boom. InfraBSU and DIY MEMS infrasound designs were not researched. Electrophonic sound research was not covered.

## 5. Radio: forward scatter, head echo, weather radar

### Takeaway
Forward-scatter detection with an RTL-SDR is the cheapest established way to count meteors day and night, through cloud. BRAMS has advanced it to full trajectory reconstruction from a forward-scatter receiver network. NEXRAD weather radar is the standard tool for locating meteorite strewn fields in the US.

### Cited Findings
- BRAMS is a dedicated continuous-wave transmitter in SW Belgium with 44 receiving stations (Feb 2023). Some use SDRs on a Raspberry Pi running Linux. Meteoroid trajectories have been reconstructed from forward scatter alone (2023), improved with a pre-t0 phase technique (2025). — [Balis et al. 2023, Radio Science](https://agupubs.onlinelibrary.wiley.com/doi/10.1029/2023RS007697); [ORBi PDF](https://orbi.uliege.be/bitstream/2268/306194/1/Radio%20Science%20-%202023%20-%20Balis.pdf); [Balis et al. 2025](https://agupubs.onlinelibrary.wiley.com/doi/10.1029/2025RS008305)
- The ideal band for continuous forward-scatter meteor detection is 40–70 MHz. RTL-SDR theory and practice are covered by Sufitchi (SARA 2015). — [RTL-SDR.com](https://www.rtl-sdr.com/detecting-meteor-radio-echoes-using-the-rtlsdr-usb-dongle/); [livemeteors PDF](https://www.livemeteors.com/Detecting%20meteor%20radio%20echoes%20using%20the%20RTL-SDR.pdf)
- GRAVES listeners tune 1–2 kHz off the GRAVES carrier to make echoes audible. — [Stargazers Lounge](https://stargazerslounge.com/topic/332683-meteor-detection-with-rtl-sdr/) (The 143.05 MHz GRAVES frequency was not confirmed in these sources.)
- Combined optical-radio science: simultaneous broadband radio and optical emission of meteor trains, LOFAR/AARTFAAC plus CAMS. — [arXiv 2111.09742](https://arxiv.org/pdf/2111.09742)
- **NEXRAD meteorite-fall detection (Fries, Fries, Matson; automated by Hankey/AMS):**
  - Falling meteorites show up because nearly everything else on radar moves horizontally, while meteorites fall straight down.
  - The radar maps the strewn field, not individual stones.
  - Since the late 1990s it has detected 34 recovered falls and about 33–34 unrecovered probable falls (counts vary by abstract date).
  - Automated pipelines pull NEXRAD files within 300 km of the event.
  — [EOS](https://eos.org/?p=89597); [NASA NTRS 2024](https://ntrs.nasa.gov/citations/20240005795); [Hankey ESA talk](https://www.cosmos.esa.int/documents/653713/1000954/07_ORAL_Hankey.pdf/78e003b9-b508-42a2-8303-05c169eb42ba); [ARES meteorite falls](https://ares.jsc.nasa.gov/meteorite-falls/events/cranfield-ms)
- Other national weather-radar networks are estimated at about 3.6× NEXRAD coverage. — [NTRS 2014](https://ntrs.nasa.gov/citations/20140016924)

### Inferences
- An RTL-SDR ($30–$40 class) plus antenna adds daytime and cloudy-sky meteor counts and flux continuity. In Europe it can join BRAMS-like or RMOB communities. Scientific gain from co-locating it with optical cameras is mainly calibration of radio flux against optical counts. The combination is not needed for orbits.
- Weather-radar fall detection is not a station sensor. It is downstream context that a network's trajectory and darkflight output should feed into.

### Gaps
- The BRAMS transmitter frequency (believed 49.97 MHz) was not confirmed. RMOB, the Echoes and Spectrum Lab software, VLF emission and head-echo radar were not researched.

## 6. Other auxiliary sensors (timing, weather, false-positive tagging)

### Takeaway
A cloud sensor (MLX90614 IR thermopile sky-minus-ambient temperature) is cheap and widely used DIY, but needs an unwindowed, weather-exposed mount. Rain needs a separate sensor. Other tagging sensors (GNSS, ADS-B, lightning, satellite prediction) are plausible but were not researched to primary sources here.

### Cited Findings
- Method: the IR sky temperature is low when clear and rises with cloud, so ambient minus sky temperature indicates clear sky. One observatory uses wide- plus narrow-angle sensors to estimate cloud cover. — [Lambermont observatory weather station](https://lambermont.dyndns.org/astro/weatherstation); [Parallax forum](https://forums.parallax.com/discussion/comment/812215)
- The sensor can't sit behind Perspex, because IR is blocked. Weatherproofing is an issue. — [AllskyTeam discussion](https://github-users.yhajoa.workers.dev/AllskyTeam/allsky/discussions/3601); [Irish Astronomy forum](https://www.irishastronomy.org/kunena/22-observing-equipment/100187-cloud-sensor?start=0)
- Rain can occur without clouds being detected, according to a commercial cloud-sensor manual (Boltwood Clarity), so a separate rain sensor is advised. — [Clarity manual, Lulin](https://www.lulin.ncu.edu.tw/download/document/instrument/Misc/claritymanual.pdf)
- Integration guides: [Adafruit MLX90614](https://learn.adafruit.com/using-melexis-mlx90614-non-contact-sensors.md?view=all); [SparkFun hookup guide](https://learn.sparkfun.com/tutorials/mlx90614-ir-thermometer-hookup-guide/all); [Raspberry Pi allsky MLX90614](https://satcom-uhf.github.io/starlink/olegkutkov.me/2017/08/10/mlx90614-raspberry)
- GPS/GNSS timing: Buchan's radiometer used the system clock and identified GNSS timing as the needed upgrade. — [arXiv 1907.12807](https://arxiv.org/pdf/1907.12807)

### Inferences
- **Priority ranking for a low-cost open station**, by science per dollar:
  1. GNSS PPS timing (essential for radiometer, infrasound and radio cross-matching)
  2. A fast photodiode radiometer
  3. A cloud sensor (MLX90614) for duty-cycle and flux normalisation
  4. A grating spectral camera (a second camera with a $50–$300 grating; good science but low yield)
  5. An RTL-SDR forward-scatter receiver
  6. Infrasound (low rate, high value for bright events)
- ADS-B receivers (RTL-SDR at 1090 MHz) and satellite pass prediction (TLE-based) are logical false-positive taggers. A lightning sensor (AS3935) could flag storms. No meteor-network literature using these was retrieved, so they are untested suggestions.

### Gaps
- Not researched to primary sources: AS3935 lightning, ADS-B, TSL2591/TSL237 SQM-style sensors, magnetometers, polarimetry, NIR/thermal/UV meteor imaging, temperature and humidity.
- Event cameras: no meteor-specific study found (section 3).
- Prices for MLX90614, GNSS modules and RTL-SDR were not retrieved from vendor pages.
