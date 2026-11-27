# Components and prices for multi-camera night-sky video stations (gap-filling pass, November 2026)

Scope: parts survey for (1) a seven-camera full-hemisphere array in one housing and (2) a four-camera sector unit at about 1.5–3 arcmin/pixel. Both record continuous low-light video at 25–60 fps.

The research was done on 2026-11-26. Searches were capped at about 23 tool calls, so coverage is uneven. Where a search snippet gave a price, the price was **seen on 2026-11-26** unless another date is stated. The underlying listing is often undated, so treat these as "listed price as of Nov 2026, listing date unknown". Several vendor pages refused automated fetches (ZWO US returned HTTP 429; AliExpress listings were not fetched). **Prices from search-engine summaries were not re-read on the vendor page; verify them before using them in a BOM.**

---

## 1. Low-light rolling-shutter sensors (STARVIS / STARVIS 2) on affordable modules

### Takeaway
GMN's official shopping list (last edited 2025-10-01) still specifies only the **IMX291 on a Hi3516Cv300 IP board**, with a narrowly defined IMX307 fallback. It says nothing about the IMX462, IMX662, IMX678 or IMX585. STARVIS 2 sensors are now easy to buy as astronomy USB3 cameras ($180–440), MIPI and USB modules for Pi ($38–250), and some Chinese IP or SoC boards (IMX678 PoE/RTSP board about $52–58 on Alibaba). Industrial GigE/PoE versions cost $329–399.

### Cited Findings
**GMN-specified IP boards (category a)**
- GMN primary camera: "IMX-291 Hi3516Cv300" bare IP board, ordered "With 48V POE cable" and "No lens", from AliExpress item 1005002315913099. — [GMN wiki, Shopping list (rev. 2025-10-01)](https://globalmeteornetwork.org/wiki/index.php?title=Shopping_list_and_tools_needed)
- GMN on the IMX307: buy it only if the IMX291 is sold out, because "many vendors sell IMX-307 sensor boards that are not suited for nighttime meteor recording". The acceptable board is the Hangzhou Jiefeng **GK7205V210 (aka IVG-G3S)**, identified by a white square on the PCB (AliExpress 3256805867050500). It works only with firmware **V5.00.R02.000739AG.10010.140400.0020000**; a firmware string ending in `...0020010` is **not** acceptable. The page says "only a specific hardware version combined with a specific firmware version work correctly to record meteors". — [GMN wiki, Shopping list](https://globalmeteornetwork.org/wiki/index.php?title=Shopping_list_and_tools_needed)
- The GMN shopping list gives **no prices** and does **not mention** the IMX462, IMX662, IMX678, IMX585 or any higher-resolution camera. — [GMN wiki, Shopping list](https://globalmeteornetwork.org/wiki/index.php?title=Shopping_list_and_tools_needed)
- The GMN wiki main page also gives no sensor recommendations. It advises against commercial all-sky cameras because they "lack sufficient sensitivity", and notes that UKMON "can no longer sell cameras directly" (2024). — [GMN wiki main page](https://globalmeteornetwork.org/wiki/index.php?title=Main_Page)

**STARVIS 2 IP / SoC boards**
- IMX678 "AI IP camera" board on a Rockchip SoC with RTSP, RTMP, Wi-Fi and PoE, sold as a PCB with a Linux SDK: **US$52–57.50**, minimum order 2, on Alibaba (seen Nov 2026). — [Alibaba Spanish catalogue](https://spanish.alibaba.com/catalog/development-boards-electronic-modules-and-kits_cid201229805)
- IMX662 (1/2.8", 1920×1080, STARVIS 2) board on a HiSilicon **Hi3516AV300** with RTSP/ONVIF/GB28181 and a 6–22 mm motorised lens. Price and PoE were not shown. — [Alibaba listing](https://www.alibaba.com/product-detail/-API-SDK-GB28181-CGI-RTSP_1601295024145.html)
- IMX678 + SD3403 board "SIP-K678U", 8 MP 4K60, 3.6–11 mm motorised zoom, ONVIF/GB28181/RTSP. Price was not shown. — [china.org.ru listing](https://china.org.ru/product/1601214323641)
- Industrial: **e-con Systems IMX662 GigE PoE kit, US$329** (IP67 enclosure plus PoE injector); **Leopard Imaging IMX662 RV1126 GigE camera, US$399** (seen Nov 2026). — [e-con IMX662](https://www.e-consystems.com/camera-modules/sony-starvis-imx662-ultra-low-light-hdr-camera-module.asp); [Leopard Imaging industrial IP cameras](https://leopardimaging.com/industrial-ip-cameras/)

**MIPI CSI-2 modules (category b)**
- **Arducam IMX462 motorised IR-cut camera for Pi: US$59.99.** Arducam lists 1920×1080 at 46 fps on Pi 4/3/Zero/CM3/CM4. — [Arducam product](https://www.arducam.com/?p=92268); Core Electronics lists **AU$98.15 incl. GST** — [Core Electronics](https://core-electronics.com.au/arducam-2mp-ultra-low-light-starvis-imx462-motorized-ir-cut-camera.html.plain.md)
- **Waveshare IMX462 2MP IR-cut camera: US$37.99.** The 127.9°/100° FOV variant with onboard ISP is **US$70.99**. — [Waveshare IMX462-A](https://www.waveshare.com/product/raspberry-pi/cameras/imx462-ir-cut-camera-a.htm); [Waveshare IMX462-127](https://www.waveshare.com/imx462-127-2mp-starlight-camera.htm?sku=22440)
- Switch Science (Japan) IMX462 Pi module: **¥9,394 incl. tax**. — [Switch Science](https://www.switch-science.com/collections/all/products/9039)
- Arducam PiVistation 5 "DarkSee" IMX678 Pi 5 kit exists; its price was not readable in either pass. — [Arducam DarkSee](https://arducam.com/product/arducam-pivistation-5-darksee-8-3mp-sony-starvis-2-imx678-ultra-low-light-all-in-one-raspberry-pi-5-camera-kit)

**USB modules (category c)**
- **Arducam IMX585 8.3 MP STARVIS 2 USB 3.0 module with 16 mm C-mount lens: US$249.99.** — [Arducam shop (search result)](https://arducam.com/shop/page/3)
- **Waveshare IMX678 8 MP M12 USB camera: US$62.95–64.99.** — [Waveshare cameras](https://www.waveshare.com/product/modules/cameras-audio-video.htm?dir=desc&p=6)
- GMN says USB cameras do not work with RMS (from the earlier pass). — [SPA guide](https://www.popastro.com/meteor/?p=4069)

**Astronomy cameras (category d)**
- **ZWO ASI662MC (IMX662):** 1920×1080 at **107.6 fps**, read noise about **0.8 e⁻**, full well 38,200 e⁻, peak QE about **91%**, no amp glow. HCG mode from gain 200. Prices: **US$179 at Adorama**; a ZWO page showed US$299; a ZWO page for the MC/MM pair shows a range of $134–390. — [Adorama](https://www.adorama.com/zwo-asi662mc-2-07-mp-astronomy-camera/p/zwasi662mc); [Mile High Astro](https://milehighastro.com/products/asi662mc-color); [ZWO ASI662](https://www.zwoastro.com/product/asi662/); [ZWO US](https://us.zwoastro.com/products/asi662mc)
- **ZWO ASI585MC (IMX585):** read noise **0.7 e⁻**, full well 40 ke⁻ (colour), peak QE 91%. A mono ASI585MM exists. The price was not obtained. — [ZWO ASI585MC/MM](https://www.zwoastro.com/product/asi585mc-mm/)
- **ASI678MC:** no price or read noise obtained. The Adorama listing contradicts itself (the spec table says IMX585, the description says IMX678). — [Adorama](https://www.adorama.com/zwasi678mc.html)
- **Player One Uranus-M (IMX585 mono): US$439** (retailer). **Player One Mars-662M (IMX662 mono): US$377** (retailer). — [David Astro](https://davidastro.com/en-us/products/player-one-uranus-m-imx585-mono-planetary-camera); [Player One lineup, ScopeTrader](https://scopetrader.com/player-one-astronomy-camera-lineup/)
- A **mono IMX585 and a mono IMX662 exist** as astronomy cameras (ASI585MM, Uranus-M, Mars-662M); see the sources above.
- IMX462 is noted for strong NIR response and an sHCG low-read-noise mode. — [ZWO planetary guide](https://www.zwoastro.com/2023/08/21/selecting-the-ideal-planetary-camera-a-comprehensive-guide-by-zwo/4/)

### Inferences
- The cheapest STARVIS 2 path with an RMS-compatible interface (RTSP H.264) is an IMX662 or IMX678 SoC board from Alibaba or AliExpress. Each board-and-firmware combination would need the same qualification GMN did for the IMX307: GMN's experience shows sensor name alone does not predict night performance.
- Astronomy USB3 cameras offer measured noise figures, mono options and raw output, but cost 3–8× an IP board and bring the USB cabling and host-port problems Dalek reported (see the earlier notes).

### Gaps
- **A full sensor specification table was not sourced this pass.** For IMX291, IMX307, IMX327, IMX462, IMX664, IMX678, IMX676, IMX715, IMX485 and IMX415, pixel size, optical format, QE, read noise and maximum fps still need to be taken from Sony product pages or datasheets. Commonly quoted values from general knowledge, **unverified here**: IMX291/307/327/462/662 are 1920×1080 at 2.9 µm, about 1/2.8"; IMX678 is 3840×2160 at 2.0 µm, 1/1.8"; IMX585 is 3840×2160 at 2.9 µm, 1/1.2"; IMX415 is 3840×2160 at 1.45 µm, 1/2.8".
- No AliExpress prices were obtained for IMX291, IMX307 or IMX462 IP boards (GMN publishes links but no prices; AliExpress was not fetched).
- No Veye, Innomaker, Soho Enterprise or Raspberry Pi first-party STARVIS 2 module prices were obtained.
- No GMN statement on newer sensors was found on the wiki. RMS GitHub issues and the groups.io list were **not searched** (out of budget).

---

## 2. Global-shutter low-light sensors

### Takeaway
The only global-shutter option confirmed cheap is the **Raspberry Pi Global Shutter Camera (IMX296, 1.6 MP)**: launched at $50, now $63.75 at SparkFun and £37.59 ex VAT at Farnell. It is guaranteed in production to at least January 2032. Player One's IMX174 and IMX432 cameras cost $499 and up. No price or meteor-use report was found for the other global-shutter parts.

### Cited Findings
- Raspberry Pi Global Shutter Camera (SC0926), IMX296, 1.6 MP, C/CS mount. Launch price **$50**. Production guaranteed until at least **January 2032**. — [Raspberry Pi news](https://raspberrypi.com/news/new-raspberry-pi-global-shutter-camera); [Raspberry Pi product page](https://www.raspberrypi.com/products/raspberry-pi-global-shutter-camera/)
- Current prices: **SparkFun US$63.75**; **Farnell UK £37.59 ex VAT**; **Waveshare IMX296 global camera US$62.99** (seen Nov 2026). — [SparkFun](https://www.sparkfun.com/raspberry-pi-global-shutter-camera.html); [Farnell UK](https://uk.farnell.com/raspberry-pi/sc0926/global-shutter-camera-computer/dp/4163984); [Waveshare](https://www.waveshare.com/product/ai/cameras/imx296-global-camera-a.htm)
- **Player One Apollo-C (IMX174): US$499**, or $568 with an active cooling bundle. **Apollo-M MAX (IMX432): 9 µm pixels, peak QE about 80%**; no price obtained. — [DIYPhotography Apollo-C](https://www.diyphotography.net/?p=314972); [ScopeTrader](https://scopetrader.com/player-one-astronomy-camera-lineup/); [comparison page](https://menu-filler.lovable.app/compare/player-one-apollo-m-max-vs-player-one-neptune-c-ii)

### Inferences
- The IMX296's 3.45 µm pixels (general knowledge, unverified here) are larger than STARVIS 2.9 µm pixels, but it lacks STARVIS back-illumination. Whether it is more or less sensitive per arcsecond² is not settled by any source found here.

### Gaps
- Not researched: IMX273, IMX287, IMX392, IMX249, IMX426, IMX900, IMX929, AR0234, OG02B10 and OV9281 prices, specs and meteor-use reports (Basler, Daheng, Hikrobot, Arducam OV9281). No report of a global-shutter camera used for meteor video was found in this pass.

---

## 3. What GMN says about newer sensors and multi-camera hosts

### Takeaway
On the wiki, GMN is silent about STARVIS 2 and higher resolutions. It does officially support **multiple cameras on one Linux host and on a Pi 5**, documented in two Dropbox PDFs ("Read_Me_Pi5.pdf" and "MultiCam on Pi5.pdf"). These were not readable in this pass.

### Cited Findings
- The wiki links "Advanced RMS installations and Multi-camera support", installed through scripts in RMS's `MultiCam` directory, and two PDFs for single and multiple cameras on the Pi 5. — [GMN wiki main page](https://globalmeteornetwork.org/wiki/index.php?title=Main_Page); [Advanced RMS / Multi-camera page](https://globalmeteornetwork.org/wiki/index.php?title=Advanced_RMS_installations_and_Multi-camera_support); [MultiCam on Pi5.pdf](https://www.dropbox.com/scl/fi/wg0uhvyhtqidbvq3ieusv/MultiCam-on-Pi5.pdf?rlkey=g04zxck1c97wgrjcnra3lumos&dl=1); [Read_Me_Pi5.pdf](https://www.dropbox.com/scl/fi/lkq0731w8ba8oomux32m2/Read_Me_Pi5.pdf?rlkey=6k3plpgco8v1lodrkov5l5nf9&st=gvap3tyq&dl=1)
- The multi-camera wiki page states **no camera-count limit, CPU, RAM or storage requirement**. — [Advanced RMS page](https://globalmeteornetwork.org/wiki/index.php?title=Advanced_RMS_installations_and_Multi-camera_support)
- GMN hardware recommendation: Pi 5 (with the official 5 V 5 A supply) recommended, Pi 4 2 GB minimum, Pi 3 unsupported. The Pi 5's built-in RTC removes the need for the DS3231. Storage: 128 GB microSD or a Kingston DataTraveler Kyson 256 GB USB drive. — [GMN Shopping list](https://globalmeteornetwork.org/wiki/index.php?title=Shopping_list_and_tools_needed)
- GMN optional multi-camera PoE switch: **Tenda TEF1110P-8-63W** (8-port PoE, 63 W budget). — [GMN Shopping list](https://globalmeteornetwork.org/wiki/index.php?title=Shopping_list_and_tools_needed); [Tenda](https://www.tendacn.com/product/tef1110p-8-63w.html)
- A community gist describes running several RMS instances on one host by cloning RMS into separate directories and venvs with one config per camera. It is marked "work in progress". — [edharman gist](https://gist.github.com/edharman/2eb2f019131109191c4e626f815d25a0)

### Gaps
- **How many 1080p25 streams one Pi 5 can handle in RMS is still unconfirmed.** The answer is probably in "MultiCam on Pi5.pdf"; it needs a manual download. RMS GitHub issues and the groups.io list were not searched.

---

## 4. Lenses and the resulting fields of view

### Takeaway
GMN's standard lens is a **4 mm f/0.95 M16 (about 88×45°)**, with a 4 mm or 6 mm f/0.95 M16 alternative and CS-mount options listed for light-polluted sites. Current prices for starlight CCTV lenses were barely obtained: one generic 8 MP 4 mm f/1.6 M16 lens at $25.95, and a branded 4 mm "starlight" lens at €106.99. The geometry below shows which focal lengths meet each target field.

### Cited Findings
- GMN preferred lens: **4 mm f/0.95 M16, "about 88×45°"** (AliExpress 32876034491). Alternative: 4 mm or 6 mm f/0.95 M16 (AliExpress 1005003145991079). CS-mount options are on a separate "Lens Options" page for heavy light pollution. — [GMN Shopping list](https://globalmeteornetwork.org/wiki/index.php?title=Shopping_list_and_tools_needed)
- 8 MP 4 mm **f/1.6 M16** CCTV lens: **US$25.95** (Fruugo, Nov 2026). — [Fruugo](https://www.fruugo.us/8mp-4mm-f16-m16-cctv-lens-ultraclear-wideangle-view-for-resolution-security-cameras/p-466078547)
- Extra Digital 118F0418D01 3 MP "Starlight" 4 mm lens: **€106.99 incl. VAT** (aio.lv). Aperture and mount were not shown in the snippet. — [aio.lv](https://aio.lv/en/product--extra-digital-118f0418d01--4111225.md)
- The Arducam IMX585 USB kit ships with a 16 mm C-mount lens (US$249.99 for the kit). — [Arducam shop](https://arducam.com/shop/page/3)

### Inferences (geometry; rectilinear pinhole formula FOV = 2·atan(d/2f); sensor active areas computed from the unverified pixel counts and pitches in section 1)
Active area assumed: 1/2.8" (1920×2.9 µm) = 5.57 × 3.13 mm; 1/1.8" (3840×2.0 µm) = 7.68 × 4.32 mm; 1/1.2" (3840×2.9 µm) = 11.14 × 6.26 mm.

| f (mm) | 1/2.8" H×V | 1/1.8" H×V | 1/1.2" H×V |
|---|---|---|---|
| 2.8 | 90 × 58° | — (likely exceeds image circle) | — |
| 3.6 | 76 × 47° | 93 × 62° | — |
| 4 | 70 × 43° | 88 × 57° | — |
| 6 | 50 × 29° | 65 × 40° | 86 × 55° |
| 8 | 38 × 22° | 51 × 30° | 70 × 43° |
| 12 | 26 × 15° | 35 × 20° | 50 × 29° |
| 16 | 20 × 11° | 27 × 15° | 38 × 22° |
| 25 | 13 × 7° | 18 × 10° | 25 × 14° |

- **Note the discrepancy.** GMN quotes about 88×45° for "4 mm" on a 1/2.8" IMX291. Pure geometry gives about 70×43°. Either the true focal length of these lenses is shorter than marked, or barrel distortion widens the field. Expect marked focal lengths on cheap CCTV lenses to be nominal.
- Focal length needed for each target (16:9 sensors, so the vertical field follows from the horizontal):
  - **About 85° wide:** about 3 mm on 1/2.8", about 4 mm on 1/1.8", about 6 mm on 1/1.2".
  - **About 55° wide:** about 5.3 mm on 1/2.8", about 7.3 mm on 1/1.8", about 10.7 mm on 1/1.2".
  - **About 40° wide:** about 7.6 mm on 1/2.8", about 10.5 mm on 1/1.8", about 15.3 mm on 1/1.2".
  - A 16:9 sensor yields about 85×55°, not 85×48°; reaching 48° vertical needs cropping or a 1.8:1 sensor.
- **Plate scale.** Plate scale in arcmin/px = 3438 × pixel pitch ÷ f.
  - With 2.9 µm pixels, 1.5–3′/px needs f ≈ 6.6–3.3 mm.
  - With 2.0 µm pixels (IMX678), it needs f ≈ 4.6–2.3 mm.
  - So the four-camera sector unit's 1.5–3′/px target can be met with **4K sensors at fairly wide fields**, for example IMX585 + 8 mm gives 70×43° at 1.25′/px. It does not require narrow 1080p fields.

### Gaps
- No sourced image-circle figures, star-image (off-axis coma, chromatic) quality reports, or prices for 2.8, 3.6, 6, 8, 12, 16 or 25 mm f/0.95–1.6 lenses in M12, CS or C mount. Starlight lenses covering 1/1.8" and 1/1.2" at f/1.0–1.4 were not priced.

---

## 5. Multi-camera compute

### Takeaway
The options are as follows.
- **N100-class mini PC:** idles at about 6–12 W.
- **Pi 5:** the GMN-recommended host, which runs multi-camera RMS per GMN's PDFs; the stream count is unconfirmed.
- **RK3588 (Rock 5B+):** about $119 at launch for 16 GB; 8Kp30 H.264 decode.
- **Jetson Orin Nano Super:** **price rose from $249 to $399 in July 2026**; 7/15/25 W modes.

### Cited Findings
- N100 mini PCs idle at about **6–12 W**. Measured examples: Chuwi Larkbox X 7 W, Morefine M8S 11 W, Beelink EQ12 about 8–10 W, Minisforum UN100 about 7.7 W; ServeTheHome measured about 10.5–12 W idle on fanless N100/N200 units. — [Hardware Corner](https://hardware-corner.net/guides/best-n100-mini-pc); [ServeTheHome](https://servethehome.com/fanless-intel-n100-firewall-and-virtualization-appliance-review/4)
- Jeff Geerling: the Pi 5 is slightly more power-efficient than the cheapest N1xx systems, especially at idle; the difference is about $10–20 a year. — [Jeff Geerling 2025](https://jeffgeerling.com/blog/2025/intel-n100-better-value-raspberry-pi)
- **NVIDIA Jetson price rise (2026-07-22)** (module prices are at 1,000-unit volume):

  | Product | Old price | New price |
  |---|---|---|
  | Orin Nano Super dev kit | $249 | $399 |
  | Orin Nano 8 GB module | $299 | $399 |
  | Orin Nano 4 GB module | $199 | $349 |
  | Orin NX 16 GB module | $599 | $999 |
  | Orin NX 8 GB module | $399 | $649 |

  — [CNX Software 2026-07-22](https://www.cnx-software.com/2026/07/22/nvidia-increases-the-price-of-jetson-modules-and-devkits-by-up-to-101/?amp=1&noamp=mobile)
- Orin Nano Super: 67 TOPS, 8 GB, 25 W maximum; 7 W and 15 W modes. — [DFRobot](https://www.dfrobot.com/product-2900.html); [NVIDIA blog](https://blogs.nvidia.com/blog/jetson-generative-ai-supercomputer)
- **Radxa Rock 5B+ (RK3588):** **$119 (16 GB) and $159 (24 GB)** at the 2024 launch, from Arace and AliExpress. The decoder handles 8Kp60 10-bit H.265/VP9/AVS2 and 8Kp30 H.264. A Newegg marketplace 32 GB unit was $447.99 (undated, third party). — [CNX 2024-07-27](https://www.cnx-software.com/2024/07/27/radxa-rock-5b-plus-sbc-lpddr5-memory-emmc-flash-wifi-6-two-m-2-m-key-sockets-4g-lte-5g/); [Radxa product brief](https://dl.radxa.com/rock5/5b+/docs/radxa_rock5bp_product_brief.pdf)

### Inferences
- An 8Kp30 H.264 decoder has roughly the pixel throughput of 16 × 1080p30 streams. Seven 1080p25 streams are well within RK3588 hardware decode on paper, but whether RMS can use the Rockchip decoder (through GStreamer/MPP) was not checked.

### Gaps
- Not found: Orange Pi 5 Plus price, RK3588 multi-MIPI carrier boards, Jetson multi-camera carriers, N150/N305 prices, the Pi 5 stream count under RMS, and any 2026 Raspberry Pi 5 or CM5 price.

---

## 6. Supporting parts

### Takeaway
Prices were obtained for 90 W 802.3bt splitters ($69–172), the SparkFun MAX-M10S breakout ($45.95) and the Uputronics MAX-M10S active-antenna breakout (£28.80). GMN uses a Tenda 8-port 63 W PoE switch. Not obtained: timing-grade GNSS, GPS HATs, SSD endurance, vents, heaters, glands and surge protectors.

### Cited Findings
- **802.3bt PoE splitters (to power a whole unit from one cable):**
  - StarTech **POESLT1G48V**, industrial, 90 W input, DIP-selectable 12/16/24/48 V output at 1.5 A (so about 18 W at 12 V), −40 to 75 °C: **$143–172** (Staples $143.02 and $172.13; CDW $151.99; Zones $162.99). — [CDW](https://www.cdw.com/product/startech-industrial-gigabit-poe-splitter-90w-power-over-ethernet-poe-spl/6290617); [Staples](https://www.staples.com/industrial-gigabit-poe-splitter-90w-power-over-ethernet-poe-splitter-12-48v-dc-splitter-802-3bt-ultra-poe-40c-to-75c/product_IM18NT075)
  - **Linovision 90 W 802.3bt splitter** with 5/9/12/24 V output plus PoE passthrough, 72 W total maximum: **$69**. — [Linovision](https://linovision.com/products/90w-gigabit-poe-splitter-with-ieee802-3bt-poe-output-and-dc-5-9-12-24v-output)
  - IPCamPower-style 90 W splitter, 12 V/5.9 A (or 5 V/14 A, 24 V/3 A): **$142.99–146.99** on Newegg. — [Newegg](https://www.newegg.com/p/0XP-06SS-002D5)
  - Eaton Tripp Lite NPOE-SPL-EXT, 65 W, 24 V output: $218.99 at CDW. — [CDW](https://www.cdw.com/product/eaton-tripp-lite-series-poe-splitter-industrial-gigabit-extender-rj/9227264)
- **PoE switch:** Tenda TEF1110P-8-63W, as named by GMN; price not obtained. — [Tenda](https://www.tendacn.com/product/tef1110p-8-63w.html)
- **GNSS:**
  - **SparkFun MAX-M10S Qwiic breakout (GPS-18037): $45.95** (on backorder Nov 2026); $39.06 each at 100+. — [SparkFun](https://www.sparkfun.com/sparkfun-gnss-receiver-breakout-max-m10s-qwiic.html); [DigiKey](https://www.digikey.com/en/products/detail/sparkfun-electronics/18037/16719314)
  - **Uputronics MAX-M10S breakout for active antennas: £28.80** at The Pi Hut, which stocks the updated Uputronics MAX-M10S version as of 2025-05-08. — [The Pi Hut](https://thepihut.com/collections/new-products-maker/products/ublox-max-m8q-breakout-for-active-antennas)

### Gaps
- Not found: ZED-F9T, LEA-M8T or NEO-M9 prices; Uputronics GPS RTC HAT price; PPS accuracy figures; NVMe TBW figures; Gore M12 vent part numbers and prices; dew-heater ring and PTC prices; cable glands; Ethernet surge protectors; DIN-rail 802.3at switch prices.

---

## 7. Domes and windows

### Takeaway
Thin acrylic hemispheres are cheap: about 200 mm for €27.90 and about 300 mm for €35.90 (Modulor, 2 mm wall). A flanged 200 mm dome in 8 mm material costs $35.30. No optical-grade domes or small AR-coated flat windows were priced.

### Cited Findings
- **Modulor acrylic XT hollow hemispheres, 2.0 mm wall:** about 200 mm for **€27.90** and about 300 mm for **€35.90** incl. VAT. — [Modulor](https://modulor.de/en/acrylic-glass-hemisphere-transparent-hollow.html)
- **eBay "projectplastics": 200 mm clear acrylic dome with 20 mm flange**, formed from 8 mm sheet: **$35.30**. — [eBay store](https://www.ebay.com/str/projectplastics)
- Rimless clear PMMA domes from 50 to 300 mm (eBay.de, price not shown). Plastock makes bespoke domes (100 mm example **£50 ex VAT**). — [eBay.de](https://www.ebay.de/itm/184023645908); [Plastock](https://www.plastock.co.uk/products/bespoke-acrylic-hemispherical-dome)
- Owlcat 195 mm CCTV clear dome (195 × 130 mm) is sold in the UAE; price not captured. Entaniya sells acrylic dome covers for fisheye cameras. An RP Photonics buyer's guide lists optical dome suppliers. — [Carrefour UAE](https://www.carrefouruae.com/mafuae/en/security-camera/owlcat-7-67-inch-diameter-195mm-acrylic-glass-clear-dome-cover-heightened-surveillance-security-cctv-cameras-dome-protective-housing-transparent-case-monitor-hemisphere-shell-195x130/p/3233001589967); [Entaniya](https://e-products.entaniya.co.jp/en/list/acrylic-dome-cover/); [RP Photonics](https://www.rp-photonics.com/bg/buy_optical_domes.html.html)

### Gaps
- Not found: optical-quality (polished, low-distortion) dome prices, glass domes (Aquatica, Edmund, Knight Optical), polycarbonate UV-stabilised domes, and 30–50 mm BK7 or Gorilla-glass AR-coated windows.

---

## 8. Published total BOMs for multi-camera builds

### Takeaway
None were found in this pass beyond the single-camera GMN and CMN figures in the earlier notes (GMN DIY about £150–200; CMN €355 pre-built in 2020).

### Gaps
- No published BOM was found for AllSky7, FRIPON or a multi-camera GMN site.
