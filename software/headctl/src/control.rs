//! The control logic of interfaces.md 9.3. It works only through the traits
//! in `crate::hw`, so the same code runs on HUB and in the simulator.
//!
//! One loop pass every `kick_every_s` (0.5 s): handle requests, finish camera
//! timers, and every `sensors_every_s` (10 s) read all sensors, decide the
//! heaters, fan and daylight rule and write the records. The watchdog is
//! kicked only after a pass has finished within `pass_deadline_s` of when it
//! was due, so a stuck or slow loop stops the kicks.

use std::collections::{BTreeMap, VecDeque};

use crate::dew::dew_point_c;
use crate::hw::{Hardware, InLine, OutLine};
use crate::records::{r2, HubEnv, HubPower, Record, RecordSink};
use crate::requests::Request;
use crate::sensors::{ina226, mlx90614, rg9, sht45};
use crate::settings::Settings;
use crate::sun::sun_altitude_deg;
use crate::timefmt::{hms, iso_ms};

/// Health of one sensor, for "lost" and "back" events.
#[derive(Clone, Debug)]
pub struct SensorHealth {
    pub label: String,
    /// None = not read yet; Some(true) = working; Some(false) = lost.
    pub ok: Option<bool>,
    pub since_utc: f64,
    pub last_error: String,
}

/// The latest readings. `None` means "no good reading this time".
#[derive(Clone, Debug, Default)]
pub struct Latest {
    pub t: f64,
    pub sky_c: Option<f64>,
    pub sensor_c: Option<f64>,
    pub in_c: Option<f64>,
    pub in_rh: Option<f64>,
    pub out_c: Option<f64>,
    pub out_rh: Option<f64>,
    pub dew_out_c: Option<f64>,
    pub rain: Option<bool>,
    pub rain_level: Option<u8>,
    pub v12_v: Option<f64>,
    pub i_a: Option<f64>,
    pub p_w: Option<f64>,
    pub wdog_ok: Option<bool>,
    pub sun_alt: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct Camera {
    pub name: String,
    pub number: u8,
    /// What we have commanded: true = released (board keeps it on).
    pub on: bool,
    pub manual_off: bool,
    pub cycle_until: Option<f64>,
    /// Waiting its turn in a staggered power-up.
    pub waiting: bool,
}

pub struct Controller {
    pub s: Settings,
    pub hw: Hardware,
    sink: Box<dyn RecordSink>,
    pub latest: Latest,
    pub health: BTreeMap<&'static str, SensorHealth>,
    pub cams: Vec<Camera>,
    pub heater_on: bool,
    pub heater_reason: String,
    heater_changed_mono: f64,
    heater_hold_until: f64,
    heater_refused_for_power: bool,
    power_over: bool,
    pub power_estimated: bool,
    pub fan_on: bool,
    pub fan_reason: String,
    pub lights_on: bool,
    pub daylight_off: bool,
    stagger: VecDeque<usize>,
    next_stagger: f64,
    next_sensors: f64,
    last_sync: f64,
    kick_level: bool,
    pub kicks_stopped: bool,
    pub kicks: u64,
    ina_ready: bool,
    rg9: rg9::Rg9,
    rain_prev: Option<bool>,
    wdog_prev: Option<bool>,
    output_errors: BTreeMap<String, String>,
    pub started_utc: f64,
    pub write_error: Option<String>,
}

fn fmt_c(v: Option<f64>) -> String {
    v.map(|x| format!("{x:.1} °C")).unwrap_or_else(|| "not available".into())
}

impl Controller {
    pub fn new(s: Settings, hw: Hardware, sink: Box<dyn RecordSink>) -> Controller {
        let mut cams: Vec<Camera> = s
            .gpio
            .cameras
            .keys()
            .filter_map(|k| {
                crate::settings::camera_number(k).map(|n| Camera {
                    name: k.clone(),
                    number: n,
                    on: true,
                    manual_off: false,
                    cycle_until: None,
                    waiting: false,
                })
            })
            .collect();
        cams.sort_by_key(|c| c.number);
        let mut health = BTreeMap::new();
        let mut add = |k: &'static str, label: String| {
            health.insert(k, SensorHealth { label, ok: None, since_utc: 0.0, last_error: String::new() });
        };
        add("cloud", format!("cloud sensor (MLX90614, first bus, 0x{:02X})", s.i2c.cloud_addr));
        add("inside", format!("inside air sensor (SHT45, first bus, 0x{:02X})", s.i2c.inside_addr));
        add("outside", format!("outside air sensor (SHT45, second bus, 0x{:02X})", s.i2c.outside_addr));
        add("power", format!("power monitor (INA226, first bus, 0x{:02X})", s.i2c.power_addr));
        add("rain_flag", "rain flag (RAIN_OC input)".to_string());
        if s.rain.use_serial {
            add("rain_serial", format!("rain sensor serial link ({})", s.rain.port));
        }
        add("wdog_ok", "watchdog status input (WDOG_OK)".to_string());
        let now = hw.clock.mono();
        Controller {
            s,
            hw,
            sink,
            latest: Latest::default(),
            health,
            cams,
            heater_on: false,
            heater_reason: "not decided yet".into(),
            heater_changed_mono: f64::NEG_INFINITY,
            heater_hold_until: now,
            heater_refused_for_power: false,
            power_over: false,
            power_estimated: false,
            fan_on: false,
            fan_reason: "not decided yet".into(),
            lights_on: true,
            daylight_off: false,
            stagger: VecDeque::new(),
            next_stagger: now,
            next_sensors: now,
            last_sync: now,
            kick_level: false,
            kicks_stopped: false,
            kicks: 0,
            ina_ready: false,
            rg9: rg9::Rg9::new(),
            rain_prev: None,
            wdog_prev: None,
            output_errors: BTreeMap::new(),
            started_utc: 0.0,
            write_error: None,
        }
    }

    fn mono(&self) -> f64 {
        self.hw.clock.mono()
    }
    fn utc(&self) -> f64 {
        self.hw.clock.utc()
    }

    pub fn event(&mut self, event: &str, detail: impl Into<String>) {
        let t = self.utc();
        self.write(t, &Record::event(t, event, detail));
    }

    fn write(&mut self, t: f64, rec: &Record) {
        if let Err(e) = self.sink.write(t, rec) {
            // Nothing sensible to do but remember it: the control job goes on.
            self.write_error = Some(e);
        }
    }

    fn set(&mut self, line: OutLine, level: Option<bool>) {
        let r = match level {
            Some(h) => self.hw.outputs.drive(line, h),
            None => self.hw.outputs.release(line),
        };
        let key = line.to_string();
        match r {
            Ok(()) => {
                if self.output_errors.remove(&key).is_some() {
                    self.event("output_back", format!("{key} can be set again"));
                }
            }
            Err(e) => {
                if !self.output_errors.contains_key(&key) {
                    self.event("output_error", format!("cannot set {key}: {e}"));
                }
                self.output_errors.insert(key, e);
            }
        }
    }

    // ------------------------------------------------------------ start / stop

    pub fn start(&mut self) {
        self.started_utc = self.utc();
        let cams: Vec<String> = self.cams.iter().map(|c| c.name.clone()).collect();
        self.event(
            "start",
            format!(
                "headctl {} started; cameras {}; daylight rule {}",
                env!("CARGO_PKG_VERSION"),
                if cams.is_empty() { "none".into() } else { cams.join(" ") },
                if self.s.cameras.daylight_off { "on" } else { "off" }
            ),
        );
        for p in std::mem::take(&mut self.hw.open_problems) {
            self.event("hardware_missing", p);
        }
        self.set(OutLine::WdogKick, Some(false));
        self.set(OutLine::Heat, Some(false));
        self.set(OutLine::Fan, Some(false));
        self.set(OutLine::Lights, None);
        let now = self.mono();
        self.heater_hold_until = now + self.s.heater.startup_hold_s;
        self.heater_reason = format!("held off for {:.0} s while cameras start", self.s.heater.startup_hold_s);
        // Staggered start: each camera line is released (on) in turn.
        for c in self.cams.iter_mut() {
            c.waiting = true;
        }
        self.stagger = (0..self.cams.len()).collect();
        self.next_stagger = now;
        self.next_sensors = now;
        self.last_sync = now;
    }

    pub fn shutdown(&mut self, why: &str) {
        if self.heater_on {
            self.heater_on = false;
            self.event("heater_off", "shutting down");
        }
        self.set(OutLine::Heat, Some(false));
        // Release everything: the board's resistors take over (cameras on,
        // timing lights on, heaters off; the fan runs once the watchdog
        // notices the kicks have stopped).
        self.set(OutLine::Heat, None);
        self.set(OutLine::Fan, None);
        self.set(OutLine::Lights, None);
        for i in 0..self.cams.len() {
            let n = self.cams[i].number;
            self.set(OutLine::Cam(n), None);
        }
        self.set(OutLine::WdogKick, None);
        self.event("stop", format!("{why}; heaters off, cameras and timing lights left on"));
        let _ = self.sink.flush(true);
    }

    // ------------------------------------------------------------ the pass

    /// One control-loop pass.
    pub fn pass(&mut self) {
        let now = self.mono();
        self.camera_timers(now);
        if now >= self.next_sensors {
            self.sensor_round();
            let period = self.s.timing.sensors_every_s;
            self.next_sensors += period;
            if self.next_sensors <= now {
                self.next_sensors = now + period;
            }
        }
        let sync = now - self.last_sync >= self.s.timing.sync_every_s;
        if sync {
            self.last_sync = now;
        }
        if let Err(e) = self.sink.flush(sync) {
            self.write_error = Some(e);
        }
    }

    /// Change WDOG_KICK. Called by the loop only after an on-time pass.
    pub fn kick(&mut self) {
        self.kick_level = !self.kick_level;
        let l = self.kick_level;
        self.set(OutLine::WdogKick, Some(l));
        self.kicks += 1;
    }

    // ------------------------------------------------------------ cameras

    fn camera_wanted_on(&self, i: usize, now: f64) -> bool {
        let c = &self.cams[i];
        !(c.manual_off || c.waiting || self.daylight_off || c.cycle_until.is_some_and(|u| now < u))
    }

    fn apply_camera(&mut self, i: usize, now: f64, why: &str) {
        let want = self.camera_wanted_on(i, now);
        if want != self.cams[i].on {
            self.cams[i].on = want;
            let (n, name) = (self.cams[i].number, self.cams[i].name.clone());
            // On = release the line (board holds it high); off = drive it low.
            self.set(OutLine::Cam(n), if want { None } else { Some(false) });
            self.event(if want { "camera_on" } else { "camera_off" }, format!("{name}: {why}"));
        }
    }

    fn camera_timers(&mut self, now: f64) {
        for i in 0..self.cams.len() {
            if let Some(u) = self.cams[i].cycle_until {
                if now >= u {
                    self.cams[i].cycle_until = None;
                    self.apply_camera(i, now, "power-cycle finished");
                }
            }
        }
        if !self.stagger.is_empty() && now >= self.next_stagger {
            if let Some(i) = self.stagger.pop_front() {
                self.cams[i].waiting = false;
                let total = self.cams.len();
                let k = total - self.stagger.len();
                let name = self.cams[i].name.clone();
                let n = self.cams[i].number;
                if self.camera_wanted_on(i, now) {
                    if self.cams[i].on {
                        // Already on (released) — at program start the board
                        // has normally powered it since power-up.
                        self.set(OutLine::Cam(n), None);
                        self.event("camera_on", format!("{name}: start-up sequence {k} of {total} (line released; camera on)"));
                    } else {
                        self.apply_camera(i, now, &format!("staggered power-up {k} of {total}"));
                    }
                }
                self.next_stagger = now + self.s.cameras.stagger_s;
            }
        }
    }

    fn start_stagger(&mut self, now: f64) {
        for i in 0..self.cams.len() {
            if !self.cams[i].on && !self.cams[i].waiting {
                self.cams[i].waiting = true;
                self.stagger.push_back(i);
            }
        }
        self.next_stagger = now;
        self.heater_hold_until = now + self.s.heater.startup_hold_s;
    }

    // ------------------------------------------------------------ sensors

    fn health(&mut self, key: &'static str, r: Result<(), String>) {
        let t = self.utc();
        let Some(h) = self.health.get_mut(key) else { return };
        let label = h.label.clone();
        match r {
            Ok(()) => {
                if h.ok == Some(false) {
                    let was = hms(h.since_utc);
                    h.ok = Some(true);
                    h.since_utc = t;
                    self.event("sensor_back", format!("{label} working again (lost since {was} UTC)"));
                } else if h.ok.is_none() {
                    h.ok = Some(true);
                    h.since_utc = t;
                }
            }
            Err(e) => {
                h.last_error = e.clone();
                if h.ok != Some(false) {
                    h.ok = Some(false);
                    h.since_utc = t;
                    self.event("sensor_lost", format!("{label}: {e}; recorded as null until it answers again"));
                }
            }
        }
    }

    /// Try a sensor reading twice (a single disturbed transfer is common on
    /// a bus with cables; two in a row is a real problem).
    fn twice<T>(&mut self, mut f: impl FnMut(&mut Hardware) -> Result<T, String>) -> Result<T, String> {
        match f(&mut self.hw) {
            Ok(v) => Ok(v),
            Err(_) => f(&mut self.hw),
        }
    }

    fn sensor_round(&mut self) {
        let t = self.utc();
        let mut l = Latest { t, ..Latest::default() };
        let i2c = self.s.i2c.clone();

        // Watchdog status first, before this pass kicks.
        let w = self.hw.inputs.read(InLine::WdogOk);
        l.wdog_ok = w.as_ref().ok().copied();
        self.health("wdog_ok", w.map(|_| ()));
        if l.wdog_ok.is_some() && l.wdog_ok != self.wdog_prev {
            if l.wdog_ok == Some(false) && self.wdog_prev.is_none() {
                self.event("watchdog", "WDOG_OK is low at start (expected until the watchdog has seen this program's first kicks)");
            } else if l.wdog_ok == Some(false) {
                self.event("watchdog", "WDOG_OK is low: the watchdog has not seen a kick recently, so the I/O board has cut the window heaters and is running the fan");
            } else {
                self.event("watchdog", "WDOG_OK is high: the watchdog is being fed; heaters and fan follow this program");
            }
            self.wdog_prev = l.wdog_ok;
        }

        // Cloud sensor.
        let obj = self.twice(|hw| mlx90614::read_object_c(hw.bus1.as_mut(), i2c.cloud_addr));
        let amb = self.twice(|hw| mlx90614::read_ambient_c(hw.bus1.as_mut(), i2c.cloud_addr));
        l.sky_c = obj.as_ref().ok().copied();
        l.sensor_c = amb.as_ref().ok().copied();
        self.health("cloud", obj.and(amb).map(|_| ()));

        // Inside air.
        let inside = self.twice(|hw| sht45::measure(hw.bus1.as_mut(), hw.clock.as_mut(), i2c.inside_addr));
        if let Ok(r) = &inside {
            l.in_c = Some(r.t_c);
            l.in_rh = Some(r.rh_pct);
        }
        self.health("inside", inside.map(|_| ()));

        // Outside air.
        let outside = self.twice(|hw| sht45::measure(hw.bus2.as_mut(), hw.clock.as_mut(), i2c.outside_addr));
        if let Ok(r) = &outside {
            l.out_c = Some(r.t_c);
            l.out_rh = Some(r.rh_pct);
            l.dew_out_c = dew_point_c(r.t_c, r.rh_pct);
        }
        self.health("outside", outside.map(|_| ()));

        // Power monitor.
        let (shunt, check) = (self.s.power.shunt_ohm, self.s.power.check_id);
        let power = if self.ina_ready {
            Ok(())
        } else {
            self.twice(|hw| ina226::setup(hw.bus1.as_mut(), i2c.power_addr, check))
        }
        .and_then(|_| {
            self.ina_ready = true;
            self.twice(|hw| ina226::read(hw.bus1.as_mut(), i2c.power_addr, shunt))
        });
        match &power {
            Ok(r) => {
                l.v12_v = Some(r.v12_v);
                l.i_a = Some(r.i_a);
                l.p_w = Some(r.p_w);
            }
            Err(_) => self.ina_ready = false,
        }
        self.health("power", power.map(|_| ()));

        // Rain: the flag (low = raining) and the serial level.
        let flag = self.hw.inputs.read(InLine::RainOc);
        l.rain = flag.as_ref().ok().map(|high| !high);
        self.health("rain_flag", flag.map(|_| ()));
        if l.rain.is_some() && l.rain != self.rain_prev {
            if self.rain_prev.is_some() || l.rain == Some(true) {
                self.event("rain", if l.rain == Some(true) { "rain sensor says it is raining" } else { "rain sensor says it has stopped raining" });
            }
            self.rain_prev = l.rain;
        }
        if self.s.rain.use_serial {
            let wait = self.s.rain.reply_wait_ms as f64 / 1000.0;
            let r = match self.hw.rain.as_mut() {
                Some(port) => self.rg9.poll(port.as_mut(), self.hw.clock.as_mut(), wait),
                None => Err("serial port not open".to_string()),
            };
            match r {
                Ok(p) => {
                    for n in p.notes {
                        self.event("rain_sensor", n);
                    }
                    if let Some(rd) = p.reading {
                        l.rain_level = rd.level;
                        if !rd.flags.is_empty() {
                            let label = format!("rain sensor reports {}", rd.flags.join(", "));
                            if self.health.get("rain_serial").map(|h| h.last_error != label).unwrap_or(false) {
                                self.event("rain_sensor", format!("{label}{}", if rd.level.is_none() { "; level recorded as null" } else { "" }));
                                if let Some(h) = self.health.get_mut("rain_serial") {
                                    h.last_error = label;
                                }
                            }
                        }
                    }
                    self.health("rain_serial", Ok(()));
                }
                Err(e) => self.health("rain_serial", Err(e)),
            }
        }

        // Sun.
        if let (Some(lat), Some(lon)) = (self.s.station.latitude, self.s.station.longitude) {
            l.sun_alt = Some(sun_altitude_deg(lat, lon, t));
        }
        self.latest = l;

        let now = self.mono();
        self.daylight_rule(now);
        self.decide_fan();
        self.decide_heater(now);
        self.write_round_records(t);
    }

    fn write_round_records(&mut self, t: f64) {
        let l = self.latest.clone();
        let env = Record::Env(HubEnv {
            kind: "hub_env",
            t: iso_ms(t),
            sky_c: r2(l.sky_c),
            sensor_c: r2(l.sensor_c),
            in_c: r2(l.in_c),
            in_rh: r2(l.in_rh),
            out_c: r2(l.out_c),
            out_rh: r2(l.out_rh),
            dew_out_c: r2(l.dew_out_c),
            rain: l.rain,
            rain_level: l.rain_level,
        });
        self.write(t, &env);
        let v = |x: Option<f64>, k: f64| x.filter(|y| y.is_finite()).map(|y| (y * k).round() / k);
        let pw = Record::Power(HubPower {
            kind: "hub_power",
            t: iso_ms(t),
            v12_v: v(l.v12_v, 1000.0),
            i_a: v(l.i_a, 1000.0),
            p_w: v(l.p_w, 100.0),
            heater: self.heater_on,
            fan: self.fan_on,
            cams: self.cams.iter().map(|c| (c.name.clone(), c.on)).collect(),
            wdog_ok: l.wdog_ok,
        });
        self.write(t, &pw);
    }

    // ------------------------------------------------------------ rules

    /// Measured power, or the estimate from the settings when the monitor is lost.
    pub fn power_now(&self) -> (f64, bool) {
        if let Some(p) = self.latest.p_w {
            return (p, false);
        }
        let p = &self.s.power;
        let cams_on = self.cams.iter().filter(|c| c.on).count() as f64;
        let est = p.estimate_base_w
            + cams_on * p.estimate_camera_w
            + if self.fan_on { p.estimate_fan_w } else { 0.0 }
            + if self.heater_on { self.s.heater.heater_w } else { 0.0 };
        (est, true)
    }

    fn set_heater(&mut self, on: bool, now: f64, why: String) {
        self.heater_reason = why.clone();
        if on != self.heater_on {
            self.heater_on = on;
            self.heater_changed_mono = now;
            self.set(OutLine::Heat, Some(on));
            self.event(if on { "heater_on" } else { "heater_off" }, why);
        }
    }

    fn decide_heater(&mut self, now: f64) {
        let h = self.s.heater.clone();
        let limit = self.s.power.limit_w;
        let l = self.latest.clone();
        let (p, est) = self.power_now();
        self.power_estimated = est;
        let src = if est { "estimated" } else { "measured" };

        // Power-limit events (on the way over and back under).
        let over = p > limit;
        if over != self.power_over {
            self.power_over = over;
            self.event(
                "power_limit",
                if over {
                    format!("{src} power {p:.1} W is over the {limit:.0} W limit")
                } else {
                    format!("{src} power {p:.1} W is back under the {limit:.0} W limit")
                },
            );
        }

        // Immediate (safety) reasons to be off.
        let safety_off: Option<String> = if now < self.heater_hold_until {
            Some(format!("held off for {:.0} s while cameras start", h.startup_hold_s))
        } else if l.out_c.is_none() || l.dew_out_c.is_none() {
            Some("outside air sensor lost, so the dew point is unknown".into())
        } else if l.in_c.is_none() {
            Some("inside air sensor lost, so the inside temperature cannot be checked".into())
        } else if l.in_c.is_some_and(|c| c > h.inside_max_c) {
            Some(format!("inside is {:.2} °C, above the {:.0} °C ceiling", l.in_c.unwrap_or(0.0), h.inside_max_c))
        } else if self.heater_on && over {
            Some(format!("{src} power {p:.1} W passes the {limit:.0} W limit"))
        } else {
            None
        };
        if let Some(why) = safety_off {
            self.set_heater(false, now, why);
            return;
        }
        let (out, dew) = (l.out_c.unwrap_or(0.0), l.dew_out_c.unwrap_or(0.0));
        let spread = out - dew;
        let gap_ok = now - self.heater_changed_mono >= h.min_gap_s;
        if self.heater_on {
            if spread > h.off_above_c {
                if gap_ok {
                    self.set_heater(
                        false,
                        now,
                        format!("outside {out:.1} °C is {spread:.2} °C above its dew point {dew:.1} °C (off above {:.1})", h.off_above_c),
                    );
                } else {
                    self.heater_reason = format!("would switch off (spread {spread:.1} °C) but waiting out the {:.0} s minimum time between changes", h.min_gap_s);
                }
            }
        } else if spread <= h.on_within_c {
            if p + h.heater_w > limit {
                self.heater_reason = format!("wanted on, but {src} power {p:.1} W plus the heaters' {:.0} W would pass the {limit:.0} W limit", h.heater_w);
                if !self.heater_refused_for_power {
                    self.heater_refused_for_power = true;
                    let why = self.heater_reason.clone();
                    self.event("power_limit", format!("heaters not switched on: {why}"));
                }
            } else if gap_ok {
                self.heater_refused_for_power = false;
                self.set_heater(
                    true,
                    now,
                    format!("outside {out:.1} °C is within {spread:.2} °C of its dew point {dew:.1} °C (on at {:.1} or less); {src} power {p:.1} W", h.on_within_c),
                );
            } else {
                self.heater_reason = format!("would switch on (spread {spread:.1} °C) but waiting out the {:.0} s minimum time between changes", h.min_gap_s);
            }
        } else {
            self.heater_refused_for_power = false;
            self.heater_reason = format!("outside {out:.1} °C is {spread:.1} °C above its dew point; no heat needed");
        }
    }

    fn decide_fan(&mut self) {
        let f = self.s.fan.clone();
        let (want, why) = match self.latest.in_c {
            None => (true, "inside air sensor lost; fan run to be safe".to_string()),
            Some(c) if c > f.on_above_c => (true, format!("inside is {c:.2} °C, above {:.0} °C", f.on_above_c)),
            Some(c) if c < f.off_below_c => (false, format!("inside is {c:.2} °C, below {:.0} °C", f.off_below_c)),
            Some(c) => (self.fan_on, format!("inside is {c:.1} °C, between the on and off temperatures; unchanged")),
        };
        if want != self.fan_on || self.fan_reason == "not decided yet" {
            let changed = want != self.fan_on;
            self.fan_on = want;
            self.set(OutLine::Fan, Some(want));
            if changed {
                self.event(if want { "fan_on" } else { "fan_off" }, why.clone());
            }
        }
        self.fan_reason = why;
    }

    fn daylight_rule(&mut self, now: f64) {
        if !self.s.cameras.daylight_off {
            return;
        }
        let Some(alt) = self.latest.sun_alt else { return };
        let c = self.s.cameras.clone();
        if !self.daylight_off && alt > c.off_above_deg {
            self.daylight_off = true;
            for i in 0..self.cams.len() {
                self.apply_camera(i, now, &format!("daylight rule: Sun is {alt:.1}° above the horizon (off above {:.0}°)", c.off_above_deg));
            }
        } else if self.daylight_off && alt < c.on_below_deg {
            self.daylight_off = false;
            self.event("daylight", format!("Sun is {alt:.1}° high (on below {:.0}°): cameras come back one at a time", c.on_below_deg));
            self.start_stagger(now);
            if self.heater_on {
                self.set_heater(false, now, "held off while cameras start".into());
            }
        }
    }

    // ------------------------------------------------------------ requests

    fn camera_index(&self, n: u8) -> Option<usize> {
        self.cams.iter().position(|c| c.number == n)
    }

    /// Handle one request; the answer starts with "ok" or "error".
    pub fn handle(&mut self, req: Request) -> String {
        let now = self.mono();
        match req {
            Request::Status => format!("ok\n{}", self.status_text()),
            Request::CamCycle(n) => {
                let Some(i) = self.camera_index(n) else { return format!("error: C{n} is not in this unit's camera list") };
                if !self.cams[i].on {
                    return format!("error: C{n} is already off ({}); switch it on first", self.why_off(i, now));
                }
                let secs = self.s.cameras.cycle_off_s;
                self.cams[i].cycle_until = Some(now + secs);
                self.apply_camera(i, now, &format!("power-cycle requested: off for {secs:.0} s"));
                format!("ok: C{n} switched off; it will be switched on again in {secs:.0} seconds")
            }
            Request::Cam(n, on) => {
                let Some(i) = self.camera_index(n) else { return format!("error: C{n} is not in this unit's camera list") };
                if on {
                    self.cams[i].manual_off = false;
                    self.cams[i].cycle_until = None;
                    self.apply_camera(i, now, "switched on by request");
                    if self.cams[i].on {
                        format!("ok: C{n} is on")
                    } else {
                        format!("ok: request noted, but C{n} stays off for now: {}", self.why_off(i, now))
                    }
                } else {
                    self.cams[i].manual_off = true;
                    self.apply_camera(i, now, "switched off by request");
                    format!("ok: C{n} is off until 'headctl cam C{n} on' (or headctl restarts)")
                }
            }
            Request::Lights(on) => {
                if on != self.lights_on {
                    self.lights_on = on;
                    self.set(OutLine::Lights, if on { None } else { Some(false) });
                    self.event(if on { "lights_on" } else { "lights_off" }, "by request");
                }
                format!("ok: timing lights {}", if on { "on" } else { "off until 'headctl lights on' (or headctl restarts)" })
            }
        }
    }

    fn why_off(&self, i: usize, now: f64) -> String {
        let c = &self.cams[i];
        if c.manual_off {
            "switched off by request".into()
        } else if self.daylight_off {
            "daylight rule".into()
        } else if c.waiting {
            "waiting its turn in the power-up sequence".into()
        } else if c.cycle_until.is_some_and(|u| now < u) {
            "in the middle of a power-cycle".into()
        } else {
            "off".into()
        }
    }

    pub fn status_text(&self) -> String {
        let l = &self.latest;
        let now = self.mono();
        let mut o = String::new();
        o.push_str(&format!("headctl running since {} UTC. Latest readings at {} UTC:\n", iso_ms(self.started_utc), hms(l.t)));
        o.push_str(&format!("  Sky (cloud sensor): {}   cloud sensor's own temperature: {}\n", fmt_c(l.sky_c), fmt_c(l.sensor_c)));
        let rh = |v: Option<f64>| v.map(|x| format!("{x:.0} %")).unwrap_or_else(|| "not available".into());
        o.push_str(&format!("  Inside air: {}, humidity {}\n", fmt_c(l.in_c), rh(l.in_rh)));
        o.push_str(&format!("  Outside air: {}, humidity {}, dew point {}\n", fmt_c(l.out_c), rh(l.out_rh), fmt_c(l.dew_out_c)));
        o.push_str(&format!(
            "  Rain: {}; level {}\n",
            match l.rain {
                Some(true) => "raining",
                Some(false) => "dry",
                None => "not available",
            },
            l.rain_level.map(|v| format!("{v} of 7")).unwrap_or_else(|| "not available".into())
        ));
        match (l.v12_v, l.i_a, l.p_w) {
            (Some(v), Some(i), Some(p)) => o.push_str(&format!("  Power: {v:.2} V, {i:.2} A, {p:.1} W (limit {:.0} W)\n", self.s.power.limit_w)),
            _ => {
                let (p, _) = self.power_now();
                o.push_str(&format!("  Power: monitor not available; estimated {p:.1} W (limit {:.0} W)\n", self.s.power.limit_w))
            }
        }
        o.push_str(&format!("  Window heaters: {} — {}\n", if self.heater_on { "ON" } else { "off" }, self.heater_reason));
        o.push_str(&format!("  Fan: {} — {}\n", if self.fan_on { "ON" } else { "off" }, self.fan_reason));
        let cams: Vec<String> = self
            .cams
            .iter()
            .enumerate()
            .map(|(i, c)| if c.on { format!("{} on", c.name) } else { format!("{} OFF ({})", c.name, self.why_off(i, now)) })
            .collect();
        o.push_str(&format!("  Cameras: {}\n", if cams.is_empty() { "none listed".into() } else { cams.join(", ") }));
        o.push_str(&format!("  Timing lights: {}\n", if self.lights_on { "on" } else { "OFF (by request)" }));
        o.push_str(&format!(
            "  Watchdog: {}; kicks {}\n",
            match l.wdog_ok {
                Some(true) => "fed (WDOG_OK high)",
                Some(false) => "NOT fed (WDOG_OK low: heaters cut, fan forced on)",
                None => "status not readable",
            },
            if self.kicks_stopped { "STOPPED (control pass running late)" } else { "running" }
        ));
        if let Some(a) = l.sun_alt {
            o.push_str(&format!(
                "  Sun: {:.1}° {} the horizon; daylight rule {}\n",
                a.abs(),
                if a >= 0.0 { "above" } else { "below" },
                if !self.s.cameras.daylight_off {
                    "off (setting)"
                } else if self.daylight_off {
                    "has cameras OFF"
                } else {
                    "on, cameras on"
                }
            ));
        }
        let lost: Vec<String> = self
            .health
            .values()
            .filter(|h| h.ok == Some(false))
            .map(|h| format!("{} (since {} UTC: {})", h.label, hms(h.since_utc), h.last_error))
            .collect();
        if lost.is_empty() {
            o.push_str("  All sensors answering.\n");
        } else {
            o.push_str("  Not answering:\n");
            for x in lost {
                o.push_str(&format!("    - {x}\n"));
            }
        }
        if let Some(e) = &self.write_error {
            o.push_str(&format!("  PROBLEM writing records: {e}\n"));
        }
        o
    }
}

/// Where requests come from: the socket on HUB, a script in the simulator.
pub trait RequestSource {
    fn poll(&mut self, now_utc: f64, handle: &mut dyn FnMut(Request) -> String);
}

/// No requests at all.
pub struct NoRequests;
impl RequestSource for NoRequests {
    fn poll(&mut self, _: f64, _: &mut dyn FnMut(Request) -> String) {}
}

/// The main loop. `stop` is asked before every pass; returning Some(reason)
/// ends the loop with a clean shutdown.
pub fn run_loop(ctl: &mut Controller, requests: &mut dyn RequestSource, stop: &mut dyn FnMut(f64) -> Option<String>) {
    ctl.start();
    let period = ctl.s.timing.kick_every_s;
    let deadline = ctl.s.timing.pass_deadline_s;
    let mut due = ctl.hw.clock.mono();
    loop {
        if let Some(why) = stop(ctl.hw.clock.utc()) {
            ctl.shutdown(&why);
            return;
        }
        let now_utc = ctl.hw.clock.utc();
        requests.poll(now_utc, &mut |r| ctl.handle(r));
        ctl.pass();
        let done = ctl.hw.clock.mono();
        let late = done - due;
        if late <= deadline {
            ctl.kick();
            if ctl.kicks_stopped {
                ctl.kicks_stopped = false;
                ctl.event("watchdog_kick", "control passes are on time again; kicking the watchdog again");
            }
        } else if !ctl.kicks_stopped {
            ctl.kicks_stopped = true;
            ctl.event(
                "watchdog_kick",
                format!("a control pass finished {late:.1} s after it was due (limit {deadline:.1} s); watchdog NOT kicked until passes are on time"),
            );
        }
        due = if late > period { done + period } else { due + period };
        let wait = due - ctl.hw.clock.mono();
        if wait > 0.0 {
            ctl.hw.clock.sleep(wait);
        }
    }
}
