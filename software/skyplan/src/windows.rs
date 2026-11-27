//! Clear opening needed by a flat window square to the camera.
//!
//! Every ray that reaches the sensor passes through the lens front, which is
//! at most `front_diameter` across, and leaves it at up to half the diagonal
//! field from the axis. At the window's outer surface, `distance + glass`
//! further on, those rays fill a circle of diameter
//!
//!   front_diameter + 2 (distance + glass) tan(diagonal / 2)
//!
//! plus a margin all round. This is conservative: it uses the whole lens
//! front rather than the smaller entrance pupil, and ignores the slight
//! bending of rays inside the glass (which narrows the beam).

use crate::geom::DEG;
use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowInput {
    /// Lens front (outer barrel) diameter, mm.
    pub front_diameter_mm: f64,
    /// Lens front to the inner face of the window, mm.
    pub distance_mm: f64,
    /// Window glass thickness, mm.
    pub glass_mm: f64,
    /// Extra clearance on every side, mm.
    pub margin_mm: f64,
    /// Full diagonal field of view, degrees.
    pub diagonal_deg: f64,
}

impl WindowInput {
    pub fn validate(&self) -> Result<()> {
        let ok = |v: f64, lo: f64, hi: f64| v.is_finite() && v >= lo && v <= hi;
        if !ok(self.front_diameter_mm, 1.0, 300.0) {
            return Err("lens front diameter must be between 1 and 300 mm".into());
        }
        if !ok(self.distance_mm, 0.0, 500.0) {
            return Err("distance from lens to window must be between 0 and 500 mm".into());
        }
        if !ok(self.glass_mm, 0.0, 50.0) {
            return Err("glass thickness must be between 0 and 50 mm".into());
        }
        if !ok(self.margin_mm, 0.0, 50.0) {
            return Err("margin must be between 0 and 50 mm".into());
        }
        if !ok(self.diagonal_deg, 1.0, 170.0) {
            return Err("a flat window square to the camera only works for fields under 170 degrees".into());
        }
        Ok(())
    }

    /// Clear opening (diameter) needed at the window's outer face, mm.
    pub fn clear_opening_mm(&self) -> f64 {
        self.front_diameter_mm + 2.0 * (self.distance_mm + self.glass_mm) * (self.diagonal_deg / 2.0 * DEG).tan() + 2.0 * self.margin_mm
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_grows_with_distance_and_field() {
        let w = WindowInput { front_diameter_mm: 14.0, distance_mm: 0.0, glass_mm: 0.0, margin_mm: 0.0, diagonal_deg: 72.6 };
        assert!((w.clear_opening_mm() - 14.0).abs() < 1e-12);
        let w2 = WindowInput { distance_mm: 3.0, glass_mm: 2.0, margin_mm: 1.5, ..w };
        // 14 + 2*5*tan(36.3 deg) + 3 = 24.35
        assert!((w2.clear_opening_mm() - 24.35).abs() < 0.02, "{}", w2.clear_opening_mm());
        // A 90 degree diagonal adds exactly twice the distance.
        let w3 = WindowInput { diagonal_deg: 90.0, distance_mm: 10.0, ..w };
        assert!((w3.clear_opening_mm() - 34.0).abs() < 1e-9);
        assert!(WindowInput { diagonal_deg: 175.0, ..w }.validate().is_err());
        assert!(WindowInput { front_diameter_mm: f64::NAN, ..w }.validate().is_err());
    }
}
