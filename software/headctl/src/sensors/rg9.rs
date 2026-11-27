//! Hydreon RG-9 optical rain sensor, serial side.
//!
//! Source: Hydreon, "Rain Gauge Model RG-9 Instructions", manual for SW rev
//! 1.000, section "RS232 Communication" (which points to
//! rainsensors.com/rg-9-15-protocol):
//! - 3.3 V serial, 9600 baud by default (baud code 3).
//! - Every line the sensor sends ends with carriage return + new line; for
//!   commands only the new line is needed. Commands are one letter, case
//!   does not matter, processed when the new line arrives.
//! - `R` → "R 0" … "R 7" (rain intensity); "TooCold" may follow, and then
//!   the value is forced to 0 ("too cold to reliably sense").
//! - `P` → "p": polling mode (a new R line only when asked).
//! - `C` → "c": continuous mode (an R line whenever the intensity changes).
//! - `K` restarts it. Other keywords it may send: "Reset N/M/W/O/U/B/D"
//!   (why it restarted), "SW", "Emitters", "EmTotal", "DIP", "PwrDays",
//!   "LensBad" (lens too dirty for reasonable readings), "EmSat" (emitter
//!   saturated, diagnostic). Keywords may be comma-separated on one line.
//!   A line starting with ";" carries no data.
//!
//! UNVERIFIED on a real unit: how quickly the reply arrives, whether polling
//! mode persists across a restart, and the exact text of flags such as
//! "LensBad" when they appear on an R line. The parser is lenient about
//! these.

use crate::hw::{Clock, SerialPort};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    /// 0–7, or None when the sensor itself says the value is not to be trusted.
    pub level: Option<u8>,
    /// Status words that came with it (TooCold, LensBad, EmSat …).
    pub flags: Vec<String>,
}

/// What one line from the sensor means.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Rain(Reading),
    /// "Reset X": the sensor restarted; the text is the reason in plain words.
    Restarted(String),
    /// Acknowledgement of polling ("p") or continuous ("c") mode.
    Mode(char),
    /// Anything else (header, version, DIP switches …).
    Other(String),
}

fn reset_reason(code: &str) -> &'static str {
    match code {
        "N" => "normal power-up",
        "M" => "reset pin",
        "W" => "its own watchdog",
        "O" => "stack overflow",
        "U" => "stack underflow",
        "B" => "low supply voltage or disconnected",
        "D" => "other reason",
        _ => "unknown reason",
    }
}

pub fn parse_line(line: &str) -> Line {
    let line = line.trim();
    if line.starts_with(';') || line.is_empty() {
        return Line::Other(line.to_string());
    }
    if line.eq_ignore_ascii_case("p") || line.eq_ignore_ascii_case("c") {
        return Line::Mode(line.to_ascii_lowercase().chars().next().unwrap_or('?'));
    }
    let mut rain: Option<Reading> = None;
    let mut extra_flags = Vec::new();
    for part in line.split(',') {
        let words: Vec<&str> = part.split_whitespace().collect();
        match words.as_slice() {
            ["R", v, rest @ ..] | ["r", v, rest @ ..] => {
                if let Ok(n) = v.parse::<u8>() {
                    if n <= 7 {
                        rain = Some(Reading { level: Some(n), flags: rest.iter().map(|s| s.to_string()).collect() });
                    }
                }
            }
            ["Reset", code, ..] => return Line::Restarted(reset_reason(code).to_string()),
            [w] if ["LensBad", "EmSat", "TooCold"].contains(w) => extra_flags.push(w.to_string()),
            _ => {}
        }
    }
    match rain {
        Some(mut r) => {
            r.flags.extend(extra_flags);
            // The sensor forces 0 when too cold, and says the lens cannot pass
            // enough light for reasonable readings: neither is a measurement.
            if r.flags.iter().any(|f| f.eq_ignore_ascii_case("TooCold") || f.eq_ignore_ascii_case("LensBad")) {
                r.level = None;
            }
            Line::Rain(r)
        }
        None => Line::Other(line.to_string()),
    }
}

/// The serial-side driver. Keeps unfinished bytes between calls.
#[derive(Default)]
pub struct Rg9 {
    partial: Vec<u8>,
    polling_set: bool,
}

/// Result of one ask: the reading (if any) and notes for the event log.
#[derive(Debug, Default)]
pub struct Poll {
    pub reading: Option<Reading>,
    pub notes: Vec<String>,
}

impl Rg9 {
    pub fn new() -> Rg9 {
        Rg9::default()
    }

    fn take_lines(&mut self, port: &mut dyn SerialPort) -> Result<Vec<Line>, String> {
        let bytes = port.read_available()?;
        self.partial.extend(bytes);
        let mut out = Vec::new();
        while let Some(pos) = self.partial.iter().position(|&b| b == b'\n') {
            let raw: Vec<u8> = self.partial.drain(..=pos).collect();
            out.push(parse_line(&String::from_utf8_lossy(&raw)));
        }
        if self.partial.len() > 1024 {
            // garbage without line ends (wrong baud rate?) — do not grow forever
            self.partial.clear();
            return Err("only unreadable bytes are arriving (wrong speed setting?)".into());
        }
        Ok(out)
    }

    /// Ask for the rain level and wait up to `wait_s` for the answer.
    pub fn poll(&mut self, port: &mut dyn SerialPort, clock: &mut dyn Clock, wait_s: f64) -> Result<Poll, String> {
        let mut result = Poll::default();
        // Lines that arrived since last time (restarts, continuous-mode R lines).
        for l in self.take_lines(port)? {
            if let Line::Restarted(why) = l {
                result.notes.push(format!("rain sensor restarted ({why})"));
                self.polling_set = false;
            }
        }
        if !self.polling_set {
            port.write_all(b"P\n").map_err(|e| format!("cannot send to it ({e})"))?;
            self.polling_set = true;
        }
        port.write_all(b"R\n").map_err(|e| format!("cannot send to it ({e})"))?;
        let start = clock.mono();
        loop {
            for l in self.take_lines(port)? {
                match l {
                    Line::Rain(r) => result.reading = Some(r),
                    Line::Restarted(why) => {
                        result.notes.push(format!("rain sensor restarted ({why})"));
                        self.polling_set = false;
                    }
                    _ => {}
                }
            }
            if result.reading.is_some() {
                return Ok(result);
            }
            if clock.mono() - start >= wait_s {
                return Err(format!("no answer within {:.0} ms", wait_s * 1000.0));
            }
            clock.sleep(0.01);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensors::testbus::{ScriptedPort, TestClock};

    #[test]
    fn parses_documented_replies() {
        assert_eq!(parse_line("R 0\r\n"), Line::Rain(Reading { level: Some(0), flags: vec![] }));
        assert_eq!(parse_line("R 5\r\n"), Line::Rain(Reading { level: Some(5), flags: vec![] }));
        assert_eq!(parse_line("R 0 TooCold\r\n"), Line::Rain(Reading { level: None, flags: vec!["TooCold".into()] }));
        assert_eq!(parse_line("p\r\n"), Line::Mode('p'));
        assert_eq!(parse_line("Reset B\r\n"), Line::Restarted("low supply voltage or disconnected".into()));
        assert!(matches!(parse_line(";*********\r\n"), Line::Other(_)));
        assert!(matches!(parse_line("Emitters 9 10, EmTotal 19\r\n"), Line::Other(_)));
        assert_eq!(parse_line("R 2, LensBad"), Line::Rain(Reading { level: None, flags: vec!["LensBad".into()] }));
        assert_eq!(parse_line("R 3 EmSat"), Line::Rain(Reading { level: Some(3), flags: vec!["EmSat".into()] }));
        assert!(matches!(parse_line("R 9"), Line::Other(_)), "levels only go to 7");
        assert!(matches!(parse_line("R x"), Line::Other(_)));
    }

    #[test]
    fn first_poll_sets_polling_mode_then_reads() {
        let mut port = ScriptedPort::new(vec![b"p\r\n", b"R 4\r\n"]);
        let mut clock = TestClock(0.0);
        let mut d = Rg9::new();
        let p = d.poll(&mut port, &mut clock, 0.3).unwrap();
        assert_eq!(p.reading.unwrap().level, Some(4));
        assert_eq!(port.written, b"P\nR\n");
        // second time: only R
        port.answers.push_back(b"R 0\r\n".to_vec());
        port.written.clear();
        let p = d.poll(&mut port, &mut clock, 0.3).unwrap();
        assert_eq!(p.reading.unwrap().level, Some(0));
        assert_eq!(port.written, b"R\n");
    }

    #[test]
    fn restart_is_reported_and_polling_set_again() {
        let mut port = ScriptedPort::new(vec![b"p\r\n", b"R 0\r\n"]);
        let mut clock = TestClock(0.0);
        let mut d = Rg9::new();
        d.poll(&mut port, &mut clock, 0.3).unwrap();
        port.pending.extend_from_slice(b";HYDREON\r\nReset N\r\n");
        port.answers.push_back(b"p\r\n".to_vec());
        port.answers.push_back(b"R 1\r\n".to_vec());
        port.written.clear();
        let p = d.poll(&mut port, &mut clock, 0.3).unwrap();
        assert_eq!(p.notes, vec!["rain sensor restarted (normal power-up)".to_string()]);
        assert_eq!(port.written, b"P\nR\n");
        assert_eq!(p.reading.unwrap().level, Some(1));
    }

    #[test]
    fn silence_is_an_error_and_takes_the_wait_time() {
        let mut port = ScriptedPort::new(vec![]);
        let mut clock = TestClock(0.0);
        let e = Rg9::new().poll(&mut port, &mut clock, 0.3).unwrap_err();
        assert!(e.contains("no answer within 300 ms"), "{e}");
        assert!(clock.0 >= 0.3 && clock.0 < 0.35);
    }

    #[test]
    fn late_and_split_lines_are_not_taken_as_fresh() {
        let mut port = ScriptedPort::new(vec![b"p\r\nR ", b""]);
        let mut clock = TestClock(0.0);
        let mut d = Rg9::new();
        // first poll: only half a line arrives → times out
        assert!(d.poll(&mut port, &mut clock, 0.05).is_err());
        // the rest of that old line arrives late; it must not count as the new answer
        port.pending.extend_from_slice(b"6\r\n");
        port.answers.push_back(b"R 2\r\n".to_vec());
        let p = d.poll(&mut port, &mut clock, 0.05).unwrap();
        assert_eq!(p.reading.unwrap().level, Some(2));
    }
}
