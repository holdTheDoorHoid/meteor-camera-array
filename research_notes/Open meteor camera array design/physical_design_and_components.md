# Physical, mechanical, electrical and manufacturing design of outdoor multi-camera sky-monitoring stations (for an open-hardware meteor camera, late 2026)

Research date: 2026-11-26. About 27 tool calls. Several primary PDFs were read in full text (Howie et al. 2017 DFN; Colas et al. 2020 FRIPON; Borovička et al. 2022 EN/DAFO; Dominé et al. 2025 Galileo "Dalek"). Vendor price pages were often blocked (Arducam 403, IMO 503), so **component prices are thin, and much of what follows is marked as unverified**. Read the Gaps sections before relying on any number.

---

## 1. Enclosure and optics-window design in existing systems

### Takeaway
There are three architectures. (a) One camera per sealed housing: GMN/RMS bullet housings, and the FRIPON capsule with a dome and passive radiator. (b) Several cameras under one dome: AllSky7, which uses Starvis IP boards on a cut aluminium plate under a 250 mm acrylic dome. (c) A box enclosure with lenses poking through sealed flanges and no dome at all: DFN, and EN DAFO with a mechanical lens cover. The professional fireball networks (DFN, EN) deliberately avoid domes in front of the main lens. Galileo's 8-camera "Dalek" is the closest published analogue to a hemispheric multi-camera dome. It uses a fibreglass dome with individual germanium windows, servo sunshades with wiper brushes, a fan and desiccant. Its coating degraded within a year.

### Cited Findings
**AllSky7 / AllSky6 (AMS / IMO)**
- The AllSky7 camera module is described as six Sony Starvis IMX290 "project cameras" on a custom-cut aluminium plate, covered by a 250 mm acrylic dome. The bundle includes a Qotom Q190S mini PC (Celeron J1900, 8 GB RAM, 64 GB SSD, dual NIC), a power supply, network hubs and RJ45/PoE ports to power the cameras. — [IMO All Sky Cams products page](https://imo.imo.net/products) (search snippet only; the page returned HTTP 503 when fetched)
- AMS describes the AllSky7 as "7 Part Sky Cameras put together into a single outdoor climate controlled weather proof housing". This conflicts with the six-camera description on the IMO page. The usual explanation is five or six cameras around the horizon plus one or two upward, but this could not be confirmed this session. — [AMS comets page](https://comets.amsmeteors.org/); [IMO](https://imo.imo.net/products)
- AllSky6 marketing says it was "designed from the ground up" for good science from a low-cost, easy-to-use device. No housing specifications were found. — [IMO](https://imo.imo.net/products)

**Global Meteor Network (RMS)**
- The standard build is an IMX291 (newer guidance also accepts IMX307) IP camera module with a 4 mm f/0.95 lens. It sits in a generic CCTV "security camera enclosure", ideally metal although plastic is acceptable. A built-in dew heater is a "bonus". The camera is powered by PoE cables and a 12 V supply and connects to a Raspberry Pi 4B (2 GB) with a 128 GB microSD card. Parts total about £150–200. Cable glands are sealed with bathroom sealant against water and insects. The camera is tilted about 30° up. Focus is set by streaming RTSP to VLC and focusing on an object more than 500 m away. — [Society for Popular Astronomy RMS build guide](https://www.popastro.com/meteor/?p=4069)
- The GMN guidance warns against USB versions of the camera ("they will not work") and recommends a housing with a heater and fan. The camera is mounted close to the front glass. — [GMN RMS repo (markmac99 fork)](https://github.com/markmac99/RMS); [Sky at Night guide](https://www.skyatnightmagazine.com/advice/diy/raspberry-pi-meteor-detector/)
- Croatian Meteor Network price list (2020-08-01): a pre-built IMX291 unit costs €355 with a weatherproof enclosure and €250 without. The 2019 price was €220 for the camera unit. — [CMN price list 2020](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2020/08/Cjenik-METEOR_KAMERE_2020_08_01.pdf); [2019](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2019/02/Cjenik-METEOR_KAMERE_20190202.pdf); a 2022 list also exists at [CJENIK 2022](https://globalmeteornetwork.org/wp-content/uploads/2022/03/CJENIK_2022_Mar_15.pdf) (not read)
- The GMN methodology paper (Vida et al. 2021, MNRAS 506, 5046) describes low-cost CMOS video cameras running open-source software on Raspberry Pi. At the time there were more than 450 cameras in 30 countries. — [arXiv 2107.12335](https://arxiv.org/abs/2107.12335)
- A self-built station costs about €200. — [Raspberry Pi magazine](https://magazine.raspberrypi.com/articles/global-meteor-network)

**Desert Fireball Network (Howie et al. 2017, Exp Astron 43:237)**
- The enclosure is an **off-the-shelf steel hinged enclosure, CNC/water-jet cut** to avoid designing a custom one. Its temperature is regulated by a **thermostat-controlled cooling fan**, with "heating is not necessary at the current observatory sites". A **fixed sunshield** mounted on top, below the protruding lenses, reduces solar heating without obscuring the view. — [Howie et al. 2017 PDF](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)
- **No dome.** The lenses are sealed into custom CNC-turned **aluminium flanges**. A thin metal lip is bonded to the lens's glass front element with flexible waterproof silicone. "The weather sealing on a few flanges failed initially". After the sealant procedure was changed there were no further failures. The flanges do not affect image quality "making them preferred to protective domes", and they are simpler than retractable covers. — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)
- A consumer **hydrophobic coating** on the lens front elements makes them self-cleaning: dust washes off as droplets bead and run off. — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)
- **Condensation control is done with blowers, not heaters.** Air that has cooled the internal electronics is ducted over the lenses through a 3D-printed duct, painted for UV resistance, "reliably defogging them with minimal power usage (compared to lens heaters)". The outer blower ducting lasts 1–2 years. — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)
- Hardware: Nikon D800E, later D810; Samyang 8 mm f/3.5 UMC Fish-eye CS II (stereographic); an LC-Tec X-FOS liquid-crystal shutter between lens and sensor, driven by a GNSS-synchronised microcontroller (de Bruijn timecode); a separate video camera; Commell LE-37D embedded PC; two 3.5" WD Red drives (6–8 TB) in a USB dual-drive enclosure; a laser-cut interlocking stand. — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf); shutter timing: [Howie et al. 2017 MAPS](https://ui.adsabs.harvard.edu/abs/2017M%26PS...52.1669H)
- Size and weight: **370 × 300 × 150 mm, 12 kg**. In-house assembly in small batches takes **about 6 hours per unit**. Whole spare observatories are carried on trips and swapped. Maintenance includes "extracting the occasional spider". The microcontroller switches subsystem power for solar operation. The earlier film observatories cost £60,000, weighed 120 kg and ran on eighteen 80 W solar panels. — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)
- The DSLR shutter is rated for 200,000 actuations, but one D800 passed 890,000 and was still working. Lenses are "predicted to degrade at some point from UV exposure and dust storms". — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)

**FRIPON (Colas et al. 2020, A&A 644, A53)**
- Sensor: Sony ICX445 CCD, 1296 × 964 px, 3.75 µm pixels, with a 1.25 mm f/2 fisheye giving about 10 arcmin per pixel. Astrometric accuracy is about 1 arcmin. Stations are about 80 km apart. — [Colas et al. 2020 arXiv PDF](https://arxiv.org/pdf/2012.00616.pdf)
- The optics and CCD sit in "a special case sealed with a transparent dome". The case has a **passive radiator** to shed electronics heat in warm months and keep dark current down. A **single PoE cable** carries data, power and management, using a TP-Link TL-SG2210P or T1500G-10PS switch, over runs of up to 100 m to an Intel NUC i3 PC. — [Colas 2020](https://arxiv.org/pdf/2012.00616.pdf)
- The camera vendor (Basler acA1300?) is **not named** in the passages read. The interface is GigE Vision with PoE (8 GB RAM, 1 TB HDD). — [Colas 2020](https://arxiv.org/pdf/2012.00616.pdf); [FRIPON site](https://www.fripon.org/?p=289)

**European Fireball Network DAFO (Spurný et al. 2017; Borovička et al. 2022)**
- DAFO is a weatherproof autonomous box of about 45 × 45 × 40 cm. It holds two Canon EOS 6D bodies with Sigma 8 mm f/3.5 circular fisheyes taking 35 s exposures, offset so there is no dead time. "The lenses are protected by a mechanical cover"; when it is open, the lenses look at the sky **with no dome or window**. Focus, set once by trial and error, has stayed stable for the camera's lifetime. An LC-Tec X-FOS(G2)-CE LC shutter behind the lens encodes velocity. — [Borovička et al. 2022, arXiv 2209.11186](https://arxiv.org/abs/2209.11186)
- A photometer/radiometer sits under a glass window, sampling at 5000 Hz, and has a mechanical shade against daytime sun. Air conditioning is microcontroller-controlled 24 h a day, with a fan in the bottom. Some DAFOs have Peltier cooling of the cameras because thermal noise was "a serious problem during the summer" with the earlier EOS 5D Mk II. A long winter night produces about 50 GB. Camera failures are "mainly due to a failure of the shutter". — [Borovička 2022](https://arxiv.org/abs/2209.11186)

**Galileo Project "Dalek" (Dominé et al. 2025, Sensors 25, 783)**
- Eight uncooled FLIR Boson 640 LWIR cameras. Seven around the horizon use 8.7 mm f/1 lenses (50° × 40° field), with axes 30° above the horizon so the bottom of each frame reaches 10° elevation. One zenith camera uses 4.9 mm f/1.1 (95° × 72°). Together they cover 360° × up to +80°. A ZWO ASI462MC near-IR camera is also inside. The cameras are on an aluminium bench. — [arXiv 2411.07956](https://arxiv.org/html/2411.07956v1); [MDPI Sensors](https://www.mdpi.com/1424-8220/25/3/783)
- A **fibreglass dome** has per-camera **germanium windows**. Finite-element analysis gives under 1 mm radial deformation at 200 mph wind. The original AR/AR window coating "degraded noticeably within a year". The windows were replaced with hydrophobic HP/AR ones (about 96% transmission). Two 72 in³ desiccant canisters are baked to regenerate. A fan exhausts solar and internal heat to keep parts below the cameras' 80 °C limit. **Arduino-driven servo sunshades with brushes** both block the Sun and wipe the windows. No heaters are mentioned. — [arXiv 2411.07956](https://arxiv.org/html/2411.07956v1)
- Failures: USB cables (cameras 2 and 6 had the most downtime until the cables were replaced); perching birds; dust and leaves; the Moon; a flat-field-correction overlay triggering detections; vegetation growth; and camera orientation drift from wind, maintenance and thermal expansion (Euler angles varying by about 1%). Timestamps in the video files were sometimes inaccurate, so a ±5 s window was needed for ADS-B matching. — [arXiv 2411.07956](https://arxiv.org/html/2411.07956v1)
- Compute: each **Jetson Orin NX handles 4 USB3 cameras**; video is written in 5-minute GStreamer segments at 10 fps. — [arXiv 2411.07956](https://arxiv.org/html/2411.07956v1)

**Amateur all-sky housings (Thomas Jacquin allsky / AllSkyKamera)**
- A 3D-printed modular housing for a Pi plus HQ camera, PoE, fan, relay and sensors, with an acrylic dome on an O-ring. Version 8 added a dew-drip-off camera head, a clamping ring with drainage, a water stop, and an adapter for **22 mm heating resistors**. **ASA is recommended** outdoors; PETG "may age faster in stronger UV and heat". Dome fogging and small leaks are recurring problems. — [allskyteam AllSkyKamera guide](https://allskyteam.github.io/allsky/allsky_guide/things/allskykamera.html); [allskykamera.space housing](https://allskykamera.space/kamerabau_gehaeuse.php?lang=en)
- Ventilated and unventilated 3D-printed housing variants exist on Printables, plus an Instructables build with a resistor dew heater for the Pi HQ camera. — [Printables article](https://www.printables.com/article/unventilated-allsky-camera-housing-lets-experiment-VNGbOrZ); [Instructables](https://www.instructables.com/Ventilated-Allsky-Camera-by-ChrisE)
- A commercial example of the all-sky dome housing category is the Altair "Sentinus" AllSky dome housing. Specifications were not read. — [DIYPhotography](https://www.diyphotography.net/?p=315290)

### Inferences
- For a 7-camera dome product, the closest field-proven precedents are AllSky7 (acrylic dome, aluminium plate, cheap IP boards) and Dalek (individual windows in a rigid shell). Dalek's experience suggests that **individual flat windows per camera, recessed under a shade lip, are easier to keep clean and coat** than one large dome. DFN and EN go further and drop the window, sealing the lens front element itself.
- The DFN "use the electronics' waste heat, blown over the glass" approach is a good fit for a 7-camera box with 10–30 W of internal dissipation. It may remove the need for separate dome heaters, except in snow or ice climates, which the DFN never faced.

### Gaps
- No AllSky7 assembly manual, dome supplier, heater wattage, ingress rating or current price was found. The IMO shop page returned 503. AllSky6 and AllSky7 instrument papers by Hankey were not located.
- UKMON and Istrastream housing variants, NASA All Sky Fireball Network, AMOS (Tóth 2015), CAMS boxes, Sky360, Starlight Xpress Oculus and Alcor OMEA were **not researched** this session, for lack of tool budget.
- FRIPON camera vendor and model, capsule material and IP rating were not confirmed.

---

## 2. Dome versus flat window trade-offs

### Takeaway
Cheap acrylic hemispheres are easy to buy: Modulor sells a 300 mm × 3 mm acrylic hemisphere for €35.90. Optical-grade domes are custom-quote only. The professional networks avoid domes. Dalek's experience shows window coatings are a consumable over a 1-year horizon.

### Cited Findings
- Modulor (DE): a 300 mm hollow acrylic XT hemisphere with 3.0 mm wall costs €35.90 ex shipping (price seen in search results, Nov 2026). No optical tolerance is stated. — [Modulor](https://modulor.de/en/acrylic-glass-hemisphere-transparent-hollow.html)
- Plastock (UK) has bespoke acrylic domes; a 100 mm example is £50 ex VAT, other sizes on request. — [Plastock](https://www.plastock.co.uk/products/bespoke-acrylic-hemispherical-dome)
- Shanghai Optics makes acrylic optical domes from 20 to 300 mm on request; Avantier makes custom domes from 1 to 500 mm in BK7, fused silica, acrylic or sapphire. No prices are listed. — [Shanghai Optics via Laser Focus World](https://www.laserfocusworld.com/directory/finished-optics-coatings-components/domes/product/14203730/shanghai-optics-inc-optical-domes); [Avantier via GlobalSpec](https://www.globalspec.com/FeaturedProducts/Detail/Avantier/347910/Large_Optical_Domes); [RP Photonics dome supplier list](https://www.rp-photonics.com/bg/buy_optical_domes.html.html)
- DFN: flanges in place of domes preserve image quality, "making them preferred to protective domes". — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)
- Dalek: the AR/AR window coating degraded within a year; hydrophobic HP/AR replacements give about 96% transmission. — [arXiv 2411.07956](https://arxiv.org/html/2411.07956v1)

### Inferences (engineering reasoning, not sourced; verify)
- **Off-centre lenses under one dome.** A thin concentric dome is a weak negative meniscus lens. For 3 mm acrylic (n ≈ 1.49) at R ≈ 125 mm, the power is about −(n−1)t/(nR²) ≈ −6×10⁻⁵ mm⁻¹, a focal length of roughly −16 m. That is negligible defocus for 2.8–6 mm lenses. The real problems for seven cameras under one dome are different:
  - Each off-centre camera views the dome obliquely through a locally tilted plate, which adds **astigmatism and lateral colour** that grow with tilt and wall thickness.
  - **Ghosts and stray light** from internal reflections: each camera's IR LEDs (remove them), status LEDs, and the bright Moon or a neighbouring camera's lens reflecting off the dome's inner surface.
  - Thermoformed acrylic domes are thinner at the crown than at the rim (draw thinning) and are not optically uniform.
  - A per-camera **flat window, normal to that camera's axis**, avoids all of these, and a small window is cheap to make in glass, cheap to AR-coat and cheap to replace.
- **Materials (general knowledge).** Acrylic yellows less under UV than uncoated polycarbonate but scratches easily and crazes. Polycarbonate is impact-tough but yellows and hazes within a few years outdoors unless UV-hardcoated. Borosilicate or BK7 windows last indefinitely, and AR coating them is cheap at small diameters. Sapphire is the most scratch-proof but expensive.
- **Light baffling between cameras.** Fit black internal baffles, use matt-black surfaces, and remove the IR illuminator LEDs on the IP boards (GMN boards often ship with IR LED rings).

### Gaps
- No measured UV yellowing or scratch lifetimes for acrylic or polycarbonate domes were found this session.
- No published image-quality study of off-axis cameras under a shared dome was found. AllSky7's choice of one dome suggests the effect is acceptable at its 10 arcmin per pixel scale, but this is unconfirmed.
- Prices for optical-grade 250 or 300 mm domes and for AR or hydrophobic coatings: no quotes were found.

---

## 3. Dew, frost, snow, rain and condensation control

### Takeaway
Three approaches work in the field: warm airflow over the glass (DFN), resistive heaters at the window (amateur all-sky housings, CCTV heater/blower housings at 12–25 W), and desiccant in a sealed shell (Dalek). Water ingress usually starts at sealant and cable glands, not at the window itself.

### Cited Findings
- DFN blower defogging uses less power than lens heaters. Some flange seals leaked at first, which was fixed by changing the sealant procedure. — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)
- Dalek: two 72 in³ desiccant packs, baked to regenerate. Calibration had to be done below 40% humidity because of condensation. — [arXiv 2411.07956](https://arxiv.org/html/2411.07956v1)
- Commercial CCTV heater/blower housings: Dotworkz D2-HB-POE at 12 VDC, 18 W, and D2-HB-POE-HP at 25 W. — [B&H D2-HB-POE](https://www.bhphotovideo.com/c/product/1162624-REG/dotworkz_d2_hb_poe_outdoor_housing_system.html); [B&H D2-HB-POE-HP](https://www.bhphotovideo.com/c/product/1162625-REG/dotworkz_d2_hb_poe_hp_heater_blower_enclosure.html)
- A DIY Pi all-sky camera uses a 1 W resistive heater powered over PoE. Moonglow sells a slip-on dome heater and notes that camera self-heating alone can melt snow. — [Instructables](https://www.instructables.com/Ventilated-Allsky-Camera-by-ChrisE); [Moonglow dome heater, Astroshop](https://www.astroshop.eu/miscellaneous/moonglow-all-sky-cam-dome-heater/p,46465)
- A DIY dew controller using an SHT31 sensor runs the heater strap in a 60 s on / 20 s off duty cycle. — [Core Electronics](https://core-electronics.com.au/projects/camera-dew-controller/)
- GMN builds seal cable glands with bathroom sealant against water and insects. — [SPA guide](https://www.popastro.com/meteor/?p=4069)

### Inferences
- **Budget for a 7-camera head:** about 5–15 W of dome or window heat, controlled from a dew-point calculation (internal temperature and humidity sensor plus window-temperature thermistor). Use a Gore-type ePTFE pressure-equalisation vent so daily thermal cycling does not pump humid air past the gaskets, plus replaceable desiccant. These are standard CCTV and automotive practice; no vendor or price was confirmed this session.

### Gaps
- Field failure statistics for condensation (GMN groups.io, Cloudy Nights) were not reached.
- Nitrogen purge and conformal coating practice in meteor cameras: not found.

---

## 4. Sun damage

### Takeaway
Evidence is mostly anecdotal. Short-focal-length, small-aperture fisheye lenses on fixed upward cameras rarely show damage. Damage risk rises with longer focal lengths and fast apertures (f/0.95–1.2 lenses on sector cameras concentrate far more energy) and when the IR-cut filter is removed. Professional systems use shades: Dalek has servo sunshades, EN has a mechanical lens cover and radiometer shade, DFN has a fixed sunshield below the lens line.

### Cited Findings
- Dalek: "direct sun exposure can damage sensors", hence servo sunshades and uneven recording schedules. — [arXiv 2411.07956](https://arxiv.org/html/2411.07956v1)
- EN DAFO keeps the lens behind a mechanical cover except while exposing, and the radiometer has a mechanical shade against sunlight. — [Borovička 2022](https://arxiv.org/abs/2209.11186)
- ZWO forum replies: an ASI224MC or ASI120MM with a small stock lens, left pointed at the sky in daytime, is "usually no problem". — [ZWO forum 6478](https://bbs.zwoastro.com/d/6478-all-sky-camera-concern); [ZWO forum 2262](https://bbs.zwoastro.com/d/2262-asi-120mm-safe-as-all-sky-camera)
- CCTV forum report: sensor damage was "minor... isolated to areas where the sun was directly visible". — [cctvforum](https://cctvforum.com/topic/10025-sunlight-image-sensor-damage); [IPCamTalk thread on sun protection](https://ipcamtalk.com/threads/suggestions-for-protecting-the-cctv-imaging-cell-from-direct-sunlight.85167/latest)
- FLIR warns that removing the IR-cut filter exposes the sensor to risk of damage. — [FLIR knowledge base](https://flir.com/support-center/iis/machine-vision/knowledge-base/removing-the-ir-filter-from-a-color-camera)

### Inferences
- **Sector product (four cameras, fast lenses, longer focal lengths):** the Sun's image on the sensor scales as the square of focal length divided by the square of the f-number, so this product is at higher risk. Options are a daytime shutter (a servo flap, which Dalek shows works but adds a moving part) or a placement rule that keeps the sector away from the Sun's daily path. In the Northern Hemisphere, a north-facing sector never sees the Sun at mid latitudes; the Sun's azimuth range depends on season and latitude.
- **Hemisphere product:** use a cheap stock IR-cut lens or filter and treat the upward camera module as a replaceable consumable. That fits a design where any one camera can be swapped without recalibrating the others.

### Gaps
- No quantitative study of IMX291/IMX307 microlens or colour-filter fading from daily Sun transits was found. GMN cameras typically point about 30–60° above the horizon and sometimes see the Sun; field anecdotes were not located.

---

## 5. Thermal design

### Takeaway
Professional systems actively cool. DFN uses a thermostatic fan and sunshield, EN uses microcontroller air-conditioning plus optional Peltier, and Dalek uses a fan to stay below 80 °C. FRIPON uses a passive radiator. Heat raises dark noise (EN saw serious summer thermal noise) and threatens the electronics more than the optics.

### Cited Findings
- DFN: thermostat fan, fixed sunshield, no heating needed in the Australian outback. — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)
- EN: 24 h microcontroller-controlled air conditioning, a bottom fan, and Peltier cooling on some units; summer thermal noise was a problem with the 5D Mk II. — [Borovička 2022](https://arxiv.org/abs/2209.11186)
- FRIPON: a passive radiator on the sealed case to cut dark current in warm months. — [Colas 2020](https://arxiv.org/pdf/2012.00616.pdf)
- Dalek: a fan keeps parts below 80 °C; thermal expansion contributes to orientation drift. — [arXiv 2411.07956](https://arxiv.org/html/2411.07956v1)
- EN: the trial-and-error focus "has since been stable during the camera lifetime" with Sigma 8 mm glass lenses. — [Borovička 2022](https://arxiv.org/abs/2209.11186)

### Inferences (unsourced estimates)
- Internal heat load, assumed: Hi3516 or SigmaStar IMX307 IP boards at roughly 2–4 W each, so about 15–25 W for seven; a Pi 5 or CM5 at 5–10 W, or an RK3588 or Jetson Orin NX at 10–25 W. Total head dissipation is about 20–50 W, comparable to a DFN box. A sealed box needs an external heat path (a metal baseplate or heat-sink fins under a sun shield) or filtered forced air.
- Cheap M12 lenses with plastic barrels or elements shift focus with temperature. Glass-element lenses with a locking ring and thread adhesive are the usual fix. No measured data were found.

### Gaps
- No measured thermal-focus-shift data for M12 or CS f/0.95–1.6 lenses was found. No −30 °C operating reports were found, and DFN never needed heaters.

---

## 6. Cameras and lenses available now

### Takeaway
The proven, cheapest path is still **IMX291/IMX307/IMX462-class IP camera boards (H.264 over Ethernet/PoE)**: tens of dollars each, used by GMN and AllSky7. MIPI modules for Pi and Jetson (Arducam, Veye, Innomaker) offer raw access and STARVIS 2 sensors (IMX585, IMX662, IMX678), but the Pi limits you to two cameras. Current prices were mostly **not confirmed** this session.

### Cited Findings
- The GMN camera is an IMX291 or IMX307 IP module with a 4 mm f/0.95 lens, from AliExpress; USB versions do not work with RMS. — [SPA guide](https://www.popastro.com/meteor/?p=4069); [markmac99 RMS](https://github.com/markmac99/RMS)
- Arducam PiVistation 5 "DarkSee" is an IMX678 (STARVIS 2, 8.3 MP) all-in-one Pi 5 kit; the price could not be read (403). Other PiVistation 5 kits are $269.99 (64 MP Pro) and $399 (IMX283 Klarity). — [Arducam DarkSee product](https://arducam.com/product/arducam-pivistation-5-darksee-8-3mp-sony-starvis-2-imx678-ultra-low-light-all-in-one-raspberry-pi-5-camera-kit); [Arducam Pi category](https://www.arducam.com/blog/product-category/embedded-camera-module/cameras-for-raspberrypi/); [Hackster](https://www.hackster.io/news/arducam-s-pivistation-5-pairs-hawkeye-darksee-or-klarity-image-sensors-with-the-raspberry-pi-5-fdb60e22a6f4)
- Waveshare lists an IMX678 8 MP USB camera module at $62.95–64.99 (search snippet, date not shown). — [Waveshare cameras](https://www.waveshare.com/product/modules/cameras-audio-video.htm?p=1)
- An Arducam IMX291 USB 1080p camera is listed on Newegg; the price was not read. — [Newegg](https://www.newegg.com/arducam-imx291-usb-1080p/p/1EF-022M-00073)
- Dalek used FLIR Boson 640 (LWIR) cameras plus a ZWO ASI462MC. — [arXiv 2411.07956](https://arxiv.org/html/2411.07956v1)
- Raspberry Pi Global Shutter Camera (IMX296) wiki. — [Waveshare wiki](https://www.waveshare.com/wiki/Raspberry_Pi_Global_Shutter_Camera)

### Inferences
- Lens tiling, by geometry and not from a source:
  - **Hemisphere, 6 around plus 1 up** (AllSky7-like): each side camera needs about 60°+ horizontal field with overlap, giving roughly 3.6–4 mm on a 1/2.8" sensor (5.6 × 3.2 mm active for IMX291/307, 1920 × 1080). That is consistent with the GMN 4 mm and AllSky7 choices. The zenith camera needs about 2.1–2.8 mm.
  - **Four-camera sector:** 6–8 mm f/1.0–1.4 gives roughly 25–45° per camera for better limiting magnitude.
  - Dalek's 7 + 1 layout (axes 30° up, 50° × 40° fields) is a published template.

### Gaps
- **2025–26 prices** for IMX307/IMX462/IMX662/IMX585 IP boards (AliExpress), Veye and Innomaker MIPI modules, IMX296/IMX273/IMX900 machine-vision cameras (Basler, Daheng, Hikrobot) and M12/CS f/0.95–1.6 lenses were **not obtained** (blocked or not reached). Linux driver maturity for each sensor was not researched. Treat all of these as open work.

---

## 7. Getting many cameras into one computer

### Takeaway
A Raspberry Pi 5 or CM5 has **two 4-lane MIPI ports, and only two cameras can stream at once** even behind a CSI mux. A **PoE switch with IP cameras** (GMN, AllSky7, FRIPON) or **USB3 to a Jetson** (Dalek: four per Orin NX, with USB cable failures) are the scalable routes. A dual-GMSL2 HAT for Pi 5 appeared in September 2026.

### Cited Findings
- Compute Module SoCs have two CSI-2 receivers and "can therefore support two active CSI-2 cameras". CSI-2 muxes are supported, but only two cameras can supply images at once. — [Raspberry Pi whitepaper "Designing for Compute Modules and cameras" (RP-005248-WP)](https://pip.raspberrypi.com/categories/685-whitepapers-app-notes/documents/RP-005248-WP/Designing-for-Raspberry-Pi-Compute-Modules-and-cameras.pdf)
- CM5 has 2 × 4-lane MIPI ports, each usable as DSI or CSI-2; the CM5 IO board has CAM/DISP0 and CAM/DISP1 22-pin connectors. — [CM5 datasheet](https://pip-assets.raspberrypi.com/categories/944-raspberry-pi-compute-module-5/documents/RP-008180-DS-7-cm5-datasheet.pdf); [CM5 IO datasheet](https://datasheets.raspberrypi.com/cm5/cm5io-datasheet.pdf); [RPi camera docs](https://www.raspberrypi.com/documentation/accessories/camera.html)
- A dual GMSL2 camera HAT for Pi 5 based on the MAX96716A deserialiser (September 2026) runs two IMX708 at 2304 × 1296 RAW10, two lanes each. — [CNX Software 2026-09-17](https://www.cnx-software.com/2026/09/17/raspberry-pi-5-gets-dual-gmsl2-camera-hat-based-on-max96716a-deserializer/?amp=1&noamp=mobile)
- One forum report of trouble running two third-party sensors on CM5 CSI0 and CSI1 (a shared reset GPIO is suspected). — [ST community](https://community.st.com/imaging-sensors-49/2x-vd66gy-on-steval-p-board-with-raspberry-pi-5-csi1-v4l2-failed-to-queue-buffe-165488)
- Dalek: four USB3 Bosons per Jetson Orin NX; USB cable failures caused most downtime. — [arXiv 2411.07956](https://arxiv.org/html/2411.07956v1)
- FRIPON: PoE GigE through TP-Link managed PoE switches, up to 100 m. — [Colas 2020](https://arxiv.org/pdf/2012.00616.pdf)
- DFN: GNSS-disciplined microcontroller timing via the LC shutter; GNSS time is also fed to the PC over serial. — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)

### Inferences
- For 7 cameras, the realistic choice is **IP boards behind an internal unmanaged or managed PoE switch**, feeding one SBC (Pi 5 or RK3588) that runs 7 RMS-style capture instances. GMN already runs multiple cameras per Pi in some configurations; this is unverified this session.
- IP boards cannot be hardware-synchronised. Timestamps come from the host on frame arrival, with jitter from the encoder pipeline. A GPS PPS-disciplined host clock (chrony plus PPS) gives better than 1 ms host time, but per-frame latency from H.264 boards is variable. This matches Dalek's timestamp issues with USB.
- Storage: 7 × 1080p25 H.264 at about 4 Mbit/s is about 28 Mbit/s, about 12.6 GB per hour, or roughly 150 GB per 12-hour night if everything is recorded. That is about 55 TB a year, so either use RMS-style detection-only archiving (compressed FF files) or a high-TBW SSD.
- AllSky7 (6–7 IP cameras) ran on a Celeron J1900 mini PC, so x86 low-end compute is proven sufficient for 6–7 streams with its software. — [IMO](https://imo.imo.net/products)

### Gaps
- RP1 CSI-2 aggregate bandwidth, RK3588 multi-MIPI board options (Radxa, Orange Pi, FriendlyElec) and Jetson multi-camera carrier prices were not researched. SSD endurance data was not gathered.

---

## 8. Power and connectivity

### Takeaway
Single-cable PoE to the mast head is proven (FRIPON: one PoE cable per camera, up to 100 m). For a 7-camera head with a computer, 20–50 W plus heaters points to 802.3bt or a separate DC feed. Off-grid stations (DFN) depend on aggressive power gating.

### Cited Findings
- FRIPON: one PoE cable for power, data and management, up to 100 m. — [Colas 2020](https://arxiv.org/pdf/2012.00616.pdf)
- DFN: the microcontroller switches subsystems on and off for solar operation. The old film stations needed 18 × 80 W panels and a battery shed. Data is held on site on 6–8 TB drives because raw transfer costs were too high. Networking is flexible (VPN, lowest-cost link per site). — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)
- EN: a long winter night produces about 50 GB of DSLR data; DAFO "only needs a power supply"; the internet link is used for remote checks and downloads. — [Borovička 2022](https://arxiv.org/abs/2209.11186)

### Inferences (standard values, not re-verified this session)
- IEEE 802.3af gives about 13 W at the powered device, 802.3at about 25.5 W, 802.3bt Type 3 about 51 W and Type 4 about 71 W. A 7-camera head with SBC and heaters fits bt Type 3 or 4. Surge protection uses a shielded cable with a grounded inline Ethernet surge protector at the building entry and a bond from the mast to the building ground electrode. No sourced lightning-damage reports from meteor networks were found.

### Gaps
- Solar and battery sizing examples, LTE or satellite backhaul costs, and nightly upload volumes for GMN (detections only) were not researched.

---

## 9. Mounting, levelling, pointing stability, wildlife, serviceability

### Cited Findings
- Dalek camera orientations drifted with wind, maintenance and thermal expansion, so its calibration must be refit; its dome is designed for 200 mph wind. — [arXiv 2411.07956](https://arxiv.org/html/2411.07956v1)
- Birds perching near the treeline, spiders inside the DFN boxes, and insects entering GMN cable glands are all reported. — [arXiv 2411.07956](https://arxiv.org/html/2411.07956v1); [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf); [SPA guide](https://www.popastro.com/meteor/?p=4069)
- DFN serviceability: modular construction and whole-unit swap-out, with repair done in the lab. EN focus has stayed stable for the camera's lifetime. — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf); [Borovička 2022](https://arxiv.org/abs/2209.11186)
- GMN: each camera needs an astrometric "platepar" calibration, requested from GMN; houses, trees and wind-moved objects must be masked. — [SPA guide](https://www.popastro.com/meteor/?p=4069)

### Inferences
- Rigid aluminium camera plates with kinematic (dowel-pinned) camera mounts let a module be swapped with only a small refit of that camera's calibration. Fitting against stars each night (RMS already re-fits) tolerates drift, so arcminute-level mechanical repeatability is less critical than stability within a night.

### Gaps
- Wind-load calculations for a 300 mm dome on a mast and bird-spike practice were not found.

---

## 10. Manufacturing, compliance, licences, price points

### Cited Findings
- DFN's small-volume manufacturing: an off-the-shelf steel enclosure, water-jet cut; laser-cut stand plates; CNC-turned flanges; 3D-printed duct painted for UV; SMT PCB; about 6 hours of assembly. Few process steps and no tooling costs. — [Howie 2017](https://dfn.gfo.rocks/documents/papers_reprints/Howie+_2017_How_to_build_a_continent_scale_fireball_camera_network.pdf)
- 3D-printed outdoor housings: ASA is recommended over PETG for UV and heat. — [allskyteam guide](https://allskyteam.github.io/allsky/allsky_guide/things/allskykamera.html)
- **FCC.** §15.23 exempts only devices that are "not marketed, not constructed from a kit, and built in quantities of five or less for personal use", so a **sold kit is not exempt**. The older kit rule required that all compliance-critical parts be supplied with the kit and that at least two units be assembled per the instructions and tested. Verification and DoC were merged into the **Supplier's Declaration of Conformity (SDoC)** in 2017; the Class B (residential) limits are unchanged. — [eCFR Part 15 Subpart A](https://www.ecfr.gov/current/title-47/chapter-I/subchapter-A/part-15/subpart-A); [GPO CFR 2012 §15.23](https://www.gpo.gov/fdsys/pkg/CFR-2012-title47-vol1/pdf/CFR-2012-title47-vol1-sec15-23.pdf); [Federal Register 2017-23217](https://www.federalregister.gov/documents/2017/11/02/2017-23217/authorization-of-radiofrequency-equipment); [ComplianceGate SDoC guide](https://compliancegate.com/fcc-sdoc)
- Retail and kit reference prices: GMN DIY about £150–200 or about €200; CMN pre-built €355 with enclosure (2020). AllSky7 price was not found. — [SPA](https://www.popastro.com/meteor/?p=4069); [RPi magazine](https://magazine.raspberrypi.com/articles/global-meteor-network); [CMN 2020](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2020/08/Cjenik-METEOR_KAMERE_2020_08_01.pdf)

### Inferences
- If the product uses pre-certified IP camera boards and a Pi or CM5 (which carry their own FCC/CE paperwork), the system still needs its own Class B SDoC as a composite unintentional radiator. Any LTE or Wi-Fi module should be a pre-certified modular grant. In the EU and UK: CE/UKCA under the EMC Directive, plus LVD if mains-powered, RED if radio is included, RoHS and WEEE registration. These are general knowledge and were not sourced this session.

### Gaps
- No CERN-OHL or OSHWA, no open-science distribution case studies (AudioMoth, Raspberry Shake, PurpleAir, OpenFlexure), no IP66/67 test-house costs, no injection-mould or die-cast enclosure quotes, and no HardwareX enclosure papers were researched this session.
- **Privacy and legal (key question 10) was not researched.** GMN's practice of masking houses and trees in detection masks is documented only as a false-alarm measure ([SPA](https://www.popastro.com/meteor/?p=4069)), not as privacy policy.
