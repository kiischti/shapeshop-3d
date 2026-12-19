//! Constructive solid geometry with BSP trees (after the classic csg.js
//! algorithm). Used to merge solids and cut holes when shapes are grouped.

use crate::geom::{Mesh, Tri, Vert};
use glam::{DVec3, Vec3};

const EPS: f64 = 1e-5;

#[derive(Clone, Copy)]
struct V {
    p: DVec3,
    n: DVec3,
}

impl V {
    fn lerp(&self, o: &V, t: f64) -> V {
        V { p: self.p.lerp(o.p, t), n: self.n.lerp(o.n, t) }
    }
    fn flip(&mut self) {
        self.n = -self.n;
    }
}

#[derive(Clone, Copy)]
struct Plane {
    n: DVec3,
    w: f64,
}

impl Plane {
    fn from_points(a: DVec3, b: DVec3, c: DVec3) -> Option<Plane> {
        let n = (b - a).cross(c - a);
        let len = n.length();
        if len < 1e-12 {
            return None;
        }
        let n = n / len;
        Some(Plane { n, w: n.dot(a) })
    }
    fn flip(&mut self) {
        self.n = -self.n;
        self.w = -self.w;
    }
}

#[derive(Clone)]
struct Poly {
    v: Vec<V>,
    plane: Plane,
    color: [f32; 3],
}

impl Poly {
    fn flip(&mut self) {
        self.v.reverse();
        for v in &mut self.v {
            v.flip();
        }
        self.plane.flip();
    }
}

const COPLANAR: u8 = 0;
const FRONT: u8 = 1;
const BACK: u8 = 2;
const SPANNING: u8 = 3;

fn split_polygon(
    plane: &Plane,
    poly: &Poly,
    cop_front: &mut Vec<Poly>,
    cop_back: &mut Vec<Poly>,
    front: &mut Vec<Poly>,
    back: &mut Vec<Poly>,
) {
    let mut ptype = 0u8;
    let mut types = Vec::with_capacity(poly.v.len());
    for v in &poly.v {
        let t = plane.n.dot(v.p) - plane.w;
        let ty = if t < -EPS {
            BACK
        } else if t > EPS {
            FRONT
        } else {
            COPLANAR
        };
        ptype |= ty;
        types.push(ty);
    }
    match ptype {
        COPLANAR => {
            if plane.n.dot(poly.plane.n) > 0.0 {
                cop_front.push(poly.clone())
            } else {
                cop_back.push(poly.clone())
            }
        }
        FRONT => front.push(poly.clone()),
        BACK => back.push(poly.clone()),
        _ => {
            let mut f = Vec::new();
            let mut b = Vec::new();
            let n = poly.v.len();
            for i in 0..n {
                let j = (i + 1) % n;
                let (ti, tj) = (types[i], types[j]);
                let (vi, vj) = (poly.v[i], poly.v[j]);
                if ti != BACK {
                    f.push(vi);
                }
                if ti != FRONT {
                    b.push(vi);
                }
                if (ti | tj) == SPANNING {
                    let t = (plane.w - plane.n.dot(vi.p)) / plane.n.dot(vj.p - vi.p);
                    let v = vi.lerp(&vj, t);
                    f.push(v);
                    b.push(v);
                }
            }
            if f.len() >= 3 {
                front.push(Poly { v: f, plane: poly.plane, color: poly.color });
            }
            if b.len() >= 3 {
                back.push(Poly { v: b, plane: poly.plane, color: poly.color });
            }
        }
    }
}

#[derive(Default)]
struct Node {
    plane: Option<Plane>,
    front: Option<Box<Node>>,
    back: Option<Box<Node>>,
    polys: Vec<Poly>,
}

impl Node {
    fn new(polys: Vec<Poly>) -> Node {
        let mut n = Node::default();
        n.build(polys);
        n
    }

    fn invert(&mut self) {
        for p in &mut self.polys {
            p.flip();
        }
        if let Some(pl) = &mut self.plane {
            pl.flip();
        }
        if let Some(f) = &mut self.front {
            f.invert();
        }
        if let Some(b) = &mut self.back {
            b.invert();
        }
        std::mem::swap(&mut self.front, &mut self.back);
    }

    fn clip_polygons(&self, polys: Vec<Poly>) -> Vec<Poly> {
        let Some(plane) = self.plane else {
            return polys;
        };
        let mut front = Vec::new();
        let mut back = Vec::new();
        for p in &polys {
            let mut cf = Vec::new();
            let mut cb = Vec::new();
            split_polygon(&plane, p, &mut cf, &mut cb, &mut front, &mut back);
            front.extend(cf);
            back.extend(cb);
        }
        let front = match &self.front {
            Some(f) => f.clip_polygons(front),
            None => front,
        };
        let back = match &self.back {
            Some(b) => b.clip_polygons(back),
            None => Vec::new(),
        };
        let mut out = front;
        out.extend(back);
        out
    }

    fn clip_to(&mut self, other: &Node) {
        self.polys = other.clip_polygons(std::mem::take(&mut self.polys));
        if let Some(f) = &mut self.front {
            f.clip_to(other);
        }
        if let Some(b) = &mut self.back {
            b.clip_to(other);
        }
    }

    fn all_polygons(&self, out: &mut Vec<Poly>) {
        out.extend(self.polys.iter().cloned());
        if let Some(f) = &self.front {
            f.all_polygons(out);
        }
        if let Some(b) = &self.back {
            b.all_polygons(out);
        }
    }

    fn build(&mut self, polys: Vec<Poly>) {
        if polys.is_empty() {
            return;
        }
        let plane = *self.plane.get_or_insert(polys[0].plane);
        let mut front = Vec::new();
        let mut back = Vec::new();
        let mut cf = Vec::new();
        let mut cb = Vec::new();
        for p in &polys {
            split_polygon(&plane, p, &mut cf, &mut cb, &mut front, &mut back);
        }
        self.polys.extend(cf);
        self.polys.extend(cb);
        if !front.is_empty() {
            self.front.get_or_insert_with(Default::default).build(front);
        }
        if !back.is_empty() {
            self.back.get_or_insert_with(Default::default).build(back);
        }
    }
}

fn to_polys(m: &Mesh) -> Vec<Poly> {
    m.tris
        .iter()
        .filter_map(|t| {
            let v: Vec<V> = t
                .v
                .iter()
                .map(|v| V { p: v.p.as_dvec3(), n: v.n.as_dvec3() })
                .collect();
            let plane = Plane::from_points(v[0].p, v[1].p, v[2].p)?;
            Some(Poly { v, plane, color: t.color })
        })
        .collect()
}

fn to_mesh(polys: Vec<Poly>) -> Mesh {
    let mut m = Mesh::default();
    for p in polys {
        let cv = |v: &V| Vert { p: v.p.as_vec3(), n: v.n.as_vec3().normalize_or_zero() };
        for i in 1..p.v.len() - 1 {
            let (a, b, c) = (cv(&p.v[0]), cv(&p.v[i]), cv(&p.v[i + 1]));
            if (b.p - a.p).cross(c.p - a.p).length_squared() < 1e-14 {
                continue;
            }
            m.tris.push(Tri { v: [a, b, c], color: p.color });
        }
    }
    m
}

fn boxes_overlap(a: Option<(Vec3, Vec3)>, b: Option<(Vec3, Vec3)>) -> bool {
    match (a, b) {
        (Some((alo, ahi)), Some((blo, bhi))) => {
            let e = 1e-4;
            alo.x <= bhi.x + e
                && blo.x <= ahi.x + e
                && alo.y <= bhi.y + e
                && blo.y <= ahi.y + e
                && alo.z <= bhi.z + e
                && blo.z <= ahi.z + e
        }
        _ => false,
    }
}

fn union2(a: &Mesh, b: &Mesh) -> Mesh {
    if !boxes_overlap(a.bounds(), b.bounds()) {
        let mut m = a.clone();
        m.append(b.clone());
        return m;
    }
    let mut na = Node::new(to_polys(a));
    let mut nb = Node::new(to_polys(b));
    na.clip_to(&nb);
    nb.clip_to(&na);
    nb.invert();
    nb.clip_to(&na);
    nb.invert();
    let mut polys = Vec::new();
    nb.all_polygons(&mut polys);
    na.build(polys);
    let mut out = Vec::new();
    na.all_polygons(&mut out);
    to_mesh(out)
}

fn subtract2(a: &Mesh, b: &Mesh) -> Mesh {
    if !boxes_overlap(a.bounds(), b.bounds()) {
        return a.clone();
    }
    let mut na = Node::new(to_polys(a));
    let mut nb = Node::new(to_polys(b));
    na.invert();
    na.clip_to(&nb);
    nb.clip_to(&na);
    nb.invert();
    nb.clip_to(&na);
    nb.invert();
    let mut polys = Vec::new();
    nb.all_polygons(&mut polys);
    na.build(polys);
    na.invert();
    let mut out = Vec::new();
    na.all_polygons(&mut out);
    to_mesh(out)
}

fn union_all(meshes: Vec<Mesh>) -> Mesh {
    let mut acc = Mesh::default();
    for m in meshes {
        acc = if acc.tris.is_empty() { m } else { union2(&acc, &m) };
    }
    acc
}

/// Union of all solids minus all holes. Runs on a thread with a large
/// stack because the BSP recursion can get deep.
pub fn combine(solids: Vec<Mesh>, holes: Vec<Mesh>) -> Mesh {
    let job = move || {
        let solid = union_all(solids);
        let mut result = solid;
        for h in holes {
            result = subtract2(&result, &h);
        }
        result
    };
    std::thread::Builder::new()
        .stack_size(512 * 1024 * 1024)
        .spawn(job)
        .ok()
        .and_then(|h| h.join().ok())
        .unwrap_or_default()
}

/// Union of meshes (used for hole-only groups).
pub fn union_meshes(meshes: Vec<Mesh>) -> Mesh {
    combine(meshes, vec![])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::*;
    use glam::Mat4;
    #[test]
    fn box_minus_cylinder() {
        let b = unit_box().transformed(&Mat4::from_scale(Vec3::splat(20.0)));
        let c = unit_cylinder(24, 1.0)
            .transformed(&(Mat4::from_translation(Vec3::new(0.0, 0.0, -1.0)) * Mat4::from_scale(Vec3::new(10.0, 10.0, 30.0))));
        let r = combine(vec![b.clone()], vec![c]);
        let v = r.volume();
        assert!(v > 6000.0 && v < 7000.0, "volume {v}");
        let u = combine(vec![b.clone(), b.transformed(&Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0)))], vec![]);
        assert!((u.volume() - 12000.0).abs() < 1.0, "union {}", u.volume());
    }
}
