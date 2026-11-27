//! The three record types of interfaces.md 9.4, and the writer that puts
//! them into one JSON Lines file per UTC day: `<dir>/headctl-YYYY-MM-DD.jsonl`.
//! Files are opened for appending, so a restarted program continues the
//! day's file. Each batch is flushed to the operating system at once, and
//! forced onto the storage card every `sync_every_s` seconds, so a power cut
//! loses at most those last seconds.

use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use crate::timefmt::{date_name, day_number, iso_ms};

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct HubEnv {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub t: String,
    pub sky_c: Option<f64>,
    pub sensor_c: Option<f64>,
    pub in_c: Option<f64>,
    pub in_rh: Option<f64>,
    pub out_c: Option<f64>,
    pub out_rh: Option<f64>,
    pub dew_out_c: Option<f64>,
    pub rain: Option<bool>,
    pub rain_level: Option<u8>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct HubPower {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub t: String,
    pub v12_v: Option<f64>,
    pub i_a: Option<f64>,
    pub p_w: Option<f64>,
    pub heater: bool,
    pub fan: bool,
    pub cams: BTreeMap<String, bool>,
    pub wdog_ok: Option<bool>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct HubEvent {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub t: String,
    pub event: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(untagged)]
pub enum Record {
    Env(HubEnv),
    Power(HubPower),
    Event(HubEvent),
}

impl Record {
    pub fn event(t: f64, event: &str, detail: impl Into<String>) -> Record {
        Record::Event(HubEvent { kind: "hub_event", t: iso_ms(t), event: event.to_string(), detail: detail.into() })
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".into())
    }
}

/// Round to 2 decimals for the records (the sensors are not better than that).
pub fn r2(v: Option<f64>) -> Option<f64> {
    v.filter(|x| x.is_finite()).map(|x| (x * 100.0).round() / 100.0)
}

/// Where records go.
pub trait RecordSink {
    /// `t` is the record's time (seconds since 1970), used to pick the day's file.
    fn write(&mut self, t: f64, rec: &Record) -> Result<(), String>;
    /// Hand everything written so far to the operating system; `sync` also
    /// forces it onto the storage medium.
    fn flush(&mut self, sync: bool) -> Result<(), String>;
}

pub struct DailyWriter {
    dir: PathBuf,
    current: Option<(i64, BufWriter<File>)>,
    pub lines_written: u64,
}

impl DailyWriter {
    pub fn new(dir: &Path) -> Result<DailyWriter, String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("cannot create the records folder {}: {e}", dir.display()))?;
        Ok(DailyWriter { dir: dir.to_path_buf(), current: None, lines_written: 0 })
    }
    pub fn file_name(t: f64) -> String {
        format!("headctl-{}.jsonl", date_name(t))
    }
}

impl RecordSink for DailyWriter {
    fn write(&mut self, t: f64, rec: &Record) -> Result<(), String> {
        let day = day_number(t);
        if self.current.as_ref().map(|(d, _)| *d) != Some(day) {
            if let Some((_, mut old)) = self.current.take() {
                old.flush().map_err(|e| format!("cannot finish the previous day's records file: {e}"))?;
                let _ = old.get_ref().sync_data();
            }
            let path = self.dir.join(Self::file_name(t));
            let f = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .map_err(|e| format!("cannot open the records file {} for writing: {e}", path.display()))?;
            self.current = Some((day, BufWriter::new(f)));
        }
        let w = &mut self.current.as_mut().expect("just opened").1;
        let mut line = rec.to_json();
        line.push('\n');
        w.write_all(line.as_bytes()).map_err(|e| format!("cannot write a record (storage full?): {e}"))?;
        self.lines_written += 1;
        Ok(())
    }

    fn flush(&mut self, sync: bool) -> Result<(), String> {
        if let Some((_, w)) = self.current.as_mut() {
            w.flush().map_err(|e| format!("cannot write records (storage full?): {e}"))?;
            if sync {
                w.get_ref().sync_data().map_err(|e| format!("cannot push records onto the storage card: {e}"))?;
            }
        }
        Ok(())
    }
}

impl Drop for DailyWriter {
    fn drop(&mut self) {
        let _ = self.flush(true);
    }
}

/// Keeps records in memory (tests).
#[derive(Default)]
pub struct MemorySink {
    pub records: Vec<Record>,
}

impl RecordSink for MemorySink {
    fn write(&mut self, _t: f64, rec: &Record) -> Result<(), String> {
        self.records.push(rec.clone());
        Ok(())
    }
    fn flush(&mut self, _sync: bool) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_names_and_order_match_the_contract() {
        let e = Record::Env(HubEnv {
            kind: "hub_env",
            t: iso_ms(1_795_700_000.0),
            sky_c: Some(-20.5),
            sensor_c: Some(4.0),
            in_c: None,
            in_rh: None,
            out_c: Some(3.0),
            out_rh: Some(90.0),
            dew_out_c: Some(1.5),
            rain: Some(false),
            rain_level: None,
        });
        assert_eq!(
            e.to_json(),
            r#"{"type":"hub_env","t":"2026-11-26T13:33:20.000Z","sky_c":-20.5,"sensor_c":4.0,"in_c":null,"in_rh":null,"out_c":3.0,"out_rh":90.0,"dew_out_c":1.5,"rain":false,"rain_level":null}"#
        );
        let mut cams = BTreeMap::new();
        cams.insert("C1".to_string(), true);
        cams.insert("C2".to_string(), false);
        let p = Record::Power(HubPower {
            kind: "hub_power",
            t: iso_ms(0.0),
            v12_v: Some(12.0),
            i_a: Some(2.5),
            p_w: Some(30.0),
            heater: false,
            fan: true,
            cams,
            wdog_ok: Some(true),
        });
        assert_eq!(
            p.to_json(),
            r#"{"type":"hub_power","t":"1970-01-01T00:00:00.000Z","v12_v":12.0,"i_a":2.5,"p_w":30.0,"heater":false,"fan":true,"cams":{"C1":true,"C2":false},"wdog_ok":true}"#
        );
        assert_eq!(
            Record::event(0.0, "start", "x \"y\"").to_json(),
            r#"{"type":"hub_event","t":"1970-01-01T00:00:00.000Z","event":"start","detail":"x \"y\""}"#
        );
    }

    #[test]
    fn one_file_per_utc_day() {
        let dir = std::env::temp_dir().join(format!("headctl-rec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut w = DailyWriter::new(&dir).unwrap();
        let t0 = crate::timefmt::parse_utc("2026-11-26T23:59:59Z").unwrap();
        w.write(t0, &Record::event(t0, "a", "")).unwrap();
        w.write(t0 + 2.0, &Record::event(t0 + 2.0, "b", "")).unwrap();
        w.flush(true).unwrap();
        let a = std::fs::read_to_string(dir.join("headctl-2026-11-26.jsonl")).unwrap();
        let b = std::fs::read_to_string(dir.join("headctl-2026-11-27.jsonl")).unwrap();
        assert_eq!(a.lines().count(), 1);
        assert_eq!(b.lines().count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rounding_never_invents() {
        assert_eq!(r2(Some(1.23456)), Some(1.23));
        assert_eq!(r2(None), None);
        assert_eq!(r2(Some(f64::NAN)), None);
    }
}
