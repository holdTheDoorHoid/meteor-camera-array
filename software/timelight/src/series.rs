//! The CSV series: one row per frame.
//!
//! Columns (header row required, names not case-sensitive, any order):
//! - `t` (also accepted: `time`, `timestamp`): the frame's recorded UTC
//!   timestamp, ISO 8601 or seconds since 1970.
//! - `patch` (also: `brightness`, `led`): mean brightness of the LED patch, 0-255.
//! - `background` (also: `ref`, `reference`): optional; mean brightness of a
//!   nearby patch the LED does not light. May be left empty on some rows only
//!   if it is empty on all rows.
//! - `frame` (also: `frame_number`, `index`): optional; the camera's own frame
//!   counter, if the recording knows it. Missing frames show as gaps.
//!
//! Lines starting with `#` and blank lines are ignored.

use crate::estimate::Observation;
use std::io::{BufRead, Write};

fn find(header: &[String], names: &[&str]) -> Option<usize> {
    header.iter().position(|h| names.contains(&h.as_str()))
}

/// Split one CSV line. Quoted fields are supported in the simple form.
fn split_csv(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out.into_iter().map(|s| s.trim().to_string()).collect()
}

/// Generic CSV reader: returns the lower-cased header and the data rows with
/// their 1-based line numbers.
pub fn read_table<R: BufRead>(r: R, what: &str) -> Result<(Vec<String>, Vec<(usize, Vec<String>)>), String> {
    let mut header: Option<Vec<String>> = None;
    let mut rows = Vec::new();
    for (i, line) in r.lines().enumerate() {
        let line = line.map_err(|e| format!("could not read the {what}: {e}"))?;
        let line = line.trim_start_matches('\u{feff}');
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let fields = split_csv(t);
        if header.is_none() {
            header = Some(fields.iter().map(|f| f.to_ascii_lowercase()).collect());
        } else {
            rows.push((i + 1, fields));
        }
    }
    let header = header.ok_or_else(|| format!("the {what} is empty (it needs a header row and data rows)"))?;
    Ok((header, rows))
}

pub fn read_series<R: BufRead>(r: R) -> Result<Vec<Observation>, String> {
    let (header, rows) = read_table(r, "series file")?;
    let it = find(&header, &["t", "time", "timestamp"])
        .ok_or("the series file has no timestamp column (name it \"t\")")?;
    let ip = find(&header, &["patch", "brightness", "led"])
        .ok_or("the series file has no LED brightness column (name it \"patch\")")?;
    let ib = find(&header, &["background", "ref", "reference"]);
    let iff = find(&header, &["frame", "frame_number", "index"]);
    let mut out = Vec::with_capacity(rows.len());
    for (line, f) in rows {
        let get = |i: usize| f.get(i).map(|s| s.as_str()).unwrap_or("");
        let t = crate::timefmt::parse_time(get(it)).map_err(|e| format!("line {line}: {e}"))?;
        let p: f64 = get(ip)
            .parse()
            .map_err(|_| format!("line {line}: patch brightness \"{}\" is not a number", get(ip)))?;
        if !p.is_finite() {
            return Err(format!("line {line}: patch brightness is not a finite number"));
        }
        let b = match ib {
            Some(i) if !get(i).is_empty() => {
                let v: f64 = get(i)
                    .parse()
                    .map_err(|_| format!("line {line}: background \"{}\" is not a number", get(i)))?;
                if !v.is_finite() {
                    return Err(format!("line {line}: background is not a finite number"));
                }
                Some(v)
            }
            _ => None,
        };
        let fr = match iff {
            Some(i) if !get(i).is_empty() => Some(
                get(i)
                    .parse::<i64>()
                    .map_err(|_| format!("line {line}: frame number \"{}\" is not a whole number", get(i)))?,
            ),
            _ => None,
        };
        out.push(Observation { t, patch: p, background: b, frame: fr });
    }
    if out.is_empty() {
        return Err("the series file has a header but no data rows".into());
    }
    Ok(out)
}

pub fn write_series<W: Write>(mut w: W, obs: &[Observation]) -> std::io::Result<()> {
    let has_bg = obs.iter().any(|o| o.background.is_some());
    let has_fr = obs.iter().any(|o| o.frame.is_some());
    let mut head = String::from("t,patch");
    if has_bg {
        head.push_str(",background");
    }
    if has_fr {
        head.push_str(",frame");
    }
    writeln!(w, "{head}")?;
    for o in obs {
        let mut line = format!("{:.6},{:.3}", o.t, o.patch);
        if has_bg {
            match o.background {
                Some(b) => line.push_str(&format!(",{b:.3}")),
                None => line.push(','),
            }
        }
        if has_fr {
            match o.frame {
                Some(f) => line.push_str(&format!(",{f}")),
                None => line.push(','),
            }
        }
        writeln!(w, "{line}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_and_errors() {
        let obs = vec![
            Observation { t: 1800000000.04, patch: 20.5, background: Some(19.0), frame: None },
            Observation { t: 1800000000.08, patch: 170.25, background: Some(19.5), frame: None },
        ];
        let mut buf = Vec::new();
        write_series(&mut buf, &obs).unwrap();
        let back = read_series(&buf[..]).unwrap();
        assert_eq!(back.len(), 2);
        assert!((back[1].t - obs[1].t).abs() < 1e-6);
        assert_eq!(back[1].background, Some(19.5));

        let iso = "# comment\nT,Patch\n2026-11-26T03:14:15.926Z,12\n";
        let v = read_series(iso.as_bytes()).unwrap();
        assert_eq!(v.len(), 1);

        assert!(read_series("t,patch\n1,abc\n".as_bytes()).unwrap_err().contains("line 2"));
        assert!(read_series("time,foo\n1,2\n".as_bytes()).unwrap_err().contains("patch"));
        assert!(read_series("".as_bytes()).is_err());
    }
}
