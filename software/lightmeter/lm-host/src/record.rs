//! The JSON Lines records the logger writes (interfaces.md section 5).
//!
//! `lm` and `lm_pps` are the draft types from interfaces.md, with extra
//! fields; `lm_event` and `lm_status` are new (see the README).

use std::fmt::Write as _;

use crate::timefmt::Utc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PpsFlag {
    /// Both ends of the second were measured pulses.
    Ok,
    /// At least one end was predicted from the last known alignment.
    Missing,
    /// No pulse in this run yet: times from the HUB clock alone.
    None,
}

impl PpsFlag {
    pub fn name(self) -> &'static str {
        match self {
            PpsFlag::Ok => "ok",
            PpsFlag::Missing => "missing",
            PpsFlag::None => "none",
        }
    }
}

/// One second of samples.
#[derive(Clone, Debug)]
pub struct LmBlock {
    /// UTC of the first sample (data-ready time minus group delay).
    pub t: Utc,
    /// The UTC second this block belongs to (the pulse that starts it).
    pub second: i64,
    pub boot: Option<u32>,
    /// Controller counter of the first sample.
    pub n0: u64,
    /// Samples per second over this block, measured between its pulses.
    pub rate_meas: f64,
    pub pps: PpsFlag,
    /// Samples missing from `raw` (written as null).
    pub lost: u32,
    /// The converter stopped or restarted inside this block; times within
    /// it may be off by up to one sample.
    pub adc_gap: bool,
    pub raw: Vec<Option<i32>>,
}

#[derive(Clone, Debug)]
pub struct LmPps {
    /// The UTC second the pulse marks.
    pub t: Utc,
    pub boot: Option<u32>,
    pub pps_count: u32,
    /// Counter of the last sample before the pulse.
    pub sample: u64,
    /// Milliseconds from that sample's data-ready edge to the pulse.
    pub after_ms: f64,
    /// Microseconds from the pulse to the next data-ready edge.
    pub lead_us: f64,
    /// Pulse position on the sample counter (fractional).
    pub pos: f64,
    pub rate_meas: f64,
    /// "count", "clock" or "clock_step": how the second was numbered.
    pub numbered_by: &'static str,
    pub group_delay_ms: f64,
}

#[derive(Clone, Debug)]
pub struct Event {
    pub t: Utc,
    pub kind: String,
    pub boot: Option<u32>,
    pub sample: Option<u64>,
    pub detail: Option<i64>,
    pub message: String,
}

#[derive(Clone, Debug)]
pub struct LmStatus {
    pub t: Utc,
    pub boot: Option<u32>,
    pub uptime_s: f64,
    pub next_sample: u64,
    pub samples_lost: u32,
    pub packets_dropped: u32,
    pub pps_count: u32,
    pub faults: u32,
    pub adc_ok: bool,
    pub pps_ok: bool,
    pub samples_last_second: u32,
}

#[derive(Clone, Debug)]
pub enum Record {
    Lm(LmBlock),
    LmPps(LmPps),
    Event(Event),
    Status(LmStatus),
}

/// JSON string with escaping.
pub fn json_str(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn boot_str(b: Option<u32>) -> String {
    match b {
        Some(b) => format!("\"{b:08x}\""),
        None => "null".into(),
    }
}

/// A finite number for JSON (NaN and infinity become null).
fn num(v: f64, decimals: usize) -> String {
    if v.is_finite() {
        format!("{v:.decimals$}")
    } else {
        "null".into()
    }
}

impl Record {
    pub fn time(&self) -> Utc {
        match self {
            Record::Lm(r) => r.t,
            Record::LmPps(r) => r.t,
            Record::Event(r) => r.t,
            Record::Status(r) => r.t,
        }
    }

    /// One line of JSON, without the newline.
    pub fn to_json(&self) -> String {
        match self {
            Record::Lm(r) => {
                let mut s = String::with_capacity(16 + r.raw.len() * 9);
                let _ = write!(
                    s,
                    "{{\"type\":\"lm\",\"t\":\"{}\",\"rate\":2000,\"rate_meas\":{},\"n0\":{},\"boot\":{},\"pps\":\"{}\",\"lost\":{},\"adc_gap\":{},\"raw\":[",
                    r.t.iso(),
                    num(r.rate_meas, 4),
                    r.n0,
                    boot_str(r.boot),
                    r.pps.name(),
                    r.lost,
                    r.adc_gap
                );
                for (i, v) in r.raw.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    match v {
                        Some(v) => {
                            let _ = write!(s, "{v}");
                        }
                        None => s.push_str("null"),
                    }
                }
                s.push_str("]}");
                s
            }
            Record::LmPps(r) => format!(
                "{{\"type\":\"lm_pps\",\"t\":\"{}\",\"boot\":{},\"pps_count\":{},\"sample\":{},\"after_ms\":{},\"lead_us\":{},\"pos\":{},\"rate_meas\":{},\"numbered_by\":\"{}\",\"group_delay_ms\":{}}}",
                r.t.iso(),
                boot_str(r.boot),
                r.pps_count,
                r.sample,
                num(r.after_ms, 6),
                num(r.lead_us, 3),
                num(r.pos, 6),
                num(r.rate_meas, 4),
                r.numbered_by,
                num(r.group_delay_ms, 4)
            ),
            Record::Event(r) => format!(
                "{{\"type\":\"lm_event\",\"t\":\"{}\",\"event\":{},\"boot\":{},\"sample\":{},\"detail\":{},\"message\":{}}}",
                r.t.iso(),
                json_str(&r.kind),
                boot_str(r.boot),
                r.sample.map_or("null".into(), |v| v.to_string()),
                r.detail.map_or("null".into(), |v| v.to_string()),
                json_str(&r.message)
            ),
            Record::Status(r) => format!(
                "{{\"type\":\"lm_status\",\"t\":\"{}\",\"boot\":{},\"uptime_s\":{},\"next_sample\":{},\"samples_lost\":{},\"packets_dropped\":{},\"pps_count\":{},\"faults\":{},\"adc_ok\":{},\"pps_ok\":{},\"samples_last_second\":{}}}",
                r.t.iso(),
                boot_str(r.boot),
                num(r.uptime_s, 3),
                r.next_sample,
                r.samples_lost,
                r.packets_dropped,
                r.pps_count,
                r.faults,
                r.adc_ok,
                r.pps_ok,
                r.samples_last_second
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lm_line_is_valid_json_with_nulls() {
        let r = Record::Lm(LmBlock {
            t: Utc::new(1_795_700_000, 0.25),
            second: 1_795_700_000,
            boot: Some(0xAB),
            n0: 7,
            rate_meas: 2000.024,
            pps: PpsFlag::Missing,
            lost: 1,
            adc_gap: false,
            raw: vec![Some(-5), None, Some(8_388_607)],
        });
        let v: serde_json::Value = serde_json::from_str(&r.to_json()).unwrap();
        assert_eq!(v["type"], "lm");
        assert_eq!(v["t"], "2026-11-26T13:33:20.250000Z");
        assert_eq!(v["rate"], 2000);
        assert_eq!(v["raw"][1], serde_json::Value::Null);
        assert_eq!(v["boot"], "000000ab");
        assert!(r.to_json().starts_with("{\"type\":\"lm\",\"t\":"));
    }

    #[test]
    fn event_escapes() {
        let r = Record::Event(Event {
            t: Utc::new(0, 0.0),
            kind: "x".into(),
            boot: None,
            sample: None,
            detail: Some(-3),
            message: "a \"quoted\"\nline\u{1}".into(),
        });
        let v: serde_json::Value = serde_json::from_str(&r.to_json()).unwrap();
        assert_eq!(v["message"], "a \"quoted\"\nline\u{1}");
    }
}
