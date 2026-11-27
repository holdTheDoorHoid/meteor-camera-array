# Build the open meteor dome networks lack

The world's meteor camera networks have settled on cheap Sony "STARVIS" security-camera sensors, 25 frames per second video, and fields of view of 50–90° per camera. The research consistently rewards finer pixels, accurate clocks and overlap with neighbouring stations more than it rewards seeing more sky. The seven-camera dome you have in mind already exists as the AllSky7. It has been field-proven on recovered meteorites, but its software is closed, it has no published price, and a 2026 study found its clocks off by up to 0.3 s ([Vierinen et al. 2026](https://arxiv.org/html/2605.29124); [allsky7_contrib licence](https://github.com/mikehankey/allsky7_contrib/blob/main/LICENSE.txt)). The professional networks are now converging on a "hybrid" station: several cameras for position, plus a separate fast light meter or high-speed camera for the fireball's true peak brightness, all tied to GPS time ([Giancono et al. 2026](https://arxiv.org/html/2602.19447v1)). Three openings follow. The first is an open-hardware seven-camera dome built on the open Global Meteor Network (GMN) software, using flat glass windows, GPS timing and a built-in brightness channel. The second is a four-camera "window" unit with swappable lens plates. It gives sharper coverage of one slice of sky, and its real value comes from pairing it with a neighbouring station. The third is a set of add-on modules, ranked by science per dollar: GPS timing first, a photodiode light meter second (under €100 in a published design), a high-speed bright-event camera third, and a grating spectral camera fourth. Nothing in the research says an open seven-camera product competes with you today. The main risks are qualifying new sensors, keeping the clocks honest, and the ordinary grind of electronics compliance and weatherproofing.

## Read this first: the terms that decide every design choice

Every choice in this report comes back to a handful of terms. The table defines them once so later sections can use them freely.

| Term | Plain-language meaning |
|---|---|
| **Magnitude** | Astronomers' brightness scale. Lower numbers are brighter. Each step is about 2.5× in brightness, and five steps is 100×. The faintest naked-eye stars are about +6. A **fireball** is a meteor brighter than about −4, roughly Venus. |
| **Limiting magnitude** | The faintest thing a camera can detect. "Stellar" limiting magnitude is for stars sitting still. "Meteor" limiting magnitude is brighter, because a moving meteor smears its light across many pixels. |
| **Field of view (FOV)** | How much sky one camera sees, in degrees (for example 88° × 48°). |
| **Pixel scale** | How much sky each pixel covers, in arcminutes per pixel (′/px). An arcminute is 1/60 of a degree, and the full Moon is about 30′ across. Smaller is sharper. |
| **Astrometry / photometry** | Measuring *where* something is on the sky / measuring *how bright* it is. |
| **Calibration (plate solution)** | Fitting each camera's image to known star positions so every pixel maps to a sky direction. GMN calls this file a "platepar". |
| **Triangulation and convergence angle** | Two or more stations see the same meteor from different places, and the crossing of their sight lines gives its 3D path. The convergence angle is how far apart those sight lines are. Near-parallel lines (small angle) give poor depth. |
| **Radiant** | The point in the sky a meteor appears to come from. It is the key to its orbit and parent comet or asteroid. |
| **Rolling vs global shutter** | A rolling shutter reads the sensor row by row, so a fast object is recorded at slightly different times on different rows. A global shutter captures every pixel at the same instant. |
| **Saturation** | The pixel is full and cannot record anything brighter, so the true peak brightness is lost. |
| **PoE** | Power over Ethernet: one network cable carries both data and power. |
| **Strewn field / dark flight** | The patch of ground where meteorites land. Dark flight is the final unlit fall after the fireball stops glowing, when winds dominate. |
| **Radiometer (photometer)** | A single light sensor, usually a photodiode, sampled hundreds to thousands of times per second. It records total sky brightness without an image. |

## Two camera philosophies run the world's meteor networks

Today's networks split into two camps. One is long-exposure still cameras that chase meteorites. The other is continuous video cameras that build orbit catalogues. The video camp has split again, into one-fisheye-per-station networks and multi-camera "mosaics".

**The Global Meteor Network (GMN)** is the open, citizen-run giant. It has about 1,600 calibrated cameras installed in 45 countries ([EPSC 2026](https://meetingorganizer.copernicus.org/EPSC2026/EPSC2026-92.html)). **1,365 of them produced paired meteors in 2025**, contributing **966,063 orbits that year and 2.85 million in total** ([GMN 2025 report](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/)). Its standard station is a Raspberry Pi plus a bare Sony IMX291 PoE security-camera board with a 3.6–4 mm f/0.95 lens. That gives about 88° × 48°, a stellar limit of **+6.0 ± 0.5 at 25 fps**, about 1′ astrometry and ±0.2 mag photometry ([Vida et al. 2022](https://arxiv.org/pdf/2206.11365)). The software (RMS) is GPL-3.0, and the multi-station trajectories are published daily under CC BY 4.0 ([RMS GitHub](https://github.com/CroatianMeteorNetwork/RMS); [GMN wiki](https://globalmeteornetwork.org/wiki/index.php?title=Main_Page)). A self-build costs about $250 or €200 ([GMN 2025 report](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/)).

Two GMN details matter directly for your hardware. First, its shopping list is extremely specific. The IMX307 is acceptable only on one particular Hangzhou Jiefeng board with one particular firmware string, because "only a specific hardware version combined with a specific firmware version work correctly to record meteors". The same list says nothing about newer STARVIS 2 sensors ([GMN shopping list](https://globalmeteornetwork.org/wiki/index.php?title=Shopping_list_and_tools_needed)). Second, GMN advises against commercial all-sky cameras because they "lack sufficient sensitivity" ([GMN wiki](https://globalmeteornetwork.org/wiki/index.php?title=Main_Page)). GMN already supports several cameras on one Linux computer or Pi 5, but publishes no camera-count limit ([GMN multi-camera page](https://globalmeteornetwork.org/wiki/index.php?title=Advanced_RMS_installations_and_Multi-camera_support)).

**AllSky7** is the only existing product in your seven-camera dome niche, and the notes' corrected history clears up conflicting descriptions. **AllSky6 (2017)** used six IMX290 cameras with 4 mm f/1.2 lenses: five on a pentagon plus one at the zenith, under a 250 mm acrylic dome ([allskycams.com products](https://www.allskycams.com/products/index.html)). **AllSky7 (broad rollout 2020)** uses **seven IMX291 IP cameras with 4 mm f/1.0 lenses, five at about 25° altitude and two pointing north and south at about 70°**. Each covers about 45° × 80° at 25 fps with a limiting magnitude near +4. The dome is painted silver outside and black inside, and each camera has its own baffle. One CAT-6 cable runs to a mini PC ([allsky7.net](https://www.allsky7.net/)). **AllSky7+ (2022)** added an eighth fisheye camera for bright fireballs ([Molau et al. 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf)). Europe had about 80 cameras in December 2022 at a target spacing of 100–150 km, and each station logs about 5,000 meteors a year in central Europe ([Molau et al. 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf); [allsky7.net](https://www.allsky7.net/)).

Its record on falls is real. AllSky6 or AllSky7 data contributed to Flensburg 2019, Kindberg 2020, Winchcombe 2021 and the Ribbeck/2024 BX1 aubrites ([Borovička et al. 2021](https://arxiv.org/pdf/2101.02177); [Uni Münster](https://www.uni-muenster.de/Planetology/en/ifp/Kindberg-Meteorit.html); [Spurný et al. 2024](https://arxiv.org/abs/2403.00634)). Its weaknesses are just as concrete:

- **No public price.** Units go only to applicants who accept the network terms. The site's "starting at as low as $700" is not stated to be the AllSky7 price ([allskycams.com buy page](https://www.allskycams.com/buynow/index.html)). The UK Fireball Alliance quotes it at about £1,200 ([UKFAll](https://ukfall.org.uk/get-a-camera/)).
- **Closed software.** The only public code repository carries a draft contributor licence with a non-compete clause ([allsky7_contrib](https://github.com/mikehankey/allsky7_contrib/blob/main/LICENSE.txt)).
- **Shifting detection counts.** A Hungarian comparison found AllSky7 meteor counts fell for about 800 days after deployment because of screening-software changes, and judged the data "less suitable for statistical studies" ([Deme et al. 2024](https://arxiv.org/html/2402.09578v1)).
- **Loose timing.** Its timing is "at most 0.3 seconds offset from GPS time" ([Vierinen et al. 2026](https://arxiv.org/html/2605.29124)).

**The fisheye fireball networks** put one wide lens on each station. They trade sharpness for simplicity.

- **FRIPON** (France and branches including PRISMA in Italy and SCAMP in the UK) uses a Sony ICX445 CCD behind a 1.25 mm fisheye at about 10′/px and 30 fps, at 80 km median spacing ([Colas et al. 2020](https://arxiv.org/pdf/2012.00616.pdf)). It has grown to **more than 250 cameras and 40 radio receivers** ([Shober et al. 2025](https://dfn.gfo.rocks/documents/papers_reprints/Shober_2025_Falls_vs_recovery.pdf)). Careful calibration recovers about 1′ astrometry, about a tenth of a pixel ([Jeanne et al. 2019](https://www.aanda.org/10.1051/0004-6361/201834990)). Its single-frame limit is only about magnitude 0, so it is a fireball network rather than an orbit factory ([Colas et al. 2020](https://arxiv.org/pdf/2012.00616.pdf)).
- **NASA's All Sky Fireball Network** runs 1990s-era CCD cameras behind 1.6–3.4 mm fisheyes, reaching only magnitude −2. It is trying to replace them under a **$3,000-per-station ceiling** ([NASA MEO 2023](https://ntrs.nasa.gov/api/citations/20230006409/downloads/NASA_all_sky_meteor_network_2023May12_v2.pdf)).
- **BOCOSUR** in Uruguay puts ZWO ASI178MM cameras with 2.5 mm fisheyes on 20 school roofs about 120 km apart. Switching from Watec CCDs cut astrometric residuals from about 15′ to about 5′ ([Caldas et al. 2026](https://arxiv.org/html/2605.08917v1)).

**The long-exposure DSLR networks** go further for meteorite recovery, at the cost of night-only operation and large data volumes. The **Desert Fireball Network (DFN)** and its Global Fireball Observatory partners pair Nikon full-frame DSLRs with 8 mm fisheyes. They take 25 s exposures every 30 s, with a liquid-crystal shutter blinking a GPS-coded pattern into each trail, which gives about ±0.4 ms timing ([Servis et al. 2026](https://arxiv.org/html/2603.10778v1); [Howie et al. 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)). The **European Fireball Network's DAFO** boxes do the same with two Canon 6Ds and add a photomultiplier light meter sampling 5,000 times per second. They reach **0.005–0.01° scatter (0.1–0.2 px)** ([Borovička et al. 2022](https://arxiv.org/pdf/2209.11186v1)).

**The multi-camera mosaics** are the direct precedents for both of your products. Three stand out:

- **CAMS** (NASA/SETI) built its stations from about 20 narrow Watec cameras. A widely quoted configuration is 12 mm f/1.2 lenses at roughly 21° × 27° and 2.8′/px, though that comes from a talk that is now offline ([Gural IMC 2010](https://www.imo.net/imcs/imc2010/talks/Gural.pdf)). CAMS now says **two ZWO ASI678MM 4K STARVIS 2 cameras at about 97° × 51° each, with a mini-PC, "can replace a 16-camera Watec station"** ([cams.seti.org](https://cams.seti.org/)).
- **Project Luciole** (Western University and Canada's defence research agency DRDC) is the most instructive single-site layout published. It uses **14 STARVIS 2 security cameras covering everything above 30° elevation**. Eight 8 mm cameras (57° × 30°, 1.6′/px, stars to +8) sit in the centre and six 25 mm "fence" cameras (17° × 10°, 0.5′/px, stars to +10.5) sit at the edges. The clocks are GPS-disciplined to about 20 µs ([Vida et al. 2024](https://amostech.com/TechnicalPapers/2024/Poster/Vida.pdf)).
- **OmniSky** (Poland) argued for four Full-HD 8 mm cameras at about 2′/px inside an opaque dome with flat per-camera windows ([Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)).

China's M3 system uses up to four USB cameras with 8 mm lenses per station. A four-station pilot produced **8,683 orbits in about 10 months** ([Zhang et al. M3 II](https://arxiv.org/html/2410.08103v1)).

| Network / product | Camera and lens | Cameras per station | Pointing | Pixel scale | Notes |
|---|---|---|---|---|---|
| GMN (RMS) | IMX291 PoE board, 3.6–4 mm f/0.95 | 1 (multi-camera optional) | ~30–40° elevation, chosen per site | ~2.5–3′/px, ~1′ astrometry | Open; 1,365 active cameras in 2025 |
| AllSky7 | 7 × IMX291, 4 mm f/1.0 (+ fisheye on 7+) | 7–8 under one dome | 5 at ~25°, 2 at ~70° N/S | "up to 25 px/°" (~2.4′) | Closed software; ~£1,200 (UK quote) |
| CAMS (new) | ZWO ASI678MM 4K, 4–5 mm f/1.0 | 2 | Above ~30° | ~1.5′/px (by arithmetic) | Replaces 16 Watecs |
| Luciole | STARVIS 2 1080p, 8 mm + 25 mm | 14 | Fly's eye above 30° | 1.6′ and 0.5′/px | GPS timing ~20 µs |
| FRIPON / SCAMP / PRISMA | ICX445 CCD, 1.25 mm fisheye | 1 | Zenith | ~10′/px, ~1′ after calibration | >250 cameras; ~£2,500 (UK quote) |
| DFN / GFO | Nikon DSLR, 8 mm fisheye, LC shutter | 1 (+video) | Zenith | ~1′ astrometry | ±0.4 ms timing; ≥16 meteorites |
| EN DAFO | 2 × Canon 6D, 8 mm fisheye + radiometer | 2 | Zenith | 0.005–0.01° scatter | 5 kHz radiometer |
| BOCOSUR | ASI178MM, 2.5 mm fisheye | 1 | Zenith | ~5′ residual | School roofs |

The pattern is clear. Fisheyes win on simplicity and on recovering meteorites from long, bright fireballs. Mosaics of 50–90° cameras win on sensitivity, orbit volume and the faint end. Only AllSky7 packages a full mosaic in one backyard unit.

## The research rewards pixels, clocks and overlap, not more sky

### Pixel scale sets the precision floor

The only controlled comparison of camera classes is Vida et al.'s 2020 simulation study. It compared an all-sky system at about 20′/px, a moderate-field system at under 3′/px, and Western's CAMO mirror tracker. Measurement errors were:

| System class | Pixel scale | Radiant error | Speed error |
|---|---|---|---|
| All-sky | ~20′/px | ~0.25° | ~500 m/s |
| Moderate field | <3′/px | ~0.1° | ~200 m/s |
| CAMO tracker | ~1″ effective | ~0.01° | — |

Deceleration was "generally not measurable" in all-sky video ([Vida et al. 2020](https://ar5iv.labs.arxiv.org/html/1911.11734)). The same paper sets the bar for serious shower science. Resolving how spread out a young shower's radiant truly is takes 3–6′ radiant accuracy. Separating the Taurid resonant branch needs systems near or better than 1′/px and speed errors under 0.1 km/s. Formal error bars are also optimistic by about 2× ([Vida et al. 2020](https://ar5iv.labs.arxiv.org/html/1911.11734)).

Long, slow fireballs are the forgiving exception. Even all-sky cameras get radiants to about 0.07–0.09° and speeds to 20–30 m/s on them, which is why coarse fisheye networks still recover meteorites ([Vida et al. 2020](https://ar5iv.labs.arxiv.org/html/1911.11734)). In practice, **a seven-camera dome at 2–3′/px lands in the "moderate field" class, which is materially better than any single fisheye**. A four-camera unit at about 1′/px approaches the precision needed for the hardest shower questions.

### Wider fields catch more sky, narrower fields catch fainter meteors

GMN's flux method shows the trade. Sky near the horizon covers far more atmosphere per pixel, but meteors there are farther away and fainter. The software scales sensitivity down with the square of distance and with the meteor's angular speed. GMN also leaves everything below 20° elevation out of its flux calculations ([Vida et al. 2022](https://arxiv.org/pdf/2206.11365)). The International Meteor Organization notes that "the plain number of meteors recorded per hour is often independent from the focal length" ([IMO](https://www.imo.net/observations/methods/video-observation/observation/)).

Aperture is the cheap win. The Society for Popular Astronomy reports that f/1.0 versus f/1.6 at the same focal length is about one magnitude deeper, which can mean "20 meteors per night" versus "50–60" ([SPA](https://www.popastro.com/meteor/observing-meteors-with-a-video-camera/)). Working the GMN equations through by my own arithmetic, doubling the focal length on the same sensor gains about 0.75 magnitude for meteors but shrinks the covered area about four times. The net is roughly half the count for twice the precision. For a fireball product, coverage area wins because fireballs are bright anyway. For orbit and shower science, the GMN-proven sweet spot is 3.6–6 mm lenses on a 1/2.8-inch STARVIS sensor.

### Sensors: STARVIS for sensitivity, global shutter for timing, with qualification before either

Every network is migrating from CCD to Sony CMOS. NASA, CAMS and FRIPON all describe their CCD cameras as obsolete or hard to replace ([NASA MEO 2023](https://ntrs.nasa.gov/api/citations/20230006409/downloads/NASA_all_sky_meteor_network_2023May12_v2.pdf); [cams.seti.org](https://cams.seti.org/); [Colas et al. 2020](https://arxiv.org/pdf/2012.00616.pdf)). The proven mass-market sensor is still the first-generation STARVIS IMX291. Second-generation **STARVIS 2 parts (IMX662, IMX678, IMX585) have no peer-reviewed meteor characterisation yet**. The practical evidence is Luciole's security cameras and CAMS's ASI678MM adoption ([Vida et al. 2024](https://amostech.com/TechnicalPapers/2024/Poster/Vida.pdf); [cams.seti.org](https://cams.seti.org/)). One correction from the notes: the IMX462 is sometimes marketed as "STARVIS 2", but Sony classes it as first generation.

STARVIS 2 boards are cheap now. An IMX678 4K board with a Linux SDK and PoE lists at **$52–57.50** on Alibaba ([Alibaba listing](https://spanish.alibaba.com/catalog/development-boards-electronic-modules-and-kits_cid201229805)), and an industrial IMX662 GigE PoE kit costs $329 ([e-con Systems](https://www.e-consystems.com/camera-modules/sony-starvis-imx662-ultra-low-light-hdr-camera-module.asp)). GMN's IMX307 episode is the warning: the sensor name alone does not predict night performance. Every new board and firmware combination needs a side-by-side test.

Shutter type matters once pixels get fine. Kukić et al. showed that a rolling shutter is negligible for all-sky cameras but must be corrected for moderate and narrow fields. Their worked thresholds put a 720p camera at 2.9′/px well inside the "correct it" zone ([Kukić et al. 2018](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2018/11/Kukic-et-al-2018-Rolling-shutter.pdf)). In one field test, correction changed a computed meteor speed by up to 1 km/s between two stations with poor geometry ([Kukić et al. 2018](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2018/11/Kukic-et-al-2018-Rolling-shutter.pdf)). The correction is software, so a rolling-shutter design remains viable, but your four-camera precision unit cannot skip it.

### Clocks are the cheapest precision upgrade left

A timing error between two stations turns directly into a position error along the meteor's path. By my arithmetic, 1 ms at 30 km/s is 30 m, comparable to GMN's ~40 m trajectory fit residuals on a meteorite-dropping fireball ([Vida et al. 2021](https://arxiv.org/abs/2107.12335)). AllSky7's 0.3 s offset is roughly seven video frames. The Falcon 9 re-entry study recommended "optical timing fiducials" (a GPS-driven blinking LED visible to the camera) or GPS-stamped firmware ([Vierinen et al. 2026](https://arxiv.org/html/2605.29124)).

Luciole showed that a GPS receiver plus the Linux time daemon chrony holds the computer clock within about 20 µs. Its frames are still stamped when they *arrive* at the computer, not when the sensor exposed them, so the camera's internal delay stays unknown ([Vida et al. 2024](https://amostech.com/TechnicalPapers/2024/Poster/Vida.pdf)). DFN solved timing optically with its coded liquid-crystal shutter ([Howie et al. 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)). DFN's meteorite-search requirements spell out the target: ±100 m on the ground track, a 0.05° final direction, and timing to 0.01 s or better ([Howie et al. 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)).

### Station geometry: overlap with neighbours beats coverage from one site

Triangulation quality depends on the convergence angle. Vida et al. found simple solvers give errors of degrees when the angle drops below 15° with all-sky systems, while moderate-field systems hold about 0.1° above 10° ([Vida et al. 2020](https://ar5iv.labs.arxiv.org/html/1911.11734)). GMN runs extra Monte Carlo passes below 15° ([Vida et al. 2021](https://arxiv.org/abs/2107.12335)). Working spacings run 45–150 km: about 80 km for FRIPON, 100–150 km for DFN and AllSky7, and 60–100 km for PRISMA ([Colas et al. 2020](https://arxiv.org/pdf/2012.00616.pdf); [Howie et al. 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf); [Barghini et al. 2019](https://www.aanda.org/10.1051/0004-6361/201935580)). CAMS, Luciole, GMN and Western's all-sky network all cut coverage at about 30° elevation ([Vida et al. 2024](https://amostech.com/TechnicalPapers/2024/Poster/Vida.pdf); [GMN 2025 report](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/)). A BeNeLux CAMS analysis recommends aiming cameras at the **80 km** height level rather than 100 km, so slower meteors are not missed ([MeteorNews 2017](https://www.meteornews.net/2017/05/02/variation-in-heights-of-cams-meteor-trajectories/)).

### Housings: flat windows, waste heat and per-event recalibration

The professional fireball networks deliberately avoid domes in front of the lens. DFN seals each lens into a machined flange because flanges do not degrade the image, "making them preferred to protective domes". It defogs by ducting the electronics' waste heat over the glass instead of using lens heaters ([Howie et al. 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)). OmniSky chose an opaque dome with flat per-camera windows to cut solar heating, distortion and internal reflections ([Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)).

The Galileo Project's eight-camera infrared "Dalek" array, the closest published multi-camera dome, offers useful lessons. It uses a fibreglass shell with individual windows, servo sunshades that double as wiper brushes, a fan and desiccant. Its window coating "degraded noticeably within a year", and USB cables caused most of its downtime ([Dominé et al. 2025](https://arxiv.org/html/2411.07956v1)).

Finally, pointing never holds still. GMN measured drifts of up to 10′ per night from thermal expansion of a camera bracket, which is why RMS re-fits each camera's pointing on every meteor ([Vida et al. 2022](https://arxiv.org/pdf/2206.11365)). The mechanical goal is a stable night, not perfect repeatability.

## By 2030, stations become hybrids with a clock and a light meter

The meeting record from 2024 to 2026 points one way. At Meteoroids 2025 in Perth, DFN presented a "real-time all-sky fireball camera array prototype" with GPS sync, sub-arcminute astrometry, 450 Hz photometry and sub-millisecond timing. The same meeting covered event cameras, drone-assisted meteorite searches and space-debris re-entries ([Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html); [eMeteorNews](https://www.emeteornews.net/2025/08/08/meteoroids-2025-conference-a-report/)). The peer-reviewed anchor is Giancono et al. (2026). It describes a global-shutter Sony IMX426 camera at about 470–500 fps behind a fisheye. Software adjusts gain and exposure on the fireball's own brightest pixel, which extends usable range to **apparent magnitude −3 to −17**. It recorded a −15 fireball with only four saturated points, and its Moon photometry agreed with JPL ephemerides to 0.035 mag. The authors present it as one half of a next-generation "hybrid" station paired with a high-resolution position camera ([Giancono et al. 2026](https://arxiv.org/html/2602.19447v1)).

The same goal shows up across the professional networks. FRIPON's 2020 roadmap called for CMOS sensors, Raspberry Pi computers and a 16-photodiode all-sky radiometer to defeat saturation near −8 ([Colas et al. 2020](https://arxiv.org/pdf/2012.00616.pdf)). The European network already pairs its cameras with radiometers ([Borovička et al. 2022](https://arxiv.org/pdf/2209.11186v1)).

Five more trends will shape what a backyard unit should do over the next few years:

- **Re-entries and satellites are now routine targets.** One to two Starlink satellites re-enter every day ([EarthSky](https://earthsky.org/human-world/1-to-2-starlink-satellites-falling-back-to-earth-each-day/)). The February 2025 Falcon 9 stage re-entry over Poland was reconstructed from 43 AllSky7 videos, and the authors pointed to timing as the weak link ([Vierinen et al. 2026](https://arxiv.org/html/2605.29124)). Western's Luciole and High Arctic projects reuse meteor-camera hardware to measure satellite brightness ([Vida et al. 2024](https://amostech.com/TechnicalPapers/2024/Poster/Vida.pdf); [Western News](https://news.westernu.ca/2025/06/camera-monitor-satellites-update/)).
- **Multi-instrument fusion has become normal for falls.** The 2026 Cape Cod Bay superbolide used 199 infrasound and seismic sensors, including citizen Raspberry Shake/Boom stations ([arXiv 2610.24566](https://arxiv.org/html/2610.24566v1)). ACM 2026 talks combined orbital sensors, radar, drones and Bayesian acoustic-seismic analysis ([eMeteorNews ACM 2026](https://www.emeteornews.net/2026/08/31/asteroids-comets-meteors-conference-impressions-6-10-july-2026-poznan-poland/)).
- **Machine-learning classification is close to solved.** A 2026 Icarus review reports high-recall CNN classifiers with sub-percent false positives ([Icarus 2026](https://www.sciencedirect.com/science/article/pii/S0019103526002514)), and edge accelerators such as the Raspberry Pi AI HAT+ (13–26 TOPS) are cheap ([computingforgeeks](https://computingforgeeks.com/best-ai-accelerator-raspberry-pi-5/)). The remaining differentiators are hardware: clocks, unsaturated light curves and coverage.
- **Satellites cover the top end but not the detail.** The GOES lightning mapper sees bolides day and night but only brighter than about −14, through a 1 nm filter at 777 nm ([Rumpf et al. 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6427282); [Jenniskens et al. 2018](https://lightningdev.umd.edu/aert/Public/Referencepage/Papers/maps.13137.pdf)). A daily public pipeline now mines its data ([Smith et al. 2026](https://agupubs.onlinelibrary.wiley.com/doi/10.1029/2025EA004896)). Ground stations keep the job of trajectories, orbits, spectra and everything fainter.
- **Planetary defence wants ground truth.** ESA's Meerkat service has warned on all six asteroids discovered before impact in its five years ([Drury et al. 2026](https://arxiv.org/abs/2601.13323)), and cameras supply each one's entry trajectory and light curve.

Three things remain unsolved, and they are openings. **Daytime fireballs** are the first: no network has published a routine daytime detection rate, FRIPON switched daytime off because of false detections, and the high-speed camera team lists daytime as future work ([Colas et al. 2020](https://arxiv.org/pdf/2012.00616.pdf); [Giancono et al. 2026](https://arxiv.org/html/2602.19447v1)). The bright blue sky is fainter in red and near-infrared light, which favours red-filtered cameras ([arXiv 1809.05546](https://arxiv.org/pdf/1809.05546)). **Data exchange** is the second: networks publish separately, and a proposed shower-naming standard ended "without consensus" ([eMeteorNews](https://www.emeteornews.net/2025/08/08/meteoroids-2025-conference-a-report/)). **Coverage and funding** is the third. GMN explicitly asks for cameras in Brazil, Mexico, Southern Africa, the Mediterranean and western Scotland ([GMN 2025 report](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/)). The UK Fireball Alliance's grant ends in 2026 with its follow-on application paused ([UKFAll white paper](https://ukfall.org.uk/wp-content/uploads/2026/01/uk_space_frontiers_ukfall_king_nov2025.pdf)), and NASA's network page carries a funding-lapse banner ([NASA](https://www.nasa.gov/meteoroid-environment-office/all-sky-fireball-network)).

Event cameras (sensors that report only changing pixels) are exploratory. The first meteor tests were shown in 2025 with no published sensitivity, and an evaluation kit costs about €5,000 ([Meteoroids 2025 abstracts](https://meteoroids2025.gfo.rocks/abstracts_received.html); [Prophesee](https://www.shop.prophesee.ai/products/metavision%C2%AE-evaluation-kit-4)).

## Proposal one: an open seven-camera dome that keeps GPS time

The design goal is to match AllSky7's proven sky coverage and beat it on the three things the research names. Those are openness (GMN's RMS software and open data), timing (GPS-disciplined, with a measurable per-camera delay), and bright-event photometry (a built-in light meter and fast camera). Each choice below is tied to evidence. Where a value is my own engineering estimate rather than a sourced figure, it is marked as such.

### Layout: keep AllSky7's 5 + 2 geometry, lift the ring slightly

Use seven GMN-qualified IMX291 PoE boards with 3.6–4 mm f/0.95 lenses, each about 88° × 48° in practice. Place five in a ring every 72° of azimuth, centred near 30° elevation. Place two "cap" cameras pointing north and south at about 70° elevation, with their long side running east-west.

By my geometry, this gives about 16° of overlap between ring cameras at the horizon. The ring covers roughly 6–54° elevation, and the cap cameras meet it with about 8° to spare. Each cap camera reaches a few degrees past the zenith. That is the same pattern AllSky7 validated, with its ring lifted from 25° to about 30°. The lift keeps the bottom edge above most rooflines and trees, which also helps with privacy (see the final section). The pixel scale works out to about 2.5–3′/px, in Vida's "moderate field" class. The cut-off near the horizon matches GMN's practice of ignoring sky below 20° for flux work ([Vida et al. 2022](https://arxiv.org/pdf/2206.11365)), while still catching low fireballs for recovery work.

The ring geometry is also why one more camera does not help. GMN notes that five 3.6 mm cameras already cover most sky above 35–40° ([GMN 2025 report](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/)), so seven is the right number to reach the horizon.

A second-generation board path should be designed in from day one. Make every camera pocket accept the common 38 × 38 mm security-camera board footprint that GMN's housings use ([GMN shopping list](https://globalmeteornetwork.org/wiki/index.php?title=Shopping_list_and_tools_needed)). An IMX678 4K board at about $55 ([Alibaba](https://spanish.alibaba.com/catalog/development-boards-electronic-modules-and-kits_cid201229805)) with a similar lens would give roughly 1.4′/px by my arithmetic, close to the CAMS 4K figure. Ship it only after a documented side-by-side qualification against an IMX291.

### Windows and shell: flat glass per camera, not one clear dome

A 200–300 mm acrylic hemisphere costs only €28–36 ([Modulor](https://modulor.de/en/acrylic-glass-hemisphere-transparent-hollow.html)), and AllSky6 and AllSky7 use one. The professional evidence still favours a flat window square to each camera ([Howie et al. 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf); [Kozłowski et al. 2019](https://conference.sdo.esoc.esa.int/proceedings/neosst1/paper/398/NEOSST1-paper398.pdf)). My engineering reasoning, which is unmeasured in the literature, is that each off-centre camera looks through a tilted section of a shared dome. That adds astigmatism and colour fringing. The neighbouring cameras, the Moon and any status LEDs can also reflect off the dome's inner surface, and thermoformed domes thin unevenly at the crown.

A small flat glass window, recessed under a drip-and-sun lip, avoids all of that and is cheap to coat and replace. Treat hydrophobic coatings as a consumable, given Dalek's one-year coating failure ([Dominé et al. 2025](https://arxiv.org/html/2411.07956v1)). Make the shell opaque and light-coloured outside and matt black inside, as AllSky7 does against heat and reflections ([allsky7.net](https://www.allsky7.net/)). Remove any infrared illuminator LEDs from the camera boards, and add a black baffle around each lens.

### Moisture, heat and mounting

The field lessons are consistent:

- Water gets in at glands and sealant, not at the glass.
- A dew heater alone can make internal condensation worse.
- Desiccant is replaced at every service visit ([Stargazers Lounge](https://stargazerslounge.com/topic/250320-lots-of-dew-in-all-sky-camera-dome/); [SPA build guide](https://www.popastro.com/meteor/?p=4069)).

My design suggestion is to borrow DFN's approach: a small fan pushes the electronics' waste heat across the inside of the windows. Add dew-point control (a temperature-humidity sensor plus a window thermistor driving a low-wattage heater only when needed), a membrane vent so daily heating and cooling does not pump damp air past the gaskets, and a replaceable desiccant cartridge. My unsourced estimate of the internal heat load is 20–50 W for seven boards plus electronics. That is comparable to a DFN box, which needed a fan and sunshield but no heater in the Australian outback ([Howie et al. 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)). Snow climates will need the heater.

Mount all seven cameras on one rigid machined or water-jet-cut aluminium plate with pinned pockets. A camera can then be swapped without disturbing the others, and RMS's nightly recalibration absorbs the small shift.

For printed parts, use ASA over PETG outdoors ([AllskyTeam guide](https://allskyteam.github.io/allsky/allsky_guide/things/allskykamera.html)). For small runs, vacuum-cast parts cost about $10–100 each from silicone moulds of $200–1,000 that last 50–100 parts, while aluminium injection tooling starts around $1,500 ([Quickparts](https://quickparts.com/gb/vacuum-casting-or-injection-moulding/)). DFN's benchmark is about six hours of assembly per unit using an off-the-shelf enclosure, laser-cut plates and few process steps ([Howie et al. 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)). That is a realistic workshop format.

### Electronics: one cable up, a GPS clock in the head, the computer indoors

Follow AllSky7's proven wiring: a small PoE switch inside the head and one outdoor Ethernet cable down to a computer indoors ([allsky7.net](https://www.allsky7.net/)). GMN names a Tenda 8-port 63 W PoE switch for multi-camera sites ([GMN shopping list](https://globalmeteornetwork.org/wiki/index.php?title=Shopping_list_and_tools_needed)). If the head is powered over the same cable, an 802.3bt (high-power PoE) splitter costs $69–172 ([Linovision](https://linovision.com/products/90w-gigabit-poe-splitter-with-ieee802-3bt-poe-output-and-dc-5-9-12-24v-output); [CDW StarTech](https://www.cdw.com/product/startech-industrial-gigabit-poe-splitter-90w-power-over-ethernet-poe-spl/6290617)).

An indoor computer is easier for a backyard owner to replace, keeps heat out of the head, and keeps the expensive part away from lightning. An Intel N100 mini PC idles at about 6–12 W ([Hardware Corner](https://hardware-corner.net/guides/best-n100-mini-pc)), and AllSky7 manages 14 streams on an older Celeron J1900 ([allskycams.com](https://www.allskycams.com/products/index.html)). A Pi 5 is GMN's recommended host, but how many 1080p streams it carries under RMS is still unconfirmed ([GMN multi-camera page](https://globalmeteornetwork.org/wiki/index.php?title=Advanced_RMS_installations_and_Multi-camera_support)). Test it before promising it. Skip Jetson boards: their prices rose to $399 and up in July 2026 ([CNX Software](https://www.cnx-software.com/2026/07/22/nvidia-increases-the-price-of-jetson-modules-and-devkits-by-up-to-101/?amp=1&noamp=mobile)).

The timing fix is the feature to market. Put a GNSS module with a pulse-per-second output in the head; a u-blox MAX-M10S breakout costs £28.80–$45.95 ([The Pi Hut](https://thepihut.com/collections/new-products-maker/products/ublox-max-m8q-breakout-for-active-antennas); [SparkFun](https://www.sparkfun.com/sparkfun-gnss-receiver-breakout-max-m10s-qwiic.html)). Have it drive two things:

- A small microcontroller that blinks a coded LED pattern into a corner of each camera's view. This is the "optical timing fiducial" Vierinen et al. asked for, and it lets software measure each camera's true delay ([Vierinen et al. 2026](https://arxiv.org/html/2605.29124)).
- The timestamps of the light meter described below.

Discipline the indoor computer's clock with chrony from the same receiver, as Luciole does ([Vida et al. 2024](https://amostech.com/TechnicalPapers/2024/Poster/Vida.pdf)). Security-camera boards cannot be hardware-triggered, so the LED is the honest way to know when each frame was really exposed. No meteor network has published this exact arrangement. It is a design proposal, not a proven practice.

### Bright-event channel: an eighth "eye" and a light meter

Reserve a zenith port for the hybrid idea. The research-grade option is the IMX426 global-shutter USB3 camera behind a 1.3–1.4 mm fisheye, the exact published configuration. Its price is not stated ([Giancono et al. 2026](https://arxiv.org/html/2602.19447v1)). The low-cost experiment is the Raspberry Pi Global Shutter Camera (IMX296), at $50–64 and guaranteed in production to 2032 ([Raspberry Pi](https://www.raspberrypi.com/products/raspberry-pi-global-shutter-camera/); [SparkFun](https://www.sparkfun.com/raspberry-pi-global-shutter-camera.html)). It has not been tested on meteors, so it should be offered as a citizen-science experiment, not a specification. Next to that port, fit the photodiode radiometer from proposal three behind its own small window.

### Software and network fit

Each camera runs as its own RMS instance and receives its own GMN station code. GMN treats each camera as a station, and there is no published hardware-acceptance procedure beyond contacting the GMN team ([Raspberry Pi magazine](https://magazine.raspberrypi.com/articles/global-meteor-network); [GMN multi-camera page](https://globalmeteornetwork.org/wiki/index.php?title=Advanced_RMS_installations_and_Multi-camera_support)). That gives every buyer an instant home for their data and credit in GMN papers. The UK Fireball Alliance also accepts GMN cameras in its fireball response ([UKFAll](https://ukfall.org.uk/get-a-camera/)). Do not build on AllSky7 code. Its contributor licence grants the owner exclusive commercial rights and bars competing products ([allsky7_contrib](https://github.com/mikehankey/allsky7_contrib/blob/main/LICENSE.txt)). AllSky7 itself built its calibration and trajectories on Denis Vida's open RMS and WMPL ([Hankey et al. 2020 via x-mol](https://www.x-mol.com/paper/1268253560706461696)).

Recording everything from seven 1080p cameras at about 4 Mbit/s each comes to about 150 GB a night by my arithmetic. So keep RMS's detection-only archiving and size storage for a few weeks of raw backup.

### Price position

Sourced anchors bracket the market:

- A DIY GMN camera costs £200–300 ([UKFAll](https://ukfall.org.uk/get-a-camera/)).
- A pre-built GMN-style camera unit sold for €200 in 2022 ([Istrastream 2022](https://globalmeteornetwork.org/wp-content/uploads/2022/03/CJENIK_2022_Mar_15.pdf)).
- AllSky7 is about £1,200 ([UKFAll](https://ukfall.org.uk/get-a-camera/)).
- A single-fisheye Starlight Xpress Oculus costs about $1,300–1,500 ([B&H](https://www.bhphotovideo.com/c/product/1678071-REG/starlight_xpress_oculus_pro_150_oculus_pro_2_5mm_f_1_2.html)), and Alcor OMEA fisheyes cost $3,669–13,905 ([First Light](https://firstlightastro.com/collections/all-sky/products/omea-5m)).
- NASA caps a remote station at $3,000 ([NASA MEO 2023](https://ntrs.nasa.gov/api/citations/20230006409/downloads/NASA_all_sky_meteor_network_2023May12_v2.pdf)).

Current bare IMX291 board, f/0.95 lens and window-glass prices were not found. My rough, unsourced estimate is that a parts cost under about $1,000 is reachable for the seven-camera core without the eighth camera. That would let a kit undercut AllSky7 while adding GPS timing and a light meter. Validate it with real quotes before committing.

## Proposal two: a four-camera "window" unit for one slice of sky

Many backyards see one good patch of sky, not a hemisphere. The design answer is one rugged four-camera head that ships with **swappable lens plates**: a machined faceplate whose pockets set each camera's angle, plus a matching lens set. The camera boards, wiring, GPS clock and computer stay the same; only the plate and lenses change. The modes below use GMN-reported fields: 6 mm is about 54° × 30° and 8 mm about 40° × 22° on the IMX291 ([GMN 2025 report](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/); [Vida et al. 2021](https://arxiv.org/abs/2107.12335)). Block sizes and pixel scales are my arithmetic with modest overlap.

| Plate | Lenses and arrangement | Combined coverage | Pixel scale | Who it is for |
|---|---|---|---|---|
| Wide window | 4 × 6 mm in a 2 × 2 block | ~100° × 55° | ~1.7′/px | Limited view in one direction; light-polluted sites (Belgian GMN operators prefer 6 mm for fainter detections) |
| Balcony fan | 4 × 6 mm side by side | ~200° × 30° band | ~1.7′/px | Balconies and walls facing one side; a low-to-mid elevation strip |
| Detail window | 4 × 8 mm in a 2 × 2 block | ~75° × 42° | ~1.2′/px | Owners pairing with a neighbour for precise orbits |
| Fence (specialist) | 4 × 25 mm in a row (Luciole fence style) | ~65° × 10° | ~0.5′/px | Faint meteors, satellites; needs remote focusers |

The research supports each mode. Vida et al. place 1–2′/px systems in the class where deceleration becomes visible and radiant errors fall to about 0.1° ([Vida et al. 2020](https://ar5iv.labs.arxiv.org/html/1911.11734)). Luciole proves the 8 mm and 25 mm tiles on STARVIS 2 security cameras, with stellar limits of +8 and +10.5 ([Vida et al. 2024](https://amostech.com/TechnicalPapers/2024/Poster/Vida.pdf)). The SPA notes a 16 mm lens is about four times more precise than 3.6 mm but covers about 5% of the field ([SPA](https://www.popastro.com/meteor/observing-meteors-with-a-video-camera/)). If 4K boards qualify, one IMX585 behind an 8 mm lens gives about 70° × 43° at 1.25′/px by the components arithmetic. A future 4K four-camera head with roughly 4 mm lenses would then approach a half-sky unit, the same leap CAMS made when two 4K cameras replaced 16 older ones ([cams.seti.org](https://cams.seti.org/)).

Three design consequences follow from finer pixels:

- **Correct for the rolling shutter in software.** At about 1′/px, Kukić's threshold puts these cameras well inside the "must correct" zone ([Kukić et al. 2018](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2018/11/Kukic-et-al-2018-Rolling-shutter.pdf)).
- **Fit the GPS clock and LED fiducial from proposal one.** Finer astrometry is wasted if two stations disagree about time.
- **Protect against the Sun.** Longer focal lengths with fast apertures concentrate sunlight far more than a fisheye does. FLIR warns that removing an infrared-cut filter raises sensor-damage risk ([FLIR](https://flir.com/support-center/iis/machine-vision/knowledge-base/removing-the-ir-filter-from-a-color-camera)), and Galileo uses servo sunshades for the same reason ([Dominé et al. 2025](https://arxiv.org/html/2411.07956v1)). Aim the unit away from the Sun's path (northward in the Northern Hemisphere), and add a small servo flap that closes in daylight. Near midsummer at higher latitudes, the Sun rises and sets north of east and west, so the flap is cheap insurance.

The most important point about this unit is that **its value comes from its neighbours**. A single station cannot triangulate. A narrow window only produces orbits when another station watches the same volume of air from a convergence angle of 15° or more. Aim it 35–50° above the horizon at the 80 km height level over a region other cameras also see ([Vida et al. 2020](https://ar5iv.labs.arxiv.org/html/1911.11734); [MeteorNews 2017](https://www.meteornews.net/2017/05/02/variation-in-heights-of-cams-meteor-trajectories/)). GMN's online field-of-view planner exports Google Earth overlays for exactly this ([GMN wiki](https://globalmeteornetwork.org/wiki/index.php?title=Main_Page)).

That suggests a product idea well suited to your workshops: a **pair kit**. Two Detail-window units sold together, with a setup guide for siting them 50–100 km apart and aiming both at one shared volume, recreate the CAMS station-pair concept at citizen cost. With four cameras, the computer can be a Pi 5, GMN's recommended host. Four streams is a safer load than seven while the Pi 5's multi-camera limit remains unpublished ([GMN shopping list](https://globalmeteornetwork.org/wiki/index.php?title=Shopping_list_and_tools_needed)).

## Proposal three: add a light meter and a clock before a spectrograph

### Ranking the add-on sensors

The add-ons differ wildly in cost, maturity and how often they produce data. My ranking, drawn from the evidence below, is: GPS timing, then a photodiode radiometer, then a high-speed bright-event camera, then a cloud sensor, then a spectral camera, then radio and infrasound as optional community modules. Skip the rest for now.

| Module | What it adds | Cost evidence | Maturity | Recommendation |
|---|---|---|---|---|
| GNSS with PPS + LED fiducial | True frame times; cross-matching with radar, infrasound, satellites | MAX-M10S breakout £28.80–$45.95 | Proven (Luciole, DFN) | Standard in both products |
| Photodiode radiometer | Unsaturated light curve at 1 kHz+, flares, peak brightness | Under €100 in published build | Proven (EN, DFN, Buchan) | Standard in the dome, option for the window unit |
| High-frame-rate HDR camera | Imaged light curve −3 to −17 mag | IMX426 camera price unpublished; Pi IMX296 $50–64 | Published 2026 (IMX426); IMX296 untested | Dome zenith port; IMX296 as experiment |
| Cloud sensor (IR thermometer) | Tells software when the sky is clear, for flux and uptime | Low-cost parts | Widely used DIY, no meteor papers | Include if an open-air mount is possible |
| Grating spectral camera | Meteoroid composition (sodium, magnesium, iron) | 600 lines/mm grating $105–126 + one camera | Proven, low yield | Optional module |
| RTL-SDR radio receiver | Meteor counts day, night and through cloud | Cheap USB dongle | Proven (BRAMS) | Community add-on |
| Infrasound | Energy and timing of big fireballs | Raspberry Boom price not found | Proven for bright events | Partner with existing networks |
| ADS-B receiver | Aircraft truth set for false-positive rejection | Cheap USB dongle | Used by Galileo; not in meteor pipelines | Software experiment |
| Event camera / thermal / VLF | — | ~€5,000 (event); no meteor case | Exploratory or negative | Skip |

### Capturing maximum intensity: the radiometer comes first

Video and DSLR cameras alike saturate around magnitude −8. That is exactly where meteorite-dropping fireballs get interesting, because their flares record the meteoroid breaking apart ([Borovička et al. 2022](https://arxiv.org/pdf/2209.11186v1); [Colas et al. 2020](https://arxiv.org/pdf/2012.00616.pdf)). The cheapest fix is a radiometer: a single photodiode that measures total sky brightness many times a second.

Buchan et al. published an open design that costs **under €100** and uses common parts:

- a Hamamatsu S1337-1010BR photodiode;
- an ADL5304 logarithmic amplifier, which compresses ten decades of light so it does not saturate;
- a 24-bit ADS1255 converter running at 1,000 samples per second;
- an Arduino Micro.

It is designed for magnitude −4 to −20. It recorded a lightning strike over ten magnitudes without saturating, and was calibrated against the Sun and Moon ([Buchan et al. 2019](https://arxiv.org/pdf/1907.12807)). The authors themselves named GPS timing as the missing piece. A modern version on an RP2040 or ESP32 with the PPS input from proposal one is a natural open module, but that build is my inference and has not been published. The European network samples its radiometers at 5,000 Hz and uses them to reconstruct light curves that the cameras clip ([Borovička et al. 2022](https://arxiv.org/pdf/2209.11186v1)).

The design challenges are known ones:

- Streetlights flicker at 100/120 Hz, which Buchan's unit picked up, so sample well above that and filter it out.
- The Moon and twilight raise the background.
- A radiometer has no image, so the cameras must say which event it saw.

The radiometer pairs neatly with the space data. Ground stations cover magnitude −4 to about −14, where GOES takes over ([Rumpf et al. 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6427282)).

The imaged alternative is the high-frame-rate camera from proposal one. Its adaptive gain covers −3 to −17 and keeps the shape of the fireball, not just its total light ([Giancono et al. 2026](https://arxiv.org/html/2602.19447v1)). For the existing 8-bit security cameras, Luciole's trick of setting gamma to 0.45 stretches the usable brightness range at no cost ([Vida et al. 2024](https://amostech.com/TechnicalPapers/2024/Poster/Vida.pdf)).

### Spectroscopy: good science, few events, and the orientation problem

Meteor spectroscopy in practice is slitless. A transmission grating, a plate ruled with hundreds of fine lines that spreads light into a rainbow, sits directly in front of an ordinary camera lens. The moving meteor acts as its own slit ([Dubs 2022](http://meteorastronomie.ch/images/20220611_MeteorMeeting_MeteorSpectroscopy.pdf)). The main science is classifying meteoroids by their sodium, magnesium and iron lines and linking that to their orbits. AMOS's survey found far fewer sodium-poor and iron meteoroids among larger bodies than older surveys of smaller ones did ([Matlovič et al. 2019](https://ar5iv.labs.arxiv.org/html/1908.01565)).

Equipment and yields vary widely:

| System | Hardware | Brightness needed | Output |
|---|---|---|---|
| Spanish SMART | 500–1,000 lines/mm gratings on video cameras | Brighter than about −4 to −5 | — ([Madiedo 2014](https://link.springer.com/doi/10.1186/1880-5981-66-70)) |
| AMOS-Spec (image-intensified) | Intensified camera with grating | First-order spectra to about −1 | About 50 usable spectra a year from several professional sites ([Matlovič et al. 2019](https://ar5iv.labs.arxiv.org/html/1908.01565)) |
| CAMS spectral | 16 cameras with 1,379 lines/mm gratings | — | 1,005 spectra in about 14 months ([Beck et al. IMC 2024](https://imc2024.imo.net/presentations/4-Sunday/9.1%20Kutna%20Hora%202024_Beck.pdf)) |
| Japanese student build (2026) | IMX462 camera + grating on a Raspberry Pi 5 | — | 18 meteor spectra and light curves of over 1,200 meteors ([JpGU 2026](https://pub.confit.atlas.jp/en/event/jpgu2026/presentation/O12-P85)) |

The Japanese build is the closest analogue to your add-on.

The practical recipe is a second camera identical to a positional camera, with a 500–600 lines/mm blazed grating in front. That is what GMN once planned and what amateur leaders Bill Ward and Martin Dubs run ([Vida et al. 2021](https://arxiv.org/abs/2107.12335); [Dubs 2022](http://meteorastronomie.ch/images/20220611_MeteorMeeting_MeteorSpectroscopy.pdf)). An Edmund 600 lines/mm 25 mm grating costs about $105–126 ([Edmund Optics](https://www.edmundoptics.com/p/600-grooves-25mm-sq-287deg-blaze-angle-grating/10093/)). A free, MIT-licensed Python pipeline handles calibration with a laser pointer through to a finished spectrum ([meteor-spectrum-calibration](https://github.com/meteorspectroscopy/meteor-spectrum-calibration)). The popular Star Analyser 100 is designed for telescopes. My inference from the dispersion maths is that it spreads light too little for wide-field meteor work.

The catch is geometry. A spectrum is only clean when the meteor crosses the grating's ruling direction rather than running along it. That is why spectral networks run many cameras at different orientations. No study was found quantifying the yield gain. For your products, a spectral module is best sold as a one- or two-camera add-on for enthusiasts who accept a handful to a few tens of spectra a year at a backyard site. That figure is my extrapolation, not a sourced number. The European network's DSLR spectral units need fireballs brighter than −7 ([Borovička et al. 2019](https://ui.adsabs.harvard.edu/abs/2019pimo.conf...28B/abstract)).

### The rest: weather, radio, infrasound, aircraft, other phenomena

A cloud sensor is cheap and useful, but it has constraints:

- It compares sky and air temperature with an infrared thermometer such as the MLX90614 ([Lambermont](https://lambermont.dyndns.org/astro/weatherstation)).
- It cannot sit behind plastic.
- It needs a separate rain sensor ([Clarity manual](https://www.lulin.ncu.edu.tw/download/document/instrument/Misc/claritymanual.pdf)).

AMOS housings carry temperature, humidity and sky-brightness sensors ([Comenius AMOS](https://fmph.uniba.sk/en/microsites/daa/division-of-astronomy-and-astrophysics/research/amos)).

Radio forward scatter detects meteors day and night through cloud. Belgium's BRAMS network of 44 receivers now reconstructs trajectories from radio alone ([Balis et al. 2023](https://agupubs.onlinelibrary.wiley.com/doi/10.1029/2023RS007697)), and the 40–70 MHz band suits cheap RTL-SDR receivers ([RTL-SDR.com](https://www.rtl-sdr.com/detecting-meteor-radio-echoes-using-the-rtlsdr-usb-dongle/)).

Infrasound has proven itself for big fireballs ([arXiv 2610.24566](https://arxiv.org/html/2610.24566v1)). Raspberry Shake hardware and software are closed source, with commercial rights to shared data ([Raspberry Shake licence](https://raspberryshake.org/license/)). That argues for partnering with them rather than embedding their hardware.

ADS-B aircraft receivers gave the Galileo Project a free truth set of about 27,500 aircraft for calibrating detection efficiency ([Galileo 2025](https://arxiv.org/html/2506.00125v1)). No meteor pipeline uses ADS-B yet, so it is a software experiment.

Avoid VLF radio receivers: Western's two-year survey of more than 80 fireballs found "no definitive evidence" of VLF emission ([Sung et al. 2020](https://arxiv.org/abs/2002.03870)). Thermal infrared cameras are expensive, and they managed only about 36% aircraft detection efficiency in the Galileo array ([Dominé et al. 2025](https://arxiv.org/html/2411.07956v1)).

The dome already doubles as an instrument for "other aerial phenomena" without extra sensors. AllSky7's highlights include daylight fireballs, red sprites, aurorae and a satellite re-entry ([Molau et al. 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf)). Sprite science matches images to lightning data within about one second, which again rewards a GPS clock ([NASA NTRS](https://ntrs.nasa.gov/api/citations/20230017321/downloads/walkeraguday3.pdf)). Galileo's sobering lessons for anyone chasing unidentified objects are about 350 GB of data per day, hard multi-sensor synchronisation and low detection efficiency ([Galileo 2025](https://arxiv.org/html/2506.00125v1)). Build in timing and data triage before adding sensors.

## Getting units into backyards: licences, compliance and privacy

**Licensing.** The open-hardware family CERN-OHL v2 comes in strongly reciprocal (S), weakly reciprocal (W) and permissive (P) variants ([Wikipedia](https://en.wikipedia.org/wiki/CERN_Open_Hardware_Licence)). OpenFlexure uses CERN-OHL-S ([OpenFlexure](https://www.github.com/rwb27/openflexure_microscope)). A sensible split, worth confirming with a lawyer, is CERN-OHL for hardware, GPL-3.0 to match RMS for software, and CC BY for data and documentation. OSHWA certification is free self-certification, renewed yearly, and requires open documentation ([OSHWA](https://certification.oshwa.org/requirements.html)). Publishing the design in HardwareX requires files in an immutable archive such as Zenodo ([HardwareX template](https://zenodo.org/records/5078227/files/HardwareXTemplate_20210707.pdf)), which also gives scientists something citable.

**Distribution precedents.** AudioMoth shows how open science hardware scales. Group-buy rounds through GroupGets moved **over 30,000 units in four years** ([NSF PAR](https://par.nsf.gov/servlets/purl/10478417); [GroupGets](https://groupgets.com/audiomoth)). Safecast shows the fragility: its open kit vanished when the single kit maker stopped after five years ([Wikipedia: Safecast](https://www.wikipedia.org/wiki/Safecast)). OpenFlexure's team says it has not yet found a sustainable business model ([NLnet](https://nlnet.nl/project/OpenFlexure/interview.html)). The seeding models that work in this field are:

- UKFAll's permanent loans of FRIPON cameras to societies in gap areas ([UKFAll](https://ukfall.org.uk/get-a-camera/));
- GMN's funded camera run for schools each September ([GMN outreach](https://globalmeteornetwork.org/outreach/2/));
- BOCOSUR's school roofs ([Caldas et al. 2026](https://arxiv.org/html/2605.08917v1)).

GMN's own priority list (Brazil, Mexico, Southern Africa, the Mediterranean and western Scotland) is the obvious first map for donated units.

**Compliance.** In the US, a sold kit is not exempt from FCC rules. The exemption covers only units "not marketed, not constructed from a kit" and built five or fewer for personal use. A camera-plus-computer box needs a Part 15 Class B Supplier's Declaration of Conformity even when built from pre-certified parts ([eCFR Part 15](https://www.ecfr.gov/current/title-47/chapter-I/subchapter-A/part-15/subpart-A)). Quoted test costs run from about $660 to $2,500 ([JJR lab](https://www.jjrlab.com/news/how-much-does-fcc-part-15-b-certification-testing-cost.html)). In Europe, adding Wi-Fi brings radio cybersecurity rules that have applied since 1 August 2025 ([GOV.UK](https://www.gov.uk/government/publications/radio-equipment-regulations-2017/regulation-eu-202230-factsheet)). That is a good reason to ship wired-only. The Cyber Resilience Act's reporting duties started 11 September 2026, and its main obligations land on 11 December 2027 ([Goodwin](https://www.goodwinlaw.com/en/insights/publications/2026/09/alerts-lifesciences-technology-preparing-for-eu-cyber-resilience-act)). Selling to EU consumers also requires an EU-based responsible person under the General Product Safety Regulation ([European Commission GPSR Q&A](https://webgate.ec.europa.eu/safety/consumers/consumers_safety_gate/obligationsForBusinesses/documents/Q&A.pdf)). Whether low-light cameras fall under export controls was not settled in the research; check before shipping internationally.

**Privacy.** Under the EU court's Ryneš ruling, a home camera that captures public space, even partly, loses the household exemption from data-protection law ([Hogan Lovells](https://www.hoganlovells.com/en/publications/cctv-cjeu-narrows-the-scope-of-the-household-exemption)). The UK regulator says to point cameras away from neighbours' property ([ICO](https://ico.org.uk/for-the-public/domestic-cctv-systems/)). No meteor network publishes privacy guidance ([UKFAll](https://ukfall.org.uk/get-a-camera/); [RMS GitHub](https://github.com/CroatianMeteorNetwork/RMS)). That gives you a chance to lead. Raise the dome's lower edge above rooflines, ship a default mask below the horizon line, and print siting guidance in the manual.

## Conclusion

The research reframes the product. A meteor camera's scientific worth is set less by how much sky it sees than by three things a hardware builder controls: pixel scale, the honesty of its clock, and whether it shares a volume of air with a neighbour. That is why the most valuable gaps are physical. Flat windows and waste-heat defogging keep the optics clean. A GPS-driven LED in every camera's view puts a number on the timing error that left AllSky7 0.3 s adrift. A sub-€100 photodiode light meter recovers the peak brightness that every video camera clips at −8. None of these needs new science. They need a builder to package proven pieces into something a backyard owner can install in an afternoon.

The strategic implication is that openness is the differentiator, not hardware novelty. The only commercial multi-camera dome is closed and price-on-application. GMN supplies a free, peer-reviewed software and data home that any compatible camera can join tomorrow. Two developments will change the picture: the first published side-by-side qualification of a STARVIS 2 4K board on meteors, and the first validated low-cost high-speed bright-event camera. The first could shrink a seven-camera dome to four cameras. The second would make every backyard dome a hybrid observatory. Whoever publishes those qualifications openly will set the hardware baseline for the next wave of networks.
