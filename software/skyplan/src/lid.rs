//! The box lid the nose plate bolts to (nose revision 3): the cut-out in the
//! lid, the plate-to-lid bolt pattern, the checks on both, and a full-size
//! drilling drawing of the lid.
//!
//! Everything here is in the nose's own coordinates (X right, Z up, looking
//! out from behind, millimetres) until it is written out. The table and the
//! drawing are turned round to be read from OUTSIDE the lid (from in front of
//! the unit), measured from the lid's lower-left corner as seen from there.

use crate::csg::{Frame, Node};
use crate::geom::V3;
use crate::nose::{Check, Feature, LidSpec, NoseParams, SmallCut};
use crate::optics::fmt_num;
use crate::Result;

/// An upright rectangle with rounded corners, in the X-Z plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RRect {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub r: f64,
}

impl RRect {
    pub fn width(&self) -> f64 {
        self.x1 - self.x0
    }
    pub fn height(&self) -> f64 {
        self.z1 - self.z0
    }
    fn rr(&self) -> f64 {
        self.r.min(self.width() / 2.0).min(self.height() / 2.0).max(0.0)
    }
    /// Signed distance from the outline: negative inside.
    pub fn sdf(&self, x: f64, z: f64) -> f64 {
        let (cx, cz) = ((self.x0 + self.x1) / 2.0, (self.z0 + self.z1) / 2.0);
        let r = self.rr();
        let qx = (x - cx).abs() - (self.width() / 2.0 - r);
        let qz = (z - cz).abs() - (self.height() / 2.0 - r);
        qx.max(0.0).hypot(qz.max(0.0)) + qx.max(qz).min(0.0) - r
    }
    /// The outline grown outwards by `d` (corner radius grows with it).
    pub fn offset(&self, d: f64) -> RRect {
        RRect { x0: self.x0 - d, x1: self.x1 + d, z0: self.z0 - d, z1: self.z1 + d, r: (self.r + d).max(0.0) }
    }
    pub fn perimeter(&self) -> f64 {
        let r = self.rr();
        2.0 * (self.width() - 2.0 * r) + 2.0 * (self.height() - 2.0 * r) + 2.0 * std::f64::consts::PI * r
    }
    /// Point at distance `s` along the outline, anticlockwise looking from
    /// behind, starting at the left end of the bottom edge's straight part.
    /// Returns (x, z, unit tangent x, unit tangent z).
    pub fn at(&self, s: f64) -> (f64, f64, f64, f64) {
        let r = self.rr();
        let w = self.width() - 2.0 * r;
        let h = self.height() - 2.0 * r;
        let q = std::f64::consts::FRAC_PI_2 * r;
        let per = self.perimeter();
        let mut s = s.rem_euclid(per.max(1e-9));
        let arc = |cx: f64, cz: f64, a0: f64, t: f64| {
            let a = a0 + if r > 0.0 { t / r } else { 0.0 };
            (cx + r * a.cos(), cz + r * a.sin(), -a.sin(), a.cos())
        };
        let segs: [(f64, u8); 8] = [(w, 0), (q, 1), (h, 2), (q, 3), (w, 4), (q, 5), (h, 6), (q, 7)];
        for (len, k) in segs {
            if s <= len || k == 7 {
                let t = s.min(len);
                return match k {
                    0 => (self.x0 + r + t, self.z0, 1.0, 0.0),
                    1 => arc(self.x1 - r, self.z0 + r, -std::f64::consts::FRAC_PI_2, t),
                    2 => (self.x1, self.z0 + r + t, 0.0, 1.0),
                    3 => arc(self.x1 - r, self.z1 - r, 0.0, t),
                    4 => (self.x1 - r - t, self.z1, -1.0, 0.0),
                    5 => arc(self.x0 + r, self.z1 - r, std::f64::consts::FRAC_PI_2, t),
                    6 => (self.x0, self.z1 - r - t, 0.0, -1.0),
                    _ => arc(self.x0 + r, self.z0 + r, std::f64::consts::PI, t),
                };
            }
            s -= len;
        }
        (self.x0, self.z0, 1.0, 0.0)
    }
    /// Distance along the outline of the point nearest to (x, z).
    pub fn param_of(&self, x: f64, z: f64) -> f64 {
        let per = self.perimeter();
        let n = (per / 0.25).ceil().max(8.0) as usize;
        let mut best = (f64::INFINITY, 0.0);
        for i in 0..n {
            let s = per * i as f64 / n as f64;
            let (px, pz, _, _) = self.at(s);
            let d = (px - x).hypot(pz - z);
            if d < best.0 {
                best = (d, s);
            }
        }
        best.1
    }
    /// Points along the outline about `step` apart.
    pub fn samples(&self, step: f64) -> Vec<(f64, f64)> {
        let per = self.perimeter();
        let n = (per / step).ceil().max(8.0) as usize;
        (0..n).map(|i| self.at(per * i as f64 / n as f64)).map(|(x, z, _, _)| (x, z)).collect()
    }
    /// The smallest rounded rectangle holding every point with its own
    /// margin (x, z, margin), with the largest corner radius that still holds
    /// them all, never less than `r_min`.
    pub fn fit(pts: &[(f64, f64, f64)], r_min: f64) -> RRect {
        let mut b = RRect { x0: f64::INFINITY, x1: f64::NEG_INFINITY, z0: f64::INFINITY, z1: f64::NEG_INFINITY, r: r_min };
        for &(x, z, m) in pts {
            b.x0 = b.x0.min(x - m);
            b.x1 = b.x1.max(x + m);
            b.z0 = b.z0.min(z - m);
            b.z1 = b.z1.max(z + m);
        }
        if !b.x0.is_finite() {
            return RRect { x0: 0.0, x1: 0.0, z0: 0.0, z1: 0.0, r: 0.0 };
        }
        let holds = |rr: &RRect| pts.iter().all(|&(x, z, m)| rr.sdf(x, z) <= -m + 1e-6);
        for _ in 0..80 {
            let rmax = (b.width() / 2.0).min(b.height() / 2.0);
            let mut r = rmax;
            while r >= r_min - 1e-9 {
                let cand = RRect { r, ..b };
                if holds(&cand) {
                    return cand;
                }
                r -= 0.25;
            }
            b = RRect { x0: b.x0 - 0.25, x1: b.x1 + 0.25, z0: b.z0 - 0.25, z1: b.z1 + 0.25, r: r_min };
        }
        RRect { r: r_min, ..b }
    }
}

/// The plate as a solid: a rounded rectangle from Y = -t to Y = 0.
pub fn plate_node(rr: &RRect, t: f64) -> Node {
    let r = rr.rr();
    let w = Frame::world();
    let mut v = vec![
        Node::cuboid(w, V3::new(rr.x0 + r, -t, rr.z0), V3::new(rr.x1 - r, 0.0, rr.z1)),
        Node::cuboid(w, V3::new(rr.x0, -t, rr.z0 + r), V3::new(rr.x1, 0.0, rr.z1 - r)),
    ];
    if r > 0.01 {
        for (cx, cz) in [(rr.x0 + r, rr.z0 + r), (rr.x1 - r, rr.z0 + r), (rr.x1 - r, rr.z1 - r), (rr.x0 + r, rr.z1 - r)] {
            v.push(Node::cyl(along_y(cx, cz), -t, 0.0, r));
        }
    }
    Node::union(v)
}

/// A frame whose local z runs along the unit's Y (forward) at (x, z).
pub fn along_y(x: f64, z: f64) -> Frame {
    Frame { o: V3::new(x, 0.0, z), ex: V3::new(1.0, 0.0, 0.0), ey: V3::new(0.0, 0.0, -1.0), ez: V3::new(0.0, 1.0, 0.0) }
}

#[derive(Clone, Debug)]
pub struct Bolt {
    pub label: String,
    pub x: f64,
    pub z: f64,
    /// The tray pillar position this bolt was meant for, if any.
    pub pillar: Option<(f64, f64)>,
    /// Put in from inside the lid into a blind thread in the plate, because
    /// a pod or visor overhangs it and a tool cannot reach it from the front.
    pub from_inside: bool,
    pub cut: SmallCut,
}

#[derive(Clone, Debug)]
pub struct LidPlan {
    pub spec: LidSpec,
    pub cutout: RRect,
    pub plate: RRect,
    /// Lid outline: x from, x to, z from, z to (nose coordinates).
    pub lid: [f64; 4],
    pub bolts: Vec<Bolt>,
    pub corner_screws: Vec<(f64, f64)>,
    pub checks: Vec<Check>,
    pub notes: Vec<String>,
    /// Least clearance from the cut-out to anything that passes through it.
    pub cutout_clearance: f64,
    pub max_gap: f64,
}

impl LidPlan {
    /// Position as seen from OUTSIDE the lid, from its lower-left corner there.
    pub fn outside(&self, x: f64, z: f64) -> (f64, f64) {
        (self.lid[1] - x, z - self.lid[2])
    }
}

/// Depth of the blind thread in the plate for a bolt put in from inside.
pub fn tapped_depth(p: &NoseParams, l: &LidSpec) -> f64 {
    (1.5 * l.bolt.d).min(p.plate_t - p.small_wall)
}

fn bolt_cut(label: &str, x: f64, z: f64, from_inside: bool, p: &NoseParams, l: &LidSpec) -> SmallCut {
    let f = along_y(x, z);
    if from_inside {
        let r = l.bolt.tap_d / 2.0;
        let depth = tapped_depth(p, l);
        return SmallCut {
            group: format!("bolt {label}"),
            what: format!("{} blind thread", l.bolt.name),
            node: Node::cyl(f, -p.plate_t - 1.0, -p.plate_t + depth, r).note(&format!(
                "plate-to-lid bolt {label}, put in from inside the lid: tap drill {} mm; CUT {} THREAD HERE, {} mm deep from the back face",
                fmt_num(l.bolt.tap_d),
                l.bolt.name,
                fmt_num(depth)
            )),
            side: (f, -p.plate_t, -p.plate_t + depth, r),
            avoid_own: Vec::new(),
            check_outside: false,
        };
    }
    let r = l.bolt.clear_d / 2.0;
    SmallCut {
        group: format!("bolt {label}"),
        what: format!("{} clearance hole", l.bolt.name),
        node: Node::cyl(f, -p.plate_t - 1.0, 1.0, r).note(&format!("plate-to-lid bolt {label}: {} mm clearance hole for {}", fmt_num(l.bolt.clear_d), l.bolt.name)),
        side: (f, -p.plate_t, 0.0, r),
        avoid_own: Vec::new(),
        check_outside: false,
    }
}

struct Placer<'a> {
    feats: &'a [Feature],
    p: &'a NoseParams,
    l: &'a LidSpec,
    cutout: RRect,
    solid: &'a Node,
    front: f64,
}

impl<'a> Placer<'a> {
    fn hole_r(&self) -> f64 {
        self.l.bolt.clear_d / 2.0
    }
    fn d_in(&self) -> f64 {
        self.l.land + self.hole_r()
    }
    /// Why a bolt cannot go at (x, z), or None if it can. With `front`, it
    /// must also be reachable straight from the front.
    fn why_not(&self, x: f64, z: f64, placed: &[(f64, f64)], front: bool) -> Option<&'static str> {
        if self.cutout.sdf(x, z) < self.d_in() - 1e-9 {
            return Some("gasket land to the cut-out");
        }
        if placed.iter().any(|&(bx, bz)| (bx - x).hypot(bz - z) < self.l.bolt.head_d + 1.0) {
            return Some("too close to another bolt");
        }
        // Straight access for the head, its sealing washer and a tool.
        let rh = self.l.bolt.head_d / 2.0 + 1.0;
        let mut y = 0.3;
        while front && y <= self.front + 5.0 {
            if self.solid.contains(V3::new(x, y, z)) {
                return Some("head or tool access blocked");
            }
            for a in 0..12 {
                let t = a as f64 / 12.0 * 2.0 * std::f64::consts::PI;
                if self.solid.contains(V3::new(x + rh * t.cos(), y, z + rh * t.sin())) {
                    return Some("head or tool access blocked");
                }
            }
            y += 1.0;
        }
        // Material round the hole.
        let f = along_y(x, z);
        for pt in crate::nose::cyl_side_points(&f, -self.p.plate_t, 0.0, self.hole_r(), 1.0) {
            for g in self.feats {
                for c in g.cuts.iter().chain(g.small.iter().map(|s| &s.node)) {
                    if c.sdf(pt) < self.p.small_wall {
                        return Some("too close to a bore");
                    }
                }
            }
        }
        None
    }
    /// The nearest place to (x0, z0) where a bolt can go, searching outwards
    /// up to `reach` mm.
    fn nearest(&self, x0: f64, z0: f64, placed: &[(f64, f64)], reach: f64, front: bool) -> Option<(f64, f64)> {
        let n = reach.ceil() as i64;
        let mut cands = Vec::new();
        for i in -n..=n {
            for k in -n..=n {
                let (dx, dz) = (i as f64, k as f64);
                let d = dx.hypot(dz);
                if d <= reach {
                    cands.push((d, x0 + dx, z0 + dz));
                }
            }
        }
        cands.sort_by(|a, b| a.0.total_cmp(&b.0));
        cands.into_iter().find(|c| self.why_not(c.1, c.2, placed, front).is_none()).map(|c| (c.1, c.2))
    }
}

/// Points the cut-out must clear: everything behind the plate's back face.
fn footprint(feats: &[Feature], p: &NoseParams) -> Vec<(f64, f64)> {
    let mut pts = Vec::new();
    for f in feats {
        let mut v = Vec::new();
        f.solids.iter().for_each(|s| s.surface_points(2.0, &mut v));
        if let Some(e) = &f.board_env {
            e.surface_points(2.0, &mut v);
        }
        f.small.iter().for_each(|s| s.node.surface_points(1.0, &mut v));
        pts.extend(v.into_iter().filter(|q| q.y < -p.plate_t - 0.01).map(|q| (q.x, q.z)));
    }
    pts
}

pub fn design(feats: &[Feature], p: &NoseParams, l: &LidSpec, solid: &Node) -> Result<LidPlan> {
    let fp = footprint(feats, p);
    if fp.is_empty() {
        return Err("nothing passes through the plate, so there is no lid cut-out to work out".into());
    }
    let cutout = RRect::fit(&fp.iter().map(|&(x, z)| (x, z, l.cutout_clear)).collect::<Vec<_>>(), 3.0);
    let cutout_clearance = fp.iter().map(|&(x, z)| -cutout.sdf(x, z)).fold(f64::INFINITY, f64::min);
    let pl = Placer { feats, p, l, cutout, solid, front: solid.bb.hi.y };
    let path = cutout.offset(pl.d_in() + 0.25);
    let mut notes = Vec::new();
    let mut placed: Vec<(f64, f64, Option<(f64, f64)>, bool)> = Vec::new();

    // Bolts at the tray pillars first.
    for &(px, pz) in &l.pillars {
        let xy: Vec<(f64, f64)> = placed.iter().map(|b| (b.0, b.1)).collect();
        match pl.nearest(px, pz, &xy, 45.0, true) {
            Some((x, z)) => {
                let moved = (x - px).hypot(z - pz);
                if moved > 0.01 {
                    let why = pl.why_not(px, pz, &xy, true).unwrap_or("");
                    notes.push(format!(
                        "The bolt for the tray pillar at x {}, z {} moved {:.1} mm to x {:.1}, z {:.1} ({why} at the original spot). The tray's pillar must move with it.",
                        fmt_num(px),
                        fmt_num(pz),
                        moved,
                        x,
                        z
                    ));
                }
                placed.push((x, z, Some((px, pz)), false));
            }
            None => notes.push(format!("No place found within 45 mm for the bolt at the tray pillar x {}, z {}.", fmt_num(px), fmt_num(pz))),
        }
    }

    // Then fill the gaps round the bolt path: keep adding a bolt in the
    // longest gap between neighbours until every gap is short enough and
    // there are enough bolts.
    let per = path.perimeter();
    if placed.is_empty() {
        let (x, z, _, _) = path.at(0.0);
        if let Some((bx, bz)) = pl.nearest(x, z, &[], 30.0, false) {
            placed.push((bx, bz, None, pl.why_not(bx, bz, &[], true).is_some()));
        }
    }
    for _ in 0..60 {
        placed.sort_by(|a, b| path.param_of(a.0, a.1).total_cmp(&path.param_of(b.0, b.1)));
        let n = placed.len();
        // Longest gap, by straight distance between neighbours round the path.
        let (k, gap) = (0..n).map(|k| (k, (placed[k].0 - placed[(k + 1) % n].0).hypot(placed[k].1 - placed[(k + 1) % n].1))).fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
        if n >= l.min_bolts && gap <= l.max_spacing {
            break;
        }
        let s0 = path.param_of(placed[k].0, placed[k].1);
        let mut s1 = path.param_of(placed[(k + 1) % n].0, placed[(k + 1) % n].1);
        if n == 1 || s1 <= s0 {
            s1 += per;
        }
        // As many bolts as this gap needs, evenly spaced along the path.
        let m = ((gap / l.max_spacing).ceil() as usize).saturating_sub(1).max(1);
        let mut failed = false;
        for j in 1..=m {
            let (x, z, _, _) = path.at(s0 + (s1 - s0) * j as f64 / (m + 1) as f64);
            let xy: Vec<(f64, f64)> = placed.iter().map(|b| (b.0, b.1)).collect();
            // From the front if a tool can reach it within a few mm of its
            // place on the bolt line; otherwise from inside the lid.
            match pl.nearest(x, z, &xy, 6.0, true) {
                Some((bx, bz)) => placed.push((bx, bz, None, false)),
                None => match pl.nearest(x, z, &xy, 20.0, false) {
                    Some((bx, bz)) => placed.push((bx, bz, None, true)),
                    None => {
                        notes.push(format!("No place found within 20 mm of x {x:.1}, z {z:.1} for a bolt."));
                        failed = true;
                    }
                },
            }
        }
        if failed {
            break;
        }
    }
    // Number the bolts round the path, starting from the bottom left.
    placed.sort_by(|a, b| path.param_of(a.0, a.1).total_cmp(&path.param_of(b.0, b.1)));
    let bolts: Vec<Bolt> = placed
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let label = format!("B{}", i + 1);
            Bolt { cut: bolt_cut(&label, b.0, b.1, b.3, p, l), label, x: b.0, z: b.1, pillar: b.2, from_inside: b.3 }
        })
        .collect();

    // Plate outline: the pods with their border, every bolt with its land,
    // and the gasket land all round the cut-out.
    let hole_r = l.bolt.clear_d / 2.0;
    let mut pts: Vec<(f64, f64, f64)> = Vec::new();
    for f in feats {
        let mut v = Vec::new();
        f.solids.iter().for_each(|s| s.surface_points(2.0, &mut v));
        pts.extend(v.into_iter().filter(|q| q.y >= -p.plate_t - 0.01 && q.y <= 0.01).map(|q| (q.x, q.z, p.border)));
        pts.push((f.frame.o.x, f.frame.o.z, p.border));
    }
    for b in &bolts {
        pts.push((b.x, b.z, l.land + hole_r));
    }
    for (x, z) in cutout.samples(2.0) {
        pts.push((x, z, l.land));
    }
    let plate = RRect::fit(&pts, 3.0);

    // The lid, placed by the plate's top edge.
    let top = plate.z1 + l.top_gap;
    let cx = (plate.x0 + plate.x1) / 2.0 - l.shift;
    let lid = [cx - l.width / 2.0, cx + l.width / 2.0, top - l.height, top];
    let i = l.corner_inset;
    let corner_screws = vec![(lid[0] + i, lid[2] + i), (lid[1] - i, lid[2] + i), (lid[1] - i, lid[3] - i), (lid[0] + i, lid[3] - i)];

    // Checks.
    let mut checks = Vec::new();
    let margin = (plate.x0 - lid[0]).min(lid[1] - plate.x1).min(plate.z0 - lid[2]).min(lid[3] - plate.z1);
    checks.push(Check {
        name: "Lid: plate lies on the lid".into(),
        ok: margin >= 0.0,
        detail: format!("the plate is {:.0} x {:.0} mm; its nearest edge is {margin:.1} mm inside the lid's outline (the flat area of the real lid has not been measured)", plate.width(), plate.height()),
    });
    let ko = corner_screws.iter().map(|&(x, z)| plate.sdf(x, z) - l.corner_keepout).fold(f64::INFINITY, f64::min);
    checks.push(Check {
        name: "Lid: corner screws left uncovered".into(),
        ok: ko >= -0.01,
        detail: format!(
            "the plate stays {:.1} mm {} the {} mm keep-out round each corner screw (screws assumed {} mm in from each lid edge; both PLACEHOLDERS, not measured)",
            ko.abs(),
            if ko >= 0.0 { "outside" } else { "INSIDE" },
            fmt_num(l.corner_keepout),
            fmt_num(l.corner_inset)
        ),
    });
    let ck = corner_screws.iter().map(|&(x, z)| cutout.sdf(x, z) - l.corner_keepout).fold(f64::INFINITY, f64::min);
    checks.push(Check { name: "Lid: cut-out clear of the corner screws".into(), ok: ck >= 0.0, detail: format!("{ck:.1} mm outside the keep-outs") });
    checks.push(Check {
        name: "Lid: cut-out clears everything behind the plate".into(),
        ok: cutout_clearance >= l.cutout_clear - 0.05,
        detail: format!(
            "cut-out {:.1} x {:.1} mm with {:.1} mm corners; boards, shrouds, cable room, port bosses, fibre and heater-wire ends all {:.1} mm or more inside it (asked for {} mm)",
            cutout.width(),
            cutout.height(),
            cutout.r,
            cutout_clearance,
            fmt_num(l.cutout_clear)
        ),
    });
    let mut land_min = (f64::INFINITY, String::new());
    for b in &bolts {
        let a = cutout.sdf(b.x, b.z) - hole_r;
        let c = -plate.sdf(b.x, b.z) - hole_r;
        if a < land_min.0 {
            land_min = (a, format!("{} to the cut-out", b.label));
        }
        if c < land_min.0 {
            land_min = (c, format!("{} to the plate edge", b.label));
        }
    }
    checks.push(Check {
        name: "Lid: full gasket land at every bolt".into(),
        ok: land_min.0 >= l.land - 0.05,
        detail: format!("least land {:.1} mm ({}), required {} mm", land_min.0, land_min.1, fmt_num(l.land)),
    });
    let edge_land = cutout.samples(1.0).iter().map(|&(x, z)| -plate.sdf(x, z)).fold(f64::INFINITY, f64::min);
    checks.push(Check {
        name: "Lid: gasket land between the cut-out and the plate edge".into(),
        ok: edge_land >= l.land - 0.05,
        detail: format!("least {edge_land:.1} mm, required {} mm", fmt_num(l.land)),
    });
    // Spacing between neighbours round the path.
    let mut max_gap: f64 = 0.0;
    for k in 0..bolts.len() {
        let a = &bolts[k];
        let b = &bolts[(k + 1) % bolts.len()];
        max_gap = max_gap.max((a.x - b.x).hypot(a.z - b.z));
    }
    checks.push(Check {
        name: "Lid: number and spacing of bolts".into(),
        ok: bolts.len() >= l.min_bolts && max_gap <= l.max_spacing + 0.5 && bolts.len() >= 3,
        detail: format!("{} bolts ({}), largest centre-to-centre gap between neighbours {:.0} mm; asked for at least {} bolts and gaps of no more than {} mm", bolts.len(), l.bolt.name, max_gap, l.min_bolts, fmt_num(l.max_spacing)),
    });
    let mut min_sep = f64::INFINITY;
    for a in 0..bolts.len() {
        for b in a + 1..bolts.len() {
            min_sep = min_sep.min((bolts[a].x - bolts[b].x).hypot(bolts[a].z - bolts[b].z));
        }
    }
    checks.push(Check {
        name: "Lid: bolts clear of each other".into(),
        ok: min_sep >= l.bolt.head_d + 1.0 - 1e-9,
        detail: format!("closest two bolts {:.1} mm apart centre to centre; heads with sealing washers need {} mm", min_sep, fmt_num(l.bolt.head_d + 1.0)),
    });
    let missing = l.pillars.len() - bolts.iter().filter(|b| b.pillar.is_some()).count();
    checks.push(Check {
        name: "Lid: a bolt at every tray pillar".into(),
        ok: missing == 0,
        detail: if missing == 0 {
            let moved: Vec<String> = bolts
                .iter()
                .filter_map(|b| b.pillar.map(|(px, pz)| (b, px, pz)))
                .map(|(b, px, pz)| {
                    let d = (b.x - px).hypot(b.z - pz);
                    if d > 0.01 {
                        format!("{} moved {:.1} mm from ({}, {}) to ({:.1}, {:.1})", b.label, d, fmt_num(px), fmt_num(pz), b.x, b.z)
                    } else {
                        format!("{} at ({}, {})", b.label, fmt_num(px), fmt_num(pz))
                    }
                })
                .collect();
            moved.join("; ")
        } else {
            format!("{missing} pillar position(s) have no bolt")
        },
    });
    Ok(LidPlan { spec: l.clone(), cutout, plate, lid, bolts, corner_screws, checks, notes, cutout_clearance, max_gap })
}

/// Access for every bolt head, rechecked on the finished solid.
pub fn access_check(lp: &LidPlan, solid: &Node) -> Check {
    let rh = lp.spec.bolt.head_d / 2.0 + 1.0;
    let mut blocked = Vec::new();
    for b in lp.bolts.iter().filter(|b| !b.from_inside) {
        let mut y = 0.3;
        let mut hit = false;
        while y <= solid.bb.hi.y + 5.0 && !hit {
            hit = solid.contains(V3::new(b.x, y, b.z))
                || (0..12).any(|a| {
                    let t = a as f64 / 12.0 * 2.0 * std::f64::consts::PI;
                    solid.contains(V3::new(b.x + rh * t.cos(), y, b.z + rh * t.sin()))
                });
            y += 1.0;
        }
        if hit {
            blocked.push(b.label.clone());
        }
    }
    Check {
        name: "Lid: bolt heads clear of pods, bosses and visors, with straight tool access".into(),
        ok: blocked.is_empty(),
        detail: if blocked.is_empty() {
            format!("a {:.1} mm circle round each bolt is clear straight out in front of the plate", 2.0 * rh)
        } else {
            format!("blocked: {}", blocked.join(", "))
        },
    }
}

/// Table of the cut-out and every hole, from the lid's lower-left corner as
/// seen from OUTSIDE.
pub fn table_csv(lp: &LidPlan) -> String {
    let mut s = String::from("# Lid drilling table. Viewed from OUTSIDE the lid (the side the nose plate sits on). Origin: the lid's lower-left corner as seen from outside. u to the right, v up, millimetres.\n");
    s.push_str("# PLACEHOLDERS: lid size, corner screw positions and keep-out are not measured on the real lid. Check before cutting.\n");
    s.push_str("item,what,u_mm,v_mm,diameter_mm,width_mm,height_mm,corner_radius_mm,note\n");
    let c = &lp.cutout;
    let (ul, vb) = lp.outside(c.x1, c.z0);
    s.push_str(&format!(
        "CUTOUT,cut-out (rounded rectangle) lower-left corner of its bounding box,{:.1},{:.1},,{:.1},{:.1},{:.1},through the lid\n",
        ul,
        vb,
        c.width(),
        c.height(),
        c.r
    ));
    let (uc, vc) = lp.outside((c.x0 + c.x1) / 2.0, (c.z0 + c.z1) / 2.0);
    s.push_str(&format!("CUTOUT-C,cut-out centre,{uc:.1},{vc:.1},,,,,\n"));
    for b in &lp.bolts {
        let (u, v) = lp.outside(b.x, b.z);
        let note = match b.pillar {
            Some((px, pz)) if (b.x - px).hypot(b.z - pz) > 0.01 => format!("at a tray pillar (moved {:.1} mm from its first position)", (b.x - px).hypot(b.z - pz)),
            Some(_) => "at a tray pillar".to_string(),
            None if b.from_inside => format!("bolt from inside the lid into a blind {} thread in the plate (a pod overhangs it)", lp.spec.bolt.name),
            None => "bolt from the front; nut and washer inside the lid".to_string(),
        };
        s.push_str(&format!("{},{} bolt clearance hole,{:.1},{:.1},{},,,,{}\n", b.label, lp.spec.bolt.name, u, v, fmt_num(lp.spec.bolt.clear_d), note));
    }
    for (k, &(x, z)) in lp.corner_screws.iter().enumerate() {
        let (u, v) = lp.outside(x, z);
        s.push_str(&format!(
            "S{},existing lid corner screw (do not drill),{:.1},{:.1},,,,,PLACEHOLDER position; keep-out radius {}\n",
            k + 1,
            u,
            v,
            fmt_num(lp.spec.corner_keepout)
        ));
    }
    let pl = &lp.plate;
    let (pu, pv) = lp.outside(pl.x1, pl.z0);
    s.push_str(&format!("PLATE,nose plate outline (reference only) lower-left corner,{:.1},{:.1},,{:.1},{:.1},{:.1},\n", pu, pv, pl.width(), pl.height(), pl.r));
    s
}

/// The same table, in Markdown, for the report.
pub fn table_md(lp: &LidPlan) -> String {
    let mut s = String::new();
    s.push_str("Viewed from **OUTSIDE** the lid (the side the nose plate sits on). Measured from the lid's **lower-left corner as seen from outside**: u to the right, v up, mm. Seen from outside, the unit's left and right are swapped.\n\n");
    s.push_str("| Item | What | u (mm) | v (mm) | Size (mm) | Note |\n|---|---|---|---|---|---|\n");
    let c = &lp.cutout;
    let (ul, vb) = lp.outside(c.x1, c.z0);
    let (ur, vt) = lp.outside(c.x0, c.z1);
    s.push_str(&format!(
        "| Cut-out | rounded rectangle through the lid | {ul:.1} to {ur:.1} | {vb:.1} to {vt:.1} | {:.1} x {:.1}, corners R{:.1} | |\n",
        c.width(),
        c.height(),
        c.r
    ));
    for b in &lp.bolts {
        let (u, v) = lp.outside(b.x, b.z);
        let note = match b.pillar {
            Some((px, pz)) if (b.x - px).hypot(b.z - pz) > 0.01 => format!("tray pillar; moved {:.1} mm", (b.x - px).hypot(b.z - pz)),
            Some(_) => "tray pillar".into(),
            None if b.from_inside => "from inside, into a blind thread in the plate".into(),
            None => "from the front; nut inside".into(),
        };
        s.push_str(&format!("| {} | {} clearance hole | {u:.1} | {v:.1} | {} | {note} |\n", b.label, lp.spec.bolt.name, fmt_num(lp.spec.bolt.clear_d)));
    }
    for (k, &(x, z)) in lp.corner_screws.iter().enumerate() {
        let (u, v) = lp.outside(x, z);
        s.push_str(&format!("| S{} | lid's own corner screw: do not drill | {u:.1} | {v:.1} | keep-out R{} | PLACEHOLDER |\n", k + 1, fmt_num(lp.spec.corner_keepout)));
    }
    let pl = &lp.plate;
    let (pu0, pv0) = lp.outside(pl.x1, pl.z0);
    let (pu1, pv1) = lp.outside(pl.x0, pl.z1);
    s.push_str(&format!("| Plate | nose plate outline, for reference | {pu0:.1} to {pu1:.1} | {pv0:.1} to {pv1:.1} | {:.1} x {:.1}, corners R{:.1} | |\n", pl.width(), pl.height(), pl.r));
    s
}

fn esc(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Full-size drilling drawing of the lid, viewed from OUTSIDE. Units are
/// true millimetres (the SVG's width and height are given in mm).
pub fn drawing_svg(lp: &LidPlan, title: &str) -> String {
    let (lw, lh) = (lp.lid[1] - lp.lid[0], lp.lid[3] - lp.lid[2]);
    let (ml, mt, mr, mb) = (30.0, 47.0, 30.0, 52.0);
    let (w, h) = (lw + ml + mr, lh + mt + mb);
    // Drawing coordinates from (u, v): X = ml + u, Y = mt + (lh - v).
    let px = |u: f64| ml + u;
    let py = |v: f64| mt + (lh - v);
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.1}mm\" height=\"{h:.1}mm\" viewBox=\"0 0 {w:.1} {h:.1}\" font-family=\"Liberation Sans, Arial, sans-serif\">\n"
    ));
    s.push_str(&format!("<rect x=\"0\" y=\"0\" width=\"{w:.1}\" height=\"{h:.1}\" fill=\"white\"/>\n"));
    s.push_str(&format!("<text x=\"{ml}\" y=\"9\" font-size=\"6\" font-weight=\"bold\">{}</text>\n", esc(title)));
    s.push_str(&format!(
        "<text x=\"{ml}\" y=\"17\" font-size=\"4.2\" font-weight=\"bold\" fill=\"#b00000\">VIEWED FROM OUTSIDE THE LID (the side the nose plate sits on). The unit's left and right are swapped in this view.</text>\n"
    ));
    s.push_str(&format!(
        "<text x=\"{ml}\" y=\"24\" font-size=\"3.4\">Full size: print at 100% (no fit-to-page). The scale bar must measure 100 mm. Positions from the lid's lower-left corner as seen from outside (u right, v up).</text>\n"
    ));
    s.push_str(&format!(
        "<text x=\"{ml}\" y=\"36\" font-size=\"3.4\" fill=\"#555\">Dashed: outline of the nose plate, {:.0} x {:.0} mm, for reference. Crossed circles: holes to drill. Red dots: the lid's own screws.</text>\n",
        lp.plate.width(),
        lp.plate.height()
    ));
    s.push_str(&format!(
        "<text x=\"{ml}\" y=\"30\" font-size=\"3.4\" fill=\"#b00000\">PLACEHOLDERS: lid size {} x {} mm, corner screws {} mm in from each edge, keep-out R{}: none measured on the real lid. Check before cutting.</text>\n",
        fmt_num(lw),
        fmt_num(lh),
        fmt_num(lp.spec.corner_inset),
        fmt_num(lp.spec.corner_keepout)
    ));
    // Lid outline.
    s.push_str(&format!("<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{lw:.2}\" height=\"{lh:.2}\" fill=\"none\" stroke=\"black\" stroke-width=\"0.5\"/>\n", px(0.0), py(lh)));
    s.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"3\" text-anchor=\"middle\">lid outline {} x {} mm</text>\n", px(lw / 2.0), py(lh) - 2.5, fmt_num(lw), fmt_num(lh)));
    // Plate outline, dashed.
    let rect_uv = |r: &RRect| {
        let (u0, v0) = lp.outside(r.x1, r.z0);
        (u0, v0, r.width(), r.height(), r.rr())
    };
    let (u0, v0, pw, ph, pr) = rect_uv(&lp.plate);
    s.push_str(&format!(
        "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{pw:.2}\" height=\"{ph:.2}\" rx=\"{pr:.2}\" fill=\"none\" stroke=\"#555\" stroke-width=\"0.35\" stroke-dasharray=\"3 2\"/>\n",
        px(u0),
        py(v0 + ph)
    ));
    // Cut-out.
    let (cu, cv, cw, ch, cr) = rect_uv(&lp.cutout);
    s.push_str(&format!(
        "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{cw:.2}\" height=\"{ch:.2}\" rx=\"{cr:.2}\" fill=\"#e8f0ff\" stroke=\"black\" stroke-width=\"0.6\"/>\n",
        px(cu),
        py(cv + ch)
    ));
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"4\" text-anchor=\"middle\">CUT OUT {:.1} x {:.1} mm, corners R{:.1}</text>\n",
        px(cu + cw / 2.0),
        py(cv + ch / 2.0),
        cw,
        ch,
        cr
    ));
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"3.2\" text-anchor=\"middle\">lower-left corner of its box at u {:.1}, v {:.1}</text>\n",
        px(cu + cw / 2.0),
        py(cv + ch / 2.0) + 5.0,
        cu,
        cv
    ));
    // Bolt holes.
    let hr = lp.spec.bolt.clear_d / 2.0;
    for b in &lp.bolts {
        let (u, v) = lp.outside(b.x, b.z);
        let (x, y) = (px(u), py(v));
        s.push_str(&format!("<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{hr:.2}\" fill=\"none\" stroke=\"black\" stroke-width=\"0.4\"/>\n"));
        s.push_str(&format!("<path d=\"M{:.2} {y:.2}H{:.2}M{x:.2} {:.2}V{:.2}\" stroke=\"black\" stroke-width=\"0.15\"/>\n", x - hr - 2.0, x + hr + 2.0, y - hr - 2.0, y + hr + 2.0));
        let tag = if b.pillar.is_some() {
            " (pillar)"
        } else if b.from_inside {
            " (from inside)"
        } else {
            ""
        };
        // Two lines centred under the hole: name, then position.
        s.push_str(&format!("<text x=\"{x:.1}\" y=\"{:.1}\" font-size=\"2.8\" text-anchor=\"middle\">{}{}</text>\n", y + hr + 3.4, b.label, tag));
        s.push_str(&format!("<text x=\"{x:.1}\" y=\"{:.1}\" font-size=\"2.5\" text-anchor=\"middle\">u {:.1} v {:.1}</text>\n", y + hr + 6.4, u, v));
    }
    // Corner screws and keep-outs.
    for (k, &(xx, zz)) in lp.corner_screws.iter().enumerate() {
        let (u, v) = lp.outside(xx, zz);
        let (x, y) = (px(u), py(v));
        s.push_str(&format!("<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{:.2}\" fill=\"none\" stroke=\"#b00000\" stroke-width=\"0.3\" stroke-dasharray=\"1.5 1\"/>\n", lp.spec.corner_keepout));
        s.push_str(&format!("<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"1.5\" fill=\"#b00000\"/>\n"));
        // Top screws: label above the lid; bottom screws: inside, above the keep-out.
        let ty = if v > lh / 2.0 { py(lh) - 2.5 } else { y - lp.spec.corner_keepout - 1.5 };
        s.push_str(&format!("<text x=\"{x:.1}\" y=\"{ty:.1}\" font-size=\"2.6\" text-anchor=\"middle\" fill=\"#b00000\">S{} lid screw, do not drill</text>\n", k + 1));
    }
    // Origin marker.
    s.push_str(&format!(
        "<path d=\"M{:.1} {:.1}h12M{:.1} {:.1}v-12\" stroke=\"#0050b0\" stroke-width=\"0.5\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"3\" fill=\"#0050b0\">u</text><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"3\" fill=\"#0050b0\">v</text><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"3\" fill=\"#0050b0\">origin (0, 0)</text>\n",
        px(0.0),
        py(0.0),
        px(0.0),
        py(0.0),
        px(13.0),
        py(0.0) + 1.0,
        px(0.0) - 1.0,
        py(13.5),
        px(0.0),
        py(0.0) + 5.0
    ));
    // Scale bar.
    let sy = py(0.0) + 16.0;
    s.push_str(&format!("<path d=\"M{:.1} {sy:.1}h100\" stroke=\"black\" stroke-width=\"0.8\"/>\n", px(0.0)));
    for k in 0..=10 {
        let x = px(k as f64 * 10.0);
        let tl = if k % 5 == 0 { 4.0 } else { 2.0 };
        s.push_str(&format!("<path d=\"M{x:.1} {sy:.1}v{tl}\" stroke=\"black\" stroke-width=\"0.3\"/>\n"));
    }
    for (k, t) in [(0.0, "0"), (50.0, "50"), (100.0, "100 mm")] {
        s.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"3\" text-anchor=\"middle\">{t}</text>\n", px(k), sy + 8.0));
    }
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"3\">{} holes for {} bolts, {} mm clearance. Pillar bolts go in from the front and thread into the tray pillars; {} more from the front with a nut inside; {} from inside into the plate.</text>\n",
        px(0.0),
        sy + 15.0,
        lp.bolts.len(),
        lp.spec.bolt.name,
        fmt_num(lp.spec.bolt.clear_d),
        lp.bolts.iter().filter(|b| b.pillar.is_none() && !b.from_inside).count(),
        lp.bolts.iter().filter(|b| b.from_inside).count()
    ));
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"3\">Made by skyplan nose; not checked against the real lid. Gasket land {} mm from the cut-out to the plate edge and to every hole.</text>\n",
        px(0.0),
        sy + 20.0,
        fmt_num(lp.spec.land)
    ));
    s.push_str("</svg>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_rectangle_geometry() {
        let r = RRect { x0: -10.0, x1: 10.0, z0: -5.0, z1: 5.0, r: 2.0 };
        assert!((r.sdf(0.0, 0.0) + 5.0).abs() < 1e-9);
        assert!((r.sdf(12.0, 0.0) - 2.0).abs() < 1e-9);
        // Corner: centre of the arc at (8, 3).
        let d = r.sdf(10.0, 5.0);
        assert!((d - ((2f64).hypot(2.0) - 2.0)).abs() < 1e-9, "{d}");
        let per = 2.0 * 16.0 + 2.0 * 6.0 + 2.0 * std::f64::consts::PI * 2.0;
        assert!((r.perimeter() - per).abs() < 1e-9);
        for k in 0..50 {
            let (x, z, tx, tz) = r.at(per * k as f64 / 50.0);
            assert!(r.sdf(x, z).abs() < 1e-6, "{x} {z}");
            assert!((tx.hypot(tz) - 1.0).abs() < 1e-9);
        }
        let s = r.param_of(10.0, 0.0);
        let (x, z, _, _) = r.at(s);
        assert!((x - 10.0).abs() < 0.2 && z.abs() < 0.2);
        // Fit: four points with margins; the result holds them.
        let pts = [(0.0, 0.0, 1.0), (20.0, 0.0, 1.0), (0.0, 30.0, 1.0), (20.0, 30.0, 1.0)];
        let f = RRect::fit(&pts, 3.0);
        assert!(pts.iter().all(|&(x, z, m)| f.sdf(x, z) <= -m + 1e-6));
        assert!(f.width() >= 22.0 && f.width() < 24.0 && f.height() >= 32.0 && f.height() < 34.0, "{f:?}");
        // A single point in the middle lets the corners round right off.
        let f = RRect::fit(&[(0.0, 0.0, 5.0)], 1.0);
        assert!((f.r - 5.0).abs() < 1e-9);
    }
}
