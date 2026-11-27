//! Polygons on the unit sphere: areas, convex clipping, unions.
//!
//! A camera's view is a convex spherical polygon: four great-circle edges.
//! Intersections of such views are convex too, so union areas are computed
//! exactly by inclusion-exclusion over intersections (no sampling).

use crate::geom::{angle, densify_ring, slerp, V3};

/// Signed solid angle of the spherical triangle a-b-c (Van Oosterom and
/// Strackee, 1983). Positive when a, b, c run anticlockwise seen from outside.
pub fn triangle_solid_angle(a: V3, b: V3, c: V3) -> f64 {
    let num = a.dot(b.cross(c));
    let den = 1.0 + a.dot(b) + b.dot(c) + c.dot(a);
    2.0 * num.atan2(den)
}

/// Signed area (steradians) of a simple spherical polygon with great-circle
/// edges, by a fan of triangles from the first vertex. Vertices are unit
/// vectors; the ring is not closed (first point not repeated).
pub fn signed_area(ring: &[V3]) -> f64 {
    if ring.len() < 3 {
        return 0.0;
    }
    let a = ring[0];
    let mut s = 0.0;
    for i in 1..ring.len() - 1 {
        s += triangle_solid_angle(a, ring[i], ring[i + 1]);
    }
    s
}

/// A convex spherical polygon, held two ways: its corners (anticlockwise seen
/// from outside) and the inward normals of the great circles that bound it.
/// A direction p is inside when n . p >= 0 for every normal.
#[derive(Clone, Debug, PartialEq)]
pub struct ConvexPoly {
    pub verts: Vec<V3>,
    pub normals: Vec<V3>,
}

impl ConvexPoly {
    /// Build from corners; the corners are reordered anticlockwise if needed.
    /// Normals are taken from the edges.
    pub fn from_corners(mut verts: Vec<V3>) -> ConvexPoly {
        if signed_area(&verts) < 0.0 {
            verts.reverse();
        }
        let n = verts.len();
        let normals = (0..n).map(|i| verts[i].cross(verts[(i + 1) % n]).unit()).collect();
        ConvexPoly { verts, normals }
    }

    pub fn is_empty(&self) -> bool {
        self.verts.len() < 3
    }

    pub fn area(&self) -> f64 {
        signed_area(&self.verts).abs()
    }

    /// Inside or on the boundary, with a tolerance in radians (approximately).
    pub fn contains(&self, p: V3, tol: f64) -> bool {
        self.normals.iter().all(|n| n.dot(p) >= -tol)
    }

    /// Strictly inside by at least `eps` (radians, approximately).
    pub fn contains_strict(&self, p: V3, eps: f64) -> bool {
        self.normals.iter().all(|n| n.dot(p) > eps)
    }

    /// Intersection with another convex polygon.
    pub fn intersect(&self, other: &ConvexPoly) -> ConvexPoly {
        let mut v = self.verts.clone();
        for n in &other.normals {
            if v.len() < 3 {
                break;
            }
            v = clip_halfspace(&v, *n);
        }
        if v.len() < 3 {
            v.clear();
        }
        let mut normals = self.normals.clone();
        normals.extend(other.normals.iter().copied());
        ConvexPoly { verts: v, normals }
    }

    /// Clip by extra half-spaces (n . p >= 0).
    pub fn clip(&self, extra: &[V3]) -> ConvexPoly {
        let mut v = self.verts.clone();
        for n in extra {
            if v.len() < 3 {
                break;
            }
            v = clip_halfspace(&v, *n);
        }
        if v.len() < 3 {
            v.clear();
        }
        let mut normals = self.normals.clone();
        normals.extend(extra.iter().copied());
        ConvexPoly { verts: v, normals }
    }

    /// Apply a rotation to every vertex and normal.
    pub fn map(&self, f: impl Fn(V3) -> V3) -> ConvexPoly {
        ConvexPoly { verts: self.verts.iter().map(|&p| f(p)).collect(), normals: self.normals.iter().map(|&n| f(n)).collect() }
    }

    /// Mean of the corners, as a unit vector (inside for a convex polygon).
    pub fn centre(&self) -> V3 {
        let mut s = V3::new(0.0, 0.0, 0.0);
        for &p in &self.verts {
            s = s + p;
        }
        s.unit()
    }
}

/// Sutherland-Hodgman clip of a spherical polygon (great-circle edges) by
/// the hemisphere n . p >= 0. The polygon must lie within one hemisphere.
pub fn clip_halfspace(poly: &[V3], n: V3) -> Vec<V3> {
    let m = poly.len();
    let mut out: Vec<V3> = Vec::with_capacity(m + 2);
    if m == 0 {
        return out;
    }
    let crossing = |a: V3, b: V3, da: f64, db: f64| (a * db.abs() + b * da.abs()).unit();
    for i in 0..m {
        let a = poly[i];
        let b = poly[(i + 1) % m];
        let da = n.dot(a);
        let db = n.dot(b);
        if da >= 0.0 {
            out.push(a);
            if db < 0.0 {
                out.push(crossing(a, b, da, db));
            }
        } else if db >= 0.0 {
            out.push(crossing(a, b, da, db));
        }
    }
    // Drop repeated points.
    let mut clean: Vec<V3> = Vec::with_capacity(out.len());
    for p in out {
        if let Some(&last) = clean.last() {
            if angle(last, p) < 1e-12 {
                continue;
            }
        }
        clean.push(p);
    }
    while clean.len() > 1 && angle(clean[0], clean[clean.len() - 1]) < 1e-12 {
        clean.pop();
    }
    clean
}

/// Measure of the union of convex polygons by inclusion-exclusion over all
/// non-empty intersections. `measure` is applied to each intersection (it may
/// be the solid angle, or an area on the ground). Exact up to `measure`.
pub fn union_measure(polys: &[ConvexPoly], mut measure: impl FnMut(&ConvexPoly) -> f64) -> f64 {
    let mut total = 0.0;
    let mut stack: Vec<(usize, ConvexPoly, usize)> = Vec::new();
    for (i, p) in polys.iter().enumerate() {
        if !p.is_empty() {
            stack.push((i, p.clone(), 1));
        }
    }
    while let Some((last, poly, size)) = stack.pop() {
        let m = measure(&poly);
        total += if size % 2 == 1 { m } else { -m };
        for (j, q) in polys.iter().enumerate().skip(last + 1) {
            let inter = poly.intersect(q);
            if !inter.is_empty() && inter.area() > 1e-14 {
                stack.push((j, inter, size + 1));
            }
        }
    }
    total
}

/// One closed outline of a union. `is_hole` marks an uncovered patch enclosed
/// by the union (a gap between cameras).
#[derive(Clone, Debug)]
pub struct Loop {
    pub points: Vec<V3>,
    pub is_hole: bool,
}

/// Trace the outline of the union of convex polygons: the parts of each
/// polygon's edge that are not inside any other polygon, joined into loops.
/// Returns `None` if the pieces cannot be joined cleanly (for example when two
/// cameras share an edge exactly); callers then fall back to the separate
/// outlines.
pub fn trace_union(polys: &[ConvexPoly], step: f64) -> Option<Vec<Loop>> {
    let eps = 1e-10;
    let kept = |i: usize, p: V3| !polys.iter().enumerate().any(|(j, q)| j != i && !q.is_empty() && q.contains_strict(p, eps));
    let bisect = |i: usize, out_pt: V3, in_pt: V3| {
        // out_pt is not kept, in_pt is kept: find the crossing.
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if kept(i, slerp(out_pt, in_pt, mid)) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        slerp(out_pt, in_pt, hi)
    };
    let mut closed: Vec<Vec<V3>> = Vec::new();
    let mut chains: Vec<Vec<V3>> = Vec::new();
    for (i, poly) in polys.iter().enumerate() {
        if poly.is_empty() {
            continue;
        }
        let s = densify_ring(&poly.verts, step);
        let n = s.len();
        let keep: Vec<bool> = s.iter().map(|&p| kept(i, p)).collect();
        if keep.iter().all(|&k| k) {
            closed.push(s);
            continue;
        }
        if !keep.iter().any(|&k| k) {
            continue;
        }
        let start = (0..n).find(|&k| keep[k] && !keep[(k + n - 1) % n])?;
        let mut cur: Vec<V3> = Vec::new();
        for step_i in 0..n {
            let idx = (start + step_i) % n;
            let prev = (idx + n - 1) % n;
            let next = (idx + 1) % n;
            if !keep[idx] {
                continue;
            }
            if !keep[prev] {
                cur = vec![bisect(i, s[prev], s[idx])];
            }
            cur.push(s[idx]);
            if !keep[next] {
                cur.push(bisect(i, s[next], s[idx]));
                chains.push(std::mem::take(&mut cur));
            }
        }
    }
    let tol = 1e-6;
    let m = chains.len();
    let mut used = vec![false; m];
    let mut loops: Vec<Vec<V3>> = closed;
    for c0 in 0..m {
        if used[c0] {
            continue;
        }
        used[c0] = true;
        let mut pts = chains[c0].clone();
        let start = chains[c0][0];
        let mut guard = 0;
        loop {
            guard += 1;
            if guard > m + 2 {
                return None;
            }
            let end = *pts.last()?;
            let close_d = angle(end, start);
            let mut best: Option<(usize, f64)> = None;
            for (j, ch) in chains.iter().enumerate() {
                if used[j] {
                    continue;
                }
                let d = angle(end, ch[0]);
                if best.map_or(true, |(_, bd)| d < bd) {
                    best = Some((j, d));
                }
            }
            match best {
                Some((j, d)) if d < close_d => {
                    if d > tol {
                        return None;
                    }
                    pts.extend_from_slice(&chains[j][1..]);
                    used[j] = true;
                }
                _ => {
                    if close_d > tol {
                        return None;
                    }
                    pts.pop();
                    break;
                }
            }
        }
        loops.push(pts);
    }
    Some(
        loops
            .into_iter()
            .filter(|l| l.len() >= 3)
            .map(|l| {
                let a = signed_area(&l);
                Loop { points: l, is_hole: a < 0.0 }
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::DEG;
    use std::f64::consts::PI;

    fn x() -> V3 {
        V3::new(1.0, 0.0, 0.0)
    }
    fn y() -> V3 {
        V3::new(0.0, 1.0, 0.0)
    }
    fn z() -> V3 {
        V3::new(0.0, 0.0, 1.0)
    }

    #[test]
    fn octant_is_one_eighth_of_the_sphere() {
        assert!((signed_area(&[x(), y(), z()]) - PI / 2.0).abs() < 1e-12);
        assert!((signed_area(&[x(), z(), y()]) + PI / 2.0).abs() < 1e-12);
    }

    #[test]
    fn lune_area_is_twice_its_angle() {
        // Lune between longitudes 0 and 30 degrees, north pole to south pole,
        // split into two triangles at the equator: area = 2 * angle.
        let a = 30.0 * DEG;
        let p = V3::new(a.cos(), a.sin(), 0.0);
        let ring = [z(), x(), -z(), p];
        // A ring through both poles is degenerate for one fan; use two halves.
        let north = signed_area(&[z(), x(), p]).abs();
        let south = signed_area(&[-z(), p, x()]).abs();
        assert!((north + south - 2.0 * a).abs() < 1e-12);
        let _ = ring;
    }

    #[test]
    fn spherical_cap_area_matches_formula() {
        // Polygon with many vertices on a small circle approximates a cap:
        // area = 2 pi (1 - cos r).
        let r = 20.0 * DEG;
        let n = 20000;
        let ring: Vec<V3> = (0..n)
            .map(|i| {
                let t = 2.0 * PI * i as f64 / n as f64;
                V3::new(r.sin() * t.cos(), r.sin() * t.sin(), r.cos())
            })
            .collect();
        let want = 2.0 * PI * (1.0 - r.cos());
        assert!((signed_area(&ring) - want).abs() / want < 1e-6);
    }

    #[test]
    fn girard_identity_for_triangles() {
        // Area = sum of angles - pi for a spherical triangle.
        let a = V3::new(1.0, 0.2, 0.1).unit();
        let b = V3::new(0.1, 1.0, 0.3).unit();
        let c = V3::new(0.2, 0.3, 1.0).unit();
        let corner = |p: V3, q: V3, r: V3| {
            let t1 = (q - p * p.dot(q)).unit();
            let t2 = (r - p * p.dot(r)).unit();
            angle(t1, t2)
        };
        let sum = corner(a, b, c) + corner(b, c, a) + corner(c, a, b);
        assert!((triangle_solid_angle(a, b, c).abs() - (sum - PI)).abs() < 1e-12);
    }

    #[test]
    fn clipping_an_octant_by_a_hemisphere() {
        let oct = ConvexPoly::from_corners(vec![x(), y(), z()]);
        // Keep x >= y: halves the octant by symmetry.
        let n = V3::new(1.0, -1.0, 0.0).unit();
        let half = oct.clip(&[n]);
        assert!((half.area() - PI / 4.0).abs() < 1e-12);
        // Two octants sharing the face x=0... union of octant (+x+y+z) and (+x-y+z)
        let oct2 = ConvexPoly::from_corners(vec![x(), -y(), z()]);
        let u = union_measure(&[oct.clone(), oct2.clone()], |p| p.area());
        assert!((u - PI).abs() < 1e-9);
        // Union of a polygon with itself is itself.
        let u = union_measure(&[oct.clone(), oct.clone()], |p| p.area());
        assert!((u - PI / 2.0).abs() < 1e-9);
    }

    #[test]
    fn union_of_three_overlapping_caps_like_squares() {
        // Three identical squares shifted along the equator: by inclusion-
        // exclusion the union equals 3A - (overlaps).
        let sq = |lon: f64| {
            let h = 10.0 * DEG;
            let mk = |dl: f64, dz: f64| V3::new((lon + dl).cos() * dz.cos(), (lon + dl).sin() * dz.cos(), dz.sin());
            // Edges of constant longitude are great circles; edges at constant
            // latitude are not, so build the square from great circles through
            // its corners (it is still a convex spherical quadrilateral).
            ConvexPoly::from_corners(vec![mk(-h, -h), mk(h, -h), mk(h, h), mk(-h, h)])
        };
        let a = sq(0.0);
        let b = sq(15.0 * DEG);
        let c = sq(30.0 * DEG);
        let ab = a.intersect(&b).area();
        let bc = b.intersect(&c).area();
        let ac = a.intersect(&c).area();
        assert!(ac < 1e-12);
        let want = a.area() + b.area() + c.area() - ab - bc;
        let got = union_measure(&[a, b, c], |p| p.area());
        assert!((got - want).abs() < 1e-12);
    }

    #[test]
    fn traced_outline_of_two_overlapping_squares() {
        let mk = |lon: f64, lat: f64| V3::new(lon.cos() * lat.cos(), lon.sin() * lat.cos(), lat.sin());
        let h = 10.0 * DEG;
        let a = ConvexPoly::from_corners(vec![mk(-h, -h), mk(h, -h), mk(h, h), mk(-h, h)]);
        let s = 12.0 * DEG;
        let b = ConvexPoly::from_corners(vec![mk(s - h, -h), mk(s + h, -h), mk(s + h, h), mk(s - h, h)]);
        let loops = trace_union(&[a.clone(), b.clone()], 0.5 * DEG).expect("traced");
        assert_eq!(loops.len(), 1);
        assert!(!loops[0].is_hole);
        let traced = signed_area(&loops[0].points);
        let exact = union_measure(&[a, b], |p| p.area());
        assert!((traced - exact).abs() / exact < 1e-6, "{traced} vs {exact}");
    }

    #[test]
    fn traced_outline_finds_a_hole() {
        // Four thin strips around a square hole.
        let mk = |lon: f64, lat: f64| V3::new(lon.cos() * lat.cos(), lon.sin() * lat.cos(), lat.sin());
        let d = DEG;
        let rect = |l0: f64, l1: f64, b0: f64, b1: f64| {
            ConvexPoly::from_corners(vec![mk(l0 * d, b0 * d), mk(l1 * d, b0 * d), mk(l1 * d, b1 * d), mk(l0 * d, b1 * d)])
        };
        // Offsets chosen so that no two edges lie on the same great circle.
        let polys = [
            rect(-11.0, 11.0, 5.0, 10.0),
            rect(-11.5, 11.5, -10.0, -5.5),
            rect(-10.0, -5.0, -12.0, 12.0),
            rect(5.0, 10.5, -12.5, 12.5),
        ];
        let loops = trace_union(&polys, 0.25 * DEG).expect("traced");
        assert_eq!(loops.len(), 2);
        assert_eq!(loops.iter().filter(|l| l.is_hole).count(), 1);
    }
}
