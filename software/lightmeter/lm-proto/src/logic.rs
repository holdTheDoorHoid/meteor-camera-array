//! What the controller does with each event, independent of the hardware.
//!
//! The firmware's interrupt handler only reads the converter and the pulse
//! counter and hands the results to [`Controller`]; everything that decides
//! what goes on the wire lives here, so it is the same code in the firmware
//! and in the simulator, and it is tested on an ordinary computer.

use crate::frame::encode_frame;
use crate::packet::{
    write_samples, Fault, FaultCode, Hello, Kind, PpsCapture, Status, PPS_FLAG_LEAD_INVALID,
    PPS_FLAG_TOO_SOON, STATUS_ADC_OK, STATUS_BACKLOG, STATUS_PPS_OK,
};
use crate::{MAX_FRAME, MAX_PAYLOAD, SAMPLES_PER_PACKET};

// ---- output queue -----------------------------------------------------------

/// Byte ring buffer holding whole frames until USB takes them. A frame is
/// either queued whole or not at all, so the HUB never receives half a frame
/// because the queue was full.
pub struct TxQueue<const N: usize> {
    buf: [u8; N],
    head: usize,
    len: usize,
}

impl<const N: usize> Default for TxQueue<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> TxQueue<N> {
    pub const fn new() -> Self {
        TxQueue { buf: [0; N], head: 0, len: 0 }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn free(&self) -> usize {
        N - self.len
    }
    /// Queue all of `data`, or nothing if it does not fit.
    pub fn push(&mut self, data: &[u8]) -> bool {
        if data.len() > self.free() {
            return false;
        }
        for &b in data {
            let i = (self.head + self.len) % N;
            self.buf[i] = b;
            self.len += 1;
        }
        true
    }
    /// The longest run of queued bytes that is contiguous in memory.
    pub fn peek(&self) -> &[u8] {
        let end = (self.head + self.len).min(N);
        &self.buf[self.head..end]
    }
    /// Mark `n` bytes from the front as sent.
    pub fn consume(&mut self, n: usize) {
        let n = n.min(self.len);
        self.head = (self.head + n) % N;
        self.len -= n;
        if self.len == 0 {
            self.head = 0;
        }
    }
}

// ---- interrupt-to-main-loop queue ---------------------------------------------

/// Fixed-size first-in first-out queue with no heap, for handing events
/// from the data-ready interrupt to the main loop.
pub struct Ring<T: Copy, const N: usize> {
    buf: [Option<T>; N],
    head: usize,
    len: usize,
}

impl<T: Copy, const N: usize> Default for Ring<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy, const N: usize> Ring<T, N> {
    pub const fn new() -> Self {
        Ring { buf: [None; N], head: 0, len: 0 }
    }
    /// Add an item; false if the queue is full (the item is not stored).
    pub fn push(&mut self, v: T) -> bool {
        if self.len == N {
            return false;
        }
        self.buf[(self.head + self.len) % N] = Some(v);
        self.len += 1;
        true
    }
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let v = self.buf[self.head].take();
        self.head = (self.head + 1) % N;
        self.len -= 1;
        v
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

// ---- sample counter ---------------------------------------------------------

/// Gives each data-ready edge its sample number, using the time between
/// edges to notice edges that were missed (for example because an interrupt
/// was held off for more than one sample period).
pub struct SampleClock {
    period_us: u32,
    last_us: Option<u32>,
    next_index: u64,
}

impl SampleClock {
    pub const fn new(period_us: u32) -> Self {
        SampleClock { period_us, last_us: None, next_index: 0 }
    }
    /// Call at each data-ready edge with a free-running microsecond counter
    /// (wrap-around is handled). Returns the sample's number and how many
    /// samples were lost just before it.
    pub fn on_ready(&mut self, t_us: u32) -> (u64, u32) {
        let mut lost = 0u32;
        if let Some(last) = self.last_us {
            let dt = t_us.wrapping_sub(last);
            let periods = (dt + self.period_us / 2) / self.period_us.max(1);
            lost = periods.saturating_sub(1);
        }
        self.last_us = Some(t_us);
        let index = self.next_index + lost as u64;
        self.next_index = index + 1;
        (index, lost)
    }
    /// Forget the last edge time (after the converter was restarted), so
    /// the stall is not counted as lost samples twice.
    pub fn resync(&mut self, skipped_samples: u64) {
        self.last_us = None;
        self.next_index += skipped_samples;
    }
    pub fn next_index(&self) -> u64 {
        self.next_index
    }
}

// ---- pulse watch ------------------------------------------------------------

/// Tracks the GPS pulse: notices when it goes missing, returns, or arrives
/// too early to be real.
pub struct PpsWatch {
    rate: u64,
    /// Sample number of the last pulse, or of the first sample if none yet.
    last_index: Option<u64>,
    reference: u64,
    missing: bool,
    count: u32,
    samples_last_second: u32,
}

/// Verdict on one pulse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PulseVerdict {
    pub too_soon: bool,
    pub restored: bool,
    pub samples_since_previous: Option<u64>,
}

impl PpsWatch {
    pub const fn new(rate: u64) -> Self {
        PpsWatch { rate, last_index: None, reference: 0, missing: false, count: 0, samples_last_second: 0 }
    }
    pub fn count(&self) -> u32 {
        self.count
    }
    pub fn present(&self) -> bool {
        self.last_index.is_some() && !self.missing
    }
    pub fn samples_last_second(&self) -> u32 {
        self.samples_last_second
    }
    pub fn on_pulse(&mut self, index: u64) -> PulseVerdict {
        let since = self.last_index.map(|l| index.saturating_sub(l));
        let too_soon = matches!(since, Some(s) if s < self.rate / 2);
        let restored = self.missing && !too_soon;
        if !too_soon {
            if let Some(s) = since {
                if s < 2 * self.rate {
                    self.samples_last_second = s as u32;
                }
            }
            self.count += 1;
            self.last_index = Some(index);
            self.missing = false;
        }
        PulseVerdict { too_soon, restored, samples_since_previous: since }
    }
    /// Call as samples arrive. Returns `Some(samples since the last pulse)`
    /// once, when the pulse has been absent for more than 1.5 seconds.
    pub fn check(&mut self, now_index: u64) -> Option<u64> {
        let since_ref = match self.last_index {
            Some(l) => now_index.saturating_sub(l),
            None => {
                if self.reference == 0 && now_index > 0 && self.count == 0 {
                    // first call: start the clock from here
                    self.reference = now_index;
                }
                now_index.saturating_sub(self.reference)
            }
        };
        if !self.missing && since_ref > self.rate + self.rate / 2 {
            self.missing = true;
            return Some(since_ref);
        }
        None
    }
}

// ---- controller -------------------------------------------------------------

/// Turns hardware events into frames in an output queue.
pub struct Controller<const Q: usize> {
    seq: u16,
    hello: Hello,
    block: [i32; SAMPLES_PER_PACKET],
    block_len: usize,
    block_first: u64,
    pps: PpsWatch,
    tx: TxQueue<Q>,
    status: Status,
    next_status_ms: u64,
    next_hello_ms: u64,
    pending_drops: u32,
    adc_ok: bool,
    rate: u64,
}

impl<const Q: usize> Controller<Q> {
    /// Start-up: queues a Hello and, if the last run ended in a watchdog
    /// reset, a fault record saying so.
    pub fn new(hello: Hello) -> Self {
        let rate = (hello.rate_mhz as u64 / 1000).max(1);
        let mut c = Controller {
            seq: 0,
            hello,
            block: [0; SAMPLES_PER_PACKET],
            block_len: 0,
            block_first: 0,
            pps: PpsWatch::new(rate),
            tx: TxQueue::new(),
            status: Status::default(),
            next_status_ms: 1000,
            next_hello_ms: 10_000,
            pending_drops: 0,
            adc_ok: true,
            rate,
        };
        c.send_hello();
        if hello.reset_cause == crate::packet::ResetCause::Watchdog {
            c.fault(FaultCode::WatchdogReset, 0);
        }
        c
    }

    pub fn tx(&mut self) -> &mut TxQueue<Q> {
        &mut self.tx
    }
    pub fn status(&self) -> &Status {
        &self.status
    }
    pub fn hello(&self) -> &Hello {
        &self.hello
    }
    /// Update the converter register read-back shown in Hello.
    pub fn set_adc_regs(&mut self, regs: [u8; 4]) {
        self.hello.adc_regs = regs;
    }

    fn emit(&mut self, kind: Kind, payload: &[u8]) -> bool {
        let mut frame = [0u8; MAX_FRAME];
        let Some(n) = encode_frame(kind as u8, self.seq, payload, &mut frame) else {
            return false;
        };
        // The sequence number advances even when a frame is dropped, so the
        // HUB can see from the gap that something is missing.
        self.seq = self.seq.wrapping_add(1);
        if self.tx.push(&frame[..n]) {
            true
        } else {
            self.status.packets_dropped = self.status.packets_dropped.wrapping_add(1);
            self.pending_drops = self.pending_drops.saturating_add(1);
            false
        }
    }

    fn send_hello(&mut self) {
        self.hello.measured_rate_mhz = self.pps.samples_last_second().saturating_mul(1000);
        let mut p = [0u8; MAX_PAYLOAD];
        if let Some(n) = self.hello.write(&mut p) {
            self.emit(Kind::Hello, &p[..n]);
        }
    }

    /// Queue a fault record.
    pub fn fault(&mut self, code: FaultCode, detail: u32) {
        self.status.faults = self.status.faults.wrapping_add(1);
        let f = Fault { code, at_sample: self.status.next_index, detail };
        let mut p = [0u8; MAX_PAYLOAD];
        if let Some(n) = f.write(&mut p) {
            self.emit(Kind::Fault, &p[..n]);
        }
    }

    /// Send what is collected so far as a samples packet.
    pub fn flush(&mut self) {
        if self.block_len == 0 {
            return;
        }
        let mut p = [0u8; MAX_PAYLOAD];
        if let Some(n) = write_samples(self.block_first, &self.block[..self.block_len], &mut p) {
            self.emit(Kind::Samples, &p[..n]);
        }
        self.block_len = 0;
    }

    /// One converter result.
    pub fn on_sample(&mut self, index: u64, raw: i32) {
        if self.block_len > 0 && index != self.block_first + self.block_len as u64 {
            self.flush();
        }
        if self.block_len == 0 {
            self.block_first = index;
        }
        self.block[self.block_len] = raw;
        self.block_len += 1;
        self.status.next_index = index + 1;
        if self.block_len == SAMPLES_PER_PACKET {
            self.flush();
        }
        if !self.adc_ok {
            self.adc_ok = true;
            self.fault(FaultCode::AdcRecovered, 0);
        }
        if let Some(since) = self.pps.check(index) {
            let ms = since.saturating_mul(1000) / self.rate;
            self.fault(FaultCode::PpsMissing, ms.min(u32::MAX as u64) as u32);
        }
    }

    /// `count` samples starting at `first_index` were lost.
    pub fn on_lost(&mut self, first_index: u64, count: u32) {
        if count == 0 {
            return;
        }
        self.flush();
        self.status.samples_lost = self.status.samples_lost.saturating_add(count);
        self.status.faults = self.status.faults.wrapping_add(1);
        let f = Fault { code: FaultCode::Overrun, at_sample: first_index, detail: count };
        let mut p = [0u8; MAX_PAYLOAD];
        if let Some(n) = f.write(&mut p) {
            self.emit(Kind::Fault, &p[..n]);
        }
    }

    /// A pulse was captured. `sample_index` is the first sample whose
    /// data-ready edge followed it; `lead_ticks` the time between them.
    pub fn on_pps(&mut self, sample_index: u64, lead_ticks: u32, lead_valid: bool) {
        let v = self.pps.on_pulse(sample_index);
        let mut flags = 0;
        // A lead longer than two sample periods means the converter paused
        // between the pulse and the next data-ready edge.
        let ticks_per_sample = self.hello.tick_hz as u64 * 1000 / self.hello.rate_mhz.max(1) as u64;
        if !lead_valid || lead_ticks as u64 > 2 * ticks_per_sample {
            flags |= PPS_FLAG_LEAD_INVALID;
        }
        if v.too_soon {
            flags |= PPS_FLAG_TOO_SOON;
        }
        let rec = PpsCapture { pps_count: self.pps.count(), sample_index, lead_ticks, flags };
        let mut p = [0u8; MAX_PAYLOAD];
        if let Some(n) = rec.write(&mut p) {
            self.emit(Kind::Pps, &p[..n]);
        }
        if v.too_soon {
            let since = v.samples_since_previous.unwrap_or(0).min(u32::MAX as u64) as u32;
            self.fault(FaultCode::PpsGlitch, since);
        }
        if v.restored {
            self.fault(FaultCode::PpsRestored, 0);
        }
    }

    /// The converter has not signalled data-ready for `since_ms`.
    pub fn on_adc_stalled(&mut self, since_ms: u32) {
        if self.adc_ok {
            self.adc_ok = false;
            self.flush();
            self.fault(FaultCode::AdcNotReady, since_ms);
        }
    }

    pub fn adc_ok(&self) -> bool {
        self.adc_ok
    }

    /// Call often with milliseconds since start: sends the once-a-second
    /// status, the ten-second Hello, and any pending drop report.
    pub fn tick(&mut self, now_ms: u64) {
        if self.pending_drops > 0 && self.tx.free() > Q / 2 {
            let n = self.pending_drops;
            self.pending_drops = 0;
            self.fault(FaultCode::OutputDropped, n);
        }
        if now_ms >= self.next_status_ms {
            self.next_status_ms = now_ms - now_ms % 1000 + 1000;
            self.status.uptime_ms = now_ms;
            self.status.pps_count = self.pps.count();
            self.status.samples_last_second = self.pps.samples_last_second();
            let mut flags = 0;
            if self.adc_ok {
                flags |= STATUS_ADC_OK;
            }
            if self.pps.present() {
                flags |= STATUS_PPS_OK;
            }
            if self.tx.len() > Q / 2 {
                flags |= STATUS_BACKLOG;
            }
            self.status.flags = flags;
            let s = self.status;
            let mut p = [0u8; MAX_PAYLOAD];
            if let Some(n) = s.write(&mut p) {
                self.emit(Kind::Status, &p[..n]);
            }
        }
        if now_ms >= self.next_hello_ms {
            self.next_hello_ms = now_ms - now_ms % 10_000 + 10_000;
            self.send_hello();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::{Packet, ResetCause};
    use crate::Decoder;
    use std::vec::Vec;

    fn hello(cause: ResetCause) -> Hello {
        Hello {
            firmware: [0, 1, 0],
            boot_id: 0xDEAD_BEEF,
            reset_cause: cause,
            rate_mhz: 2_000_000,
            tick_hz: 38_400_000,
            adc_regs: [0x32, 0x08, 0, 0xB0],
            clock_source: 0,
            measured_rate_mhz: 0,
        }
    }

    #[derive(Debug, PartialEq)]
    enum Ev {
        Hello(u32),
        Samples(u64, usize),
        Pps(u64, u32, u8),
        Status(u64, u8),
        Fault(FaultCode, u32),
    }

    fn drain<const Q: usize>(c: &mut Controller<Q>, d: &mut Decoder, out: &mut Vec<Ev>, seqs: &mut Vec<u16>) {
        let bytes: Vec<u8> = {
            let mut v = Vec::new();
            loop {
                let s = c.tx().peek();
                if s.is_empty() {
                    break;
                }
                let n = s.len();
                v.extend_from_slice(s);
                c.tx().consume(n);
            }
            v
        };
        d.feed(&bytes, |f| {
            seqs.push(f.seq);
            out.push(match f.packet().unwrap() {
                Packet::Hello(h) => Ev::Hello(h.boot_id),
                Packet::Samples(s) => Ev::Samples(s.first_index, s.len()),
                Packet::Pps(p) => Ev::Pps(p.sample_index, p.lead_ticks, p.flags),
                Packet::Status(s) => Ev::Status(s.next_index, s.flags),
                Packet::Fault(f) => Ev::Fault(f.code, f.detail),
            })
        });
    }

    #[test]
    fn tx_queue_wraps_and_is_all_or_nothing() {
        let mut q: TxQueue<10> = TxQueue::new();
        assert!(q.push(&[1, 2, 3, 4, 5, 6]));
        assert!(!q.push(&[7, 8, 9, 10, 11]));
        assert_eq!(q.len(), 6);
        q.consume(4);
        assert!(q.push(&[7, 8, 9, 10, 11, 12]));
        let mut got = Vec::new();
        while !q.is_empty() {
            let s = q.peek().to_vec();
            got.extend_from_slice(&s);
            q.consume(s.len());
        }
        assert_eq!(got, [5, 6, 7, 8, 9, 10, 11, 12]);
    }

    #[test]
    fn ring_is_fifo_and_refuses_when_full() {
        let mut r: Ring<u32, 3> = Ring::new();
        assert!(r.push(1) && r.push(2) && r.push(3));
        assert!(!r.push(4));
        assert_eq!(r.pop(), Some(1));
        assert!(r.push(5));
        assert_eq!((r.pop(), r.pop(), r.pop(), r.pop()), (Some(2), Some(3), Some(5), None));
        assert!(r.is_empty());
    }

    #[test]
    fn sample_clock_counts_missed_edges() {
        let mut c = SampleClock::new(500);
        assert_eq!(c.on_ready(1000), (0, 0));
        assert_eq!(c.on_ready(1503), (1, 0));
        assert_eq!(c.on_ready(1998), (2, 0));
        // two edges missed
        assert_eq!(c.on_ready(3499), (5, 2));
        // counter wrap-around
        let mut c = SampleClock::new(500);
        c.on_ready(u32::MAX - 100);
        assert_eq!(c.on_ready(399), (1, 0));
    }

    #[test]
    fn normal_second_of_data() {
        let mut c: Controller<65536> = Controller::new(hello(ResetCause::PowerOn));
        let mut d = Decoder::new();
        let mut ev = Vec::new();
        let mut seqs = Vec::new();
        for i in 0..2000u64 {
            if i == 300 {
                c.on_pps(300, 12_345, true);
            }
            c.on_sample(i, i as i32);
            c.tick(i / 2);
        }
        c.tick(1000);
        drain(&mut c, &mut d, &mut ev, &mut seqs);
        assert_eq!(ev[0], Ev::Hello(0xDEAD_BEEF));
        let samples: Vec<_> = ev.iter().filter_map(|e| if let Ev::Samples(f, n) = e { Some((*f, *n)) } else { None }).collect();
        assert_eq!(samples.len(), 20);
        assert!(samples.iter().enumerate().all(|(k, &(f, n))| f == k as u64 * 100 && n == 100));
        assert!(ev.contains(&Ev::Pps(300, 12_345, 0)));
        assert!(ev.contains(&Ev::Status(2000, STATUS_ADC_OK | STATUS_PPS_OK)));
        // sequence numbers are consecutive
        assert!(seqs.windows(2).all(|w| w[1] == w[0].wrapping_add(1)));
    }

    #[test]
    fn watchdog_reset_is_reported_at_start() {
        let mut c: Controller<4096> = Controller::new(hello(ResetCause::Watchdog));
        let (mut d, mut ev, mut s) = (Decoder::new(), Vec::new(), Vec::new());
        drain(&mut c, &mut d, &mut ev, &mut s);
        assert_eq!(ev, [Ev::Hello(0xDEAD_BEEF), Ev::Fault(FaultCode::WatchdogReset, 0)]);
    }

    #[test]
    fn faults_overrun_missing_glitch_restored_stall() {
        let mut c: Controller<65536> = Controller::new(hello(ResetCause::PowerOn));
        let (mut d, mut ev, mut s) = (Decoder::new(), Vec::new(), Vec::new());
        c.on_pps(0, 10, true);
        for i in 0..50 {
            c.on_sample(i, 0);
        }
        c.on_lost(50, 3);
        for i in 53..4000 {
            c.on_sample(i, 0);
        }
        // pulse returns, then a second one far too soon with a bad lead count
        c.on_pps(4001, 5, true);
        c.on_pps(4100, 5, false);
        c.on_adc_stalled(25);
        c.on_adc_stalled(50); // reported once only
        c.on_sample(4200, 1);
        drain(&mut c, &mut d, &mut ev, &mut s);
        assert!(ev.contains(&Ev::Fault(FaultCode::Overrun, 3)));
        assert!(ev.contains(&Ev::Samples(0, 50)));
        assert!(ev.contains(&Ev::Samples(53, 100)));
        // missing reported once, after 1.5 s = 3000 samples
        let missing: Vec<_> = ev.iter().filter(|e| matches!(e, Ev::Fault(FaultCode::PpsMissing, _))).collect();
        assert_eq!(missing.len(), 1);
        assert!(ev.contains(&Ev::Fault(FaultCode::PpsRestored, 0)));
        assert!(ev.contains(&Ev::Pps(4100, 5, PPS_FLAG_LEAD_INVALID | PPS_FLAG_TOO_SOON)));
        assert!(ev.contains(&Ev::Fault(FaultCode::PpsGlitch, 99)));
        let n_stall = ev.iter().filter(|e| matches!(e, Ev::Fault(FaultCode::AdcNotReady, 25))).count();
        assert_eq!(n_stall, 1);
        assert!(ev.contains(&Ev::Fault(FaultCode::AdcRecovered, 0)));
        // a glitch is measured from the last accepted pulse (4001)
        c.on_pps(4300, 1, true);
        drain(&mut c, &mut d, &mut ev, &mut s);
        assert!(ev.contains(&Ev::Pps(4300, 1, PPS_FLAG_TOO_SOON)));
        assert!(ev.contains(&Ev::Fault(FaultCode::PpsGlitch, 299)));
        // and the next real pulse is accepted
        c.on_pps(6001, 1, true);
        drain(&mut c, &mut d, &mut ev, &mut s);
        assert!(ev.contains(&Ev::Pps(6001, 1, 0)));
    }

    #[test]
    fn full_queue_drops_whole_frames_and_reports_later() {
        let mut c: Controller<2048> = Controller::new(hello(ResetCause::PowerOn));
        // nobody reads for a while
        for i in 0..2000u64 {
            c.on_sample(i, 7);
        }
        assert!(c.status().packets_dropped > 0);
        let (mut d, mut ev, mut s) = (Decoder::new(), Vec::new(), Vec::new());
        drain(&mut c, &mut d, &mut ev, &mut s);
        assert_eq!(d.stats().crc_errors, 0);
        c.tick(5);
        drain(&mut c, &mut d, &mut ev, &mut s);
        assert!(ev.iter().any(|e| matches!(e, Ev::Fault(FaultCode::OutputDropped, n) if *n > 0)));
        // sequence numbers show the gap
        assert!(s.windows(2).any(|w| w[1] != w[0].wrapping_add(1)));
    }
}
