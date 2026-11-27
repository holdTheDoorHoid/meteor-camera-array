# Citizen-science, amateur and open-hardware meteor camera networks and commercial products (as of late 2026)

Scope note: coverage is strongest for GMN and AllSky7. Several items in the brief (UKMON detail, NEMETODE, BRAMON, EXOSS, EDMOND, SonotaCo, Sky Sentinel, Cloudbait, NMMA, Lowell CAMS, Moonglow, QHY, Player One, Watec, operator complaints) were NOT researched to a citable level and are listed under Gaps. Nothing below is invented; unconfirmed items are marked.

## 1. Global Meteor Network (GMN) and the RMS station

### Takeaway
GMN is the largest open citizen network: about 1,600 cameras installed in 45 countries, with 1,365 operating and contributing orbits in 2025 (2.85 million orbits to date). Standard station is a Raspberry Pi 4/5 plus a roughly 200 EUR / 250 USD IMX291 PoE IP camera and a 4 mm f/0.95 lens, running GPL-3.0 software; data are CC BY 4.0. Any new camera hardware must in practice emulate the RMS pipeline (FF/FR files, CALSTARS, FTPdetectinfo, platepar) and get a station code from the GMN team.

### Cited Findings
Size and growth
- EGU 2026 and EPSC 2026 abstracts say GMN operates about 1,600 calibrated video cameras in 45 countries. — [EGU26-13947](https://meetingorganizer.copernicus.org/EGU26/EGU26-13947.html); [EPSC2026-92](https://meetingorganizer.copernicus.org/EPSC2026/EPSC2026-92.html)
- GMN 2025 annual report (eMeteorNews, 6 Feb 2026): active cameras with paired meteors per year: 2018: 6; 2019: 76; 2020: 172; 2021: 390; 2022: 700; 2023: 1,066; 2024: 1,213; 2025: 1,365. 1,621 cameras have contributed since 2018; 254 decommissioned; 236 new in 2025; 96 cameras active in 2024 stopped; 1,115 cameras contributed in December 2025. — [GMN report 2025](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/)
- Orbits: 966,063 in 2025; 2,847,823 all-time (2024: 707,555; 2023: 451,894; 2022: 334,668; 2021: 211,788). 418 showers identified. — same report
- 2025 cameras/orbits by country: USA 173/181,237; New Zealand 184/182,324; UK 279/139,838; Australia 82/111,155; South Korea 123/63,284; Croatia 50/57,060; Belgium 43/53,244; Germany 32/37,570; Netherlands 31/33,566; Czechia 28/25,668; Canada 43-49/20,576. Antarctica: 7 cameras installed March 2025, no orbits yet. — same report
- Earlier figures for the growth curve: over 450 cameras in 30 countries in the 2021 methodology paper. — [Vida et al. 2021 MNRAS](https://ui.adsabs.harvard.edu/abs/2021MNRAS.506.5046V); [arXiv 2107.12335](https://arxiv.org/abs/2107.12335)
- Note on discrepancy: 1,600 (installed/ever) versus 1,365 (operating, 2025) are different counts; the sources do not state this explicitly.

Hardware bill of materials (GMN wiki shopping list, retrieved 2026-11-26)
- Preferred sensor: Sony IMX291 bare IP camera board from AliExpress, option "48V POE cable", "no lens". IMX307 only as fallback and only the Hangzhou Jiefeng GK7205V210 (IVG-G3S, white square on board, specific firmware V5.00.R02.000739AG.10010.140400.0020000; firmware ending 0020010 not acceptable). — [GMN wiki: Shopping list](https://globalmeteornetwork.org/wiki/index.php?title=Shopping_list_and_tools_needed)
- Lens: preferred 4 mm f/0.95 M16 (about 88 x 45 deg FoV); 6 mm f/0.95 M16 also listed; special "Lens Options" list for light-polluted sites. — same page
- GMN 2025 report gives FoV 3.6 mm = 88 x 47 deg, 6 mm = 54 x 30 deg; five 3.6 mm cameras or six 6 mm cameras cover most of the sky above 35-40 deg elevation; 6 mm recommended for light pollution (Belgium uses it for lower distortion/fainter limit). — [GMN report 2025](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/)
- Housing: IP66 CCTV housing ("Plate and Bracket"), holds 38x38 mm module. — Shopping list page
- Computer: Raspberry Pi 5 now recommended (official 5V 5A PSU, fan); Pi 4B 2 GB minimum, 4 GB+ suggested; Pi 3 unsupported (Python 2 dropped after 1 July 2025). Pi 4 needs a mini DS3231 RTC; Pi 5 has a built-in RTC. — Shopping list page
- Power/network: 48 V PoE injector (or 12 V plain PoE for runs about 5 m or less), optional PoE switch (TEF1110P-8-63W example), waterproof RJ45 cap, self-amalgamating tape. — Shopping list page
- Storage: 128 GB microSD recommended (64 GB min), Class 10 UHS-1; nightly collection can reach 20 GB or more; counterfeit cards a known problem; Kingston 256 GB USB stick verified as alternative. — Shopping list page
- Self-build cost about 250 USD / 200 EUR (component prices). — GMN report 2025
- A 2022 UK-oriented guide gave about GBP 150-200 for parts (Pi 4B 2 GB, case, 128 GB card) excluding some items. — [Raspberry Pi magazine / popastro](https://www.popastro.com/meteor/?p=4069) (secondary, lower confidence)

Prebuilt units
- GMN lists vendors: Istrastream (Croatia, worldwide shipping), Fireballs Aotearoa (NZ), UKMON. Prices not on page. — [GMN buy page](https://globalmeteornetwork.org/?page_id=136)
- Istrastream 2022 price list (15 Mar 2022): iStreamMeteor PRO is RPi4 + IMX307; camera unit 200 EUR, fisheye-lens camera unit 400 EUR, junction box 20 EUR; PayPal adds 4.4-5.4%. 2019 list: complete PRO system 400 EUR. No newer price list found. — [CJENIK 2022](https://globalmeteornetwork.org/wp-content/uploads/2022/03/CJENIK_2022_Mar_15.pdf); [CJENIK 2019](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2019/02/Cjenik-METEOR_KAMERE_20190202.pdf)
- UKMON "can no longer sell cameras directly" (as of 2024). — [GMN wiki main page](https://globalmeteornetwork.org/wiki/)
- Commercial all-sky cameras are generally not recommended by GMN because they lack sufficient sensitivity. — same wiki page

Licences and data policy
- RMS software: GPL-3.0. Pi 4 and Pi 5 recommended; Linux PCs supported; detection not native on Windows. Optional GStreamer capture (GStreamer 1.22.3 via Conda) gives better capture and raw video. — [RMS GitHub](https://github.com/CroatianMeteorNetwork/RMS)
- Data: Level 3 (multi-station trajectories) published daily at globalmeteornetwork.org/data under CC BY 4.0. Level 1/2 station data remain owned by the operator, shared publicly only with consent; operators credited in all GMN publications. — [GMN wiki](https://globalmeteornetwork.org/wiki/); [report 2025](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/)
- A camera code is needed to use the software, obtained by emailing the GMN team (per a Raspberry Pi magazine article, older). — [Raspberry Pi magazine](https://magazine.raspberrypi.com/articles/global-meteor-network)

Pointing, calibration, file formats
- RMS packs 256-frame blocks into FF files (Four-frame Temporal Pixel: max, max-frame index, mean, stddev); FR files hold bright fireball detections; CALSTARS holds detected stars; FTPdetectinfo holds meteor detections. Features: nightly automatic recalibration, real-time fireball detection, auto upload to the central server. — [RMS GitHub](https://github.com/CroatianMeteorNetwork/RMS)
- Calibration is done with SkyFit2 producing a platepar; nightly plots show pointing drift in arc minutes. FoV planning: Google Earth KML generator at globalmeteornetwork.org/fov3d/. — [GMN wiki](https://globalmeteornetwork.org/wiki/)
- Multi-camera: RMS has a MultiCam directory and GUI RMS on Linux guide (Harman et al. 2023); a cheap Linux PC can run several GMN cameras; Pi 5 multicam guides exist as Dropbox PDFs (Read_Me_Pi5.pdf, MultiCam on Pi5.pdf). 2025 report mentions a Pi 5-based SBC letting one computer run more cameras. Station naming pattern (e.g. multiple IDs such as US000J, US000H at one operator) seen in report tables but not formally documented in what I read. — [Advanced RMS installations](https://globalmeteornetwork.org/wiki/index.php?title=Advanced_RMS_installations_and_Multi-camera_support); [report 2025](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/); [wiki](https://globalmeteornetwork.org/wiki/)

Operator problems documented (GMN 2025 report)
- Pi shortages in COVID; camera failures; lost connections; SD card crashes; winter ice/snow preventing pairing; Norway's two cameras never calibrated and decommissioned; operators losing interest; wartime conditions in Ukraine. Wiki advice: most Pi problems come from inadequate power. — [report 2025](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/); [Shopping list](https://globalmeteornetwork.org/wiki/index.php?title=Shopping_list_and_tools_needed)

### Inferences
- A new 4-camera directional unit running one Pi 5 (or small PC) with RMS multicam and IMX291-class PoE modules would plug straight into GMN with no new data format; the plug-in boundary is the RMS output files plus a platepar per camera, not the enclosure.
- Seven 3.6-4 mm cameras would massively overdetermine sky coverage versus the GMN guidance (five 3.6 mm or six 6 mm at 35-40 deg elevation); GMN treats each camera as an independent station, so a dome would register as multiple station codes.
- GMN's own advice against commercial all-sky cameras means a fisheye single-sensor product is unlikely to be accepted as a standard GMN camera.

### Gaps
- No source found for GMN formal acceptance criteria for new hardware (minimum limiting magnitude, timing accuracy, frame rate). Vida 2021 text (NTP/GPS timing, 25 fps, 1280x720 or 1920x1080) was not read in detail.
- No confirmation of IMX462, global-shutter, higher-resolution sensor, daytime/24-hour capture, or timing improvements being adopted in GMN; GMN 2025 report text read did not mention them. GStreamer is only documented as optional in the RMS README.
- Current (2026) Istrastream and Fireballs Aotearoa prices not found.
- GMN groups.io, Reddit, Cloudy Nights complaints not searched.

## 2. AllSky7 and AllSky6 (Mike Hankey, AMS; AllSky7 Fireball Network Europe)

### Takeaway
AllSky7 is seven Sony IMX291 IP cameras (4 mm f/1.0) under a dome driven by a Qotom Q190S mini PC. Hardware is sold by Mike Hankey (allskycams.com); software is free to network members under a "community license" and is not described as open source. No price, station count, or meteorite recovery attribution could be confirmed from first-party pages.

### Cited Findings
- Cameras: NetSurveillance NVT modules with Sony STARVIS IMX291, 4 mm f/1.0 lens. Five cameras point horizontally at about 25 deg altitude; cameras 6 and 7 point north and south at about 70 deg altitude; each about 45 x 80 deg; together full sky to the horizon. SD 704x576 and HD 1920x1080; up to 25 pixels per degree; 25 fps; limiting magnitude about 4. PoE with one CAT-6 cable to the base computer; baffle per camera, interior painted to cut reflections and heat. — [allsky7.net](https://www.allsky7.net)
- Compute (from vendor page): Qotom Q190S, Celeron J1900 quad-core 2.0 GHz, 8 GB RAM, 64 GB SSD, WiFi, dual NIC; power supply, network hubs, RJ45/PoE ports; "climate-controlled weatherproof housing"; product line "starting at as low as $700" (not stated to be the AllSky7 price). — [allskycams.com](https://www.allskycams.com/)
- Software written from scratch on Linux, OpenCV, FFmpeg, Python; no licence named for its own code. Free to Network members under community licence. — [allskycams.com](https://www.allskycams.com/); [allsky7.net](https://www.allsky7.net)
- Network: charitable non-commercial consortium; data usable non-commercially with attribution; copyright stays with camera owner; target spacing 100-150 km; camera donation programme (donor owns camera, contract required); Meteorite Working Group has separate terms; inquiries mike.hankey@gmail.com; mailing lists at allsky7.groups.io. — [allsky7.net](https://www.allsky7.net); [Network terms v1.2](https://www.allsky7.net/docs/terms_conditions_allsky7_v1.2_2021-11-28.pdf)
- AllSky6 predecessor: six IMX290 cameras on a cut aluminium plate under a 250 mm acrylic dome; designed for low cost and ease of use. Paper: Hankey, Perlerin, Meisel, "The all-sky-6 and the Video Meteor Archive system of the AMS Ltd", Planetary and Space Science 190 (2020). — [IMO products](https://imo.imo.net/products) (via search snippet; page returned 503 on fetch); [paper](https://www.sciencedirect.com/science/article/abs/pii/S0032063319304805)
- Per a search snippet quoted from the vendor, in 2022 the system was upgraded to "AllSky7+" with an 8th camera with a 1.13 mm fisheye on top; not reproduced on the allsky7.net page I fetched. — [allsky7.net](https://allsky7.net/) (unverified snippet)
- Performance and use: A flux-density study used 59 AllSky7 stations (mostly Germany and Hungary) and said a proper magnitude computation is not yet available for AllSky7; Munich thesis found coverage insufficient in northern and eastern Europe. — [arXiv 2603.10778](https://arxiv.org/pdf/2603.10778v1); [TUM thesis](https://mediatum.ub.tum.de/doc/1692569/1692569.pdf) (from search summary, not read in full)
- Comparison paper "Comparison of three different camera systems monitoring the meteor activity over Hungary in 2020-2023" (MetRec video, DSLR, AllSky7) exists and would contain performance figures. — [arXiv 2402.09578](https://arxiv.org/abs/2402.09578) (abstract only read)

### Inferences
- AllSky7 is a closed-source, vendor-built appliance with an individually owned camera model; a new open dome would differentiate on openness and could still feed AllSky7-style data only if the community licence permits (not established).
- The 5+2 geometry (five at 25 deg, two high at about 70 deg) is the reference design to compare a seven-camera open dome against.

### Gaps
- Exact AllSky7 price, station and country count, manufacturing location, heating details, astrometric precision, and meteorite recoveries credited to AllSky7: not found. allskycams.com Buy Now page not retrieved. IMO products page returned 503.
- No AllSky7-specific complaint sources found (only generic dome condensation threads from other vendors); not citable as AllSky7 criticism.

## 3. Other networks and their hardware

### Takeaway
Only partial confirmation was obtained, mostly on FRIPON, DFN and CAMS in general terms.

### Cited Findings
- FRIPON: Gigabit Ethernet camera with fisheye lens, one camera covering the full sky; hardware described as open; cameras distributed by Shelyak Instruments, other compatible cameras allowed; software FreeTure; Vigie-Ciel is the citizen-science side; spread to Belgium (FRIPON-Belgium) and the Netherlands (FRIPON-DOERAK). — [FRIPON optics](https://www.fripon.org/optic/); [FRIPON](https://www.fripon.org/?p=289)
- Desert Fireball Network / Global Fireball Observatory: Nullarbor-based, about 2.5 million km2, solar-and-battery powered stations; design paper "How to build a continent scale fireball camera network" (Howie et al. 2017). — [Howie 2017 PDF](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf); [Wikipedia DFN](https://en.wikipedia.org/wiki/Desert_Fireball_Network)
- CAMS is a NASA / SETI Institute project; CAMS and SonotaCo are long-running video networks since the 2000s. — [arXiv 2409.19503](https://arxiv.org/html/2409.19503v1) (via search summary)
- UKMON uses RMS software plus UKMON pitools for upload to the UK Meteor Data Archive and livestream; builds use Pi 4 with at least 2 GB. — [markmac99/ukmon-pitools](https://awesome.ecosyste.ms/projects/github.com%2Fmarkmac99%2Fukmon-pitools); [popastro build guide](https://www.popastro.com/meteor/?p=4069)
- UK Fireball Alliance describes individual systems with a fisheye lens and a black-and-white industrial camera for bright fireballs. — [ukfall.org.uk/get-a-camera](https://ukfall.org.uk/get-a-camera/)
- Magnitude of cooperation: GMN statistics include sub-networks (e.g. Canadian sub-networks) and CAMS-BeNeLux operators also run GMN cameras (report author runs 16 cameras across both). — [GMN report 2025](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/)

### Inferences
- The field is converging on IP-camera + RMS for video networks, fisheye + GigE for fireball/meteorite networks (FRIPON, UKFall); a four-camera directional unit maps onto the first and a seven-camera dome onto the second/AllSky7 niche.

### Gaps
- Not researched: NEMETODE, BRAMON, EXOSS, EDMOND, IMO Video Network, SonotaCo/UFOCapture details, Nachtlicht/AKM, NASA Meteor Shower Portal, Sky Sentinel/Spalding, Cloudbait, New Mexico Meteor Array, Lowell CAMS, Fireballs in the Sky app, and CAMS BeNeLux Watec 902H2 hardware. Searches returned nothing usable.

## 4. Commercial products

### Takeaway
Only a few price points confirmed; none of these are GMN-approved.

### Cited Findings
- Starlight Xpress Oculus: RRP about 1,280-1,390 USD (original, now discontinued at some retailers); Oculus PRO 150/180 deg mono about 1,276-1,520 USD, lead time up to 3-6 months on some variants; 2.5 mm f/1.2 fisheye. — [astroshop.eu Oculus](https://www.astroshop.eu/astronomical-cameras/starlight-xpress-camera-all-sky-oculus-180-mono/p,44331); [B&H Oculus PRO](https://www.bhphotovideo.com/c/product/1678071-REG/starlight_xpress_oculus_pro_150_oculus_pro_2_5mm_f_1_2.html); [Cloudbreak Optics](https://cloudbreakoptics.com/collections/astrophotography-cameras/products/oculus-pro-all-sky-camera)
- ZWO ASI676MM monochrome all-sky camera: 449 USD list (404.10 on a sale, Nov 2026); 12.6 MP STARVIS 2; CS/C-mount fisheye 2.5-6 mm typical. — [Astronomics](https://astronomics.com/collections/vendors/products/zwo-asi676mm-monochrome-all-sky-camera)
- GMN says commercial all-sky cameras generally lack sensitivity for meteors. — [GMN wiki](https://globalmeteornetwork.org/wiki/)
- Sensor module prices for reference: Waveshare IMX291 module about 42-44 USD, IMX462 modules about 37-85 USD (CSI, not PoE IP). — [Waveshare IMX462 wiki](https://www.waveshare.com/wiki/IMX462_2MP_Starlight_Camera)

### Inferences
- A seven-camera open dome at IMX291-class module cost (tens of dollars per sensor to about 200 EUR per GMN-style PoE camera) would be priced against AllSky7 (price unknown) and Oculus-class (about 1,300 USD) products.

### Gaps
- Alcor OMEA, QHY, Player One, Moonglow, Watec 902H2/910HX, indi-allsky, Thomas Jacquin allsky, Sky360: no data gathered.

## 5. Operator complaints and acceptance into networks

### Takeaway
Only GMN's own report supplies citable failure modes; forum material was not obtained.

### Cited Findings
- See Section 1 "Operator problems": SD card crashes, lost connections, PSU inadequacy, counterfeit SD cards, snow/ice, calibration failures, operator attrition (254 decommissioned of 1,621). — [GMN report 2025](https://www.emeteornews.net/2026/02/06/global-meteor-network-report-2025/)
- Generic all-sky dome condensation advice (vented dome, heater, silica gel; not AllSky7-specific): [Diffraction Limited forum](https://forum.diffractionlimited.com/threads/humidity-inside-allsky-340m.4365); [Printables dome experiment](https://www.printables.com/article/unventilated-allsky-camera-housing-lets-experiment-VNGbOrZ)

### Inferences
- Acceptance path (inferred, not documented): emulate RMS outputs and obtain a GMN station code; for AllSky7, joining requires contact with Hankey/Molau and acceptance of the network terms.

### Gaps
- Forums (groups.io, Reddit, Cloudy Nights, AllSky7 groups), IMC talks, sun damage, lens fogging, spiders, focus drift: not found. Formal GMN hardware acceptance process, timing requirements: not found.
