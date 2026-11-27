//! Reads an STL file (ASCII or binary) and checks that it is one closed,
//! consistently oriented solid. Used to check what OpenSCAD exports, without
//! trusting OpenSCAD's own log alone.

use std::collections::HashMap;

use crate::Result;

#[derive(Clone, Debug)]
pub struct StlInfo {
    pub triangles: usize,
    pub vertices: usize,
    /// Signed volume, mm^3 (positive when the normals point outwards).
    pub volume_mm3: f64,
    pub bbox_lo: [f64; 3],
    pub bbox_hi: [f64; 3],
    /// Edges not shared by exactly two triangles in opposite directions.
    pub bad_edges: usize,
    /// Separate pieces (groups of triangles joined through shared edges).
    pub shells: usize,
}

impl StlInfo {
    pub fn is_single_closed_solid(&self) -> bool {
        self.triangles > 0 && self.bad_edges == 0 && self.shells == 1 && self.volume_mm3 > 0.0
    }
}

const MAX_BYTES: u64 = 512 * 1024 * 1024;

pub fn read_file(path: &std::path::Path) -> Result<StlInfo> {
    let meta = std::fs::metadata(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if !meta.is_file() {
        return Err(format!("{} is not a file", path.display()));
    }
    if meta.len() > MAX_BYTES {
        return Err(format!("{} is larger than 512 MB; not read", path.display()));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let tris = parse(&bytes)?;
    Ok(analyse(&tris))
}

type Tri = [[f32; 3]; 3];

pub fn parse(bytes: &[u8]) -> Result<Vec<Tri>> {
    // Binary STL: 80-byte header, u32 count, 50 bytes per triangle. Some
    // binary files also start with "solid", so check the size first.
    if bytes.len() >= 84 {
        let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        if count > 0 && 84 + count.saturating_mul(50) == bytes.len() {
            let mut v = Vec::with_capacity(count);
            for i in 0..count {
                let base = 84 + i * 50 + 12;
                let mut t = [[0f32; 3]; 3];
                for (k, vert) in t.iter_mut().enumerate() {
                    for (c, val) in vert.iter_mut().enumerate() {
                        let o = base + k * 12 + c * 4;
                        *val = f32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
                    }
                }
                v.push(t);
            }
            return Ok(v);
        }
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "the file is neither a binary STL nor readable ASCII STL".to_string())?;
    let mut v = Vec::new();
    let mut cur: Vec<[f32; 3]> = Vec::new();
    for line in text.lines() {
        let mut it = line.split_whitespace();
        if it.next() == Some("vertex") {
            let mut p = [0f32; 3];
            for c in p.iter_mut() {
                *c = it
                    .next()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| format!("could not read the vertex line \"{}\"", line.trim()))?;
            }
            cur.push(p);
            if cur.len() == 3 {
                v.push([cur[0], cur[1], cur[2]]);
                cur.clear();
            }
        }
    }
    if v.is_empty() {
        return Err("no triangles found; is this an STL file?".into());
    }
    Ok(v)
}

fn find(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

pub fn analyse(tris: &[Tri]) -> StlInfo {
    let mut ids: HashMap<[u32; 3], usize> = HashMap::new();
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    let mut idx = Vec::with_capacity(tris.len());
    let mut volume = 0.0;
    for t in tris {
        let mut tri = [0usize; 3];
        for (k, p) in t.iter().enumerate() {
            let key = [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()];
            let n = ids.len();
            tri[k] = *ids.entry(key).or_insert(n);
            for c in 0..3 {
                lo[c] = lo[c].min(p[c] as f64);
                hi[c] = hi[c].max(p[c] as f64);
            }
        }
        let a = t[0].map(|x| x as f64);
        let b = t[1].map(|x| x as f64);
        let c = t[2].map(|x| x as f64);
        volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
        idx.push(tri);
    }
    // Directed edge counts, and which triangles touch each undirected edge.
    let mut directed: HashMap<(usize, usize), usize> = HashMap::new();
    let mut by_edge: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (ti, t) in idx.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if a == b {
                continue;
            }
            *directed.entry((a, b)).or_insert(0) += 1;
            by_edge.entry((a.min(b), a.max(b))).or_default().push(ti);
        }
    }
    let mut bad = 0;
    let mut parent: Vec<usize> = (0..idx.len()).collect();
    for (&(a, b), list) in &by_edge {
        let ab = directed.get(&(a, b)).copied().unwrap_or(0);
        let ba = directed.get(&(b, a)).copied().unwrap_or(0);
        if !(ab == 1 && ba == 1) {
            bad += 1;
        }
        for w in list.windows(2) {
            let (x, y) = (find(&mut parent, w[0]), find(&mut parent, w[1]));
            if x != y {
                parent[x] = y;
            }
        }
    }
    let mut roots = std::collections::HashSet::new();
    for i in 0..idx.len() {
        roots.insert(find(&mut parent, i));
    }
    StlInfo { triangles: tris.len(), vertices: ids.len(), volume_mm3: volume, bbox_lo: lo, bbox_hi: hi, bad_edges: bad, shells: roots.len() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube_tris(o: f32) -> Vec<Tri> {
        // Unit cube at offset o, outward normals.
        let p = |x: f32, y: f32, z: f32| [x + o, y, z];
        let v = [p(0., 0., 0.), p(1., 0., 0.), p(1., 1., 0.), p(0., 1., 0.), p(0., 0., 1.), p(1., 0., 1.), p(1., 1., 1.), p(0., 1., 1.)];
        let f = [[0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7], [0, 1, 5], [0, 5, 4], [1, 2, 6], [1, 6, 5], [2, 3, 7], [2, 7, 6], [3, 0, 4], [3, 4, 7]];
        f.iter().map(|t| [v[t[0]], v[t[1]], v[t[2]]]).collect()
    }

    #[test]
    fn cube_is_one_closed_solid() {
        let i = analyse(&cube_tris(0.0));
        assert!((i.volume_mm3 - 1.0).abs() < 1e-9);
        assert_eq!(i.bad_edges, 0);
        assert_eq!(i.shells, 1);
        assert!(i.is_single_closed_solid());
    }

    #[test]
    fn two_cubes_and_a_hole_are_caught() {
        let mut t = cube_tris(0.0);
        t.extend(cube_tris(5.0));
        let i = analyse(&t);
        assert_eq!(i.shells, 2);
        assert!(!i.is_single_closed_solid());
        let mut t = cube_tris(0.0);
        t.pop();
        assert!(analyse(&t).bad_edges > 0);
    }

    #[test]
    fn ascii_and_binary_parse() {
        let tris = cube_tris(0.0);
        let mut s = String::from("solid x\n");
        for t in &tris {
            s.push_str("facet normal 0 0 0\nouter loop\n");
            for p in t {
                s.push_str(&format!("vertex {} {} {}\n", p[0], p[1], p[2]));
            }
            s.push_str("endloop\nendfacet\n");
        }
        s.push_str("endsolid x\n");
        assert_eq!(parse(s.as_bytes()).unwrap().len(), 12);
        let mut b = vec![0u8; 80];
        b.extend((tris.len() as u32).to_le_bytes());
        for t in &tris {
            b.extend([0u8; 12]);
            for p in t {
                for c in p {
                    b.extend(c.to_le_bytes());
                }
            }
            b.extend([0u8; 2]);
        }
        assert_eq!(parse(&b).unwrap().len(), 12);
        assert!(parse(b"hello").is_err());
    }
}
