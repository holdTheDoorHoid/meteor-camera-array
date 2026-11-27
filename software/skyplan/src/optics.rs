//! Sensors, lenses, and what one camera sees.
//!
//! Lenses are treated as ideal rectilinear (pinhole) lenses: no distortion.
//! Real cheap lenses usually come out a little wider than this, and strongly
//! distorted lenses (such as the fast Sunex lenses) are much wider.

use crate::geom::DEG;
use crate::Result;

#[derive(Clone, Debug, PartialEq)]
pub struct Sensor {
    pub name: String,
    pub width_px: u32,
    pub height_px: u32,
    pub pixel_um: f64,
}

impl Sensor {
    pub fn imx678() -> Sensor {
        Sensor { name: "Sony IMX678".into(), width_px: 3840, height_px: 2160, pixel_um: 2.0 }
    }
    pub fn width_mm(&self) -> f64 {
        self.width_px as f64 * self.pixel_um / 1000.0
    }
    pub fn height_mm(&self) -> f64 {
        self.height_px as f64 * self.pixel_um / 1000.0
    }
    pub fn pixel_mm(&self) -> f64 {
        self.pixel_um / 1000.0
    }
    pub fn describe(&self) -> String {
        format!(
            "{}: {} x {} pixels of {} micrometres ({:.2} x {:.2} mm)",
            self.name,
            self.width_px,
            self.height_px,
            fmt_num(self.pixel_um),
            self.width_mm(),
            self.height_mm()
        )
    }

    /// `imx678`, `imx585`, `imx291`, or `WIDTHxHEIGHT@PIXEL_MICRONS`.
    pub fn parse(s: &str) -> Result<Sensor> {
        let t: String = s.trim().to_ascii_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
        match t.as_str() {
            "imx678" => return Ok(Sensor::imx678()),
            "imx585" => {
                return Ok(Sensor { name: "Sony IMX585".into(), width_px: 3840, height_px: 2160, pixel_um: 2.9 })
            }
            "imx291" | "imx290" | "imx462" | "imx307" => {
                return Ok(Sensor { name: format!("Sony {}", t.to_uppercase()), width_px: 1920, height_px: 1080, pixel_um: 2.9 })
            }
            _ => {}
        }
        let bad = || {
            format!(
                "could not read the sensor \"{s}\". Use imx678, imx585, imx291, or WIDTHxHEIGHT@PIXEL_MICRONS such as 3840x2160@2.0"
            )
        };
        let (dims, px) = t.split_once('@').ok_or_else(bad)?;
        let (w, h) = dims.split_once('x').ok_or_else(bad)?;
        let w: u32 = w.parse().map_err(|_| bad())?;
        let h: u32 = h.parse().map_err(|_| bad())?;
        let px: f64 = px.trim_end_matches("um").parse().map_err(|_| bad())?;
        if !(16..=100_000).contains(&w) || !(16..=100_000).contains(&h) {
            return Err("sensor width and height must be between 16 and 100000 pixels".into());
        }
        if !(px.is_finite() && px > 0.1 && px < 100.0) {
            return Err("pixel size must be between 0.1 and 100 micrometres".into());
        }
        Ok(Sensor { name: format!("custom {w}x{h}"), width_px: w, height_px: h, pixel_um: px })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens {
    pub focal_mm: f64,
    /// f-number; `None` when not given (light figures are then left out).
    pub f_number: Option<f64>,
}

/// The standard Global Meteor Network lens: 4 mm at f/0.95.
pub const GMN_STANDARD_LENS: Lens = Lens { focal_mm: 4.0, f_number: Some(0.95) };

impl Lens {
    /// Diameter of the light-gathering opening (entrance pupil): focal length / f-number.
    pub fn aperture_mm(&self) -> Option<f64> {
        self.f_number.map(|n| self.focal_mm / n)
    }
    /// Starlight gathered from a point source, relative to the GMN standard lens
    /// (ratio of opening areas). Ignores glass transmission.
    pub fn starlight_vs_gmn(&self) -> Option<f64> {
        let d0 = GMN_STANDARD_LENS.aperture_mm()?;
        self.aperture_mm().map(|d| (d / d0).powi(2))
    }
    pub fn label(&self) -> String {
        match self.f_number {
            Some(n) => format!("{} mm f/{}", fmt_num(self.focal_mm), fmt_num(n)),
            None => format!("{} mm", fmt_num(self.focal_mm)),
        }
    }
}

/// Format a number without trailing zeros (6 -> "6", 1.70 -> "1.7").
pub fn fmt_num(x: f64) -> String {
    let s = format!("{:.3}", x);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_string()
}

/// Parse a lens list such as `4x6/1.7`, `2x8/1.6,2x16/1.6` or `8/1.4, 8/1.4, 16, 16`.
/// Each item is `[COUNTx]FOCAL[/FNUMBER]`, millimetres; "mm" and "f" are allowed.
pub fn parse_lenses(s: &str) -> Result<Vec<Lens>> {
    let mut out = Vec::new();
    let cleaned: String = s.to_ascii_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.is_empty() {
        return Err("no lenses given. Example: --lenses 4x6/1.7".into());
    }
    for item in cleaned.split([',', '+', ';']) {
        if item.is_empty() {
            continue;
        }
        let bad = || {
            format!(
                "could not read the lens \"{item}\". Write FOCAL/F-NUMBER in millimetres, optionally with a count: 8/1.6 or 2x8/1.6"
            )
        };
        let (count, rest) = match item.split_once(['x', '*']) {
            Some((c, r)) => (c.parse::<usize>().map_err(|_| bad())?, r),
            None => (1usize, item),
        };
        let rest = rest.replace("mm", "");
        let (focal, fnum) = match rest.split_once('/') {
            Some((f, n)) => (f.trim_end_matches('f').to_string(), Some(n.trim_start_matches('f').to_string())),
            None => (rest.clone(), None),
        };
        let focal: f64 = focal.parse().map_err(|_| bad())?;
        if !(focal.is_finite() && (0.5..=1000.0).contains(&focal)) {
            return Err(format!("focal length {focal} mm is outside 0.5 to 1000 mm"));
        }
        let f_number = match fnum {
            Some(n) if !n.is_empty() => {
                let v: f64 = n.parse().map_err(|_| bad())?;
                if !(v.is_finite() && (0.3..=64.0).contains(&v)) {
                    return Err(format!("f-number {v} is outside 0.3 to 64"));
                }
                Some(v)
            }
            _ => None,
        };
        if count == 0 || count > 16 {
            return Err(format!("lens count in \"{item}\" must be between 1 and 16"));
        }
        for _ in 0..count {
            out.push(Lens { focal_mm: focal, f_number });
        }
    }
    if out.is_empty() {
        return Err("no lenses given. Example: --lenses 4x6/1.7".into());
    }
    if out.len() > 12 {
        return Err(format!("{} cameras given; this tool handles at most 12", out.len()));
    }
    Ok(out)
}

/// What one camera (sensor plus lens) sees, for an ideal rectilinear lens.
#[derive(Clone, Debug, PartialEq)]
pub struct Optics {
    pub sensor: Sensor,
    pub lens: Lens,
}

impl Optics {
    pub fn tan_half_h(&self) -> f64 {
        self.sensor.width_mm() / 2.0 / self.lens.focal_mm
    }
    pub fn tan_half_v(&self) -> f64 {
        self.sensor.height_mm() / 2.0 / self.lens.focal_mm
    }
    pub fn tan_half_d(&self) -> f64 {
        self.tan_half_h().hypot(self.tan_half_v())
    }
    pub fn fov_h_deg(&self) -> f64 {
        2.0 * self.tan_half_h().atan() / DEG
    }
    pub fn fov_v_deg(&self) -> f64 {
        2.0 * self.tan_half_v().atan() / DEG
    }
    pub fn fov_d_deg(&self) -> f64 {
        2.0 * self.tan_half_d().atan() / DEG
    }
    /// Sharpness at the centre of the image: arcminutes covered by one pixel.
    pub fn arcmin_per_px_centre(&self) -> f64 {
        (self.sensor.pixel_mm() / self.lens.focal_mm).atan() / DEG * 60.0
    }
    /// Average across the width: field width divided by pixel count.
    pub fn arcmin_per_px_mean(&self) -> f64 {
        self.fov_h_deg() * 60.0 / self.sensor.width_px as f64
    }
    /// At the image corners: (along the line to the centre, across it).
    /// A rectilinear lens packs more pixels per degree towards the corners.
    pub fn arcmin_per_px_corner(&self) -> (f64, f64) {
        let th = self.tan_half_d().atan();
        let s = self.sensor.pixel_mm() / self.lens.focal_mm;
        let radial = s * th.cos().powi(2);
        let tangential = s * th.cos();
        (radial / DEG * 60.0, tangential / DEG * 60.0)
    }
    /// Row-by-row readout index: vertical field (degrees) x frames per second / 60.
    pub fn readout_index(&self, fps: f64) -> f64 {
        self.fov_v_deg() * fps / 60.0
    }
}

/// What the readout index means, from the thresholds published by
/// Kukic et al. (2018): correction is needed below 19, 49 and 99 to keep the
/// speed error under 5, 2 and 1 percent.
pub fn readout_note(idx: f64) -> String {
    if idx < 19.0 {
        "correction needed even for 5% speed accuracy".into()
    } else if idx < 49.0 {
        "correction needed for 2% and 1%".into()
    } else if idx < 99.0 {
        "correction needed for 1%".into()
    } else {
        "no correction needed for 1%".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn optics(f: f64) -> Optics {
        Optics { sensor: Sensor::imx678(), lens: Lens { focal_mm: f, f_number: Some(1.6) } }
    }

    // Reference numbers from the earlier flat-geometry arithmetic (task brief).
    #[test]
    fn reference_single_camera_fields() {
        let o = optics(6.0);
        assert!((o.fov_h_deg() - 65.2).abs() < 0.05, "{}", o.fov_h_deg());
        assert!((o.fov_v_deg() - 39.6).abs() < 0.05, "{}", o.fov_v_deg());
        assert!((o.arcmin_per_px_centre() - 1.15).abs() < 0.005);
        let o = optics(8.0);
        assert!((o.fov_h_deg() - 51.3).abs() < 0.05, "{}", o.fov_h_deg());
        assert!((o.fov_v_deg() - 30.2).abs() < 0.05, "{}", o.fov_v_deg());
        assert!((o.arcmin_per_px_centre() - 0.86).abs() < 0.005);
        let o = optics(16.0);
        assert!((o.fov_h_deg() - 27.0).abs() < 0.05, "{}", o.fov_h_deg());
        assert!((o.fov_v_deg() - 15.4).abs() < 0.05, "{}", o.fov_v_deg());
        assert!((o.arcmin_per_px_centre() - 0.43).abs() < 0.005);
    }

    #[test]
    fn corner_pixels_are_finer() {
        let o = optics(6.0);
        let (r, t) = o.arcmin_per_px_corner();
        assert!(r < t && t < o.arcmin_per_px_centre());
        assert!(o.arcmin_per_px_mean() < o.arcmin_per_px_centre());
    }

    #[test]
    fn light_and_readout() {
        let gmn = GMN_STANDARD_LENS;
        assert!((gmn.starlight_vs_gmn().unwrap() - 1.0).abs() < 1e-12);
        let l = Lens { focal_mm: 6.0, f_number: Some(1.7) };
        assert!((l.aperture_mm().unwrap() - 3.529).abs() < 0.001);
        // Shopping list: CIL059 (5.9 mm f/1.7) gathers roughly two-thirds.
        let cil = Lens { focal_mm: 5.9, f_number: Some(1.7) };
        let r = cil.starlight_vs_gmn().unwrap();
        assert!(r > 0.6 && r < 0.75, "{r}");
        let o = optics(6.0);
        assert!((o.readout_index(25.0) - 16.5).abs() < 0.05);
        assert!(readout_note(16.5).contains("5%"));
        assert!(readout_note(120.0).contains("no correction"));
    }

    #[test]
    fn parse_lens_lists() {
        let v = parse_lenses("2x8/1.6, 2x16/1.6").unwrap();
        assert_eq!(v.len(), 4);
        assert_eq!(v[0].focal_mm, 8.0);
        assert_eq!(v[3].focal_mm, 16.0);
        assert_eq!(v[3].f_number, Some(1.6));
        let v = parse_lenses("8mm f/1.4").unwrap();
        assert_eq!(v, vec![Lens { focal_mm: 8.0, f_number: Some(1.4) }]);
        let v = parse_lenses("4x6").unwrap();
        assert_eq!(v[0].f_number, None);
        assert!(parse_lenses("").is_err());
        assert!(parse_lenses("banana").is_err());
        assert!(parse_lenses("0x6/1.4").is_err());
        assert!(parse_lenses("6/0").is_err());
        assert!(parse_lenses("13x6/1.4").is_err());
        assert!(parse_lenses("-6/1.4").is_err());
    }

    #[test]
    fn parse_sensors() {
        assert_eq!(Sensor::parse("IMX678").unwrap(), Sensor::imx678());
        let s = Sensor::parse("1920x1080@2.9").unwrap();
        assert_eq!(s.width_px, 1920);
        assert!(Sensor::parse("4kcam").is_err());
        assert!(Sensor::parse("10x10@2").is_err());
    }
}
