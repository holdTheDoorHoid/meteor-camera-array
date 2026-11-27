# Round 2 prices (checked 2026-11-26, US buyer, USD unless stated)

Method and honesty notes:
- "Page" = I opened the page and read the value (the fetch tool returns a model-summarised version of the page, so treat figures as read-once). "Snippet" = came only from a search-result summary; confirm before relying on it. "Datasheet" = read from a maker's page or PDF.
- Blocked or refused the fetch (HTTP 403/429/timeouts): Newegg, CDW, B&H, Staples, Zoro, Micro Center, Walmart (bot check), Kingston, Crucial, TME, Newark, Samsung (no spec content), RS Online, Seagate (404), Beelink (429). Anything attributed to those is Snippet.
- Search snippets frequently carried undated or stale prices (several at 2025 levels). Memory and SSD prices in 2026 are far above 2025; low outliers below are flagged as probably stale.
- No price is estimated. "not found" means not found.

---

## 1. Indoor computer

Requirement check: hardware H.264 decode via VA-API/Quick Sync and the ability to sustain five 4K25 streams were NOT verified from any page. Intel iGPU/AMD VCN support for H.264 is general knowledge, not a finding here. Whether five 4K25 decodes fit in an N-class iGPU is unverified.

### 1a. Complete small PCs

| Part | Key specification | Seller | Part number | Price (currency, date) | Stock | Source URL | Page or snippet |
|---|---|---|---|---|---|---|---|
| Low tier: Beelink Mini S13 | Intel N150, 16 GB (soldered per source), 500 GB. Below the 32 GB requirement | Amazon (Beelink storefront) | Mini S13 | $349 (2026-11-01 tracker; also 10-19) | listed; 6 listings | https://computingforgeeks.com/mini-pc-prices/ | Page (third-party price tracker, Amazon prices dated Nov 1) |
| Low tier: N305/N355 with 32 GB | | | | not found | | | |
| Low tier: Minix NUC355 | Intel Core 3 N355, 16 GB DDR5, 512 GB | Best Buy | NUC355 | $999.99 (undated; summary called it likely an outlier); launch price said to be $399 | not found | https://www.bestbuy.com/product/minix-nuc355-mini-pc-intel-core-3-processor-n355-16gb-ddr5-512gb-m-2-2280-pcie-3-04-nvme-ssd-windows-11-pro/CGCLX97PVV | Snippet |
| ASUS NUC 14 Essential barebone | N150 class, no RAM or SSD | Amazon | not read | $235 (2026-11-01) | listed | https://computingforgeeks.com/mini-pc-prices/ | Page (tracker) |
| Mid tier: Geekom IT12 | Core i3-12300HE or Core Ultra 5 125U, up to 64 GB, up to 7 TB; sold with RAM options | Geekom | IT12 | $469 to $699 (page, 2026-11-26; configuration not tied to price) | stock not stated | https://www.geekompc.com/intel-mini-pc/?orderby=price | Page |
| Mid tier: Geekom IT12 Max | Core Ultra 5 125U (RAM not stated) | Geekom | IT12 Max | $649 (was $749) | not stated | same | Page |
| Mid tier: Geekom IT11 | i5-1155G7, up to 64 GB | Geekom | IT11 | $579 to $599 | "Limited stock" | same | Page |
| Mid tier: Geekom GT13 Max | Core Ultra 9 185H, up to 64 GB | Geekom | GT13 Max | $849 (was $1,299) | not stated | same | Page |
| Mid tier: Geekom IT13 2026 | Core Ultra 7 356H or i9-13900HK, up to 64 GB | Geekom | IT13 2026 Edition | $799 to $1,399 | not stated | same | Page |
| Mid tier: Beelink SER8 | Ryzen 7 8745HS/8845HS, 32 GB, 1 TB, 2.5 GbE | Amazon | SER8 | $859 (Oct 10 to Nov 1); two listings $1,099 by Nov 6; Beelink storefront $819 "ships later"; 8845HS 32 GB/1 TB $939, sold out by Nov 6 | mixed | https://computingforgeeks.com/mini-pc-prices/ | Page (tracker) |
| Mid tier: Minisforum UM880 Plus | Ryzen 7 8845HS, 32 GB/512 GB $775; 32 GB/1 TB $829 to $919; 16 GB/512 GB $639; barebone $349 | Amazon | UM880 Plus | prices as listed, 2026-11-01 | listed | same | Page (tracker) |
| Mid tier: Minisforum UM870 barebone | Ryzen 7 8745H class, no RAM/SSD | Newegg | not read | $303.00 (undated) | not found | Newegg search result | Snippet |
| Mid tier: Asus NUC 15 Pro | Core Ultra 7 255H, 32 GB DDR5, 1 TB | Newegg | not read | $1,227.37 (undated) | not found | https://www.newegg.com/p/1VK-001S-02YN7 | Snippet |
| Mid tier: Asus NUC 15 Pro+ | Core Ultra 9, 32 GB, 1 TB | Best Buy | not read | $1,406.99 (was $1,429.93) | not confirmed | https://www.bestbuy.com/product/asus-nuc-15-pro-plus-intel-core-ultra-9-32-gb-1-tb-ssd-mini-pc-intel-arc-140t-windows-11-silver/JJGGLHL8HZ | Snippet |
| Mid tier: GMKtec EVO-X2 | Ryzen AI Max+ 395, 64 GB soldered, 1 TB | Amazon | EVO-X2 | $2,199.99 (2026-11-01) | listed | https://computingforgeeks.com/mini-pc-prices/ | Page (tracker) |
| Workstation SFF, new: HP EliteDesk 8 Mini | Core Ultra 9, 32 GB, 512 GB | Staples | not read | $2,638.87 (undated) | not found | Staples search result | Snippet |
| Workstation SFF, refurbished: Dell OptiPlex Micro | i7-9700T, 32 GB, 1 TB | Staples | not read | $799.99 (undated) | not found | Staples search result | Snippet |
| Workstation SFF, refurbished: HP EliteDesk 800 G6 Tiny | 32 GB DDR4, 2 TB SSD | Newegg | not read | $632.22 (undated) | not found | Newegg search result | Snippet |
| Workstation SFF: Dell Pro Micro QCM1250 / Lenovo ThinkCentre M90q Gen 4, 32 GB | | | | price not found | | | |

Tracker context (Nov 1): RAM and SSD cost is what pushed mini-PC prices up; a UM880 Plus barebone ($349) plus 32 GB DDR5 SO-DIMMs ($499.99) plus 1 TB NVMe ($156.77) came to $1,005.76 versus $829 for the complete box. So a complete box with 32 GB can be cheaper than barebone plus memory.

### 1b. Memory kits (current prices; huge spread, mostly Snippet)

| Part | Key specification | Seller | Part number | Price (currency, date) | Stock | Source URL | Page or snippet |
|---|---|---|---|---|---|---|---|
| Crucial 64 GB (2x32 GB) DDR5-5600 SO-DIMM kit | CL46 | Newegg | CT2K32G56C46S5 | $614.95 and $619.99 (two listings, undated) | not found | https://www.newegg.com/p/N82E16820156317 | Snippet |
| Same | | Walmart (third-party) | same | $409.99 (undated) | not found | https://www.walmart.com/ip/pixVkmC/2506325341 | Snippet |
| Same | | CDW | 7575677 | $117.99 (was $192.99); likely stale, other CDW listing of same specs $329.99 backordered | backordered on the second | https://www.cdw.com/product/crucial-64gb-ddr5-5600mhz-sodimm/7575677 | Snippet (page 403) |
| Same | | Amazon | | $130 per Tom's Hardware deal article, date not shown; almost certainly pre-shortage | | https://www.tomshardware.com/pc-components/ddr5/you-can-snag-this-64gb-crucial-ddr5-5600-so-dimm-kit-for-just-usd130-at-amazon | Page (headline only, undated) |
| Kingston FURY Impact 32 GB (2x16) DDR5 | | Walmart | KF564S38IBK2-32 | $476.99 (strikethrough $684.99), undated | not found | https://www.walmart.com/ip/262048470 | Snippet |
| 32 GB DDR5 SO-DIMM (market) | Notebookcheck: cheapest 32 GB DDR5 kit about $439 vs $80 to $120 a year earlier, undated | various | | about $439 | | Notebookcheck article via search | Snippet |
| 32 GB DDR5 SO-DIMM (tracker) | | Amazon | | $499.99; a single 16 GB SO-DIMM $239.99 (Nov 2026 tracker) | | https://computingforgeeks.com/mini-pc-prices/ | Page (tracker) |
| Corsair Vengeance 32 GB (2x16) DDR5-5600 SO-DIMM | | Corsair | CMSX32GX5M2A5600C48 | $459.99 on page showing April 2026 delivery, so possibly stale | | https://www.corsair.com/ca/en/p/memory/cmsx32gx5m2a5600c48/vengeance-ddr5-sodimm-32gb-2x16gb-ddr5-5600mts-pc5-44800-cl48-1-1v-cmsx32gx5m2a5600c48 | Snippet |
| 32 GB (2x16) DDR4-3200 SO-DIMM | | Best Buy | Crucial CT2K16G4SFRA32A | $265.43 | not found | https://www.bestbuy.com/site/6462508.p | Snippet |
| Same class | | Newegg | G.SKILL F4-3200C22D-32GRS | $269.98 | not found | https://www.newegg.com/g-skill-32gb-260-pin-ddr4-so-dimm/p/N82E16820374024 | Snippet |
| Same class | | CDW | Total Micro 2x16GB | $282.99 (was $338.00) | not found | https://www.cdw.com/product/total-micro-2x16gb-memory-ddr4-3200/7177177 | Snippet |
| 64 GB DDR4 SO-DIMM kit | | | | not found | | | |

Market context (Snippet, Tom's Hardware / XMG): DDR5 SO-DIMM cost about 6 times mid-2025; a 64 GB DDR5-5600 desktop kit averaged $1,118 on 2026-08-17 (vs $191 a year earlier); shortage expected through 2027.

---

## 2. Storage (needs about 200 TB written per year; 5 years = about 1,000 TB)

TBW figures marked "derived" are DWPD x capacity x 365 x 5 and are mine, not a maker's printed number.

| Part | Key specification | Seller | Part number | Price (currency, date) | Stock | Source URL | Page or snippet | Survives 200 TB/yr x 5 yr? |
|---|---|---|---|---|---|---|---|---|
| WD Red SN700 2 TB M.2 NVMe | 2,500 TBW | Walmart | WDS200T1R0C | roughly $600 (tracker snippet $599.95); Walmart listing out of stock | out of stock at Walmart | https://www.walmart.com/ip/704418807 | Snippet | Yes (2,500 vs 1,000) |
| WD Red SN700 4 TB | 5,100 TBW | Walmart | WDS400T1R0C | $1,219.99 (Walmart); Staples $1,890.99; tracker $1,425 to $1,699.99 | not found | https://www.walmart.com/ip/224145175 | Snippet | Yes |
| Seagate FireCuda 530R 2 TB | 2,400 TBW (B&H); Best Buy's page claims 5,050 TBW, looks wrong | Best Buy | ZP2000GM3A063 (B&H) | $180.49 (was $329.99), date unknown, probably pre-shortage | not found | https://www.bestbuy.com/site/seagate-firecuda-530r-2tb-internal-ssd-pcie-gen-4-x4-nvme/6581744.p | Snippet (price suspect: far below WD tracker prices) | Yes if 2,400 holds |
| FireCuda 530R 4 TB | TBW unclear (sources say 1,100 or 5,050) | Best Buy | | $519.99 (date unknown) | not found | Best Buy listing | Snippet | Unconfirmed |
| Samsung PM9A3 M.2 960 GB | 1 DWPD per one seller, 1.3 DWPD per another; the U.2 960 GB is listed at 1,752 TBW at Newegg | CDW | MZ1L2960HCJR-00A07 | $699.99 | backordered | https://www.cdw.com/product/samsung-pm9a3-960gb-m.2-solid-state-drive/6815347 | Snippet | 1,752 TBW would pass but 960 GB only |
| Samsung PM9A3 M.2 1.92 TB | endurance about 3,504 TBW derived at 1 DWPD; price not found for M.2 | | MZ1L21T9HBLS | not found; U.2 1.92 TB at Newegg out of stock | | | Snippet | Yes if 1 DWPD |
| Micron 7450 PRO M.2 22110 1.92 TB | PCIe 4.0; TBW not read | Newegg (third-party) / CDW | | $1,198.83 and $1,202.20 (Newegg); $1,850.94 other listing; CDW $1,793.99 (list struck $4,210.53) | not found | https://www.newegg.com/p/0D9-003D-00328 | Snippet | Endurance not found |
| Micron 7450 or 7400, 2 TB / 4 TB | | | | not found | | | | |
| Kingston DC600M 1.92 TB 2.5" SATA | 1 DWPD, 3,504 TBW | CDW | SEDC600M/1920G | $1,425.42 (CDW), $1,518 (SHI), $1,250.30 (Staples Advantage) | not found | https://www.cdwg.com/product/kingston-dc600m-ssd-mixed-use-1.92-tb-sata-6gb-s/7434051 | Snippet | Yes |
| Kingston DC2000B | M.2; only 240/480/960 GB exist; 960 GB = 700 TBW, 0.4 DWPD | Mouser listing | | price not found | | https://www.mouser.in/new/kingston/kingston-dc2000b-data-center-ssds | Snippet | No (700 < 1,000) |
| Solidigm D7-P5520 1.92 TB U.2 | 3.5 PBW per Adorama; Solidigm page shows only a line figure of 28.0 PBW (largest capacity); no M.2 | CDW / Newegg | | $1,498.99 (CDW), $1,575.00 (Newegg), $1,799.99 out of stock | mixed | https://solidigm.com/products/data-center/d7/p5520.html | Page (endurance) + Snippet (price) | Yes (3,500 TB) |
| Solidigm D7-PS1010 1.92 TB | form factors U.2/E3.S | CDW | | $2,239.99 (U.2); Newegg third-party $1,595.00 | | https://www.cdw.com/product/solidigm-d7-ps1010-1.92-tb-solid-state-drive-u.2-15mm-internal-pci-expr/9110359 | Snippet | Endurance not found |
| WD Purple Pro 8 TB (WD8002PURP) | 550 TB/yr workload (WD) | Walmart | WD8002PURP | $239.99 and $305.99 (two undated Walmart listings) | not found | https://www.walmart.com/ip/5463092504 | Snippet | Yes (550 > 200) |
| Seagate IronWolf Pro 8 TB | 550 TB/yr line figure, not confirmed for this size | Best Buy | ST8000NT001 | $269.99 | not found | https://www.staples.com/seagate-ironwolf-pro-8tb-3-5-sata-iii-internal-hard-drive-st8000nt001/product_IM106KP50 | Snippet | Yes if 550 holds |
| WD Red Plus 8 TB | 180 TB/yr | Best Buy | | $224.99 | not found | https://www.bestbuy.com/site/10180244.p | Snippet | No (200 > 180 TB/yr) |
| Seagate SkyHawk AI 8 TB+ | | | | not found | | | | |

Notes: WD's workload rate counts TB read plus written, annualized, so reads of the day's recordings add to the 200 TB. A hard disk at this write rate is fine on its rating; SSD prices in 2026 are high enough that the HDD is much cheaper per terabyte of working area.

---

## 3. 802.3bt PD splitters (12 V) and injectors

| Part | Key specification | Seller | Part number | Price (currency, date) | Stock | Source URL | Page or snippet |
|---|---|---|---|---|---|---|---|
| Planet industrial PoE++ splitter | **Type 4** 802.3bt; 12 V up to 6.8 A (DIP-selectable 12/19/24 V), up to 70 W; -40 to 75 C; IP30 (not outdoor-sealed); 10G multi-gig | Planet (spec), IPC2U (US) | IPOE-176S | "price on request" (IPC2U); EUR 162.49 (aio.lv); GBP 100.54 to 199 (UK) | not stated | https://www.planet.com.tw/en/product/ipoe-176s ; https://ipc2u.com/catalog/ipoe-176s/ | Datasheet (spec), Page (IPC2U) ; UK/EU price Snippet. No US price found |
| Planet splitter | **Type 3** PD; 12 V 5 A, 60 W; -40 to 75 C; IP67, IK10 | Planet; US price from L-com below | IPOE-175S | RS UK GBP 156.63 (earlier note) | | https://www.planet.com.tw/en/product/ipoe-175s | Datasheet |
| L-com outdoor splitter | **Type 3** PD per title; 12 V 5 A, 60 W max; IP67; temperature not on page | L-com | POESOD1GBT-LC | $211.99 (1-9), $207.75 (10-24), 2026-11-26 | 80 available to ship | https://www.l-com.com/poe-splitter-metal-industrial-ip67-outdoor-gigabit-802.3bt-802.3at-plus-1-port-60w-12v-type-3-pd-end-span-mid-span-poesod1gbt-lc | Page |
| Procet PoE splitter | 802.3af/at/bt compliant, 12 V 5.95 A (about 71 W); Type not stated; temperature not found | Newegg | PT-PD208GBH-12 | $179.99 (undated) | not found | Newegg search result | Snippet |
| Intellinet industrial splitter | 60 W input, 12 V output, IP30, DIN | Newegg | 508940 | $137.99 (undated) | not found | https://cdn.shopify.com/s/files/1/0020/4433/0057/files/508940_datasheet_english.pdf (datasheet existence only) | Snippet |
| 90 W industrial splitter, 12-48 V DIP, "-40C to 75C" in URL | 802.3bt, 90 W per title | Staples | POESLT1G48V | $172.13 | not found | https://www.staples.com/industrial-gigabit-poe-splitter-90w-power-over-ethernet-poe-splitter-12-48v-dc-splitter-802-3bt-ultra-poe-40c-to-75c/product_IM18NT075 | Snippet |
| Linovision POE-SP01BTV | manual PDF unreadable to the tool | Linovision | POE-SP01BTV | not found | | https://global.linovision.com/cdn/shop/files/POE-SP01BTV_User_Manual_V2.pdf | Not read |
| TRENDnet TPE-119GI / TI-PG102, UCTRONICS, Advantech, Silvertel Ag5810, TI evaluation modules | | | | not found | | | |
| Type 4 injector, industrial | 802.3bt 90 W, -40 to 75 C | CDW | StarTech POEINJ1G90W | $224.99 to $229.99 (earlier round, snippet) | | https://www.cdw.com/product/startech-industrial-gigabit-poe-injector-90w-802.3bt-poe-52v-56vdc-ultra/6290618 | Snippet (not re-checked) |
| Type 4 injector, industrial | 802.3bt, -40 to +75 C, IP30 | CDW | Tripp Lite NPOEI-90W-1G | $254.99 (earlier round, snippet) | | https://www.cdw.com/product/tripp-lite-gigabit-ethernet-poe-injector-industrial-90w-poe-ip30-1-port/6692270 | Snippet (not re-checked) |
| Type 4 injector, consumer | 90 W 802.3bt | Newegg | Cudy POE350 | $126.99 (earlier round) | | https://www.newegg.com/p/0XM-06Z5-00002 | Snippet |

Reading: the only splitter whose maker page says Type 4 with 12 V at about 70 W is the Planet IPOE-176S (IP30 only; needs its own sealed box; no US price). The IP67 parts that have prices (L-com, Planet 175S) are Type 3 at 60 W.

---

## 4. Ethernet surge protectors rated for 802.3bt

| Part | Key specification | Seller | Part number | Price (currency, date) | Stock | Source URL | Page or snippet |
|---|---|---|---|---|---|---|---|
| L-com outdoor/indoor data line protector | Title says 802.3bt, "GbE, PoE++"; 60 V; "IP 65 applications"; no wattage, no 4-pair statement, no temperature on page | L-com | LPXT-WP-GB-POE++60V | $246.99 (1-9), $237.11 (10-24), 2026-11-26 | "Available for backorder", no quantity | https://www.l-com.com/surge-protector-data-line-protector-indoor-outdoor-1gb-poe-8023bt-60v | Page |
| L-com indoor shielded RJ45 protector | "Passes PoE++ per IEEE 802.3bt"; wattage not listed | L-com | LPXTRJ45-GBPOE++ | $171.99 (1-24), 2026-11-26 | "Available for backorder" | https://www.l-com.com/surge-protector-data-surge-protector-indoor-gigabit-ethernet-poe-ieee-8023bt-shielded-rj45 | Page |
| Tripp Lite / Eaton outdoor in-line | IP68, Cat5e/6, snippet says 802.3bt: 90 W PSE, 71 W at PD | Office Depot | B110-SP-CAT-OD (OD2 variant is the 802.3bt one per snippet) | $104.99 (undated, may be the older model) | not found | https://www.bestbuy.com/product/eaton-tripp-lite-series-outdoor-in-line-poe-surge-protector-ip68-rated-1-gbps-cat5e-6-iec-compliant-110-punch-unknown/J78C5ZRZ98/sku/11147677 | Snippet |
| Ubiquiti ETH-SP-G2, TRENDnet, Ditek, Citel, APC PNET1GB | | | | not found | | | |

Earlier search snippets gave L-com $201.99 and $101.99 for these two families; the pages read today show $246.99 and $171.99, so the snippet prices were wrong or stale.

---

## 5. Industrial small gigabit switch (-40 to +75 C or better, 12 V input)

| Part | Key specification | Seller | Part number | Price (currency, date) | Stock | Source URL | Page or snippet |
|---|---|---|---|---|---|---|---|
| Planet industrial 8-port | 8x GbE; 12-48 V DC redundant; **6.72 W**; -40 to 75 C | Planet (spec); Newegg lists it | IGS-801T | no price on Planet page; Newegg price not read | | https://www.planet.com.tw/en/product/igs-801t | Datasheet |
| Antaira 8-port | 8x GbE; 12-48 VDC redundant; -40 to 75 C; power draw not on page | Antaira | LNX-C800G-T | $369.00 (Antaira page, 2026-11-26); MRO Supply $380; Zoro $494.99 | not stated | https://www.antaira.com/products/unmanaged-gigabit/LNX-C800G-T | Page (Antaira); others Snippet |
| TRENDnet industrial 8-port | 12-56 V DC, no PSU; temperature not read | CDW | TI-G80 | $121.99 (earlier note; SHI $143) | | https://www.cdw.com/product/trendnet-ti-g80-switch-8-ports-unmanaged/4012855 | Snippet |
| Ubiquiti UniFi Flex | 5 ports (1 uplink + 4 PoE+ + 1 PoE++ port per spec text); **no 12 V input**: powered by 802.3af/at/bt PoE (50-57 V) or 60 W adapter; -40 to 55 C with 46 W PoE output, -40 to 65 C with 25 W output; 5 W draw without PoE output, 51 W with | Newegg | USW-Flex | $111.49 (undated) | not found | https://techspecs.ui.com/unifi/switching/usw-flex | Page (spec); price Snippet |
| Ubiquiti USW-Flex-Mini | | | | not found | | | |
| Advantech EKI-2728, Netgear industrial, Linovision | | | | not found | | | |
| Advantech EKI-2528I-M12-AE | Fast Ethernet only, -40 to 75 C | Advantech | | not gigabit; price not found | | https://buy.advantech.com/I-O-Devices-Communication/Industrial-Communication-Ethernet-Switches-Unmanaged-Switches/model-EKI-2528I-M12-AE.htm | Snippet |

Lowest credible: TRENDnet TI-G80 at about $122 if its temperature range is confirmed (not read), otherwise Planet IGS-801T (price needs a quote) or Antaira at $369. The Flex needs a PoE feed, not 12 V.

---

## 6. Helper computers (cold-rated, camera input, PPS-capable GPIO)

| Part | Key specification | Seller | Part number | Price (currency, date) | Stock | Source URL | Page or snippet |
|---|---|---|---|---|---|---|---|
| Raspberry Pi 5 4 GB (reference) | 0 to 70 C per your brief; 2 x 4-lane CSI/DSI, 40-pin GPIO | Adafruit | PID 5812 | $130.00, 2026-11-26 | 18 in stock, limit 2 | https://www.adafruit.com/product/5812 | Page |
| Raspberry Pi Compute Module 5 | **-20 to +85 C** (product brief); 2 x 4-lane CSI/DSI; GbE; 30 GPIO; USB 3.0 | Raspberry Pi | CM5 | "from $67.50" (page, no per-variant table); dev kit $195 | "available now" | https://www.raspberrypi.com/products/compute-module-5/ ; https://pip-assets.raspberrypi.com/categories/944-raspberry-pi-compute-module-5/documents/RP-008181-DS-10-cm5-product-brief.pdf | Page + Datasheet. No -40 C CM5 variant found |
| Raspberry Pi Compute Module 4 standard | -20 to +85 C | Raspberry Pi | CM4 | not read | | https://www.raspberrypi.com/documentation/computers/compute-module.html | Page |
| Raspberry Pi Compute Module 4 extended | **-40 to +85 C** on "ET" variants; some in-stock at resellers, others built to order with MOQ | Raspberry Pi / resellers | e.g. CM4001000ET, CM4104016ET (ET suffix from a snippet) | about $50 base and $85 for CM4104016ET at MOQ 2 (2025 snippet; July 2026 brief price table not extracted) | not confirmed | https://www.raspberrypi.com/news/new-extended-temperature-range-for-compute-module-4/ | Page (range); part numbers/prices Snippet |
| Revolution Pi Connect 5 (CM5) | -25 to +55 C (vendor); distributor says max 60 C | RS UK | Connect 5 | GBP 623.37 (indicative) | listed | https://uk.rs-online.com/web/p/ipc-industrial-computers/0428430 | Snippet; fails -40 |
| Sfera Labs Strato Pi Max (CM4/CM5) | -40 to 85 C per Electronics Lab (article inconsistent on module); DIN rail | Sfera Labs | Strato Pi Max XS | EUR 425 (CM4W), EUR 435 (CM5), 2024 article | not found | https://www.electronics-lab.com/sfera-labs-strato-pi-max-industrial-computer-adds-rp2040-based-power-management-dual-sd-card-redundancy-and-up-to-16x-rs-485-ports/ | Snippet |
| Sfera Labs Strato Pi CM | temperature not found | | | from $290 per Raspberry Pi magazine | | https://magazine.raspberrypi.com/articles/strato-pi-cm-review | Snippet |
| Seeed reComputer R1000 (CM4) | temperature not found | Seeed | | $209 at announcement | | https://wiki.seeedstudio.com/recomputer_r/ | Snippet |
| Waveshare CM5/CM4 industrial carriers | | | | not found (category URL 404) | | | |
| BeagleBone Black Industrial | -40 to +85 C; AM3358; **no MIPI CSI** | Farnell India / element14 | 102110423 | US$66.49 ex VAT (Farnell India); not a US seller | 6,079 per snippet | https://il.farnell.com/beagleboard/102110423/development-board-arm-cortex-a8/dp/4722442 | Snippet |
| BeaglePlay | 0 to 70 C (Farnell datasheet per snippet); not cold-rated | SparkFun | 102110762 / DEV-22659 | $99.00, $94.05 at 25+, 2026-11-26 | In stock | https://www.sparkfun.com/beagleplay.html | Page (price); temperature Snippet |
| Toradex Verdin iMX8M Plus | -40 to 85 C and MIPI CSI per Farnell snippet | Future Electronics / element14 | 00581101 (4 GB) | $221.49 (Future); $355.86 (element14 NZ listing, 5 in stock) | Future: 0 stock, 26-week lead | https://developer.toradex.com/products/verdin-som-family/modules/verdin-imx8m-plus | Snippet; carrier board not priced |
| Polyhex DEBIX Model B | i.MX 8M Plus; -40 to 85 C; MIPI CSI | RS Ireland | EMB-iMX8MP-04 | EUR 142.95 ex VAT | 553 in stock | https://ie.rs-online.com/web/p/microcontroller-development-tools/2619844 | Snippet; no US listing found |
| Firefly AIO-3562JQ | RK3562; -40 to 85 C; 2 MIPI CSI; Linux 5.10 images | Firefly | AIO-3562JQ | not found | | https://www.cnx-software.com/2024/05/23/firefly-aio-3562jq-rockchip-rk3562-sbc-for-industrial-applications-isolated-io-rs485-rs232/ | Snippet |
| Radxa, Olimex, Advantech boards | | | | not found | | | |

Not checked for any board: whether the IMX296 Global Shutter camera has a working driver on non-Raspberry-Pi platforms. Only Raspberry Pi hardware is known here to support that sensor natively.

---

## 7. Heaters, thermostat, fan (12 V)

| Part | Key specification | Seller | Part number | Price (currency, date) | Stock | Source URL | Page or snippet |
|---|---|---|---|---|---|---|---|
| Stego CSK 060 touch-safe enclosure heater | 10 W, 12-30 V AC/DC, 98x38x75 mm, DIN clip | TME | 06040.1-00 | $34.98 at 1+ | stock count shown as null | https://www.tme.eu/en/details/06040.1-00/heating-elements/stego/ | Snippet (page 403) |
| Same (Stego 060401-00) | | Newark | 060401-00 | $99.82 to $142.11 (offers) | out of stock | https://www.newark.com/stego/060401-00/encl-heater-12-30v-10w-35mm-din/dp/08X3756 | Snippet (page timed out) |
| Stego CSK 060 20 W, 24 V | 20 W, 24 V (not 12 V) | RS UK | 182-9817 | GBP 43.16 | | https://uk.rs-online.com/web/p/enclosure-heaters/1829817 | Snippet |
| Stego RC 016, DBK, Hoffman, Pfannenberg 12 V PTC | | | | not found | | | |
| Omega KHLVA polyimide film heaters | listed at 28 V rating, no 12 V model found; Omega page price $90.34 (1-4) to $76.79 (100+), series-wide, not model-specific | Omega | KHLVA series | $90.34 per Omega series page | | https://omega.com/en-us/p/khra-khlva-kha-series | Snippet |
| Minco, Keenovo 12 V film heaters | | | | not found | | | |
| Stego thermostat, NC, KTO 011 | NC contact, -10 to +50 C setpoint variant exists; a few-degrees-above-freezing version and US price not found | RS UK | KTO 011 | not found | | https://nz.rs-online.com/web/p/thermostats/2301230 | Snippet |
| Stego KTO 111 / 11100.0-02 NC thermostat | adjustable NC, 3 A, DIN | Farnell | 11100.0-02 | US$20.864 (1), US$15.209 (20+) | | https://il.farnell.com/stego/11100-0-02/thermostat-small-din-rail-nc/dp/4162619 | Snippet |
| Sensata Klixon | | | | not found | | | |
| Sanyo Denki San Ace 60T 60x60x25 mm 12 V fan | **-40 to +85 C** (Digi-Key listing and Sanyo Denki technical report); 4-wire | Digi-Key; RS Australia | 9GT0612P4G001 | Digi-Key US price not read; RS AU $112.64 ex GST (not US); Farnell listing "no longer stocked" | Digi-Key: 16-week manufacturer lead time | https://azcus.digikey.com/en/products/detail/sanyo-denki-america-inc/9GT0612P4G001/6192346 ; https://sanyodenki.com/archive/document/corporatedata/technicalreport/2015/TR39E_p10_SanAceT_9GT_2nd.pdf | Snippet |
| ebm-papst 612NN, Delta AFB0612H, Sanyo 9G | -20 or -10 C lower limit, so not -40 | Digi-Key | | not found | | https://www.digikey.com/en/products/detail/ebm-papst-inc/612NN/441561 | Snippet |

---

## 8. Mount for a 5-8 kg instrument, lockable tilt and turn

| Part | Key specification | Seller | Part number | Price (currency, date) | Stock | Source URL | Page or snippet |
|---|---|---|---|---|---|---|---|
| Axis T91H61 wall mount | 66 lb (29.9 kg) load; IP66/NEMA 4X/IK10; made for Axis domes, so a fixed bracket; whether tilt or pan can be locked is not stated | Zoro | 5507-641 | $271.99 | not found | https://www.zoro.com/axis-t91h61-wall-mount-for-network-camera-66-lb-load-capacity-aluminum-5507-641/i/G611332238/ | Snippet (page 403) |
| Axis T91G61 | 66 lb (Zoro), "60+ lb" (Provantage) | Zoro / Camerafarm / Staples | 5506-951 | $356.99 (Zoro), $267.98 (Staples) | | https://www.zoro.com/axis-communications-axis-t91g61-wall-mount-for-camera-mount-white-66-lb-load-capacity-aluminum-5506-951/i/G711999911/ | Snippet |
| Datavideo WM-11 | 50 kg (110 lb); wall mount for robotic PT heads (fixed) | AVLGEAR | WM-11 | $259.00 | stock not read (page 429) | https://avlgear.com/products/datavideo-wm-11-professional-wall-mount-for-robotic-pan-tilt-head | Snippet |
| PTZ wall bracket | rated 20 kg | Newegg | 2P0-0647-00478 | $51.46 | not found | https://www.newegg.com/p/2P0-0647-00478 | Snippet |
| Captech pan-and-tilt bracket, stainless | 40 kg max | Captech (Sweden) | 42612 | not found | | https://shop.captech.se/en-GB/Article/42612 | Snippet |
| Shawley WB15 pan/tilt bracket, die-cast | load rating and price not found | | WB15 | not found | | https://sourcesecurity.com/shawley-wb15-technical-details.html | Snippet |
| Videotec, Pelco, RAM Mounts, Rohn, telescope alt-az | | | | not found | | | |

No candidate was confirmed as outdoor-rated with lockable tilt and turn and a rated load of 8 kg or more.

---

## 9. Desiccant

| Part | Key specification | Seller | Part number | Price (currency, date) | Stock | Source URL | Page or snippet |
|---|---|---|---|---|---|---|---|
| Eva-Dry High Capacity renewable dehumidifier | 500 cu ft, absorbs 6-8 oz; "100% renewable" by plugging in to dry; indicator window not stated | Aircraft Spruce | 12-01621 (E-500) | $32.50 each | not stated | https://aircraftspruce.com/catalog/pspages/evadry.php | Page |
| Eva-Dry EDV-365 | renewable | Tractor Supply | EDV-365 | $69.99 | not found | https://www.tractorsupply.com/tsc/product/eva-dry-renewable-dehumidifying-air-dry-system-edv-365 | Snippet |
| Indicating silica gel canister, 100 g (orange to green) | | Walmart | not read | $10.99 | not found | https://www.walmart.com/ip/328876395 | Snippet |
| WiseSorbent 40 g reusable canisters, 5-pack | | Walmart | not read | $16.58 | not found | https://www.walmart.com/ip/40-Gram-Silica-Gel-Desiccant-Moisture-Absorber-Dehumidifier-36/426155471 | Snippet |
| Stego 08400.9-01 vent plug | PG29, IP55; **discontinued**; replaced by 08400.0-02-9002 and Hammond SDA412-2 | Solutions Direct | 08400.9-01 | $11.29 | discontinued | https://solutionsdirectonline.com/stego-enclosure-vent-plug-08400-9-01 | Page |
| Hammond SDA412 breather kit | | mc-mc.com / Solutions Direct | SDA412 | $10.59 | not found | https://www.mc-mc.com/Product/hammond-sda412 | Snippet |
| Dry-Packs, Pelican 1500D desiccant, AGM, Hydrosorbent | | | | not found | | | |

---

## Not found (consolidated)

1. N305/N355/i3-N mini PC with 32 GB or 64 GB at a US price from a page; any Beelink/Minisforum/GMKtec/Asus 64 GB price on a seller page; Intel Quick Sync or VA-API 5x 4K25 decode confirmation; 64 GB DDR4 SO-DIMM kit; Crucial/Kingston own-site memory prices (blocked).
2. Micron 7450/7400 TBW and any 2 TB or 4 TB listing; Kingston DC2000B in 2 TB or larger (does not exist); Seagate SkyHawk AI; US prices for current WD Purple Pro and IronWolf Pro from a readable page.
3. US price and stock for Planet IPOE-176S (IPC2U says "price on request"); Procet and Staples splitter temperature and Type; Linovision, TRENDnet, UCTRONICS, Advantech, Silvertel, TI modules.
4. Ubiquiti ETH-SP-G2, TRENDnet, Ditek, Citel, APC surge protectors; any wattage or 4-pair statement on the L-com pages.
5. Switch power draw for Antaira and TRENDnet; TI-G80 temperature; Planet IGS-801T price; USW-Flex-Mini; Advantech EKI-2728.
6. Waveshare CM5/CM4 carriers; Radxa, Olimex, Advantech boards; extended-temperature CM4 current price table; any -40 C CM5; IMX296 driver support off Raspberry Pi hardware.
7. 12 V polyimide film heater with US seller; Klixon thermostat; 3 to 5 C Stego thermostat; a US price for the Sanyo 9GT fan; Stego RC 016 / Pfannenberg / Hoffman 12 V heaters.
8. Any mount confirmed with lockable tilt and turn plus an 8 kg-plus rating; Videotec, Pelco, RAM, Rohn, telescope brackets.
9. Dry-Packs, Pelican, AGM, Hydrosorbent; indicating-type breather desiccant plugs.
