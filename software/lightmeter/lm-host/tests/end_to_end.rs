//! Simulator → logger → JSON runs, one per fault case, checking every
//! sample's UTC time against what the simulator really did.

use lm_host::input::CaptureStream;
use lm_host::record::{PpsFlag, Record};
use lm_host::{ClockSource, Logger, LoggerConfig, Utc};
use lm_sim::{run_to_capture, run_to_raw, SimConfig, Truth};

struct Run {
    recs: Vec<Record>,
    truth: Truth,
}

impl Run {
    fn blocks(&self) -> impl Iterator<Item = &lm_host::record::LmBlock> {
        self.recs.iter().filter_map(|r| if let Record::Lm(b) = r { Some(b) } else { None })
    }
    fn events(&self, kind: &str) -> Vec<&lm_host::record::Event> {
        self.recs
            .iter()
            .filter_map(|r| if let Record::Event(e) = r { Some(e) } else { None })
            .filter(|e| e.kind == kind)
            .collect()
    }
    fn has_event(&self, kind: &str) -> bool {
        !self.events(kind).is_empty()
    }
    /// Timing error of every sample of a block (seconds), against the truth.
    fn errors(&self, b: &lm_host::record::LmBlock) -> Vec<f64> {
        let Some(boot) = b.boot else { return vec![] };
        let start = Utc::new(self.truth.start_utc, 0.0);
        let mut out = Vec::new();
        for (k, v) in b.raw.iter().enumerate() {
            if v.is_none() {
                continue;
            }
            if let Some(tt) = self.truth.sample_time(boot, b.n0 + k as u64) {
                let logged = b.t.add(k as f64 / b.rate_meas);
                out.push(logged.minus(start) - tt);
            }
        }
        out
    }
}

/// Feed a capture through the logger in irregular read sizes, as a serial
/// port would deliver it.
fn log_capture(cfg: &SimConfig) -> Run {
    let (bytes, truth) = run_to_capture(cfg);
    let mut cap = CaptureStream::new();
    let mut logger = Logger::new(LoggerConfig::default());
    let mut recs = Vec::new();
    let mut at = 0;
    let mut step = 1;
    while at < bytes.len() {
        let end = (at + step * 37).min(bytes.len());
        for (ns, b) in cap.feed(&bytes[at..end]).unwrap() {
            recs.extend(logger.feed(Some(Utc::from_ns(ns)), &b));
        }
        at = end;
        step = step % 97 + 1;
    }
    recs.extend(logger.finish());
    Run { recs, truth }
}

fn stats(e: &[f64]) -> (f64, f64) {
    let max = e.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let rms = (e.iter().map(|x| x * x).sum::<f64>() / e.len().max(1) as f64).sqrt();
    (max, rms)
}

#[test]
fn clean_run_every_sample_timed_to_a_microsecond() {
    let cfg = SimConfig::standard(11);
    let r = log_capture(&cfg);
    let mut all = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut ok_blocks = 0;
    for b in r.blocks() {
        if b.pps == PpsFlag::Ok {
            ok_blocks += 1;
            all.extend(r.errors(b));
            // a full second
            assert!((1998..=2002).contains(&b.raw.len()), "block of {} samples", b.raw.len());
            // block starts within one sample after the whole second
            let into = b.t.minus(Utc::new(b.second, 0.0)) + lm_host::DEFAULT_GROUP_DELAY_S;
            assert!((0.0..=0.000_501).contains(&into), "block starts {into} s into its second");
        }
        for k in 0..b.raw.len() as u64 {
            assert!(seen.insert(b.n0 + k), "sample {} written twice", b.n0 + k);
        }
        assert_eq!(b.lost, 0);
    }
    let produced = r.truth.boots[0].drdy_s.len() as u64;
    assert_eq!(seen.len() as u64, produced, "every sample written exactly once");
    assert!(ok_blocks >= 37, "{ok_blocks}");
    let (max, rms) = stats(&all);
    eprintln!("clean run: {} samples, timing error max {:.3} µs, rms {:.3} µs", all.len(), max * 1e6, rms * 1e6);
    assert!(max < 1e-6, "max error {max}");
    // lm_pps records: one per pulse, numbered consecutively
    let pps: Vec<_> = r.recs.iter().filter_map(|x| if let Record::LmPps(p) = x { Some(p) } else { None }).collect();
    assert_eq!(pps.len() as u32, r.truth.pulses_sent);
    assert!(pps.windows(2).all(|w| w[1].t.sec == w[0].t.sec + 1));
    assert!(!r.has_event("stream_damaged") && !r.has_event("packets_lost"));
}

#[test]
fn missing_pulses_flagged_and_logging_continues() {
    let mut cfg = SimConfig::standard(12);
    cfg.pps_missing = vec![(8.5, 13.5)]; // pulses 9..13 absent
    let r = log_capture(&cfg);
    let missing: Vec<_> = r.blocks().filter(|b| b.pps == PpsFlag::Missing).collect();
    // seconds 8 (end predicted) through 13 (start predicted), plus the first partial block
    assert!(missing.len() >= 6, "{}", missing.len());
    let mut worst: f64 = 0.0;
    for b in &missing {
        let (m, _) = stats(&r.errors(b));
        worst = worst.max(m);
    }
    eprintln!("missing pulses: worst timing error in flagged blocks {:.3} µs", worst * 1e6);
    // crystal wander over 5 s without pulses stays far below a millisecond
    assert!(worst < 20e-6, "{worst}");
    assert!(r.has_event("pps_missing"));
    assert!(r.has_event("pps_restored"));
    // no second is skipped or repeated
    let secs: Vec<i64> = r.blocks().map(|b| b.second).collect();
    assert!(secs.windows(2).all(|w| w[1] == w[0] + 1), "{secs:?}");
}

#[test]
fn controller_restart_starts_a_new_alignment() {
    let mut cfg = SimConfig::standard(13);
    cfg.restart_at_s = Some(17.6);
    let r = log_capture(&cfg);
    assert_eq!(r.truth.boots.len(), 2);
    assert!(r.has_event("controller_restart"));
    assert!(r.has_event("watchdog_reset"));
    let boots: Vec<u32> = r.truth.boots.iter().map(|b| b.boot_id).collect();
    for (i, boot) in boots.iter().enumerate() {
        let bl: Vec<_> = r.blocks().filter(|b| b.boot == Some(*boot)).collect();
        assert!(bl.len() > 10, "boot {i} has {} blocks", bl.len());
        let mut e = Vec::new();
        for b in bl.iter().filter(|b| b.pps == PpsFlag::Ok) {
            e.extend(r.errors(b));
        }
        let (max, _) = stats(&e);
        assert!(max < 1e-6, "boot {i}: {max}");
    }
}

#[test]
fn lost_bytes_become_nulls_not_wrong_values() {
    let clean_cfg = SimConfig::standard(14);
    let mut cfg = clean_cfg.clone();
    cfg.drop_bursts = vec![(9.3, 900), (21.0, 50)];
    let clean = log_capture(&clean_cfg);
    let r = log_capture(&cfg);
    assert!(r.has_event("packets_lost"));
    assert!(r.has_event("stream_damaged"));
    let mut by_index = std::collections::HashMap::new();
    for b in clean.blocks() {
        for (k, v) in b.raw.iter().enumerate() {
            by_index.insert(b.n0 + k as u64, *v);
        }
    }
    let (mut nulls, mut checked) = (0, 0);
    let mut e = Vec::new();
    for b in r.blocks() {
        for (k, v) in b.raw.iter().enumerate() {
            match v {
                None => nulls += 1,
                Some(v) => {
                    assert_eq!(by_index.get(&(b.n0 + k as u64)), Some(&Some(*v)), "value changed at {}", b.n0 + k as u64);
                    checked += 1;
                }
            }
        }
        assert_eq!(b.lost as usize, b.raw.iter().filter(|v| v.is_none()).count());
        e.extend(r.errors(b));
    }
    assert!(nulls >= 100, "{nulls}");
    assert!(checked > 70_000);
    assert!(stats(&e).0 < 1e-6);
}

#[test]
fn random_byte_damage_is_survived() {
    let mut cfg = SimConfig::standard(15);
    cfg.byte_drop_prob = 1e-4;
    cfg.byte_corrupt_prob = 1e-4;
    let r = log_capture(&cfg);
    assert!(r.truth.bytes_dropped + r.truth.bytes_corrupted > 20);
    assert!(r.has_event("stream_damaged"));
    let n: usize = r.blocks().map(|b| b.raw.len()).sum();
    assert!(n > 70_000);
    let mut e = Vec::new();
    for b in r.blocks() {
        e.extend(r.errors(b));
    }
    assert!(stats(&e).0 < 1e-6, "{}", stats(&e).0);
}

#[test]
fn clock_wrong_by_whole_seconds_at_start_is_corrected() {
    let mut cfg = SimConfig::standard(16);
    cfg.duration_s = 45.0;
    cfg.host_clock_error_s = -3;
    cfg.clock_fixed_at_s = Some(20.0);
    let r = log_capture(&cfg);
    let steps = r.events("clock_step");
    assert_eq!(steps.len(), 1, "one clock step");
    assert_eq!(steps[0].detail, Some(3));
    let step_sample = steps[0].sample.unwrap();
    for b in r.blocks().filter(|b| b.pps == PpsFlag::Ok) {
        let (max_before_fix, _) = stats(&r.errors(b).iter().map(|e| e + 3.0).collect::<Vec<_>>());
        let (max, _) = stats(&r.errors(b));
        if b.n0 + 2000 < step_sample {
            // labelled with the wrong clock: exactly 3 s early, otherwise exact
            assert!(max_before_fix < 1e-6, "before fix: {max_before_fix}");
        } else if b.n0 > step_sample {
            assert!(max < 1e-6, "after fix: {max}");
        }
    }
}

#[test]
fn no_pulse_at_all_falls_back_to_the_clock() {
    let mut cfg = SimConfig::standard(17);
    cfg.pps_missing = vec![(0.0, 1e9)];
    let r = log_capture(&cfg);
    assert!(r.has_event("no_pps"));
    let mut e = Vec::new();
    for b in r.blocks() {
        assert_eq!(b.pps, PpsFlag::None);
        e.extend(r.errors(b));
    }
    let (max, rms) = stats(&e);
    eprintln!("clock-only timing: max {:.3} ms, rms {:.3} ms", max * 1e3, rms * 1e3);
    // USB latency 1–4 ms; the minimum-delay estimate lands within ~2 ms
    assert!(max < 3e-3, "{max}");
    let n: usize = r.blocks().map(|b| b.raw.len()).sum();
    assert!(n > 75_000);
}

#[test]
fn converter_stall_and_overrun_are_reported() {
    let mut cfg = SimConfig::standard(18);
    cfg.adc_stall = Some((12.0, 0.4));
    cfg.overruns = vec![(25.2, 3)];
    let r = log_capture(&cfg);
    assert!(r.has_event("adc_not_ready"));
    assert!(r.has_event("adc_recovered"));
    assert!(r.has_event("overrun"));
    assert!(r.blocks().any(|b| b.adc_gap));
    let nulls: u32 = r.blocks().map(|b| b.lost).sum();
    // 0.4 s stall ≈ 800 samples, plus 3 overrun
    assert!((790..=820).contains(&nulls), "{nulls}");
    // seconds without a stall are still exact
    let mut e = Vec::new();
    for b in r.blocks().filter(|b| b.pps == PpsFlag::Ok && !b.adc_gap) {
        e.extend(r.errors(b));
    }
    assert!(stats(&e).0 < 1e-6, "{}", stats(&e).0);
}

#[test]
fn everything_at_once() {
    let cfg = SimConfig::standard(19).with_all_faults();
    let r = log_capture(&cfg);
    for k in ["pps_missing", "pps_restored", "controller_restart", "adc_not_ready", "overrun", "stream_damaged", "clock_step"] {
        assert!(r.has_event(k), "missing event {k}");
    }
    let mut e = Vec::new();
    let mut ok = 0;
    for b in r.blocks() {
        if b.pps == PpsFlag::Ok && !b.adc_gap {
            ok += 1;
            let err = r.errors(b);
            // seconds before the clock fix are exactly 3 s off
            let (m, _) = stats(&err);
            let (m3, _) = stats(&err.iter().map(|x| x + 3.0).collect::<Vec<_>>());
            assert!(m < 1e-6 || m3 < 1e-6, "block at {} off by {m}", b.t.iso());
            if m < 1e-6 {
                e.extend(err);
            }
        }
    }
    assert!(ok > 30, "{ok}");
    let (max, rms) = stats(&e);
    eprintln!("all faults: {} samples in ok blocks, max {:.3} µs rms {:.3} µs", e.len(), max * 1e6, rms * 1e6);
}

#[test]
fn raw_recording_with_given_start_time() {
    let cfg = SimConfig::standard(20);
    let (bytes, truth) = run_to_raw(&cfg);
    let mut logger = Logger::new(LoggerConfig {
        clock: ClockSource::Synthetic(Utc::new(cfg.start_utc, 0.4)),
        ..LoggerConfig::default()
    });
    let mut recs = Vec::new();
    for c in bytes.chunks(4096) {
        recs.extend(logger.feed(None, c));
    }
    recs.extend(logger.finish());
    let r = Run { recs, truth };
    let mut e = Vec::new();
    for b in r.blocks().filter(|b| b.pps == PpsFlag::Ok) {
        e.extend(r.errors(b));
    }
    assert!(e.len() > 70_000);
    // the guessed start is only used to number the seconds
    assert!(stats(&e).0 < 1e-6);
}

#[test]
fn simulated_fireball_light_curve() {
    let cfg = SimConfig::standard(21);
    let r = log_capture(&cfg);
    let dir = std::env::temp_dir().join(format!("lm-host-test-curve-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    {
        let mut w = lm_host::output::HourlyWriter::new(&dir).unwrap();
        for rec in &r.recs {
            w.write(rec).unwrap();
        }
    }
    let start = Utc::new(cfg.start_utc, 0.0);
    let fb = r.truth.fireball.clone().unwrap();
    let from = start.add(fb.peak_s - 2.5);
    let to = start.add(fb.peak_s + 2.5);
    let series = lm_host::curve::load_series(&dir, from, to, 3.0).unwrap();
    let cal = lm_host::cal::Calibration::default();
    let out = lm_host::curve::make_curve(&series, from, &cal, lm_host::curve::Mains::Auto, true).unwrap();
    let s = out.summary.unwrap();
    let peak_err = start.add(s.peak_t + series.t0.unwrap().minus(start)).minus(start) - fb.peak_s;
    eprintln!(
        "fireball: true peak {:.4e} A at +{:.4} s, rise {:.1} ms; measured {:.4e} A, time error {:.2} ms, rise {:.1} ms; flicker {:.2e} -> {:.2e} A",
        fb.peak_amps,
        fb.peak_s,
        fb.rise_10_90_s * 1e3,
        s.peak_amps,
        peak_err * 1e3,
        s.rise_s.unwrap_or(f64::NAN) * 1e3,
        out.cleaned.flicker_rms_before,
        out.cleaned.flicker_rms_after
    );
    assert!(peak_err.abs() < 2e-3, "peak time off by {peak_err}");
    assert!((s.peak_amps / fb.peak_amps - 1.0).abs() < 0.03, "peak {}", s.peak_amps);
    let rise = s.rise_s.unwrap();
    assert!((rise / fb.rise_10_90_s - 1.0).abs() < 0.05, "rise {rise}");
    assert!((out.cleaned.flicker_hz.unwrap() - 120.0).abs() < 0.05);
    assert!(out.cleaned.flicker_rms_after < 0.2 * out.cleaned.flicker_rms_before);
    assert!(out.csv.lines().count() > 9000);
    assert!(out.report.contains("Rise time"));
    let _ = std::fs::remove_dir_all(&dir);
}

