use super::mesh::{Mesh, V3};
use std::collections::{HashMap, HashSet};

fn push_closed(m: &mut Mesh, pts: Vec<V3>) {
    let base = m.verts.len() as u32;
    let n = pts.len() as u32;
    m.verts.extend(pts);
    for i in 0..n {
        m.edges.push((base + i, base + (i + 1) % n));
    }
}

fn normalize(mut m: Mesh) -> Mesh {
    let mut seen = HashSet::new();
    let mut edges = Vec::with_capacity(m.edges.len());
    for (a, b) in m.edges {
        if a == b {
            continue;
        }
        let key = if a < b { (a, b) } else { (b, a) };
        if seen.insert(key) {
            edges.push((key.0, key.1));
        }
    }
    m.edges = edges;
    if m.verts.is_empty() {
        return m;
    }
    let mut mn = (f32::INFINITY, f32::INFINITY, f32::INFINITY);
    let mut mx = (f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for v in &m.verts {
        mn.0 = mn.0.min(v.x);
        mn.1 = mn.1.min(v.y);
        mn.2 = mn.2.min(v.z);
        mx.0 = mx.0.max(v.x);
        mx.1 = mx.1.max(v.y);
        mx.2 = mx.2.max(v.z);
    }
    let c = (
        (mn.0 + mx.0) * 0.5,
        (mn.1 + mx.1) * 0.5,
        (mn.2 + mx.2) * 0.5,
    );
    for v in &mut m.verts {
        v.x -= c.0;
        v.y -= c.1;
        v.z -= c.2;
    }
    let max = m.verts.iter().map(|v| v.len()).fold(0.0f32, f32::max);
    if max > 0.0 {
        for v in &mut m.verts {
            v.x /= max;
            v.y /= max;
            v.z /= max;
        }
    }
    m
}

/// Globe with latitude rings, longitude meridians, and a tilted orbit ring.
pub fn globe() -> Mesh {
    let mut m = Mesh::default();
    const SEG: usize = 48;
    for i in 0..7 {
        let lat = -std::f32::consts::FRAC_PI_2
            + std::f32::consts::PI * (i + 1) as f32 / 8.0;
        let (r, y) = (lat.cos(), lat.sin());
        let mut pts = Vec::with_capacity(SEG);
        for j in 0..SEG {
            let t = 2.0 * std::f32::consts::PI * j as f32 / SEG as f32;
            pts.push(V3::new(r * t.cos(), y, r * t.sin()));
        }
        push_closed(&mut m, pts);
    }
    for k in 0..12 {
        let lon = 2.0 * std::f32::consts::PI * k as f32 / 12.0;
        let (cl, sl) = (lon.cos(), lon.sin());
        let mut pts = Vec::with_capacity(SEG);
        for j in 0..SEG {
            let t = 2.0 * std::f32::consts::PI * j as f32 / SEG as f32;
            pts.push(V3::new(t.cos() * cl, t.sin(), t.cos() * sl));
        }
        push_closed(&mut m, pts);
    }
    let tilt = 23.0 * std::f32::consts::PI / 180.0;
    let (ct, st) = (tilt.cos(), tilt.sin());
    let mut pts = Vec::with_capacity(SEG);
    for j in 0..SEG {
        let t = 2.0 * std::f32::consts::PI * j as f32 / SEG as f32;
        let (x, y) = (1.25 * t.cos(), 1.25 * t.sin());
        pts.push(V3::new(x, y * ct, y * st));
    }
    push_closed(&mut m, pts);
    normalize(m)
}

/// Torus woven from minor and major circles.
pub fn torus() -> Mesh {
    let mut m = Mesh::default();
    const R: f32 = 1.0;
    const RR: f32 = 0.38;
    for i in 0..24 {
        let u = 2.0 * std::f32::consts::PI * i as f32 / 24.0;
        let (cu, su) = (u.cos(), u.sin());
        let mut pts = Vec::with_capacity(24);
        for j in 0..24 {
            let v = 2.0 * std::f32::consts::PI * j as f32 / 24.0;
            let rad = R + RR * v.cos();
            pts.push(V3::new(rad * cu, RR * v.sin(), rad * su));
        }
        push_closed(&mut m, pts);
    }
    for k in 0..8 {
        let v = 2.0 * std::f32::consts::PI * k as f32 / 8.0;
        let rad = R + RR * v.cos();
        let y = RR * v.sin();
        let mut pts = Vec::with_capacity(36);
        for j in 0..36 {
            let u = 2.0 * std::f32::consts::PI * j as f32 / 36.0;
            pts.push(V3::new(rad * u.cos(), y, rad * u.sin()));
        }
        push_closed(&mut m, pts);
    }
    normalize(m)
}

fn cube_corners(s: f32) -> [V3; 8] {
    let h = s * 0.5;
    [
        V3::new(-h, -h, -h),
        V3::new(h, -h, -h),
        V3::new(h, h, -h),
        V3::new(-h, h, -h),
        V3::new(-h, -h, h),
        V3::new(h, -h, h),
        V3::new(h, h, h),
        V3::new(-h, h, h),
    ]
}

const CUBE_EDGES: [(usize, usize); 12] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 0),
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 4),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

/// Three nested cubes with corner connectors and a subdivided outer face grid.
pub fn nested_cubes() -> Mesh {
    let mut m = Mesh::default();
    let scales = [1.0f32, 0.66, 0.33];
    let mut layers: Vec<[u32; 8]> = Vec::new();
    for &s in &scales {
        let corners = cube_corners(s);
        let mut idx = [0u32; 8];
        for (k, c) in corners.iter().enumerate() {
            idx[k] = m.verts.len() as u32;
            m.verts.push(*c);
        }
        for &(a, b) in &CUBE_EDGES {
            m.edges.push((idx[a], idx[b]));
        }
        layers.push(idx);
    }
    for w in 0..layers.len() - 1 {
        for k in 0..8 {
            m.edges.push((layers[w][k], layers[w + 1][k]));
        }
    }
    let h = 0.5f32;
    let step = 2.0 * h / 3.0;
    for face in 0..6 {
        let mut grid = [[0u32; 4]; 4];
        for j in 0..4 {
            for k in 0..4 {
                let (u, v) = (-h + j as f32 * step, -h + k as f32 * step);
                let p = match face {
                    0 => V3::new(h, u, v),
                    1 => V3::new(-h, u, v),
                    2 => V3::new(u, h, v),
                    3 => V3::new(u, -h, v),
                    4 => V3::new(u, v, h),
                    _ => V3::new(u, v, -h),
                };
                grid[j][k] = m.verts.len() as u32;
                m.verts.push(p);
            }
        }
        for j in 0..4 {
            for k in 0..3 {
                m.edges.push((grid[j][k], grid[j][k + 1]));
                m.edges.push((grid[k][j], grid[k + 1][j]));
            }
        }
    }
    normalize(m)
}

/// Once-subdivided icosahedron projected onto the unit sphere.
pub fn icosphere() -> Mesh {
    let t = (1.0f32 + 5.0f32.sqrt()) * 0.5;
    let mut verts: Vec<V3> = vec![
        V3::new(-1.0, t, 0.0),
        V3::new(1.0, t, 0.0),
        V3::new(-1.0, -t, 0.0),
        V3::new(1.0, -t, 0.0),
        V3::new(0.0, -1.0, t),
        V3::new(0.0, 1.0, t),
        V3::new(0.0, -1.0, -t),
        V3::new(0.0, 1.0, -t),
        V3::new(t, 0.0, -1.0),
        V3::new(t, 0.0, 1.0),
        V3::new(-t, 0.0, -1.0),
        V3::new(-t, 0.0, 1.0),
    ];
    for v in &mut verts {
        let l = v.len();
        v.x /= l;
        v.y /= l;
        v.z /= l;
    }
    let mut faces: Vec<[u32; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    for _ in 0..1 {
        let mut cache: HashMap<(u32, u32), u32> = HashMap::new();
        let mut next: Vec<[u32; 3]> = Vec::with_capacity(faces.len() * 4);
        for f in &faces {
            let mut mid = [0u32; 3];
            let pairs = [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])];
            for (e, &(a, b)) in pairs.iter().enumerate() {
                let key = if a < b { (a, b) } else { (b, a) };
                if let Some(&q) = cache.get(&key) {
                    mid[e] = q;
                } else {
                    let p = verts[a as usize];
                    let q = verts[b as usize];
                    let mut w =
                        V3::new((p.x + q.x) * 0.5, (p.y + q.y) * 0.5, (p.z + q.z) * 0.5);
                    let l = w.len();
                    w.x /= l;
                    w.y /= l;
                    w.z /= l;
                    let id = verts.len() as u32;
                    verts.push(w);
                    cache.insert(key, id);
                    mid[e] = id;
                }
            }
            let (a, b, c) = (f[0], f[1], f[2]);
            let (ab, bc, ca) = (mid[0], mid[1], mid[2]);
            next.push([a, ab, ca]);
            next.push([b, bc, ab]);
            next.push([c, ca, bc]);
            next.push([ab, bc, ca]);
        }
        faces = next;
    }
    let mut m = Mesh {
        verts,
        edges: Vec::new(),
    };
    for f in &faces {
        m.edges.push((f[0], f[1]));
        m.edges.push((f[1], f[2]));
        m.edges.push((f[2], f[0]));
    }
    normalize(m)
}

/// Hyperboloid rings joined by two families of straight ruling lines.
pub fn hyperboloid() -> Mesh {
    let mut m = Mesh::default();
    const SEG: usize = 48;
    let mut top = Vec::with_capacity(SEG);
    let mut bot = Vec::with_capacity(SEG);
    for j in 0..SEG {
        let t = 2.0 * std::f32::consts::PI * j as f32 / SEG as f32;
        top.push(m.verts.len() as u32);
        m.verts.push(V3::new(t.cos(), 1.0, t.sin()));
    }
    for j in 0..SEG {
        let t = 2.0 * std::f32::consts::PI * j as f32 / SEG as f32;
        bot.push(m.verts.len() as u32);
        m.verts.push(V3::new(t.cos(), -1.0, t.sin()));
    }
    let mut waist: Vec<u32> = Vec::with_capacity(SEG);
    for j in 0..SEG {
        let t = 2.0 * std::f32::consts::PI * j as f32 / SEG as f32;
        waist.push(m.verts.len() as u32);
        m.verts.push(V3::new(0.45 * t.cos(), 0.0, 0.45 * t.sin()));
    }
    for j in 0..SEG {
        m.edges.push((top[j], top[(j + 1) % SEG]));
        m.edges.push((bot[j], bot[(j + 1) % SEG]));
        m.edges.push((waist[j], waist[(j + 1) % SEG]));
    }
    for i in (0..SEG).step_by(3) {
        m.edges.push((top[i], bot[(i + 16) % SEG]));
        m.edges.push((top[i], bot[(i + SEG - 16) % SEG]));
    }
    normalize(m)
}

/// Hexagonal prism with inner hexagons, spokes, and vertical joins.
pub fn hex_lattice() -> Mesh {
    let mut m = Mesh::default();
    let h = 0.6f32;
    let ring = |y: f32, r: f32| -> Vec<V3> {
        (0..6)
            .map(|j| {
                let t = 2.0 * std::f32::consts::PI * j as f32 / 6.0;
                V3::new(r * t.cos(), y, r * t.sin())
            })
            .collect()
    };
    let tc = m.verts.len() as u32;
    m.verts.push(V3::new(0.0, h, 0.0));
    let bc = m.verts.len() as u32;
    m.verts.push(V3::new(0.0, -h, 0.0));
    let mut outer_top = Vec::new();
    let mut outer_bot = Vec::new();
    let mut inner_top = Vec::new();
    let mut inner_bot = Vec::new();
    for p in ring(h, 1.0) {
        outer_top.push(m.verts.len() as u32);
        m.verts.push(p);
    }
    for p in ring(-h, 1.0) {
        outer_bot.push(m.verts.len() as u32);
        m.verts.push(p);
    }
    for p in ring(h, 0.5) {
        inner_top.push(m.verts.len() as u32);
        m.verts.push(p);
    }
    for p in ring(-h, 0.5) {
        inner_bot.push(m.verts.len() as u32);
        m.verts.push(p);
    }
    for j in 0..6 {
        let k = (j + 1) % 6;
        m.edges.push((outer_top[j], outer_top[k]));
        m.edges.push((outer_bot[j], outer_bot[k]));
        m.edges.push((inner_top[j], inner_top[k]));
        m.edges.push((inner_bot[j], inner_bot[k]));
        m.edges.push((outer_top[j], outer_bot[j]));
        m.edges.push((inner_top[j], inner_bot[j]));
        m.edges.push((tc, outer_top[j]));
        m.edges.push((tc, inner_top[j]));
        m.edges.push((bc, outer_bot[j]));
        m.edges.push((bc, inner_bot[j]));
    }
    normalize(m)
}

/// Gravity-well funnel over a disc, rings crossed by radial lines.
pub fn funnel() -> Mesh {
    let mut m = Mesh::default();
    const RINGS: usize = 14;
    const SEG: usize = 48;
    let y_of = |r: f32| -0.8 / (1.0 + 6.0 * r * r);
    for j in 0..RINGS {
        let r = (j + 1) as f32 / RINGS as f32;
        let mut pts = Vec::with_capacity(SEG);
        for k in 0..SEG {
            let t = 2.0 * std::f32::consts::PI * k as f32 / SEG as f32;
            pts.push(V3::new(r * t.cos(), y_of(r), r * t.sin()));
        }
        push_closed(&mut m, pts);
    }
    for k in 0..24 {
        let t = 2.0 * std::f32::consts::PI * k as f32 / 24.0;
        let (ct, st) = (t.cos(), t.sin());
        let mut prev: Option<u32> = None;
        for s in 0..=RINGS {
            let r = s as f32 / RINGS as f32;
            let id = m.verts.len() as u32;
            m.verts.push(V3::new(r * ct, y_of(r), r * st));
            if let Some(p) = prev {
                m.edges.push((p, id));
            }
            prev = Some(id);
        }
    }
    normalize(m)
}

/// Rippled 13x13 height-field grid.
pub fn terrain() -> Mesh {
    let mut m = Mesh::default();
    const N: usize = 13;
    let mut idx = [[0u32; N]; N];
    for j in 0..N {
        for k in 0..N {
            let x = -1.0 + 2.0 * j as f32 / (N - 1) as f32;
            let z = -1.0 + 2.0 * k as f32 / (N - 1) as f32;
            let y = 0.18 * (3.0 * x).sin() * (2.5 * z).cos()
                + 0.08 * (7.0 * x + 4.0 * z).sin();
            idx[j][k] = m.verts.len() as u32;
            m.verts.push(V3::new(x, y, z));
        }
    }
    for j in 0..N {
        for k in 0..N {
            if k + 1 < N {
                m.edges.push((idx[j][k], idx[j][k + 1]));
            }
            if j + 1 < N {
                m.edges.push((idx[j][k], idx[j + 1][k]));
            }
        }
    }
    normalize(m)
}

/// Names of all available shapes in fixed order.
pub const NAMES: [&str; 8] = [
    "globe",
    "torus",
    "nested_cubes",
    "icosphere",
    "hyperboloid",
    "hex_lattice",
    "funnel",
    "terrain",
];

/// Look up a normalized shape mesh by name.
pub fn by_name(name: &str) -> Option<Mesh> {
    match name {
        "globe" => Some(globe()),
        "torus" => Some(torus()),
        "nested_cubes" => Some(nested_cubes()),
        "icosphere" => Some(icosphere()),
        "hyperboloid" => Some(hyperboloid()),
        "hex_lattice" => Some(hex_lattice()),
        "funnel" => Some(funnel()),
        "terrain" => Some(terrain()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_shapes_valid() {
        for name in NAMES {
            let m = by_name(name).expect("known shape must resolve");
            assert!(!m.verts.is_empty(), "{name}: no verts");
            assert!(!m.edges.is_empty(), "{name}: no edges");
            for &(a, b) in &m.edges {
                assert!(a != b, "{name}: degenerate edge");
                assert!(
                    (a as usize) < m.verts.len() && (b as usize) < m.verts.len(),
                    "{name}: edge out of bounds"
                );
            }
            let mut seen = HashSet::new();
            for &(a, b) in &m.edges {
                let key = if a < b { (a, b) } else { (b, a) };
                assert!(seen.insert(key), "{name}: duplicate edge");
            }
            let max = m.verts.iter().map(|v| v.len()).fold(0.0f32, f32::max);
            assert!((max - 1.0).abs() < 1e-4, "{name}: max len {max}");
            let (mut mnx, mut mny, mut mnz) =
                (f32::INFINITY, f32::INFINITY, f32::INFINITY);
            let (mut mxx, mut mxy, mut mxz) =
                (f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
            for v in &m.verts {
                mnx = mnx.min(v.x);
                mny = mny.min(v.y);
                mnz = mnz.min(v.z);
                mxx = mxx.max(v.x);
                mxy = mxy.max(v.y);
                mxz = mxz.max(v.z);
            }
            let c = (
                (mnx + mxx) * 0.5,
                (mny + mxy) * 0.5,
                (mnz + mxz) * 0.5,
            );
            assert!(
                c.0.abs() < 1e-3 && c.1.abs() < 1e-3 && c.2.abs() < 1e-3,
                "{name}: bbox center {c:?}"
            );
        }
        assert!(by_name("nope").is_none());
    }
}
