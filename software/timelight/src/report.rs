//! Plain-language report and the `cam_time_offset` JSON Lines record
//! (docs/interfaces.md section 4).

use crate::estimate::{Estimate, Status};
use crate::timefmt::format_time;

fn ms(v: f64) -> String {
    format!("{:.3}", v * 1e3)
}

fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn num_or_null(v: Option<f64>, scale: f64, digits: usize) -> String {
    match v {
        Some(x) if x.is_finite() => format!("{:.*}", digits, x * scale),
        _ => "null".into(),
    }
}

/// The `cam_time_offset` record's fields, in order, as (key, JSON value).
///
/// The fields interfaces.md 0.2 defines come first, in its order: type, t,
/// camera, status, offset_ms, uncertainty_ms, exposure_ms, pulse_ms,
/// reference_row, frames_used. A positive offset_ms means the recorded
/// timestamp is later than the true middle of the exposure of the reference
/// row (the top row). When the data cannot give a trustworthy answer,
/// offset_ms and uncertainty_ms are null and `status` says why. The other
/// fields are additions.
pub fn record_fields(e: &Estimate, camera: &str) -> Vec<(String, String)> {
    let mut f: Vec<(String, String)> = Vec::new();
    let mut add = |k: &str, v: String| f.push((k.to_string(), v));
    add("type", json_str("cam_time_offset"));
    add("t", json_str(&format_time(e.t_centre)));
    add("camera", json_str(camera));
    add("status", json_str(e.status.code()));
    add("offset_ms", num_or_null(e.offset, 1e3, 3));
    add("uncertainty_ms", num_or_null(e.uncertainty, 1e3, 3));
    add("exposure_ms", num_or_null(e.exposure, 1e3, 3));
    add("pulse_ms", num_or_null(e.pulse, 1e3, 3));
    add("reference_row", format!("{}", e.settings.reference_row));
    add("frames_used", e.frames_used.to_string());
    add("exposure_supplied", e.exposure_supplied.to_string());
    add("exposure_uncertainty_ms", num_or_null(e.exposure_uncertainty, 1e3, 3));
    add("pulse_supplied", e.pulse_supplied.to_string());
    add("pulse_uncertainty_ms", num_or_null(e.pulse_uncertainty, 1e3, 3));
    add("gamma", num_or_null(Some(e.settings.gamma), 1.0, 3));
    add("response_supplied", e.settings.response_known.to_string());
    add("patch_row", format!("{}", e.settings.patch_row));
    add("rows", format!("{}", e.settings.rows));
    add("readout_ms", format!("{:.3}", e.settings.readout * 1e3));
    add("readout_correction_ms", format!("{:.3}", e.readout_correction * 1e3));
    add("systematic_allowance_ms", format!("{:.3}", e.systematic_allowance * 1e3));
    add("duration_s", format!("{:.3}", e.duration));
    add("frames_missing", e.frames_missing.to_string());
    add("frames_saturated", e.frames_saturated.to_string());
    add("camera_clock_ppm", num_or_null(e.camera_ppm, 1.0, 2));
    add("offset_trend_ms_per_min", num_or_null(e.offset_trend, 60e3, 4));
    add("timestamp_jitter_ms", num_or_null(e.timestamp_jitter, 1e3, 3));
    add("led_amplitude", num_or_null(e.led_amplitude, 1.0, 2));
    add("noise", num_or_null(e.noise, 1.0, 3));
    let reasons: Vec<String> = e.reasons.iter().map(|r| json_str(r)).collect();
    add("problems", format!("[{}]", reasons.join(",")));
    f
}

/// Join record fields into one JSON line.
pub fn fields_json(f: &[(String, String)]) -> String {
    let body: Vec<String> = f.iter().map(|(k, v)| format!("{}:{}", json_str(k), v)).collect();
    format!("{{{}}}", body.join(","))
}

/// The `cam_time_offset` record as one JSON line.
pub fn record_json(e: &Estimate, camera: &str) -> String {
    fields_json(&record_fields(e, camera))
}

/// A JSON string value.
pub fn json_string(s: &str) -> String {
    json_str(s)
}

/// A JSON number with `digits` decimals after scaling, or null.
pub fn json_num(v: Option<f64>, scale: f64, digits: usize) -> String {
    num_or_null(v, scale, digits)
}

/// A plain-language report for a person.
pub fn text(e: &Estimate, camera: &str) -> String {
    let mut o = String::new();
    let s = &e.settings;
    let row_desc = if s.reference_row == 0.0 { "the top row of the picture".to_string() } else { format!("row {}", s.reference_row) };
    o.push_str(&format!("Camera {camera}: {} frames, {:.1} s of recording around {}\n\n", e.frames_in, e.duration, format_time(e.t_centre)));
    if e.status == Status::Ok {
        let off = e.offset.unwrap_or(f64::NAN);
        let unc = e.uncertainty.unwrap_or(f64::NAN);
        let dir = if off >= 0.0 { "LATER" } else { "EARLIER" };
        o.push_str(&format!(
            "RESULT: the recorded timestamps are {:.3} ms {dir} than the true middle of the exposure\n        (of {row_desc}), give or take {:.3} ms (one standard uncertainty).\n",
            off.abs() * 1e3,
            unc * 1e3
        ));
        o.push_str(&format!("        offset_ms = {:+.3} (positive means the timestamp is late).\n", off * 1e3));
        let grade = if unc <= 0.001 {
            "This meets the 1 ms goal."
        } else if unc <= 0.010 {
            "This meets the 10 ms minimum but not the 1 ms goal."
        } else {
            "This does not meet the 10 ms minimum."
        };
        o.push_str(&format!("        {grade}\n"));
        o.push_str(&format!(
            "        To correct a timestamp: true mid-exposure = recorded timestamp - ({:.3} ms).\n",
            off * 1e3
        ));
    } else {
        o.push_str(&format!("NO RESULT ({}): the data cannot determine the offset reliably.\n", e.status.code()));
        for r in &e.reasons {
            o.push_str(&format!("  - {r}\n"));
        }
        o.push_str(&format!("  What to do: {}\n", e.status.advice()));
        if let (Some(g), Some(u)) = (e.best_guess, e.best_guess_uncertainty) {
            o.push_str(&format!(
                "  (For diagnosis only, the fit's best guess was {:+.3} ms +/- {:.3} ms. Do not use it.)\n",
                g * 1e3,
                u * 1e3
            ));
        }
    }
    o.push_str("\nDetails\n");
    let opt = |v: Option<f64>, u: Option<f64>, supplied: bool| -> String {
        match (v, supplied) {
            (Some(x), true) => format!("{} ms (given)", ms(x)),
            (Some(x), false) => match u {
                Some(uu) if uu.is_finite() && uu > 0.0 => format!("{} ms +/- {} ms (measured)", ms(x), ms(uu)),
                Some(uu) if uu == 0.0 => format!("{} ms (measured; at the frame-period limit)", ms(x)),
                _ => format!("{} ms (measured, poorly determined)", ms(x)),
            },
            (None, _) => "not determined".into(),
        }
    };
    o.push_str(&format!("  exposure time:          {}\n", opt(e.exposure, e.exposure_uncertainty, e.exposure_supplied)));
    o.push_str(&format!("  LED pulse length:       {}\n", opt(e.pulse, e.pulse_uncertainty, e.pulse_supplied)));
    if let Some(p) = e.frame_period {
        o.push_str(&format!("  true frame rate:        {:.6} frames per second", 1.0 / p));
        if let Some(ppm) = e.camera_ppm {
            o.push_str(&format!(" (camera clock {:+.1} ppm against GPS)", ppm));
        }
        o.push('\n');
    }
    o.push_str(&format!(
        "  frames used:            {} of {} ({} missing from the sequence, {} saturated)\n",
        e.frames_used, e.frames_in, e.frames_missing, e.frames_saturated
    ));
    if let (Some(a), Some(b), Some(nz)) = (e.led_amplitude, e.background, e.noise) {
        o.push_str(&format!("  LED brightness:         {:.1} above a background of {:.1}; noise {:.2} per frame\n", a, b, nz));
    }
    if let Some(j) = e.timestamp_jitter {
        o.push_str(&format!("  timestamp scatter:      {:.3} ms\n", j * 1e3));
    }
    if e.systematic_allowance > 0.0 {
        o.push_str(&format!(
            "  compression allowance:  {:.3} ms included in the uncertainty ({}% of the light's brightness x exposure; video compression distorts partly lit frames slightly)\n",
            e.systematic_allowance * 1e3,
            s.systematic_fraction * 100.0
        ));
    }
    if let (Some(tr), Some(tu)) = (e.offset_trend, e.offset_trend_uncertainty) {
        o.push_str(&format!("  offset change:          {:+.4} ms per minute (+/- {:.4})\n", tr * 60e3, tu * 60e3));
    }
    if s.readout > 0.0 {
        o.push_str(&format!(
            "  light row -> top row:   light centred on row {} of {}, readout {:.3} ms (top to bottom): {:+.3} ms added to refer to {row_desc}\n",
            s.patch_row,
            s.rows,
            s.readout * 1e3,
            e.readout_correction * 1e3
        ));
    } else if s.patch_row != s.reference_row {
        o.push_str(&format!(
            "  light row -> top row:   light centred on row {} of {}; readout time not given, so taken as 0 (no correction). If the sensor reads out row by row in R ms, the answer above is too small by R x {:.4}.\n",
            s.patch_row,
            s.rows,
            (s.patch_row - s.reference_row) / s.rows
        ));
    } else {
        o.push_str("  light row -> top row:   the light is on the reference row; no rolling-shutter correction needed.\n");
    }
    if !s.response_known {
        o.push_str("  brightness response:    NOT STATED. Give --gamma (1 = linear). Until then no offset is reported.\n");
    } else if s.gamma != 1.0 {
        o.push_str(&format!("  brightness response:    gamma {} (given); values converted back to linear light\n", s.gamma));
    } else {
        o.push_str("  brightness response:    linear (given)\n");
    }
    o.push_str(&format!(
        "  whole seconds:          the light repeats every second; the offset is assumed to lie between {:.0} and {:.0} ms\n",
        s.offset_min * 1e3,
        s.offset_max * 1e3
    ));
    for w in &e.warnings {
        o.push_str(&format!("  note: {w}\n"));
    }
    o
}
