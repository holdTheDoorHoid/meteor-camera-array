# AllSky7 / AllSky6 gap-filling pass, plus other backyard sky-camera products and amateur networks (researched 2026-11-26)

This pass follows `citizen_science_networks_and_products.md`. It avoids repeating that file's AllSky7 section except where a fact is corrected.

**Correction to the earlier notes.** The earlier file says a flux-density study "used 59 AllSky7 stations" and cites arXiv 2603.10778. That is a mis-citation. arXiv 2603.10778 is "The Desert Fireball Network Clear-Sky Survey" (Servis, Devillepoix, Sansom, Stevenson). It covers 33 DFN Nikon cameras and does not mention AllSky7 ([arXiv 2603.10778](https://arxiv.org/abs/2603.10778)). The 59-station figure comes from a 2023 Planetary Defense Conference contribution by Frühauf, Koschny and Heidegger (TU Munich). It says the AllSky7 network had about 80 stations in December 2022 and that the analysis used 59 stations and more than 45,000 events (search summary of [PDC 2023 slides](https://airdrive.eventsair.com/eventsairwesteuprod/production-atpi-public/745389fccea9420cb69082f5915b7f26); see also [TUM meteoroid-flux page](https://www.asg.ed.tum.de/en/lpe/research/meteoroid-flux)). The slides themselves were not opened.

## 1. Hardware by generation: AllSky6, AllSky7, AllSky7+

### Takeaway
There are three generations:
- **AllSky6 (2017):** six Sony IMX290 cameras with 4 mm f/1.2 lenses. Five sit on a pentagon 72 deg apart and one points at the zenith, all under a 250 mm acrylic dome.
- **AllSky7 (broad rollout 2020):** seven NetSurveillance NVT IP cameras with IMX291 sensors and 4 mm f/1.0 lenses. Five point near the horizon at about 25 deg altitude, and two point north and south at about 70 deg. Each records an HD stream and an SD stream at 25 fps.
- **AllSky7+ (2022):** adds an eighth camera with a fisheye lens for bright fireballs.

The "IMX290 vs IMX291" conflict is a generational difference, not an error. The allskycams.com product page still describes the six-camera hardware under an AllSky7 heading.

### Cited Findings
**Development history (primary source: Molau et al. 2022, ESA workshop slides, read in full)**
- Mike Hankey designed the original hardware in 2017. It was built privately, with "no public funding".
- "System started as AllSky6, but extended hardware tests in 2018 / 2019 lead to an upgrade to AllSky7 and a number of iterative improvements (incl. introduction of IMX-291 based cameras)."
- "Broad rollout based on a mature design started in Germany in 2020."
- "Upgrade to AllSky7+ in 2022 (additional fisheye camera for bright fireballs)." Photo captions: "Original AllSky6 2017", "Upgrade AllSky7 2020", "Upgrade AllSky7+ 2022".
- Source: [Molau, Kempf, Knöfel, Strunk, Hankey, "AllSky7 Fireball Network Europe", EU-ESA NEO Imminent Impactors workshop, Darmstadt, 12-14 Dec 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf)

**AllSky6 specification (from the allskycams.com products page)**
- Page title: "All Sky 6 Fireball Camera System". The product heading on the same page says AllSky7, so the page is internally inconsistent and evidently stale.
- Cameras: "Sony Starvis IMX290, 6 boards". Lens: "4mm f1/2", read as f/1.2.
- Field of view: "6x 80 Degree 'Part-Sky'".
- Geometry: five cameras 72 deg apart in a pentagon, plus one pointing straight up.
- Dome: 250 mm acrylic, on a custom-cut aluminium plate and enclosure.
- Moisture: a "micro-dehumidifier" prevents condensation on the dome. Heat is spread by fans, heat sinks and the aluminium plates. No heater is listed.
- Compute and storage: Qotom Q190S mini PC (Celeron J1900 quad-core 2.0 GHz, 8 GB RAM, 64 GB SSD, WiFi, dual NIC, serial port).
- Power: PoE injector included. Wattage is not stated.
- Video: 640x480 colour at 25 fps, plus 1920x1080 colour HD at 25 fps.
- The page says products come turnkey or as do-it-yourself kits, but it describes only the turnkey unit.
- Source: [allskycams.com/products](https://www.allskycams.com/products/index.html)

**AllSky7 specification (allsky7.net, the network's own page)**
- Seven NetSurveillance NVT cameras with the Sony STARVIS IMX291 sensor and 4 mm f/1.0 lenses.
- Field of view: "about 45x80°" per camera. Five cameras are horizontal at about 25 deg altitude; cameras 6 and 7 point north and south at about 70 deg. Together they cover the whole sky down to the horizon.
- Streams: SD 704x576 and HD 1920x1080, at 25 fps. Resolution "up to 25 pixel/°". Limiting magnitude "about 4 mag".
- The dome is painted silver outside and pale black inside, to cut reflections and heat gain. Each camera has a black paper baffle.
- PoE is distributed inside the dome by its own power supply and Ethernet switch. One CAT-6 cable runs to the base computer.
- The base computer is a barebone mini PC running Ubuntu. Storage capacity is not stated. Meteors are detected automatically at night only.
- Typical yield is about 5,000 meteors per year under central European conditions.
- Source: [allsky7.net](https://www.allsky7.net/)

**AllSky7 specification (independent restatement in a 2026 paper)**
- Same seven NVT/IMX291 cameras, 4 mm f/1.0 lenses and 25 fps.
- Field of view "about 40°×85°" per camera. Five cameras at "∼25°" inclination and two at "∼70°" north and south.
- Source: [Vierinen et al., arXiv 2605.29124 (HTML)](https://arxiv.org/html/2605.29124)

**Recording**
- "24x7 recording of 2x7 video data streams (HD & SD)". Detection runs asynchronously, at night only.
- Source: [Molau et al. 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf)

**AllSky7+ eighth camera**
- Molau et al. 2022 confirm a fisheye camera was added in 2022 ([Molau et al. 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf)).
- A search snippet from allsky7.net gives a 1.13 mm fisheye mounted on top, used for photometry and position of very bright fireballs. That text was not visible on the allsky7.net page fetched today ([allsky7.net, via search](https://www.allsky7.net/)). Its sensor and resolution were not found.

**Vendor-level description**
- Seven "HD Low Light Sony Starvis (starlight) IP cameras" with the Qotom Q190S PC, in an "outdoor, climate-controlled, weather-proof housing".
- "More Models are coming soon!" No named eight-camera or newer model is listed.
- Source: [allskycams.com](https://www.allskycams.com/)

**Conflicts and which source to trust**
- **f-number (f/1.2 vs f/1.0):** These describe different generations. allsky7.net and Vierinen 2026 (the AllSky7) both say f/1.0. Only the stale AllSky6 product page says f/1.2.
- **Field of view (45x80 vs 40x85 deg):** allsky7.net is the primary source. The Vierinen value is a secondary restatement. Treat both as nominal.

### Inferences
- **IMX290 vs IMX291.** These are closely related 1/2.8-inch 2 MP Sony STARVIS parts. My understanding is that the 291 is a lower-cost variant of the same pixel design, which would explain why the swap counted as an "iterative improvement" rather than a redesign. This comes from general knowledge, not a cited source.
- **Overlap.** If the 80 deg dimension is horizontal, five horizon cameras at 72 deg spacing overlap by about 8 deg in azimuth. The two 70 deg cameras each span about 45 deg of elevation. Centred at 70 deg, that is roughly 47.5-92.5 deg altitude, so they meet the horizon ring (about 2.5-47.5 deg if 45 deg tall) with little elevation overlap. Neither source gives an overlap figure.
- **What a new seven-camera dome competes against.** The incumbent is roughly "7 x 2 MP, 4 mm f/1.0, 25 fps, dual stream, PoE, single J1900 PC, ~4 mag limit". A J1900 recording 14 streams around the clock is the obvious compute bottleneck. Molau's slides say "overall system architecture is undergoing a major revision".

### Gaps
- Not found anywhere: housing dimensions and material for the AllSky7 (a dome is mentioned; size and whether it is glass or acrylic are not given for the seven-camera version), heater details, power draw in watts, PoE class, storage size beyond the 64 GB SSD, the fisheye camera's sensor, and the exact AllSky7+ geometry.
- No eight-camera or newer model announced in 2023-2026 was found beyond the 2022 AllSky7+.
- IMO's products page (imo.imo.net/products), which carries AllSky6 text, returned HTTP 503.

## 2. Price, manufacturer, sellers, lead times, running cost

### Takeaway
There is no published price. allskycams.com gates pricing behind an application form, sells only to people who join the network and accept its terms, and says systems are "in high demand and short supply". The only number on the site is "Starting at as low as $700" for the product line, which is not stated to be the AllSky7 price.

### Cited Findings
- The Buy Now page lists no price, variants, shipping, lead time or running cost. It says: "For more information, pricing, terms and conditions and current availability, please fill out the form below." Systems go only to people who join the network and agree to its terms on acceptable use, data sharing and meteorite recovery. The form asks where you will operate and your astrometry background. — [allskycams.com/buynow](https://www.allskycams.com/buynow/index.html) (fetched 2026-11-26)
- "Starting at as low as $700." — [allskycams.com](https://www.allskycams.com/) (fetched 2026-11-26)
- AllSky7 "was invented and developed by Mike Hankey over a period of seventeen years". The site is maintained by Mike Hankey, LLC, and Vincent Perlerin is co-developer. — [AMS, "A New Home for Fireballs", Oct 2026](https://www.amsmeteors.org/2026/10/a-new-home-for-fireballs/)
- **European supply.** Molau's 2022 organisation chart lists "EU Camera Assembly / Onboarding" under S. Molau. Cameras for Europe appear to be assembled by the AKM-based core team rather than sold through a commercial reseller. — [Molau et al. 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf)
- **Funding.** The network runs a camera donation programme: the donor owns the camera and a contract is required (established in the earlier notes). Donations earmarked "AllSky7" go toward network expansion. — [allsky7.net station page](https://www.allsky7.net/index.html?station=AMS92)

### Inferences
- The "$700" is most likely a kit or entry price from the AllSky6 era, not today's seven-camera turnkey price. Do not quote it as the AllSky7 price.

### Gaps
- No US or EU price for 2025-2026 (kit or assembled), no lead time, no named European reseller, and no running-cost figure (electricity, cloud fees) was found. Asking allskycams.com or Sirko Molau directly is the only route found.

## 3. Network size, governance and the AMS relationship

### Takeaway
The best dated figures:
- Dec 2022: about 80 cameras in Europe plus a few independent ones in Norway (Molau), or about 90 in the same ESA talk according to a search summary.
- Feb 2025: more than 30 systems in northern Germany alone.

Germany, Hungary and Benelux are "fully covered", and there are US stations too. The European arm is run by volunteers from Arbeitskreis Meteore e.V. (AKM) under written network Terms & Conditions. AllSky7 is co-ordinated worldwide by Hankey and feeds the AMS fireball program.

### Cited Findings
**Network size**
- "Currently ~80 cameras deployed in Europe, plus a few independent systems in Norway." DE, HU and BeNeLux are "fully covered, now focusing on other countries". Target spacing is about 100-150 km. — [Molau et al., Dec 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf)
- About 80 stations in December 2022; 59 used in the PDC 2023 flux analysis. — [PDC 2023 slides, search summary](https://airdrive.eventsair.com/eventsairwesteuprod/production-atpi-public/745389fccea9420cb69082f5915b7f26)
- **Conflicting count.** A search summary of the same ESA talk said "about 90 stations". The PDF text extracted directly says "~80 cameras deployed in Europe". The PDF is authoritative.
- By February 2025, more than 30 AllSky7 camera systems were operating in the northern half of Germany and adjacent regions. The 19 Feb 2025 Falcon 9 re-entry was recorded at 17 AllSky7 sites. — [Pure and Applied Geophysics 2026, seismoacoustic Falcon 9 paper (search summary)](https://link.springer.com/article/10.1007/s00024-026-04106-9)
- The same Falcon 9 event appeared in 43 meteor-camera videos (AllSky7, mostly Germany, plus UK AMS101 and Belgium AMS67). — [arXiv 2605.29124](https://arxiv.org/html/2605.29124)
- **US stations.** The AllSky7 site has US state pages, e.g. Iowa. — [allsky7.net/?country=US-IA](https://allsky7.net/?country=US-IA)
- Hungary had five AllSky7 stations (AMS18, 71, 72, 97, 98), deployed from mid-2021. — [arXiv 2402.09578](https://arxiv.org/html/2402.09578v1)
- ESA's AMS82 station in Cáceres, Spain, is part of the network. — [ESA, Nov 2025](https://www.esa.int/ESA_Multimedia/Videos/2025/11/Bright_fireball_spotted_by_ESA_s_meteor_detection_station_in_Caceres_Spain)

**Governance (Molau et al. 2022)**
- The European sub-network was started in spring 2020 by "a team of three amateur astronomers" in Germany.
- Role split:
  - Molau: EU assembly, onboarding, homepage.
  - Hankey: worldwide co-ordination, hardware design, software development.
  - Knöfel: publication, monitoring, archive.
  - Kempf: support and maintenance, software updates.
  - Strunk: data maintenance.
- The authors are affiliated with Arbeitskreis Meteore e.V. and the American Meteor Society.
- Terms & Conditions were agreed in 12/2020 and act "like a constitution". They cover purpose, joining and leaving, rights and duties, copyright, remote system access requirements and liability.
- The AllSky7 Meteorite Working Group was founded in 2022 with its own T&C.
- Communication runs through groups.io lists (german, english, support, coreteam, announcements) and a Zoom "Regular's Corner" every 6-8 weeks.
- Sources: [Molau et al. 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf). The current T&C are v1.2, dated 2021-11-28 ([allsky7.net](https://www.allsky7.net/)).
- AKM is a German non-profit founded in 1990 and based in Potsdam. Its members organise the European AllSky7 network, whose stations are run by private individuals, observatories and research institutions. — [de.wikipedia Arbeitskreis Meteore](https://de.wikipedia.org/wiki/Arbeitskreis_Meteore)

**AMS relationship**
- AllSky7 "operates in collaboration with the AMS and regional observing groups". It was built to serve the AMS fireball program.
- Since the AMS site rebuild (announced 5 Oct 2026, after an early-September 2026 cyber attack on the server hosting amsmeteors.org and imo.net), AllSky7 camera data confirm and enrich eyewitness fireball reports in the new Fireball Event Viewer.
- David Meisel (AMS Executive Director 1973-2023, co-author of the 2020 paper) died in August 2025.
- Source: [AMS, "A New Home for Fireballs"](https://www.amsmeteors.org/2026/10/a-new-home-for-fireballs/)

### Inferences
- The network is a hybrid. The design, software and central cloud are controlled by one person and his LLC, while regional operations are volunteer-run under a member constitution. A new open design would mainly differ in the ownership of software and hardware IP, not in the volunteer model.

### Gaps
- No 2025-2026 network-wide station or country count was found. The live map on allsky7.net is interactive and gives no total.
- No current US station count was found.

## 4. Software, licence, data ownership, data access and calibration

### Takeaway
The main AllSky7 software is not public. The `mikehankey/amscams` repository returns 404 (private or deleted). The only public AllSky7 repository is `allsky7_contrib`, which holds just a draft contributor licence. That licence gives the project owner exclusive commercial rights, allows non-commercial use only, and includes a non-compete clause. AllSky7 is therefore source-unavailable and not open source. Calibration and trajectory solving were originally built on Denis Vida's open-source RMS and WMPL.

### Cited Findings
**Code availability (checked with the GitHub API on 2026-11-26)**
- `https://github.com/mikehankey/amscams` returns HTTP 404 ([GitHub](https://github.com/mikehankey/amscams)).
- Mike Hankey's public repositories:
  - `allsky7_contrib` (licence "Other", last pushed 2024-09-28)
  - `fireball_camera` (GPL-3.0, last pushed 2018-12-20; client-side files for the older AMS fireball camera programme)
  - `cvinfo.org` (MIT)
  - `OpenCV`
- Sources: [github.com/mikehankey](https://github.com/mikehankey); [fireball_camera](https://github.com/mikehankey/fireball_camera)

**The `allsky7_contrib` LICENSE.txt ("AllSky7 Contributor License Agreement (AS7-CLA v1)")**
- It calls itself "a default GPT generated license. This still needs discussion, review and revsion."
- Contributors grant "the Project Owner (AllSky7) an exclusive, perpetual, worldwide license to use, modify, distribute, and commercialize the contributions".
- The public may "use, copy, modify, and distribute the contributions solely for non-commercial purposes".
- "Only the Project Owner (AllSky7) holds the rights to use the contributions for commercial purposes."
- A non-compete clause bars using the contributions "to create, market, or sell a competing product or service".
- Source: [allsky7_contrib LICENSE.txt](https://github.com/mikehankey/allsky7_contrib/blob/main/LICENSE.txt)

**Third-party code**
- A third-party TensorFlow meteor-detection model for AllSky7 by Dennis Chicaiza is Apache-2.0. — [Dennis19075/allskynet-meteor-detector-by-allskycams](https://github.com/Dennis19075/allskynet-meteor-detector-by-allskycams)

**Pipeline**
- The station PC runs "a home-made data processing pipeline": recording, detection, astrometry and photometry, ML-based object identification, then manual inspection.
- Data go to "a central cloud host" for archiving, multi-station matching, trajectory and orbit calculation, and publishing.
- Source: [Molau et al. 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf)

**Calibration and trajectories**
- The 2020 paper says calibration and trajectory solving draw on Denis Vida's open-source RMS and WMPL. Trajectory-to-orbit was still partly in beta.
- Paper details: Hankey, Perlerin, Meisel, "The all-sky-6 and the Video Meteor Archive system of the AMS Ltd", Planetary and Space Science 190, Oct 2020 (online 3 June 2020), DOI 10.1016/j.pss.2020.105005.
- Sources: [x-mol abstract](https://www.x-mol.com/paper/1268253560706461696); [karmaka.de](https://karmaka.de/?p=22180). ScienceDirect returned 403, so the full text was not read.

**Photometry**
- The Hungarian group says AllSky7 provides "calibrated astrometry" but its sites do no calibrated photometry. — [arXiv 2402.09578](https://arxiv.org/html/2402.09578v1)

**Data ownership and access**
- Copyright stays with the camera owner. Use is non-commercial and requires attribution to the network, the owner and the copyright holder.
- Remote system access requirements are part of the T&C.
- Sources: [allsky7.net](https://www.allsky7.net/); [Molau et al. 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf)
- Researchers do get access in practice. Vierinen et al. obtained 43 operator videos, credited operators by station code, and re-released the optical data on Zenodo (doi 10.5281/zenodo.20070800). — [arXiv 2605.29124](https://arxiv.org/html/2605.29124)

### Inferences
- Because the software is closed, an open seven-camera dome cannot reuse AllSky7 code. Building on RMS/WMPL (which AllSky7 itself borrowed) is the clean path.
- The non-compete clause in the contributor licence would bind anyone who contributes code. Designers of the open dome should avoid contributing to AllSky7 repositories.

### Gaps
- The text of the "community licence" for the station software itself was not found. The CLA above covers contributions only.
- No formal researcher data-access policy was found beyond the T&C and case-by-case operator co-operation.

## 5. Published performance and meteorite recoveries

### Takeaway
Measured performance:
- Limiting magnitude about +4.
- Lens-model fit residuals about ±1/4 pixel (with roughly 100 stars per video).
- Line-of-sight miss distances of 150 m (67th percentile) and 480 m (95th percentile) for the Falcon 9 re-entry.
- Timing within 0.3 s of GPS, using NTP with an unknown exposure offset.

The Hungarian comparison found AllSky7 meteor counts falling steadily over about 800 days because of software screening changes. It judged the data less suitable for statistics than MetRec video.

Fireballs credited with AllSky7 or AllSky6 data: Flensburg 2019 (AllSky6, the only dedicated camera), Kindberg 2020, Winchcombe 2021, Ribbeck/2024 BX1 2024, and Koblenz 2026.

### Cited Findings
**Comparison paper (arXiv 2402.09578): AllSky7 vs MetRec video vs DSLR in Hungary, 2020-2023**
- Average limiting magnitude about 4 mag.
- Monthly counts fell "during the first ∼800 days after deployment" at all stations except possibly AMS72.
- The decline is not explained by weather (AMS18 and the MetRec camera HUKON share a site).
- The developer attributed it to a screening change: minimum track points rose from "at least three" to "at least 5". The AI screener "sometimes" misses faint and short meteors. Aircraft must be removed by eye.
- Conclusion: AllSky7 data are "less suitable for statistical studies than those from the MetRec-based cameras".
- Source: [arXiv 2402.09578 (HTML)](https://arxiv.org/html/2402.09578v1)

**Falcon 9 re-entry, 19 Feb 2025 (arXiv 2605.29124, Vierinen et al.)**
- 43 videos, of which 15 were calibrated and triangulated. The UK camera AMS101 could not be calibrated because no stars were visible.
- About 100 stars per calibrated video. Lens-model residuals "around ±1/4 pixel" (AIDA_tools).
- Videos were sampled once per second. Line-of-sight miss distance was 150 m (67th percentile) and 480 m (95th percentile).
- Timing comes from network time (NTP). The offset between frame timestamp and exposure is "not well known". A GPS-synchronised LED blinker showed AllSky7 timing is "at most 0.3 seconds offset from GPS time" (Kastinen et al. 2025).
- Recommended fixes: optical timing fiducials, or firmware accepting a GPS or NTP timestamp.
- Source: [arXiv 2605.29124](https://arxiv.org/html/2605.29124)

**PDC 2023 flux study (TU Munich)**
- 59 stations and more than 45,000 events. The flux density came out "in the region of literature values" using assumed limiting magnitudes. Magnitude dependence of the collecting area was left for future work.
- Source: [PDC 2023 slides (search summary)](https://airdrive.eventsair.com/eventsairwesteuprod/production-atpi-public/745389fccea9420cb69082f5915b7f26)

**Flensburg, 12 Sep 2019**
- Daytime fall; the trajectory used one AllSky6 camera at Herford (about 1 s of the bolide, seen through a gap in cloud) plus three casual videos.
- A 24.5 g stone was found the next day. Fragmentation occurred at 46-37 km.
- Sources: [Borovička et al. 2021, M&PS, arXiv 2101.02177](https://arxiv.org/pdf/2101.02177); [ADS](https://ui.adsabs.harvard.edu/abs/2021M&PS...56..425B)

**Kindberg, 19 Nov 2020, about 03:47 UT**
- Recorded by AllSky7, FRIPON and the European Fireball Network.
- An eMeteorNews analysis used four AllSky7 records, including Seysdorf (Germany) and Salzburg (Austria). Average speed about 13 km/s over more than 23 s. Strong deceleration meant only the first 3 s were usable for the orbit.
- A 233 g L6 chondrite breccia was found on 4 July 2021.
- Sources: [eMeteorNews](https://emeteornews.net/2020/12/13/possible-meteorite-fall-in-austria); [IMO](https://www.imo.net/?p=14029); [Uni Münster](https://www.uni-muenster.de/Planetology/en/ifp/Kindberg-Meteorit.html)

**Molau 2022 "Highlights" slide**
- Flensburg Meteorite (2019), Winchcombe Meteorite (2021), Kindberg Meteorite (2022), daylight fireballs, a meteor cluster, red sprites, aurorae and a satellite re-entry.
- The slide dates Kindberg 2022; the fall was 2020 and the find 2021.
- Source: [Molau et al. 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf)

**Ribbeck / 2024 BX1, 21 Jan 2024**
- The bolide was recorded by "dedicated instruments of the European Fireball Network and the AllSky7 network". Hankey is a co-author.
- Entry speed 15.20 km/s, absolute magnitude -14.4, estimated entry mass 140 kg. Aubrite meteorites.
- Molau's station AMS16 (Ketzür) captured it.
- Sources: [Spurný et al. 2024, A&A, arXiv 2403.00634](https://arxiv.org/abs/2403.00634); [search summary](https://www.researchgate.net/profile/Sirko-Molau)

**Koblenz, 8 Mar 2026**
- Press reports say the AllSky7 network filmed the fireball before fragments hit Koblenz-Güls. The fragments are probable chondrites. The Wikipedia page does not mention AllSky7.
- Sources: [Live Science](https://www.livescience.com/space/meteoroids/falling-meteorite-smashes-hole-in-roof-of-german-house-after-spectacular-fireball-explosion-over-europe); [Wikipedia](https://en.wikipedia.org/wiki/2026_Koblenz_meteor)

**Portugal bolide, Nov 2025**
- Tracked from 97 km to 43 km by ESA's AllSky7 station AMS82 (Cáceres). — [ESA](https://www.esa.int/ESA_Multimedia/Videos/2025/11/Bright_fireball_spotted_by_ESA_s_meteor_detection_station_in_Caceres_Spain)

**UK**
- The UK Fireball Alliance counts NEMETODE and AllSky7 among the networks it uses for rapid fireball response. — [UKFall, MetSoc 2025 abstract](https://www.hou.usra.edu/meetings/metsoc2025/pdf/5286.pdf)

### Inferences
- **Timing.** The 0.3 s clock offset matters a great deal for an incumbent. At 25 fps it is about 7 frames, and at 15-70 km/s it is several to about 20 km of along-track error between stations. A GPS-PPS-disciplined timestamp is a clear, citable improvement for a new design.
- **Astrometry.** ±1/4 pixel at about 25 px/deg is roughly 0.6 arcmin in lens-model fit. This is a calibration residual, not an end-to-end astrometric error.

### Gaps
- No AllSky7 involvement was confirmed for Elmshorn 2023, Ischgl, Antonin, or the New Zealand 2024-2025 falls. Searches returned nothing linking them.
- The Hankey 2020 paper's own performance figures were not read (paywall returned 403).
- The Kastinen et al. 2025 timing study was not located directly.
- No IMC proceedings or WGN papers giving AllSky7 astrometric precision in arcseconds were found.

## 6. Operator experience and criticisms

### Takeaway
The only citable AllSky7-specific criticisms are from the Hungarian paper (software-driven loss of detections, AI misses, manual aircraft removal, software "still under continuous development") and the Vierinen paper (unknown exposure-time offset, up to 0.3 s clock error). No AllSky7-specific forum reports on condensation, dome ageing, camera failures or sun damage were found. Generic all-sky dome condensation advice is plentiful.

### Cited Findings
- Software issues as above. — [arXiv 2402.09578](https://arxiv.org/html/2402.09578v1)
- Timing issues as above. — [arXiv 2605.29124](https://arxiv.org/html/2605.29124)
- **Design-level moisture and heat handling.** AllSky6 uses a micro-dehumidifier, fans and heat sinks ([allskycams products](https://www.allskycams.com/products/index.html)). AllSky7 paints the dome silver outside and black inside against heat gain ([allsky7.net](https://www.allsky7.net/)).
- Molau noted in 2022 that the "overall system architecture is undergoing a major revision". — [Molau et al. 2022](https://indico.esa.int/event/422/contributions/7312/attachments/5088/8038/S4_P2_Molau.pdf)
- **Generic all-sky dome lessons (not AllSky7):**
  - Internal condensation comes from moist air drawn in through unsealed bases.
  - Desiccant is replaced at each service visit.
  - A dew heater can make internal condensation worse.
  - A failed circulation fan led to frost inside a dome.
  - Sources: [Stargazers Lounge dew thread](https://stargazerslounge.com/topic/250320-lots-of-dew-in-all-sky-camera-dome/); [Stargazers Lounge Oculus condensation](https://stargazerslounge.com/topic/325447-oculus-all-sky-camera-and-dome-condensation-problem/); [AllskyTeam discussion #3843](https://github.com/AllskyTeam/allsky/discussions/3843); [Starlight Cascade blog](https://starlightcascade.ca/blog/2011/12/allsky-camera-and-fall-issues/)

### Inferences
- Operator complaints probably sit on the members-only groups.io lists (english@, support@), which are not publicly indexed.

### Gaps
- groups.io, Reddit, Cloudy Nights and Facebook were not reachable or held no AllSky7 threads in search. No IMC talk on AllSky7 failure modes was found.

## 7. Other backyard sky-camera products and amateur networks

### Takeaway
None of the commercial all-sky cameras is a meteor-science instrument in the AllSky7 sense:
- Alcor OMEA is a high-end single-fisheye camera at $3.7k-13.9k.
- Starlight Xpress Oculus and the ZWO/QHY/Player One cameras are single-sensor fisheyes for cloud and aurora monitoring.
- Moonglow is discontinued.
- Sky360 is a stalled open-source UAP project.

The amateur networks split into three groups: older analog Watec+UFOCapture networks (SonotaCo, early NEMETODE, CAMS, BRAMON using Samsung SCB-2000), IMX291 Raspberry Pi/RMS networks (GMN and its affiliates), and single-fisheye fireball networks (Spalding/SkySentinel, Cloudbait).

### Cited Findings: products

**Alcor System OMEA**
- Single 180 deg fisheye cameras.
- Current dealer prices (First Light Astronomy, several shown sold out, accessed Nov 2026): OMEA 3C $3,669, OMEA 5M $5,888, OMEA 9M $13,905.
- The 5M runs at 15 fps over USB 3.0. The 9M is listed at 31.7 MP with a -35 to +45 °C operating range.
- Exposure from 32 µs; the vendor markets it for meteors and fireballs, but it is effectively a still-image camera.
- Dealer spec sheets conflict on 9M resolution (4.5 MP vs 31.7 MP).
- Sources: [First Light OMEA 5M](https://firstlightastro.com/collections/all-sky/products/omea-5m); [OMEA 9M](https://firstlightastro.com/products/omea-9m); [OMEA 3C](https://firstlightastro.com/products/omea-3c); [Astronomy.com review](https://www.astronomy.com/observing/alcor-systems-omea-all-sky-camera/); [telescopes.net](https://telescopes.net/alcor-all-sky-camera-omea-9m-28mp-color-camera.html)

**Starlight Xpress Oculus**
- See the earlier notes: about $1,280-1,520, 2.5 mm f/1.2 fisheye.
- A known condensation thread exists. — [Stargazers Lounge](https://stargazerslounge.com/topic/325447-oculus-all-sky-camera-and-dome-condensation-problem/)

**ZWO, Player One, QHY**
- ZWO ASI676MC colour all-sky camera: CAD 506 on sale (regular CAD 559) at Ontario Telescope; $489 at Astronomy Plus. The ASI676MM was $449 (earlier notes).
- Player One 2.5 mm all-sky lens kit: CAD 96.60.
- Sources: [Ontario Telescope](https://ontariotelescope.com/all-sky-camera/); [Astronomy Plus](https://astronomyplus.com/collections/cameras?page=2)
- No dedicated QHY all-sky product price was found. Sky360 uses the QHY183 with QHY's SDK ([sky360lib](https://github.com/Sky360-Repository/sky360lib)).
- These are USB still or video cameras behind one fisheye. Their per-pixel scale (around 0.1 deg/px) and frame rates are well short of a 25 fps multi-camera meteor array (inference).

**Moonglow Technologies All Sky Cam**
- Sony Super HAD CCD II analog camera in a glass dome, PAL or NTSC.
- Discontinued in October 2015; Astroshop lists it as no longer available.
- Sources: [moonglowtech.com](http://www.moonglowtech.com/products/AllSkyCam/); [Astroshop](https://www.astroshop.eu/cameras/moonglow-all-sky-camera-pal-version/p,22931)

**Thomas Jacquin allsky and indi-allsky (DIY)**
- Jacquin's allsky (github.com/thomasjacquin/allsky, now maintained by AllskyTeam) is time-lapse software.
- indi-allsky (aaronwmorris) adds meteor, plane and satellite detection using OpenCV edge detection and a Hough line transform, with masks. It supports the Raspberry Pi HQ camera (IMX477) and ZWO/INDI cameras, and runs on a Pi 5.
- One builder found the HQ camera "not as sensitive" as dedicated all-sky cameras.
- Suitability: good for fireballs and outreach, but line detection on exposures several seconds long gives no velocity information (inference).
- Sources: [indi-allsky](https://github.com/aaronwmorris/indi-allsky); [Gord Tulloch review](https://www.gordtulloch.com/2023/01/06/indi-allsky-software-review/); [astroisk Pi 5 guide](https://astroisk.nl/blog/2024/12/18/install-indi-allsky-on-a-raspberry-pi-5/); [kloppenborg.net](https://kloppenborg.net/blog/all-sky-camera/initial-tests/)

**Sky360**
- Open-source UAP and sky-observation station: a fisheye camera (QHY183) plus a robotic "cyclop" part, with OpenCV and OpenMCT.
- Build docs are marked TBD and Docker images were last updated about 2-3 years ago, so the project looks inactive.
- Sources: [Sky360 GitHub](https://github.com/Sky360-Repository/sky360); [cyclop2 Codeberg](https://codeberg.org/Sky360/cyclop2); [Docker Hub](https://hub.docker.com/r/sky360/cyclop)

**Watec 902H2 + UFOCapture**
- Watec-902H2 Ultimate analog CCD cameras with fast (f/1.2) lenses. CAMS sites run about 20 per site with a stellar limiting magnitude of about +5.4.
- UFOCapture is motion-triggered, keeps a frame buffer of up to 10 s, and needs manual review.
- No current Watec 910HX price or availability was found.
- Sources: [NASA ASGARD vs UFOCapture comparison](https://ntrs.nasa.gov/api/citations/20110015758/downloads/20110015758.pdf); [SonotaCo samples](https://sonotaco.com/sample/meteor/index.html); [Dunsink](https://www.dunsink.dias.ie/citizen-science/meteors/)

### Cited Findings: networks

- **NEMETODE (UK and Ireland).** Dunsink's 2016 cameras were Watec analog units feeding UFOCapture PCs. Its 2019-2020 systems are IMX291 Raspberry Pi units from the Croatian Meteor Network and GMN. NEMETODE is part of UKFall's rapid-response effort. — [Dunsink](https://www.dunsink.dias.ie/citizen-science/meteors/); [UKFall MetSoc 2025](https://www.hou.usra.edu/meetings/metsoc2025/pdf/5286.pdf). nemetode.org failed with a TLS error, so no network-wide camera count was found.
- **SonotaCo (Japan).** Began as a user forum for UFOCapture. The 2007-2008 catalogue drew on 240,000 single-station observations by more than 100 cameras at 25 stations. — [WGN 37:2 (2009)](https://articles.adsabs.harvard.edu/pdf/2009JIMO...37...55S)
- **BRAMON (Brazil).** Typical station: Samsung SCB-2000 (Sony Super HAD 1/3-inch CCD, 0.05 lux). The SCB-2000 is discontinued, and the IMX291 is suggested as a replacement. Station counts: 93 stations in 20 states (Revista Brasileira de Ensino de Física) vs 130 stations covering about 1.3×10⁶ km² (Springer); the difference reflects different dates. 7 stations do spectroscopy. — [SciELO RBEF](https://www.scielo.br/j/rbef/a/y8bqvjMGccgDGhHrWG54NYS/?lang=pt); [Springer EMP 2023](https://link.springer.com/article/10.1007/s11038-023-09549-x); [BRAMON tutorials](https://www.bramonmeteor.org/bramon/en/suporte/tutoriais/)
- **EXOSS (Brazil).** Citizen-science network of 56 stations in 13 states (date not given in the source). — [SciELO RBEF](https://www.scielo.br/j/rbef/a/y8bqvjMGccgDGhHrWG54NYS/?lang=pt)
- **EDMOND.** An aggregated European database merging several video networks' data (including the IMO Video Meteor Network). It is not an observing network itself. — [Dunsink / search summary](https://www.dunsink.dias.ie/citizen-science/meteors/)
- **German "AllSky Kamera Netzwerk".** In practice this is the AKM-run European AllSky7 network (section 3). AKM also runs the older video work. — [de.wikipedia AKM](https://de.wikipedia.org/wiki/Arbeitskreis_Meteore)
- **Spalding Allsky Camera Network / SkySentinel (US).** Developed by Richard E. Spalding and now a joint Florida Institute of Technology and SkySentinel LLC programme. Some nodes are a USB webcam plus Raspberry Pi plus GPS. Data are free at goskysentinel.com. It was used in the 2016 Arizona and 2021 Florida bolide analyses. — [goskysentinel.com](https://goskysentinel.com/); [MNRAS 2019 Arizona bolide](https://arxiv.org/html/1801.05072); [FIT thesis](https://repository.fit.edu/cgi/viewcontent.cgi?article=1457&context=etd)
- **Cloudbait Observatory (Guffey, Colorado).** Chris Peterson's all-sky meteor cameras, part of a Colorado fisheye network with the Denver Museum of Nature and Science. They recorded a magnitude -18 fireball in 2008. Current status was not verified. — [Universe Today](https://www.universetoday.com/articles/exploding-colorado-fireball-100-times-brighter-than-the-moon-video); [Colorado Central Magazine](https://www.coloradocentralmagazine.com/searching-the-night-sky/)
- **Fireballs in the Sky (Australia).** A Curtin University / Desert Fireball Network smartphone app for eyewitness reports, not a camera network. — [Curtin](https://www.curtin.edu.au/news/media-release/new-app-helps-the-hunt-for-meteorites/)
- **Lowell Observatory CAMS.** CAMS uses Watec 902H2 Ultimate arrays of about 20 cameras per site with a limiting magnitude of about +5.4 ([CAMS](https://cams.seti.org/)). No Lowell-specific details were found.

### Inferences
- The only products in AllSky7's niche (multi-camera, 25 fps, full-hemisphere, network-integrated) are AllSky7 itself and DIY multi-RMS-camera clusters. A seven-camera open dome would have no commercial open competitor.

### Gaps
- No current network-wide counts for NEMETODE, the IMO Video Meteor Network, Lowell CAMS or Cloudbait.
- No Watec 910HX price, no QHY all-sky price, no Moonglow successor, no Sky360 release date.
