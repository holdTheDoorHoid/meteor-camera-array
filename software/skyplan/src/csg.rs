//! A very small solid modeller: boxes and cones placed in their own frames,
//! combined by union, difference and intersection.
//!
//! The same tree is used twice: written out as OpenSCAD (`to_scad`), and
//! evaluated here (`contains`, `sdf`) so that skyplan can check the solid it
//! writes, by calculation, without OpenSCAD. Every primitive is placed with
//! an explicit matrix (`multmatrix`), so there is no chain of rotations that
//! could be read two ways.

use crate::geom::V3;

/// A right-handed orthonormal frame: local (x, y, z) maps to
/// `o + x * ex + y * ey + z * ez` in the unit frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub o: V3,
    pub ex: V3,
    pub ey: V3,
    pub ez: V3,
}

impl Frame {
    pub fn world() -> Frame {
        Frame { o: V3::new(0.0, 0.0, 0.0), ex: V3::new(1.0, 0.0, 0.0), ey: V3::new(0.0, 1.0, 0.0), ez: V3::new(0.0, 0.0, 1.0) }
    }
    pub fn to_world(&self, l: V3) -> V3 {
        self.o + self.ex * l.x + self.ey * l.y + self.ez * l.z
    }
    pub fn to_local(&self, p: V3) -> V3 {
        let d = p - self.o;
        V3::new(d.dot(self.ex), d.dot(self.ey), d.dot(self.ez))
    }
    /// Same axes, origin moved to a local point.
    pub fn moved(&self, l: V3) -> Frame {
        Frame { o: self.to_world(l), ..*self }
    }
    /// Determinant of the axes (+1 for a proper rotation, -1 for a mirror).
    pub fn det(&self) -> f64 {
        self.ex.dot(self.ey.cross(self.ez))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// Axis-aligned box in the local frame, from `lo` to `hi`.
    Cuboid { lo: V3, hi: V3 },
    /// Cone (or cylinder when r0 == r1) along local z, from z0 to z1.
    Cone { z0: f64, z1: f64, r0: f64, r1: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub lo: V3,
    pub hi: V3,
}

impl Aabb {
    pub fn empty() -> Aabb {
        Aabb { lo: V3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY), hi: V3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY) }
    }
    pub fn add(&mut self, p: V3) {
        self.lo = V3::new(self.lo.x.min(p.x), self.lo.y.min(p.y), self.lo.z.min(p.z));
        self.hi = V3::new(self.hi.x.max(p.x), self.hi.y.max(p.y), self.hi.z.max(p.z));
    }
    pub fn merge(&self, o: &Aabb) -> Aabb {
        let mut a = *self;
        if o.lo.x <= o.hi.x {
            a.add(o.lo);
            a.add(o.hi);
        }
        a
    }
    pub fn intersect(&self, o: &Aabb) -> Aabb {
        Aabb {
            lo: V3::new(self.lo.x.max(o.lo.x), self.lo.y.max(o.lo.y), self.lo.z.max(o.lo.z)),
            hi: V3::new(self.hi.x.min(o.hi.x), self.hi.y.min(o.hi.y), self.hi.z.min(o.hi.z)),
        }
    }
    pub fn contains(&self, p: V3) -> bool {
        p.x >= self.lo.x && p.x <= self.hi.x && p.y >= self.lo.y && p.y <= self.hi.y && p.z >= self.lo.z && p.z <= self.hi.z
    }
    pub fn size(&self) -> V3 {
        self.hi - self.lo
    }
}

#[derive(Clone, Debug)]
pub enum Kind {
    Prim(Frame, Shape),
    Union(Vec<Node>),
    Diff(Box<Node>, Vec<Node>),
    Inter(Vec<Node>),
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: Kind,
    pub bb: Aabb,
    pub comment: Option<String>,
    pub color: Option<String>,
}

fn prim_aabb(f: &Frame, s: &Shape) -> Aabb {
    let mut bb = Aabb::empty();
    let (lo, hi) = match *s {
        Shape::Cuboid { lo, hi } => (lo, hi),
        Shape::Cone { z0, z1, r0, r1 } => {
            let r = r0.max(r1);
            (V3::new(-r, -r, z0), V3::new(r, r, z1))
        }
    };
    for i in 0..8 {
        let x = if i & 1 == 0 { lo.x } else { hi.x };
        let y = if i & 2 == 0 { lo.y } else { hi.y };
        let z = if i & 4 == 0 { lo.z } else { hi.z };
        bb.add(f.to_world(V3::new(x, y, z)));
    }
    bb
}

impl Node {
    pub fn prim(f: Frame, s: Shape) -> Node {
        Node { bb: prim_aabb(&f, &s), kind: Kind::Prim(f, s), comment: None, color: None }
    }
    pub fn cuboid(f: Frame, lo: V3, hi: V3) -> Node {
        Node::prim(f, Shape::Cuboid { lo, hi })
    }
    pub fn cyl(f: Frame, z0: f64, z1: f64, r: f64) -> Node {
        Node::prim(f, Shape::Cone { z0, z1, r0: r, r1: r })
    }
    pub fn cone(f: Frame, z0: f64, z1: f64, r0: f64, r1: f64) -> Node {
        Node::prim(f, Shape::Cone { z0, z1, r0, r1 })
    }
    /// Ring (tube) along local z.
    pub fn tube(f: Frame, z0: f64, z1: f64, r_in: f64, r_out: f64) -> Node {
        Node::diff(Node::cyl(f, z0, z1, r_out), vec![Node::cyl(f, z0 - 0.05, z1 + 0.05, r_in)])
    }
    pub fn union(v: Vec<Node>) -> Node {
        let bb = v.iter().fold(Aabb::empty(), |a, n| a.merge(&n.bb));
        Node { kind: Kind::Union(v), bb, comment: None, color: None }
    }
    pub fn diff(a: Node, cuts: Vec<Node>) -> Node {
        let bb = a.bb;
        Node { kind: Kind::Diff(Box::new(a), cuts), bb, comment: None, color: None }
    }
    pub fn inter(v: Vec<Node>) -> Node {
        let bb = v.iter().skip(1).fold(v.first().map(|n| n.bb).unwrap_or(Aabb::empty()), |a, n| a.intersect(&n.bb));
        Node { kind: Kind::Inter(v), bb, comment: None, color: None }
    }
    pub fn note(mut self, c: &str) -> Node {
        self.comment = Some(c.to_string());
        self
    }
    pub fn colored(mut self, c: &str) -> Node {
        self.color = Some(c.to_string());
        self
    }

    pub fn contains(&self, p: V3) -> bool {
        if !self.bb.contains(p) {
            return false;
        }
        match &self.kind {
            Kind::Prim(f, s) => prim_contains(f, s, p),
            Kind::Union(v) => v.iter().any(|n| n.contains(p)),
            Kind::Diff(a, cuts) => a.contains(p) && !cuts.iter().any(|n| n.contains(p)),
            Kind::Inter(v) => v.iter().all(|n| n.contains(p)),
        }
    }

    /// Signed distance (negative inside). Exact for boxes and cylinders; a
    /// cone is treated as a cylinder of its larger radius, which can only
    /// make distances look smaller (the safe side for wall checks). Union and
    /// difference use the usual min / max combination, a bound that is exact
    /// outside the solid and never larger than the true distance.
    pub fn sdf(&self, p: V3) -> f64 {
        match &self.kind {
            Kind::Prim(f, s) => prim_sdf(f, s, p),
            Kind::Union(v) => v.iter().map(|n| n.sdf(p)).fold(f64::INFINITY, f64::min),
            Kind::Diff(a, cuts) => cuts.iter().map(|n| -n.sdf(p)).fold(a.sdf(p), f64::max),
            Kind::Inter(v) => v.iter().map(|n| n.sdf(p)).fold(f64::NEG_INFINITY, f64::max),
        }
    }

    /// Points on the surfaces of every primitive in the tree, about `step`
    /// apart (the faces of cut-away pieces included).
    pub fn surface_points(&self, step: f64, out: &mut Vec<V3>) {
        match &self.kind {
            Kind::Prim(f, s) => prim_surface(f, s, step, out),
            Kind::Union(v) | Kind::Inter(v) => v.iter().for_each(|n| n.surface_points(step, out)),
            Kind::Diff(a, cuts) => {
                a.surface_points(step, out);
                cuts.iter().for_each(|n| n.surface_points(step, out));
            }
        }
    }

    pub fn count_prims(&self) -> usize {
        match &self.kind {
            Kind::Prim(..) => 1,
            Kind::Union(v) | Kind::Inter(v) => v.iter().map(|n| n.count_prims()).sum(),
            Kind::Diff(a, cuts) => a.count_prims() + cuts.iter().map(|n| n.count_prims()).sum::<usize>(),
        }
    }

    pub fn to_scad(&self, indent: usize, out: &mut String) {
        let pad = " ".repeat(indent);
        if let Some(c) = &self.comment {
            out.push_str(&format!("{pad}// {c}\n"));
        }
        let mut ind = indent;
        if let Some(col) = &self.color {
            out.push_str(&format!("{pad}color(\"{col}\")\n"));
            ind += 2;
        }
        let pad = " ".repeat(ind);
        match &self.kind {
            Kind::Prim(f, s) => {
                let m = format!(
                    "multmatrix([[{}, {}, {}, {}], [{}, {}, {}, {}], [{}, {}, {}, {}], [0, 0, 0, 1]])",
                    n(f.ex.x),
                    n(f.ey.x),
                    n(f.ez.x),
                    n(f.o.x),
                    n(f.ex.y),
                    n(f.ey.y),
                    n(f.ez.y),
                    n(f.o.y),
                    n(f.ex.z),
                    n(f.ey.z),
                    n(f.ez.z),
                    n(f.o.z)
                );
                match *s {
                    Shape::Cuboid { lo, hi } => out.push_str(&format!(
                        "{pad}{m} translate([{}, {}, {}]) cube([{}, {}, {}]);\n",
                        n(lo.x),
                        n(lo.y),
                        n(lo.z),
                        n(hi.x - lo.x),
                        n(hi.y - lo.y),
                        n(hi.z - lo.z)
                    )),
                    Shape::Cone { z0, z1, r0, r1 } => {
                        if (r0 - r1).abs() < 1e-9 {
                            out.push_str(&format!("{pad}{m} translate([0, 0, {}]) cylinder(h = {}, r = {});\n", n(z0), n(z1 - z0), n(r0)))
                        } else {
                            out.push_str(&format!(
                                "{pad}{m} translate([0, 0, {}]) cylinder(h = {}, r1 = {}, r2 = {});\n",
                                n(z0),
                                n(z1 - z0),
                                n(r0),
                                n(r1)
                            ))
                        }
                    }
                }
            }
            Kind::Union(v) => {
                out.push_str(&format!("{pad}union() {{\n"));
                v.iter().for_each(|c| c.to_scad(ind + 2, out));
                out.push_str(&format!("{pad}}}\n"));
            }
            Kind::Inter(v) => {
                out.push_str(&format!("{pad}intersection() {{\n"));
                v.iter().for_each(|c| c.to_scad(ind + 2, out));
                out.push_str(&format!("{pad}}}\n"));
            }
            Kind::Diff(a, cuts) => {
                out.push_str(&format!("{pad}difference() {{\n"));
                a.to_scad(ind + 2, out);
                cuts.iter().for_each(|c| c.to_scad(ind + 2, out));
                out.push_str(&format!("{pad}}}\n"));
            }
        }
    }
}

/// Number formatting for OpenSCAD: fixed decimals, never "-0".
pub fn n(x: f64) -> String {
    let s = format!("{:.4}", x);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" || s.is_empty() {
        "0".into()
    } else {
        s
    }
}

fn prim_contains(f: &Frame, s: &Shape, p: V3) -> bool {
    let l = f.to_local(p);
    match *s {
        Shape::Cuboid { lo, hi } => l.x >= lo.x && l.x <= hi.x && l.y >= lo.y && l.y <= hi.y && l.z >= lo.z && l.z <= hi.z,
        Shape::Cone { z0, z1, r0, r1 } => {
            if l.z < z0 || l.z > z1 {
                return false;
            }
            let t = if z1 > z0 { (l.z - z0) / (z1 - z0) } else { 0.0 };
            let r = r0 + (r1 - r0) * t;
            l.x * l.x + l.y * l.y <= r * r
        }
    }
}

fn prim_sdf(f: &Frame, s: &Shape, p: V3) -> f64 {
    let l = f.to_local(p);
    match *s {
        Shape::Cuboid { lo, hi } => {
            let c = (lo + hi) * 0.5;
            let h = (hi - lo) * 0.5;
            let q = V3::new((l.x - c.x).abs() - h.x, (l.y - c.y).abs() - h.y, (l.z - c.z).abs() - h.z);
            let outside = V3::new(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0)).norm();
            outside + q.x.max(q.y).max(q.z).min(0.0)
        }
        Shape::Cone { z0, z1, r0, r1 } => {
            let r = r0.max(r1);
            let dr = l.x.hypot(l.y) - r;
            let dz = (l.z - (z0 + z1) / 2.0).abs() - (z1 - z0) / 2.0;
            dr.max(0.0).hypot(dz.max(0.0)) + dr.max(dz).min(0.0)
        }
    }
}

fn prim_surface(f: &Frame, s: &Shape, step: f64, out: &mut Vec<V3>) {
    let steps = |len: f64| ((len / step).ceil() as usize).clamp(1, 2000);
    match *s {
        Shape::Cuboid { lo, hi } => {
            let (nx, ny, nz) = (steps(hi.x - lo.x), steps(hi.y - lo.y), steps(hi.z - lo.z));
            let lerp = |a: f64, b: f64, i: usize, k: usize| a + (b - a) * i as f64 / k as f64;
            for i in 0..=nx {
                for j in 0..=ny {
                    for k in [0, nz] {
                        out.push(f.to_world(V3::new(lerp(lo.x, hi.x, i, nx), lerp(lo.y, hi.y, j, ny), lerp(lo.z, hi.z, k, nz))));
                    }
                }
                for k in 0..=nz {
                    for j in [0, ny] {
                        out.push(f.to_world(V3::new(lerp(lo.x, hi.x, i, nx), lerp(lo.y, hi.y, j, ny), lerp(lo.z, hi.z, k, nz))));
                    }
                }
            }
            for j in 0..=ny {
                for k in 0..=nz {
                    for i in [0, nx] {
                        out.push(f.to_world(V3::new(lerp(lo.x, hi.x, i, nx), lerp(lo.y, hi.y, j, ny), lerp(lo.z, hi.z, k, nz))));
                    }
                }
            }
        }
        Shape::Cone { z0, z1, r0, r1 } => {
            let nz = steps(z1 - z0);
            for k in 0..=nz {
                let t = k as f64 / nz as f64;
                let z = z0 + (z1 - z0) * t;
                let r = r0 + (r1 - r0) * t;
                let na = steps(2.0 * std::f64::consts::PI * r).max(8);
                for a in 0..na {
                    let th = 2.0 * std::f64::consts::PI * a as f64 / na as f64;
                    out.push(f.to_world(V3::new(r * th.cos(), r * th.sin(), z)));
                }
            }
            for (z, r) in [(z0, r0), (z1, r1)] {
                let nr = steps(r);
                for i in 0..nr {
                    let rr = r * i as f64 / nr as f64;
                    let na = steps(2.0 * std::f64::consts::PI * rr).max(1);
                    for a in 0..na {
                        let th = 2.0 * std::f64::consts::PI * a as f64 / na as f64;
                        out.push(f.to_world(V3::new(rr * th.cos(), rr * th.sin(), z)));
                    }
                }
            }
        }
    }
}

/// Volume of a solid by counting grid cells whose centres are inside, mm^3.
pub fn volume(node: &Node, step: f64) -> f64 {
    let bb = node.bb;
    let s = bb.size();
    let (nx, ny, nz) = ((s.x / step).ceil() as usize, (s.y / step).ceil() as usize, (s.z / step).ceil() as usize);
    let mut count = 0usize;
    for i in 0..nx {
        let x = bb.lo.x + (i as f64 + 0.5) * step;
        for j in 0..ny {
            let y = bb.lo.y + (j as f64 + 0.5) * step;
            for k in 0..nz {
                let z = bb.lo.z + (k as f64 + 0.5) * step;
                if node.contains(V3::new(x, y, z)) {
                    count += 1;
                }
            }
        }
    }
    count as f64 * step * step * step
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tilted() -> Frame {
        let (r, u, f) = crate::layout::frame(20f64.to_radians(), -12f64.to_radians());
        Frame { o: V3::new(5.0, -3.0, 2.0), ex: r * -1.0, ey: u, ez: f }
    }

    #[test]
    fn frames_are_proper_rotations() {
        let f = tilted();
        assert!((f.det() - 1.0).abs() < 1e-12);
        let p = V3::new(1.0, 2.0, 3.0);
        assert!((f.to_local(f.to_world(p)) - p).norm() < 1e-12);
    }

    #[test]
    fn primitives_and_booleans() {
        let f = tilted();
        let c = Node::cyl(f, 0.0, 10.0, 3.0);
        assert!(c.contains(f.to_world(V3::new(2.9, 0.0, 5.0))));
        assert!(!c.contains(f.to_world(V3::new(3.1, 0.0, 5.0))));
        assert!((c.sdf(f.to_world(V3::new(5.0, 0.0, 5.0))) - 2.0).abs() < 1e-9);
        assert!((c.sdf(f.to_world(V3::new(0.0, 0.0, 12.0))) - 2.0).abs() < 1e-9);
        let b = Node::cuboid(f, V3::new(-1.0, -1.0, -1.0), V3::new(1.0, 1.0, 1.0));
        assert!((b.sdf(f.to_world(V3::new(4.0, 0.0, 0.0))) - 3.0).abs() < 1e-9);
        assert!((b.sdf(f.to_world(V3::new(0.0, 0.0, 0.0))) + 1.0).abs() < 1e-9);
        let d = Node::diff(c.clone(), vec![Node::cyl(f, -1.0, 11.0, 1.0)]);
        assert!(!d.contains(f.to_world(V3::new(0.5, 0.0, 5.0))));
        assert!(d.contains(f.to_world(V3::new(2.0, 0.0, 5.0))));
        let k = Node::cone(f, 0.0, 10.0, 1.0, 3.0);
        assert!(k.contains(f.to_world(V3::new(2.5, 0.0, 9.0))));
        assert!(!k.contains(f.to_world(V3::new(2.5, 0.0, 1.0))));
    }

    #[test]
    fn grid_volume_matches_a_cylinder() {
        let c = Node::cyl(tilted(), 0.0, 20.0, 10.0);
        let v = volume(&c, 0.5);
        let exact = std::f64::consts::PI * 100.0 * 20.0;
        assert!((v - exact).abs() / exact < 0.01, "{v} vs {exact}");
    }

    #[test]
    fn scad_matrix_matches_the_frame() {
        let f = tilted();
        let mut s = String::new();
        Node::cyl(f, 0.0, 1.0, 1.0).to_scad(0, &mut s);
        // First row of the matrix is (ex.x, ey.x, ez.x, o.x).
        assert!(s.contains(&format!("[[{}, {}, {}, {}]", n(f.ex.x), n(f.ey.x), n(f.ez.x), n(f.o.x))));
        assert_eq!(n(-0.00001), "0");
        assert_eq!(n(2.5), "2.5");
    }
}
