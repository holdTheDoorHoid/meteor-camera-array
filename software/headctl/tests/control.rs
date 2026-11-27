//! The control rules of interfaces.md 9.3, checked against the simulated
//! head and clock. No hardware, no network, no real waiting.

use headctl::control::{run_loop, Controller, NoRequests};
use headctl::records::{HubEnv, HubEvent, HubPower, MemorySink, Record, RecordSink};
use headctl::requests::{Request, Scripted};
use headctl::settings::Settings;
use headctl::sim::{self, scenarios, Env, Fault, FaultKind};
use headctl::timefmt::parse_utc;

use std::cell::RefCell;
use std::rc::Rc;

fn scenario(name: &str) -> Vec<Record> {
    scenarios::run(name, &Settings::default(), None).expect("scenario runs").records
}

fn envs(r: &[Record]) -> Vec<&HubEnv> {
    r.iter().filter_map(|x| if let Record::Env(e) = x { Some(e) } else { None }).collect()
}
fn powers(r: &[Record]) -> Vec<&HubPower> {
    r.iter().filter_map(|x| if let Record::Power(p) = x { Some(p) } else { None }).collect()
}
fn events(r: &[Record]) -> Vec<&HubEvent> {
    r.iter().filter_map(|x| if let Record::Event(e) = x { Some(e) } else { None }).collect()
}
fn secs(t: &str) -> f64 {
    parse_utc(t).unwrap()
}
fn named<'a>(r: &'a [Record], ev: &str) -> Vec<&'a HubEvent> {
    events(r).into_iter().filter(|e| e.event == ev).collect()
}

/// A shared in-memory sink we can read after the controller is gone.
#[derive(Clone, Default)]
struct Shared(Rc<RefCell<Vec<Record>>>);
impl RecordSink for Shared {
    fn write(&mut self, _t: f64, rec: &Record) -> Result<(), String> {
        self.0.borrow_mut().push(rec.clone());
        Ok(())
    }
    fn flush(&mut self, _: bool) -> Result<(), String> {
        Ok(())
    }
}

fn custom(
    s: Settings,
    env: Env,
    faults: Vec<Fault>,
    hours: f64,
    reqs: Vec<(f64, Request)>,
) -> (Vec<Record>, Vec<(f64, String)>, sim::Stats) {
    let t0 = secs("2026-11-26T22:00:00Z");
    let world = sim::new_world(t0, Box::new(move |_| env), s.power.shunt_ohm);
    world.borrow_mut().faults = faults;
    let hw = sim::hardware(&world, s.rain.use_serial);
    let sink = Shared::default();
    let mut ctl = Controller::new(s, hw, Box::new(sink.clone()));
    let mut r = Scripted { items: reqs.into_iter().map(|(h, q)| (t0 + h * 3600.0, q)).collect(), answers: vec![] };
    let end = t0 + hours * 3600.0;
    run_loop(&mut ctl, &mut r, &mut |now| (now >= end).then(|| "test over".to_string()));
    drop(ctl);
    let stats = world.borrow().stats.clone();
    let recs = sink.0.borrow().clone();
    (recs, r.answers, stats)
}

const DEWY: Env = Env { out_c: 8.0, out_rh: 92.0, sky_c: -4.0, rain_level: 0, solar_k: 0.0 };
const DRY: Env = Env { out_c: 8.0, out_rh: 50.0, sky_c: -20.0, rain_level: 0, solar_k: 0.0 };

// ------------------------------------------------------------ heaters

#[test]
fn heaters_follow_the_dew_rule_with_hysteresis_and_minimum_gap() {
    let r = scenario("humid-night");
    let ons = named(&r, "heater_on");
    let offs = named(&r, "heater_off");
    assert!(ons.len() >= 4, "heaters should cycle several times: {} on", ons.len());
    // Every switch-on happened with the spread at 3 °C or less; every
    // ordinary switch-off with more than 5 °C (as read in the same round).
    let e = envs(&r);
    for ev in ons.iter().chain(offs.iter()) {
        if ev.detail.contains("shutting down") {
            continue;
        }
        let env = e.iter().find(|x| (secs(&x.t) - secs(&ev.t)).abs() < 1.0).expect("an env record in the same round");
        let spread = env.out_c.unwrap() - env.dew_out_c.unwrap();
        if ev.event == "heater_on" {
            assert!(spread <= 3.0 + 0.01, "on at spread {spread}");
        } else {
            assert!(spread > 5.0 - 0.01, "off at spread {spread}");
        }
    }
    // Never two heater changes within 60 s.
    let mut times: Vec<f64> = ons.iter().chain(offs.iter()).map(|e| secs(&e.t)).collect();
    times.sort_by(f64::total_cmp);
    for w in times.windows(2) {
        assert!(w[1] - w[0] >= 60.0, "changes {} s apart", w[1] - w[0]);
    }
}

#[test]
fn no_heat_on_a_dry_night() {
    let r = scenario("clear-dry");
    assert!(named(&r, "heater_on").is_empty());
    assert!(powers(&r).iter().all(|p| !p.heater));
}

#[test]
fn heaters_held_off_while_cameras_start() {
    let (r, _, _) = custom(Settings::default(), DEWY, vec![], 0.1, vec![]);
    let on = named(&r, "heater_on");
    assert_eq!(on.len(), 1);
    let t0 = secs("2026-11-26T22:00:00Z");
    assert!(secs(&on[0].t) - t0 >= 30.0, "heaters came on {} s after start", secs(&on[0].t) - t0);
}

#[test]
fn heaters_never_on_when_inside_above_ceiling() {
    let r = scenario("hot-day");
    for p in powers(&r).iter().zip(envs(&r)) {
        if let Some(c) = p.1.in_c {
            if c > 40.0 {
                assert!(!p.0.heater, "heater on at {c} °C inside");
            }
        }
    }
    assert!(named(&r, "heater_off").iter().any(|e| e.detail.contains("ceiling")));
}

#[test]
fn outside_sensor_lost_means_heaters_off_and_nulls() {
    let r = scenario("outside-sensor-fault");
    let lost = named(&r, "sensor_lost");
    assert_eq!(lost.len(), 1, "one lost event");
    assert!(lost[0].detail.contains("checksum"), "{}", lost[0].detail);
    assert_eq!(named(&r, "sensor_back").len(), 1, "one back event");
    let e = envs(&r);
    let p = powers(&r);
    let nulls: Vec<usize> = (0..e.len()).filter(|&i| e[i].out_c.is_none()).collect();
    assert!(nulls.len() >= 350, "about an hour of nulls: {}", nulls.len());
    for i in nulls {
        assert!(e[i].out_rh.is_none() && e[i].dew_out_c.is_none(), "no half readings");
        assert!(!p[i].heater, "heater on while the outside sensor is lost");
    }
    // a sensor event comes before (or with) the heater switching off
    let off = named(&r, "heater_off")[0];
    assert!(off.detail.contains("outside air sensor lost"));
    assert!((secs(&off.t) - secs(&lost[0].t)).abs() < 1.0, "heaters off in the same round");
}

#[test]
fn power_limit_is_respected() {
    let r = scenario("power-limit");
    for p in powers(&r) {
        if let Some(w) = p.p_w {
            assert!(!(p.heater && w > 45.0), "heater on at {w} W");
        }
    }
    let ev = named(&r, "power_limit");
    assert!(ev.iter().any(|e| e.detail.contains("over the 45 W limit")));
    assert!(ev.iter().any(|e| e.detail.contains("heaters not switched on")));
    // and back on once the extra load goes
    let ons = named(&r, "heater_on");
    assert!(ons.len() >= 2, "heaters on again after the extra load: {}", ons.len());
}

#[test]
fn power_monitor_lost_uses_estimates_and_records_null() {
    let faults = vec![Fault { device: "power", from_h: 0.0, to_h: 1.0, kind: FaultKind::NoAnswer }];
    // Default estimates: 12.5 + 5 × 3.5 = 30 W (+7 = 37 W, under 45): heaters allowed.
    let (r, _, _) = custom(Settings::default(), DEWY, faults.clone(), 0.5, vec![]);
    assert!(powers(&r).iter().all(|p| p.p_w.is_none() && p.v12_v.is_none() && p.i_a.is_none()));
    let on = named(&r, "heater_on");
    assert_eq!(on.len(), 1);
    assert!(on[0].detail.contains("estimated power 30.0 W"), "{}", on[0].detail);
    // Estimates that leave no room: heaters refused.
    let mut s = Settings::default();
    s.power.estimate_base_w = 35.0;
    let (r, _, _) = custom(s, DEWY, faults, 0.5, vec![]);
    assert!(named(&r, "heater_on").is_empty());
    assert!(named(&r, "power_limit").iter().any(|e| e.detail.contains("estimated power")));
}

#[test]
fn power_monitor_that_was_reset_is_set_up_again() {
    let faults = vec![Fault { device: "power", from_h: 0.2, to_h: 0.3, kind: FaultKind::NoAnswer }];
    let (r, _, _) = custom(Settings::default(), DRY, faults, 0.5, vec![]);
    assert_eq!(named(&r, "sensor_lost").len(), 1);
    assert_eq!(named(&r, "sensor_back").len(), 1);
    let p = powers(&r);
    assert!(p.last().unwrap().p_w.is_some(), "readings again at the end");
}

// ------------------------------------------------------------ fan

#[test]
fn fan_rule() {
    let r = scenario("hot-day");
    let on = named(&r, "fan_on");
    assert_eq!(on.len(), 1);
    for (p, e) in powers(&r).iter().zip(envs(&r)) {
        if let Some(c) = e.in_c {
            if c > 35.0 {
                assert!(p.fan, "fan off at {c} °C inside");
            }
            if c < 30.0 {
                assert!(!p.fan, "fan on at {c} °C inside");
            }
        }
    }
}

#[test]
fn fan_runs_when_inside_sensor_lost() {
    let faults = vec![Fault { device: "inside", from_h: 0.0, to_h: 1.0, kind: FaultKind::NoAnswer }];
    let (r, _, _) = custom(Settings::default(), DEWY, faults, 0.2, vec![]);
    assert!(powers(&r).iter().all(|p| p.fan));
    // and the heaters stay off: the inside ceiling cannot be checked
    assert!(powers(&r).iter().all(|p| !p.heater));
}

// ------------------------------------------------------------ watchdog

#[test]
fn stalled_loop_stops_the_kicks() {
    let r = scenario("loop-stall");
    let k = named(&r, "watchdog_kick");
    assert_eq!(k.len(), 2, "one 'stopped' and one 'resumed'");
    assert!(k[0].detail.contains("NOT kicked"));
    assert!(powers(&r).iter().any(|p| p.wdog_ok == Some(false) && p.t.contains("T23:00")), "WDOG_OK low recorded");
    let w = named(&r, "watchdog");
    assert!(w.iter().any(|e| e.detail.contains("has cut the window heaters")));
}

#[test]
fn kicks_are_regular_when_healthy() {
    let (_, _, st) = custom(Settings::default(), DRY, vec![], 0.5, vec![]);
    assert!(st.longest_kick_gap_s <= 1.0, "gap {}", st.longest_kick_gap_s);
    assert!(st.kicks >= 3500, "{} kicks in half an hour", st.kicks);
    assert!(st.wdog_low_s <= 1.0, "watchdog low only before the first kick");
}

// ------------------------------------------------------------ cameras

#[test]
fn cameras_start_two_seconds_apart() {
    let (r, _, _) = custom(Settings::default(), DRY, vec![], 0.01, vec![]);
    let on = named(&r, "camera_on");
    assert_eq!(on.len(), 5);
    for w in on.windows(2) {
        let d = secs(&w[1].t) - secs(&w[0].t);
        assert!((d - 2.0).abs() < 0.01, "{d}");
    }
}

#[test]
fn camera_requests() {
    let reqs = vec![
        (0.1, Request::CamCycle(3)),
        (0.2, Request::Cam(2, false)),
        (0.21, Request::CamCycle(2)),
        (0.3, Request::Cam(2, true)),
        (0.4, Request::Cam(9, true)),
        (0.41, Request::Lights(false)),
        (0.42, Request::Lights(true)),
    ];
    let (r, answers, _) = custom(Settings::default(), DRY, vec![], 0.5, reqs);
    let a: Vec<&str> = answers.iter().map(|x| x.1.as_str()).collect();
    assert!(a[0].starts_with("ok: C3 switched off"), "{}", a[0]);
    assert!(a[1].starts_with("ok: C2 is off"), "{}", a[1]);
    assert!(a[2].starts_with("error: C2 is already off"), "{}", a[2]);
    assert!(a[3].starts_with("ok: C2 is on"), "{}", a[3]);
    assert!(a[4].starts_with("error: C9"), "{}", a[4]);
    let offs = named(&r, "camera_off");
    let ons: Vec<_> = named(&r, "camera_on").into_iter().filter(|e| !e.detail.contains("start-up")).collect();
    assert_eq!(offs.len(), 2);
    assert_eq!(ons.len(), 2);
    let c3_off = offs.iter().find(|e| e.detail.starts_with("C3")).unwrap();
    let c3_on = ons.iter().find(|e| e.detail.starts_with("C3")).unwrap();
    let d = secs(&c3_on.t) - secs(&c3_off.t);
    assert!((d - 10.0).abs() <= 0.5, "C3 off for {d} s");
    assert_eq!(named(&r, "lights_off").len(), 1);
    assert_eq!(named(&r, "lights_on").len(), 1);
}

#[test]
fn daylight_rule_off_by_default_and_works_when_on() {
    // Off by default: the 24-hour daylight scenario's sun, but default settings.
    let (r, _, _) = custom(Settings::default(), DRY, vec![], 0.2, vec![]);
    assert!(powers(&r).iter().all(|p| p.cams.values().all(|&on| on)));
    let r = scenario("daylight");
    let p = powers(&r);
    let at = |t: &str| p.iter().find(|x| x.t.starts_with(t)).unwrap();
    assert!(at("2026-11-26T19:00:00").cams.values().all(|&on| !on), "off in the afternoon");
    assert!(at("2026-11-27T03:00:00").cams.values().all(|&on| on), "on at night");
    assert!(at("2026-11-27T15:00:00").cams.values().all(|&on| !on), "off next morning");
}

// ------------------------------------------------------------ records

#[test]
fn records_have_type_and_time_and_rain_rules() {
    let r = scenario("rain");
    for rec in &r {
        let v: serde_json::Value = serde_json::from_str(&rec.to_json()).unwrap();
        assert!(v["type"].as_str().unwrap().starts_with("hub_"));
        assert!(v["t"].as_str().unwrap().ends_with('Z'));
    }
    let e = envs(&r);
    assert!(e.iter().any(|x| x.rain == Some(true) && x.rain_level.unwrap_or(0) >= 1));
    assert!(e.iter().any(|x| x.rain == Some(false)));
    // When freezing the rain sensor says "TooCold": level null, never a made-up 0.
    for x in &e {
        if x.out_c.unwrap() < -0.05 {
            assert_eq!(x.rain_level, None, "at {:?} °C", x.out_c);
        }
    }
    assert_eq!(named(&r, "rain").len(), 2);
}

#[test]
fn clean_shutdown_leaves_cameras_and_lights_on() {
    let t0 = secs("2026-11-26T22:00:00Z");
    let world = sim::new_world(t0, Box::new(|_| DEWY), 0.01);
    let hw = sim::hardware(&world, true);
    let mut ctl = Controller::new(Settings::default(), hw, Box::new(MemorySink::default()));
    let mut n = 0;
    let mut reqs = Scripted { items: vec![(t0 + 100.0, Request::Cam(4, false)), (t0 + 101.0, Request::Lights(false))], answers: vec![] };
    run_loop(&mut ctl, &mut reqs, &mut |now| {
        n += 1;
        (now >= t0 + 200.0).then(|| "SIGTERM".to_string())
    });
    let w = world.borrow();
    assert!(!w.heater_powered(), "heaters off");
    assert!((1..=5).all(|c| w.camera_on(c)), "all cameras on, including C4 that was switched off");
    assert!(w.lights_on(), "timing lights on");
    assert!(n > 300);
}

#[test]
fn whole_night_with_no_requests_runs_and_stays_healthy() {
    let t0 = secs("2026-11-26T22:00:00Z");
    let world = sim::new_world(t0, Box::new(|_| DRY), 0.01);
    let hw = sim::hardware(&world, true);
    let mut ctl = Controller::new(Settings::default(), hw, Box::new(MemorySink::default()));
    run_loop(&mut ctl, &mut NoRequests, &mut |now| (now >= t0 + 3600.0).then(|| "done".into()));
    assert!(ctl.status_text().contains("All sensors answering"), "{}", ctl.status_text());
}
