//! Where the cameras' views meet the meteor layer: outlines on a shell at a
//! chosen height (100 km by default), as latitude-longitude polygons.

use crate::earth::{alt_az, ground_distance_km, lat_lon, shell_point, EqualArea, Pointing, Site, R_EARTH_KM};
use crate::geom::{densify_ring, V3, DEG};
use crate::layout::Layout;
use crate::sphere::{signed_area, trace_union, union_measure, ConvexPoly};
use crate::Result;

/// Sky step used when turning a view outline into a ground outline.
pub const SKY_STEP: f64 = 0.2 * DEG;

#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub site: Site,
    pub pointing: Pointing,
    pub height_km: f64,
    /// Sky below this elevation is left out.
    pub min_elev_deg: f64,
}

impl Scene {
    pub fn new(site: Site, pointing: Pointing, height_km: f64, min_elev_deg: f64) -> Result<Scene> {
        if !(height_km.is_finite() && (10.0..=1000.0).contains(&height_km)) {
            return Err("shell height must be between 10 and 1000 km".into());
        }
        if !(min_elev_deg.is_finite() && (0.0..=80.0).contains(&min_elev_deg)) {
            return Err("lowest elevation (--min-elev) must be between 0 and 80 degrees".into());
        }
        Ok(Scene { site, pointing, height_km, min_elev_deg })
    }
    pub fn shell_radius(&self) -> f64 {
        R_EARTH_KM + self.height_km
    }
}

/// Half-spaces (east-north-up) whose intersection is the sky above
/// `min_elev_deg`. Zero gives the horizon exactly; above zero the small circle
/// is replaced by 720 great circles touching it (error well under 0.001 deg).
pub fn cap_normals(min_elev_deg: f64) -> Vec<V3> {
    if min_elev_deg <= 0.0 {
        return vec![V3::new(0.0, 0.0, 1.0)];
    }
    let (se, ce) = (min_elev_deg * DEG).sin_cos();
    (0..720)
        .map(|k| {
            let a = k as f64 * 0.5 * DEG;
            V3::new(-se * a.sin(), -se * a.cos(), ce)
        })
        .collect()
}

/// One camera's view in east-north-up, cut at the lowest elevation.
pub fn camera_sky_poly(layout: &Layout, idx: usize, scene: &Scene) -> ConvexPoly {
    let p = layout.cameras[idx].poly().map(|v| scene.pointing.unit_to_enu(v));
    p.clip(&cap_normals(scene.min_elev_deg))
}

/// Ground figures for one outline on the shell.
#[derive(Clone, Debug, Default)]
pub struct PatchStats {
    pub area_km2: f64,
    pub near_km: f64,
    pub far_km: f64,
    /// Extent across the line of sight (perpendicular to the boresight azimuth).
    pub width_km: f64,
    pub lowest_elev_deg: f64,
    pub highest_elev_deg: f64,
}

#[derive(Clone, Debug)]
pub struct CameraFootprint {
    pub name: String,
    pub sky: ConvexPoly,
    /// Outline on the shell as Earth-centred unit vectors.
    pub ring: Vec<V3>,
    pub stats: PatchStats,
}

#[derive(Clone, Debug)]
pub struct UnitFootprint {
    pub scene: Scene,
    pub cameras: Vec<CameraFootprint>,
    pub union: PatchStats,
    /// Solid angle of sky covered above the lowest elevation, steradians.
    pub sky_sr: f64,
    /// Outline of the whole unit: (ring, is_hole). Empty if not traced.
    pub outline: Vec<(Vec<V3>, bool)>,
    pub outline_ok: bool,
}

/// Map a sky outline onto the shell.
pub fn sky_to_shell(poly: &ConvexPoly, scene: &Scene) -> Vec<V3> {
    densify_ring(&poly.verts, SKY_STEP).into_iter().map(|d| shell_point(&scene.site, d, scene.height_km).unit()).collect()
}

fn ring_stats(scene: &Scene, sky_rings: &[&ConvexPoly], shell_rings: &[Vec<V3>]) -> PatchStats {
    let site = &scene.site;
    let rs = scene.shell_radius();
    let map = EqualArea::new(site, rs);
    let (sa, ca) = (scene.pointing.az_deg * DEG).sin_cos();
    let zenith = V3::new(0.0, 0.0, 1.0);
    let zenith_inside = sky_rings.iter().any(|p| p.contains(zenith, 1e-12));
    let mut st = PatchStats { near_km: f64::INFINITY, far_km: 0.0, lowest_elev_deg: 90.0, highest_elev_deg: -90.0, ..Default::default() };
    let (mut xmin, mut xmax) = (f64::INFINITY, f64::NEG_INFINITY);
    for ring in shell_rings {
        for &q in ring {
            let g = ground_distance_km(site, q);
            st.near_km = st.near_km.min(g);
            st.far_km = st.far_km.max(g);
            if let Some((x, y)) = map.project(q) {
                let across = x * ca - y * sa;
                xmin = xmin.min(across);
                xmax = xmax.max(across);
            }
        }
    }
    for p in sky_rings {
        for d in densify_ring(&p.verts, SKY_STEP) {
            let (alt, _) = alt_az(d);
            st.lowest_elev_deg = st.lowest_elev_deg.min(alt);
            st.highest_elev_deg = st.highest_elev_deg.max(alt);
        }
    }
    if zenith_inside {
        st.near_km = 0.0;
        st.highest_elev_deg = 90.0;
    }
    st.width_km = if xmax > xmin { xmax - xmin } else { 0.0 };
    if !st.near_km.is_finite() {
        st.near_km = 0.0;
    }
    st.area_km2 = 0.0;
    let _ = rs;
    st
}

/// Area on the shell (km^2) of a sky polygon's footprint.
pub fn shell_area_km2(poly: &ConvexPoly, scene: &Scene) -> f64 {
    if poly.is_empty() {
        return 0.0;
    }
    let ring = sky_to_shell(poly, scene);
    signed_area(&ring).abs() * scene.shell_radius().powi(2)
}

/// Footprints of every camera and of the whole unit.
pub fn compute(layout: &Layout, scene: &Scene, with_outline: bool) -> UnitFootprint {
    let mut cams = Vec::with_capacity(layout.cameras.len());
    for (i, c) in layout.cameras.iter().enumerate() {
        let sky = camera_sky_poly(layout, i, scene);
        let ring = if sky.is_empty() { Vec::new() } else { sky_to_shell(&sky, scene) };
        let mut stats = if sky.is_empty() { PatchStats::default() } else { ring_stats(scene, &[&sky], std::slice::from_ref(&ring)) };
        stats.area_km2 = signed_area(&ring).abs() * scene.shell_radius().powi(2);
        cams.push(CameraFootprint { name: c.name.clone(), sky, ring, stats });
    }
    let skies: Vec<ConvexPoly> = cams.iter().map(|c| c.sky.clone()).collect();
    let nonempty: Vec<&ConvexPoly> = skies.iter().filter(|p| !p.is_empty()).collect();
    let rings: Vec<Vec<V3>> = cams.iter().filter(|c| !c.ring.is_empty()).map(|c| c.ring.clone()).collect();
    let mut union = if nonempty.is_empty() { PatchStats::default() } else { ring_stats(scene, &nonempty, &rings) };
    union.area_km2 = union_measure(&skies, |p| shell_area_km2(p, scene));
    let sky_sr = union_measure(&skies, |p| p.area());
    let (outline, outline_ok) = if with_outline {
        match trace_union(&skies, SKY_STEP) {
            Some(loops) => (
                loops
                    .into_iter()
                    .map(|l| {
                        let ring: Vec<V3> = l.points.iter().map(|&d| shell_point(&scene.site, d, scene.height_km).unit()).collect();
                        (ring, l.is_hole)
                    })
                    .collect(),
                true,
            ),
            None => (Vec::new(), false),
        }
    } else {
        (Vec::new(), false)
    };
    UnitFootprint { scene: *scene, cameras: cams, union, sky_sr, outline, outline_ok }
}

/// Latitude-longitude ring (lat, lon) from shell unit vectors.
pub fn ring_lat_lon(ring: &[V3]) -> Vec<(f64, f64)> {
    ring.iter().map(|&q| lat_lon(q)).collect()
}

fn ensure_orientation(mut pts: Vec<(f64, f64)>, anticlockwise: bool) -> Vec<(f64, f64)> {
    // Shoelace in (lon, lat).
    let n = pts.len();
    let mut a = 0.0;
    for i in 0..n {
        let (la0, lo0) = pts[i];
        let (la1, lo1) = pts[(i + 1) % n];
        a += lo0 * la1 - lo1 * la0;
    }
    if (a > 0.0) != anticlockwise {
        pts.reverse();
    }
    pts
}

fn coords_json(ring: &[(f64, f64)]) -> String {
    let mut s = String::from("[");
    for (i, (lat, lon)) in ring.iter().chain(ring.first()).enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!("[{:.6},{:.6}]", lon, lat));
    }
    s.push(']');
    s
}

/// GeoJSON (RFC 7946) of each camera's outline and the whole unit.
pub fn to_geojson(fp: &UnitFootprint, title: &str) -> String {
    let mut feats = Vec::new();
    let props = |name: &str, st: &PatchStats| {
        format!(
            "{{\"name\":\"{}\",\"height_km\":{},\"area_km2\":{:.0},\"near_km\":{:.1},\"far_km\":{:.1},\"width_km\":{:.1},\"min_elev_deg\":{},\"site_lat\":{},\"site_lon\":{},\"boresight_az\":{},\"boresight_el\":{}}}",
            json_escape(name),
            fp.scene.height_km,
            st.area_km2,
            st.near_km,
            st.far_km,
            st.width_km,
            fp.scene.min_elev_deg,
            fp.scene.site.lat_deg,
            fp.scene.site.lon_deg,
            fp.scene.pointing.az_deg,
            fp.scene.pointing.el_deg
        )
    };
    for c in &fp.cameras {
        if c.ring.len() < 3 {
            continue;
        }
        let ring = ensure_orientation(ring_lat_lon(&c.ring), true);
        feats.push(format!(
            "{{\"type\":\"Feature\",\"properties\":{},\"geometry\":{{\"type\":\"Polygon\",\"coordinates\":[{}]}}}}",
            props(&c.name, &c.stats),
            coords_json(&ring)
        ));
    }
    if fp.outline_ok && !fp.outline.is_empty() {
        let mut polys: Vec<String> = Vec::new();
        let outers: Vec<&(Vec<V3>, bool)> = fp.outline.iter().filter(|l| !l.1).collect();
        let holes: Vec<&(Vec<V3>, bool)> = fp.outline.iter().filter(|l| l.1).collect();
        for (k, o) in outers.iter().enumerate() {
            let mut rings = vec![coords_json(&ensure_orientation(ring_lat_lon(&o.0), true))];
            if k == 0 {
                for h in &holes {
                    rings.push(coords_json(&ensure_orientation(ring_lat_lon(&h.0), false)));
                }
            }
            polys.push(format!("[{}]", rings.join(",")));
        }
        feats.push(format!(
            "{{\"type\":\"Feature\",\"properties\":{},\"geometry\":{{\"type\":\"MultiPolygon\",\"coordinates\":[{}]}}}}",
            props("whole unit", &fp.union),
            polys.join(",")
        ));
    }
    format!(
        "{{\"type\":\"FeatureCollection\",\"name\":\"{}\",\"features\":[\n{}\n]}}\n",
        json_escape(title),
        feats.join(",\n")
    )
}

/// KML of each camera's outline and the whole unit (longitude, latitude,
/// altitude in metres, as in the GMN files).
pub fn to_kml(fp: &UnitFootprint, title: &str) -> String {
    let alt_m = fp.scene.height_km * 1000.0;
    let ring_kml = |ring: &[(f64, f64)]| {
        let mut s = String::new();
        for (lat, lon) in ring.iter().chain(ring.first()) {
            s.push_str(&format!("{:.6},{:.6},{:.0} ", lon, lat, alt_m));
        }
        s
    };
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<kml xmlns=\"http://www.opengis.net/kml/2.2\"><Document>\n");
    out.push_str(&format!("<name>{}</name>\n", xml_escape(title)));
    let placemark = |name: &str, outer: &[(f64, f64)], holes: &[Vec<(f64, f64)>]| {
        let mut s = format!(
            "<Placemark><name>{}</name><Polygon><altitudeMode>absolute</altitudeMode><outerBoundaryIs><LinearRing><coordinates>{}</coordinates></LinearRing></outerBoundaryIs>",
            xml_escape(name),
            ring_kml(outer)
        );
        for h in holes {
            s.push_str(&format!("<innerBoundaryIs><LinearRing><coordinates>{}</coordinates></LinearRing></innerBoundaryIs>", ring_kml(h)));
        }
        s.push_str("</Polygon></Placemark>\n");
        s
    };
    for c in &fp.cameras {
        if c.ring.len() >= 3 {
            out.push_str(&placemark(&c.name, &ensure_orientation(ring_lat_lon(&c.ring), true), &[]));
        }
    }
    if fp.outline_ok {
        let holes: Vec<Vec<(f64, f64)>> = fp.outline.iter().filter(|l| l.1).map(|l| ensure_orientation(ring_lat_lon(&l.0), false)).collect();
        for (k, o) in fp.outline.iter().filter(|l| !l.1).enumerate() {
            let hs: &[Vec<(f64, f64)>] = if k == 0 { &holes } else { &[] };
            out.push_str(&placemark("whole unit", &ensure_orientation(ring_lat_lon(&o.0), true), hs));
        }
    }
    out.push_str("</Document></kml>\n");
    out
}

pub fn json_escape(s: &str) -> String {
    let mut o = String::new();
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

pub fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{build, Arrangement, OverlapChoice};
    use crate::optics::{Lens, Sensor};

    fn scene(az: f64, el: f64, h: f64, min_el: f64) -> Scene {
        Scene::new(Site::new(39.95, -75.16).unwrap(), Pointing::new(az, el).unwrap(), h, min_el).unwrap()
    }

    fn layout(f: f64, arr: Arrangement) -> Layout {
        build(&Sensor::imx678(), &[Lens { focal_mm: f, f_number: Some(1.6) }], &arr, OverlapChoice::Auto).unwrap()
    }

    #[test]
    fn camera_straight_up_sees_a_patch_centred_overhead() {
        let l = layout(16.0, Arrangement::Grid { rows: 1, cols: 1 });
        let fp = compute(&l, &scene(0.0, 90.0, 100.0, 0.0), true);
        let c = &fp.cameras[0];
        assert_eq!(c.stats.near_km, 0.0);
        // Flat-Earth estimate of the patch: (2 h tan(H/2)) x (2 h tan(V/2)).
        let o = &l.cameras[0].optics;
        let flat = 4.0 * 100.0 * 100.0 * o.tan_half_h() * o.tan_half_v();
        assert!((c.stats.area_km2 - flat).abs() / flat < 0.02, "{} vs {}", c.stats.area_km2, flat);
        // Width across: about 2 h tan(H/2) or 2 h tan(V/2) depending on roll.
        assert!(c.stats.width_km > 40.0 && c.stats.width_km < 60.0);
        assert!((fp.union.area_km2 - c.stats.area_km2).abs() < 1e-6 * c.stats.area_km2);
    }

    #[test]
    fn union_area_is_between_largest_camera_and_the_sum() {
        let l = layout(6.0, Arrangement::Grid { rows: 2, cols: 2 });
        let fp = compute(&l, &scene(45.0, 50.0, 100.0, 15.0), true);
        let sum: f64 = fp.cameras.iter().map(|c| c.stats.area_km2).sum();
        let max = fp.cameras.iter().map(|c| c.stats.area_km2).fold(0.0, f64::max);
        assert!(fp.union.area_km2 < sum && fp.union.area_km2 > max);
        // The traced outline encloses the same area.
        assert!(fp.outline_ok);
        let outline: f64 = fp.outline.iter().map(|(r, h)| if *h { -1.0 } else { 1.0 } * signed_area(r).abs()).sum::<f64>()
            * scene(45.0, 50.0, 100.0, 15.0).shell_radius().powi(2);
        assert!((outline - fp.union.area_km2).abs() / fp.union.area_km2 < 0.002, "{outline} vs {}", fp.union.area_km2);
        // Lowest view respected.
        assert!(fp.union.lowest_elev_deg >= 15.0 - 1e-3);
    }

    #[test]
    fn cap_normals_match_elevation() {
        for e in [0.0, 15.0, 30.0] {
            let ns = cap_normals(e);
            let above = crate::earth::enu_from_alt_az(e + 0.01, 33.0);
            let below = crate::earth::enu_from_alt_az(e - 0.01, 33.0);
            assert!(ns.iter().all(|n| n.dot(above) >= 0.0));
            assert!(ns.iter().any(|n| n.dot(below) < 0.0));
        }
    }

    #[test]
    fn outputs_are_well_formed() {
        let l = layout(8.0, Arrangement::Grid { rows: 2, cols: 2 });
        let fp = compute(&l, &scene(200.0, 45.0, 70.0, 15.0), true);
        let g = to_geojson(&fp, "test \"q\"");
        assert!(g.starts_with("{\"type\":\"FeatureCollection\""));
        assert_eq!(g.matches("\"type\":\"Feature\"").count(), 5);
        assert!(g.contains("test \\\"q\\\""));
        let k = to_kml(&fp, "a<b");
        assert!(k.contains("a&lt;b"));
        assert_eq!(k.matches("<Placemark>").count(), 5);
        assert!(k.contains(",70000 "));
    }
}
