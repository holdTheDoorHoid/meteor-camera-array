//! Plain-language text output for each command.

use crate::earth::alt_az;
use crate::footprint::UnitFootprint;
use crate::geom::V3;
use crate::layout::{coverage, Layout};
use crate::optics::{fmt_num, readout_note};
use crate::overlap::{PointingResult, StationIndex};
use crate::sun;

fn sq_deg(sr: f64) -> f64 {
    sr * (180.0 / std::f64::consts::PI).powi(2)
}

pub const LENS_NOTE: &str = "Lenses are treated as ideal (no distortion). Cheap lenses often come out a little wider than this. The fast Sunex lenses on the shopping list (DSL350A, DSL457N) are strongly distorted and squeeze about 120 degrees onto the sensor, so their real fields are much wider than these figures and four of them would overlap far more.";

pub fn layout_text(layout: &Layout, fps: f64) -> String {
    let cov = coverage(layout);
    let mut s = String::new();
    s.push_str("# Camera layout\n\n");
    s.push_str(&format!("- Sensor: {}\n", layout.sensor.describe()));
    s.push_str(&format!("- Lens set: {}\n", layout.lens_summary()));
    s.push_str(&format!("- Arrangement: {}\n", layout.arrangement.describe()));
    match layout.overlap_target {
        Some(o) => s.push_str(&format!("- Overlap between neighbours: {o:.2} degrees, met exactly at the middle of each shared edge\n")),
        None => s.push_str("- Offsets given directly; overlaps below are the result\n"),
    }
    s.push_str("- Offsets are applied like a pan-and-tilt head: turn right by the first number, then tilt up by the second. Negative means left or down. Looking out from behind: C1 upper left, C2 upper right, C3 lower left, C4 lower right.\n\n");
    s.push_str("## Each camera\n\n");
    s.push_str("| Camera | Lens | Turn right (deg) | Tilt up (deg) | Flat-arithmetic offsets (deg) | Field across x up (diagonal), deg | Sharpness, arcmin per pixel: centre / average / corner | Opening (mm) | Starlight vs GMN lens | Readout index |\n");
    s.push_str("|---|---|---|---|---|---|---|---|---|---|\n");
    for (i, c) in layout.cameras.iter().enumerate() {
        let o = &c.optics;
        let (rad, _) = o.arcmin_per_px_corner();
        let flat = layout.flat.offsets.get(i).map_or("-".into(), |(a, b)| format!("{a:.1}, {b:.1}"));
        s.push_str(&format!(
            "| {} | {} | {:.2} | {:.2} | {} | {:.1} x {:.1} ({:.1}) | {:.2} / {:.2} / {:.2} | {} | {} | {:.1} ({}) |\n",
            c.name,
            o.lens.label(),
            c.yaw_deg,
            c.pitch_deg,
            flat,
            o.fov_h_deg(),
            o.fov_v_deg(),
            o.fov_d_deg(),
            o.arcmin_per_px_centre(),
            o.arcmin_per_px_mean(),
            rad,
            o.lens.aperture_mm().map_or("f-number not given".into(), |a| format!("{a:.2}")),
            o.lens.starlight_vs_gmn().map_or("-".into(), |v| format!("{v:.2}x")),
            o.readout_index(fps),
            readout_note(o.readout_index(fps))
        ));
    }
    s.push_str(&format!(
        "\nSharpness \"corner\" is along the line to the image centre; a distortion-free lens packs more pixels per degree towards the corners. Starlight is the light from a star gathered by the lens compared with the standard GMN lens (4 mm at f/0.95), by opening area. Readout index = vertical field x {} frames per second / 60; Kukic et al. (2018) give 19, 49 and 99 as the points below which row-by-row readout must be corrected for 5, 2 and 1 percent speed accuracy.\n\n",
        fmt_num(fps)
    ));
    let ovs = layout.overlaps();
    if !ovs.is_empty() {
        s.push_str("## Overlap between neighbours\n\n");
        s.push_str("| Pair | Angle between centre lines (deg) | Overlap at the middle of the shared edge (deg) | At the two ends of the shared edge (deg) | Note |\n");
        s.push_str("|---|---|---|---|---|\n");
        let mut any_less = false;
        for p in &ovs {
            let note = if p.min_end() < 0.0 {
                "GAP at a corner: sky not covered there".to_string()
            } else if p.centre_deg < 0.0 {
                "GAP: the views do not meet".to_string()
            } else if p.less_at_corners() {
                any_less = true;
                format!("less at the corners than at the middle (by {:.2})", p.centre_deg - p.min_end())
            } else {
                "even along the edge".to_string()
            };
            s.push_str(&format!(
                "| {}-{} | {:.2} | {:.2} | {:.2} and {:.2} | {} |\n",
                layout.cameras[p.a].name, layout.cameras[p.b].name, p.sep_deg, p.centre_deg, p.ends_deg[0], p.ends_deg[1], note
            ));
        }
        if any_less {
            s.push_str("\nWhy the overlap is less at the corners: the facing edges of two views are great circles that converge, like lines of longitude, so the shared strip narrows towards its ends. For side-by-side cameras that are also tilted up or down, the strip is a wedge: turning a camera and then tilting it leans its upright edges (the keystone effect of a pan-and-tilt mount), so the shared strip is wider at its outer end and narrower towards the unit's centre line. Rolling each camera slightly about its own centre line would even this out; this tool does not apply any roll.\n");
        }
        s.push('\n');
    }
    s.push_str("## The whole unit\n\n");
    match cov.centre_line {
        Some(c) => s.push_str(&format!(
            "- Along the unit's centre lines: {:.1} degrees across ({:.1} left, {:.1} right) by {:.1} degrees up and down ({:.1} up, {:.1} down)\n",
            c[0] + c[1],
            c[0],
            c[1],
            c[2] + c[3],
            c[2],
            c[3]
        )),
        None => s.push_str("- The unit's centre line itself is NOT covered by any camera (a gap in the middle)\n"),
    }
    s.push_str(&format!(
        "- Out to the farthest corners: {:.1} degrees across (turn {:.1} to {:.1}) by {:.1} degrees up and down (tilt {:.1} to {:.1})\n",
        cov.extent_width(),
        cov.extent[0],
        cov.extent[1],
        cov.extent_height(),
        cov.extent[2],
        cov.extent[3]
    ));
    s.push_str(&format!(
        "- Flat-arithmetic estimate (angles simply added): {:.1} x {:.1} degrees\n",
        layout.flat.width_deg, layout.flat.height_deg
    ));
    if let (Some(w), Some(h)) = (cov.centre_width(), cov.centre_height()) {
        s.push_str(&format!(
            "- Difference, proper spherical minus flat: {:+.1} across and {:+.1} up-down along the centre lines; {:+.1} and {:+.1} to the farthest corners\n",
            w - layout.flat.width_deg,
            h - layout.flat.height_deg,
            cov.extent_width() - layout.flat.width_deg,
            cov.extent_height() - layout.flat.height_deg
        ));
    }
    s.push_str(&format!(
        "- Sky covered: {:.3} steradians = {:.0} square degrees = {:.1}% of the whole sky = {:.1}% of a hemisphere (overlaps counted once)\n",
        cov.solid_angle_sr,
        sq_deg(cov.solid_angle_sr),
        100.0 * cov.solid_angle_sr / (4.0 * std::f64::consts::PI),
        100.0 * cov.solid_angle_sr / (2.0 * std::f64::consts::PI)
    ));
    if !cov.outline_ok {
        s.push_str("- (Could not trace the combined outline, so gaps between cameras were not checked.)\n");
    } else if cov.holes > 0 {
        s.push_str(&format!("- WARNING: {} uncovered gap(s) inside the combined view, {:.1} square degrees in total\n", cov.holes, sq_deg(cov.hole_sr)));
    } else {
        s.push_str("- No uncovered gaps inside the combined view\n");
    }
    s.push_str("\n## Why the spherical numbers differ from flat arithmetic\n\n");
    s.push_str("Flat arithmetic adds angles as if the sky were a flat sheet. On the sky, three things change. (1) Cameras tilted up or down sit closer together side to side than their turn angles suggest, so to keep the chosen overlap the turns must be larger than flat arithmetic says. (2) The top and bottom edges of each camera's view bow towards the view's own centre line at their ends, so a block is shorter along its vertical centre line than its tilts suggest. (3) The outer corners of tilted views reach further out than the edge centres, so the block is wider at its corners. Cameras in one column share the same left-right axis here, so the tilts between rows are exactly the flat values; their shared strip still narrows towards its ends, because the two facing edges are great circles that meet on that axis.\n\n");
    s.push_str(&format!("## Lens note\n\n{LENS_NOTE}\n"));
    s
}

pub fn footprint_text(fps: &[UnitFootprint], layout: &Layout) -> String {
    let mut s = String::new();
    s.push_str("# Footprint on the meteor layer\n\n");
    if let Some(f) = fps.first() {
        s.push_str(&format!(
            "- Site: latitude {}, longitude {} (ground level, spherical Earth)\n- Centre line: azimuth {} degrees, elevation {} degrees\n- Lens set: {} in a {}\n- Sky below {} degrees elevation is left out\n\n",
            fmt_num(f.scene.site.lat_deg),
            fmt_num(f.scene.site.lon_deg),
            fmt_num(f.scene.pointing.az_deg),
            fmt_num(f.scene.pointing.el_deg),
            layout.lens_summary(),
            layout.arrangement.describe(),
            fmt_num(f.scene.min_elev_deg)
        ));
    }
    for f in fps {
        s.push_str(&format!("## At {} km height\n\n", fmt_num(f.scene.height_km)));
        s.push_str("| View | Centre direction (azimuth, elevation) | Elevations seen (deg) | Near (km) | Far (km) | Width across (km) | Area (km^2) |\n");
        s.push_str("|---|---|---|---|---|---|---|\n");
        for (i, c) in f.cameras.iter().enumerate() {
            let axis = f.scene.pointing.unit_to_enu(layout.cameras[i].axis());
            let (alt, az) = alt_az(axis);
            if c.ring.is_empty() {
                s.push_str(&format!("| {} | {az:.1}, {alt:.1} | entirely below {} deg | - | - | - | 0 |\n", c.name, fmt_num(f.scene.min_elev_deg)));
                continue;
            }
            s.push_str(&format!(
                "| {} | {:.1}, {:.1} | {:.1} to {:.1} | {:.0} | {:.0} | {:.0} | {:.0} |\n",
                c.name, az, alt, c.stats.lowest_elev_deg, c.stats.highest_elev_deg, c.stats.near_km, c.stats.far_km, c.stats.width_km, c.stats.area_km2
            ));
        }
        let u = &f.union;
        let b = f.scene.pointing.unit_to_enu(V3::new(0.0, 1.0, 0.0));
        let (alt, az) = alt_az(b);
        s.push_str(&format!(
            "| whole unit | {:.1}, {:.1} | {:.1} to {:.1} | {:.0} | {:.0} | {:.0} | {:.0} |\n\n",
            az, alt, u.lowest_elev_deg, u.highest_elev_deg, u.near_km, u.far_km, u.width_km, u.area_km2
        ));
        if !f.outline_ok {
            s.push_str("The outline of the whole unit could not be traced (cameras share an edge exactly?); the files hold the separate camera outlines only. The whole-unit area above is still exact.\n\n");
        } else if f.outline.iter().any(|l| l.1) {
            s.push_str("WARNING: there is an uncovered gap inside the unit's view; it is written as a hole in the outline.\n\n");
        }
    }
    s.push_str("Width is measured across the line of sight. Areas are on the shell itself (a little larger than the ground below it). Outlines are lines joined between points 0.2 degrees apart in the sky.\n");
    s
}

pub fn overlap_text(
    idx: &StationIndex,
    skipped: &[(String, String)],
    heights_note: Option<String>,
    single: Option<&PointingResult>,
    scan: &[PointingResult],
    top: usize,
    min_km2: f64,
) -> String {
    let mut s = String::new();
    s.push_str("# Overlap with other stations\n\n");
    s.push_str(&format!(
        "- Stations read: {} (files skipped: {}). {} station(s) have no part within reach of this site.\n",
        idx.names.len(),
        skipped.len(),
        idx.off_map
    ));
    s.push_str(&format!(
        "- Shell height {} km; map cells {} km square. A station counts as overlapping when it shares at least {} km^2.\n",
        fmt_num(idx.height_km),
        fmt_num(idx.grid.cell),
        fmt_num(min_km2)
    ));
    s.push_str("- **The field-of-view files do not say which stations are still active, and they do not contain station positions.** A shared area here means only that the published outline overlaps ours.\n");
    if let Some(n) = heights_note {
        s.push_str(&format!("- {n}\n"));
    }
    for (f, why) in skipped.iter().take(20) {
        s.push_str(&format!("- Skipped {f}: {why}\n"));
    }
    if skipped.len() > 20 {
        s.push_str(&format!("- ... and {} more skipped files\n", skipped.len() - 20));
    }
    s.push('\n');
    if let Some(r) = single {
        s.push_str(&format!(
            "## Pointing azimuth {} deg, elevation {} deg\n\n",
            fmt_num(r.pointing.az_deg),
            fmt_num(r.pointing.el_deg)
        ));
        s.push_str(&format!(
            "Our view: {:.0} km^2. Also watched by at least one other station: {:.0} km^2 ({:.0}%). By two or more: {:.0} km^2. Stations sharing at least {} km^2: {}.\n\n",
            r.our_km2,
            r.seen_any_km2,
            100.0 * r.shared_fraction(),
            r.seen_two_km2,
            fmt_num(min_km2),
            r.stations_over(min_km2)
        ));
        if !r.per_station.is_empty() {
            s.push_str("| Station | File | Shared area (km^2) | Share of our view | Share of theirs |\n|---|---|---|---|---|\n");
            for &(i, a) in r.per_station.iter().take(40) {
                let theirs = if idx.areas_km2[i] > 0.0 { format!("{:.0}%", 100.0 * a / idx.areas_km2[i]) } else { "-".into() };
                s.push_str(&format!(
                    "| {} | {} | {:.0} | {:.0}% | {} |\n",
                    idx.names[i],
                    idx.files[i],
                    a,
                    100.0 * a / r.our_km2.max(1e-9),
                    theirs
                ));
            }
            if r.per_station.len() > 40 {
                s.push_str(&format!("\n... and {} more stations with smaller overlaps\n", r.per_station.len() - 40));
            }
            s.push('\n');
        }
    }
    if !scan.is_empty() {
        s.push_str("## Best pointing directions\n\n");
        s.push_str("Ranked by the area of our view also watched by other stations (what matters for working out meteor paths from two or more sites), then by the number of stations. Areas are compared in steps of 0.5% of the largest view: smaller differences are within the counting resolution, so treat such pointings as equally good. A larger view at a low elevation is far away, where meteors look fainter; the ranking does not weigh that.\n\n");
        s.push_str("| Rank | Azimuth (deg) | Elevation (deg) | Our view (km^2) | Shared with 1+ stations (km^2) | Share | Shared with 2+ (km^2) | Stations sharing |\n|---|---|---|---|---|---|---|---|\n");
        for (k, r) in scan.iter().take(top).enumerate() {
            s.push_str(&format!(
                "| {} | {} | {} | {:.0} | {:.0} | {:.0}% | {:.0} | {} |\n",
                k + 1,
                fmt_num(r.pointing.az_deg),
                fmt_num(r.pointing.el_deg),
                r.our_km2,
                r.seen_any_km2,
                100.0 * r.shared_fraction(),
                r.seen_two_km2,
                r.stations_over(min_km2)
            ));
        }
        // Best for each elevation.
        let mut els: Vec<f64> = scan.iter().map(|r| r.pointing.el_deg).collect();
        els.sort_by(|a, b| a.total_cmp(b));
        els.dedup();
        s.push_str("\nBest azimuth at each elevation:\n\n");
        for el in els {
            if let Some(r) = scan.iter().find(|r| r.pointing.el_deg == el) {
                let worst = scan.iter().filter(|q| q.pointing.el_deg == el).last();
                let biggest = scan.iter().filter(|q| q.pointing.el_deg == el).map(|q| q.our_km2).fold(0.0, f64::max);
                let spread = scan.iter().filter(|q| q.pointing.el_deg == el).map(|q| q.seen_any_km2).fold(0.0, f64::max)
                    - scan.iter().filter(|q| q.pointing.el_deg == el).map(|q| q.seen_any_km2).fold(f64::INFINITY, f64::min);
                if spread <= 0.01 * biggest {
                    s.push_str(&format!(
                        "- Elevation {}: every azimuth about equal ({:.0} to {:.0} km^2 shared with at least one station)\n",
                        fmt_num(el),
                        r.seen_any_km2.min(worst.map_or(r.seen_any_km2, |w| w.seen_any_km2)),
                        r.seen_any_km2.max(worst.map_or(r.seen_any_km2, |w| w.seen_any_km2))
                    ));
                    continue;
                }
                s.push_str(&format!(
                    "- Elevation {}: azimuth {} ({:.0} km^2 shared, {} stations); worst is azimuth {} ({:.0} km^2)\n",
                    fmt_num(el),
                    fmt_num(r.pointing.az_deg),
                    r.seen_any_km2,
                    r.stations_over(min_km2),
                    worst.map_or("-".into(), |w| fmt_num(w.pointing.az_deg)),
                    worst.map_or(0.0, |w| w.seen_any_km2)
                ));
            }
        }
        s.push('\n');
    }
    s
}

pub fn sun_text(layout: &Layout, views: &[crate::sphere::ConvexPoly], lat_deg: f64, margin_deg: f64) -> String {
    let mut s = String::new();
    s.push_str("## When the Sun is in a camera's view\n\n");
    if let Some(((r0, r1), (s0, s1))) = sun::rise_set_ranges(lat_deg) {
        s.push_str(&format!(
            "At latitude {}, the Sun rises between azimuth {:.0} (December) and {:.0} (June) and sets between {:.0} (June) and {:.0} (December).\n\n",
            fmt_num(lat_deg),
            r0,
            r1,
            s0,
            s1
        ));
    }
    let runs = sun::sun_in_views(lat_deg, views, margin_deg);
    for (c, r) in layout.cameras.iter().zip(runs.iter()) {
        s.push_str(&format!("- {}: {}\n", c.name, sun::describe_runs(r)));
    }
    s.push_str(&format!(
        "\nSolar time: 12:00 is when the Sun is due south. Clock time differs by up to about 20 minutes, plus an hour when daylight-saving time is in force. Simple solar model, good to about a degree. {}This is daytime, so it matters for sun damage to sensors (no flap on the first unit), not for observing.\n",
        if margin_deg > 0.0 { format!("Views widened by {} degrees. ", fmt_num(margin_deg)) } else { String::new() }
    ));
    s
}
