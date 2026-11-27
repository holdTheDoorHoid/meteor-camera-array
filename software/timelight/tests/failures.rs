//! Every failure case must be reported as such, not as a confident number.

mod common;
use common::{run, settings_for};
use timelight::estimate::{estimate, Observation, Settings, Status};
use timelight::sim::{simulate, SimParams};

fn status_of(p: &SimParams, s: &Settings) -> (Status, Option<f64>) {
    let (e, _, _) = run(p, s);
    println!("{:?}: {:?}", e.status, e.reasons);
    (e.status, e.offset)
}

#[test]
fn led_not_visible() {
    for seed in 1..4 {
        let p = SimParams { led: 0.0, seed, ..SimParams::default() };
        let (st, off) = status_of(&p, &settings_for(&p, true, false));
        assert_eq!(st, Status::LedNotVisible);
        assert!(off.is_none());
        let (st, _) = status_of(&p, &settings_for(&p, false, false));
        assert_eq!(st, Status::LedNotVisible);
    }
}

#[test]
fn led_saturated() {
    // LED far brighter than the sensor can record: every lit frame reads 255,
    // so how much of each frame the LED was on for is lost.
    for seed in 1..4 {
        let p = SimParams { led: 3000.0, drift_ppm: 5.0, seed, ..SimParams::default() };
        let (st, off) = status_of(&p, &settings_for(&p, true, false));
        assert_eq!(st, Status::Saturated, "seed {seed}");
        assert!(off.is_none());
    }
}

#[test]
fn mild_saturation_still_works_but_warns() {
    let p = SimParams { led: 250.0, background: 20.0, seed: 4, ..SimParams::default() };
    let (e, _, truth) = run(&p, &settings_for(&p, true, false));
    assert!(e.frames_saturated > 0);
    assert!(e.warnings.iter().any(|w| w.contains("saturation")));
    if let (Some(o), Some(u)) = (e.offset, e.uncertainty) {
        assert!((o - truth).abs() < 4.0 * u);
    }
}

#[test]
fn phase_did_not_move() {
    // Very short exposure, no clock drift, both pulse edges fall between
    // exposures, and the pulse length is not given: only a 36 ms window is
    // known, so the answer must be withheld.
    let p = SimParams {
        exposure: Some(0.004),
        drift_ppm: 0.0,
        start_phase: Some(0.015),
        pulse: 0.080,
        seed: 3,
        ..SimParams::default()
    };
    let (st, off) = status_of(&p, &settings_for(&p, false, true));
    assert_eq!(st, Status::PhaseStatic);
    assert!(off.is_none());
}

#[test]
fn exposure_and_pulse_interchangeable() {
    // A 20 ms pulse with a 40 ms exposure looks exactly like a 40 ms pulse
    // with a 20 ms exposure, and the two give different offsets.
    let p = SimParams { pulse: 0.020, seed: 5, ..SimParams::default() };
    let (st, off) = status_of(&p, &settings_for(&p, false, false));
    assert_eq!(st, Status::ExposurePulseAmbiguous);
    assert!(off.is_none());
    // Telling it the pulse length resolves it.
    let (e, _, truth) = run(&p, &settings_for(&p, true, false));
    assert_eq!(e.status, Status::Ok, "{:?}", e.reasons);
    assert!((e.offset.unwrap() - truth).abs() < 4.0 * e.uncertainty.unwrap());
}

#[test]
fn whole_second_ambiguity() {
    // An offset near the edge of the allowed range could equally be a second
    // away.
    let p = SimParams { offset: 0.48, seed: 6, ..SimParams::default() };
    let (st, off) = status_of(&p, &settings_for(&p, true, false));
    assert_eq!(st, Status::AmbiguousSeconds);
    assert!(off.is_none());
    // Moving the allowed range fixes it.
    let mut s = settings_for(&p, true, false);
    s.offset_min = 0.0;
    s.offset_max = 1.0;
    let (e, _, truth) = run(&p, &s);
    assert_eq!(e.status, Status::Ok);
    assert!((e.offset.unwrap() - truth).abs() < 4.0 * e.uncertainty.unwrap());
    // A range wider than a second can never be resolved.
    s.offset_min = -1.0;
    s.offset_max = 1.0;
    let (st, _) = status_of(&p, &s);
    assert_eq!(st, Status::AmbiguousSeconds);
}

#[test]
fn whole_frame_jump_in_timestamps() {
    // Half-way through, the recording computer starts stamping frames one
    // frame period later (a buffer was added). The timestamps then look like
    // a dropped frame; the light knows better.
    let p = SimParams { jump: 0.04, jump_at: 30.0, drop_prob: 0.0, seed: 7, ..SimParams::default() };
    let (st, off) = status_of(&p, &settings_for(&p, true, false));
    assert_eq!(st, Status::AmbiguousFrames);
    assert!(off.is_none());
}

#[test]
fn timestamps_too_noisy_to_count_frames() {
    let p = SimParams { jitter: 0.012, seed: 8, ..SimParams::default() };
    let (st, off) = status_of(&p, &settings_for(&p, true, false));
    assert!(matches!(st, Status::AmbiguousFrames | Status::BadTimestamps), "{st:?}");
    assert!(off.is_none());
    // With the camera's own frame counter the jitter is harmless.
    let p2 = SimParams { frame_numbers: true, ..p.clone() };
    // Frame counters fix counting, but timestamps that go backwards are
    // still rejected, so sort-preserving jitter only:
    let (obs, truth) = simulate(&p2).unwrap();
    let mut obs = obs;
    obs.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap());
    let mono = obs.windows(2).all(|w| w[1].frame > w[0].frame);
    if mono {
        let e = estimate(&obs, &settings_for(&p2, true, false)).unwrap();
        assert_eq!(e.status, Status::Ok, "{:?}", e.reasons);
        let t = truth.offset_at(&p2, e.t_centre);
        assert!((e.offset.unwrap() - t).abs() < 4.0 * e.uncertainty.unwrap());
    }
}

#[test]
fn too_few_frames() {
    let p = SimParams { duration: 2.0, seed: 9, ..SimParams::default() };
    let (st, _) = status_of(&p, &settings_for(&p, true, false));
    assert_eq!(st, Status::TooFewFrames);
}

#[test]
fn bad_input_is_an_error_not_a_panic() {
    let s = Settings::default();
    let mut obs: Vec<Observation> = (0..200)
        .map(|k| Observation { t: 1.8e9 + k as f64 * 0.04, patch: 20.0, background: None, frame: None })
        .collect();
    obs[10].patch = f64::NAN;
    assert!(estimate(&obs, &s).is_err());
    obs[10].patch = 20.0;
    obs[50].t = obs[49].t - 0.01;
    let e = estimate(&obs, &s).unwrap();
    assert_eq!(e.status, Status::BadTimestamps);
    let bad = Settings { exposure: Some(-1.0), ..Settings::default() };
    assert!(estimate(&obs, &bad).is_err());
    assert_eq!(estimate(&[], &s).unwrap().status, Status::TooFewFrames);
    // Exposure longer than a frame is impossible.
    let obs2: Vec<Observation> = (0..300)
        .map(|k| Observation { t: 1.8e9 + k as f64 * 0.04, patch: 20.0, background: None, frame: None })
        .collect();
    let s2 = Settings { exposure: Some(0.08), ..Settings::default() };
    assert!(estimate(&obs2, &s2).unwrap_err().contains("frame period"));
}

#[test]
fn offset_jumps_part_way() {
    // The recording computer's delay changes by 6 ms half-way through: no
    // single offset describes the recording.
    let p = SimParams { jump: 0.006, jump_at: 30.0, seed: 7, ..SimParams::default() };
    let (st, off) = status_of(&p, &settings_for(&p, true, false));
    assert_eq!(st, Status::OffsetJumped);
    assert!(off.is_none());
}

#[test]
fn slow_offset_drift_is_followed_not_flagged() {
    // 0.5 ms per minute of slow change: reported as a trend, offset is the
    // value at the middle of the recording.
    let p = SimParams { offset_trend: 0.0005 / 60.0, seed: 8, ..SimParams::default() };
    let (e, _, truth) = run(&p, &settings_for(&p, true, false));
    assert_eq!(e.status, Status::Ok, "{:?}", e.reasons);
    assert!((e.offset.unwrap() - truth).abs() < 4.0 * e.uncertainty.unwrap());
    // The trend itself is only loosely measured in a minute; it must agree
    // with the truth within its own stated uncertainty.
    let tr = e.offset_trend.unwrap();
    let tu = e.offset_trend_uncertainty.unwrap();
    assert!((tr - 0.0005 / 60.0).abs() < 3.0 * tu, "trend {tr} +/- {tu}");
}

#[test]
fn camera_gamma_must_be_known() {
    // A camera that encodes brightness with gamma 2.2 distorts the partly
    // lit frames that carry the timing. Told the gamma, the estimate is
    // right; not told, it is biased by milliseconds without noticing. This
    // test documents that limitation (see README, "Brightness response").
    let p = SimParams { noise: 1.0, ref_noise: 0.3, seed: 1, ..SimParams::default() };
    let (mut obs, truth) = simulate(&p).unwrap();
    let enc = |v: f64| 255.0 * (v.max(0.0) / 255.0).powf(1.0 / 2.2);
    for o in &mut obs {
        o.patch = enc(o.patch);
        o.background = o.background.map(enc);
    }
    let mut s = settings_for(&p, true, false);
    s.gamma = 2.2;
    let e = estimate(&obs, &s).unwrap();
    let t = truth.offset_at(&p, e.t_centre);
    assert_eq!(e.status, Status::Ok);
    assert!((e.offset.unwrap() - t).abs() < 4.0 * e.uncertainty.unwrap());
    // Told "linear" (wrongly): the documented limitation. With the phase
    // barely moving, the partly lit frames take only a few distinct
    // brightness levels, which a shorter fitted exposure can mimic, so
    // nothing in the data shows the mistake.
    s.gamma = 1.0;
    let e = estimate(&obs, &s).unwrap();
    let g = e.best_guess.unwrap();
    println!("gamma ignored: fit off by {:.3} ms; status {:?}", (g - t) * 1e3, e.status);
    assert!((g - t).abs() > 1e-3, "expected the documented bias");
    // Not told at all: refused as unknown, even though these data are linear.
    let p2 = SimParams { seed: 2, ..SimParams::default() };
    let mut s2 = settings_for(&p2, true, false);
    s2.response_known = false;
    let (e2, _, _) = run(&p2, &s2);
    assert_eq!(e2.status, Status::ResponseUnknown);
    assert!(e2.offset.is_none() && e2.best_guess.is_some());
}

#[test]
fn undeclared_gamma_backstop() {
    // When the lit fractions of the partly lit frames are spread out (the
    // exposure is given, or the frame phase moves), an undeclared gamma shows
    // as partly lit frames that are too bright or too dark for their lit
    // fraction, and the result is refused. This is a backstop only: the
    // response must be stated (see camera_gamma_must_be_known).
    let mut caught = 0;
    let mut total = 0;
    for (k, &gam) in [2.2, 1.5, 1.2, 0.7].iter().enumerate() {
        for &(drift, tell_exposure) in &[(30.0, true), (300.0, false), (300.0, true)] {
            let p = SimParams { drift_ppm: drift, seed: 40 + k as u64, ..SimParams::default() };
            let (mut obs, truth) = simulate(&p).unwrap();
            let enc = |v: f64| 255.0 * (v.max(0.0) / 255.0).powf(1.0 / gam);
            for o in &mut obs {
                o.patch = enc(o.patch);
                o.background = o.background.map(enc);
            }
            let s = settings_for(&p, true, tell_exposure);
            let e = estimate(&obs, &s).unwrap();
            let t = truth.offset_at(&p, e.t_centre);
            let g = e.best_guess.unwrap_or(f64::NAN);
            println!(
                "undeclared gamma {gam}, drift {drift} ppm, exposure given {tell_exposure}: {:?}, fit off by {:.3} ms (stated {:.3} ms)",
                e.status,
                (g - t) * 1e3,
                e.best_guess_uncertainty.unwrap_or(f64::NAN) * 1e3
            );
            total += 1;
            if e.status == Status::ResponseMismatch {
                caught += 1;
            }
        }
    }
    println!("caught {caught} of {total}");
    assert!(caught * 4 >= total * 3, "the backstop caught only {caught} of {total}");
}
