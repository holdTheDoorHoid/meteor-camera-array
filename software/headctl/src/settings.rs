//! The settings file (TOML). Every number has a default from
//! docs/interfaces.md 9.3 and the pin plan in
//! hardware/enclosure-and-wiring.md section 7, so an empty file is valid.
//! Unknown names are refused, which catches typing mistakes.

use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub station: Station,
    pub files: Files,
    pub timing: Timing,
    pub heater: Heater,
    pub power: Power,
    pub cameras: Cameras,
    pub fan: Fan,
    pub gpio: Gpio,
    pub i2c: I2c,
    pub rain: Rain,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Station {
    /// Degrees, north positive. Needed only for the daylight rule and the status display.
    pub latitude: Option<f64>,
    /// Degrees, east positive (west is negative).
    pub longitude: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Files {
    pub records_dir: String,
    pub socket: String,
    pub lock: String,
}

impl Default for Files {
    fn default() -> Self {
        Files {
            records_dir: "/var/lib/headctl/records".into(),
            socket: "/run/headctl/headctl.sock".into(),
            lock: "/run/headctl/headctl.lock".into(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Timing {
    pub kick_every_s: f64,
    pub pass_deadline_s: f64,
    pub sensors_every_s: f64,
    pub sync_every_s: f64,
}

impl Default for Timing {
    fn default() -> Self {
        Timing { kick_every_s: 0.5, pass_deadline_s: 1.0, sensors_every_s: 10.0, sync_every_s: 10.0 }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Heater {
    pub on_within_c: f64,
    pub off_above_c: f64,
    pub inside_max_c: f64,
    pub min_gap_s: f64,
    pub heater_w: f64,
    pub startup_hold_s: f64,
}

impl Default for Heater {
    fn default() -> Self {
        Heater { on_within_c: 3.0, off_above_c: 5.0, inside_max_c: 40.0, min_gap_s: 60.0, heater_w: 7.0, startup_hold_s: 30.0 }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Power {
    pub limit_w: f64,
    pub shunt_ohm: f64,
    pub check_id: bool,
    pub estimate_base_w: f64,
    pub estimate_camera_w: f64,
    pub estimate_fan_w: f64,
}

impl Default for Power {
    fn default() -> Self {
        Power {
            limit_w: 45.0,
            shunt_ohm: 0.01,
            check_id: true,
            estimate_base_w: 12.5,
            estimate_camera_w: 3.5,
            estimate_fan_w: 1.0,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Cameras {
    pub stagger_s: f64,
    pub cycle_off_s: f64,
    pub daylight_off: bool,
    pub off_above_deg: f64,
    pub on_below_deg: f64,
}

impl Default for Cameras {
    fn default() -> Self {
        Cameras { stagger_s: 2.0, cycle_off_s: 10.0, daylight_off: false, off_above_deg: 5.0, on_below_deg: 2.0 }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Fan {
    pub on_above_c: f64,
    pub off_below_c: f64,
}

impl Default for Fan {
    fn default() -> Self {
        Fan { on_above_c: 35.0, off_below_c: 30.0 }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Gpio {
    pub chip: String,
    pub wdog_kick: u32,
    pub wdog_ok: u32,
    pub heat_en: u32,
    pub fan_en: u32,
    pub tl_en: u32,
    pub rain_oc: u32,
    /// Camera name → GPIO line. Only cameras listed here are switched.
    pub cameras: BTreeMap<String, u32>,
}

impl Default for Gpio {
    fn default() -> Self {
        Gpio {
            chip: "/dev/gpiochip0".into(),
            wdog_kick: 22,
            wdog_ok: 21,
            heat_en: 17,
            fan_en: 27,
            tl_en: 25,
            rain_oc: 6,
            cameras: [("C1", 12), ("C2", 13), ("C3", 16), ("C4", 19), ("C5", 20)]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct I2c {
    pub bus1: String,
    pub bus2: String,
    pub cloud_addr: u8,
    pub inside_addr: u8,
    pub power_addr: u8,
    pub outside_addr: u8,
}

impl Default for I2c {
    fn default() -> Self {
        I2c {
            bus1: "/dev/i2c-1".into(),
            bus2: "/dev/i2c-3".into(),
            cloud_addr: 0x5A,
            inside_addr: 0x44,
            power_addr: 0x40,
            outside_addr: 0x44,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Rain {
    pub use_serial: bool,
    pub port: String,
    pub baud: u32,
    pub reply_wait_ms: u32,
}

impl Default for Rain {
    fn default() -> Self {
        Rain { use_serial: true, port: "/dev/ttyAMA2".into(), baud: 9600, reply_wait_ms: 300 }
    }
}

/// Camera number (1–5) from a name like "C3".
pub fn camera_number(name: &str) -> Option<u8> {
    let n = name.trim().to_ascii_uppercase();
    let d = n.strip_prefix('C')?;
    let v: u8 = d.parse().ok()?;
    (1..=5).contains(&v).then_some(v)
}

pub fn parse(text: &str, name: &str) -> Result<Settings, String> {
    toml::from_str::<Settings>(text).map_err(|e| {
        let msg = e.message().to_string();
        let where_ = match e.span() {
            Some(sp) => {
                let line = text[..sp.start.min(text.len())].matches('\n').count() + 1;
                format!(" (line {line})")
            }
            None => String::new(),
        };
        format!("the settings file {name} could not be read{where_}: {msg}")
    })
}

pub fn load(path: &std::path::Path) -> Result<Settings, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read the settings file {}: {e}", path.display()))?;
    parse(&text, &path.display().to_string())
}

#[derive(Default, Debug)]
pub struct Findings {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn validate(s: &Settings) -> Findings {
    let mut f = Findings::default();
    let mut err = |m: String| f.errors.push(m);
    let finite = |v: f64| v.is_finite();

    let t = &s.timing;
    if !(finite(t.kick_every_s) && t.kick_every_s > 0.0 && t.kick_every_s <= 1.0) {
        err(format!("timing.kick_every_s is {}; it must be more than 0 and at most 1 second, because the watchdog must see a change at least once a second", t.kick_every_s));
    }
    if !(finite(t.pass_deadline_s) && t.pass_deadline_s >= t.kick_every_s && t.pass_deadline_s <= 5.0) {
        err(format!("timing.pass_deadline_s is {}; it must be at least kick_every_s ({}) and at most 5 seconds", t.pass_deadline_s, t.kick_every_s));
    }
    if !(finite(t.sensors_every_s) && t.sensors_every_s >= 1.0 && t.sensors_every_s <= 600.0) {
        err(format!("timing.sensors_every_s is {}; use between 1 and 600 seconds", t.sensors_every_s));
    }
    if !(finite(t.sync_every_s) && t.sync_every_s >= 1.0 && t.sync_every_s <= 300.0) {
        err(format!("timing.sync_every_s is {}; use between 1 and 300 seconds", t.sync_every_s));
    }

    let h = &s.heater;
    if !(finite(h.on_within_c) && finite(h.off_above_c) && h.on_within_c >= 0.0 && h.off_above_c > h.on_within_c) {
        err(format!("heater.off_above_c ({}) must be larger than heater.on_within_c ({}), and both 0 or more; the gap between them stops the heaters switching on and off too often", h.off_above_c, h.on_within_c));
    }
    if !(finite(h.inside_max_c) && (0.0..=60.0).contains(&h.inside_max_c)) {
        err(format!("heater.inside_max_c is {}; use between 0 and 60 °C", h.inside_max_c));
    }
    if !(finite(h.min_gap_s) && (0.0..=3600.0).contains(&h.min_gap_s)) {
        err(format!("heater.min_gap_s is {}; use between 0 and 3600 seconds", h.min_gap_s));
    }
    if !(finite(h.heater_w) && h.heater_w > 0.0 && h.heater_w < 100.0) {
        err(format!("heater.heater_w is {}; it must be the heaters' power in watts (about 7)", h.heater_w));
    }
    if !(finite(h.startup_hold_s) && (0.0..=600.0).contains(&h.startup_hold_s)) {
        err(format!("heater.startup_hold_s is {}; use between 0 and 600 seconds", h.startup_hold_s));
    }

    let p = &s.power;
    if !(finite(p.limit_w) && p.limit_w > h.heater_w && p.limit_w < 200.0) {
        err(format!("power.limit_w is {}; it must be more than the heaters' {} W and under 200 W", p.limit_w, h.heater_w));
    }
    if !(finite(p.shunt_ohm) && p.shunt_ohm > 0.0 && p.shunt_ohm < 1.0) {
        err(format!("power.shunt_ohm is {}; it must be the current-sense resistor on the I/O board in ohms (for example 0.01)", p.shunt_ohm));
    }
    for (name, v) in [("estimate_base_w", p.estimate_base_w), ("estimate_camera_w", p.estimate_camera_w), ("estimate_fan_w", p.estimate_fan_w)] {
        if !(finite(v) && (0.0..200.0).contains(&v)) {
            err(format!("power.{name} is {v}; it must be a power in watts, 0 or more"));
        }
    }

    let c = &s.cameras;
    if !(finite(c.stagger_s) && (0.0..=60.0).contains(&c.stagger_s)) {
        err(format!("cameras.stagger_s is {}; use between 0 and 60 seconds", c.stagger_s));
    }
    if !(finite(c.cycle_off_s) && (1.0..=600.0).contains(&c.cycle_off_s)) {
        err(format!("cameras.cycle_off_s is {}; use between 1 and 600 seconds", c.cycle_off_s));
    }
    if !(finite(c.off_above_deg) && finite(c.on_below_deg) && c.on_below_deg < c.off_above_deg) {
        err(format!("cameras.on_below_deg ({}) must be lower than cameras.off_above_deg ({})", c.on_below_deg, c.off_above_deg));
    }
    if c.daylight_off && (s.station.latitude.is_none() || s.station.longitude.is_none()) {
        err("cameras.daylight_off is on, but [station] latitude and longitude are missing; the program needs them to know where the Sun is".to_string());
    }
    if let Some(lat) = s.station.latitude {
        if !(finite(lat) && (-90.0..=90.0).contains(&lat)) {
            err(format!("station.latitude is {lat}; it must be between -90 and 90"));
        }
    }
    if let Some(lon) = s.station.longitude {
        if !(finite(lon) && (-180.0..=180.0).contains(&lon)) {
            err(format!("station.longitude is {lon}; it must be between -180 and 180 (west is negative)"));
        }
    }

    let fan = &s.fan;
    if !(finite(fan.on_above_c) && finite(fan.off_below_c) && fan.off_below_c < fan.on_above_c) {
        err(format!("fan.off_below_c ({}) must be lower than fan.on_above_c ({})", fan.off_below_c, fan.on_above_c));
    }

    let g = &s.gpio;
    let mut lines: Vec<(String, u32)> = vec![
        ("wdog_kick".into(), g.wdog_kick),
        ("wdog_ok".into(), g.wdog_ok),
        ("heat_en".into(), g.heat_en),
        ("fan_en".into(), g.fan_en),
        ("tl_en".into(), g.tl_en),
        ("rain_oc".into(), g.rain_oc),
    ];
    for (name, &line) in &g.cameras {
        if camera_number(name).is_none() || name != &name.to_ascii_uppercase() {
            err(format!("gpio.cameras has \"{name}\"; camera names are C1 to C5"));
        }
        lines.push((format!("cameras.{name}"), line));
    }
    for (i, (a, la)) in lines.iter().enumerate() {
        if *la > 127 {
            err(format!("gpio.{a} is line {la}; that is not a plausible GPIO line number"));
        }
        for (b, lb) in &lines[i + 1..] {
            if la == lb {
                err(format!("gpio.{a} and gpio.{b} both use line {la}; each signal needs its own pin"));
            }
        }
    }
    if g.cameras.is_empty() {
        f.warnings.push("gpio.cameras is empty: no camera power will be switched".into());
    }
    for (name, a) in [("cloud_addr", s.i2c.cloud_addr), ("inside_addr", s.i2c.inside_addr), ("power_addr", s.i2c.power_addr), ("outside_addr", s.i2c.outside_addr)] {
        if !(0x08..=0x77).contains(&a) {
            f.errors.push(format!("i2c.{name} is 0x{a:02X}; sensor addresses are between 0x08 and 0x77"));
        }
    }
    let bus1 = [("cloud_addr", s.i2c.cloud_addr), ("inside_addr", s.i2c.inside_addr), ("power_addr", s.i2c.power_addr)];
    for i in 0..3 {
        for j in i + 1..3 {
            if bus1[i].1 == bus1[j].1 {
                f.errors.push(format!("i2c.{} and i2c.{} are both 0x{:02X} on the first bus; two chips cannot share an address on one bus", bus1[i].0, bus1[j].0, bus1[i].1));
            }
        }
    }
    if s.rain.use_serial {
        if ![1200, 2400, 4800, 9600, 19200, 38400, 57600].contains(&s.rain.baud) {
            f.errors.push(format!("rain.baud is {}; the rain sensor offers 1200, 2400, 4800, 9600 (its default), 19200, 38400 or 57600", s.rain.baud));
        }
        if !(20..=2000).contains(&s.rain.reply_wait_ms) {
            f.errors.push(format!("rain.reply_wait_ms is {}; use between 20 and 2000", s.rain.reply_wait_ms));
        }
    }
    for (name, v) in [("records_dir", &s.files.records_dir), ("socket", &s.files.socket), ("lock", &s.files.lock)] {
        if v.trim().is_empty() {
            f.errors.push(format!("files.{name} is empty"));
        }
    }
    if s.files.socket.len() > 100 {
        f.errors.push("files.socket is longer than 100 characters; Linux cannot use such a long socket path".into());
    }

    // Warnings: allowed but worth a second look.
    if s.cameras.daylight_off {
        f.warnings.push("cameras.daylight_off is on. The owner has not decided this rule yet (interfaces.md 9.3); cameras will be switched off in daylight".into());
    }
    if s.power.limit_w > 51.0 {
        f.warnings.push(format!("power.limit_w is {} W, above what the lower power class delivers at the head (about 51 W); fine only with the higher-class converter", s.power.limit_w));
    }
    if (s.power.shunt_ohm - 0.01).abs() < 1e-12 {
        f.warnings.push("power.shunt_ohm is the default 0.01 ohm; set it to the resistor actually fitted on the I/O board, or the current and power readings will be wrong".into());
    }
    if s.heater.inside_max_c > 45.0 {
        f.warnings.push(format!("heater.inside_max_c is {} °C, above the hardware over-temperature cut-out (about 45 °C), so the cut-out would act first", s.heater.inside_max_c));
    }
    if !s.rain.use_serial {
        f.warnings.push("rain.use_serial is off: only the rain flag (yes/no) is recorded; rain_level will always be null".into());
    }
    f
}

fn onoff(b: bool) -> &'static str {
    if b {
        "ON"
    } else {
        "OFF"
    }
}

/// What the settings mean, in plain words (for `headctl check`).
pub fn describe(s: &Settings) -> String {
    let h = &s.heater;
    let p = &s.power;
    let c = &s.cameras;
    let g = &s.gpio;
    let cams: Vec<String> = g.cameras.iter().map(|(k, v)| format!("{k} on GPIO {v}")).collect();
    let place = match (s.station.latitude, s.station.longitude) {
        (Some(a), Some(b)) => format!("The station is at latitude {a}, longitude {b} (east positive)."),
        _ => "No station position is set (only needed for the daylight rule).".into(),
    };
    format!(
        "What these settings mean:

Watchdog: the program changes WDOG_KICK (GPIO {kick}) every {ke} s, but only after a control pass
  has finished within {pd} s of when it was due. If the program hangs, the kicks stop, WDOG_OK
  (GPIO {ok}) goes low after about 10 s, the I/O board cuts the window heaters and runs the fan.
Sensors: everything is read every {se} s. Records go to {dir}, one file per UTC day,
  pushed to the storage card every {sy} s.
Window heaters (HEAT_EN, GPIO {heat}): on when the outside air is within {on} °C of its dew point,
  off when it is more than {off} °C above it; never on when the inside is above {imax} °C; at least
  {gap} s between ordinary changes (switching off for safety is immediate). Off if the outside or
  inside air sensor is lost. Held off for {hold} s while cameras start.
Power limit: heaters are not switched on if measured power plus their {hw} W would pass {lim} W,
  and switched off if measured power passes {lim} W. Current is the voltage across a {sh} ohm
  resistor. If the power monitor is lost the program estimates {eb} W + {ec} W per camera on
  + {ef} W for the fan.
Cameras ({cams}): at start, switched on one at a time, {st} s apart. A power-cycle request
  switches one off for {co} s. Daylight rule: {dl} (off above {oa}° Sun height, back below {ob}°).
Fan (FAN_EN, GPIO {fan}): on above {fon} °C inside, off below {foff} °C.
Timing lights (TL_EN, GPIO {tl}): left on unless switched off by request.
Rain: flag on GPIO {roc}; serial {rs}.
Sensor buses: first {b1} (cloud 0x{ca:02X}, inside air 0x{ia:02X}, power 0x{pa:02X}); second {b2}
  (outside air 0x{oa2:02X}). GPIO chip {chip}.
Requests from other commands arrive on {sock}.
{place}
",
        kick = g.wdog_kick,
        ke = s.timing.kick_every_s,
        pd = s.timing.pass_deadline_s,
        ok = g.wdog_ok,
        se = s.timing.sensors_every_s,
        dir = s.files.records_dir,
        sy = s.timing.sync_every_s,
        heat = g.heat_en,
        on = h.on_within_c,
        off = h.off_above_c,
        imax = h.inside_max_c,
        gap = h.min_gap_s,
        hold = h.startup_hold_s,
        hw = h.heater_w,
        lim = p.limit_w,
        sh = p.shunt_ohm,
        eb = p.estimate_base_w,
        ec = p.estimate_camera_w,
        ef = p.estimate_fan_w,
        cams = if cams.is_empty() { "none".to_string() } else { cams.join(", ") },
        st = c.stagger_s,
        co = c.cycle_off_s,
        dl = onoff(c.daylight_off),
        oa = c.off_above_deg,
        ob = c.on_below_deg,
        fan = g.fan_en,
        fon = s.fan.on_above_c,
        foff = s.fan.off_below_c,
        tl = g.tl_en,
        roc = g.rain_oc,
        rs = if s.rain.use_serial { format!("{} at {} baud", s.rain.port, s.rain.baud) } else { "not used".into() },
        b1 = s.i2c.bus1,
        ca = s.i2c.cloud_addr,
        ia = s.i2c.inside_addr,
        pa = s.i2c.power_addr,
        b2 = s.i2c.bus2,
        oa2 = s.i2c.outside_addr,
        chip = g.chip,
        sock = s.files.socket,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_file_gives_contract_defaults() {
        let s = parse("", "x").unwrap();
        assert_eq!(s, Settings::default());
        assert_eq!(s.heater.on_within_c, 3.0);
        assert_eq!(s.heater.off_above_c, 5.0);
        assert_eq!(s.heater.inside_max_c, 40.0);
        assert_eq!(s.heater.min_gap_s, 60.0);
        assert_eq!(s.power.limit_w, 45.0);
        assert_eq!(s.heater.heater_w, 7.0);
        assert!(!s.cameras.daylight_off);
        assert_eq!(s.gpio.cameras["C3"], 16);
        assert!(validate(&s).errors.is_empty(), "{:?}", validate(&s).errors);
    }

    #[test]
    fn typo_is_refused_with_line() {
        let e = parse("[heater]\non_within_c = 3\nof_above_c = 5\n", "x.toml").unwrap_err();
        assert!(e.contains("line 3") && e.contains("of_above_c"), "{e}");
    }

    #[test]
    fn mistakes_are_explained() {
        let mut s = Settings::default();
        s.heater.off_above_c = 2.0;
        s.gpio.fan_en = s.gpio.heat_en;
        s.cameras.daylight_off = true;
        let f = validate(&s);
        let all = f.errors.join("\n");
        assert!(all.contains("must be larger than heater.on_within_c"), "{all}");
        assert!(all.contains("both use line 17"), "{all}");
        assert!(all.contains("latitude and longitude are missing"), "{all}");
    }

    #[test]
    fn camera_names() {
        assert_eq!(camera_number("C3"), Some(3));
        assert_eq!(camera_number("c5"), Some(5));
        assert_eq!(camera_number("C6"), None);
        assert_eq!(camera_number("X1"), None);
    }
}
