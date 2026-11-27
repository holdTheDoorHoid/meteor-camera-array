//! Simulated L1 light meter controller.
//!
//! The simulation runs the same [`lm_proto::logic::Controller`] that the
//! firmware runs, and feeds it from a physical model instead of hardware:
//!
//! * light: night sky with slow drift, lamp flicker at twice the mains
//!   frequency (with harmonics and a wandering mains frequency), and an
//!   optional fireball light curve with flares;
//! * the logarithmic amplifier: 200 mV per decade, with a speed that falls at
//!   low light (and falls further on falling edges);
//! * the converter: its filter (fifth-order sinc then 15-point average, at a
//!   30 kHz first stage), amplifier and converter noise, 24-bit counts;
//! * timing: the Pico's crystal error and wander, the GPS pulse with jitter,
//!   the 26 ns pulse counter;
//! * faults: missing pulses, a controller restart, a converter stall, lost
//!   samples, dropped and damaged bytes, and a HUB clock that is wrong by
//!   whole seconds until it is corrected.
//!
//! Everything is decided by the seed, so a run can be repeated exactly.

use lm_proto::capture;
use lm_proto::logic::Controller;
use lm_proto::packet::{Hello, ResetCause};
use lm_proto::{NOMINAL_RATE_MHZ, NOMINAL_TICK_HZ};

/// Converter full scale for gain 1 and a 2.5 V reference: ±5 V maps to
/// ±0x7FFFFF (ADS1256 datasheet p. 23).
pub const VOLTS_FULL_SCALE: f64 = 5.0;
pub const COUNTS_FULL_SCALE: f64 = 8_388_607.0;

/// Log amplifier law used by the simulator (and by the example calibration
/// file): V = V_REF + SLOPE × log10(I / I_REF).
pub const LOGAMP_V_REF: f64 = 1.5;
pub const LOGAMP_SLOPE: f64 = 0.2;
pub const LOGAMP_I_REF: f64 = 1e-6;

/// First-stage converter rate (ADS1256: 30 kHz, p. 18).
const SUBSTEP_HZ: f64 = 30_000.0;
/// Fifth-order sinc on the 30 kHz grid: integer samples of the degree-4
/// cardinal B-spline, 1:76:230:76:1 over 384.
const SINC5: [f64; 5] = [1.0 / 384.0, 76.0 / 384.0, 230.0 / 384.0, 76.0 / 384.0, 1.0 / 384.0];
/// Averaged first-stage results per output sample at 2,000 per second.
const AVERAGE: usize = 15;
const KERNEL_LEN: usize = AVERAGE + SINC5.len() - 1;

/// Delay from the middle of the light a sample represents to its data-ready
/// edge, for the filter modelled here: 9 + 0.5 first-stage periods.
pub fn model_group_delay_s() -> f64 {
    let k = kernel();
    let mut num = 0.0;
    for (j, w) in k.iter().enumerate() {
        num += w * (j as f64 + 0.5);
    }
    num / SUBSTEP_HZ
}

fn kernel() -> [f64; KERNEL_LEN] {
    let mut k = [0.0; KERNEL_LEN];
    for m in 0..AVERAGE {
        for (i, b) in SINC5.iter().enumerate() {
            k[m + i] += b / AVERAGE as f64;
        }
    }
    k
}

// ---- random numbers ----------------------------------------------------------

/// SplitMix64: small, fast, good enough for a simulation, and identical on
/// every machine.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Uniform in [0, 1).
    pub fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Standard normal (Box–Muller).
    pub fn gauss(&mut self) -> f64 {
        let u1 = self.uniform().max(1e-300);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

// ---- configuration -------------------------------------------------------------

/// A fireball: a smooth rise and fall plus short flares.
#[derive(Clone, Debug)]
pub struct Fireball {
    /// Seconds after the start of the run when the smooth curve peaks.
    pub peak_at_s: f64,
    /// Photocurrent at the smooth peak, amperes.
    pub peak_amps: f64,
    /// Gaussian width of the rise and of the fall, seconds.
    pub rise_s: f64,
    pub fall_s: f64,
    /// Flares: (seconds after start, height as a fraction of the smooth peak,
    /// decay time constant in seconds).
    pub flares: Vec<(f64, f64, f64)>,
}

impl Fireball {
    /// A magnitude −12 class event: 0.1 µA at peak with two flares.
    pub fn standard(peak_at_s: f64) -> Self {
        Fireball {
            peak_at_s,
            peak_amps: 1e-7,
            rise_s: 0.35,
            fall_s: 0.5,
            flares: vec![(peak_at_s + 0.12, 1.5, 0.012), (peak_at_s + 0.45, 0.8, 0.02)],
        }
    }
    /// Photocurrent from the fireball alone at time `t` (seconds from start).
    pub fn amps(&self, t: f64) -> f64 {
        let dt = t - self.peak_at_s;
        let w = if dt < 0.0 { self.rise_s } else { self.fall_s };
        let mut i = self.peak_amps * (-0.5 * (dt / w).powi(2)).exp();
        for &(tf, h, tau) in &self.flares {
            let d = t - tf;
            if d > -0.05 {
                // 2 ms rise, exponential decay
                let rise = 1.0 / (1.0 + (-d / 0.002).exp());
                let decay = if d > 0.0 { (-d / tau).exp() } else { 1.0 };
                i += h * self.peak_amps * rise * decay;
            }
        }
        i
    }
}

#[derive(Clone, Debug)]
pub struct SimConfig {
    pub seed: u64,
    /// Length of the run in seconds.
    pub duration_s: f64,
    /// UTC second (since 1970) at which the run starts. The controller boots
    /// at a random fraction into this second.
    pub start_utc: i64,
    /// Night sky photocurrent, amperes, and its slow drift (fraction, period).
    pub sky_amps: f64,
    pub sky_drift: f64,
    pub sky_drift_period_s: f64,
    /// Mean photocurrent from flickering lamps, amperes (0 = none), and how
    /// deeply they flicker (0..1).
    pub lamp_amps: f64,
    pub lamp_depth: f64,
    /// Mains frequency (50 or 60 Hz) and how far it wanders (Hz).
    pub mains_hz: f64,
    pub mains_wander_hz: f64,
    pub fireball: Option<Fireball>,
    /// Log amplifier small-signal bandwidth at 1 nA, hertz. Rises with the
    /// square root of the current; falling edges are half as fast.
    pub logamp_bw_at_1na_hz: f64,
    /// Amplifier output noise per sample, volts RMS (about 180 µV,
    /// head-electronics.md 6.6) and converter noise (4.17 µV).
    pub amp_noise_v: f64,
    pub adc_noise_v: f64,
    /// Pico crystal error in parts per million (positive = fast) and the
    /// amplitude of a slow wander on top.
    pub crystal_ppm: f64,
    pub crystal_wander_ppm: f64,
    /// GPS pulse jitter, seconds RMS.
    pub pps_jitter_s: f64,
    /// Seconds (from start) during which the pulse is absent: (from, to).
    pub pps_missing: Vec<(f64, f64)>,
    /// Restart the controller at this time (watchdog reset); it comes back
    /// after `restart_gap_s`.
    pub restart_at_s: Option<f64>,
    pub restart_gap_s: f64,
    /// Converter stops delivering samples: (from, seconds).
    pub adc_stall: Option<(f64, f64)>,
    /// Samples lost through slow reading: (at, how many).
    pub overruns: Vec<(f64, u32)>,
    /// Chance per byte of being dropped / damaged on the USB link.
    pub byte_drop_prob: f64,
    pub byte_corrupt_prob: f64,
    /// Bursts of dropped bytes: (at, how many bytes).
    pub drop_bursts: Vec<(f64, usize)>,
    /// The HUB clock is wrong by this many whole seconds at start, and is
    /// corrected at `clock_fixed_at_s` (never, if None).
    pub host_clock_error_s: i64,
    pub clock_fixed_at_s: Option<f64>,
    /// USB delivery delay, seconds (minimum and random extra).
    pub usb_latency_min_s: f64,
    pub usb_latency_extra_s: f64,
}

impl SimConfig {
    /// A clean suburban night with a fireball 20 s in and 60 Hz lamps.
    pub fn standard(seed: u64) -> Self {
        SimConfig {
            seed,
            duration_s: 40.0,
            start_utc: 1_795_700_000, // 2026-11-26T13:33:20Z
            sky_amps: 8e-9,
            sky_drift: 0.05,
            sky_drift_period_s: 1800.0,
            lamp_amps: 2e-9,
            lamp_depth: 0.35,
            mains_hz: 60.0,
            mains_wander_hz: 0.01,
            fireball: Some(Fireball::standard(20.3)),
            logamp_bw_at_1na_hz: 7_500.0,
            amp_noise_v: 180e-6,
            adc_noise_v: 4.17e-6,
            crystal_ppm: 12.0,
            crystal_wander_ppm: 0.3,
            pps_jitter_s: 30e-9,
            pps_missing: vec![],
            restart_at_s: None,
            restart_gap_s: 1.7,
            adc_stall: None,
            overruns: vec![],
            byte_drop_prob: 0.0,
            byte_corrupt_prob: 0.0,
            drop_bursts: vec![],
            host_clock_error_s: 0,
            clock_fixed_at_s: None,
            usb_latency_min_s: 0.001,
            usb_latency_extra_s: 0.003,
        }
    }

    /// The standard night plus every fault the logger must survive.
    pub fn with_all_faults(mut self) -> Self {
        self.duration_s = self.duration_s.max(60.0);
        self.pps_missing = vec![(8.5, 12.2)];
        self.restart_at_s = Some(33.4);
        self.adc_stall = Some((44.0, 0.3));
        self.overruns = vec![(5.25, 3)];
        self.byte_drop_prob = 2e-5;
        self.byte_corrupt_prob = 2e-5;
        self.drop_bursts = vec![(15.02, 700)];
        self.host_clock_error_s = -3;
        self.clock_fixed_at_s = Some(25.0);
        self
    }
}

// ---- results -----------------------------------------------------------------

/// What really happened, for checking the logger.
#[derive(Clone, Debug, Default)]
pub struct BootTruth {
    pub boot_id: u32,
    /// Data-ready time of each sample counter value, seconds after
    /// `Truth::start_utc`; NaN for counters with no sample.
    pub drdy_s: Vec<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct FireballTruth {
    /// Seconds after start of the brightest moment of the light itself.
    pub peak_s: f64,
    pub peak_amps: f64,
    /// 10 % to 90 % rise time of the light (above the sky), seconds.
    pub rise_10_90_s: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Truth {
    pub start_utc: i64,
    pub boots: Vec<BootTruth>,
    pub group_delay_s: f64,
    pub pulses_sent: u32,
    pub fireball: Option<FireballTruth>,
    pub bytes_out: u64,
    pub bytes_dropped: u64,
    pub bytes_corrupted: u64,
}

impl Truth {
    /// True UTC (seconds after start) of the light a sample represents:
    /// data-ready time minus the converter's group delay.
    pub fn sample_time(&self, boot_id: u32, index: u64) -> Option<f64> {
        let b = self.boots.iter().find(|b| b.boot_id == boot_id)?;
        let t = *b.drdy_s.get(index as usize)?;
        if t.is_nan() {
            None
        } else {
            Some(t - self.group_delay_s)
        }
    }
}

/// A piece of the byte stream as the HUB would receive it.
pub struct Chunk<'a> {
    /// Arrival time by the HUB's (possibly wrong) clock, ns since 1970.
    pub arrival_ns: i64,
    /// Arrival time by true UTC, seconds after start (for pacing).
    pub true_s: f64,
    pub bytes: &'a [u8],
}

fn fireball_truth(fb: &Fireball) -> FireballTruth {
    let (mut peak_t, mut peak) = (0.0, 0.0);
    let t0 = fb.peak_at_s - 5.0 * fb.rise_s;
    let t1 = fb.peak_at_s + 5.0 * fb.fall_s;
    let step = 1e-5;
    let n = ((t1 - t0) / step) as usize;
    for i in 0..n {
        let t = t0 + i as f64 * step;
        let a = fb.amps(t);
        if a > peak {
            peak = a;
            peak_t = t;
        }
    }
    // rise: last crossing of 10 % and 90 % before the peak
    let (mut t10, mut t90) = (t0, t0);
    let mut i = ((peak_t - t0) / step) as usize;
    let mut found90 = false;
    while i > 0 {
        let t = t0 + i as f64 * step;
        let a = fb.amps(t);
        if !found90 && a < 0.9 * peak {
            t90 = t;
            found90 = true;
        }
        if a < 0.1 * peak {
            t10 = t;
            break;
        }
        i -= 1;
    }
    FireballTruth { peak_s: peak_t, peak_amps: peak, rise_10_90_s: t90 - t10 }
}

// ---- the run -------------------------------------------------------------------

struct Analog {
    v: f64,
    t: f64,
    ring: [f64; KERNEL_LEN],
    head: usize,
    lamp_phase: f64,
}

/// Run the simulation, handing each chunk of bytes to `sink` in order.
pub fn run(cfg: &SimConfig, sink: &mut dyn FnMut(&Chunk<'_>)) -> Truth {
    let mut rng = Rng::new(cfg.seed);
    let kern = kernel();
    let dt_sub = 1.0 / SUBSTEP_HZ;
    let rate = NOMINAL_RATE_MHZ as f64 / 1000.0;
    let tick_hz = NOMINAL_TICK_HZ as f64;
    let ticks_per_sample = tick_hz / rate;

    let mut truth = Truth {
        start_utc: cfg.start_utc,
        group_delay_s: model_group_delay_s(),
        fireball: cfg.fireball.as_ref().map(fireball_truth),
        ..Default::default()
    };

    let light = |t: f64, lamp_phase: f64| -> f64 {
        let sky = cfg.sky_amps
            * (1.0 + cfg.sky_drift * (2.0 * std::f64::consts::PI * t / cfg.sky_drift_period_s).sin());
        let lamp = if cfg.lamp_amps > 0.0 {
            let p = lamp_phase;
            cfg.lamp_amps
                * (1.0
                    + cfg.lamp_depth * (p.cos() + 0.3 * (2.0 * p + 0.7).cos() + 0.12 * (3.0 * p + 1.9).cos()
                        + 0.05 * (7.0 * p + 0.3).cos()))
        } else {
            0.0
        };
        let fb = cfg.fireball.as_ref().map_or(0.0, |f| f.amps(t));
        (sky + lamp + fb).max(1e-15)
    };
    let v_of = |i: f64| LOGAMP_V_REF + LOGAMP_SLOPE * (i / LOGAMP_I_REF).log10();
    let i_of = |v: f64| LOGAMP_I_REF * 10f64.powf((v - LOGAMP_V_REF) / LOGAMP_SLOPE);

    let mut an = Analog { v: v_of(light(-0.01, 0.0)), t: -0.01, ring: [0.0; KERNEL_LEN], head: 0, lamp_phase: 0.0 };
    let advance = |an: &mut Analog, to: f64| {
        while an.t + dt_sub <= to {
            an.t += dt_sub;
            let f_m = cfg.mains_hz + cfg.mains_wander_hz * (2.0 * std::f64::consts::PI * an.t / 37.0).sin();
            an.lamp_phase += 2.0 * std::f64::consts::PI * 2.0 * f_m * dt_sub;
            let target = v_of(light(an.t, an.lamp_phase));
            let i_now = i_of(an.v).max(1e-13);
            let mut bw = cfg.logamp_bw_at_1na_hz * (i_now / 1e-9).sqrt();
            if target < an.v {
                bw *= 0.5;
            }
            let bw = bw.min(4e6);
            let a = 1.0 - (-2.0 * std::f64::consts::PI * bw * dt_sub).exp();
            an.v += (target - an.v) * a;
            an.head = (an.head + 1) % KERNEL_LEN;
            an.ring[an.head] = an.v;
        }
    };
    // prime the filter ring
    for k in 0..KERNEL_LEN {
        an.ring[k] = an.v;
    }

    // byte stream state
    let mut out_buf: Vec<u8> = Vec::with_capacity(4096);
    let mut burst_pending: Vec<(f64, usize)> = cfg.drop_bursts.clone();
    burst_pending.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut burst_left = 0usize;

    // pulses
    let mut next_pulse: i64 = 1; // first whole second after start
    let pulse_true = |rng: &mut Rng, p: i64| p as f64 + cfg.pps_jitter_s * rng.gauss();
    let mut pulse_t = pulse_true(&mut rng, next_pulse);

    let eps_at = |t: f64| 1e-6 * (cfg.crystal_ppm + cfg.crystal_wander_ppm * (2.0 * std::f64::consts::PI * t / 900.0).sin());

    // boots
    let mut boot_start = rng.uniform() * 0.9; // controller powers up within the first second
    let mut first_boot = true;
    let mut overruns = cfg.overruns.clone();
    overruns.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut stall_done = false;

    'boots: loop {
        if boot_start >= cfg.duration_s {
            break;
        }
        let boot_id = (rng.next_u64() as u32) | 1;
        let cause = if first_boot { ResetCause::PowerOn } else { ResetCause::Watchdog };
        first_boot = false;
        let hello = Hello {
            firmware: [0, 1, 0],
            boot_id,
            reset_cause: cause,
            rate_mhz: NOMINAL_RATE_MHZ,
            tick_hz: NOMINAL_TICK_HZ,
            adc_regs: [0x32, 0x08, 0x00, 0xB0],
            clock_source: 0,
            measured_rate_mhz: 0,
        };
        let mut ctl: Controller<65536> = Controller::new(hello);
        let mut bt = BootTruth { boot_id, drdy_s: Vec::new() };
        // converter set-up takes ~50 ms after power-up, then samples start
        let mut t_drdy = boot_start + 0.05 + rng.uniform() * 0.0005;
        let mut index: u64 = 0;
        let mut last_drain = t_drdy;
        let stop_at = match cfg.restart_at_s {
            Some(r) if r > boot_start && truth.boots.is_empty() => r,
            _ => cfg.duration_s,
        };
        // pulses that fall before the first sample of this boot are not seen
        while pulse_t <= t_drdy {
            next_pulse += 1;
            pulse_t = pulse_true(&mut rng, next_pulse);
        }

        let mut emit = |ctl: &mut Controller<65536>, t: f64, rng: &mut Rng, truth: &mut Truth| {
            out_buf.clear();
            loop {
                let s = ctl.tx().peek();
                if s.is_empty() {
                    break;
                }
                let n = s.len();
                out_buf.extend_from_slice(s);
                ctl.tx().consume(n);
            }
            if out_buf.is_empty() {
                return;
            }
            truth.bytes_out += out_buf.len() as u64;
            // link damage
            if let Some(&(at, n)) = burst_pending.first() {
                if t >= at {
                    burst_left += n;
                    burst_pending.remove(0);
                }
            }
            let mut damaged: Vec<u8> = Vec::with_capacity(out_buf.len());
            for &b in out_buf.iter() {
                if burst_left > 0 {
                    burst_left -= 1;
                    truth.bytes_dropped += 1;
                    continue;
                }
                if cfg.byte_drop_prob > 0.0 && rng.uniform() < cfg.byte_drop_prob {
                    truth.bytes_dropped += 1;
                    continue;
                }
                if cfg.byte_corrupt_prob > 0.0 && rng.uniform() < cfg.byte_corrupt_prob {
                    truth.bytes_corrupted += 1;
                    damaged.push(b ^ (1 << (rng.next_u64() % 8)));
                    continue;
                }
                damaged.push(b);
            }
            let arrive = t + cfg.usb_latency_min_s + cfg.usb_latency_extra_s * rng.uniform();
            let clock_err = match cfg.clock_fixed_at_s {
                Some(fx) if arrive >= fx => 0,
                _ => cfg.host_clock_error_s,
            };
            let host_s = arrive + clock_err as f64;
            let arrival_ns = cfg.start_utc * 1_000_000_000 + (host_s * 1e9).round() as i64;
            sink(&Chunk { arrival_ns, true_s: arrive, bytes: &damaged });
        };

        loop {
            if t_drdy >= stop_at {
                // controller stops (watchdog reset) or the run ends
                let ms = ((t_drdy - boot_start) * 1000.0) as u64;
                if stop_at >= cfg.duration_s {
                    // end of the recording: send the partly filled block (a
                    // reset, by contrast, loses it, as on the real board)
                    ctl.flush();
                }
                ctl.tick(ms);
                emit(&mut ctl, t_drdy, &mut rng, &mut truth);
                truth.boots.push(bt);
                if stop_at < cfg.duration_s {
                    boot_start = stop_at + cfg.restart_gap_s;
                    continue 'boots;
                }
                break 'boots;
            }
            // converter stall
            if let Some((s, d)) = cfg.adc_stall {
                if !stall_done && t_drdy >= s {
                    stall_done = true;
                    let resume = s + d;
                    // the main loop notices after 20 ms, every loop until it recovers
                    let ms = ((s + 0.02 - boot_start) * 1000.0) as u64;
                    ctl.on_adc_stalled(((s + 0.02 - (t_drdy - 1.0 / rate)) * 1000.0) as u32);
                    ctl.tick(ms);
                    emit(&mut ctl, s + 0.02, &mut rng, &mut truth);
                    // pulses during the stall: the counter waits for the next
                    // data-ready edge, so the first one is captured late
                    let new_first = resume + 0.004 + rng.uniform() / rate;
                    let elapsed = new_first - (t_drdy - 1.0 / rate);
                    let skipped = ((elapsed * rate).round() as u64).saturating_sub(1);
                    for _ in 0..skipped {
                        bt.drdy_s.push(f64::NAN);
                    }
                    index += skipped;
                    t_drdy = new_first;
                    // keep analog model in step
                    advance(&mut an, t_drdy - 0.001);
                    last_drain = t_drdy;
                    continue;
                }
            }
            advance(&mut an, t_drdy);
            // converter output: filter over the ring, newest first
            let mut v = 0.0;
            for (j, w) in kern.iter().enumerate() {
                let idx = (an.head + KERNEL_LEN - j) % KERNEL_LEN;
                v += w * an.ring[idx];
            }
            v += cfg.amp_noise_v * rng.gauss() + cfg.adc_noise_v * rng.gauss();
            let raw = (v / VOLTS_FULL_SCALE * COUNTS_FULL_SCALE).round().clamp(-8_388_608.0, 8_388_607.0) as i32;

            // pulse captured at this data-ready edge?
            let mut pulses_here = 0;
            while pulse_t <= t_drdy {
                let p = next_pulse;
                let missing = cfg.pps_missing.iter().any(|&(a, b)| (p as f64) >= a && (p as f64) < b);
                if !missing && pulses_here == 0 {
                    let eps = eps_at(t_drdy);
                    let lead = ((t_drdy - pulse_t) * tick_hz * (1.0 + eps)).round().max(0.0);
                    let lead_ticks = lead.min(u32::MAX as f64) as u32;
                    let valid = lead <= 2.0 * ticks_per_sample;
                    ctl.on_pps(index, lead_ticks, valid);
                    truth.pulses_sent += 1;
                    pulses_here += 1;
                }
                next_pulse += 1;
                pulse_t = pulse_true(&mut rng, next_pulse);
            }

            // slow reading: samples lost
            if let Some(&(at, n)) = overruns.first() {
                if t_drdy >= at {
                    overruns.remove(0);
                    ctl.on_lost(index, n);
                    for _ in 0..n {
                        bt.drdy_s.push(f64::NAN);
                        let eps = eps_at(t_drdy);
                        t_drdy += 1.0 / (rate * (1.0 + eps));
                        index += 1;
                    }
                    advance(&mut an, t_drdy);
                }
            }

            bt.drdy_s.push(t_drdy);
            ctl.on_sample(index, raw);
            index += 1;
            let ms = ((t_drdy - boot_start) * 1000.0) as u64;
            ctl.tick(ms);
            // USB takes data every millisecond
            if t_drdy - last_drain >= 0.001 {
                emit(&mut ctl, t_drdy, &mut rng, &mut truth);
                last_drain = t_drdy;
            }
            let eps = eps_at(t_drdy);
            t_drdy += 1.0 / (rate * (1.0 + eps));
        }
    }
    truth
}

/// Run the simulation and return the bytes as a capture file (header plus
/// time-stamped chunks).
pub fn run_to_capture(cfg: &SimConfig) -> (Vec<u8>, Truth) {
    let mut out = Vec::from(&capture::CAPTURE_MAGIC[..]);
    let truth = run(cfg, &mut |c| {
        out.extend_from_slice(&capture::record_header(c.arrival_ns, c.bytes.len() as u32));
        out.extend_from_slice(c.bytes);
    });
    (out, truth)
}

/// Run the simulation and return only the raw bytes.
pub fn run_to_raw(cfg: &SimConfig) -> (Vec<u8>, Truth) {
    let mut out = Vec::new();
    let truth = run(cfg, &mut |c| out.extend_from_slice(c.bytes));
    (out, truth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lm_proto::{Decoder, Packet};

    #[test]
    fn same_seed_same_bytes_and_different_seed_differs() {
        let mut c = SimConfig::standard(5);
        c.duration_s = 3.0;
        let (a, _) = run_to_raw(&c);
        let (b, _) = run_to_raw(&c);
        assert_eq!(a, b);
        c.seed = 6;
        let (d, _) = run_to_raw(&c);
        assert_ne!(a, d);
    }

    #[test]
    fn stream_decodes_cleanly_at_2000_per_second() {
        let mut c = SimConfig::standard(1);
        c.duration_s = 5.0;
        let (bytes, truth) = run_to_raw(&c);
        let mut d = Decoder::new();
        let (mut samples, mut pps) = (0usize, 0usize);
        d.feed(&bytes, |f| match f.packet().unwrap() {
            Packet::Samples(s) => samples += s.len(),
            Packet::Pps(_) => pps += 1,
            _ => {}
        });
        assert_eq!(d.stats().crc_errors, 0);
        assert!((samples as f64 - 2000.0 * (5.0 - 0.05 - 0.9)).abs() < 2000.0, "{samples}");
        assert!(pps >= 3 && pps <= 5, "{pps}");
        assert_eq!(truth.pulses_sent as usize, pps);
    }

    #[test]
    fn group_delay_of_modelled_filter() {
        // 15-point average (centre 7) plus sinc5 (centre 2) plus half a step
        assert!((model_group_delay_s() - 9.5 / 30_000.0).abs() < 1e-12);
    }

    #[test]
    fn fireball_truth_is_sane() {
        let f = fireball_truth(&Fireball::standard(10.0));
        assert!(f.peak_amps > 1e-7);
        assert!(f.rise_10_90_s > 0.0 && f.rise_10_90_s < 1.0);
    }
}

/// A pseudo-terminal: the "controller" side is written by the simulator,
/// the other side looks like a serial port to lm-host.
pub mod pty {
    use std::fs::File;
    use std::io::Write;
    use std::os::fd::FromRawFd;

    pub struct Pty {
        master: File,
        _slave: File,
        /// The device name to give lm-host, e.g. /dev/pts/5.
        pub path: String,
    }

    impl Write for Pty {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.master.write(buf)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            self.master.flush()
        }
    }

    pub fn open() -> Result<Pty, String> {
        let mut master: libc::c_int = -1;
        let mut slave: libc::c_int = -1;
        let mut name = [0 as libc::c_char; 256];
        // SAFETY: openpty writes two descriptors and the device name into the
        // buffers we pass; the name buffer is 256 bytes, larger than any
        // /dev/pts path.
        let r = unsafe {
            libc::openpty(&mut master, &mut slave, name.as_mut_ptr(), std::ptr::null(), std::ptr::null())
        };
        if r != 0 {
            return Err(format!("cannot create a pseudo-terminal: {}", std::io::Error::last_os_error()));
        }
        // Raw mode, so bytes pass through unchanged.
        // SAFETY: `slave` is a valid descriptor just returned by openpty, and
        // `t` is a plain C struct filled by tcgetattr before use.
        unsafe {
            let mut t: libc::termios = std::mem::zeroed();
            if libc::tcgetattr(slave, &mut t) == 0 {
                libc::cfmakeraw(&mut t);
                libc::tcsetattr(slave, libc::TCSANOW, &t);
            }
        }
        // SAFETY: the name is NUL-terminated by openpty.
        let path = unsafe { std::ffi::CStr::from_ptr(name.as_ptr()) }.to_string_lossy().to_string();
        // SAFETY: both descriptors are open and owned by nobody else; File
        // takes ownership and closes them on drop.
        let (m, s) = unsafe { (File::from_raw_fd(master), File::from_raw_fd(slave)) };
        Ok(Pty { master: m, _slave: s, path })
    }
}
