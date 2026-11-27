//! Where each camera points, and its field of view (ideal rectilinear lens).

/// Field of view across (width) and down (height), degrees.
pub fn fov_deg(width_px: u32, height_px: u32, pixel_um: f64, lens_mm: f64) -> (f64, f64) {
    let half = |px: u32| (px as f64 * pixel_um / 1000.0 / 2.0 / lens_mm).atan().to_degrees() * 2.0;
    (half(width_px), half(height_px))
}

/// Azimuth and elevation of a camera's centre line. The offset is applied as
/// interfaces.md section 2 says: turn right by `right` about the unit's
/// up-down axis, then tilt up by `up`.
pub fn camera_pointing(az: f64, el: f64, right: f64, up: f64) -> (f64, f64) {
    let (a, b) = (right.to_radians(), up.to_radians());
    // direction in the unit's frame: forward, right, up
    let d = [b.cos() * a.cos(), b.cos() * a.sin(), b.sin()];
    let (az_r, el_r) = (az.to_radians(), el.to_radians());
    // unit axes in east, north, up
    let fwd = [az_r.sin() * el_r.cos(), az_r.cos() * el_r.cos(), el_r.sin()];
    let rgt = [az_r.cos(), -az_r.sin(), 0.0];
    let upv = [-az_r.sin() * el_r.sin(), -az_r.cos() * el_r.sin(), el_r.cos()];
    let v: Vec<f64> = (0..3).map(|k| d[0] * fwd[k] + d[1] * rgt[k] + d[2] * upv[k]).collect();
    let mut azo = v[0].atan2(v[1]).to_degrees();
    if azo < 0.0 {
        azo += 360.0;
    }
    if azo >= 359.9995 {
        azo = 0.0;
    }
    (azo, v[2].clamp(-1.0, 1.0).asin().to_degrees())
}
