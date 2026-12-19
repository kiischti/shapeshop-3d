//! Triangle meshes, the built-in shapes and STL reading/writing.

use glam::{Mat3, Mat4, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug)]
pub struct Vert {
    pub p: Vec3,
    pub n: Vec3,
}

#[derive(Clone, Debug)]
pub struct Tri {
    pub v: [Vert; 3],
    pub color: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub tris: Vec<Tri>,
}

const WHITE: [f32; 3] = [1.0, 1.0, 1.0];

impl Mesh {
    pub fn push_flat(&mut self, a: Vec3, b: Vec3, c: Vec3) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        self.tris.push(Tri {
            v: [Vert { p: a, n }, Vert { p: b, n }, Vert { p: c, n }],
            color: WHITE,
        });
    }
    pub fn push_smooth(&mut self, a: Vert, b: Vert, c: Vert) {
        self.tris.push(Tri { v: [a, b, c], color: WHITE });
    }
    pub fn quad_flat(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
        self.push_flat(a, b, c);
        self.push_flat(a, c, d);
    }

    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut it = self.tris.iter().flat_map(|t| t.v.iter().map(|v| v.p));
        let first = it.next()?;
        let (mut lo, mut hi) = (first, first);
        for p in it {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        Some((lo, hi))
    }

    /// Applies an affine transform; flips the winding when the transform mirrors.
    pub fn transformed(&self, m: &Mat4) -> Mesh {
        let nm = Mat3::from_mat4(*m).inverse().transpose();
        let flip = Mat3::from_mat4(*m).determinant() < 0.0;
        let tris = self
            .tris
            .iter()
            .map(|t| {
                let mut v = t.v.map(|v| Vert {
                    p: m.transform_point3(v.p),
                    n: (nm * v.n).normalize_or_zero(),
                });
                if flip {
                    v.swap(1, 2);
                }
                Tri { v, color: t.color }
            })
            .collect();
        Mesh { tris }
    }

    /// Maps the mesh's bounding box onto the unit shape box
    /// x,y in [-0.5, 0.5], z in [0, 1].
    pub fn fit_unit(&self) -> Mesh {
        let Some((lo, hi)) = self.bounds() else {
            return self.clone();
        };
        let ext = (hi - lo).max(Vec3::splat(1e-6));
        let base = Vec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, lo.z);
        let m = Mat4::from_scale(ext.recip()) * Mat4::from_translation(-base);
        self.transformed(&m)
    }

    pub fn with_color(mut self, c: [f32; 3]) -> Mesh {
        for t in &mut self.tris {
            t.color = c;
        }
        self
    }

    pub fn append(&mut self, other: Mesh) {
        self.tris.extend(other.tris);
    }

    /// Signed volume (positive for a closed mesh with outward faces).
    #[allow(dead_code)]
    pub fn volume(&self) -> f32 {
        self.tris
            .iter()
            .map(|t| t.v[0].p.dot(t.v[1].p.cross(t.v[2].p)) / 6.0)
            .sum()
    }
}

// ---------------------------------------------------------------------------
// Built-in shapes. Every generator returns a mesh in the unit shape box.

pub fn unit_box() -> Mesh {
    let mut m = Mesh::default();
    let (x0, x1, y0, y1, z0, z1) = (-0.5, 0.5, -0.5, 0.5, 0.0, 1.0);
    let p = |x, y, z| Vec3::new(x, y, z);
    m.quad_flat(p(x0, y0, z0), p(x0, y1, z0), p(x1, y1, z0), p(x1, y0, z0)); // bottom
    m.quad_flat(p(x0, y0, z1), p(x1, y0, z1), p(x1, y1, z1), p(x0, y1, z1)); // top
    m.quad_flat(p(x0, y0, z0), p(x1, y0, z0), p(x1, y0, z1), p(x0, y0, z1)); // front
    m.quad_flat(p(x1, y1, z0), p(x0, y1, z0), p(x0, y1, z1), p(x1, y1, z1)); // back
    m.quad_flat(p(x0, y1, z0), p(x0, y0, z0), p(x0, y0, z1), p(x0, y1, z1)); // left
    m.quad_flat(p(x1, y0, z0), p(x1, y1, z0), p(x1, y1, z1), p(x1, y0, z1)); // right
    m
}

/// Cylinder or (truncated) cone: bottom radius 0.5, top radius 0.5*top.
pub fn unit_cylinder(sides: u32, top: f32) -> Mesh {
    let n = sides.max(3);
    let mut m = Mesh::default();
    let r0 = 0.5;
    let r1 = 0.5 * top.clamp(0.0, 1.0);
    let slope = r0 - r1; // radial change per unit height (height 1)
    let ang = |i: u32| i as f32 / n as f32 * TAU;
    for i in 0..n {
        let (a0, a1) = (ang(i), ang(i + 1));
        let (c0, s0, c1, s1) = (a0.cos(), a0.sin(), a1.cos(), a1.sin());
        let b0 = Vec3::new(c0 * r0, s0 * r0, 0.0);
        let b1 = Vec3::new(c1 * r0, s1 * r0, 0.0);
        let t0 = Vec3::new(c0 * r1, s0 * r1, 1.0);
        let t1 = Vec3::new(c1 * r1, s1 * r1, 1.0);
        let n0 = Vec3::new(c0, s0, slope).normalize();
        let n1 = Vec3::new(c1, s1, slope).normalize();
        let v = |p, n| Vert { p, n };
        m.push_smooth(v(b0, n0), v(b1, n1), v(t1, n1));
        if r1 > 1e-6 {
            m.push_smooth(v(b0, n0), v(t1, n1), v(t0, n0));
            m.push_flat(Vec3::new(0.0, 0.0, 1.0), t0, t1);
        }
        m.push_flat(Vec3::ZERO, b1, b0);
    }
    if r1 <= 1e-6 {
        // Replace degenerate apex normals by averaged side normals.
        for t in &mut m.tris {
            if t.v[2].p.z > 0.99 && t.v[0].p.z < 0.01 {
                let mid = (t.v[0].n + t.v[1].n).normalize();
                t.v[2].n = mid;
            }
        }
    }
    m
}

fn sphere_like(seg: u32, half: bool) -> Mesh {
    let seg = seg.max(6);
    let rings = ((seg / 2) / 2 * 2).max(4);
    let mut m = Mesh::default();
    // Unit sphere, later fitted.
    let pt = |i: u32, j: u32| {
        let th = j as f32 / rings as f32 * PI; // 0 top .. PI bottom
        let ph = i as f32 / seg as f32 * TAU;
        Vec3::new(th.sin() * ph.cos(), th.sin() * ph.sin(), th.cos())
    };
    let jmax = if half { rings / 2 } else { rings };
    for j in 0..jmax {
        for i in 0..seg {
            let a = pt(i, j);
            let b = pt(i, j + 1);
            let c = pt(i + 1, j + 1);
            let d = pt(i + 1, j);
            let v = |p: Vec3| Vert { p, n: p.normalize_or_zero() };
            if j != 0 {
                m.push_smooth(v(a), v(b), v(d));
            }
            if j + 1 != rings {
                m.push_smooth(v(b), v(c), v(d));
            }
        }
    }
    if half {
        let j = jmax;
        for i in 0..seg {
            let a = pt(i, j);
            let b = pt(i + 1, j);
            m.push_flat(Vec3::new(0.0, 0.0, a.z), b, a);
        }
    }
    fix_orientation(m).fit_unit()
}

pub fn unit_sphere(seg: u32) -> Mesh {
    sphere_like(seg, false)
}

pub fn unit_half_sphere(seg: u32) -> Mesh {
    sphere_like(seg, true)
}

pub fn unit_pyramid() -> Mesh {
    let mut m = Mesh::default();
    let apex = Vec3::new(0.0, 0.0, 1.0);
    let c = [
        Vec3::new(-0.5, -0.5, 0.0),
        Vec3::new(0.5, -0.5, 0.0),
        Vec3::new(0.5, 0.5, 0.0),
        Vec3::new(-0.5, 0.5, 0.0),
    ];
    for i in 0..4 {
        m.push_flat(c[i], c[(i + 1) % 4], apex);
    }
    m.quad_flat(c[0], c[3], c[2], c[1]);
    m
}

/// Extrudes a 2D profile (in the YZ plane, CCW seen from +X) along X.
fn prism_x(profile: &[Vec2]) -> Mesh {
    let mut m = Mesh::default();
    let n = profile.len();
    let p = |q: Vec2, x: f32| Vec3::new(x, q.x, q.y);
    for i in 0..n {
        let a = profile[i];
        let b = profile[(i + 1) % n];
        // CCW seen from +X: outward normal to the right of a->b when looking from +X.
        m.quad_flat(p(a, -0.5), p(b, -0.5), p(b, 0.5), p(a, 0.5));
    }
    for i in 1..n - 1 {
        m.push_flat(p(profile[0], 0.5), p(profile[i], 0.5), p(profile[i + 1], 0.5));
        m.push_flat(p(profile[0], -0.5), p(profile[i + 1], -0.5), p(profile[i], -0.5));
    }
    fix_orientation(m)
}

/// Makes sure a closed convex-ish mesh has outward faces.
fn fix_orientation(mut m: Mesh) -> Mesh {
    if m.volume() < 0.0 {
        for t in &mut m.tris {
            t.v.swap(1, 2);
            for v in &mut t.v {
                v.n = -v.n;
            }
        }
    }
    m
}

pub fn unit_roof() -> Mesh {
    prism_x(&[Vec2::new(-0.5, 0.0), Vec2::new(0.5, 0.0), Vec2::new(0.0, 1.0)])
}

pub fn unit_wedge() -> Mesh {
    prism_x(&[Vec2::new(-0.5, 0.0), Vec2::new(0.5, 0.0), Vec2::new(-0.5, 1.0)])
}

/// Torus; `thickness` = tube radius relative to the outer radius (0.05..0.95).
pub fn unit_torus(sides: u32, thickness: f32) -> Mesh {
    let n = sides.max(6);
    let k = (n / 2).max(6);
    let t = thickness.clamp(0.05, 0.95);
    let r = t * 0.5 / (1.0 + t); // tube radius
    let big = 0.5 - r;
    let mut m = Mesh::default();
    let pt = |i: u32, j: u32| {
        let u = i as f32 / n as f32 * TAU;
        let v = j as f32 / k as f32 * TAU;
        let c = Vec3::new(u.cos(), u.sin(), 0.0);
        let nrm = c * v.cos() + Vec3::Z * v.sin();
        Vert { p: c * big + nrm * r, n: nrm }
    };
    for i in 0..n {
        for j in 0..k {
            let a = pt(i, j);
            let b = pt(i + 1, j);
            let c = pt(i + 1, j + 1);
            let d = pt(i, j + 1);
            m.push_smooth(a, b, c);
            m.push_smooth(a, c, d);
        }
    }
    fix_orientation(m).fit_unit()
}

/// Tube (ring); `wall` = wall thickness relative to the radius.
pub fn unit_tube(sides: u32, wall: f32) -> Mesh {
    let n = sides.max(3);
    let ro = 0.5;
    let ri = 0.5 * (1.0 - wall.clamp(0.02, 0.98));
    let mut m = Mesh::default();
    let ang = |i: u32| i as f32 / n as f32 * TAU;
    for i in 0..n {
        let (a0, a1) = (ang(i), ang(i + 1));
        let d0 = Vec3::new(a0.cos(), a0.sin(), 0.0);
        let d1 = Vec3::new(a1.cos(), a1.sin(), 0.0);
        let v = |p, n| Vert { p, n };
        let z = Vec3::Z;
        // outer
        m.push_smooth(v(d0 * ro, d0), v(d1 * ro, d1), v(d1 * ro + z, d1));
        m.push_smooth(v(d0 * ro, d0), v(d1 * ro + z, d1), v(d0 * ro + z, d0));
        // inner
        m.push_smooth(v(d1 * ri, -d1), v(d0 * ri, -d0), v(d0 * ri + z, -d0));
        m.push_smooth(v(d1 * ri, -d1), v(d0 * ri + z, -d0), v(d1 * ri + z, -d1));
        // top
        m.quad_flat(d0 * ri + z, d0 * ro + z, d1 * ro + z, d1 * ri + z);
        // bottom
        m.quad_flat(d0 * ri, d1 * ri, d1 * ro, d0 * ro);
    }
    m
}

// ---------------------------------------------------------------------------
// 2D outlines and extrusion

/// A polygon with holes. Outer must be CCW, holes CW (fixed automatically).
pub struct Outline {
    pub outer: Vec<Vec2>,
    pub holes: Vec<Vec<Vec2>>,
}

pub fn signed_area(p: &[Vec2]) -> f32 {
    let mut a = 0.0;
    for i in 0..p.len() {
        let q = p[i];
        let r = p[(i + 1) % p.len()];
        a += q.x * r.y - r.x * q.y;
    }
    a * 0.5
}

fn point_in_poly(pt: Vec2, poly: &[Vec2]) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[j]);
        if (a.y > pt.y) != (b.y > pt.y) && pt.x < (b.x - a.x) * (pt.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Groups loose contours into outlines with holes by containment depth.
pub fn contours_to_outlines(contours: Vec<Vec<Vec2>>) -> Vec<Outline> {
    let contours: Vec<Vec<Vec2>> = contours
        .into_iter()
        .map(dedup_contour)
        .filter(|c| c.len() >= 3 && signed_area(c).abs() > 1e-9)
        .collect();
    let n = contours.len();
    let mut parent: Vec<Option<usize>> = vec![None; n];
    let mut depth = vec![0usize; n];
    for i in 0..n {
        let probe = contours[i][0];
        let mut best: Option<(usize, f32)> = None;
        for j in 0..n {
            if i == j {
                continue;
            }
            if point_in_poly(probe, &contours[j]) {
                depth[i] += 1;
                let a = signed_area(&contours[j]).abs();
                if best.map_or(true, |(_, ba)| a < ba) {
                    best = Some((j, a));
                }
            }
        }
        parent[i] = best.map(|b| b.0);
    }
    let mut outlines: Vec<(usize, Outline)> = Vec::new();
    for i in 0..n {
        if depth[i] % 2 == 0 {
            let mut outer = contours[i].clone();
            if signed_area(&outer) < 0.0 {
                outer.reverse();
            }
            outlines.push((i, Outline { outer, holes: vec![] }));
        }
    }
    for i in 0..n {
        if depth[i] % 2 == 1 {
            if let Some(p) = parent[i] {
                if let Some((_, o)) = outlines.iter_mut().find(|(k, _)| *k == p) {
                    let mut h = contours[i].clone();
                    if signed_area(&h) > 0.0 {
                        h.reverse();
                    }
                    o.holes.push(h);
                }
            }
        }
    }
    outlines.into_iter().map(|(_, o)| o).collect()
}

fn dedup_contour(mut c: Vec<Vec2>) -> Vec<Vec2> {
    c.dedup_by(|a, b| a.distance(*b) < 1e-6);
    while c.len() > 1 && c[0].distance(*c.last().unwrap()) < 1e-6 {
        c.pop();
    }
    c
}

/// Extrudes outlines from z=0 to z=1 and fits the result into the unit box.
pub fn extrude(outlines: &[Outline]) -> Mesh {
    let mut m = Mesh::default();
    for o in outlines {
        let mut flat: Vec<f64> = Vec::new();
        let mut holes_idx = Vec::new();
        let mut all: Vec<Vec2> = Vec::new();
        for p in &o.outer {
            flat.extend([p.x as f64, p.y as f64]);
            all.push(*p);
        }
        for h in &o.holes {
            holes_idx.push(all.len());
            for p in h {
                flat.extend([p.x as f64, p.y as f64]);
                all.push(*p);
            }
        }
        if let Ok(idx) = earcutr::earcut(&flat, &holes_idx, 2) {
            for t in idx.chunks(3) {
                let (mut a, b, mut c) = (all[t[0]], all[t[1]], all[t[2]]);
                if signed_area(&[a, b, c]) < 0.0 {
                    std::mem::swap(&mut a, &mut c);
                }
                let up = |q: Vec2, z: f32| Vec3::new(q.x, q.y, z);
                m.push_flat(up(a, 1.0), up(b, 1.0), up(c, 1.0));
                m.push_flat(up(a, 0.0), up(c, 0.0), up(b, 0.0));
            }
        }
        let mut walls = |c: &Vec<Vec2>| {
            for i in 0..c.len() {
                let a = c[i];
                let b = c[(i + 1) % c.len()];
                let a0 = Vec3::new(a.x, a.y, 0.0);
                let b0 = Vec3::new(b.x, b.y, 0.0);
                m.quad_flat(a0, b0, b0 + Vec3::Z, a0 + Vec3::Z);
            }
        };
        walls(&o.outer);
        for h in &o.holes {
            walls(h);
        }
    }
    m.fit_unit()
}

pub fn regular_polygon(n: u32) -> Vec<Vec2> {
    let n = n.max(3);
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * TAU + PI / 2.0;
            Vec2::new(a.cos(), a.sin())
        })
        .collect()
}

pub fn unit_polygon_prism(n: u32) -> Mesh {
    extrude(&[Outline { outer: regular_polygon(n), holes: vec![] }])
}

pub fn unit_star(points: u32, inner: f32) -> Mesh {
    let n = points.max(3) * 2;
    let outer = (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * TAU + PI / 2.0;
            let r = if i % 2 == 0 { 1.0 } else { inner.clamp(0.1, 0.95) };
            Vec2::new(a.cos() * r, a.sin() * r)
        })
        .collect();
    extrude(&[Outline { outer, holes: vec![] }])
}

pub fn unit_heart() -> Mesh {
    let n = 64;
    let outer: Vec<Vec2> = (0..n)
        .map(|i| {
            let t = i as f32 / n as f32 * TAU;
            let x = 16.0 * t.sin().powi(3);
            let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
            Vec2::new(x, y)
        })
        .collect();
    extrude(&contours_to_outlines(vec![outer]))
}

// ---------------------------------------------------------------------------
// Text

struct OutlineCollector {
    contours: Vec<Vec<Vec2>>,
    cur: Vec<Vec2>,
    offset: Vec2,
    last: Vec2,
}

impl OutlineCollector {
    fn pt(&self, x: f32, y: f32) -> Vec2 {
        Vec2::new(x, y) + self.offset
    }
}

impl ttf_parser::OutlineBuilder for OutlineCollector {
    fn move_to(&mut self, x: f32, y: f32) {
        if self.cur.len() > 2 {
            self.contours.push(std::mem::take(&mut self.cur));
        }
        self.cur.clear();
        let p = self.pt(x, y);
        self.cur.push(p);
        self.last = p;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.pt(x, y);
        self.cur.push(p);
        self.last = p;
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (p0, c, p) = (self.last, self.pt(x1, y1), self.pt(x, y));
        for i in 1..=6 {
            let t = i as f32 / 6.0;
            let q = p0 * (1.0 - t) * (1.0 - t) + c * 2.0 * t * (1.0 - t) + p * t * t;
            self.cur.push(q);
        }
        self.last = p;
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (p0, c1, c2, p) = (self.last, self.pt(x1, y1), self.pt(x2, y2), self.pt(x, y));
        for i in 1..=8 {
            let t = i as f32 / 8.0;
            let u = 1.0 - t;
            let q = p0 * u * u * u + c1 * 3.0 * u * u * t + c2 * 3.0 * u * t * t + p * t * t * t;
            self.cur.push(q);
        }
        self.last = p;
    }
    fn close(&mut self) {
        if self.cur.len() > 2 {
            self.contours.push(std::mem::take(&mut self.cur));
        }
        self.cur.clear();
    }
}

/// Extruded text. Returns the mesh fitted to the unit box and the natural
/// width/height ratio of the text block.
pub fn unit_text(text: &str) -> (Mesh, f32) {
    let face = match ttf_parser::Face::parse(epaint_default_fonts::HACK_REGULAR, 0) {
        Ok(f) => f,
        Err(_) => return (unit_box(), 1.0),
    };
    let upm = face.units_per_em() as f32;
    let line_h = upm * 1.2;
    let mut col = OutlineCollector { contours: vec![], cur: vec![], offset: Vec2::ZERO, last: Vec2::ZERO };
    let text = if text.trim().is_empty() { "?" } else { text };
    for (li, line) in text.lines().enumerate() {
        let mut x = 0.0;
        for ch in line.chars() {
            if let Some(g) = face.glyph_index(ch).or_else(|| face.glyph_index('?')) {
                col.offset = Vec2::new(x, -(li as f32) * line_h);
                face.outline_glyph(g, &mut col);
                x += face.glyph_hor_advance(g).unwrap_or(upm as u16 / 2) as f32;
            }
        }
    }
    let contours = col.contours;
    if contours.is_empty() {
        return (unit_box(), 1.0);
    }
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for c in &contours {
        for p in c {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
    }
    let ext = hi - lo;
    let outlines = contours_to_outlines(contours);
    (extrude(&outlines), ext.x / ext.y.max(1e-6))
}

// ---------------------------------------------------------------------------
// Picking

/// Ray/triangle intersection (Möller–Trumbore). Returns distance along the ray.
pub fn ray_tri(o: Vec3, d: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let e1 = b - a;
    let e2 = c - a;
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let inv = 1.0 / det;
    let s = o - a;
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = d.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = e2.dot(q) * inv;
    (t > 1e-5).then_some(t)
}

// ---------------------------------------------------------------------------
// STL

pub fn write_stl(mesh: &Mesh, path: &std::path::Path) -> std::io::Result<()> {
    let mut out = Vec::with_capacity(84 + mesh.tris.len() * 50);
    let mut header = [0u8; 80];
    let label = b"Exported from ShapeShop 3D (units: mm)";
    header[..label.len()].copy_from_slice(label);
    out.extend_from_slice(&header);
    out.extend_from_slice(&(mesh.tris.len() as u32).to_le_bytes());
    for t in &mesh.tris {
        let (a, b, c) = (t.v[0].p, t.v[1].p, t.v[2].p);
        let n = (b - a).cross(c - a).normalize_or_zero();
        for v in [n, a, b, c] {
            for f in [v.x, v.y, v.z] {
                out.extend_from_slice(&f.to_le_bytes());
            }
        }
        out.extend_from_slice(&[0, 0]);
    }
    std::fs::write(path, out)
}

pub fn read_stl(bytes: &[u8]) -> Option<Mesh> {
    let mut m = Mesh::default();
    let is_ascii = bytes.starts_with(b"solid")
        && std::str::from_utf8(&bytes[..bytes.len().min(1000)]).map_or(false, |s| s.contains("facet"));
    if is_ascii {
        let s = String::from_utf8_lossy(bytes);
        let mut pts = Vec::new();
        for line in s.lines() {
            let l = line.trim();
            if let Some(rest) = l.strip_prefix("vertex") {
                let v: Vec<f32> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                if v.len() == 3 {
                    pts.push(Vec3::new(v[0], v[1], v[2]));
                }
                if pts.len() == 3 {
                    m.push_flat(pts[0], pts[1], pts[2]);
                    pts.clear();
                }
            }
        }
    } else {
        if bytes.len() < 84 {
            return None;
        }
        let n = u32::from_le_bytes(bytes[80..84].try_into().ok()?) as usize;
        if bytes.len() < 84 + n * 50 {
            return None;
        }
        let f = |o: usize| f32::from_le_bytes(bytes[o..o + 4].try_into().unwrap());
        for i in 0..n {
            let o = 84 + i * 50 + 12;
            let v = |k: usize| Vec3::new(f(o + k * 12), f(o + k * 12 + 4), f(o + k * 12 + 8));
            m.push_flat(v(0), v(1), v(2));
        }
    }
    (!m.tris.is_empty()).then_some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn primitives_are_outward() {
        let shapes = [
            ("box", unit_box()),
            ("cyl", unit_cylinder(24, 1.0)),
            ("cone", unit_cylinder(24, 0.0)),
            ("sphere", unit_sphere(24)),
            ("half", unit_half_sphere(24)),
            ("pyr", unit_pyramid()),
            ("roof", unit_roof()),
            ("wedge", unit_wedge()),
            ("torus", unit_torus(24, 0.3)),
            ("tube", unit_tube(24, 0.3)),
            ("hex", unit_polygon_prism(6)),
            ("star", unit_star(5, 0.45)),
            ("heart", unit_heart()),
            ("text", unit_text("Ab8").0),
        ];
        for (name, m) in shapes {
            assert!(m.volume() > 0.0, "{name} volume {}", m.volume());
            let (lo, hi) = m.bounds().unwrap();
            assert!((lo.z).abs() < 1e-3 && (hi.z - 1.0).abs() < 1e-3, "{name} z {lo} {hi}");
        }
    }
}
