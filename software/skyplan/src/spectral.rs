//! The spectral camera's optics on paper: where the first-order spectrum of a
//! meteor lands for a given lens and grating, how finely it is spread, how
//! much of the picture the meteor can be in and still give a whole spectrum,
//! and a rough estimate of how bright a meteor must be.
//!
//! Model: an ideal (distortion-free) lens of focal length f; a transmission
//! grating square to the lens axis with its lines running up-down, so the
//! colours spread along the picture's long side. Light from a direction at
//! angle a0 from the axis (in the plane of the spreading) leaves the grating
//! in first order at a1 with sin a1 = sin a0 + g x wavelength (g = lines per
//! mm; the grating equation for light falling on the grating at a0). On the
//! sensor a direction a lands f x tan a from the centre. Worked along the
//! picture's middle row: away from it the spectrum curves slightly.

use crate::optics::{fmt_num, Optics};

/// Wavelengths the spectrum is judged over, nm.
pub const BAND: (f64, f64) = (400.0, 800.0);
pub const SODIUM_NM: f64 = 589.0;

/// First-order efficiency of a blazed transmission grating near the middle
/// of its band. ESTIMATE (typical published curves for visible blazed
/// gratings; the real curve should come from the maker's data sheet).
pub fn est_efficiency(lines_per_mm: f64) -> f64 {
    if lines_per_mm <= 400.0 {
        0.65
    } else if lines_per_mm <= 900.0 {
        0.6
    } else {
        0.45
    }
}

/// Faintest meteor the main cameras detect, magnitude. ESTIMATE: the stars
/// target is +6 (four-camera-unit-spec.md section 4); a moving meteor spreads
/// its light along its trail and is typically about 3 magnitudes harder.
pub const MAIN_METEOR_LIMIT_EST: f64 = 3.0;

/// Share of the camera's signal in the brightest single line of a typical
/// meteor (sodium, magnesium or oxygen), and in the faintest of the several
/// lines a usable spectrum needs. ESTIMATES.
pub const LINE_SHARE_BRIGHTEST: f64 = 0.10;
pub const LINE_SHARE_USABLE: f64 = 0.03;

#[derive(Clone, Debug)]
pub struct SpectralCase {
    pub label: String,
    pub optics: Optics,
    pub lines_per_mm: f64,
}

#[derive(Clone, Debug)]
pub struct SpectralResult {
    pub label: String,
    pub focal_mm: f64,
    pub f_number: Option<f64>,
    pub lines_per_mm: f64,
    /// With the direct image at the picture's centre: angle (degrees) and
    /// distance (pixels) of the first-order image at 400, 589 and 800 nm.
    /// None where the light leaves the grating too steeply to exist.
    pub at_centre: Vec<(f64, Option<(f64, f64)>)>,
    /// Columns the direct image may be in (from, to) with the whole 400-800 nm
    /// first order on the picture, and that as a share of the width.
    pub usable_cols: Option<(f64, f64)>,
    pub usable_frac: f64,
    /// Nanometres per pixel at 589 nm with the direct image at the centre.
    pub nm_per_px: Option<f64>,
    /// Length of the 400-800 nm spectrum on the sensor, pixels, from the centre.
    pub band_px: Option<f64>,
    pub eff: f64,
    /// Per-pixel brightness of the spectral camera's direct image compared
    /// with a main camera's (f / N^2 ratio), in magnitudes (positive = fainter).
    pub lens_dm: Option<f64>,
    /// Magnitudes the brightest line / the faintest needed line is fainter
    /// than the same meteor's direct image in a main camera (ESTIMATES).
    pub dm_brightest: Option<f64>,
    pub dm_usable: Option<f64>,
    /// Rough limiting meteor magnitude for the brightest line, and for a usable spectrum.
    pub limit_brightest: Option<f64>,
    pub limit_usable: Option<f64>,
}

/// Column of the first-order image for a direct image at column `c0`.
pub fn first_order_col(o: &Optics, lines_per_mm: f64, c0: f64, nm: f64) -> Option<f64> {
    let pix = o.sensor.pixel_mm();
    let f = o.lens.focal_mm;
    let w = o.sensor.width_px as f64;
    let a0 = ((c0 - w / 2.0) * pix / f).atan();
    let s1 = a0.sin() + lines_per_mm * nm * 1e-6;
    if s1.abs() >= 1.0 {
        return None;
    }
    Some(w / 2.0 + f * s1.asin().tan() / pix)
}

pub fn evaluate(case: &SpectralCase, main: &Optics) -> SpectralResult {
    let o = &case.optics;
    let g = case.lines_per_mm;
    let w = o.sensor.width_px as f64;
    let pix = o.sensor.pixel_mm();
    let f = o.lens.focal_mm;
    let at_centre = [BAND.0, SODIUM_NM, BAND.1]
        .iter()
        .map(|&nm| {
            let s1 = g * nm * 1e-6;
            let v = if s1 < 1.0 {
                let a = s1.asin();
                Some((a.to_degrees(), f * a.tan() / pix))
            } else {
                None
            };
            (nm, v)
        })
        .collect();
    // Columns of the direct image with the whole band on the picture.
    let mut lo: Option<f64> = None;
    let mut hi: Option<f64> = None;
    let mut c = 0.0;
    while c <= w {
        let a = first_order_col(o, g, c, BAND.0);
        let b = first_order_col(o, g, c, BAND.1);
        if let (Some(a), Some(b)) = (a, b) {
            if a >= 0.0 && b <= w {
                lo.get_or_insert(c);
                hi = Some(c);
            }
        }
        c += 1.0;
    }
    let usable_cols = lo.zip(hi);
    let usable_frac = usable_cols.map(|(a, b)| (b - a) / w).unwrap_or(0.0);
    let nm_per_px = {
        let s1 = g * SODIUM_NM * 1e-6;
        (s1 < 1.0).then(|| {
            let c1 = (1.0 - s1 * s1).sqrt();
            pix * c1.powi(3) / (f * g * 1e-6)
        })
    };
    let band_px = match (first_order_col(o, g, w / 2.0, BAND.0), first_order_col(o, g, w / 2.0, BAND.1)) {
        (Some(a), Some(b)) => Some(b - a),
        _ => None,
    };
    let eff = est_efficiency(g);
    let speed = |op: &Optics| op.lens.f_number.map(|n| op.lens.focal_mm / (n * n));
    let lens_dm = match (speed(o), speed(main)) {
        (Some(a), Some(b)) => Some(-2.5 * (a / b).log10()),
        _ => None,
    };
    let dm = |share: f64| lens_dm.map(|l| l - 2.5 * (eff * share).log10());
    let dm_brightest = dm(LINE_SHARE_BRIGHTEST);
    let dm_usable = dm(LINE_SHARE_USABLE);
    SpectralResult {
        label: case.label.clone(),
        focal_mm: f,
        f_number: o.lens.f_number,
        lines_per_mm: g,
        at_centre,
        usable_cols,
        usable_frac,
        nm_per_px,
        band_px,
        eff,
        lens_dm,
        dm_brightest,
        dm_usable,
        limit_brightest: dm_brightest.map(|d| MAIN_METEOR_LIMIT_EST - d),
        limit_usable: dm_usable.map(|d| MAIN_METEOR_LIMIT_EST - d),
    }
}

/// A Markdown table and the formulas, for `skyplan spectral`.
pub fn table_md(rs: &[SpectralResult], main: &Optics) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "Spectral camera options on the {} (pixels {} um), compared with a main camera's {} lens. Spectrum spread along the picture's long side (grating lines up-down). Ideal lenses, middle row of the picture.\n\n",
        main.sensor.describe(),
        fmt_num(main.sensor.pixel_um),
        main.lens.label()
    ));
    s.push_str("| Option | Lens | Lines/mm | 400 nm | 589 nm | 800 nm | Direct image may be in columns | Share of the width | nm per pixel at 589 | 400-800 nm spans | Brightest line fainter by (mag) | Usable spectrum fainter by (mag) | Meteor needed, brightest line / usable (mag, ESTIMATE) |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    let pos = |v: &Option<(f64, f64)>| v.map(|(d, p)| format!("{:.1} deg, {:.0} px", d, p)).unwrap_or_else(|| "does not exist".into());
    for r in rs {
        s.push_str(&format!(
            "| {} | {} mm f/{} | {} | {} | {} | {} | {} | {:.0}% | {} | {} | {} | {} | {} |\n",
            r.label,
            fmt_num(r.focal_mm),
            r.f_number.map(fmt_num).unwrap_or_else(|| "?".into()),
            fmt_num(r.lines_per_mm),
            pos(&r.at_centre[0].1),
            pos(&r.at_centre[1].1),
            pos(&r.at_centre[2].1),
            r.usable_cols.map(|(a, b)| format!("{a:.0} to {b:.0}")).unwrap_or_else(|| "none".into()),
            100.0 * r.usable_frac,
            r.nm_per_px.map(|v| format!("{v:.2}")).unwrap_or_else(|| "-".into()),
            r.band_px.map(|v| format!("{v:.0} px")).unwrap_or_else(|| "-".into()),
            r.dm_brightest.map(|v| format!("{v:.1}")).unwrap_or_else(|| "-".into()),
            r.dm_usable.map(|v| format!("{v:.1}")).unwrap_or_else(|| "-".into()),
            match (r.limit_brightest, r.limit_usable) {
                (Some(a), Some(b)) => format!("{a:+.1} / {b:+.1}"),
                _ => "-".into(),
            }
        ));
    }
    s.push_str(&format!(
        "\nFormulas and assumptions:\n\n\
- First order: sin(a1) = sin(a0) + lines per mm x wavelength (mm); on the sensor f x tan(a1). Positions above are from the direct image when it is at the picture's centre.\n\
- Direct image columns allowed: those for which the 400 nm end is not left of column 0 and the 800 nm end is not right of the last column (the spectrum points to the right; turn the grating 180 degrees to point it left).\n\
- nm per pixel = pixel size x cos^3(a1) / (f x lines per mm), at 589 nm with the direct image at the centre.\n\
- Brightness, per pixel, compared with the same meteor's direct image in a main camera: ratio = grating efficiency x share of the light in the line x (f/N^2 of this lens) / (f/N^2 of the main lens). A line's image is as small as the direct image, so a line is fainter only by the share of the light it carries and by the grating's efficiency. f/N^2 is the per-pixel brightness of a moving point (its light per pixel grows with the lens's area and falls with the speed it crosses the pixels). Magnitudes fainter = -2.5 log10(ratio).\n\
- ESTIMATES used: first-order efficiency {} (300/mm), {} (600/mm), {} (1200/mm); share of the light in the brightest line {}%, in the faintest of the several lines a usable spectrum needs {}%; faintest meteor a main camera detects +{} (stars +6, minus about 3 for motion). None of these is measured.\n",
        fmt_num(est_efficiency(300.0)),
        fmt_num(est_efficiency(600.0)),
        fmt_num(est_efficiency(1200.0)),
        fmt_num(100.0 * LINE_SHARE_BRIGHTEST),
        fmt_num(100.0 * LINE_SHARE_USABLE),
        fmt_num(MAIN_METEOR_LIMIT_EST)
    ));
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::optics::{Lens, Sensor};

    fn o(f: f64, n: f64) -> Optics {
        Optics { sensor: Sensor::imx678(), lens: Lens { focal_mm: f, f_number: Some(n) } }
    }

    #[test]
    fn first_order_numbers_by_hand() {
        let main = o(8.5, 1.5);
        let r = evaluate(&SpectralCase { label: "a".into(), optics: main.clone(), lines_per_mm: 600.0 }, &main);
        // 589 nm at 600/mm: 20.70 degrees, 1606 px (as revision 3 reported).
        let (d, px) = r.at_centre[1].1.unwrap();
        assert!((d - 20.70).abs() < 0.01 && (px - 1606.0).abs() < 2.0, "{d} {px}");
        // Same lens as the main cameras: no lens penalty.
        assert!(r.lens_dm.unwrap().abs() < 1e-9);
        // nm per pixel: 0.002 x cos^3 / (8.5 x 0.0006).
        let c = (1.0f64 - 0.3534f64.powi(2)).sqrt();
        assert!((r.nm_per_px.unwrap() - 0.002 * c.powi(3) / (8.5 * 0.0006)).abs() < 1e-3);
        // The usable columns really do keep 400 and 800 nm on the picture.
        let (a, b) = r.usable_cols.unwrap();
        assert!(first_order_col(&main, 600.0, a, 400.0).unwrap() >= 0.0);
        assert!(first_order_col(&main, 600.0, b, 800.0).unwrap() <= 3840.0);
        assert!(first_order_col(&main, 600.0, b + 2.0, 800.0).unwrap() > 3840.0);
        // 1200/mm on the 8.5 mm lens: 800 nm never fits; on 5.9 mm it fits only near one edge.
        let r12 = evaluate(&SpectralCase { label: "b".into(), optics: main.clone(), lines_per_mm: 1200.0 }, &main);
        assert!(r12.usable_cols.is_none());
        let r6 = evaluate(&SpectralCase { label: "c".into(), optics: o(5.9, 1.7), lines_per_mm: 1200.0 }, &main);
        assert!(r6.usable_frac > 0.0 && r6.usable_frac < 0.2, "{}", r6.usable_frac);
        // Fewer lines: more of the picture usable, coarser spread.
        let r3 = evaluate(&SpectralCase { label: "d".into(), optics: main.clone(), lines_per_mm: 300.0 }, &main);
        assert!(r3.usable_frac > r.usable_frac && r3.nm_per_px.unwrap() > r.nm_per_px.unwrap());
        // A slower, shorter lens gives a fainter spectrum: f/N^2 5.9/2.89 against 8.5/2.25.
        let r59 = evaluate(&SpectralCase { label: "e".into(), optics: o(5.9, 1.7), lines_per_mm: 600.0 }, &main);
        let expect = -2.5 * ((5.9f64 / 2.89) / (8.5 / 2.25)).log10();
        assert!((r59.lens_dm.unwrap() - expect).abs() < 1e-9);
        assert!(r59.limit_usable.unwrap() < r59.limit_brightest.unwrap());
        // Spec E's figure: about 0.56 nm per pixel for 6 mm and 600/mm (before the cos^3 term).
        let e = evaluate(&SpectralCase { label: "f".into(), optics: o(6.0, 1.7), lines_per_mm: 600.0 }, &main);
        let c3 = c.powi(3);
        assert!((e.nm_per_px.unwrap() / c3 - 0.556).abs() < 0.01);
        assert!(table_md(&[r, r59], &main).contains("ESTIMATES used"));
    }
}
