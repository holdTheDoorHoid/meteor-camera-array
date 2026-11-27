//! `headctl selftest`: for the day the hardware arrives. Reads every sensor,
//! then steps through every output one at a time, saying in plain words what
//! it did, what it measured, and what a person standing at the head should
//! see or hear. Keeps the watchdog fed throughout, except in the one step
//! that checks the watchdog itself.

use std::io::Write;

use crate::hw::{Hardware, InLine, OutLine};
use crate::sensors::{ina226, mlx90614, rg9, sht45};
use crate::settings::{camera_number, Settings};

struct Kicker {
    level: bool,
}

impl Kicker {
    /// Wait `secs`, changing WDOG_KICK every 0.5 s if `kick` is true.
    fn wait(&mut self, hw: &mut Hardware, secs: f64, kick: bool) {
        let mut left = secs;
        while left > 0.0 {
            if kick {
                self.level = !self.level;
                let _ = hw.outputs.drive(OutLine::WdogKick, self.level);
            }
            let step = left.min(0.5);
            hw.clock.sleep(step);
            left -= step;
        }
    }
}

fn power(hw: &mut Hardware, s: &Settings) -> Option<ina226::Reading> {
    ina226::read(hw.bus1.as_mut(), s.i2c.power_addr, s.power.shunt_ohm).ok()
}

fn pw(r: &Option<ina226::Reading>) -> String {
    r.map(|r| format!("{:.1} W", r.p_w)).unwrap_or_else(|| "unknown".into())
}

fn delta(a: &Option<ina226::Reading>, b: &Option<ina226::Reading>) -> String {
    match (a, b) {
        (Some(a), Some(b)) => format!("{:+.1} W", b.p_w - a.p_w),
        _ => "not measurable (power monitor not answering)".into(),
    }
}

fn check(problems: &mut u32, out: &mut dyn Write, ok: bool, good: &str, bad: &str) -> Result<(), String> {
    if ok {
        writeln!(out, "    OK: {good}").map_err(|e| e.to_string())
    } else {
        *problems += 1;
        writeln!(out, "    PROBLEM: {bad}").map_err(|e| e.to_string())
    }
}

/// Run the whole test. Returns how many checks did not come out as expected.
pub fn run(s: &Settings, hw: &mut Hardware, pause_s: f64, out: &mut dyn Write) -> Result<u32, String> {
    let mut problems = 0u32;
    let mut k = Kicker { level: false };
    macro_rules! say {
        ($($a:tt)*) => { writeln!(out, $($a)*).map_err(|e| format!("cannot print: {e}"))? };
    }
    say!("headctl self-test. Each step says what it does and what you should see or hear.");
    say!("Cameras will lose power one at a time for {pause_s:.0} s each: do not run this during a night's recording.\n");
    for p in std::mem::take(&mut hw.open_problems) {
        say!("NOTE: {p}");
        problems += 1;
    }

    // Everything to a known state: heaters and fan off, the rest released.
    let _ = hw.outputs.drive(OutLine::Heat, false);
    let _ = hw.outputs.drive(OutLine::Fan, false);
    let _ = hw.outputs.release(OutLine::Lights);
    k.wait(hw, 1.0, true);

    say!("Step 1. Reading every sensor.");
    let i2c = s.i2c.clone();
    match mlx90614::read_object_c(hw.bus1.as_mut(), i2c.cloud_addr) {
        Ok(c) => say!("    Cloud sensor sees the sky at {c:.1} °C (clear sky reads far below the air temperature; cloud close to it; a hand over it reads about 30 °C)."),
        Err(e) => {
            say!("    PROBLEM: cloud sensor (0x{:02X} on {}): {e}", i2c.cloud_addr, s.i2c.bus1);
            problems += 1;
        }
    }
    match mlx90614::read_ambient_c(hw.bus1.as_mut(), i2c.cloud_addr) {
        Ok(c) => say!("    Cloud sensor's own temperature: {c:.1} °C."),
        Err(e) => {
            say!("    PROBLEM: cloud sensor's own temperature: {e}");
            problems += 1;
        }
    }
    for (name, second, addr) in [("Inside", false, i2c.inside_addr), ("Outside", true, i2c.outside_addr)] {
        let bus = if second { hw.bus2.as_mut() } else { hw.bus1.as_mut() };
        match sht45::measure(bus, hw.clock.as_mut(), addr) {
            Ok(r) => {
                let dew = crate::dew::dew_point_c(r.t_c, r.rh_pct).map(|d| format!(", dew point {d:.1} °C")).unwrap_or_default();
                say!("    {name} air: {:.1} °C, humidity {:.0} %{dew}. Breathe on it and the humidity should jump.", r.t_c, r.rh_pct);
            }
            Err(e) => {
                say!("    PROBLEM: {name} air sensor (0x{addr:02X} on {}): {e}", if second { &s.i2c.bus2 } else { &s.i2c.bus1 });
                problems += 1;
            }
        }
    }
    match ina226::setup(hw.bus1.as_mut(), i2c.power_addr, s.power.check_id) {
        Ok(()) => match power(hw, s) {
            Some(r) => say!("    Power monitor: V12 = {:.2} V, current {:.2} A, power {:.1} W. Compare V12 with a meter; current with a clamp meter if you have one.", r.v12_v, r.i_a, r.p_w),
            None => {
                say!("    PROBLEM: power monitor set up but could not be read.");
                problems += 1;
            }
        },
        Err(e) => {
            say!("    PROBLEM: power monitor (0x{:02X}): {e}", i2c.power_addr);
            problems += 1;
        }
    }
    match hw.inputs.read(InLine::RainOc) {
        Ok(high) => say!("    Rain flag (RAIN_OC) is {}: {}. Drip water on the rain sensor's dome and run the test again to see it change.", if high { "high" } else { "low" }, if high { "dry" } else { "raining" }),
        Err(e) => {
            say!("    PROBLEM: cannot read RAIN_OC: {e}");
            problems += 1;
        }
    }
    if let Some(port) = hw.rain.as_mut() {
        match rg9::Rg9::new().poll(port.as_mut(), hw.clock.as_mut(), s.rain.reply_wait_ms as f64 / 1000.0) {
            Ok(p) => {
                for n in p.notes {
                    say!("    ({n})");
                }
                let r = p.reading.unwrap_or_default();
                say!(
                    "    Rain sensor serial answer: level {} of 7{}.",
                    r.level.map(|v| v.to_string()).unwrap_or_else(|| "not given".into()),
                    if r.flags.is_empty() { String::new() } else { format!(" ({})", r.flags.join(", ")) }
                );
            }
            Err(e) => {
                say!("    PROBLEM: rain sensor serial link ({}): {e}", s.rain.port);
                problems += 1;
            }
        }
    } else {
        say!("    Rain sensor serial link is switched off in the settings; skipped.");
    }

    say!("\nStep 2. The watchdog.");
    say!("    Kicking for 3 s...");
    k.wait(hw, 3.0, true);
    let a = hw.inputs.read(InLine::WdogOk);
    check(&mut problems, out, a == Ok(true), "WDOG_OK is high while kicked.", &format!("WDOG_OK should be high while kicked; read {a:?}."))?;
    say!("    Now NOT kicking for 12 s. After about 10 s the fan should START by itself (the I/O board runs it when not fed).");
    k.wait(hw, 12.0, false);
    let b = hw.inputs.read(InLine::WdogOk);
    check(&mut problems, out, b == Ok(false), "WDOG_OK went low when the kicks stopped.", &format!("WDOG_OK should be low after 12 s without kicks; read {b:?}. The heaters would NOT be cut by a hung program."))?;
    say!("    Kicking again for 3 s; the fan should STOP again (FAN_EN is low).");
    k.wait(hw, 3.0, true);
    let c = hw.inputs.read(InLine::WdogOk);
    check(&mut problems, out, c == Ok(true), "WDOG_OK is high again.", &format!("WDOG_OK should be high again; read {c:?}."))?;

    say!("\nStep 3. Fan (FAN_EN, GPIO {}).", s.gpio.fan_en);
    let _ = hw.outputs.drive(OutLine::Fan, true);
    say!("    FAN_EN high: the fan should now be RUNNING. Waiting {pause_s:.0} s.");
    k.wait(hw, pause_s, true);
    let _ = hw.outputs.drive(OutLine::Fan, false);
    say!("    FAN_EN low: the fan should now STOP. Waiting {pause_s:.0} s.");
    k.wait(hw, pause_s, true);

    say!("\nStep 4. Window heaters (HEAT_EN, GPIO {}).", s.gpio.heat_en);
    let before = power(hw, s);
    let _ = hw.outputs.drive(OutLine::Heat, true);
    let on_s = pause_s.min(15.0);
    say!("    HEAT_EN high for {on_s:.0} s: the heater rings should get slightly warm to the touch; power should rise by about {:.0} W.", s.heater.heater_w);
    k.wait(hw, on_s, true);
    let during = power(hw, s);
    let _ = hw.outputs.drive(OutLine::Heat, false);
    say!("    Power before {}, with heaters {}: change {}.", pw(&before), pw(&during), delta(&before, &during));
    if let (Some(a), Some(b)) = (before, during) {
        let d = b.p_w - a.p_w;
        check(&mut problems, out, d > 0.5 * s.heater.heater_w, "the heaters draw power.", "the heaters drew much less than expected: check the cut-out, the fuse and the wiring.")?;
    }
    say!("    HEAT_EN low: heaters off.");
    k.wait(hw, 1.0, true);

    say!("\nStep 5. Timing lights (TL_EN, GPIO {}).", s.gpio.tl_en);
    let _ = hw.outputs.drive(OutLine::Lights, false);
    say!("    TL_EN low: the timing lights should STOP flashing. Waiting {pause_s:.0} s.");
    k.wait(hw, pause_s, true);
    let _ = hw.outputs.release(OutLine::Lights);
    say!("    TL_EN released: the lights should flash again once a second (if the GPS has a fix).");
    k.wait(hw, 1.0, true);

    say!("\nStep 6. Camera power, one at a time.");
    let mut cams: Vec<(u8, String, u32)> =
        s.gpio.cameras.iter().filter_map(|(n, &l)| camera_number(n).map(|k| (k, n.clone(), l))).collect();
    cams.sort();
    for (n, name, line) in cams {
        let before = power(hw, s);
        let _ = hw.outputs.drive(OutLine::Cam(n), false);
        say!("    CAM_PWR_{name} (GPIO {line}) low: camera {name} should lose power (its lights go out, its network link drops). Waiting {pause_s:.0} s.");
        k.wait(hw, pause_s, true);
        let during = power(hw, s);
        let _ = hw.outputs.release(OutLine::Cam(n));
        say!("    Released: {name} powers up again. Power change while off: {}.", delta(&before, &during));
        if let (Some(a), Some(b)) = (before, during) {
            check(&mut problems, out, a.p_w - b.p_w > 1.0, &format!("{name} draws power and was switched."), &format!("switching {name} off made almost no difference: is it on the right line?"))?;
        }
        k.wait(hw, s.cameras.stagger_s.max(1.0), true);
    }

    // Leave everything as the board's resting states.
    let _ = hw.outputs.drive(OutLine::Heat, false);
    for l in [OutLine::Heat, OutLine::Fan, OutLine::Lights, OutLine::WdogKick] {
        let _ = hw.outputs.release(l);
    }
    say!("\nDone. All lines released: cameras and timing lights on, heaters off; the fan will start within about 10 s because nothing is kicking the watchdog now.");
    if problems == 0 {
        say!("No problems found by the checks the program can make itself. The things you were asked to watch for still need your eyes and ears.");
    } else {
        say!("{problems} problem(s) found; see the lines marked PROBLEM above.");
    }
    Ok(problems)
}
