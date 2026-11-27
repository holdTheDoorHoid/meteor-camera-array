//! Where each camera points, and what the cameras cover together.
//!
//! Camera offsets follow docs/interfaces.md section 2: (right-left, up-down)
//! in degrees relative to the boresight, looking out. This tool applies an
//! offset like a pan-and-tilt head: first turn right by the first number
//! (about the unit's up axis), then tilt up by the second number (about the
//! camera's own left-right axis, which stays level in the unit). The camera's
//! long image side stays along that left-right axis.

use crate::geom::{angle, densify_ring, V3, DEG};
use crate::optics::{Lens, Optics, Sensor};
use crate::sphere::{trace_union, union_measure, ConvexPoly};
use crate::Result;

#[derive(Clone, Debug, PartialEq)]
pub enum Arrangement {
    /// Rows by columns, cameras numbered row by row from the upper left,
    /// looking out from behind (C1 upper left, C2 upper right, ...).
    Grid { rows: usize, cols: usize },
    /// Explicit (right, up) offsets in degrees, one per camera.
    Offsets(Vec<(f64, f64)>),
}

impl Arrangement {
    pub fn parse(s: &str, offsets: Option<&str>) -> Result<Arrangement> {
        if let Some(o) = offsets {
            return parse_offsets(o);
        }
        let t: String = s.trim().to_ascii_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
        let grid = |rows, cols| Ok(Arrangement::Grid { rows, cols });
        match t.as_str() {
            "block" | "2x2" | "two-by-two" => grid(2, 2),
            "row" | "1x4" | "one-by-four" => grid(1, 4),
            "pair" | "two-by-one" | "side-by-side" => grid(1, 2),
            "stack" | "one-above-the-other" => grid(2, 1),
            "single" | "one" => grid(1, 1),
            "offsets" => Err("arrangement \"offsets\" needs --offsets, for example --offsets \"-28.6,15.8; 28.6,15.8; -28.6,-15.8; 28.6,-15.8\"".into()),
            _ => {
                if let Some(g) = t.strip_prefix("grid:") {
                    let bad = || format!("could not read \"{s}\": write grid:ROWSxCOLUMNS, such as grid:2x3");
                    let (r, c) = g.split_once('x').ok_or_else(bad)?;
                    let r: usize = r.parse().map_err(|_| bad())?;
                    let c: usize = c.parse().map_err(|_| bad())?;
                    if r == 0 || c == 0 || r * c > 12 {
                        return Err("a grid needs 1 to 12 cameras in total".into());
                    }
                    return grid(r, c);
                }
                Err(format!(
                    "unknown arrangement \"{s}\". Use block (two-by-two), row (one-by-four), pair (two side by side), stack (two one above the other), grid:ROWSxCOLUMNS, or give --offsets"
                ))
            }
        }
    }

    pub fn count(&self) -> usize {
        match self {
            Arrangement::Grid { rows, cols } => rows * cols,
            Arrangement::Offsets(v) => v.len(),
        }
    }

    pub fn describe(&self) -> String {
        match self {
            Arrangement::Grid { rows: 2, cols: 2 } => "two-by-two block".into(),
            Arrangement::Grid { rows: 1, cols: 4 } => "one-by-four row".into(),
            Arrangement::Grid { rows: 1, cols: 2 } => "pair side by side".into(),
            Arrangement::Grid { rows: 2, cols: 1 } => "pair one above the other".into(),
            Arrangement::Grid { rows, cols } => format!("grid of {rows} row(s) by {cols} column(s)"),
            Arrangement::Offsets(v) => format!("{} cameras at given offsets", v.len()),
        }
    }

    pub fn short(&self) -> String {
        match self {
            Arrangement::Grid { rows: 2, cols: 2 } => "block".into(),
            Arrangement::Grid { rows: 1, cols: 4 } => "row".into(),
            Arrangement::Grid { rows: 1, cols: 2 } => "pair".into(),
            Arrangement::Grid { rows: 2, cols: 1 } => "stack".into(),
            Arrangement::Grid { rows, cols } => format!("grid:{rows}x{cols}"),
            Arrangement::Offsets(_) => "offsets".into(),
        }
    }
}

fn parse_offsets(s: &str) -> Result<Arrangement> {
    let mut v = Vec::new();
    for item in s.split(';').map(str::trim).filter(|x| !x.is_empty()) {
        let bad = || format!("could not read the offset \"{item}\": write RIGHT,UP in degrees, cameras separated by ';'");
        let (a, b) = item.split_once(',').ok_or_else(bad)?;
        let a: f64 = a.trim().parse().map_err(|_| bad())?;
        let b: f64 = b.trim().parse().map_err(|_| bad())?;
        if !(a.is_finite() && b.is_finite() && a.abs() <= 120.0 && b.abs() <= 80.0) {
            return Err(format!("offset \"{item}\" is out of range (right-left within 120 degrees, up-down within 80)"));
        }
        v.push((a, b));
    }
    if v.is_empty() || v.len() > 12 {
        return Err("give between 1 and 12 offsets".into());
    }
    Ok(Arrangement::Offsets(v))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OverlapChoice {
    /// 8 degrees for 6 mm lenses, scaled in proportion for other focal lengths
    /// (6 for 8 mm, 3 for 16 mm), using the longest lens in the set.
    Auto,
    Deg(f64),
}

impl OverlapChoice {
    pub fn parse(s: &str) -> Result<OverlapChoice> {
        let t = s.trim().to_ascii_lowercase();
        if t == "auto" {
            return Ok(OverlapChoice::Auto);
        }
        let v: f64 = t
            .trim_end_matches("deg")
            .trim()
            .parse()
            .map_err(|_| format!("could not read the overlap \"{s}\": give degrees (such as 8) or auto"))?;
        if !(v.is_finite() && v > -30.0 && v < 60.0) {
            return Err("overlap must be between -30 and 60 degrees (negative means a gap)".into());
        }
        Ok(OverlapChoice::Deg(v))
    }

    pub fn resolve(&self, lenses: &[Lens]) -> f64 {
        match self {
            OverlapChoice::Deg(v) => *v,
            OverlapChoice::Auto => {
                let fmax = lenses.iter().map(|l| l.focal_mm).fold(0.0_f64, f64::max);
                if fmax > 0.0 {
                    8.0 * 6.0 / fmax
                } else {
                    8.0
                }
            }
        }
    }
}

/// Camera axes in the unit frame for a turn right by `yaw` then tilt up by
/// `pitch` (radians): (right, up, forward).
pub fn frame(yaw: f64, pitch: f64) -> (V3, V3, V3) {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let f = V3::new(cp * sy, cp * cy, sp);
    let r = V3::new(cy, -sy, 0.0);
    let u = V3::new(-sp * sy, -sp * cy, cp);
    (r, u, f)
}

#[derive(Clone, Debug)]
pub struct Camera {
    pub name: String,
    pub optics: Optics,
    pub yaw_deg: f64,
    pub pitch_deg: f64,
    /// (row, column) for grid arrangements.
    pub grid_pos: Option<(usize, usize)>,
}

impl Camera {
    pub fn frame(&self) -> (V3, V3, V3) {
        frame(self.yaw_deg * DEG, self.pitch_deg * DEG)
    }
    pub fn axis(&self) -> V3 {
        self.frame().2
    }
    /// The camera's view in the unit frame.
    pub fn poly(&self) -> ConvexPoly {
        self.poly_inflated(0.0)
    }
    /// The view widened by `margin_deg` on every side.
    pub fn poly_inflated(&self, margin_deg: f64) -> ConvexPoly {
        let (r, u, f) = self.frame();
        let th = (self.optics.tan_half_h().atan() + margin_deg * DEG).tan();
        let tv = (self.optics.tan_half_v().atan() + margin_deg * DEG).tan();
        ConvexPoly::from_corners(vec![
            (f + r * th + u * tv).unit(),
            (f - r * th + u * tv).unit(),
            (f - r * th - u * tv).unit(),
            (f + r * th - u * tv).unit(),
        ])
    }
}

/// How much two cameras overlap.
#[derive(Clone, Debug, PartialEq)]
pub struct PairOverlap {
    pub a: usize,
    pub b: usize,
    /// Angle between the two centre lines.
    pub sep_deg: f64,
    /// Overlap measured along the great circle that joins the two centre
    /// lines (the middle of the shared edge).
    pub centre_deg: f64,
    /// Overlap at the two ends of the shared edge (at the corners).
    pub ends_deg: [f64; 2],
}

impl PairOverlap {
    pub fn min_end(&self) -> f64 {
        self.ends_deg[0].min(self.ends_deg[1])
    }
    pub fn less_at_corners(&self) -> bool {
        self.min_end() < self.centre_deg - 0.05
    }
}

fn exit_distance(r: V3, u: V3, th: f64, tv: f64, t: V3) -> f64 {
    let ur = t.dot(r).abs();
    let uu = t.dot(u).abs();
    let a = if ur > 1e-15 { th / ur } else { f64::INFINITY };
    let b = if uu > 1e-15 { tv / uu } else { f64::INFINITY };
    a.min(b).atan()
}

/// The edge a camera's view leaves through when heading along tangent `t`:
/// (inward normal of that edge, its two corners).
fn facing_edge(r: V3, u: V3, f: V3, th: f64, tv: f64, t: V3) -> (V3, V3, V3) {
    let ur = t.dot(r);
    let uu = t.dot(u);
    if th * uu.abs() <= tv * ur.abs() {
        let s = ur.signum();
        let n = (f * th - r * s).unit();
        (n, (f + r * (s * th) + u * tv).unit(), (f + r * (s * th) - u * tv).unit())
    } else {
        let s = uu.signum();
        let n = (f * tv - u * s).unit();
        (n, (f + u * (s * tv) + r * th).unit(), (f + u * (s * tv) - r * th).unit())
    }
}

/// Overlap between two cameras, measured in the middle of the shared edge
/// and at its two ends. Negative values are gaps.
pub fn pair_overlap(a: &Camera, b: &Camera) -> PairOverlap {
    let (ra, ua, fa) = a.frame();
    let (rb, ub, fb) = b.frame();
    let (tha, tva) = (a.optics.tan_half_h(), a.optics.tan_half_v());
    let (thb, tvb) = (b.optics.tan_half_h(), b.optics.tan_half_v());
    let sep = angle(fa, fb);
    let (t_ab, t_ba) = if sep < 1e-9 {
        (ra, -ra)
    } else {
        ((fb - fa * fa.dot(fb)).unit(), (fa - fb * fb.dot(fa)).unit())
    };
    let ta = exit_distance(ra, ua, tha, tva, t_ab);
    let tb = exit_distance(rb, ub, thb, tvb, t_ba);
    let centre = (ta + tb - sep) / DEG;
    let (na, ca1, ca2) = facing_edge(ra, ua, fa, tha, tva, t_ab);
    let (nb, cb1, cb2) = facing_edge(rb, ub, fb, thb, tvb, t_ba);
    let depth = |p: V3, n: V3| n.dot(p).clamp(-1.0, 1.0).asin() / DEG;
    let (m1, m2) = if angle(cb1, ca1) + angle(cb2, ca2) <= angle(cb1, ca2) + angle(cb2, ca1) { (ca1, ca2) } else { (ca2, ca1) };
    let e1 = depth(cb1, na).min(depth(m1, nb));
    let e2 = depth(cb2, na).min(depth(m2, nb));
    PairOverlap { a: 0, b: 0, sep_deg: sep / DEG, centre_deg: centre, ends_deg: [e1, e2] }
}

/// The same layout worked out with flat (small-angle) arithmetic, for
/// comparison with the earlier figures.
#[derive(Clone, Debug, PartialEq)]
pub struct FlatEstimate {
    pub width_deg: f64,
    pub height_deg: f64,
    pub offsets: Vec<(f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub sensor: Sensor,
    pub cameras: Vec<Camera>,
    /// Neighbouring cameras (indices into `cameras`).
    pub pairs: Vec<(usize, usize)>,
    pub arrangement: Arrangement,
    /// The overlap the offsets were solved for (None for explicit offsets).
    pub overlap_target: Option<f64>,
    pub flat: FlatEstimate,
}

/// Work out each camera's offsets for a lens set and arrangement.
pub fn build(sensor: &Sensor, lenses: &[Lens], arr: &Arrangement, overlap: OverlapChoice) -> Result<Layout> {
    let n = arr.count();
    let lenses: Vec<Lens> = if lenses.len() == 1 && n > 1 {
        vec![lenses[0]; n]
    } else if lenses.len() == n {
        lenses.to_vec()
    } else {
        return Err(format!(
            "the arrangement ({}) needs {} camera(s) but {} lens(es) were given. Give one lens per camera, or a single lens to use for all",
            arr.describe(),
            n,
            lenses.len()
        ));
    };
    let optics: Vec<Optics> = lenses.iter().map(|&lens| Optics { sensor: sensor.clone(), lens }).collect();
    match arr {
        Arrangement::Offsets(offs) => {
            let cameras: Vec<Camera> = offs
                .iter()
                .zip(optics.iter())
                .enumerate()
                .map(|(i, (&(dx, dy), o))| Camera { name: format!("C{}", i + 1), optics: o.clone(), yaw_deg: dx, pitch_deg: dy, grid_pos: None })
                .collect();
            let mut pairs = Vec::new();
            for i in 0..cameras.len() {
                for j in i + 1..cameras.len() {
                    let reach = (cameras[i].optics.fov_d_deg() + cameras[j].optics.fov_d_deg()) / 2.0;
                    if angle(cameras[i].axis(), cameras[j].axis()) / DEG < reach {
                        pairs.push((i, j));
                    }
                }
            }
            let w0 = cameras.iter().map(|c| c.yaw_deg - c.optics.fov_h_deg() / 2.0).fold(f64::INFINITY, f64::min);
            let w1 = cameras.iter().map(|c| c.yaw_deg + c.optics.fov_h_deg() / 2.0).fold(f64::NEG_INFINITY, f64::max);
            let h0 = cameras.iter().map(|c| c.pitch_deg - c.optics.fov_v_deg() / 2.0).fold(f64::INFINITY, f64::min);
            let h1 = cameras.iter().map(|c| c.pitch_deg + c.optics.fov_v_deg() / 2.0).fold(f64::NEG_INFINITY, f64::max);
            let flat = FlatEstimate { width_deg: w1 - w0, height_deg: h1 - h0, offsets: offs.clone() };
            Ok(Layout { sensor: sensor.clone(), cameras, pairs, arrangement: arr.clone(), overlap_target: None, flat })
        }
        Arrangement::Grid { rows, cols } => build_grid(sensor, &optics, *rows, *cols, overlap.resolve(&lenses), arr),
    }
}

fn build_grid(sensor: &Sensor, optics: &[Optics], rows: usize, cols: usize, ov: f64, arr: &Arrangement) -> Result<Layout> {
    for o in optics {
        if cols > 1 && ov >= o.fov_h_deg() - 0.5 {
            return Err(format!(
                "an overlap of {ov:.1} degrees is too large for the {} lens: its field is only {:.1} degrees wide",
                o.lens.label(),
                o.fov_h_deg()
            ));
        }
        if rows > 1 && ov >= o.fov_v_deg() - 0.5 {
            return Err(format!(
                "an overlap of {ov:.1} degrees is too large for the {} lens: its field is only {:.1} degrees tall",
                o.lens.label(),
                o.fov_v_deg()
            ));
        }
    }
    let idx = |r: usize, c: usize| r * cols + c;
    let row_v = |r: usize, pick: fn(f64, f64) -> f64, init: f64| (0..cols).map(|c| optics[idx(r, c)].fov_v_deg()).fold(init, pick);
    let minv: Vec<f64> = (0..rows).map(|r| row_v(r, f64::min, f64::INFINITY)).collect();
    let maxv: Vec<f64> = (0..rows).map(|r| row_v(r, f64::max, 0.0)).collect();
    // Row tilts. Cameras in one column share their left-right axis, so the
    // overlap between rows is exact along the whole shared edge.
    let mut beta = vec![0.0; rows];
    for r in 1..rows {
        beta[r] = beta[r - 1] - (minv[r - 1] / 2.0 + minv[r] / 2.0 - ov);
    }
    let shift = -((beta[0] + maxv[0] / 2.0) + (beta[rows - 1] - maxv[rows - 1] / 2.0)) / 2.0;
    for b in beta.iter_mut() {
        *b += shift;
    }
    if beta.iter().any(|b| b.abs() > 80.0) {
        return Err("the cameras would have to tilt more than 80 degrees from the centre line; use fewer rows or longer lenses".into());
    }
    let flat_height = (beta[0] + maxv[0] / 2.0) - (beta[rows - 1] - maxv[rows - 1] / 2.0);
    let mut cameras: Vec<Camera> = Vec::with_capacity(rows * cols);
    let mut flat_offsets = Vec::with_capacity(rows * cols);
    let mut flat_width: f64 = 0.0;
    for r in 0..rows {
        let mut row: Vec<Camera> = Vec::with_capacity(cols);
        for c in 0..cols {
            let o = optics[idx(r, c)].clone();
            let mut cam = Camera { name: format!("C{}", idx(r, c) + 1), optics: o, yaw_deg: 0.0, pitch_deg: beta[r], grid_pos: Some((r, c)) };
            if c > 0 {
                let prev = &row[c - 1];
                let f = |yaw: f64| {
                    let mut t = cam.clone();
                    t.yaw_deg = yaw;
                    pair_overlap(prev, &t).centre_deg - ov
                };
                let mut lo = prev.yaw_deg + 1e-6;
                let mut hi = prev.yaw_deg + 170.0;
                if f(hi) > 0.0 || f(lo) < 0.0 {
                    return Err("could not place the cameras for this overlap; try a smaller overlap".into());
                }
                for _ in 0..100 {
                    let mid = 0.5 * (lo + hi);
                    if f(mid) > 0.0 {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                cam.yaw_deg = 0.5 * (lo + hi);
            }
            row.push(cam);
        }
        // Centre the row left-right (a turn about the up axis keeps overlaps).
        let edge_yaw = |cam: &Camera, side: f64| {
            let (rr, _, ff) = cam.frame();
            let d = ff + rr * (side * cam.optics.tan_half_h());
            d.x.atan2(d.y) / DEG
        };
        let left = edge_yaw(&row[0], -1.0);
        let right = edge_yaw(&row[cols - 1], 1.0);
        let shift = -(left + right) / 2.0;
        for cam in row.iter_mut() {
            cam.yaw_deg += shift;
        }
        // Flat arithmetic for comparison.
        let hs: Vec<f64> = row.iter().map(|c| c.optics.fov_h_deg()).collect();
        let mut fy = vec![0.0; cols];
        for c in 1..cols {
            fy[c] = fy[c - 1] + hs[c - 1] / 2.0 + hs[c] / 2.0 - ov;
        }
        let fshift = -((fy[0] - hs[0] / 2.0) + (fy[cols - 1] + hs[cols - 1] / 2.0)) / 2.0;
        for (c, y) in fy.iter().enumerate() {
            flat_offsets.push((y + fshift, beta[r]));
            let _ = c;
        }
        flat_width = flat_width.max(hs.iter().sum::<f64>() - (cols as f64 - 1.0) * ov);
        cameras.extend(row);
    }
    let mut pairs = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            if c + 1 < cols {
                pairs.push((idx(r, c), idx(r, c + 1)));
            }
            if r + 1 < rows {
                pairs.push((idx(r, c), idx(r + 1, c)));
            }
        }
    }
    Ok(Layout {
        sensor: sensor.clone(),
        cameras,
        pairs,
        arrangement: arr.clone(),
        overlap_target: Some(ov),
        flat: FlatEstimate { width_deg: flat_width, height_deg: flat_height, offsets: flat_offsets },
    })
}

impl Layout {
    pub fn polys(&self) -> Vec<ConvexPoly> {
        self.cameras.iter().map(|c| c.poly()).collect()
    }

    pub fn overlaps(&self) -> Vec<PairOverlap> {
        self.pairs
            .iter()
            .map(|&(a, b)| {
                let mut p = pair_overlap(&self.cameras[a], &self.cameras[b]);
                p.a = a;
                p.b = b;
                p
            })
            .collect()
    }

    pub fn lens_summary(&self) -> String {
        let mut parts: Vec<(String, usize)> = Vec::new();
        for c in &self.cameras {
            let l = c.optics.lens.label();
            match parts.iter_mut().find(|(k, _)| *k == l) {
                Some(p) => p.1 += 1,
                None => parts.push((l, 1)),
            }
        }
        parts.iter().map(|(l, n)| format!("{n} x {l}")).collect::<Vec<_>>().join(" + ")
    }
}

/// What the cameras cover together, in the unit frame (no horizon).
#[derive(Clone, Debug)]
pub struct Coverage {
    /// Solid angle of the union of all views, steradians.
    pub solid_angle_sr: f64,
    /// Covered extent along the unit's horizontal and vertical centre lines
    /// through the boresight: (left, right, up, down) in degrees. None if the
    /// boresight itself is not covered.
    pub centre_line: Option<[f64; 4]>,
    /// Extremes over the whole covered area, as turn (right-left) and tilt
    /// (up-down) angles: (min turn, max turn, min tilt, max tilt), degrees.
    pub extent: [f64; 4],
    pub holes: usize,
    pub hole_sr: f64,
    /// False if the outline could not be traced (hole count then unknown).
    pub outline_ok: bool,
}

impl Coverage {
    pub fn centre_width(&self) -> Option<f64> {
        self.centre_line.map(|c| c[0] + c[1])
    }
    pub fn centre_height(&self) -> Option<f64> {
        self.centre_line.map(|c| c[2] + c[3])
    }
    pub fn extent_width(&self) -> f64 {
        self.extent[1] - self.extent[0]
    }
    pub fn extent_height(&self) -> f64 {
        self.extent[3] - self.extent[2]
    }
}

pub fn coverage(layout: &Layout) -> Coverage {
    let polys = layout.polys();
    let solid = union_measure(&polys, |p| p.area());
    let covered = |p: V3| polys.iter().any(|q| q.contains(p, 1e-12));
    let fwd = V3::new(0.0, 1.0, 0.0);
    let walk = |dir: V3| {
        let at = |s: f64| fwd * s.cos() + dir * s.sin();
        let step = 0.05 * DEG;
        let mut s = 0.0;
        while s < 180.0 * DEG && covered(at(s + step)) {
            s += step;
        }
        let (mut lo, mut hi) = (s, s + step);
        for _ in 0..50 {
            let m = 0.5 * (lo + hi);
            if covered(at(m)) {
                lo = m;
            } else {
                hi = m;
            }
        }
        lo / DEG
    };
    let centre_line = if covered(fwd) {
        Some([
            walk(V3::new(-1.0, 0.0, 0.0)),
            walk(V3::new(1.0, 0.0, 0.0)),
            walk(V3::new(0.0, 0.0, 1.0)),
            walk(V3::new(0.0, 0.0, -1.0)),
        ])
    } else {
        None
    };
    let mut ext = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    for p in &polys {
        for v in densify_ring(&p.verts, 0.1 * DEG) {
            let yaw = v.x.atan2(v.y) / DEG;
            let pitch = v.z.clamp(-1.0, 1.0).asin() / DEG;
            ext[0] = ext[0].min(yaw);
            ext[1] = ext[1].max(yaw);
            ext[2] = ext[2].min(pitch);
            ext[3] = ext[3].max(pitch);
        }
    }
    let (holes, hole_sr, outline_ok) = match trace_union(&polys, 0.1 * DEG) {
        Some(loops) => {
            let hs: Vec<_> = loops.iter().filter(|l| l.is_hole).collect();
            (hs.len(), hs.iter().map(|l| crate::sphere::signed_area(&l.points).abs()).sum(), true)
        }
        None => (0, 0.0, false),
    };
    Coverage { solid_angle_sr: solid, centre_line, extent: ext, holes, hole_sr, outline_ok }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lens(f: f64) -> Lens {
        Lens { focal_mm: f, f_number: Some(1.6) }
    }

    fn block(f: f64, ov: f64) -> Layout {
        build(&Sensor::imx678(), &[lens(f)], &Arrangement::Grid { rows: 2, cols: 2 }, OverlapChoice::Deg(ov)).unwrap()
    }

    #[test]
    fn flat_estimates_match_reference_numbers() {
        // Reference: blocks with 8, 6 and 3 degrees of overlap come to about
        // 122 x 71, 97 x 54 and 51 x 28 degrees (flat arithmetic).
        for (f, ov, w, h) in [(6.0, 8.0, 122.0, 71.0), (8.0, 6.0, 97.0, 54.0), (16.0, 3.0, 51.0, 28.0)] {
            let l = block(f, ov);
            assert!((l.flat.width_deg - w).abs() < 1.0, "{f}: {}", l.flat.width_deg);
            assert!((l.flat.height_deg - h).abs() < 1.0, "{f}: {}", l.flat.height_deg);
        }
        // Flat offsets for choice A: +-28.6 and +-15.8.
        let l = block(6.0, 8.0);
        assert!((l.flat.offsets[0].0 + 28.6).abs() < 0.05);
        assert!((l.flat.offsets[0].1 - 15.8).abs() < 0.05);
    }

    #[test]
    fn solved_overlap_is_met_at_the_centre_of_every_shared_edge() {
        for (f, ov) in [(6.0, 8.0), (8.0, 6.0), (16.0, 3.0)] {
            let l = block(f, ov);
            for p in l.overlaps() {
                assert!((p.centre_deg - ov).abs() < 1e-6, "{f}: {:?}", p);
            }
        }
    }

    #[test]
    fn overlap_narrows_towards_the_corners() {
        let l = block(6.0, 8.0);
        for p in l.overlaps() {
            assert!(p.less_at_corners(), "{:?}", p);
            let same_column = l.cameras[p.a].grid_pos.unwrap().1 == l.cameras[p.b].grid_pos.unwrap().1;
            if same_column {
                // Upper and lower cameras share their left-right axis: the
                // shared edges are great circles through that axis, so the
                // strip narrows equally at both ends, to 8 deg x sin(angle
                // of the corner from that axis).
                assert!((p.ends_deg[0] - p.ends_deg[1]).abs() < 1e-9, "{:?}", p);
                let (r, _, _) = l.cameras[p.a].frame();
                let o = &l.cameras[p.a].optics;
                let (_, u, f) = l.cameras[p.a].frame();
                let corner = (f + r * o.tan_half_h() - u * o.tan_half_v()).unit();
                let from_axis = crate::geom::angle(corner, r);
                let want = ((8.0 * DEG).sin() * from_axis.sin()).asin() / DEG;
                assert!((p.ends_deg[0] - want).abs() < 0.01, "{:?} vs {want}", p);
            } else {
                // Side-by-side tilted cameras: a wedge, wider at the outer end.
                assert!((p.ends_deg[0] - p.ends_deg[1]).abs() > 1.0, "{:?}", p);
            }
        }
        // A level row: both ends equal, slightly less than the middle.
        let l = build(&Sensor::imx678(), &[lens(8.0)], &Arrangement::Grid { rows: 1, cols: 2 }, OverlapChoice::Deg(6.0)).unwrap();
        let p = &l.overlaps()[0];
        assert!((p.ends_deg[0] - p.ends_deg[1]).abs() < 1e-9 && p.ends_deg[0] < 6.0);
    }

    #[test]
    fn spherical_offsets_differ_from_flat_for_tilted_rows() {
        let l = block(6.0, 8.0);
        // Tilt is the same as flat (shared left-right axis).
        assert!((l.cameras[0].pitch_deg - 15.8).abs() < 0.05);
        // The turn must be larger than flat 28.6 because tilted cameras sit
        // closer together than their turn angles suggest.
        assert!(l.cameras[1].yaw_deg > 28.7, "{}", l.cameras[1].yaw_deg);
        // Using the flat offsets gives more than 8 degrees at the centre of
        // the upper and lower shared edges.
        let offs = l.flat.offsets.clone();
        let flat = build(&Sensor::imx678(), &[lens(6.0)], &Arrangement::Offsets(offs), OverlapChoice::Auto).unwrap();
        let p = pair_overlap(&flat.cameras[0], &flat.cameras[1]);
        assert!(p.centre_deg > 8.5, "{:?}", p);
    }

    #[test]
    fn single_row_matches_flat_at_the_centre_line() {
        // In a level row, the overlap along the centre line is exactly the
        // flat value, so turns equal flat ones.
        let l = build(&Sensor::imx678(), &[lens(8.0)], &Arrangement::Grid { rows: 1, cols: 4 }, OverlapChoice::Deg(6.0)).unwrap();
        for (c, f) in l.cameras.iter().zip(l.flat.offsets.iter()) {
            assert!((c.yaw_deg - f.0).abs() < 1e-6, "{} vs {}", c.yaw_deg, f.0);
        }
        let cov = coverage(&l);
        assert!((cov.centre_width().unwrap() - l.flat.width_deg).abs() < 0.01);
    }

    #[test]
    fn coverage_of_one_camera_is_its_rectangle() {
        let l = build(&Sensor::imx678(), &[lens(6.0)], &Arrangement::Grid { rows: 1, cols: 1 }, OverlapChoice::Auto).unwrap();
        let cov = coverage(&l);
        let o = &l.cameras[0].optics;
        // Exact solid angle of a rectilinear field: 4 asin(sin a sin b).
        let a = o.tan_half_h().atan();
        let b = o.tan_half_v().atan();
        let want = 4.0 * (a.sin() * b.sin()).asin();
        assert!((cov.solid_angle_sr - want).abs() < 1e-9);
        assert!((cov.centre_width().unwrap() - o.fov_h_deg()).abs() < 0.01);
        assert!((cov.centre_height().unwrap() - o.fov_v_deg()).abs() < 0.01);
        assert_eq!(cov.holes, 0);
    }

    #[test]
    fn block_has_no_hole_and_union_is_less_than_the_sum() {
        let l = block(6.0, 8.0);
        let cov = coverage(&l);
        assert!(cov.outline_ok);
        assert_eq!(cov.holes, 0);
        let sum: f64 = l.polys().iter().map(|p| p.area()).sum();
        assert!(cov.solid_angle_sr < sum);
        assert!(cov.solid_angle_sr > 0.8 * sum);
    }

    #[test]
    fn negative_overlap_leaves_a_hole_in_a_block() {
        let l = block(16.0, -1.0);
        let cov = coverage(&l);
        assert!(cov.centre_line.is_none() || cov.holes > 0 || !cov.outline_ok);
    }

    #[test]
    fn mixed_block_places_rows_independently() {
        let ls = vec![lens(8.0), lens(8.0), lens(16.0), lens(16.0)];
        let l = build(&Sensor::imx678(), &ls, &Arrangement::Grid { rows: 2, cols: 2 }, OverlapChoice::Auto).unwrap();
        assert_eq!(l.overlap_target, Some(3.0));
        assert!(l.cameras[0].pitch_deg > 0.0 && l.cameras[2].pitch_deg < 0.0);
        assert!(l.cameras[1].yaw_deg > l.cameras[3].yaw_deg);
        for p in l.overlaps() {
            if l.cameras[p.a].optics.lens == l.cameras[p.b].optics.lens {
                assert!((p.centre_deg - 3.0).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn bad_inputs_are_errors_not_panics() {
        assert!(Arrangement::parse("hexagon", None).is_err());
        assert!(Arrangement::parse("grid:0x3", None).is_err());
        assert!(Arrangement::parse("grid:5x5", None).is_err());
        assert!(Arrangement::parse("offsets", None).is_err());
        assert!(Arrangement::parse("x", Some("1,2;banana")).is_err());
        assert_eq!(Arrangement::parse("block", Some("-1,2; 1,2")).unwrap().count(), 2);
        assert!(OverlapChoice::parse("lots").is_err());
        let r = build(&Sensor::imx678(), &[lens(16.0)], &Arrangement::Grid { rows: 2, cols: 2 }, OverlapChoice::Deg(20.0));
        assert!(r.is_err());
        let r = build(&Sensor::imx678(), &[lens(6.0), lens(8.0)], &Arrangement::Grid { rows: 2, cols: 2 }, OverlapChoice::Auto);
        assert!(r.is_err());
    }
}
