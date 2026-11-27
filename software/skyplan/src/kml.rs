//! A small, tolerant reader for downloaded field-of-view KML files.
//!
//! The files are untrusted text. This reader never expands XML entities,
//! never fetches anything, never runs anything, and caps file size and point
//! counts. It only looks for `<name>`, `<Polygon>`, `<outerBoundaryIs>`,
//! `<innerBoundaryIs>` and `<coordinates>` and reads numbers out of them. A
//! bad file is skipped with a reason; it never stops the run.

use std::fs;
use std::io::Read;
use std::path::Path;

/// (longitude, latitude) in degrees, as written in KML.
pub type LonLat = (f64, f64);

#[derive(Clone, Debug, PartialEq)]
pub struct KmlPolygon {
    pub outer: Vec<LonLat>,
    pub holes: Vec<Vec<LonLat>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    pub name: String,
    pub file: String,
    pub polygons: Vec<KmlPolygon>,
    /// Median altitude of the points, metres (None if no altitudes given).
    pub median_alt_m: Option<f64>,
    /// Coordinate entries that could not be read and were skipped.
    pub skipped_points: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_file_bytes: u64,
    pub max_points: usize,
    pub max_polygons: usize,
    pub max_files: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { max_file_bytes: 4 * 1024 * 1024, max_points: 200_000, max_polygons: 1000, max_files: 20_000 }
    }
}

/// Find `needle` in `hay` at or after `from` (both already lower-cased).
fn find_from(hay: &str, needle: &str, from: usize) -> Option<usize> {
    hay.get(from..)?.find(needle).map(|i| i + from)
}

/// Contents of every `<tag ...>...</tag>` inside `hay[start..end]`, as byte
/// ranges into the original text. Tags are matched case-insensitively.
fn element_ranges(lower: &str, tag: &str, start: usize, end: usize) -> Vec<(usize, usize)> {
    let open = format!("<{tag}");
    let close = format!("</{tag}");
    let mut out = Vec::new();
    let mut pos = start;
    while let Some(i) = find_from(lower, &open, pos) {
        if i >= end {
            break;
        }
        // The tag name must end here (so <coordinatesX> does not match).
        let after = lower.as_bytes().get(i + open.len()).copied();
        if !matches!(after, Some(b'>') | Some(b' ') | Some(b'\t') | Some(b'\n') | Some(b'\r') | Some(b'/')) {
            pos = i + open.len();
            continue;
        }
        let Some(gt) = find_from(lower, ">", i) else { break };
        if lower.as_bytes().get(gt.wrapping_sub(1)) == Some(&b'/') {
            // Self-closing element: empty.
            pos = gt + 1;
            continue;
        }
        let body_start = gt + 1;
        let Some(c) = find_from(lower, &close, body_start) else { break };
        let body_end = c.min(end);
        out.push((body_start, body_end));
        pos = c + close.len();
    }
    out
}

fn parse_coords(text: &str, budget: &mut usize, skipped: &mut usize, alts: &mut Vec<f64>) -> Result<Vec<LonLat>, String> {
    let mut pts: Vec<LonLat> = Vec::new();
    for tok in text.split_ascii_whitespace() {
        if *budget == 0 {
            return Err("too many points (limit reached)".into());
        }
        *budget -= 1;
        let mut it = tok.split(',');
        let lon = it.next().and_then(|s| s.parse::<f64>().ok());
        let lat = it.next().and_then(|s| s.parse::<f64>().ok());
        let alt = it.next().and_then(|s| s.parse::<f64>().ok());
        match (lon, lat) {
            (Some(lon), Some(lat)) if lon.is_finite() && lat.is_finite() && lon.abs() <= 180.0 && lat.abs() <= 90.0 => {
                if let Some(a) = alt {
                    if a.is_finite() && alts.len() < 100_000 {
                        alts.push(a);
                    }
                }
                if pts.last().map_or(true, |&(a, b)| (a - lon).abs() > 1e-9 || (b - lat).abs() > 1e-9) {
                    pts.push((lon, lat));
                }
            }
            _ => *skipped += 1,
        }
    }
    while pts.len() > 1 {
        let (a, b) = pts[0];
        let (c, d) = pts[pts.len() - 1];
        if (a - c).abs() <= 1e-9 && (b - d).abs() <= 1e-9 {
            pts.pop();
        } else {
            break;
        }
    }
    Ok(pts)
}

fn sanitize_name(s: &str) -> String {
    let t: String = s
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ' '))
        .take(40)
        .collect();
    t.trim().to_string()
}

/// Read one KML text. `fallback_name` (usually the file name) is used when
/// the file has no readable name.
pub fn parse_kml(text: &str, fallback_name: &str, limits: &Limits) -> Result<Station, String> {
    // ASCII lower-casing keeps byte positions identical.
    let lower = text.to_ascii_lowercase();
    let name = element_ranges(&lower, "name", 0, lower.len())
        .first()
        .and_then(|&(a, b)| text.get(a..b))
        .map(sanitize_name)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| sanitize_name(fallback_name));
    let mut budget = limits.max_points;
    let mut skipped = 0usize;
    let mut alts: Vec<f64> = Vec::new();
    let mut polygons: Vec<KmlPolygon> = Vec::new();
    let poly_ranges = element_ranges(&lower, "polygon", 0, lower.len());
    if poly_ranges.len() > limits.max_polygons {
        return Err(format!("too many polygons ({})", poly_ranges.len()));
    }
    let ring_from = |a: usize, b: usize, budget: &mut usize, skipped: &mut usize, alts: &mut Vec<f64>| -> Result<Option<Vec<LonLat>>, String> {
        for (c0, c1) in element_ranges(&lower, "coordinates", a, b) {
            let body = text.get(c0..c1).unwrap_or("");
            let pts = parse_coords(body, budget, skipped, alts)?;
            if pts.len() >= 3 {
                return Ok(Some(pts));
            }
        }
        Ok(None)
    };
    for &(p0, p1) in &poly_ranges {
        let outer_ranges = element_ranges(&lower, "outerboundaryis", p0, p1);
        let outer = match outer_ranges.first() {
            Some(&(a, b)) => ring_from(a, b, &mut budget, &mut skipped, &mut alts)?,
            None => ring_from(p0, p1, &mut budget, &mut skipped, &mut alts)?,
        };
        let Some(outer) = outer else { continue };
        let mut holes = Vec::new();
        for (a, b) in element_ranges(&lower, "innerboundaryis", p0, p1) {
            if let Some(h) = ring_from(a, b, &mut budget, &mut skipped, &mut alts)? {
                holes.push(h);
            }
        }
        polygons.push(KmlPolygon { outer, holes });
    }
    if poly_ranges.is_empty() {
        // No <Polygon>: accept bare coordinate rings.
        for (c0, c1) in element_ranges(&lower, "coordinates", 0, lower.len()) {
            if polygons.len() >= limits.max_polygons {
                break;
            }
            let pts = parse_coords(text.get(c0..c1).unwrap_or(""), &mut budget, &mut skipped, &mut alts)?;
            if pts.len() >= 3 {
                polygons.push(KmlPolygon { outer: pts, holes: Vec::new() });
            }
        }
    }
    if polygons.is_empty() {
        return Err("no usable polygon found".into());
    }
    let median_alt_m = if alts.is_empty() {
        None
    } else {
        alts.sort_by(|a, b| a.total_cmp(b));
        Some(alts[alts.len() / 2])
    };
    Ok(Station { name, file: fallback_name.to_string(), polygons, median_alt_m, skipped_points: skipped })
}

/// Read every `.kml` file in a folder. Returns the stations read and, for
/// each file skipped, its name and the reason.
pub fn load_dir(dir: &Path, limits: &Limits) -> Result<(Vec<Station>, Vec<(String, String)>), String> {
    let rd = fs::read_dir(dir).map_err(|e| format!("cannot open the folder {}: {e}", dir.display()))?;
    let mut entries: Vec<std::path::PathBuf> = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        let is_kml = p.extension().and_then(|x| x.to_str()).map_or(false, |x| x.eq_ignore_ascii_case("kml"));
        if is_kml {
            entries.push(p);
        }
        if entries.len() > limits.max_files {
            return Err(format!("more than {} KML files in the folder; refusing to read them all", limits.max_files));
        }
    }
    entries.sort();
    let mut stations = Vec::new();
    let mut skipped = Vec::new();
    for p in entries {
        let fname = p.file_name().and_then(|x| x.to_str()).unwrap_or("?").to_string();
        let md = match fs::symlink_metadata(&p) {
            Ok(m) => m,
            Err(e) => {
                skipped.push((fname, format!("cannot read: {e}")));
                continue;
            }
        };
        if !md.file_type().is_file() {
            skipped.push((fname, "not a regular file (links are not followed)".into()));
            continue;
        }
        if md.len() > limits.max_file_bytes {
            skipped.push((fname, format!("larger than {} bytes", limits.max_file_bytes)));
            continue;
        }
        let mut buf = Vec::new();
        let read = fs::File::open(&p).and_then(|f| f.take(limits.max_file_bytes + 1).read_to_end(&mut buf));
        if let Err(e) = read {
            skipped.push((fname, format!("cannot read: {e}")));
            continue;
        }
        if buf.len() as u64 > limits.max_file_bytes {
            skipped.push((fname, "grew while being read; skipped".into()));
            continue;
        }
        let text = String::from_utf8_lossy(&buf);
        let stem = fname.trim_end_matches(".kml").trim_end_matches(".KML").to_string();
        match parse_kml(&text, &stem, limits) {
            Ok(mut s) => {
                s.file = fname;
                stations.push(s);
            }
            Err(e) => skipped.push((fname, e)),
        }
    }
    Ok((stations, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "<?xml version='1.0' encoding='UTF-8'?><kml xmlns='http://earth.google.com/kml/2.1'><Folder><name>US0001</name><Placemark id='US0001'>
      <name>US0001</name><MultiGeometry><Polygon><extrude>0</extrude><outerBoundaryIs><LinearRing><coordinates>
        -107.975769,34.816651,100000
        -107.924607,35.010419,100000
        -106.0,35.5,100002
        -105.837554,34.785280,100000
        -105.837554,34.785280,100000
        -107.975769,34.816651,100000
      </coordinates></LinearRing></outerBoundaryIs></Polygon></MultiGeometry></Placemark></Folder></kml>";

    fn lim() -> Limits {
        Limits::default()
    }

    #[test]
    fn reads_a_gmn_style_file() {
        let s = parse_kml(GOOD, "fallback", &lim()).unwrap();
        assert_eq!(s.name, "US0001");
        assert_eq!(s.polygons.len(), 1);
        // Duplicate point and closing point removed.
        assert_eq!(s.polygons[0].outer.len(), 4);
        assert_eq!(s.median_alt_m, Some(100000.0));
        assert_eq!(s.skipped_points, 0);
    }

    #[test]
    fn tolerates_junk_and_never_panics() {
        let cases = [
            "",
            "not xml at all",
            "<kml><Polygon>",
            "<kml><Polygon><coordinates>1,2 3,4</coordinates></Polygon></kml>",
            "<coordinates>",
            "</coordinates><coordinates>",
            "<Polygon><outerBoundaryIs><coordinates>a,b,c d,e,f g,h,i</coordinates></outerBoundaryIs></Polygon>",
            "<Polygon><coordinates>999,999 1,2 3,4 5,6</coordinates></Polygon>",
            "<Polygon><coordinates>NaN,1 inf,2 1,2 3,4 5,6</coordinates></Polygon>",
            "\u{feff}<name>\u{0}\u{7}</name><Polygon><coordinates>1,1 2,1 2,2</coordinates>",
            "<name>x</name></name><name><Polygon/><coordinates/>",
            "<!DOCTYPE kml [<!ENTITY a \"1,1 2,1 2,2\">]><Polygon><coordinates>&a;</coordinates></Polygon>",
            "<Polygon><coordinatesX>1,1 2,1 2,2</coordinatesX></Polygon>",
            "<POLYGON><COORDINATES>1,1 2,1 2,2</COORDINATES></POLYGON>",
            "<Polygon><coordinates>1,1,0,0,0 2,1 2,2 ,,, , 1,</coordinates></Polygon>",
            "ü<name>é</name><Polygon><coordinates>1,1 2,1 2,2</coordinates></Polygon>",
        ];
        for c in cases {
            let _ = parse_kml(c, "f", &lim());
        }
        // Entities are not expanded: the ring made of an entity is unusable.
        assert!(parse_kml(cases[11], "f", &lim()).is_err());
        // Bad points are skipped, good ones kept.
        let s = parse_kml(cases[7], "f", &lim()).unwrap();
        assert_eq!(s.polygons[0].outer.len(), 3);
        assert_eq!(s.skipped_points, 1);
        let s = parse_kml(cases[8], "f", &lim()).unwrap();
        assert_eq!(s.skipped_points, 2);
        // Upper-case tags are fine; a lookalike tag is not.
        assert!(parse_kml(cases[13], "f", &lim()).is_ok());
        assert!(parse_kml(cases[12], "f", &lim()).is_err());
        // Odd characters in names are dropped, falling back to the file name.
        let s = parse_kml(cases[9], "file9", &lim()).unwrap();
        assert_eq!(s.name, "file9");
        // Too few distinct points.
        assert!(parse_kml(cases[3], "f", &lim()).is_err());
    }

    #[test]
    fn point_limit_is_enforced() {
        let mut big = String::from("<Polygon><coordinates>");
        for i in 0..1000 {
            big.push_str(&format!("{},{} ", i % 90, (i * 7) % 80));
        }
        big.push_str("</coordinates></Polygon>");
        let l = Limits { max_points: 100, ..Limits::default() };
        assert!(parse_kml(&big, "f", &l).is_err());
        assert!(parse_kml(&big, "f", &Limits::default()).is_ok());
    }

    #[test]
    fn holes_are_read() {
        let t = "<Polygon><outerBoundaryIs><coordinates>0,0 10,0 10,10 0,10</coordinates></outerBoundaryIs>
                 <innerBoundaryIs><coordinates>2,2 4,2 4,4</coordinates></innerBoundaryIs></Polygon>";
        let s = parse_kml(t, "f", &lim()).unwrap();
        assert_eq!(s.polygons[0].holes.len(), 1);
    }

    #[test]
    fn folder_with_bad_files_does_not_fail() {
        // Inside the package's own target folder, never elsewhere.
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join(format!("kml-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("good.kml"), GOOD).unwrap();
        fs::write(dir.join("bad.kml"), "garbage").unwrap();
        fs::write(dir.join("binary.kml"), [0u8, 159, 146, 150, 255, 0, 1]).unwrap();
        fs::write(dir.join("ignored.txt"), GOOD).unwrap();
        let big = vec![b' '; 2000];
        fs::write(dir.join("huge.kml"), &big).unwrap();
        let l = Limits { max_file_bytes: 1500, ..Limits::default() };
        let (st, skipped) = load_dir(&dir, &l).unwrap();
        assert_eq!(st.len(), 1);
        assert_eq!(st[0].file, "good.kml");
        assert_eq!(skipped.len(), 3);
        let _ = fs::remove_dir_all(&dir);
        assert!(load_dir(&dir, &l).is_err());
    }
}
