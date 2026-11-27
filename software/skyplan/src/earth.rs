//! Spherical Earth: the site, directions in the sky, and points on a shell
//! at a given height (where meteors are seen, typically 70 to 120 km up).

use crate::geom::{angle, V3, DEG};
use crate::Result;

/// Mean Earth radius, km. The Earth is treated as a sphere.
pub const R_EARTH_KM: f64 = 6371.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub lat_deg: f64,
    pub lon_deg: f64,
}

impl Site {
    pub fn new(lat_deg: f64, lon_deg: f64) -> Result<Site> {
        if !(lat_deg.is_finite() && lat_deg.abs() <= 89.0) {
            return Err("latitude must be between -89 and 89 degrees".into());
        }
        if !(lon_deg.is_finite() && lon_deg.abs() <= 180.0) {
            return Err("longitude must be between -180 and 180 degrees".into());
        }
        Ok(Site { lat_deg, lon_deg })
    }

    /// East, north, up unit vectors at the site, in Earth-centred coordinates.
    pub fn enu(&self) -> (V3, V3, V3) {
        let (sf, cf) = (self.lat_deg * DEG).sin_cos();
        let (sl, cl) = (self.lon_deg * DEG).sin_cos();
        let e = V3::new(-sl, cl, 0.0);
        let n = V3::new(-sf * cl, -sf * sl, cf);
        let u = V3::new(cf * cl, cf * sl, sf);
        (e, n, u)
    }

    pub fn enu_to_ecef(&self, d: V3) -> V3 {
        let (e, n, u) = self.enu();
        e * d.x + n * d.y + u * d.z
    }

    pub fn ecef_to_enu(&self, p: V3) -> V3 {
        let (e, n, u) = self.enu();
        V3::new(p.dot(e), p.dot(n), p.dot(u))
    }

    pub fn up(&self) -> V3 {
        self.enu().2
    }
}

/// The unit's boresight direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointing {
    /// Degrees east of true north.
    pub az_deg: f64,
    /// Degrees above the horizon.
    pub el_deg: f64,
}

impl Pointing {
    pub fn new(az_deg: f64, el_deg: f64) -> Result<Pointing> {
        if !az_deg.is_finite() || !el_deg.is_finite() || !(-10.0..=90.0).contains(&el_deg) {
            return Err("elevation must be between -10 and 90 degrees".into());
        }
        Ok(Pointing { az_deg: az_deg.rem_euclid(360.0), el_deg })
    }

    /// Turn a direction in the unit frame (x right, y forward, z up) into
    /// east-north-up at the site. The unit is assumed level side to side.
    pub fn unit_to_enu(&self, v: V3) -> V3 {
        let (sa, ca) = (self.az_deg * DEG).sin_cos();
        let (se, ce) = (self.el_deg * DEG).sin_cos();
        let right = V3::new(ca, -sa, 0.0);
        let fwd = V3::new(sa * ce, ca * ce, se);
        let up = V3::new(-sa * se, -ca * se, ce);
        right * v.x + fwd * v.y + up * v.z
    }
}

/// Direction (east-north-up unit vector) for an elevation and azimuth.
pub fn enu_from_alt_az(alt_deg: f64, az_deg: f64) -> V3 {
    let (sa, ca) = (az_deg * DEG).sin_cos();
    let (se, ce) = (alt_deg * DEG).sin_cos();
    V3::new(sa * ce, ca * ce, se)
}

/// (elevation, azimuth) in degrees of an east-north-up direction.
pub fn alt_az(d: V3) -> (f64, f64) {
    let d = d.unit();
    let alt = d.z.clamp(-1.0, 1.0).asin() / DEG;
    let az = d.x.atan2(d.y) / DEG;
    (alt, az.rem_euclid(360.0))
}

/// Where a line of sight from the site (east-north-up direction `d`) meets
/// the shell `h_km` above the ground. Returns the Earth-centred point (km).
pub fn shell_point(site: &Site, d_enu: V3, h_km: f64) -> V3 {
    let d = d_enu.unit();
    let r = R_EARTH_KM;
    let u = d.z;
    let s = -r * u + (r * r * u * u + 2.0 * r * h_km + h_km * h_km).sqrt();
    site.up() * r + site.enu_to_ecef(d) * s
}

/// Slant distance from the site to the shell along elevation `el_deg`.
pub fn slant_range_km(el_deg: f64, h_km: f64) -> f64 {
    let r = R_EARTH_KM;
    let u = (el_deg * DEG).sin();
    -r * u + (r * r * u * u + 2.0 * r * h_km + h_km * h_km).sqrt()
}

/// Ground distance (km, along the Earth's surface) from the site to the
/// point directly below an Earth-centred point.
pub fn ground_distance_km(site: &Site, p: V3) -> f64 {
    R_EARTH_KM * angle(site.up(), p)
}

/// Latitude and longitude (degrees) of an Earth-centred point.
pub fn lat_lon(p: V3) -> (f64, f64) {
    let q = p.unit();
    (q.z.clamp(-1.0, 1.0).asin() / DEG, q.y.atan2(q.x) / DEG)
}

/// Unit vector for a latitude and longitude.
pub fn from_lat_lon(lat_deg: f64, lon_deg: f64) -> V3 {
    let (sf, cf) = (lat_deg * DEG).sin_cos();
    let (sl, cl) = (lon_deg * DEG).sin_cos();
    V3::new(cf * cl, cf * sl, sf)
}

/// Lambert azimuthal equal-area map centred on the site, drawn on a sphere
/// of radius `radius_km` (the shell). Areas on this map are true areas on
/// the shell, which is what makes overlap areas honest.
#[derive(Clone, Copy, Debug)]
pub struct EqualArea {
    pub e: V3,
    pub n: V3,
    pub u: V3,
    pub radius_km: f64,
}

impl EqualArea {
    pub fn new(site: &Site, radius_km: f64) -> EqualArea {
        let (e, n, u) = site.enu();
        EqualArea { e, n, u, radius_km }
    }
    /// Map coordinates (km east, km north) of a direction from the Earth's
    /// centre. Returns None very near the antipode, where the map breaks.
    pub fn project(&self, q: V3) -> Option<(f64, f64)> {
        let q = q.unit();
        let c = q.dot(self.u);
        if c < -0.999 {
            return None;
        }
        let k = (2.0 / (1.0 + c)).sqrt();
        Some((self.radius_km * k * q.dot(self.e), self.radius_km * k * q.dot(self.n)))
    }
    pub fn project_ll(&self, lat: f64, lon: f64) -> Option<(f64, f64)> {
        self.project(from_lat_lon(lat, lon))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zenith_line_of_sight_is_straight_up() {
        let site = Site::new(39.95, -75.16).unwrap();
        let p = shell_point(&site, V3::new(0.0, 0.0, 1.0), 100.0);
        assert!((p.norm() - (R_EARTH_KM + 100.0)).abs() < 1e-9);
        assert!(ground_distance_km(&site, p) < 1e-6);
        let (lat, lon) = lat_lon(p);
        assert!((lat - 39.95).abs() < 1e-9 && (lon + 75.16).abs() < 1e-9);
    }

    #[test]
    fn horizon_ray_reaches_the_tangent_distance() {
        let site = Site::new(0.0, 0.0).unwrap();
        let p = shell_point(&site, V3::new(0.0, 1.0, 0.0), 100.0);
        // Slant range to a 100 km shell at zero elevation: sqrt(2Rh + h^2).
        let want = (2.0 * R_EARTH_KM * 100.0 + 100.0_f64.powi(2)).sqrt();
        assert!((slant_range_km(0.0, 100.0) - want).abs() < 1e-9);
        assert!((p.norm() - (R_EARTH_KM + 100.0)).abs() < 1e-9);
        // Ground distance: R * acos(R / (R + h)).
        let g = R_EARTH_KM * (R_EARTH_KM / (R_EARTH_KM + 100.0)).acos();
        assert!((ground_distance_km(&site, p) - g).abs() < 1e-6);
        assert!((g - 1121.0).abs() < 5.0);
    }

    #[test]
    fn pointing_frame_round_trip() {
        let p = Pointing::new(120.0, 35.0).unwrap();
        let f = p.unit_to_enu(V3::new(0.0, 1.0, 0.0));
        let (alt, az) = alt_az(f);
        assert!((alt - 35.0).abs() < 1e-9 && (az - 120.0).abs() < 1e-9);
        let r = p.unit_to_enu(V3::new(1.0, 0.0, 0.0));
        assert!(r.z.abs() < 1e-12, "right axis stays level");
        let (_, az_r) = alt_az(r);
        assert!((az_r - 210.0).abs() < 1e-9, "right of SE-facing is SW");
    }

    #[test]
    fn equal_area_map_preserves_area() {
        // A small square in latitude-longitude near 41N: compare the map area
        // with the exact area on the sphere.
        let site = Site::new(39.95, -75.16).unwrap();
        let rs = R_EARTH_KM + 100.0;
        let m = EqualArea::new(&site, rs);
        let (la0, la1, lo0, lo1) = (41.0_f64, 42.0_f64, -73.0_f64, -71.0_f64);
        let exact = rs * rs * (lo1 - lo0) * DEG * ((la1 * DEG).sin() - (la0 * DEG).sin());
        // Shoelace on a densely sampled outline.
        let mut pts = Vec::new();
        let n = 400;
        for i in 0..n {
            pts.push(m.project_ll(la0, lo0 + (lo1 - lo0) * i as f64 / n as f64).unwrap());
        }
        for i in 0..n {
            pts.push(m.project_ll(la0 + (la1 - la0) * i as f64 / n as f64, lo1).unwrap());
        }
        for i in 0..n {
            pts.push(m.project_ll(la1, lo1 - (lo1 - lo0) * i as f64 / n as f64).unwrap());
        }
        for i in 0..n {
            pts.push(m.project_ll(la1 - (la1 - la0) * i as f64 / n as f64, lo0).unwrap());
        }
        let mut a = 0.0;
        for i in 0..pts.len() {
            let (x0, y0) = pts[i];
            let (x1, y1) = pts[(i + 1) % pts.len()];
            a += x0 * y1 - x1 * y0;
        }
        let a = a.abs() / 2.0;
        assert!((a - exact).abs() / exact < 1e-5, "{a} vs {exact}");
    }
}
