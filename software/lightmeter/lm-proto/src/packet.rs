//! Packet kinds and their payloads.
//!
//! Every payload has a fixed layout except `Samples`, whose length depends on
//! the number of samples. Numbers are little-endian. Receivers must ignore
//! extra bytes at the end of a known payload (room for later additions within
//! the same protocol version) but refuse payloads that are too short.

use crate::{MAX_SAMPLES_PER_PACKET, SAMPLE_BYTES};

/// Packet kind byte (offset 3 of the header).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// Sent at start-up and every 10 seconds: who I am and how I am set up.
    Hello = 1,
    /// A run of consecutive raw samples.
    Samples = 2,
    /// One GPS pulse, located against the sample counter.
    Pps = 3,
    /// Once a second: counters and health flags.
    Status = 4,
    /// Something went wrong (or recovered); see [`FaultCode`].
    Fault = 5,
}

impl Kind {
    pub fn from_u8(v: u8) -> Option<Kind> {
        Some(match v {
            1 => Kind::Hello,
            2 => Kind::Samples,
            3 => Kind::Pps,
            4 => Kind::Status,
            5 => Kind::Fault,
            _ => return None,
        })
    }
}

/// Why the controller last started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ResetCause {
    PowerOn = 0,
    Watchdog = 1,
    Other = 2,
}

impl ResetCause {
    pub fn from_u8(v: u8) -> ResetCause {
        match v {
            0 => ResetCause::PowerOn,
            1 => ResetCause::Watchdog,
            _ => ResetCause::Other,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            ResetCause::PowerOn => "power_on",
            ResetCause::Watchdog => "watchdog",
            ResetCause::Other => "other",
        }
    }
}

/// Start-up / identity record. 25 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hello {
    /// Firmware version major, minor, patch.
    pub firmware: [u8; 3],
    /// Random-ish number chosen at each start. A new value means the
    /// controller restarted and its sample counter began again at zero.
    pub boot_id: u32,
    pub reset_cause: ResetCause,
    /// Nominal sample rate in millihertz (2,000,000 = 2,000 per second).
    pub rate_mhz: u32,
    /// Rate of the counter used for `PpsCapture::lead_ticks`, in hertz.
    pub tick_hz: u32,
    /// Converter registers STATUS, MUX, ADCON, DRATE as read back after setup.
    pub adc_regs: [u8; 4],
    /// 0 = the Pico supplies the converter clock (samples locked to the Pico
    /// crystal); 1 = the converter runs from its own crystal.
    pub clock_source: u8,
    /// Samples per second the controller expects to see in each second,
    /// times 1000, measured since start (0 if not yet known).
    pub measured_rate_mhz: u32,
}

/// A run of samples, borrowed from a received payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SamplesView<'a> {
    /// Counter of the first sample. The counter starts at 0 when the
    /// controller starts and increases by one per conversion, including
    /// conversions that were lost.
    pub first_index: u64,
    data: &'a [u8],
}

impl<'a> SamplesView<'a> {
    pub fn len(&self) -> usize {
        self.data.len() / SAMPLE_BYTES
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    /// Sample `i` as a signed converter count.
    pub fn get(&self, i: usize) -> Option<i32> {
        let o = i * SAMPLE_BYTES;
        let b = self.data.get(o..o + SAMPLE_BYTES)?;
        Some(i24_from_le([b[0], b[1], b[2]]))
    }
    pub fn iter(&self) -> impl Iterator<Item = i32> + 'a {
        self.data
            .chunks_exact(SAMPLE_BYTES)
            .map(|b| i24_from_le([b[0], b[1], b[2]]))
    }
}

/// One GPS pulse. 17 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PpsCapture {
    /// Pulses seen since start, counting this one (1 = first).
    pub pps_count: u32,
    /// Counter of the first sample whose data-ready edge came after the pulse.
    pub sample_index: u64,
    /// Time from the pulse's rising edge to that sample's data-ready edge, in
    /// counts of `Hello::tick_hz` (26.04 ns at 38.4 MHz).
    pub lead_ticks: u32,
    /// Bit 0: lead_ticks is not trustworthy (counter overran or the converter
    /// stalled). Bit 1: this pulse came too soon after the previous one.
    pub flags: u8,
}

pub const PPS_FLAG_LEAD_INVALID: u8 = 1;
pub const PPS_FLAG_TOO_SOON: u8 = 2;

/// Once-a-second health record. 37 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Status {
    pub uptime_ms: u64,
    /// Counter the next sample will get.
    pub next_index: u64,
    /// Samples lost since start (converter overrun or slow reading).
    pub samples_lost: u32,
    /// Packets the controller had to throw away because the HUB was not
    /// reading fast enough (or not at all).
    pub packets_dropped: u32,
    pub pps_count: u32,
    pub faults: u32,
    /// Bit 0 converter delivering samples; bit 1 pulse present in the last
    /// 1.5 s; bit 2 output queue more than half full.
    pub flags: u8,
    /// Samples counted between the last two pulses (0 if unknown).
    pub samples_last_second: u32,
}

pub const STATUS_ADC_OK: u8 = 1;
pub const STATUS_PPS_OK: u8 = 2;
pub const STATUS_BACKLOG: u8 = 4;

/// Fault and recovery codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FaultCode {
    /// The converter stopped signalling data-ready. detail = ms since last.
    AdcNotReady = 1,
    /// Samples were lost. detail = how many; at_sample = first lost counter.
    Overrun = 2,
    /// No pulse for more than 1.5 s. detail = ms since the last pulse.
    PpsMissing = 3,
    /// Pulses are back after a `PpsMissing`.
    PpsRestored = 4,
    /// The HUB did not read fast enough and packets were thrown away.
    /// detail = packets dropped since the last report.
    OutputDropped = 5,
    /// Converter registers did not read back as written. detail = the four
    /// registers read back (STATUS in the low byte).
    AdcConfigMismatch = 6,
    /// The previous run ended because the watchdog fired.
    WatchdogReset = 7,
    /// The converter is delivering samples again after `AdcNotReady`.
    AdcRecovered = 8,
    /// A pulse came less than 0.5 s after the previous one (noise on the
    /// pulse line). detail = samples since the previous pulse.
    PpsGlitch = 9,
    /// Unknown code from a newer controller.
    Unknown = 255,
}

impl FaultCode {
    pub fn from_u8(v: u8) -> FaultCode {
        match v {
            1 => FaultCode::AdcNotReady,
            2 => FaultCode::Overrun,
            3 => FaultCode::PpsMissing,
            4 => FaultCode::PpsRestored,
            5 => FaultCode::OutputDropped,
            6 => FaultCode::AdcConfigMismatch,
            7 => FaultCode::WatchdogReset,
            8 => FaultCode::AdcRecovered,
            9 => FaultCode::PpsGlitch,
            _ => FaultCode::Unknown,
        }
    }
    /// Short name used in the HUB's records.
    pub fn name(self) -> &'static str {
        match self {
            FaultCode::AdcNotReady => "adc_not_ready",
            FaultCode::Overrun => "overrun",
            FaultCode::PpsMissing => "pps_missing",
            FaultCode::PpsRestored => "pps_restored",
            FaultCode::OutputDropped => "output_dropped",
            FaultCode::AdcConfigMismatch => "adc_config_mismatch",
            FaultCode::WatchdogReset => "watchdog_reset",
            FaultCode::AdcRecovered => "adc_recovered",
            FaultCode::PpsGlitch => "pps_glitch",
            FaultCode::Unknown => "unknown",
        }
    }
}

/// Fault record. 13 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault {
    pub code: FaultCode,
    /// Sample counter when the fault was noticed.
    pub at_sample: u64,
    pub detail: u32,
}

/// A decoded packet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packet<'a> {
    Hello(Hello),
    Samples(SamplesView<'a>),
    Pps(PpsCapture),
    Status(Status),
    Fault(Fault),
}

/// Why a payload could not be understood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseError {
    UnknownKind(u8),
    TooShort { kind: Kind, needed: usize, got: usize },
    BadSampleCount,
}

pub const HELLO_LEN: usize = 25;
pub const PPS_LEN: usize = 17;
pub const STATUS_LEN: usize = 37;
pub const FAULT_LEN: usize = 13;
pub const SAMPLES_HEADER_LEN: usize = 10;

// ---- little helpers -------------------------------------------------------

/// Sign-extend a 24-bit little-endian two's complement value.
pub fn i24_from_le(b: [u8; 3]) -> i32 {
    let u = (b[0] as u32) | ((b[1] as u32) << 8) | ((b[2] as u32) << 16);
    ((u << 8) as i32) >> 8
}

/// Lowest 24 bits of `v`, little-endian. Values outside the 24-bit range are
/// clamped to the converter's full-scale codes.
pub fn i24_to_le(v: i32) -> [u8; 3] {
    let v = v.clamp(-0x80_0000, 0x7F_FFFF) as u32;
    [v as u8, (v >> 8) as u8, (v >> 16) as u8]
}

struct W<'a> {
    buf: &'a mut [u8],
    pos: usize,
}
impl<'a> W<'a> {
    fn put(&mut self, b: &[u8]) -> Option<()> {
        let end = self.pos.checked_add(b.len())?;
        self.buf.get_mut(self.pos..end)?.copy_from_slice(b);
        self.pos = end;
        Some(())
    }
    fn u8(&mut self, v: u8) -> Option<()> {
        self.put(&[v])
    }
    fn u16(&mut self, v: u16) -> Option<()> {
        self.put(&v.to_le_bytes())
    }
    fn u32(&mut self, v: u32) -> Option<()> {
        self.put(&v.to_le_bytes())
    }
    fn u64(&mut self, v: u64) -> Option<()> {
        self.put(&v.to_le_bytes())
    }
}

struct R<'a> {
    buf: &'a [u8],
    pos: usize,
}
impl<'a> R<'a> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        // Callers check the length first, so this never runs short; return
        // zeros rather than panic if it ever did.
        let mut out = [0u8; N];
        if let Some(s) = self.buf.get(self.pos..self.pos + N) {
            out.copy_from_slice(s);
        }
        self.pos += N;
        out
    }
    fn u8(&mut self) -> u8 {
        self.take::<1>()[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take())
    }
    fn u64(&mut self) -> u64 {
        u64::from_le_bytes(self.take())
    }
}

fn need(kind: Kind, p: &[u8], n: usize) -> Result<(), ParseError> {
    if p.len() < n {
        Err(ParseError::TooShort { kind, needed: n, got: p.len() })
    } else {
        Ok(())
    }
}

// ---- encode ----------------------------------------------------------------

impl Hello {
    pub fn write(&self, out: &mut [u8]) -> Option<usize> {
        let mut w = W { buf: out, pos: 0 };
        w.put(&self.firmware)?;
        w.u32(self.boot_id)?;
        w.u8(self.reset_cause as u8)?;
        w.u32(self.rate_mhz)?;
        w.u32(self.tick_hz)?;
        w.put(&self.adc_regs)?;
        w.u8(self.clock_source)?;
        w.u32(self.measured_rate_mhz)?;
        Some(w.pos)
    }
    fn read(p: &[u8]) -> Result<Hello, ParseError> {
        need(Kind::Hello, p, HELLO_LEN)?;
        let mut r = R { buf: p, pos: 0 };
        Ok(Hello {
            firmware: r.take(),
            boot_id: r.u32(),
            reset_cause: ResetCause::from_u8(r.u8()),
            rate_mhz: r.u32(),
            tick_hz: r.u32(),
            adc_regs: r.take(),
            clock_source: r.u8(),
            measured_rate_mhz: r.u32(),
        })
    }
}

impl PpsCapture {
    pub fn write(&self, out: &mut [u8]) -> Option<usize> {
        let mut w = W { buf: out, pos: 0 };
        w.u32(self.pps_count)?;
        w.u64(self.sample_index)?;
        w.u32(self.lead_ticks)?;
        w.u8(self.flags)?;
        Some(w.pos)
    }
    fn read(p: &[u8]) -> Result<PpsCapture, ParseError> {
        need(Kind::Pps, p, PPS_LEN)?;
        let mut r = R { buf: p, pos: 0 };
        Ok(PpsCapture {
            pps_count: r.u32(),
            sample_index: r.u64(),
            lead_ticks: r.u32(),
            flags: r.u8(),
        })
    }
}

impl Status {
    pub fn write(&self, out: &mut [u8]) -> Option<usize> {
        let mut w = W { buf: out, pos: 0 };
        w.u64(self.uptime_ms)?;
        w.u64(self.next_index)?;
        w.u32(self.samples_lost)?;
        w.u32(self.packets_dropped)?;
        w.u32(self.pps_count)?;
        w.u32(self.faults)?;
        w.u8(self.flags)?;
        w.u32(self.samples_last_second)?;
        Some(w.pos)
    }
    fn read(p: &[u8]) -> Result<Status, ParseError> {
        need(Kind::Status, p, STATUS_LEN)?;
        let mut r = R { buf: p, pos: 0 };
        Ok(Status {
            uptime_ms: r.u64(),
            next_index: r.u64(),
            samples_lost: r.u32(),
            packets_dropped: r.u32(),
            pps_count: r.u32(),
            faults: r.u32(),
            flags: r.u8(),
            samples_last_second: r.u32(),
        })
    }
}

impl Fault {
    pub fn write(&self, out: &mut [u8]) -> Option<usize> {
        let mut w = W { buf: out, pos: 0 };
        w.u8(self.code as u8)?;
        w.u64(self.at_sample)?;
        w.u32(self.detail)?;
        Some(w.pos)
    }
    fn read(p: &[u8]) -> Result<Fault, ParseError> {
        need(Kind::Fault, p, FAULT_LEN)?;
        let mut r = R { buf: p, pos: 0 };
        Ok(Fault {
            code: FaultCode::from_u8(r.u8()),
            at_sample: r.u64(),
            detail: r.u32(),
        })
    }
}

/// Write a samples payload. Returns the payload length, or `None` if there
/// are too many samples or `out` is too small.
pub fn write_samples(first_index: u64, samples: &[i32], out: &mut [u8]) -> Option<usize> {
    if samples.len() > MAX_SAMPLES_PER_PACKET {
        return None;
    }
    let mut w = W { buf: out, pos: 0 };
    w.u64(first_index)?;
    w.u16(samples.len() as u16)?;
    for &s in samples {
        w.put(&i24_to_le(s))?;
    }
    Some(w.pos)
}

fn read_samples(p: &[u8]) -> Result<SamplesView<'_>, ParseError> {
    need(Kind::Samples, p, SAMPLES_HEADER_LEN)?;
    let mut r = R { buf: p, pos: 0 };
    let first_index = r.u64();
    let n = r.u16() as usize;
    if n > MAX_SAMPLES_PER_PACKET {
        return Err(ParseError::BadSampleCount);
    }
    let end = SAMPLES_HEADER_LEN + n * SAMPLE_BYTES;
    need(Kind::Samples, p, end)?;
    Ok(SamplesView { first_index, data: &p[SAMPLES_HEADER_LEN..end] })
}

/// Interpret a payload of the given kind byte.
pub fn parse(kind: u8, payload: &[u8]) -> Result<Packet<'_>, ParseError> {
    match Kind::from_u8(kind) {
        Some(Kind::Hello) => Hello::read(payload).map(Packet::Hello),
        Some(Kind::Samples) => read_samples(payload).map(Packet::Samples),
        Some(Kind::Pps) => PpsCapture::read(payload).map(Packet::Pps),
        Some(Kind::Status) => Status::read(payload).map(Packet::Status),
        Some(Kind::Fault) => Fault::read(payload).map(Packet::Fault),
        None => Err(ParseError::UnknownKind(kind)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i24_round_trip_and_clamp() {
        for v in [0, 1, -1, 0x7F_FFFF, -0x80_0000, 12345, -54321] {
            assert_eq!(i24_from_le(i24_to_le(v)), v);
        }
        assert_eq!(i24_from_le(i24_to_le(0x100_0000)), 0x7F_FFFF);
        assert_eq!(i24_from_le(i24_to_le(-0x100_0000)), -0x80_0000);
    }

    #[test]
    fn fixed_payload_lengths() {
        let mut b = [0u8; 64];
        let h = Hello {
            firmware: [0, 1, 0],
            boot_id: 7,
            reset_cause: ResetCause::Watchdog,
            rate_mhz: 2_000_000,
            tick_hz: 38_400_000,
            adc_regs: [0x32, 0x08, 0x00, 0xB0],
            clock_source: 0,
            measured_rate_mhz: 0,
        };
        assert_eq!(h.write(&mut b), Some(HELLO_LEN));
        assert_eq!(parse(1, &b[..HELLO_LEN]), Ok(Packet::Hello(h)));
        let p = PpsCapture { pps_count: 3, sample_index: 4001, lead_ticks: 1234, flags: 0 };
        assert_eq!(p.write(&mut b), Some(PPS_LEN));
        assert_eq!(parse(3, &b[..PPS_LEN]), Ok(Packet::Pps(p)));
        let s = Status { uptime_ms: 99, next_index: 5, flags: 3, ..Default::default() };
        assert_eq!(s.write(&mut b), Some(STATUS_LEN));
        assert_eq!(parse(4, &b[..STATUS_LEN]), Ok(Packet::Status(s)));
        let f = Fault { code: FaultCode::Overrun, at_sample: 77, detail: 2 };
        assert_eq!(f.write(&mut b), Some(FAULT_LEN));
        assert_eq!(parse(5, &b[..FAULT_LEN]), Ok(Packet::Fault(f)));
    }

    #[test]
    fn short_payload_is_an_error_not_a_panic() {
        assert!(matches!(parse(1, &[0u8; 5]), Err(ParseError::TooShort { .. })));
        assert!(matches!(parse(2, &[0u8; 3]), Err(ParseError::TooShort { .. })));
        // claims 5 samples, carries 1
        let mut p = [0u8; 13];
        p[8] = 5;
        assert!(matches!(parse(2, &p), Err(ParseError::TooShort { .. })));
        assert_eq!(parse(99, &[]), Err(ParseError::UnknownKind(99)));
    }

    #[test]
    fn samples_round_trip() {
        let s = [0, -1, 8_388_607, -8_388_608, 42];
        let mut b = [0u8; 64];
        let n = write_samples(1_000_000_000_000, &s, &mut b).unwrap();
        match parse(2, &b[..n]).unwrap() {
            Packet::Samples(v) => {
                assert_eq!(v.first_index, 1_000_000_000_000);
                assert_eq!(v.len(), 5);
                assert!(v.iter().eq(s.iter().copied()));
                assert_eq!(v.get(2), Some(8_388_607));
                assert_eq!(v.get(5), None);
            }
            _ => panic!("wrong kind"),
        }
    }
}
