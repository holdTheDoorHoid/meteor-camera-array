//! Small 3-D vector toolkit used by every other module.
//!
//! Frames used in this crate (all right-handed):
//! - unit frame: x = right, y = forward (along the boresight), z = up,
//!   as seen looking out from behind the unit.
//! - ENU frame at the site: x = east, y = north, z = up.
//! - ECEF: Earth-centred, z through the North Pole, x through longitude 0.

use std::ops::{Add, Mul, Neg, Sub};

/// One degree in radians.
pub const DEG: f64 = std::f64::consts::PI / 180.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl V3 {
    pub const fn new(x: f64, y: f64, z: f64) -> V3 {
        V3 { x, y, z }
    }
    pub fn dot(self, o: V3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        V3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn norm(self) -> f64 {
        self.dot(self).sqrt()
    }
    /// Unit vector in the same direction (the zero vector is returned unchanged).
    pub fn unit(self) -> V3 {
        let n = self.norm();
        if n > 0.0 {
            self * (1.0 / n)
        } else {
            self
        }
    }
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        V3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        V3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f64> for V3 {
    type Output = V3;
    fn mul(self, k: f64) -> V3 {
        V3::new(self.x * k, self.y * k, self.z * k)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        V3::new(-self.x, -self.y, -self.z)
    }
}

/// Angle between two vectors in radians (robust for small and large angles).
pub fn angle(a: V3, b: V3) -> f64 {
    a.cross(b).norm().atan2(a.dot(b))
}

/// Point a fraction `t` of the way along the great-circle arc from `a` to `b`.
pub fn slerp(a: V3, b: V3, t: f64) -> V3 {
    let th = angle(a, b);
    if th < 1e-12 {
        return a;
    }
    let s = th.sin();
    if s.abs() < 1e-9 {
        return (a * (1.0 - t) + b * t).unit();
    }
    (a * (((1.0 - t) * th).sin() / s) + b * ((t * th).sin() / s)).unit()
}

/// Closed ring of unit vectors with extra points inserted so that no
/// great-circle step is longer than `max_step` radians. The output does not
/// repeat the first point at the end.
pub fn densify_ring(ring: &[V3], max_step: f64) -> Vec<V3> {
    let n = ring.len();
    let mut out = Vec::new();
    if n == 0 {
        return out;
    }
    let step = if max_step > 1e-6 { max_step } else { 1e-6 };
    for i in 0..n {
        let a = ring[i];
        let b = ring[(i + 1) % n];
        let k = ((angle(a, b) / step).ceil() as usize).clamp(1, 100_000);
        for j in 0..k {
            out.push(slerp(a, b, j as f64 / k as f64));
        }
    }
    out
}

/// Shortest distance between two line segments p1-q1 and p2-q2
/// (Ericson, Real-Time Collision Detection, 5.1.9).
pub fn segment_distance(p1: V3, q1: V3, p2: V3, q2: V3) -> f64 {
    const EPS: f64 = 1e-12;
    let d1 = q1 - p1;
    let d2 = q2 - p2;
    let r = p1 - p2;
    let a = d1.dot(d1);
    let e = d2.dot(d2);
    let f = d2.dot(r);
    let (s, t);
    if a <= EPS && e <= EPS {
        return r.norm();
    }
    if a <= EPS {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = d1.dot(r);
        if e <= EPS {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let mut s0 = if denom > EPS {
                ((b * f - c * e) / denom).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut t0 = (b * s0 + f) / e;
            if t0 < 0.0 {
                t0 = 0.0;
                s0 = (-c / a).clamp(0.0, 1.0);
            } else if t0 > 1.0 {
                t0 = 1.0;
                s0 = ((b - c) / a).clamp(0.0, 1.0);
            }
            s = s0;
            t = t0;
        }
    }
    ((p1 + d1 * s) - (p2 + d2 * t)).norm()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angle_and_slerp() {
        let a = V3::new(1.0, 0.0, 0.0);
        let b = V3::new(0.0, 1.0, 0.0);
        assert!((angle(a, b) - 90.0 * DEG).abs() < 1e-12);
        let m = slerp(a, b, 0.5);
        assert!((angle(a, m) - 45.0 * DEG).abs() < 1e-12);
        assert!((m.norm() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn densify_keeps_steps_short() {
        let ring = [
            V3::new(1.0, 0.0, 0.0),
            V3::new(0.0, 1.0, 0.0),
            V3::new(0.0, 0.0, 1.0),
        ];
        let d = densify_ring(&ring, 1.0 * DEG);
        for i in 0..d.len() {
            let s = angle(d[i], d[(i + 1) % d.len()]);
            assert!(s <= 1.0 * DEG + 1e-9);
        }
        assert_eq!(d.len(), 270);
    }

    #[test]
    fn segment_distances() {
        let o = V3::new(0.0, 0.0, 0.0);
        // Parallel segments 2 apart.
        let d = segment_distance(o, V3::new(1.0, 0.0, 0.0), V3::new(0.0, 2.0, 0.0), V3::new(1.0, 2.0, 0.0));
        assert!((d - 2.0).abs() < 1e-12);
        // Crossing segments.
        let d = segment_distance(
            V3::new(-1.0, 0.0, 0.0),
            V3::new(1.0, 0.0, 0.0),
            V3::new(0.0, -1.0, 0.0),
            V3::new(0.0, 1.0, 0.0),
        );
        assert!(d.abs() < 1e-12);
        // Skew lines one above the other.
        let d = segment_distance(
            V3::new(-1.0, 0.0, 0.0),
            V3::new(1.0, 0.0, 0.0),
            V3::new(0.0, -1.0, 3.0),
            V3::new(0.0, 1.0, 3.0),
        );
        assert!((d - 3.0).abs() < 1e-12);
        // Ends apart along the same line.
        let d = segment_distance(o, V3::new(1.0, 0.0, 0.0), V3::new(4.0, 0.0, 0.0), V3::new(5.0, 0.0, 0.0));
        assert!((d - 3.0).abs() < 1e-12);
    }
}
