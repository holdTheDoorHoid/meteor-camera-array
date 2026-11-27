//! Built-in scenarios for `headctl simulate`, and the code that runs one.

use std::f64::consts::PI;
use std::path::Path;

use super::{hardware, new_world, Env, Fault, FaultKind};
use crate::control::{run_loop, Controller};
use crate::records::{DailyWriter, Record, RecordSink};
use crate::requests::{Request, Scripted};
use crate::settings::Settings;
use crate::timefmt::{hms, parse_utc};

pub struct Scenario {
    pub name: &'static str,
    pub about: &'static str,
    pub start: &'static str,
    pub hours: f64,
}

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "clear-dry",
        about: "A clear, dry November night. Heaters should stay off all night. Also shows a camera power-cycle request (C3 at 23:00) and the timing lights switched off and on by request.",
        start: "2026-11-26T22:00:00Z",
        hours: 8.0,
    },
    Scenario {
        name: "humid-night",
        about: "A humid night: the outside air keeps coming within 3 °C of its dew point and moving away again, so the heaters cycle on and off, never closer than 60 s apart.",
        start: "2026-11-26T22:00:00Z",
        hours: 8.0,
    },
    Scenario {
        name: "hot-day",
        about: "A hot, very humid summer day with sun on the box. The fan comes on above 35 °C inside; the heaters, wanted on for dew, are switched off when the inside passes 40 °C.",
        start: "2026-07-15T11:00:00Z",
        hours: 12.0,
    },
    Scenario {
        name: "power-limit",
        about: "A dewy night with the heaters on; from hour 2 to hour 4 something else in the head draws 10 W more, so measured power passes the 45 W limit: heaters off, then refused, then back on.",
        start: "2026-11-26T22:00:00Z",
        hours: 6.0,
    },
    Scenario {
        name: "outside-sensor-fault",
        about: "A dewy night. At hour 2 the outside air sensor starts sending bad checksums, then stops answering; at hour 3 it returns. Its readings are null meanwhile, heaters go off at once, and come back on after it returns.",
        start: "2026-11-26T22:00:00Z",
        hours: 5.0,
    },
    Scenario {
        name: "rain",
        about: "Rain starts after an hour, gets heavier, and stops; later the air drops below freezing and the rain sensor says it is too cold to sense, so its level is recorded as null.",
        start: "2026-11-26T22:00:00Z",
        hours: 5.0,
    },
    Scenario {
        name: "loop-stall",
        about: "A dewy night with the heaters on. At hour 1 the sensor bus hangs for 30 s, stalling the control loop: the kicks stop, the watchdog's WDOG_OK drops after about 10 s, the I/O board cuts the heaters, and everything resumes afterwards.",
        start: "2026-11-26T22:00:00Z",
        hours: 2.0,
    },
    Scenario {
        name: "daylight",
        about: "The optional cameras-off-in-daylight rule switched on (it is off by default), at Philadelphia over 24 hours: cameras off while the Sun is above 5°, back on one at a time when it drops below 2°.",
        start: "2026-11-26T18:00:00Z",
        hours: 24.0,
    },
];

pub fn names() -> Vec<&'static str> {
    SCENARIOS.iter().map(|s| s.name).collect()
}

fn env_for(name: &str) -> Box<dyn Fn(f64) -> Env> {
    match name {
        "clear-dry" => Box::new(|h| Env { out_c: 6.0 - 0.6 * h, out_rh: 55.0 + 1.2 * h, sky_c: -22.0, rain_level: 0, solar_k: 0.0 }),
        "humid-night" => Box::new(|h| Env {
            out_c: 11.0 - 0.5 * h,
            out_rh: (66.0 + 8.0 * h).min(78.0) + 9.0 * (2.0 * PI * h / 1.5).sin(),
            sky_c: -6.0,
            rain_level: 0,
            solar_k: 0.0,
        }),
        "hot-day" => Box::new(|h| {
            let day = (PI * h / 12.0).sin().max(0.0);
            Env { out_c: 22.0 + 12.0 * day, out_rh: 88.0, sky_c: 5.0, rain_level: 0, solar_k: 10.0 * day }
        }),
        "power-limit" | "outside-sensor-fault" | "loop-stall" => {
            Box::new(|_| Env { out_c: 8.0, out_rh: 92.0, sky_c: -4.0, rain_level: 0, solar_k: 0.0 })
        }
        "rain" => Box::new(|h| {
            let level = if (1.0..1.5).contains(&h) {
                1 + ((h - 1.0) * 8.0) as u8
            } else if (1.5..2.5).contains(&h) {
                5
            } else {
                0
            };
            Env { out_c: 4.0 - 1.5 * h, out_rh: if level > 0 { 97.0 } else { 80.0 }, sky_c: if level > 0 { 2.0 } else { -10.0 }, rain_level: level, solar_k: 0.0 }
        }),
        _ => Box::new(|h| {
            // daylight: a dry day-night-day at Philadelphia
            let hour_of_day = (18.0 + h) % 24.0;
            let warm = (PI * (hour_of_day - 12.0) / 12.0).cos().max(0.0);
            Env { out_c: 4.0 + 6.0 * warm, out_rh: 60.0, sky_c: -20.0, rain_level: 0, solar_k: 3.0 * warm }
        }),
    }
}

pub struct SimResult {
    pub summary: String,
    pub records: Vec<Record>,
}

/// Run one scenario, writing records into `out` (if given), and return a
/// plain-language summary.
pub fn run(name: &str, base: &Settings, out: Option<&Path>) -> Result<SimResult, String> {
    let sc = SCENARIOS
        .iter()
        .find(|s| s.name == name)
        .ok_or_else(|| format!("there is no scenario called \"{name}\". The scenarios are: {}", names().join(", ")))?;
    let mut s = base.clone();
    if sc.name == "daylight" {
        s.cameras.daylight_off = true;
        s.station.latitude = Some(39.95);
        s.station.longitude = Some(-75.16);
    }
    let utc0 = parse_utc(sc.start)?;
    let world = new_world(utc0, env_for(sc.name), s.power.shunt_ohm);
    {
        let mut w = world.borrow_mut();
        match sc.name {
            "power-limit" => w.extra_w.push((2.0, 4.0, 10.0)),
            "outside-sensor-fault" => {
                w.faults.push(Fault { device: "outside", from_h: 2.0, to_h: 2.05, kind: FaultKind::BadChecksum });
                w.faults.push(Fault { device: "outside", from_h: 2.05, to_h: 3.0, kind: FaultKind::NoAnswer });
            }
            "loop-stall" => w.stalls.push((1.0, 30.0, false)),
            _ => {}
        }
    }
    let hw = hardware(&world, s.rain.use_serial);
    let collected = Collect::new(out)?;
    let records = collected.records.clone();
    let mut ctl = Controller::new(s, hw, Box::new(collected));
    let mut reqs = Scripted { items: vec![], answers: vec![] };
    if sc.name == "clear-dry" {
        reqs.items.push((utc0 + 3600.0, Request::CamCycle(3)));
        reqs.items.push((utc0 + 7200.0, Request::Lights(false)));
        reqs.items.push((utc0 + 7260.0, Request::Lights(true)));
        reqs.items.push((utc0 + 3.0 * 3600.0, Request::Status));
    }
    let end = utc0 + sc.hours * 3600.0;
    let wall = std::time::Instant::now();
    run_loop(&mut ctl, &mut reqs, &mut |now| (now >= end).then(|| "end of the simulated period".to_string()));
    let elapsed = wall.elapsed().as_secs_f64();
    drop(ctl);
    let recs = records.borrow().clone();
    let w = world.borrow();
    let st = &w.stats;

    let mut o = String::new();
    o.push_str(&format!("Scenario {}: {}\n", sc.name, sc.about));
    o.push_str(&format!(
        "Simulated {} hours from {} in {:.1} s of real time.\n",
        sc.hours, sc.start, elapsed
    ));
    let count = |k: &str| {
        recs.iter()
            .filter(|r| matches!((r, k), (Record::Env(_), "env") | (Record::Power(_), "power") | (Record::Event(_), "event")))
            .count()
    };
    o.push_str(&format!(
        "Records: {} hub_env, {} hub_power, {} hub_event{}.\n",
        count("env"),
        count("power"),
        count("event"),
        out.map(|p| format!(", written to {}", p.display())).unwrap_or_default()
    ));
    let nulls = |f: &dyn Fn(&crate::records::HubEnv) -> bool| recs.iter().filter(|r| matches!(r, Record::Env(e) if f(e))).count();
    let pnull = recs.iter().filter(|r| matches!(r, Record::Power(p) if p.p_w.is_none())).count();
    o.push_str(&format!(
        "Null readings: outside air {}, inside air {}, cloud {}, rain level {}, power {}.\n",
        nulls(&|e| e.out_c.is_none()),
        nulls(&|e| e.in_c.is_none()),
        nulls(&|e| e.sky_c.is_none()),
        nulls(&|e| e.rain_level.is_none()),
        pnull
    ));
    let hon = recs.iter().filter(|r| matches!(r, Record::Power(p) if p.heater)).count() as f64 * ctl_period(base) / 60.0;
    o.push_str(&format!(
        "Pretend head: inside reached {:.1} °C; power peaked at {:.1} W; heaters commanded on about {:.0} min, actually powered {:.0} min, cut by the watchdog {:.0} s; fan ran {:.0} min.\n",
        st.max_in_c,
        st.max_p_w,
        hon,
        st.heater_powered_s / 60.0,
        st.heater_cut_by_wdog_s,
        st.fan_running_s / 60.0
    ));
    o.push_str(&format!(
        "Watchdog: {} kicks; longest gap between kicks {:.1} s; WDOG_OK low for {:.0} s in all (including the first seconds after start).\n",
        st.kicks, st.longest_kick_gap_s, st.wdog_low_s
    ));
    o.push_str("Events:\n");
    for r in &recs {
        if let Record::Event(e) = r {
            let t = e.t.get(11..19).unwrap_or(&e.t);
            o.push_str(&format!("  {t}  {:<15} {}\n", e.event, e.detail));
        }
    }
    for (t, a) in &reqs.answers {
        let first = a.lines().next().unwrap_or("");
        o.push_str(&format!("Request answered at {}: {}\n", hms(*t), first));
        if first == "ok" {
            for l in a.lines().skip(1) {
                o.push_str(&format!("    {l}\n"));
            }
        }
    }
    Ok(SimResult { summary: o, records: recs })
}

fn ctl_period(s: &Settings) -> f64 {
    s.timing.sensors_every_s
}

/// Keeps every record in memory (for the summary) and, if asked, writes it
/// to the day files as `headctl run` would.
struct Collect {
    records: std::rc::Rc<std::cell::RefCell<Vec<Record>>>,
    file: Option<DailyWriter>,
}

impl Collect {
    fn new(out: Option<&Path>) -> Result<Collect, String> {
        Ok(Collect { records: Default::default(), file: out.map(DailyWriter::new).transpose()? })
    }
}

impl RecordSink for Collect {
    fn write(&mut self, t: f64, rec: &Record) -> Result<(), String> {
        self.records.borrow_mut().push(rec.clone());
        match self.file.as_mut() {
            Some(f) => f.write(t, rec),
            None => Ok(()),
        }
    }
    fn flush(&mut self, _sync: bool) -> Result<(), String> {
        // No need to force simulated records onto the disk every 10 s.
        match self.file.as_mut() {
            Some(f) => f.flush(false),
            None => Ok(()),
        }
    }
}
