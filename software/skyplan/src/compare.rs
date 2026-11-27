//! Side-by-side comparison of lens sets.

use crate::earth::{Pointing, Site};
use crate::footprint::{self, Scene};
use crate::layout::{self, Arrangement, Coverage, Layout, OverlapChoice};
use crate::optics::{fmt_num, parse_lenses, readout_note, Lens, Optics, Sensor, GMN_STANDARD_LENS};
use crate::Result;

#[derive(Clone, Debug)]
pub struct CompareSet {
    pub label: String,
    pub lenses: Vec<Lens>,
    pub arrangement: Arrangement,
    pub overlap: OverlapChoice,
}

/// `LABEL=LENSES@ARRANGEMENT[@OVERLAP]`, for example
/// `My set=2x8/1.6,2x16/1.6@block@4`.
pub fn parse_set(s: &str) -> Result<CompareSet> {
    let bad = || format!("could not read the set \"{s}\". Write LABEL=LENSES@ARRANGEMENT, optionally @OVERLAP, such as \"mixed=2x8/1.6,2x16/1.6@block@4\"");
    let (label, rest) = s.split_once('=').ok_or_else(bad)?;
    let mut parts = rest.split('@');
    let lenses = parse_lenses(parts.next().ok_or_else(bad)?)?;
    let arrangement = Arrangement::parse(parts.next().ok_or_else(bad)?, None)?;
    let overlap = match parts.next() {
        Some(o) => OverlapChoice::parse(o)?,
        None => OverlapChoice::Auto,
    };
    if parts.next().is_some() {
        return Err(bad());
    }
    let label = label.trim();
    if label.is_empty() || label.len() > 60 {
        return Err("each set needs a label of 1 to 60 characters".into());
    }
    Ok(CompareSet { label: label.to_string(), lenses, arrangement, overlap })
}

/// The sets compared by default. The decided first build (owner decision 13)
/// comes first: Commonlands CIL521 (8.5 mm f/1.5) with 6 degrees overlap, and
/// its alternative, the Tamron M118FM08 (8 mm f/1.4). The others are kept for
/// the record: 6 mm at f/1.7 matches the Commonlands CIL059; 8 mm and 16 mm
/// at f/1.6 are an assumption.
pub fn default_sets() -> Vec<CompareSet> {
    let mk = |label: &str, spec: &str| parse_set(&format!("{label}={spec}")).expect("built-in set is valid");
    vec![
        mk("4 x 8.5 mm block, CIL521 (decided)", "4x8.5/1.5@block@6"),
        mk("4 x 8 mm block, Tamron M118FM08 (alternative)", "4x8/1.4@block@6"),
        mk("4 x 6 mm block (former choice A)", "4x6/1.7@block"),
        mk("4 x 8 mm block", "4x8/1.6@block"),
        mk("4 x 8 mm row", "4x8/1.6@row"),
        mk("4 x 16 mm block", "4x16/1.6@block"),
        mk("4 x 16 mm row", "4x16/1.6@row"),
        mk("2 x 8 + 2 x 16 mm block (8 mm on top)", "2x8/1.6,2x16/1.6@block"),
        mk("2 x 8 + 2 x 16 mm row (16 mm in the middle)", "8/1.6,2x16/1.6,8/1.6@row"),
    ]
}

#[derive(Clone, Debug)]
pub struct CompareRow {
    pub set: CompareSet,
    pub layout: Layout,
    pub coverage: Coverage,
    pub patch: footprint::PatchStats,
    pub sky_above_min_sr: f64,
    pub min_corner_overlap: Option<f64>,
}

pub struct CompareContext {
    pub sensor: Sensor,
    pub fps: f64,
    pub site: Site,
    pub el_deg: f64,
    pub height_km: f64,
    pub min_elev_deg: f64,
}

pub fn run(sets: &[CompareSet], ctx: &CompareContext) -> Result<Vec<CompareRow>> {
    let mut rows = Vec::new();
    for set in sets {
        let layout = layout::build(&ctx.sensor, &set.lenses, &set.arrangement, set.overlap).map_err(|e| format!("{}: {e}", set.label))?;
        let coverage = layout::coverage(&layout);
        let scene = Scene::new(ctx.site, Pointing::new(0.0, ctx.el_deg)?, ctx.height_km, ctx.min_elev_deg)?;
        let fp = footprint::compute(&layout, &scene, false);
        let min_corner_overlap = layout.overlaps().iter().map(|p| p.min_end()).reduce(f64::min);
        rows.push(CompareRow { set: set.clone(), layout, coverage, patch: fp.union, sky_above_min_sr: fp.sky_sr, min_corner_overlap });
    }
    Ok(rows)
}

fn unique_lenses(l: &Layout) -> Vec<Lens> {
    let mut v: Vec<Lens> = Vec::new();
    for c in &l.cameras {
        if !v.contains(&c.optics.lens) {
            v.push(c.optics.lens);
        }
    }
    v
}

fn sq_deg(sr: f64) -> f64 {
    sr * (180.0 / std::f64::consts::PI).powi(2)
}

fn sharp_range(l: &Layout) -> (f64, f64) {
    let v: Vec<f64> = l.cameras.iter().map(|c| c.optics.arcmin_per_px_centre()).collect();
    (v.iter().cloned().fold(f64::INFINITY, f64::min), v.iter().cloned().fold(0.0, f64::max))
}

fn range_text(a: f64, b: f64, digits: usize) -> String {
    if (a - b).abs() < 0.5 * 10f64.powi(-(digits as i32)) {
        format!("{:.*}", digits, a)
    } else {
        format!("{:.*} to {:.*}", digits, a, digits, b)
    }
}

fn field_text(w: Option<f64>, h: Option<f64>) -> String {
    match (w, h) {
        (Some(w), Some(h)) => format!("{w:.0} x {h:.0}"),
        _ => "gap at centre".into(),
    }
}

pub fn to_markdown(rows: &[CompareRow], ctx: &CompareContext) -> String {
    let mut s = String::new();
    s.push_str("# Lens set comparison\n\n");
    s.push_str(&format!(
        "Made by skyplan. Sensor: {}. Ideal lenses with no distortion. Frame rate for the readout index: {} per second.\n\n",
        ctx.sensor.describe(),
        fmt_num(ctx.fps)
    ));
    s.push_str("Overlap \"auto\" is 8 degrees for 6 mm lenses and scales with the longest lens in the set (6 for 8 mm, 3 for 16 mm). It is met exactly at the middle of each shared edge; the smallest overlap anywhere along a shared edge (at a corner) is listed too.\n\n");
    s.push_str("## Sky covered and sharpness\n\n");
    s.push_str("| Set | Overlap (deg) | Field along centre lines (deg) | Field to farthest corners (deg) | Flat-arithmetic estimate (deg) | Smallest overlap at a corner (deg) | Sharpness at image centre (arcmin per pixel) | Sky covered (square degrees) | Share of a hemisphere |\n");
    s.push_str("|---|---|---|---|---|---|---|---|---|\n");
    for r in rows {
        let (a, b) = sharp_range(&r.layout);
        s.push_str(&format!(
            "| {} | {} | {} | {:.0} x {:.0} | {:.0} x {:.0} | {} | {} | {:.0} | {:.0}% |\n",
            r.set.label,
            r.layout.overlap_target.map_or("given".into(), |o| format!("{o:.1}")),
            field_text(r.coverage.centre_width(), r.coverage.centre_height()),
            r.coverage.extent_width(),
            r.coverage.extent_height(),
            r.layout.flat.width_deg,
            r.layout.flat.height_deg,
            r.min_corner_overlap.map_or("-".into(), |v| format!("{v:.1}")),
            range_text(a, b, 2),
            sq_deg(r.coverage.solid_angle_sr),
            100.0 * r.coverage.solid_angle_sr / (2.0 * std::f64::consts::PI)
        ));
    }
    s.push_str("\n## Light and readout, per lens\n\n");
    s.push_str(&format!(
        "Starlight is the light from a star gathered by one lens compared with the standard GMN lens ({} mm at f/{}, opening {:.2} mm): the ratio of the opening areas. The readout index is vertical field (degrees) x frames per second / 60; Kukic et al. (2018) found row-by-row readout must be corrected below 19, 49 and 99 to keep meteor speeds within 5, 2 and 1 percent.\n\n",
        fmt_num(GMN_STANDARD_LENS.focal_mm),
        fmt_num(GMN_STANDARD_LENS.f_number.unwrap_or(0.95)),
        GMN_STANDARD_LENS.aperture_mm().unwrap_or(0.0)
    ));
    s.push_str("| Lens | One camera sees (deg) | Sharpness centre / average / corner (arcmin per pixel) | Opening (mm) | Starlight vs GMN lens | Readout index | Readout correction |\n");
    s.push_str("|---|---|---|---|---|---|---|\n");
    let mut seen: Vec<Lens> = Vec::new();
    for r in rows {
        for l in unique_lenses(&r.layout) {
            if seen.contains(&l) {
                continue;
            }
            seen.push(l);
            let o = Optics { sensor: ctx.sensor.clone(), lens: l };
            let idx = o.readout_index(ctx.fps);
            let (rad, _) = o.arcmin_per_px_corner();
            s.push_str(&format!(
                "| {} | {:.1} x {:.1} (diagonal {:.1}) | {:.2} / {:.2} / {:.2} | {} | {} | {:.1} | {} |\n",
                l.label(),
                o.fov_h_deg(),
                o.fov_v_deg(),
                o.fov_d_deg(),
                o.arcmin_per_px_centre(),
                o.arcmin_per_px_mean(),
                rad,
                l.aperture_mm().map_or("not given".into(), |a| format!("{a:.2}")),
                l.starlight_vs_gmn().map_or("-".into(), |v| format!("{v:.2}x")),
                idx,
                readout_note(idx)
            ));
        }
    }
    s.push_str(&format!(
        "\n## Patch of atmosphere watched at {} km height\n\nCentre line {} degrees above the horizon; sky below {} degrees is left out. On a spherical Earth these figures do not depend on the compass direction. Distances are along the ground from the site to the point below.\n\n",
        fmt_num(ctx.height_km),
        fmt_num(ctx.el_deg),
        fmt_num(ctx.min_elev_deg)
    ));
    s.push_str("| Set | Lowest to highest elevation seen (deg) | Near (km) | Far (km) | Width across (km) | Area (km^2) | Sky above the cut (square degrees) |\n");
    s.push_str("|---|---|---|---|---|---|---|\n");
    for r in rows {
        let p = &r.patch;
        s.push_str(&format!(
            "| {} | {:.0} to {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} |\n",
            r.set.label,
            p.lowest_elev_deg,
            p.highest_elev_deg,
            p.near_km,
            p.far_km,
            p.width_km,
            p.area_km2,
            sq_deg(r.sky_above_min_sr)
        ));
    }
    s.push_str("\n## Notes\n\n");
    s.push_str("- Ideal (distortion-free) lenses. Cheap lenses are often a little wider than this. The fast Sunex lenses on the shopping list are strongly distorted and see far more (about 120 degrees across), so these numbers do not apply to them.\n");
    s.push_str("- f-numbers: 6 mm at f/1.7 matches the Commonlands CIL059 on the shopping list. 8 mm and 16 mm at f/1.6 are assumptions; no lens has been chosen. Starlight figures scale with the square of the opening, so check them against the lens actually bought.\n");
    s.push_str("- A four-camera row of 6 mm lenses is left out: it would span about 237 degrees, wrapping round behind the unit. Rows wider than 180 degrees are marked below.\n");
    for r in rows {
        if r.coverage.extent_width() > 180.0 {
            s.push_str(&format!("- {}: spans {:.0} degrees side to side, more than half way round; the end cameras look out to the sides and partly behind the unit.\n", r.set.label, r.coverage.extent_width()));
        }
        if r.coverage.holes > 0 || r.coverage.centre_line.is_none() {
            s.push_str(&format!("- {}: there is an uncovered gap between cameras.\n", r.set.label));
        }
    }
    s.push_str("- Nothing here is a meteor count. The tool does not model meteor rates.\n");
    s
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn to_csv(rows: &[CompareRow], ctx: &CompareContext) -> String {
    let mut s = String::from(
        "set,lenses,arrangement,overlap_deg,field_centre_w_deg,field_centre_h_deg,field_extent_w_deg,field_extent_h_deg,flat_w_deg,flat_h_deg,min_corner_overlap_deg,sharp_centre_min_arcmin_px,sharp_centre_max_arcmin_px,sky_sq_deg,sky_sr,hemisphere_pct,apertures_mm,starlight_vs_gmn,readout_index_min,readout_index_max,elev_deg,height_km,min_elev_deg,lowest_elev_deg,highest_elev_deg,near_km,far_km,width_km,area_km2,sky_above_cut_sq_deg\n",
    );
    for r in rows {
        let (a, b) = sharp_range(&r.layout);
        let lenses = unique_lenses(&r.layout);
        let aps: Vec<String> = lenses.iter().map(|l| l.aperture_mm().map_or("".into(), |v| format!("{v:.2}"))).collect();
        let star: Vec<String> = lenses.iter().map(|l| l.starlight_vs_gmn().map_or("".into(), |v| format!("{v:.3}"))).collect();
        let idx: Vec<f64> = r.layout.cameras.iter().map(|c| c.optics.readout_index(ctx.fps)).collect();
        let opt = |v: Option<f64>| v.map_or(String::new(), |x| format!("{x:.2}"));
        let fields = vec![
            csv_field(&r.set.label),
            csv_field(&r.layout.lens_summary()),
            r.layout.arrangement.short(),
            opt(r.layout.overlap_target),
            opt(r.coverage.centre_width()),
            opt(r.coverage.centre_height()),
            format!("{:.2}", r.coverage.extent_width()),
            format!("{:.2}", r.coverage.extent_height()),
            format!("{:.2}", r.layout.flat.width_deg),
            format!("{:.2}", r.layout.flat.height_deg),
            opt(r.min_corner_overlap),
            format!("{a:.3}"),
            format!("{b:.3}"),
            format!("{:.1}", sq_deg(r.coverage.solid_angle_sr)),
            format!("{:.4}", r.coverage.solid_angle_sr),
            format!("{:.1}", 100.0 * r.coverage.solid_angle_sr / (2.0 * std::f64::consts::PI)),
            csv_field(&aps.join(" ")),
            csv_field(&star.join(" ")),
            format!("{:.2}", idx.iter().cloned().fold(f64::INFINITY, f64::min)),
            format!("{:.2}", idx.iter().cloned().fold(0.0, f64::max)),
            fmt_num(ctx.el_deg),
            fmt_num(ctx.height_km),
            fmt_num(ctx.min_elev_deg),
            format!("{:.1}", r.patch.lowest_elev_deg),
            format!("{:.1}", r.patch.highest_elev_deg),
            format!("{:.1}", r.patch.near_km),
            format!("{:.1}", r.patch.far_km),
            format!("{:.1}", r.patch.width_km),
            format!("{:.0}", r.patch.area_km2),
            format!("{:.1}", sq_deg(r.sky_above_min_sr)),
        ];
        s.push_str(&fields.join(","));
        s.push('\n');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> CompareContext {
        CompareContext { sensor: Sensor::imx678(), fps: 25.0, site: Site::new(39.95, -75.16).unwrap(), el_deg: 40.0, height_km: 100.0, min_elev_deg: 15.0 }
    }

    #[test]
    fn default_sets_run_and_tables_are_consistent() {
        let c = ctx();
        let rows = run(&default_sets(), &c).unwrap();
        assert_eq!(rows.len(), 9);
        // The decided 8.5 mm set sees a little less than 8 mm, at the same overlap.
        assert!(rows[0].coverage.solid_angle_sr < rows[1].coverage.solid_angle_sr);
        // Longer lenses: sharper, less sky.
        let a6 = &rows[2];
        let a8 = &rows[3];
        let a16 = &rows[5];
        assert!(a6.coverage.solid_angle_sr > a8.coverage.solid_angle_sr && a8.coverage.solid_angle_sr > a16.coverage.solid_angle_sr);
        assert!(sharp_range(&a16.layout).0 < sharp_range(&a6.layout).0);
        let md = to_markdown(&rows, &c);
        for r in &rows {
            assert!(md.contains(&r.set.label));
        }
        let csv = to_csv(&rows, &c);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 10);
        let ncols = lines[0].split(',').count();
        // Quoted fields may contain commas; count only unquoted ones.
        for l in &lines[1..] {
            let mut n = 1;
            let mut q = false;
            for ch in l.chars() {
                match ch {
                    '"' => q = !q,
                    ',' if !q => n += 1,
                    _ => {}
                }
            }
            assert_eq!(n, ncols, "{l}");
        }
    }

    #[test]
    fn parse_set_errors() {
        assert!(parse_set("x=4x8/1.6@block@3").is_ok());
        assert!(parse_set("4x8/1.6@block").is_err());
        assert!(parse_set("x=4x8/1.6").is_err());
        assert!(parse_set("x=4x8/1.6@blob").is_err());
        assert!(parse_set("x=4x8/1.6@block@3@4").is_err());
        assert!(parse_set("=4x8/1.6@block").is_err());
    }
}
