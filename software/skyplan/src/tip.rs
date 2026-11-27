//! Revision 4: where the timing light's glow falls in the picture, how much
//! of the picture it costs, and what the part carrying the light blocks.
//! Also the paper comparison of the three candidate places for the light
//! (interfaces.md 10.2): A, a tip piece at the visor lip; B, inside the seal
//! at the window's inner face; C, a longer arm further out.
//!
//! Model (thin lens focused at infinity, no distortion): a point at distance
//! s in front of the entrance pupil, offset (x, y) from the axis, lands at
//! f x (offset / s) on the sensor and is spread into a uniform disc of
//! diameter f x A / s, where A = f / N is the entrance pupil's diameter.
//! A part in front of the lens blocks, for each direction of view, the share
//! of the pupil whose rays in that direction pass through it (traced here
//! from points spread over the pupil).

use crate::csg::{Frame, Node};
use crate::geom::V3;
use crate::nose::{picture_pos, ray_check, seen_by_others, tip_holder, Feature, NoseParams, TipSpec};
use crate::optics::Optics;

/// What one light position costs in one camera's picture.
#[derive(Clone, Debug)]
pub struct Glow {
    /// Pupil depth behind the lens front this was worked out for.
    pub depth: f64,
    /// Centre of the glow (column from the left, row from the top) and its diameter, pixels.
    pub col: f64,
    pub row: f64,
    pub diam: f64,
    /// Share of the picture inside the glow's disc.
    pub disc_frac: f64,
    /// Width of the glow across the strip the analyser measures (rows 0 to 8), pixels.
    pub strip_w: f64,
    /// Rectangle of the picture the part carrying the light dims by more
    /// than `DIM_SLIGHT` (columns from, to; rows from, to), if any. A steady
    /// dimming like this is ordinary vignetting, which GMN's flat field
    /// corrects; it costs sensitivity there, not sky.
    pub dim_box: Option<[f64; 4]>,
    /// Rectangle the part dims by more than `DIM_LOST`: counted as sky lost.
    pub lost_box: Option<[f64; 4]>,
    /// Largest share of the light the part blocks for any direction in view.
    pub dim_max: f64,
    /// The rectangle to mask out of meteor detection: the glow's part of
    /// the picture together with the badly dimmed part. Columns, rows.
    pub mask: Option<[f64; 4]>,
    pub mask_frac: f64,
}

/// Dimming counted as "slightly dimmed" and as "lost".
pub const DIM_SLIGHT: f64 = 0.02;
pub const DIM_LOST: f64 = 0.25;

fn grow(b: &mut Option<[f64; 4]>, r: [f64; 4]) {
    match b {
        Some(x) => {
            x[0] = x[0].min(r[0]);
            x[1] = x[1].max(r[1]);
            x[2] = x[2].min(r[2]);
            x[3] = x[3].max(r[3]);
        }
        None => *b = Some(r),
    }
}

impl Glow {
    pub fn in_picture(&self) -> bool {
        self.disc_frac > 0.0
    }
}

/// Glow of a light at `src` (camera frame) seen with the pupil `depth` mm
/// behind the lens front at `front_z`, and what `part` (world coordinates,
/// occupying camera-frame z from `pz.0` to `pz.1`) blocks.
pub fn glow(f: &Feature, o: &Optics, front_z: f64, depth: f64, src: V3, part: Option<(&Node, (f64, f64))>) -> Option<Glow> {
    let zp = front_z - depth;
    let (col, row, _, blob) = picture_pos(src, zp, o)?;
    let diam = blob.unwrap_or(0.0);
    let (w, h) = (o.sensor.width_px as f64, o.sensor.height_px as f64);
    let r = diam / 2.0;
    // Area of the disc inside the picture, row by row.
    let mut area = 0.0;
    let mut gbox: Option<[f64; 4]> = None;
    let r0 = (row - r).floor().max(0.0) as i64;
    let r1 = (row + r).ceil().min(h) as i64;
    for k in r0..r1 {
        let y = k as f64 + 0.5 - row;
        if y.abs() >= r {
            continue;
        }
        let half = (r * r - y * y).sqrt();
        let a = (col - half).max(0.0);
        let b = (col + half).min(w);
        if b > a {
            area += b - a;
            let bx = gbox.get_or_insert([a, b, k as f64, k as f64 + 1.0]);
            bx[0] = bx[0].min(a);
            bx[1] = bx[1].max(b);
            bx[3] = k as f64 + 1.0;
        }
    }
    let strip_w = {
        let y = 4.0 - row;
        if y.abs() < r {
            let half = (r * r - y * y).sqrt();
            ((col + half).min(w) - (col - half).max(0.0)).max(0.0)
        } else {
            0.0
        }
    };
    let (dim_box, lost_box, dim_max) = match (part, o.lens.aperture_mm()) {
        (Some((node, pz)), Some(a)) => dimming(f, o, zp, a / 2.0, node, pz),
        _ => (None, None, 0.0),
    };
    let mut mask = gbox;
    if let Some(l) = lost_box {
        grow(&mut mask, l);
    }
    let mask_frac = mask.map(|m| (m[1] - m[0]) * (m[3] - m[2]) / (w * h)).unwrap_or(0.0);
    Some(Glow { depth, col, row, diam, disc_frac: area / (w * h), strip_w, dim_box, lost_box, dim_max, mask, mask_frac })
}

/// Directions of view (a grid over the whole picture) whose light the part
/// blocks, traced from points spread over the entrance pupil.
fn dimming(f: &Feature, o: &Optics, zp: f64, rp: f64, node: &Node, pz: (f64, f64)) -> (Option<[f64; 4]>, Option<[f64; 4]>, f64) {
    let (w, h) = (o.sensor.width_px as f64, o.sensor.height_px as f64);
    let pix = o.sensor.pixel_mm();
    let fl = o.lens.focal_mm;
    let mut pupil = vec![(0.0, 0.0)];
    for (n, rr) in [(8, 0.35), (16, 0.7), (24, 1.0)] {
        for k in 0..n {
            let t = k as f64 / n as f64 * std::f64::consts::TAU;
            pupil.push((rr * rp * t.cos(), rr * rp * t.sin()));
        }
    }
    let (sc, sr) = (32.0, 24.0);
    let mut bx: Option<[f64; 4]> = None;
    let mut lost: Option<[f64; 4]> = None;
    let mut worst: f64 = 0.0;
    let mut r = sr / 2.0;
    while r < h {
        let mut c = sc / 2.0;
        while c < w {
            let dx = -(c - w / 2.0) * pix / fl;
            let dy = (h / 2.0 - r) * pix / fl;
            let mut blocked = 0;
            for &(px, py) in &pupil {
                let mut z = pz.0 - 0.3;
                while z <= pz.1 + 0.3 {
                    let t = z - zp;
                    let q = f.frame.to_world(V3::new(px + dx * t, py + dy * t, z));
                    if node.bb.contains(q) && node.contains(q) {
                        blocked += 1;
                        break;
                    }
                    z += 0.25;
                }
            }
            let frac = blocked as f64 / pupil.len() as f64;
            let cell = [c - sc / 2.0, c + sc / 2.0, r - sr / 2.0, r + sr / 2.0];
            if frac > DIM_SLIGHT {
                grow(&mut bx, cell);
            }
            if frac > DIM_LOST {
                grow(&mut lost, cell);
            }
            worst = worst.max(frac);
            c += sc;
        }
        r += sr;
    }
    let clip = |b: [f64; 4]| [b[0].max(0.0), b[1].min(w), b[2].max(0.0), b[3].min(h)];
    (bx.map(clip), lost.map(clip), worst)
}

/// The tip piece of one camera, at the pupil depth it was designed for and
/// at the depths that bracket the unknown.
#[derive(Clone, Debug)]
pub struct TipReport {
    pub name: String,
    pub design_depth: f64,
    pub depth_assumed: bool,
    pub r_tip: f64,
    pub reach: f64,
    /// Glow at the design depth and at 5, 15 and 30 mm.
    pub design: Glow,
    pub by_depth: Vec<Glow>,
    /// How far the arm would have to reach inwards (from the fibre channel)
    /// to put the glow's centre on the aim row, for each bracketing depth.
    pub reach_for: Vec<(f64, f64)>,
    pub seen_by: Vec<String>,
    /// For the spectral camera: the first-order image of the (green) light,
    /// pixels to the side of the glow, when the grating spreads along the rows,
    /// and the share of the picture its own mask rectangle takes.
    pub first_order_px: Option<f64>,
    pub copy_frac: Option<f64>,
}

pub const BRACKET_DEPTHS: [f64; 3] = [5.0, 15.0, 30.0];

pub fn tip_report(f: &Feature, feats: &[Feature], solid: &Node, ts: &TipSpec) -> Option<TipReport> {
    let fg = f.fibre.as_ref()?;
    let t = fg.tip.as_ref()?;
    let c = f.cam.as_ref()?;
    let o = f.optics.as_ref()?;
    let pz = (t.z_back, t.z_back + ts.arm_t);
    let design = glow(f, o, c.front_z, t.design_depth, t.emitter_local, Some((&t.holder, pz)))?;
    let by_depth: Vec<Glow> = BRACKET_DEPTHS.iter().filter_map(|&d| glow(f, o, c.front_z, d, t.emitter_local, Some((&t.holder, pz)))).collect();
    let aim = fg.aim.0.hypot(fg.aim.1);
    let reach_for = BRACKET_DEPTHS.iter().map(|&d| (d, fg.r_b - aim * (fg.z_lip - (c.front_z - d)))).collect();
    let first_order_px = f.grating.as_ref().map(|g| {
        // A green light (525 nm, ASSUMED colour) through the grating.
        let s1 = (g.spec.lines_per_mm * 525.0e-6).min(0.999);
        o.lens.focal_mm * s1.asin().tan() / o.sensor.pixel_mm()
    });
    let w = o.sensor.width_px as f64;
    let h = o.sensor.height_px as f64;
    let copy_frac = first_order_px.map(|dx| {
        // The glow's own rectangle moved sideways, clipped to the picture.
        let r = design.diam / 2.0;
        let (c0, c1) = ((design.col + dx - r).max(0.0), (design.col + dx + r).min(w));
        let (r0, r1) = ((design.row - r).max(0.0), (design.row + r).min(h));
        ((c1 - c0).max(0.0) * (r1 - r0).max(0.0)) / (w * h)
    });
    Some(TipReport {
        name: f.name.clone(),
        design_depth: t.design_depth,
        depth_assumed: c.depth_assumed,
        r_tip: t.r_tip,
        reach: t.reach,
        design,
        by_depth,
        reach_for,
        seen_by: seen_by_others(t.emitter_world, &f.name, feats, solid),
        first_order_px,
        copy_frac,
    })
}

/// One candidate place for the light, worked out on one camera.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub label: String,
    pub what: String,
    /// Distance of the light in front of the lens front, mm.
    pub z_ahead: f64,
    pub by_depth: Vec<Glow>,
    pub seen_by: Vec<String>,
    /// Rays of other cameras' views the part would block (camera, blocked of total).
    pub blocks_others: Vec<(String, usize, usize)>,
    pub notes: Vec<String>,
}

/// The paper comparison of A, B and C on one camera (normally C1). Each
/// light is placed where it centres the glow on the aim row at the camera's
/// design pupil depth, then the result is worked out for 5, 15 and 30 mm.
pub fn study(f: &Feature, feats: &[Feature], solid: &Node, p: &NoseParams, ts: &TipSpec, c_extra: &[f64]) -> Option<Vec<Candidate>> {
    let fg = f.fibre.as_ref()?;
    let t = fg.tip.as_ref()?;
    let c = f.cam.as_ref()?;
    let o = f.optics.as_ref()?;
    let st = f.stack.as_ref()?;
    let fr: Frame = t.frame;
    let aim = fg.aim.0.hypot(fg.aim.1);
    let (sp, cp) = fg.phi.sin_cos();
    let zp_design = c.front_z - t.design_depth;
    let at = |z: f64| -> (f64, V3) {
        let r = aim * (z - zp_design);
        (r, V3::new(r * cp, r * sp, z))
    };
    let r_in = |z: f64| fg.visor_r0 + (z - fg.visor_z0) * fg.visor_th;
    let others = |node: &Node| -> Vec<(String, usize, usize)> {
        feats
            .iter()
            .filter(|g| g.name != f.name && g.cam.is_some())
            .map(|g| {
                let (tot, b, _) = ray_check(g, solid, &[node], p);
                (g.name.clone(), b, tot)
            })
            .filter(|x| x.1 > 0)
            .collect()
    };
    let depths = |src: V3, part: &Node, pz: (f64, f64)| -> Vec<Glow> { BRACKET_DEPTHS.iter().filter_map(|&d| glow(f, o, c.front_z, d, src, Some((part, pz)))).collect() };
    let mut out = Vec::new();

    // A: the tip piece as drawn.
    let pz_a = (t.z_back, t.z_back + ts.arm_t);
    out.push(Candidate {
        label: "A".into(),
        what: "tip piece at the visor lip (as drawn)".into(),
        z_ahead: t.z_back - c.front_z,
        by_depth: depths(t.emitter_local, &t.holder, pz_a),
        seen_by: seen_by_others(t.emitter_world, &f.name, feats, solid),
        blocks_others: others(&t.holder),
        notes: vec![format!("arm reaches {:.1} mm inwards from the fibre channel", t.reach)],
    });

    // B: inside the seal, fibre end just behind the window's inner face.
    let fib = p.fibre.as_ref().map(|x| x.fibre_d).unwrap_or(2.2);
    let zb = st.z_win_in - 0.2 - fib / 2.0;
    let (rb, eb) = at(zb);
    let bar_b = Node::cuboid(fr, V3::new(rb - fib / 2.0, -fib / 2.0, zb - fib / 2.0), V3::new(st.r_cav + 0.5, fib / 2.0, zb + fib / 2.0));
    let gap = st.z_win_in - st.z_lens_front;
    let mut nb = vec![format!(
        "the fibre would lie across the gap between lens and window, from the bore wall ({:.1} mm from the axis) to {:.1} mm from the axis, and turn 90 degrees towards the lens there",
        st.r_cav, rb
    )];
    if gap < fib + 1.0 {
        nb.push(format!("does not fit as drawn: the lens-to-window gap is {:.1} mm, a {} mm fibre needs at least {:.1} mm", gap, crate::optics::fmt_num(fib), fib + 1.0));
    }
    out.push(Candidate {
        label: "B".into(),
        what: "inside the seal, at the window's inner face".into(),
        z_ahead: zb - c.front_z,
        by_depth: depths(eb, &bar_b, (zb - fib, zb + fib)),
        seen_by: Vec::new(),
        blocks_others: Vec::new(),
        notes: nb,
    });

    // C: a longer arm, `extra` mm beyond the visor lip.
    for &extra in c_extra {
        let zc = fg.z_lip + extra;
        let (rc, ec) = at(zc);
        let x_out = r_in(zc) + 7.0;
        let holder = tip_holder(&fr, rc, x_out, zc, ts);
        let strut = Node::inter(vec![
            Node::diff(
                Node::cone(f.frame, fg.z_lip - 0.1, zc + ts.arm_t, r_in(fg.z_lip) + 0.5, r_in(zc + ts.arm_t) + 0.5 + 3.0),
                vec![Node::cone(f.frame, fg.z_lip - 0.2, zc + ts.arm_t + 0.1, r_in(fg.z_lip), r_in(zc + ts.arm_t + 0.1))],
            ),
            Node::cuboid(fr, V3::new(0.0, -3.0, fg.z_lip), V3::new(1000.0, 3.0, zc + ts.arm_t)),
        ]);
        let part = Node::union(vec![holder, strut]);
        let world = f.frame.to_world(ec);
        out.push(Candidate {
            label: format!("C{}", extra.round() as i64),
            what: format!("arm {} mm beyond the visor lip", crate::optics::fmt_num(extra)),
            z_ahead: zc - c.front_z,
            by_depth: depths(ec, &part, (fg.z_lip, zc + ts.arm_t)),
            seen_by: seen_by_others(world, &f.name, feats, solid),
            blocks_others: others(&part),
            notes: vec![format!("arm {:.0} mm long from the pod face, reaching {:.1} mm inwards at its end", zc - st.z_face, x_out - 7.0 - rc)],
        });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::optics::{Lens, Sensor};

    #[test]
    fn glow_disc_and_strip_by_hand() {
        let o = Optics { sensor: Sensor::imx678(), lens: Lens { focal_mm: 8.5, f_number: Some(1.5) } };
        let f = Feature {
            name: "T".into(),
            what: String::new(),
            frame: Frame::world(),
            turn_deg: 0.0,
            tilt_deg: 0.0,
            solids: vec![],
            cuts: vec![],
            visor: None,
            parts: vec![],
            keep_out: vec![],
            obstacles: vec![],
            board_env: None,
            cam: None,
            stack: None,
            small: vec![],
            visor_cuts: vec![],
            fibre: None,
            heater: None,
            grating: None,
            optics: None,
            lens: None,
            tip_obstacle: None,
        };
        // A light 40 mm in front of the pupil on the axis: centred, f A / s across.
        let g = glow(&f, &o, 50.0, 10.0, V3::new(0.0, 0.0, 80.0), None).unwrap();
        let d = 8.5 * (8.5 / 1.5) / 40.0 / 0.002;
        assert!((g.diam - d).abs() < 1e-6 && (g.col - 1920.0).abs() < 1e-9 && (g.row - 1080.0).abs() < 1e-9);
        let disc = std::f64::consts::PI * d * d / 4.0 / (3840.0 * 2160.0);
        assert!((g.disc_frac - disc).abs() / disc < 0.01, "{} {}", g.disc_frac, disc);
        assert_eq!(g.strip_w, 0.0);
        // Centre on the top row: half the disc is in the picture, and the strip is nearly the full width.
        let y = 1080.0 * 0.002 / 8.5 * 40.0;
        let g = glow(&f, &o, 50.0, 10.0, V3::new(0.0, y, 80.0), None).unwrap();
        assert!(g.row.abs() < 1e-6);
        assert!((g.disc_frac - disc / 2.0).abs() / disc < 0.01);
        assert!(g.strip_w > 0.99 * d && g.strip_w <= d);
        let m = g.mask.unwrap();
        assert!(m[2] == 0.0 && (m[3] - d / 2.0).abs() < 1.5);
        // A small part 80 mm in front of the pupil, 5-8 mm above the axis,
        // dims a patch about 6.5/80 rad above the centre (345 px), about
        // (A/2 + its half size)/s across, and nothing else.
        let part = Node::cuboid(Frame::world(), V3::new(-1.0, 5.0, 120.0), V3::new(1.0, 8.0, 122.0));
        let g = glow(&f, &o, 50.0, 10.0, V3::new(0.0, 0.0, 80.0), Some((&part, (120.0, 122.0)))).unwrap();
        let b = g.dim_box.unwrap();
        assert!(g.dim_max > DIM_SLIGHT && g.dim_max <= 1.0);
        assert!(b[0] > 1500.0 && b[1] < 2340.0 && b[2] > 400.0 && b[3] < 1080.0, "{b:?}");
        // A part right in front of the pupil dims the whole picture a little instead.
        let near = Node::cuboid(Frame::world(), V3::new(-0.5, -0.5, 41.0), V3::new(0.5, 0.5, 42.0));
        let g = glow(&f, &o, 50.0, 10.0, V3::new(0.0, 0.0, 80.0), Some((&near, (41.0, 42.0)))).unwrap();
        assert!(g.lost_box.is_none() && g.dim_max < DIM_LOST);
    }
}
