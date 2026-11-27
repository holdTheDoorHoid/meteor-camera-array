//! Turns the controller's packets into time-stamped records.
//!
//! How a sample gets its UTC time:
//!
//! 1. Each pulse record says which sample first followed the pulse and by how
//!    much, so the pulse's position on the sample counter is known to a few
//!    hundredths of a nanosecond-scale tick: `pos = index − lead / ticks_per_sample`.
//! 2. The pulse marks the start of a UTC second, but not which second. The
//!    number comes from the HUB's clock: the arrival times of packets give
//!    "UTC ≈ index / rate + offset"; the smallest recent offset is used (the
//!    least delayed packet), and the pulse's second is that estimate rounded.
//!    Once one pulse is numbered, later pulses are numbered by counting
//!    seconds of samples from it. If the clock and the count disagree for
//!    three pulses running, the clock is believed (it was stepped, typically
//!    by chrony at start-up) and a `clock_step` event is written.
//! 3. Samples between two pulses are spaced evenly between them. Each `lm`
//!    block holds the samples from one pulse to the next, so blocks line up
//!    with UTC seconds. The time written is the first sample's data-ready
//!    time minus the converter's group delay.
//! 4. If a pulse is missing, its position is predicted from the last known
//!    alignment (or interpolated once a later pulse arrives) and the block is
//!    flagged `"pps":"missing"`. With no pulse at all, positions come from
//!    the clock estimate alone and blocks are flagged `"pps":"none"`.

use std::collections::VecDeque;

use lm_proto::packet::{
    FaultCode, Packet, PPS_FLAG_LEAD_INVALID, PPS_FLAG_TOO_SOON, STATUS_ADC_OK, STATUS_PPS_OK,
};
use lm_proto::{Decoder, DecoderStats, PROTOCOL_VERSION};

use crate::record::{Event, LmBlock, LmPps, LmStatus, PpsFlag, Record};
use crate::timefmt::Utc;

/// Seconds of data past an expected pulse before declaring it missing.
const PULSE_WAIT_S: f64 = 0.3;
/// Seconds of data with no pulse at all before falling back to the clock.
const NO_PULSE_FALLBACK_S: f64 = 3.0;
/// Window for the "least delayed packet" clock estimate, seconds.
const OFFSET_WINDOW_S: f64 = 3.0;
/// Consecutive disagreements before the clock is believed over the count.
const RELABEL_AFTER: u32 = 3;
/// A pulse more than this many samples from a whole number of seconds after
/// the previous one is rejected as noise.
const PULSE_TOLERANCE_SAMPLES: f64 = 2.0;

/// Where arrival times come from.
#[derive(Clone, Copy, Debug)]
pub enum ClockSource {
    /// Each chunk of bytes comes with the HUB clock reading at arrival.
    Arrival,
    /// No arrival times (raw recording): pretend the stream started at this
    /// UTC time and ran at the nominal rate.
    Synthetic(Utc),
}

#[derive(Clone, Debug)]
pub struct LoggerConfig {
    /// Converter group delay subtracted from data-ready times, seconds.
    pub group_delay_s: f64,
    pub clock: ClockSource,
    /// Write an `lm_status` record at most this often (seconds), and also
    /// whenever the controller's health flags change.
    pub status_every_s: f64,
}

impl Default for LoggerConfig {
    fn default() -> Self {
        LoggerConfig { group_delay_s: DEFAULT_GROUP_DELAY_S, clock: ClockSource::Arrival, status_every_s: 60.0 }
    }
}

/// Converter group delay at 2,000 samples per second: the fifth-order sinc
/// stage (centre 2.5 first-stage periods) plus the 15-point average (centre
/// 7 periods) at 30 kHz, = 9.5 / 30 000 s. Derived from the filter
/// description in the ADS1256 datasheet (SBAS288K pp. 18–20); a bench
/// measurement must replace it.
pub const DEFAULT_GROUP_DELAY_S: f64 = 9.5 / 30_000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum BKind {
    Measured,
    Predicted,
    Clock,
}

#[derive(Clone, Copy, Debug)]
struct Boundary {
    label: i64,
    pos: f64,
    kind: BKind,
}

#[derive(Clone, Copy, Debug)]
struct Pulse {
    label: i64,
    pos: f64,
}

struct Session {
    boot: Option<u32>,
    rate_nom: f64,
    tick_hz: f64,
    first_index: Option<u64>,
    /// samples[k] has counter `base + k`; None = lost.
    base: u64,
    samples: VecDeque<Option<i32>>,
    next_index: u64,
    /// (arrival seconds, arrival − index/rate) for recent sample packets.
    offsets: VecDeque<(f64, f64)>,
    pulses: VecDeque<Pulse>,
    disagree: u32,
    cur: Option<Boundary>,
    /// Counter values where the converter stopped or came back.
    adc_gaps: Vec<u64>,
    last_status_flags: Option<u8>,
    last_status_t: f64,
}

impl Session {
    fn new(boot: Option<u32>) -> Session {
        Session {
            boot,
            rate_nom: 2000.0,
            tick_hz: lm_proto::NOMINAL_TICK_HZ as f64,
            first_index: None,
            base: 0,
            samples: VecDeque::new(),
            next_index: 0,
            offsets: VecDeque::new(),
            pulses: VecDeque::new(),
            disagree: 0,
            cur: None,
            adc_gaps: Vec::new(),
            last_status_flags: None,
            last_status_t: f64::NEG_INFINITY,
        }
    }

    fn ticks_per_sample(&self) -> f64 {
        self.tick_hz / self.rate_nom
    }

    /// Clock offset: UTC ≈ index / rate_nom + offset.
    fn offset(&self) -> Option<f64> {
        self.offsets.iter().map(|o| o.1).reduce(f64::min)
    }

    fn rate_est(&self) -> f64 {
        let (Some(a), Some(b)) = (self.pulses.front(), self.pulses.back()) else {
            return self.rate_nom;
        };
        if b.label > a.label {
            let r = (b.pos - a.pos) / (b.label - a.label) as f64;
            if (r / self.rate_nom - 1.0).abs() < 0.01 {
                return r;
            }
        }
        self.rate_nom
    }

    /// UTC of a (fractional) counter position, from the best information
    /// available.
    fn time_of(&self, pos: f64) -> Option<Utc> {
        let r = self.rate_est();
        if let Some(p) = self.pulses.iter().rev().find(|p| p.pos <= pos).or(self.pulses.front()) {
            return Some(Utc::new(p.label, 0.0).add((pos - p.pos) / r));
        }
        let o = self.offset()?;
        let w = o.floor();
        Some(Utc::new(w as i64, 0.0).add(pos / self.rate_nom + (o - w)))
    }

    fn short_boot(&self) -> String {
        match self.boot {
            Some(b) => format!("{b:08x}"),
            None => "unknown".into(),
        }
    }
}

/// The logger: feed it bytes, collect records.
pub struct Logger {
    cfg: LoggerConfig,
    decoder: Decoder,
    session: Session,
    last_seq: Option<u16>,
    last_arrival: Option<f64>,
    reported_stats: DecoderStats,
    /// Samples counted in earlier sessions (for synthetic arrival times).
    synthetic_base: f64,
    version_warned: bool,
    out: Vec<Record>,
}

impl Logger {
    pub fn new(cfg: LoggerConfig) -> Logger {
        Logger {
            cfg,
            decoder: Decoder::new(),
            session: Session::new(None),
            last_seq: None,
            last_arrival: None,
            reported_stats: DecoderStats::default(),
            synthetic_base: 0.0,
            version_warned: false,
            out: Vec::new(),
        }
    }

    pub fn decoder_stats(&self) -> DecoderStats {
        self.decoder.stats()
    }

    /// Feed received bytes. `arrival` is the HUB clock when they arrived
    /// (ignored with a synthetic clock). Returns the records now complete.
    pub fn feed(&mut self, arrival: Option<Utc>, bytes: &[u8]) -> Vec<Record> {
        let mut frames: Vec<(u8, u8, u16, Vec<u8>)> = Vec::new();
        self.decoder.feed(bytes, |f| frames.push((f.version, f.kind, f.seq, f.payload.to_vec())));
        let arrival_s = arrival.map(|a| a.as_f64());
        for (version, kind, seq, payload) in frames {
            self.on_frame(arrival_s, version, kind, seq, &payload);
        }
        self.report_damage();
        std::mem::take(&mut self.out)
    }

    /// End of input: write out everything still held.
    pub fn finish(&mut self) -> Vec<Record> {
        self.emit_ready(true);
        self.report_damage();
        std::mem::take(&mut self.out)
    }

    fn event_time(&self, index: Option<u64>) -> Utc {
        if let Some(i) = index {
            if let Some(t) = self.session.time_of(i as f64) {
                return t;
            }
        }
        match self.last_arrival {
            Some(a) => {
                let w = a.floor();
                Utc::new(w as i64, a - w)
            }
            None => Utc::now(),
        }
    }

    fn event(&mut self, index: Option<u64>, kind: &str, detail: Option<i64>, message: String) {
        let t = self.event_time(index);
        self.out.push(Record::Event(Event {
            t,
            kind: kind.to_string(),
            boot: self.session.boot,
            sample: index,
            detail,
            message,
        }));
    }

    fn report_damage(&mut self) {
        let s = self.decoder.stats();
        let r = self.reported_stats;
        if s.crc_errors + s.bad_headers > r.crc_errors + r.bad_headers || s.bytes_skipped > r.bytes_skipped {
            let skipped = s.bytes_skipped - r.bytes_skipped;
            let bad = (s.crc_errors + s.bad_headers) - (r.crc_errors + r.bad_headers);
            self.reported_stats = s;
            self.event(
                None,
                "stream_damaged",
                Some(skipped as i64),
                format!("{skipped} bytes thrown away while resynchronising ({bad} damaged frames)"),
            );
        }
    }

    fn on_frame(&mut self, arrival: Option<f64>, version: u8, kind: u8, seq: u16, payload: &[u8]) {
        if version != PROTOCOL_VERSION {
            if !self.version_warned {
                self.version_warned = true;
                self.event(
                    None,
                    "version_mismatch",
                    Some(version as i64),
                    format!(
                        "controller speaks protocol version {version}, this program understands {PROTOCOL_VERSION}; \
                         its packets are ignored. Update lm-host or the firmware."
                    ),
                );
            }
            return;
        }
        let packet = match lm_proto::packet::parse(kind, payload) {
            Ok(p) => p,
            Err(e) => {
                self.event(None, "bad_packet", Some(kind as i64), format!("packet could not be read: {e:?}"));
                return;
            }
        };
        // Arrival time for this packet.
        let arrival = match self.cfg.clock {
            ClockSource::Arrival => arrival,
            ClockSource::Synthetic(start) => match packet {
                Packet::Samples(s) => Some(
                    start.as_f64()
                        + (self.synthetic_base + (s.first_index + s.len() as u64) as f64) / self.session.rate_nom
                        + 0.002,
                ),
                _ => self.last_arrival,
            },
        };
        if let Some(a) = arrival {
            self.last_arrival = Some(a);
        }

        // Restart detection by Hello.
        let mut new_boot = false;
        if let Packet::Hello(h) = packet {
            match self.session.boot {
                Some(b) if b != h.boot_id => {
                    self.restart(Some(h.boot_id), h.reset_cause.name());
                    new_boot = true;
                }
                None if self.session.first_index.is_some() && self.last_seq.is_some_and(|s| seq < s && s - seq > 16) => {
                    // counter and sequence went backwards before we knew the boot id
                    self.restart(Some(h.boot_id), h.reset_cause.name());
                    new_boot = true;
                }
                _ => {}
            }
            if self.session.boot.is_none() {
                self.session.boot = Some(h.boot_id);
            }
            if h.rate_mhz > 0 {
                self.session.rate_nom = h.rate_mhz as f64 / 1000.0;
            }
            if h.tick_hz > 0 {
                self.session.tick_hz = h.tick_hz as f64;
            }
            if h.clock_source != 0 && self.session.first_index.is_none() {
                self.event(None, "converter_own_clock", None,
                    "controller reports the converter runs from its own crystal; timing still works but relies on per-second pulse records".into());
            }
        }
        // Lost packets from sequence gaps.
        if let Some(last) = self.last_seq {
            let gap = seq.wrapping_sub(last.wrapping_add(1));
            if !new_boot && gap > 0 && gap < 30_000 {
                self.event(None, "packets_lost", Some(gap as i64), format!("{gap} packets missing (sequence gap)"));
            }
        }
        self.last_seq = Some(seq);

        match packet {
            Packet::Hello(_) => {}
            Packet::Samples(s) => self.on_samples(arrival, s.first_index, &s.iter().collect::<Vec<_>>()),
            Packet::Pps(p) => self.on_pps(arrival, p.sample_index, p.lead_ticks, p.flags, p.pps_count),
            Packet::Status(st) => self.on_status(st),
            Packet::Fault(f) => self.on_fault(f.code, f.at_sample, f.detail),
        }
        self.emit_ready(false);
    }

    fn restart(&mut self, new_boot: Option<u32>, cause: &str) {
        self.emit_ready(true);
        let old = self.session.short_boot();
        self.synthetic_base += self.session.next_index as f64;
        let rate = self.session.rate_nom;
        let tick = self.session.tick_hz;
        self.session = Session::new(new_boot);
        self.session.rate_nom = rate;
        self.session.tick_hz = tick;
        self.last_seq = None;
        let new = self.session.short_boot();
        self.event(
            None,
            "controller_restart",
            None,
            format!("controller restarted (was boot {old}, now {new}, cause {cause}); sample counter starts again"),
        );
    }

    fn on_samples(&mut self, arrival: Option<f64>, first: u64, values: &[i32]) {
        let n = values.len() as u64;
        if n == 0 {
            return;
        }
        let s = &mut self.session;
        if s.first_index.is_some() && first + 10 < s.next_index && first + n <= s.next_index {
            // Counter went backwards without a Hello: restart.
            self.restart(None, "unknown (counter went backwards)");
        }
        let s = &mut self.session;
        if s.first_index.is_none() {
            s.first_index = Some(first);
            s.base = first;
            s.next_index = first;
        }
        if first + n <= s.next_index {
            return; // duplicate
        }
        let skip = s.next_index.saturating_sub(first) as usize;
        if first > s.next_index {
            for _ in s.next_index..first {
                s.samples.push_back(None);
            }
        }
        for &v in &values[skip..] {
            s.samples.push_back(Some(v));
        }
        s.next_index = first + n;
        if let Some(a) = arrival {
            let v = a - (first + n - 1) as f64 / s.rate_nom;
            s.offsets.push_back((a, v));
            while s.offsets.front().is_some_and(|o| a - o.0 > OFFSET_WINDOW_S) {
                s.offsets.pop_front();
            }
        }
    }

    fn on_pps(&mut self, arrival: Option<f64>, index: u64, lead_ticks: u32, flags: u8, count: u32) {
        let gd_ms = self.cfg.group_delay_s * 1000.0;
        let s = &self.session;
        if flags & (PPS_FLAG_LEAD_INVALID | PPS_FLAG_TOO_SOON) != 0 {
            let why = if flags & PPS_FLAG_TOO_SOON != 0 { "came too soon after the previous one" } else { "could not be timed (converter paused)" };
            self.event(Some(index), "pps_rejected", Some(count as i64), format!("pulse {count} not used: it {why}"));
            return;
        }
        let tps = s.ticks_per_sample();
        let frac = lead_ticks as f64 / tps;
        let pos = index as f64 - frac;
        // Second number from the clock.
        let t_est = match s.offset() {
            Some(o) => Some(pos / s.rate_nom + o),
            None => arrival.map(|a| a - 0.005),
        };
        let Some(t_est) = t_est else { return };
        let label_clock = t_est.round() as i64;
        let mut label = label_clock;
        let mut how = "clock";
        if let Some(prev) = s.pulses.back().copied() {
            let r = s.rate_est();
            let dn = (pos - prev.pos) / r;
            let n = dn.round();
            if n < 1.0 || (dn - n).abs() * r > PULSE_TOLERANCE_SAMPLES {
                self.event(
                    Some(index),
                    "pps_rejected",
                    Some(count as i64),
                    format!("pulse {count} is {:.3} s after the previous one, not a whole number of seconds; ignored", dn),
                );
                return;
            }
            let label_chain = prev.label + n as i64;
            if label_chain == label_clock {
                self.session.disagree = 0;
                label = label_chain;
                how = "count";
            } else {
                self.session.disagree += 1;
                if self.session.disagree >= RELABEL_AFTER {
                    let delta = label_clock - label_chain;
                    self.session.disagree = 0;
                    for p in self.session.pulses.iter_mut() {
                        p.label += delta;
                    }
                    if let Some(c) = self.session.cur.as_mut() {
                        c.label += delta;
                    }
                    label = label_clock;
                    how = "clock_step";
                    self.event(
                        Some(index),
                        "clock_step",
                        Some(delta),
                        format!(
                            "the HUB clock and the pulse count disagree by {delta} s for {RELABEL_AFTER} pulses running; \
                             trusting the clock from here on. Records written in the last few minutes may be {} s off.",
                            -delta
                        ),
                    );
                } else {
                    label = label_chain;
                    how = "count";
                }
            }
        }
        let s = &mut self.session;
        if s.pulses.back().is_none_or(|p| p.label < label) {
            s.pulses.push_back(Pulse { label, pos });
        }
        while s.pulses.len() > 2 && s.pulses.back().unwrap().label - s.pulses.front().unwrap().label > 60 {
            s.pulses.pop_front();
        }
        let rate = s.rate_est();
        let after_ms = (1.0 - frac) / s.rate_nom * 1000.0;
        self.out.push(Record::LmPps(LmPps {
            t: Utc::new(label, 0.0),
            boot: s.boot,
            pps_count: count,
            sample: index.saturating_sub(1),
            after_ms,
            lead_us: lead_ticks as f64 / s.tick_hz * 1e6,
            pos,
            rate_meas: rate,
            numbered_by: how,
            group_delay_ms: gd_ms,
        }));
    }

    fn on_status(&mut self, st: lm_proto::Status) {
        let t = self.event_time(Some(st.next_index.saturating_sub(1)));
        let s = &mut self.session;
        let changed = s.last_status_flags != Some(st.flags);
        if changed || t.as_f64() - s.last_status_t >= self.cfg.status_every_s {
            s.last_status_flags = Some(st.flags);
            s.last_status_t = t.as_f64();
            self.out.push(Record::Status(LmStatus {
                t,
                boot: s.boot,
                uptime_s: st.uptime_ms as f64 / 1000.0,
                next_sample: st.next_index,
                samples_lost: st.samples_lost,
                packets_dropped: st.packets_dropped,
                pps_count: st.pps_count,
                faults: st.faults,
                adc_ok: st.flags & STATUS_ADC_OK != 0,
                pps_ok: st.flags & STATUS_PPS_OK != 0,
                samples_last_second: st.samples_last_second,
            }));
        }
    }

    fn on_fault(&mut self, code: FaultCode, at: u64, detail: u32) {
        let msg = match code {
            FaultCode::AdcNotReady => format!("converter stopped delivering samples ({detail} ms without data-ready)"),
            FaultCode::AdcRecovered => "converter delivering samples again".to_string(),
            FaultCode::Overrun => format!("{detail} samples lost in the controller (read too late)"),
            FaultCode::PpsMissing => format!("no GPS pulse for {detail} ms; timing continues on the last alignment"),
            FaultCode::PpsRestored => "GPS pulse is back".to_string(),
            FaultCode::OutputDropped => format!("controller threw away {detail} packets because the HUB did not read in time"),
            FaultCode::AdcConfigMismatch => format!("converter registers read back wrong (0x{detail:08x}); check wiring"),
            FaultCode::WatchdogReset => "the controller's previous run ended in a watchdog reset".to_string(),
            FaultCode::PpsGlitch => format!("a pulse came only {detail} samples after the previous one (noise on the pulse line?)"),
            FaultCode::Unknown => format!("unknown fault code from a newer controller (detail {detail})"),
        };
        if matches!(code, FaultCode::AdcNotReady | FaultCode::AdcRecovered) {
            self.session.adc_gaps.push(at);
        }
        self.event(Some(at), code.name(), Some(detail as i64), msg);
    }

    // ---- block emission -------------------------------------------------------

    fn try_init(&mut self, finishing: bool) {
        let s = &mut self.session;
        let Some(first) = s.first_index else { return };
        if let Some(p) = s.pulses.front().copied() {
            // Seconds before the first pulse are placed by counting back from
            // it; wait for a second pulse so the count uses the measured rate.
            if s.pulses.len() < 2 && !finishing && (s.next_index as f64) < p.pos + (1.0 + PULSE_WAIT_S) * s.rate_nom {
                return;
            }
            let r = s.rate_est();
            let n_back = ((p.pos - first as f64) / r).ceil().max(0.0) as i64;
            s.cur = Some(Boundary {
                label: p.label - n_back,
                pos: p.pos - n_back as f64 * r,
                kind: if n_back == 0 { BKind::Measured } else { BKind::Predicted },
            });
        } else if finishing || s.next_index as f64 >= first as f64 + NO_PULSE_FALLBACK_S * s.rate_nom {
            let Some(o) = s.offset() else { return };
            let t_first = first as f64 / s.rate_nom + o;
            let label = t_first.floor() as i64;
            s.cur = Some(Boundary { label, pos: (label as f64 - o) * s.rate_nom, kind: BKind::Clock });
            let msg = format!("no GPS pulse in the first {NO_PULSE_FALLBACK_S} s of data; times come from the HUB clock alone (a few ms) until one arrives");
            self.event(Some(first), "no_pps", None, msg);
        }
    }

    fn next_boundary(&self, cur: Boundary, finishing: bool) -> Option<Boundary> {
        let s = &self.session;
        let want = cur.label + 1;
        if let Some(p) = s.pulses.iter().find(|p| p.label == want) {
            // wait until every sample of the second has arrived (the pulse
            // record travels ahead of the samples around it)
            if finishing || s.next_index as f64 >= p.pos.ceil() {
                return Some(Boundary { label: want, pos: p.pos, kind: BKind::Measured });
            }
            return None;
        }
        let r = s.rate_est();
        let (pos, kind) = if let Some(later) = s.pulses.iter().find(|p| p.label > want) {
            // interpolate towards a later measured pulse
            (cur.pos + (later.pos - cur.pos) / (later.label - cur.label) as f64, BKind::Predicted)
        } else if s.pulses.is_empty() {
            match s.offset() {
                Some(o) => ((want as f64 - o) * s.rate_nom, BKind::Clock),
                None => (cur.pos + r, BKind::Clock),
            }
        } else {
            (cur.pos + r, BKind::Predicted)
        };
        let have = s.next_index as f64;
        if have > pos + PULSE_WAIT_S * r || (finishing && have > cur.pos.ceil()) {
            Some(Boundary { label: want, pos, kind })
        } else {
            None
        }
    }

    fn emit_ready(&mut self, finishing: bool) {
        loop {
            if self.session.cur.is_none() {
                self.try_init(finishing);
            }
            let Some(cur) = self.session.cur else { return };
            let Some(next) = self.next_boundary(cur, finishing) else { return };
            // Remember that this pulse was predicted, once per gap.
            if !finishing && next.kind == BKind::Predicted && cur.kind == BKind::Measured && !self.session.pulses.is_empty() {
                let idx = next.pos.max(0.0).ceil() as u64;
                self.event(Some(idx), "pps_predicted", Some(next.label), "pulse missing; its position predicted from the last known alignment".into());
            }
            self.emit_block(cur, next);
            self.session.cur = Some(next);
            if finishing && self.session.next_index as f64 <= next.pos.ceil() {
                return;
            }
        }
    }

    fn emit_block(&mut self, a: Boundary, b: Boundary) {
        let s = &mut self.session;
        let first = s.first_index.unwrap_or(0);
        let start = (a.pos.ceil().max(first as f64) as u64).max(s.base);
        let end = (b.pos.ceil().max(0.0) as u64).min(s.next_index);
        // throw away anything before the block start (already written or
        // before the session's first second)
        while s.base < start && !s.samples.is_empty() {
            s.samples.pop_front();
            s.base += 1;
        }
        if s.samples.is_empty() {
            s.base = s.base.max(start);
        }
        if end <= start {
            return;
        }
        let count = (end - start) as usize;
        let take = count.min(s.samples.len());
        let raw: Vec<Option<i32>> = s.samples.drain(..take).collect();
        s.base += take as u64;
        let rate_local = (b.pos - a.pos) / (b.label - a.label).max(1) as f64;
        let t = Utc::new(a.label, 0.0).add((start as f64 - a.pos) / rate_local - self.cfg.group_delay_s);
        let pps = match (a.kind, b.kind) {
            (BKind::Clock, _) | (_, BKind::Clock) => PpsFlag::None,
            (BKind::Measured, BKind::Measured) => PpsFlag::Ok,
            _ => PpsFlag::Missing,
        };
        let lost = raw.iter().filter(|v| v.is_none()).count() as u32;
        let adc_gap = s.adc_gaps.iter().any(|&g| g >= start && g < end);
        self.out.push(Record::Lm(LmBlock {
            t,
            second: a.label,
            boot: s.boot,
            n0: start,
            rate_meas: rate_local,
            pps,
            lost,
            adc_gap,
            raw,
        }));
    }
}
