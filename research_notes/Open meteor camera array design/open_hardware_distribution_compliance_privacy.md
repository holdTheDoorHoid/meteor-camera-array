# Open-science meteor camera: precedents, licensing, manufacturing, compliance, privacy, funding (gap-filling pass, notes as of 2026-11-26)

Method note: findings come from WebSearch result summaries and WebFetch page summaries. Many primary pages (eCFR, EUR-Lex, CERN, OSHWA process pages, GMN wiki) could not be fetched or returned no body text, so several items are flagged as unconfirmed against primary text. Not legal advice; items marked "needs professional advice" should go to a compliance lab or lawyer.

## 1. Precedents: licensing, price, volume, distribution, sustainability

### Takeaway
Open-science hardware that has scaled (AudioMoth, OpenFlexure, TESS-W, GMN RMS) pairs an open design with an outside channel (group buy, distributor, university sale) and a university/nonprofit anchor. Counter-examples (Raspberry Shake, PurpleAir) keep hardware closed and sustain through a company. A small sustainable model for a multi-camera outdoor unit is not documented in anything I found.

### Cited Findings
- AudioMoth was sold via GroupGets group-purchase campaigns run by the Arribada Initiative, with batch rounds such as a v1.1.0 round listing 1,519 units. Current GroupGets listings show kit about $79.99 and Dev board about $89.99 (catalogue prices, not sales). — [GroupGets AudioMoth](https://groupgets.com/audiomoth); [GroupGets campaign 499](https://archive.groupgets.com/campaigns/499-audiomoth-v1-1-0-round-6/show)
- AudioMoth was added to LabMaker in September 2018 (described as its first open-source product in its Earth & Ecology range), for immediate availability at a higher price than GroupGets ($79 reported in 2019 with discounts for 10). — [WildLabs](https://www.wildlabs.net/discussion/audiomoth-now-available-labmaker); [Hackster](https://www.hackster.io/news/the-audiomoth-acoustic-monitoring-device-keeps-tabs-on-wildlife-85b7f256bf43)
- AudioMoth volume: "over 30,000 units produced and sold in first four years" (peer-reviewed study via NSF PAR); earlier figures: over 6,600 by Aug 2019 (Southampton thesis) and over 2,000 in roughly six months around 2018 (SparkFun). — [NSF PAR](https://par.nsf.gov/servlets/purl/10478417); [Southampton thesis](https://eprints.soton.ac.uk/438947/1/Final_thesis.pdf); [SparkFun](https://news.sparkfun.com/2697)
- Raspberry Shake: essentially closed. "With the exception of rsudp, all Raspberry Shake hardware and software products are closed source"; reverse engineering prohibited; integration into resold products needs written authorisation. Shared data gives the company (and gempa) a perpetual, irrevocable, commercial licence; hobbyists/teachers get free access; redistribution of real-time data prohibited. rsudp licence not named on the page. — [Raspberry Shake licence](https://raspberryshake.org/license/)
- Raspberry Boom infrasound sensor: could not confirm anything about its openness or licensing (not in results). Treat as gap.
- PurpleAir: about 30,000 monitors online as of Dec 2022 (CDC document); dual Plantower PMS5003 sensors on an ESP8266; data post-processed in the cloud by a proprietary algorithm; owner can choose public or private. Hardware/data licence terms not found. — [CDC](https://stacks.cdc.gov/view/cdc/208021/cdc_208021_DS1.pdf); [AQ-SPEC](https://aqmd.gov/sensors/purpleair-pa-ii); [PurpleAir community](https://community.purpleair.com/t/our-technology/804)
- Safecast bGeigie Nano: design open (hardware and software); kit was about $450 in 2014 ($75 donated to Safecast), later reseller listings about $850; KitHub reportedly stopped producing the kit in Nov 2020 after 5 years (via Wikipedia); Safecast now lists successors (bGeigieZen, CzechRad in development). Lesson: dependence on a single kit seller and a proprietary high-voltage board made supply fragile. — [Safecast devices](https://safecast.org/devices); [Wikipedia Safecast](https://www.wikipedia.org/wiki/Safecast); [Safecast Google group](https://groups.google.com/g/safecast-devices/c/esA75hxIJ7Q)
- OpenFlexure Microscope: CERN-OHL-S-2.0 per the main repository; kits (non-printed parts for v6) stocked at LabMaker and shipped worldwide; OpenFlexure Industries sells in UK but states it cannot export. NLnet interview: hardware design cost is very high plus medical regulatory work, and the team says they have not found a sustainable business model to fund it yet. — [OpenFlexure repo mirror](https://www.github.com/rwb27/openflexure_microscope); [NLnet interview](https://nlnet.nl/project/OpenFlexure/interview.html); [OpenFlexure forum](https://openflexure.discourse.group/t/openflexure-license-and-commercialization/76)
- TESS-W (STARS4ALL, Universidad Complutense Madrid): TESS-W EUR 275, TESS-P EUR 320, TAS EUR 440 incl. ABS box, TESS-4C EUR 450; "hundreds" of units deployed; described as open hardware/software/data but I could not find a named licence. — [UCM GUAIX TESS](https://guaix.fis.ucm.es/tess/); [UCM instrumentation](https://guaix.ucm.es/instrumentation/photometers)
- GMN RMS: software GPL-3.0; project funded through Patreon and PayPal donations; educators can join outreach programme. — [RMS GitHub](https://github.com/CroatianMeteorNetwork/RMS); [GMN](https://globalmeteornetwork.org/)
- Istrastream (Croatia) price lists: iStreamMeteor PRO (control unit + camera) EUR 400 in 2019; AllSky version with weatherproof enclosure EUR 555 in 2020; 2022 catalogue describes PRO as plug-and-play with Raspberry Pi 4 and IMX307 camera (no price in snippet), PayPal fee 4.4% EU/US/Canada, 5.4% elsewhere. Current prices not confirmed. Arrangement with GMN not found. — [Cjenik 2019](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2019/02/Cjenik-METEOR_KAMERE_20190202.pdf); [Cjenik 2020](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2020/08/Cjenik-METEOR_KAMERE_2020_08_01.pdf); [Cjenik 2022](https://globalmeteornetwork.org/wp-content/uploads/2022/03/CJENIK_2022_Mar_15.pdf)
- UKFAll page: Raspberry Pi GMN camera about GBP 200 self-built (parts currently about GBP 300), ready-made available; AllSky7 about GBP 1,200 (built in Germany or US); institutions' SCAMP/FRIPON about GBP 2,500; UKFAll may place FRIPON cameras on permanent loan to institutions/societies in target areas at no capital cost. — [UKFAll](https://ukfall.org.uk/get-a-camera/)
- AllSky7 (allskycams.com): seven part-sky Sony Starvis IP cameras in one housing with a Qotom Q190S mini PC and PoE; maker says it designs and builds its own PCBs, wiring and housing; "single outdoor climate controlled weather proof housing"; price for AllSky7 not stated (page says systems from "as low as $700"); hardware openness not stated, software uses open-source components. — [AllSkyCams](https://allskycams.com/)
- FRIPON: open-source (FreeTure detection software); cameras typically on roofs of observatories and universities; Vigie-Ciel page lists 100 cameras and 25 radio stations (undated). — [Vigie-Ciel](https://www.fripon.org/vigie-ciel/); [Colas 2014 IMC](https://www.imo.net/imcs/imc2014/2014-54-colas-final.pdf)
- Who anchors each: AudioMoth (University of Southampton/Arribada/Open Acoustic Devices; grants plus sales), OpenFlexure (universities, NLnet grants plus small company), TESS-W (university + EU project STARS4ALL, later foundation), Raspberry Shake (company), PurpleAir (company), Safecast (volunteer nonprofit plus kit seller), GMN (University of Western Ontario-led plus donations), FRIPON (Paris Observatory/CNRS-led institutions), Desert Fireball (Curtin University, ARC LIEF grant). Sourced to the pages above plus [Wikipedia DFN](https://www.wikipedia.org/wiki/Desert_Fireball_Network) and [Devillepoix 2020 GFO](https://www.arxiv.org/pdf/2004.01069).

### Inferences
- A third-party channel (GroupGets/LabMaker/KitHub) lets a university team sell without running stock, but Safecast shows the channel can disappear.
- The multi-camera units sell at roughly GBP 1,200 (AllSky7) to GBP 2,500 (FRIPON), which brackets the planned price range.

### Gaps
- Not found: total units sold for Raspberry Shake, Istrastream, AllSky7, TESS-W (exact), OpenFlexure; licences for TESS-W, AudioMoth (hardware licence, not checked), Raspberry Boom.
- Not researched in this pass (no source collected): FarmBot, OpenROV, Public Lab kits, Smart Citizen Kit, PiKon, Motus/SensorGnome/CTT, Globe at Night/Unihedron SQM.
- Istrastream's current price and its formal relationship with GMN were not found.

## 2. Open hardware licences, software/data interaction, OSHWA, documentation

### Takeaway
CERN-OHL v2 comes in S (strongly reciprocal), W (weakly) and P (permissive) variants; OSHWA certification is self-certified, requires open documentation and charges no listed fee but needs yearly renewal and product registration. Detail on licence text was not obtained from primary sources.

### Cited Findings
- CERN-OHL v2 variants are strongly reciprocal (S), weakly reciprocal (W), permissive (P); v2 uses "reciprocal" rather than "copyleft" because rights are not limited to copyright. — [Wikipedia CERN OHL](https://en.wikipedia.org/wiki/CERN_Open_Hardware_Licence); [OSI CERN-OHL-P](https://opensource.org/license/cern-ohl-p)
- OpenFlexure uses CERN-OHL-S-2.0 and a UK forum thread says it permits making, selling and modifying provided modified versions are shared under the same licence (non-lawyer comment). — [OpenFlexure repo](https://www.github.com/rwb27/openflexure_microscope); [forum](https://openflexure.discourse.group/t/openflexure-license-and-commercialization/76)
- OSHWA certification: self-certify via online form; all parts within creator's control must be open; third-party components such as chips need accessible, shareable datasheets to count as open; each unique product bearing the mark must be registered; documentation links required and kept current; certification lasts one year and renews annually; complaints go to certification@oshwa.org. No certification fee is listed on the requirements page (the $500/$1,000/$10,000 amounts are enforcement fines for unresolved violations). The page does not name accepted licences or mention CERN-OHL. — [OSHWA requirements](https://certification.oshwa.org/requirements.html)
- HardwareX: authors confirm the design is reproducible and available under an open licence; design files must be in an approved immutable repository (e.g. Zenodo/OSF); GitHub/Google Drive not accepted as the archive; editable files per OSHWA's documentation definition. — [HardwareX template](https://zenodo.org/records/5078227/files/HardwareXTemplate_20210707.pdf); [HardwareX submission instructions](https://zenodo.org/record/3944758)
- RMS meteor software is GPL-3.0. — [RMS GitHub](https://github.com/CroatianMeteorNetwork/RMS)

### Inferences
- A common split, commonly seen in practice but not verified here from primary text: hardware under CERN-OHL-W or S, firmware/software under GPL-3.0, documentation/data under CC BY. Needs checking against licence text; legal advice recommended for combining copyleft hardware with GPL software.

### Gaps
- CERN-OHL-S/W/P v2 text, TAPR OHL, and CC-for-hardware discussion not retrieved (CERN site not reachable). The practical differences should be read from cern-ohl.web.cern.ch.
- Journal of Open Hardware guidelines and GOSH documentation recommendations not found. GMN trajectory data licence (CC BY 4.0) not confirmed; the GMN home page stated no data licence.

## 3. Small-volume manufacturing

### Takeaway
No source gave outdoor-enclosure costs specific to this class. General guidance: vacuum casting is cheap for under about 100 parts, aluminium-tool injection moulding takes over in the hundreds. ASA is the usual UV-stable 3D-print material but no independent multi-year outdoor study was found.

### Cited Findings
- Vacuum casting uses silicone moulds costing about $200-$1,000, per-part $10-$100; mould life 50-100 parts (HTV silicone up to 300-500); aluminium injection tooling from about $1,500; steel tooling often over $50,000; casting tolerance about +/-0.3 mm for 0-25 mm. Vendor figures; no firm crossover. — [Quickparts](https://quickparts.com/gb/vacuum-casting-or-injection-moulding/); [Formlabs vacuum casting](https://formlabs.com/global/blog/vacuum-casting-urethane-casting-polyurethane-casting/); [Wevolver](https://www.wevolver.com/article/vacuum-casting-vs-injection-moulding-whats-the-difference)
- ASA: vendors claim outdoor integrity of at least two years (Polymaker; marketing, no method given); an MDPI paper tests ASA-coated ABS in harsh environments; no independent multi-year outdoor evidence found. — [Polymaker ASA](https://wiki.polymaker.com/the-basics/3d-printing-materials/asa); [MDPI](https://www.mdpi.com/2504-477X/4/3/94/xml)
- AllSky7 housing is designed and built in-house by AllSkyCams; Istrastream's AllSky variant includes a weatherproof enclosure (EUR 555 in 2020). — [AllSkyCams](https://allskycams.com/); [Cjenik 2020](https://globalmeteornetwork.org/wordpress/wp-content/uploads/2020/08/Cjenik-METEOR_KAMERE_2020_08_01.pdf)

### Gaps
- Die-cast/polycarbonate stock enclosure with cut-outs, CNC aluminium and sheet-metal costs, Protolabs quotes, and enclosures of AudioMoth, Raspberry Shake, PurpleAir, FRIPON were not found.

## 4. Regulatory compliance (US, EU, UK)

### Takeaway
A mains/PoE computer-plus-cameras unit needs FCC Part 15 Subpart B (SDoC, Class B for consumers), CE/UKCA EMC, RoHS, and GPSR EU responsible-person handling; with Wi-Fi the RED cybersecurity rules (applicable since 1 Aug 2025) bite, and the CRA phases in from Sept 2026 to Dec 2027.

### Cited Findings
- FCC: Raspberry Pi publishes SDoCs declaring Part 15 Subpart B Class B for non-radio products; its radio module (FCC ID 2ABCB-RPIRM0) is a modular grant; the integration guide says the host product still needs Subpart B compliance, the host label carries the module FCC ID, and deviating from approved antennas voids the module's certification. — [Raspberry Pi CM5 SDoC](https://pip.raspberrypi.com/categories/1102-approvals/documents/RP-007497-CF-1-rpi-cm5%20FCC%20sDoC.pdf); [FCC ID RM0](https://fccid.io/2ABCB-RPIRM0)
- A commercial test lab says SDoC is typically used for unintentional radiators and devices using pre-certified RF modules, but testing is still required (interested party). — [Compliance Testing](https://compliancetesting.com/fcc-testing-fcc-certification-for-raspberry-pi-devices/)
- FCC enforcement: settlements have included a $55,000 fine and a three-year compliance plan. — [Cooley](https://products.cooley.com/2021/02/22/fcc-sets-its-sights-on-product-compliance-breaches/)
- Test cost: Subpart B Class B quoted from $660 (JJR lab) up to about $2,500 (forum anecdote via UL); estimates vary and one source is internally inconsistent; CE EMC price not found. — [JJR lab](https://www.jjrlab.com/news/how-much-does-fcc-part-15-b-certification-testing-cost.html); [Compliance Testing cost](https://compliancetesting.com/fcc-certification-faqs/fcc-certification-cost/)
- UK: CE recognition in Great Britain extended indefinitely (legislation in force 1 Oct 2024), so CE or UKCA may be used for EMC and electrical equipment; RoHS recognition also continued; UKCA is not recognised in the EU. — [GOV.UK sector table](https://www.gov.uk/government/publications/product-regulations-by-sector-and-current-approaches-to-product-marking-ukca-and-ce-regimes/product-regulations-by-sector-and-current-approaches-to-product-marking-ukca-and-ce-regimes); [Eurofins](https://www.eurofins.com/electrical-and-electronics/news/uk-government-announces-indefinite-extension-of-ce-marking-recognition-for-18-categories-of-goods/)
- LVD covers 50-1000 V AC and 75-1500 V DC; below that the General Product Safety rules apply. — [European Commission LVD](https://single-market-economy.ec.europa.eu/sectors/electrical-and-electronic-engineering-industries-eei/low-voltage-directive-lvd_en)
- RED delegated act 2022/30 cybersecurity requirements apply from 1 Aug 2025 to internet-connected radio equipment including Wi-Fi; harmonised standards EN 18031-1/-2/-3 (2024). Delegated Regulation 2026/339 repeals 2022/30 with effect from 11 Dec 2027 to avoid overlap with the CRA. — [GOV.UK factsheet](https://www.gov.uk/government/publications/radio-equipment-regulations-2017/regulation-eu-202230-factsheet); [EUR-Lex 2026/339](https://eur-lex.europa.eu/eli/reg_del/2026/339/oj/eng); [BSI](https://www.bsigroup.com/en-ZA/products-and-services/assessment-and-certification/product-testing-certification/radio-equipment-directive-cybersecurity-testing-for-radio-products/)
- CRA (Reg 2024/2847): in force 10 Dec 2024; Article 14 reporting of actively exploited vulnerabilities from 11 Sept 2026; main obligations 11 Dec 2027; open-source stewards' limited obligations from 11 Dec 2027 (sources conflict on whether stewards are covered in Sept 2026); fines up to EUR 15M or 2.5% of turnover for breaches of reporting obligations. — [Goodwin](https://www.goodwinlaw.com/en/insights/publications/2026/09/alerts-lifesciences-technology-preparing-for-eu-cyber-resilience-act); [Travers Smith](https://www.traverssmith.com/knowledge/knowledge-container/the-eu-cyber-resilience-acts-vulnerability-and-incident-reporting-requirements-are-now-live/); [CSA](https://labs.cloudsecurityalliance.org/research/csa-research-note-eu-cra-reporting-deadline-20260903-csa-sty/); contradicted on steward date by [TechTarget](https://www.techtarget.com/cybersecurity/feature/EU-Cyber-Resilience-Act-reporting-What-CISOs-need-to-know)
- CRA and open source: FOSS is in scope only when made available in the course of a commercial activity; recital 18 says providing non-monetised FOSS is not commercial; donations without profit intent and manufacturer funding do not in themselves make it commercial. — [Commission CRA open source page](https://digital-strategy.ec.europa.eu/en/policies/cra-open-source); [OSI](https://opensource.org/blog/diverse-open-source-uses-highlight-need-for-precision-in-cyber-resilience-act)
- GPSR (Reg 2023/988) applies from 13 Dec 2024; products offered to EU consumers need an EU-established responsible person; marketplaces must show manufacturer and responsible person details. — [Commission GPSR Q&A](https://webgate.ec.europa.eu/safety/consumers/consumers_safety_gate/obligationsForBusinesses/documents/Q&A.pdf); [GOV.UK GPSR factsheet](https://www.gov.uk/government/publications/general-product-safety-regulations-northern-ireland/eu-regulation-2023988-on-general-product-safety-factsheet)
- Crowd Supply publishes a CE certification guide and an export-classification (ECCN) note for creators; manufacturer is responsible for conformity assessment under EU rules. — [Crowd Supply CE guide](https://crowdsupply.com/guide/about-ce-certification); [Crowd Supply fulfilment](https://crowdsupply.com/guide/fulfillment-and-logistics)

### Inferences
- A 48 V PoE powered device sits below the LVD 75 V DC floor, so the LVD likely would not apply to the device itself, but the mains PSU/injector would be; no source confirmed this (needs professional advice). Mains-powered version would be within LVD.
- Selling a hardware product commercially likely makes the product itself commercial under the CRA even if the software is open; not confirmed in Commission guidance in my results (my inference, flagged).

### Gaps
- Not obtained: eCFR text of Part 15 for kits (15.101, 2.906, 15.19), FCC KDB on modular approval, WEEE/RoHS registration specifics, CE test lab cost, lightning/PoE surge expectations (IEC 62368, EN 61000-4-5), how GroupGets/Tindie/Seeed/Pimoroni handle compliance (nothing found for GroupGets or Tindie), the Hackaday/SparkFun FCC kit claims unverified.

## 5. Export and import

### Takeaway
I could not confirm whether visible-light CMOS cameras of this class fall under 6A003. The 2024 BIS rule created ECCN 6A293 for cameras with exposure time of about 1 microsecond or faster, and thermal-imaging controls turn on frame rate (9 Hz). Classification needs checking against the current CCL text.

### Cited Findings
- 2024 rule revised licence requirements for certain cameras and added a new ECCN; a related thermal rule uses 9 Hz and 60 Hz frame-rate thresholds. — [Federal Register 2024-03661](https://www.govinfo.gov/content/pkg/FR-2024-02-23/pdf/2024-03661.pdf); [STR Trade](https://www.strtrade.com/trade-news-resources/str-trade-report/february/export-controls-for-cameras-revised)
- DOE guide lists focal plane arrays, image intensifier tubes and low-light-level sensors as the controlled items under 6A002/6A003. — [DOE](https://hrp.doe.gov/Document/DocView/34)

### Gaps
- Actual 6A003 text for visible CMOS, Wassenaar handling, customs duty/battery issues not retrieved (eCFR fetch returned 404). Self-classification or a BIS advisory opinion/classification request is the route; needs professional advice.

## 6. Privacy and legal exposure

### Takeaway
Under the CJEU Ryneš ruling and the ICO's view, a camera that captures public space or neighbours' property falls outside the household exemption, so sky-pointing cameras should be aimed and masked to avoid it. Operator guidance from meteor networks and any aircraft/satellite controversy were not found.

### Cited Findings
- Ryneš (C-212/13, 11 Dec 2014): household exemption does not cover a domestic camera system capturing public space, even partly. — [Hogan Lovells](https://www.hoganlovells.com/en/publications/cctv-cjeu-narrows-the-scope-of-the-household-exemption); [Helbing](https://www.thomashelbing.com/en/wissen/dsgvo-hub/rechtsprechung/1.4.20-eugh-rynes)
- ICO: point cameras away from neighbours, shared and public spaces where possible; if not, data protection law applies, though not unlawful per se. — [ICO domestic CCTV](https://ico.org.uk/for-the-public/domestic-cctv-systems/); [GOV.UK domestic CCTV](https://www.gov.uk/government/publications/domestic-cctv-using-cctv-systems-on-your-property/domestic-cctv-using-cctv-systems-on-your-property)
- Irish DPC: exemption likely applies where images stay within the perimeter of the home and are for personal purposes. — [DPC](https://www.dataprotection.ie/ga/node/524)
- Amateur trackers have identified classified US satellites (e.g. USA 224 from a 2019 tweet), and intelligence community reportedly dislikes it, but no policy on amateur camera footage found. — [NPR](https://www.npr.org/2019/09/02/756673481/amateurs-identify-u-s-spy-satellite-behind-president-trumps-tweet); [Space.com](https://www.space.com/secret-satellites-caught-on-camera)
- UKFAll's camera page contains no privacy or masking guidance; the RMS GitHub page and GMN home page also contain none. — [UKFAll](https://ukfall.org.uk/get-a-camera/); [RMS](https://github.com/CroatianMeteorNetwork/RMS)

### Gaps
- GMN wiki, UKMON, FRIPON, AllSky7, DFN operator guidance on masking horizons, windows and aircraft: not found. US state issues not researched. No controversy about meteor-camera images of aircraft/satellites/military found.

## 7. Funding and programme models

### Takeaway
Seeding models seen: institutional loans (UKFAll permanent loan of FRIPON cameras), donated cameras to schools (GMN, South Africa), annual coordinated funded runs (GMN outreach), and multi-institution partner funding (FRIPON Chile, DFN/GFO partners).

### Cited Findings
- UKFAll may give FRIPON cameras on permanent loan to institutions/societies in target areas at no capital cost. — [UKFAll](https://ukfall.org.uk/get-a-camera/)
- GMN outreach says it funds meteor cameras for a coordinated run each September, subject to funding; schools receive kits prebuilt or student-assembled; cameras donated by an anonymous benefactor via ASSA were installed at two South African schools. GMN size reported variously: over 1,000 cameras (GMN page) vs over 450 in 30 countries (2021 arXiv). — [GMN outreach](https://globalmeteornetwork.org/outreach/2/); [GMN outreach post](https://globalmeteornetwork.org/outreach/wp-json/wp/v2/posts/949); [arXiv 2107.12335](https://arxiv.org/abs/2107.12335)
- FRIPON Chile: stations funded by institutions or individuals who contribute a station; one on a school roof (Chuquicamata). — [arXiv 2312.13576](https://arxiv.org/html/2312.13576v1)
- Global Fireball Observatory established in 2017 with Australian Research Council LIEF support; partners operate independent local networks using DFN technology ("network of networks"). — [Devillepoix 2020](https://www.arxiv.org/pdf/2004.01069)
- OpenFlexure funded in part through NLnet (open-source fund). — [NLnet](https://nlnet.nl/project/OpenFlexure/interview.html)

### Gaps
- Europlanet, IAU OAD, NASA citizen science, Shuttleworth, Sloan, Moore, Mozilla programmes: not researched. Per-station costs for FRIPON/Vigie-Ciel, school host agreements, and DFN hosting terms not found.
