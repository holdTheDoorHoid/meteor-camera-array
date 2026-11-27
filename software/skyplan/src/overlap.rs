//! How much of our view other stations also watch, and which way to point.
//!
//! Everything is drawn on an equal-area map of the shell centred on our site
//! and counted on a grid of small square cells (2 km by default). Areas are
//! true areas on the shell at the chosen height.

use crate::earth::{enu_from_alt_az, from_lat_lon, shell_point, EqualArea, Pointing, Site};
use crate::footprint::{camera_sky_poly, sky_to_shell, Scene};
use crate::kml::Station;
use crate::layout::Layout;
use crate::sphere::signed_area;
use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub x0: f64,
    pub y0: f64,
    pub cell: f64,
    pub nx: usize,
    pub ny: usize,
}

impl Grid {
    /// Square grid from -half to +half km in both directions.
    pub fn around(half_km: f64, cell_km: f64) -> Result<Grid> {
        if !(cell_km.is_finite() && cell_km >= 0.1 && cell_km <= 100.0) {
            return Err("grid cell size must be between 0.1 and 100 km".into());
        }
        let n = (2.0 * half_km / cell_km).ceil();
        if !(n.is_finite() && n >= 1.0) || n * n > 25.0e6 {
            return Err(format!("the map would need {n} x {n} cells; use a larger --cell-km"));
        }
        let n = n as usize;
        Ok(Grid { x0: -half_km, y0: -half_km, cell: cell_km, nx: n, ny: n })
    }

    pub fn cell_area(&self) -> f64 {
        self.cell * self.cell
    }

    /// Call `f` with the index of every cell whose centre lies inside the
    /// rings (even-odd rule, so holes work).
    pub fn fill(&self, rings: &[Vec<(f64, f64)>], mut f: impl FnMut(usize)) {
        let mut ymin = f64::INFINITY;
        let mut ymax = f64::NEG_INFINITY;
        for r in rings {
            for &(_, y) in r {
                ymin = ymin.min(y);
                ymax = ymax.max(y);
            }
        }
        if !(ymin.is_finite() && ymax.is_finite()) {
            return;
        }
        let j0 = (((ymin - self.y0) / self.cell - 0.5).floor().max(0.0)) as usize;
        let j1f = ((ymax - self.y0) / self.cell - 0.5).ceil();
        if j1f < 0.0 {
            return;
        }
        let j1 = (j1f as usize).min(self.ny.saturating_sub(1));
        let mut xs: Vec<f64> = Vec::new();
        for j in j0..=j1 {
            if j >= self.ny {
                break;
            }
            let y = self.y0 + (j as f64 + 0.5) * self.cell;
            xs.clear();
            for ring in rings {
                let n = ring.len();
                for k in 0..n {
                    let (xa, ya) = ring[k];
                    let (xb, yb) = ring[(k + 1) % n];
                    if (ya > y) != (yb > y) {
                        xs.push(xa + (y - ya) * (xb - xa) / (yb - ya));
                    }
                }
            }
            xs.sort_by(|a, b| a.total_cmp(b));
            for pair in xs.chunks(2) {
                if pair.len() < 2 {
                    break;
                }
                let i0 = ((pair[0] - self.x0) / self.cell - 0.5).ceil().clamp(0.0, self.nx as f64) as usize;
                let i1 = ((pair[1] - self.x0) / self.cell - 0.5).ceil().clamp(0.0, self.nx as f64) as usize;
                for i in i0..i1 {
                    f(j * self.nx + i);
                }
            }
        }
    }
}

/// Other stations' views drawn on the grid.
pub struct StationIndex {
    pub grid: Grid,
    pub map: EqualArea,
    pub height_km: f64,
    pub names: Vec<String>,
    pub files: Vec<String>,
    /// Each station's own area on the shell (km^2), whole polygon.
    pub areas_km2: Vec<f64>,
    /// For every cell, the stations that see it.
    pub cells: Vec<Vec<u16>>,
    /// Stations with no part on our map.
    pub off_map: usize,
}

/// Build the station map around our site, big enough for any pointing down
/// to the lowest elevation.
pub fn build_index(stations: &[Station], site: &Site, height_km: f64, min_elev_deg: f64, cell_km: f64) -> Result<StationIndex> {
    if stations.len() > u16::MAX as usize {
        return Err("too many stations".into());
    }
    let rs = crate::earth::R_EARTH_KM + height_km;
    let map = EqualArea::new(site, rs);
    let edge = shell_point(site, enu_from_alt_az(min_elev_deg, 0.0), height_km);
    let (ex, ey) = map.project(edge.unit()).ok_or("map projection failed")?;
    let half = ex.hypot(ey) + 3.0 * cell_km;
    let grid = Grid::around(half, cell_km)?;
    let mut cells: Vec<Vec<u16>> = vec![Vec::new(); grid.nx * grid.ny];
    let mut stamp: Vec<u32> = vec![0; grid.nx * grid.ny];
    let mut areas = Vec::with_capacity(stations.len());
    let mut off_map = 0;
    for (si, st) in stations.iter().enumerate() {
        let mut area = 0.0;
        let mut any = false;
        for poly in &st.polygons {
            let to_vecs = |r: &Vec<(f64, f64)>| r.iter().map(|&(lon, lat)| from_lat_lon(lat, lon)).collect::<Vec<_>>();
            area += signed_area(&to_vecs(&poly.outer)).abs();
            for h in &poly.holes {
                area -= signed_area(&to_vecs(h)).abs();
            }
            let mut rings: Vec<Vec<(f64, f64)>> = Vec::new();
            let mut ok = true;
            for r in std::iter::once(&poly.outer).chain(poly.holes.iter()) {
                let mut pr = Vec::with_capacity(r.len());
                for &(lon, lat) in r {
                    match map.project_ll(lat, lon) {
                        Some(p) => pr.push(p),
                        None => ok = false,
                    }
                }
                rings.push(pr);
            }
            if !ok {
                continue;
            }
            let tag = si as u32 + 1;
            grid.fill(&rings, |c| {
                if stamp[c] != tag {
                    stamp[c] = tag;
                    cells[c].push(si as u16);
                    any = true;
                }
            });
        }
        if !any {
            off_map += 1;
        }
        areas.push(area.max(0.0) * rs * rs);
    }
    Ok(StationIndex {
        grid,
        map,
        height_km,
        names: stations.iter().map(|s| s.name.clone()).collect(),
        files: stations.iter().map(|s| s.file.clone()).collect(),
        areas_km2: areas,
        cells,
        off_map,
    })
}

#[derive(Clone, Debug)]
pub struct PointingResult {
    pub pointing: Pointing,
    /// Our view's area on the shell, counted on the grid.
    pub our_km2: f64,
    /// Part of our view that at least one other station also watches.
    pub seen_any_km2: f64,
    /// Part watched by at least two other stations.
    pub seen_two_km2: f64,
    /// (station index, shared area km^2), largest first.
    pub per_station: Vec<(usize, f64)>,
}

impl PointingResult {
    pub fn stations_over(&self, min_km2: f64) -> usize {
        self.per_station.iter().filter(|(_, a)| *a >= min_km2).count()
    }
    pub fn shared_fraction(&self) -> f64 {
        if self.our_km2 > 0.0 {
            self.seen_any_km2 / self.our_km2
        } else {
            0.0
        }
    }
}

/// Our view's cells for one pointing.
pub fn our_cells(layout: &Layout, idx: &StationIndex, scene: &Scene) -> Vec<usize> {
    let mut mark = vec![false; idx.grid.nx * idx.grid.ny];
    let mut out = Vec::new();
    for i in 0..layout.cameras.len() {
        let sky = camera_sky_poly(layout, i, scene);
        if sky.is_empty() {
            continue;
        }
        let ring: Vec<(f64, f64)> = sky_to_shell(&sky, scene).into_iter().filter_map(|q| idx.map.project(q)).collect();
        if ring.len() < 3 {
            continue;
        }
        idx.grid.fill(&[ring], |c| {
            if !mark[c] {
                mark[c] = true;
                out.push(c);
            }
        });
    }
    out
}

pub fn evaluate(layout: &Layout, idx: &StationIndex, scene: &Scene) -> PointingResult {
    let cells = our_cells(layout, idx, scene);
    let ca = idx.grid.cell_area();
    let mut per = vec![0usize; idx.names.len()];
    let (mut any, mut two) = (0usize, 0usize);
    for &c in &cells {
        let l = &idx.cells[c];
        if !l.is_empty() {
            any += 1;
        }
        if l.len() >= 2 {
            two += 1;
        }
        for &s in l {
            per[s as usize] += 1;
        }
    }
    let mut per_station: Vec<(usize, f64)> = per.iter().enumerate().filter(|(_, &n)| n > 0).map(|(i, &n)| (i, n as f64 * ca)).collect();
    per_station.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    PointingResult {
        pointing: scene.pointing,
        our_km2: cells.len() as f64 * ca,
        seen_any_km2: any as f64 * ca,
        seen_two_km2: two as f64 * ca,
        per_station,
    }
}

/// What to rank pointings by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RankBy {
    /// Area of our view also watched by at least one other station.
    Any,
    /// Area also watched by at least two other stations.
    Two,
}

/// Try every combination of azimuth and elevation; best first.
///
/// Areas are compared in steps of 0.5% of the largest view in the scan, so
/// that differences smaller than the counting resolution do not decide the
/// order; ties are broken by the other measure, then by station count.
pub fn scan(
    layout: &Layout,
    idx: &StationIndex,
    base: &Scene,
    azimuths: &[f64],
    elevations: &[f64],
    min_km2: f64,
    rank: RankBy,
) -> Result<Vec<PointingResult>> {
    let mut out = Vec::with_capacity(azimuths.len() * elevations.len());
    for &el in elevations {
        for &az in azimuths {
            let scene = Scene::new(base.site, Pointing::new(az, el)?, base.height_km, base.min_elev_deg)?;
            out.push(evaluate(layout, idx, &scene));
        }
    }
    let step = (0.005 * out.iter().map(|r| r.our_km2).fold(0.0, f64::max)).max(1e-9);
    let q = |v: f64| (v / step).round() as i64;
    let keys = |r: &PointingResult| match rank {
        RankBy::Any => (q(r.seen_any_km2), q(r.seen_two_km2)),
        RankBy::Two => (q(r.seen_two_km2), q(r.seen_any_km2)),
    };
    out.sort_by(|a, b| {
        keys(b)
            .cmp(&keys(a))
            .then(b.stations_over(min_km2).cmp(&a.stations_over(min_km2)))
            .then(a.pointing.el_deg.total_cmp(&b.pointing.el_deg))
            .then(a.pointing.az_deg.total_cmp(&b.pointing.az_deg))
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kml::KmlPolygon;

    #[test]
    fn grid_fill_counts_a_square_and_a_triangle() {
        let g = Grid::around(50.0, 1.0).unwrap();
        let sq = vec![(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)];
        let mut n = 0;
        g.fill(&[sq.clone()], |_| n += 1);
        assert_eq!(n, 400);
        let tri = vec![(0.0, 0.0), (30.0, 0.0), (0.0, 30.0)];
        let mut n = 0;
        g.fill(&[tri], |_| n += 1);
        assert!((n as f64 - 450.0).abs() < 20.0, "{n}");
        // A hole (even-odd).
        let hole = vec![(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)];
        let mut n = 0;
        g.fill(&[sq, hole], |_| n += 1);
        assert_eq!(n, 300);
        // Entirely off the grid: nothing, no panic.
        let far = vec![(1000.0, 1000.0), (1010.0, 1000.0), (1010.0, 1010.0)];
        let mut n = 0;
        g.fill(&[far], |_| n += 1);
        assert_eq!(n, 0);
        let mut n = 0;
        g.fill(&[vec![(-1000.0, -1000.0), (1000.0, -1000.0), (0.0, 1000.0)]], |_| n += 1);
        assert!(n > 0 && n <= g.nx * g.ny);
    }

    fn ll_square(lat0: f64, lon0: f64, lat1: f64, lon1: f64) -> KmlPolygon {
        KmlPolygon { outer: vec![(lon0, lat0), (lon1, lat0), (lon1, lat1), (lon0, lat1)], holes: vec![] }
    }

    #[test]
    fn overlap_of_known_shapes() {
        // Two stations: one a 2x2 degree square, the other half-overlapping it.
        let site = Site::new(40.0, -75.0).unwrap();
        let st = vec![
            Station { name: "A".into(), file: "a".into(), polygons: vec![ll_square(40.0, -76.0, 42.0, -74.0)], median_alt_m: None, skipped_points: 0 },
            Station { name: "B".into(), file: "b".into(), polygons: vec![ll_square(41.0, -76.0, 43.0, -74.0)], median_alt_m: None, skipped_points: 0 },
        ];
        let idx = build_index(&st, &site, 100.0, 15.0, 1.0).unwrap();
        // Count cells seen by A, by B, and by both.
        let (mut a, mut b, mut both) = (0usize, 0usize, 0usize);
        for l in &idx.cells {
            if l.contains(&0) {
                a += 1;
            }
            if l.contains(&1) {
                b += 1;
            }
            if l.len() == 2 {
                both += 1;
            }
        }
        // The overlap (41-42 N) is about half of A, as long as A fits on the map.
        let ratio = both as f64 / a as f64;
        assert!(a > 0 && b > 0);
        assert!((ratio - 0.5).abs() < 0.06, "{ratio}");
        // Station area from the spherical formula matches the lat-lon box.
        let rs = crate::earth::R_EARTH_KM + 100.0;
        let d = crate::geom::DEG;
        let exact = rs * rs * 2.0 * d * ((42.0 * d).sin() - (40.0 * d).sin());
        // Great-circle edges differ slightly from parallels; within 1%.
        assert!((idx.areas_km2[0] - exact).abs() / exact < 0.01, "{} vs {exact}", idx.areas_km2[0]);
    }

    #[test]
    fn scan_finds_the_direction_of_the_only_station() {
        use crate::layout::{build, Arrangement, OverlapChoice};
        use crate::optics::{Lens, Sensor};
        // One station's view lies east of the site at 100 km height. A
        // narrow unit should be best pointed roughly east.
        let site = Site::new(40.0, -75.0).unwrap();
        let st = vec![Station { name: "E".into(), file: "e".into(), polygons: vec![ll_square(39.0, -73.0, 41.0, -72.0)], median_alt_m: None, skipped_points: 0 }];
        let idx = build_index(&st, &site, 100.0, 15.0, 2.0).unwrap();
        let l = build(&Sensor::imx678(), &[Lens { focal_mm: 16.0, f_number: Some(1.6) }], &Arrangement::Grid { rows: 1, cols: 1 }, OverlapChoice::Auto).unwrap();
        let base = Scene::new(site, Pointing::new(0.0, 30.0).unwrap(), 100.0, 15.0).unwrap();
        let az: Vec<f64> = (0..36).map(|k| k as f64 * 10.0).collect();
        let res = scan(&l, &idx, &base, &az, &[30.0], 500.0, RankBy::Any).unwrap();
        let best = res[0].pointing.az_deg;
        assert!((60.0..=120.0).contains(&best), "{best}");
        assert!(res[0].seen_any_km2 > 0.0);
        assert_eq!(res.last().unwrap().seen_any_km2, 0.0);
    }
}
