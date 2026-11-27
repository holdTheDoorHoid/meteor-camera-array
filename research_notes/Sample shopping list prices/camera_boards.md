# 4K low-light network camera boards: price and availability survey

Surveyed 2026-11-26. US buyer, samples only. Nothing bought, no accounts, no forms.
Method note: WebSearch snippets plus WebFetch. AliExpress, Amazon and eBay item pages returned 403/404 to the fetcher, so marketplace rows are snippet-only. No price was estimated.

## (a) Table

| Item | Sensor | Processor / firmware | Interface and power | Lens mount | Max fps at 4K | Seller | Price (currency, date) | Min order | Source URL | Verified |
|---|---|---|---|---|---|---|---|---|---|---|
| Videology 801-IP-678 (38x38x10 mm board, 9.5 g) | IMX678 (1/1.8") | Quad-core 64-bit RISC-V, embedded Linux; HTTPS API, ONVIF Profile S, 3 streams, H.265/H.264/MJPEG | Ethernet; 5-15 VDC (2.7 W typ, 4.2 W max at 12 V) or optional PoE board (POE100-RJ or -PB, separate part, extra) | M12 10 mm or 16 mm, with or without heatsink (part-number options; heatsink recommended) | 30 (datasheet "up to 30"; aegis page also shows 5-30 in table) | Videology (US, quote); Aegis Electronics reseller page | Not found. Aegis page says "Please Call for Pricing", not available for direct purchase | Not stated | https://www.videologyinc.com/hubfs/pdfs/pds_801-IP-678-xyzp.pdf ; https://aegis-elec.com/videology-801-ip-678.html | Datasheet and Aegis page read; no price |
| Alibaba "8MP Super Starlight IP Camera Module" IMX678 + Hi3519DV500 | IMX678 (per search snippet) | HiSilicon Hi3519DV500; ONVIF, GB28181, SDK/CGI per snippet; firmware family not stated | Ethernet; PoE not stated; RS485 and USB mentioned | Not stated | Not stated (chip does 4K30 encode per Chinese datasheet) | Alibaba supplier, name not seen | USD 84 per piece for 2-399 pcs; USD 82.99 for 400+ (snippet, 2026-11-26). Shipping not shown | 2 pcs | https://www.alibaba.com/product-introduction/8MP-Super-Starlight-IP-Camera-Module_1601352235849.html | Snippet only (page returned 404 to fetcher) |
| Alibaba Hi3519DV500 IMX678 module, Zhejiang manufacturer | IMX678 (snippet) | Hi3519DV500 | Not stated | Not stated | Not stated | Zhejiang manufacturer (name not seen) | USD 64-75 per piece (snippet range) | 2 pcs | not captured (search result summary only) | Snippet only; URL not retained |
| SIP-K678U-3611 (3.6-11 mm motorized zoom) | IMX678 (1/1.8") | SD3403 (HiSilicon-family); H.265/H.264/MJPEG, ONVIF, RTSP; firmware family not stated | Ethernet/WiFi per title; power not stated | Motorized-zoom lens 3.6-11 mm | Title claims "60fps"; 4K rate not credible/unverified | Reseller mirror china.org.ru (Alibaba listing 1601214323641) | Not found (page returned 403) | Not found | https://china.org.ru/product/1601214323641 | Snippet only |
| eBay "HD 8MP Black Light illumination AI IP Camera Module CCTV Network CMOS Board" | Not named (cannot assume IMX678) | Not stated | Not stated | Not stated | Not stated | eBay seller (not seen) | about USD 30 (snippet only) | 1 | https://www.ebay.com/itm/145072142824 | Snippet only (403). Sensor unknown, may be IMX415-class |
| e-con Systems RouteCAM_CU86_IP67 (IP67 camera) | IMX678 | e-con embedded; GigE Vision/RTSP, H.265 | GigE; PoE injector included in H01R1 kit, not in H02R1 | Fixed lens (included) | Not listed on page | e-con Systems | USD 379 per unit (H01R1 kit with lens, enclosure, PoE injector), seen 2026-11-26. H02R1 no 1-unit price | 1 | https://www.e-consystems.com/order-now/routecam-cu86-ip67.asp | Verified on page |
| Leopard Imaging LI-IMX678-RV-GigE-124H | IMX678 | Rockchip RV1126; H.264/H.265/MJPEG | GigE; 802.3af PoE through M12 | M12 x P0.5 | 15 fps at 4K HDR mode (datasheet) | Leopard Imaging | Not found | Not found | https://leopardimaging.com/wp-content/uploads/2026/06/LI-IMX678-RV-GigE-124H_Datasheet_V0.4.pdf | Datasheet read; no price |
| Vadzo Innova-678CRE / 678CRS | IMX678 | not read | GigE (per press releases) | not read | not read | Vadzo Imaging | Not found | Not found | https://www.newswire.com/news/vadzo-imaging-launches-innova-678cre-8mp-hdr-rolling-shutter-imx678-gige-camera | Snippet only |
| Waveshare IMX678 8MP USB Camera (A) | IMX678 | UVC | USB, not Ethernet. 38x38 mm | not read | 4K per spec | Waveshare | USD 64.99 (snippet) | 1 | https://www.waveshare.com/product/modules/cameras-audio-video/usb-cameras/imx678-8mp-usb-camera-a.htm | Snippet only. NOT a fit (USB) |
| DFRobot IMX678 modules; Arducam IMX678/IMX585 USB3; Khadas K-CM678/K-CM585 (MIPI); Leopard IMX585 USB3 (USD 639) | IMX678/IMX585 | n/a | USB or MIPI | various | various | various | see source pages | n/a | https://www.dfrobot.com/product-3129.html ; https://www.arducam.com/product/arducam-8-3mp-imx678-manual-focus-usb-3-0-camera-module/ ; https://www.digikey.at/en/products/detail/khadas/K-CM678-1/28725642 | Snippet only. NOT Ethernet, listed so nobody re-finds them |
| IDS GV-54J4LE-MB rev 2 (GigE single-board) | IMX678 | IDS | GigE Vision | not read | not read | IDS | Not found (403) | Not found | https://en.ids-imaging.com/store/gv-54j4le-mb-rev-2.html | Search result only |
| Basler ace 2 / dart with IMX678 | - | - | - | - | - | Basler | Not found. No IMX678 model surfaced in search | - | https://www.baslerweb.com/en-us/shop/ | Not found |

IMX585 network boards: none found in this pass (no XMeye/IP-board listing, no GigE module). The only IMX585 hits were USB/MIPI (Arducam, Leopard, Khadas, e-con e-CAM87_CUMI585 MIPI, StarlightEye Raspberry Pi).

## (b) Short answers

### Q2: OpenIPC
- openipc.org/cameras/sensors lists IMX678, IMX585, IMX662 and IMX664 as sensors (no status column, so "listed" only). IMX585 appears there but I found no IMX585 driver in the firmware repo.
- openipc.org/cameras/boards loads dynamically; the fetcher saw no rows, so which boards carry these sensors is NOT verified from the site.
- In github.com/OpenIPC/firmware (searched with gh): the Hi3516CV610/CV608 package has sensor drivers and IQ files for IMX678 (3840x2160 p30 RAW12, 4 lanes), IMX664 (2688x1520 p30) and IMX662 (1080p). Source comment says these were recovered from a SIP-K662C6S module's stock firmware, and that for the IMX678 "none has run on its sensor under majestic yet" (needs `fw_setenv sensor imx678`). So IMX678 on OpenIPC is code-present but unproven; IMX662 and IMX664 look more advanced. No IMX585 hits in the repo.
- Implication: a SIP-K662C6S-class (Hi3516CV610) module is the likely OpenIPC-compatible hardware family. A Hi3519DV500 IMX678 board (the cheap Alibaba one) is not shown as supported. I did not find a seller or price for an OpenIPC-supported IMX678 board.

### Q5: Luciole and GMN
- The Vida et al. AMOS 2024 poster (read in full text) says only "commercial-off-the-shelf low-light security cameras equipped with Sony STARVIS2 sensors", run at 1920x1080, 25 fps; 8 mm lenses (wide) and 25 mm lenses (narrow). No camera model, board or sensor part number is named. Its Table 1 does not contain them. It cites the GMN design paper (Vida et al.) for the meteor-camera basis.
- Notably, Luciole ran 1080p at 25 fps, not 4K.
- gh search of CroatianMeteorNetwork/RMS issues for IMX678, IMX585, "Starvis" and "4K" found nothing relevant. Web search found no GMN wiki or groups.io discussion of IMX678/IMX585 boards. groups.io archive was not searchable by my tools, so absence there is not proven.

## Q3 / Q4 notes
- Established vendors: Ethernet-capable IMX678 units found were e-con RouteCAM_CU86_IP67 (GigE, USD 379), Leopard LI-IMX678-RV-GigE-124H (no price), Vadzo Innova-678 (no price), IDS GV-54J4LE (no price). Waveshare, DFRobot, Arducam, Khadas, Leopard MIPI/USB units are not Ethernet. Veye, Innomaker, Soho Enterprise, The Imaging Source, Hikrobot, Daheng: not checked or not found with IMX678 Ethernet.
- Q4 finished PoE cameras: no model with the sensor confirmed by teardown or spec sheet was found. Candidates seen (Reolink RP-PCB8MX/CX810, Ubiquiti G6 Bullet, TP-Link Omada 8MP) advertise 1/1.8" 8MP 4K but do not name IMX678 in what I read.

## (c) Not found
- Any IMX585 Ethernet/IP board, from any seller.
- Any price for Videology 801-IP-678 (quote only).
- Verified AliExpress, Amazon and eBay item pages with price, shipping, and stated 4K frame rate (all blocked or snippet-only).
- Shipping costs for every row.
- Max 4K fps, exposure/gain control and secondary-stream for the Alibaba Hi3519DV500 board.
- OpenIPC boards list contents and any seller of an OpenIPC-supported IMX678/IMX585/IMX662/IMX664 board.
- Prices for Veye, Innomaker, Soho Enterprise, The Imaging Source, Hikrobot, Daheng, Basler IMX678.
- Finished PoE cameras with confirmed IMX678/IMX585 (Annke, Amcrest, Dahua, Hikvision, Uniview, Tiandy, Vikylin).
- Any GMN/RMS discussion of IMX678 or IMX585.
