//! The design: shapes with position, rotation, size, colour, hole flag and groups.

use crate::csg;
use crate::geom::{self, Mesh};
use glam::{EulerRot, Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Kind {
    Box,
    Cylinder { sides: u32 },
    Sphere { sides: u32 },
    Cone { sides: u32, top: f32 },
    Pyramid,
    Roof,
    Wedge,
    HalfSphere { sides: u32 },
    Torus { sides: u32, thickness: f32 },
    Tube { sides: u32, wall: f32 },
    Polygon { sides: u32 },
    Star { points: u32, inner: f32 },
    Heart,
    Text { text: String },
    /// An imported STL, stored as flat xyz triangles in the unit box.
    Imported { name: String, tris: Arc<Vec<f32>> },
    Group { children: Vec<Shape>, base_pos: Vec3, base_size: Vec3 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shape {
    pub id: u64,
    pub kind: Kind,
    pub pos: Vec3,
    pub rot: Quat,
    pub size: Vec3,
    #[serde(default)]
    pub mirror: bool,
    pub color: [f32; 3],
    pub hole: bool,
    #[serde(default)]
    pub multicolor: bool,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(skip)]
    pub mesh: Option<Arc<Mesh>>,
}

pub const PALETTE: [[f32; 3]; 12] = [
    [0.86, 0.22, 0.20], // red
    [0.96, 0.55, 0.13], // orange
    [0.98, 0.80, 0.18], // yellow
    [0.40, 0.73, 0.25], // green
    [0.13, 0.60, 0.55], // teal
    [0.20, 0.50, 0.86], // blue
    [0.45, 0.33, 0.78], // purple
    [0.90, 0.45, 0.70], // pink
    [0.55, 0.36, 0.22], // brown
    [0.95, 0.95, 0.95], // white
    [0.55, 0.57, 0.60], // grey
    [0.15, 0.15, 0.17], // black
];

pub const HOLE_COLOR: [f32; 3] = [0.55, 0.58, 0.62];

/// The palette entries shown on the right, in order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Proto {
    BoxHole,
    CylinderHole,
    Box,
    Cylinder,
    Sphere,
    Cone,
    Pyramid,
    Roof,
    Wedge,
    HalfSphere,
    Torus,
    Tube,
    Polygon,
    Star,
    Heart,
    Text,
}

impl Proto {
    pub const ALL: [Proto; 16] = [
        Proto::BoxHole,
        Proto::CylinderHole,
        Proto::Box,
        Proto::Cylinder,
        Proto::Sphere,
        Proto::Cone,
        Proto::Pyramid,
        Proto::Roof,
        Proto::Wedge,
        Proto::HalfSphere,
        Proto::Torus,
        Proto::Tube,
        Proto::Polygon,
        Proto::Star,
        Proto::Heart,
        Proto::Text,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Proto::BoxHole => "Box hole",
            Proto::CylinderHole => "Cylinder hole",
            Proto::Box => "Box",
            Proto::Cylinder => "Cylinder",
            Proto::Sphere => "Sphere",
            Proto::Cone => "Cone",
            Proto::Pyramid => "Pyramid",
            Proto::Roof => "Roof",
            Proto::Wedge => "Wedge",
            Proto::HalfSphere => "Half sphere",
            Proto::Torus => "Torus",
            Proto::Tube => "Tube",
            Proto::Polygon => "Polygon",
            Proto::Star => "Star",
            Proto::Heart => "Heart",
            Proto::Text => "Text",
        }
    }

    pub fn make(self, id: u64) -> Shape {
        let (kind, size, color, hole) = match self {
            Proto::BoxHole => (Kind::Box, Vec3::splat(20.0), HOLE_COLOR, true),
            Proto::CylinderHole => (Kind::Cylinder { sides: 32 }, Vec3::splat(20.0), HOLE_COLOR, true),
            Proto::Box => (Kind::Box, Vec3::splat(20.0), PALETTE[0], false),
            Proto::Cylinder => (Kind::Cylinder { sides: 32 }, Vec3::splat(20.0), PALETTE[1], false),
            Proto::Sphere => (Kind::Sphere { sides: 32 }, Vec3::splat(20.0), PALETTE[5], false),
            Proto::Cone => (Kind::Cone { sides: 32, top: 0.0 }, Vec3::splat(20.0), PALETTE[6], false),
            Proto::Pyramid => (Kind::Pyramid, Vec3::splat(20.0), PALETTE[2], false),
            Proto::Roof => (Kind::Roof, Vec3::splat(20.0), PALETTE[3], false),
            Proto::Wedge => (Kind::Wedge, Vec3::splat(20.0), PALETTE[4], false),
            Proto::HalfSphere => (Kind::HalfSphere { sides: 32 }, Vec3::new(20.0, 20.0, 10.0), PALETTE[7], false),
            Proto::Torus => (Kind::Torus { sides: 32, thickness: 0.35 }, Vec3::new(20.0, 20.0, 5.2), PALETTE[5], false),
            Proto::Tube => (Kind::Tube { sides: 32, wall: 0.25 }, Vec3::splat(20.0), PALETTE[1], false),
            Proto::Polygon => (Kind::Polygon { sides: 6 }, Vec3::new(20.0, 17.3, 10.0), PALETTE[4], false),
            Proto::Star => (Kind::Star { points: 5, inner: 0.45 }, Vec3::new(20.0, 19.0, 5.0), PALETTE[2], false),
            Proto::Heart => (Kind::Heart, Vec3::new(20.0, 18.0, 5.0), PALETTE[0], false),
            Proto::Text => {
                let (_, ratio) = geom::unit_text("Text");
                (Kind::Text { text: "Text".into() }, Vec3::new(10.0 * ratio, 10.0, 3.0), PALETTE[0], false)
            }
        };
        Shape {
            id,
            kind,
            pos: Vec3::ZERO,
            rot: Quat::IDENTITY,
            size,
            mirror: false,
            color,
            hole,
            multicolor: false,
            locked: false,
            hidden: false,
            mesh: None,
        }
    }
}

pub fn unit_mesh_for(kind: &Kind) -> Mesh {
    match kind {
        Kind::Box => geom::unit_box(),
        Kind::Cylinder { sides } => geom::unit_cylinder(*sides, 1.0),
        Kind::Sphere { sides } => geom::unit_sphere(*sides),
        Kind::Cone { sides, top } => geom::unit_cylinder(*sides, *top),
        Kind::Pyramid => geom::unit_pyramid(),
        Kind::Roof => geom::unit_roof(),
        Kind::Wedge => geom::unit_wedge(),
        Kind::HalfSphere { sides } => geom::unit_half_sphere(*sides),
        Kind::Torus { sides, thickness } => geom::unit_torus(*sides, *thickness),
        Kind::Tube { sides, wall } => geom::unit_tube(*sides, *wall),
        Kind::Polygon { sides } => geom::unit_polygon_prism(*sides),
        Kind::Star { points, inner } => geom::unit_star(*points, *inner),
        Kind::Heart => geom::unit_heart(),
        Kind::Text { text } => geom::unit_text(text).0,
        Kind::Imported { tris, .. } => {
            let mut m = Mesh::default();
            for t in tris.chunks(9) {
                let v = |k: usize| Vec3::new(t[k * 3], t[k * 3 + 1], t[k * 3 + 2]);
                m.push_flat(v(0), v(1), v(2));
            }
            m
        }
        Kind::Group { children, base_pos, base_size } => group_mesh(children, *base_pos, *base_size),
    }
}

fn group_mesh(children: &[Shape], base_pos: Vec3, base_size: Vec3) -> Mesh {
    let mut solids = Vec::new();
    let mut holes = Vec::new();
    for c in children {
        if c.hidden {
            continue;
        }
        let m = c.world_mesh();
        if c.hole {
            holes.push(m);
        } else {
            solids.push(m);
        }
    }
    let combined = if solids.is_empty() { csg::union_meshes(holes) } else { csg::combine(solids, holes) };
    let norm = Mat4::from_scale(base_size.max(Vec3::splat(1e-6)).recip()) * Mat4::from_translation(-base_pos);
    combined.transformed(&norm)
}

impl Shape {
    pub fn is_group(&self) -> bool {
        matches!(self.kind, Kind::Group { .. })
    }

    pub fn matrix(&self) -> Mat4 {
        let m = Mat4::from_scale_rotation_translation(self.size, self.rot, self.pos);
        if self.mirror {
            m * Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0))
        } else {
            m
        }
    }

    /// Sets position/rotation/size/mirror from an affine matrix (shear is dropped).
    pub fn set_matrix(&mut self, m: Mat4) {
        let mut m = m;
        self.mirror = glam::Mat3::from_mat4(m).determinant() < 0.0;
        if self.mirror {
            m *= Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
        }
        let (s, r, t) = m.to_scale_rotation_translation();
        self.size = s.abs().max(Vec3::splat(0.01));
        self.rot = r.normalize();
        self.pos = t;
    }

    pub fn unit_mesh(&mut self) -> Arc<Mesh> {
        if self.mesh.is_none() {
            if let Kind::Group { children, .. } = &mut self.kind {
                for c in children.iter_mut() {
                    c.unit_mesh();
                }
            }
            self.mesh = Some(Arc::new(unit_mesh_for(&self.kind)));
        }
        self.mesh.clone().unwrap()
    }

    pub fn cached_unit_mesh(&self) -> Arc<Mesh> {
        match &self.mesh {
            Some(m) => m.clone(),
            None => Arc::new(unit_mesh_for(&self.kind)),
        }
    }

    pub fn display_color(&self) -> [f32; 3] {
        if self.hole {
            HOLE_COLOR
        } else {
            self.color
        }
    }

    /// The shape's triangles in world space with their colours.
    pub fn world_mesh(&self) -> Mesh {
        let m = self.cached_unit_mesh().transformed(&self.matrix());
        if self.is_group() && self.multicolor && !self.hole {
            m
        } else {
            m.with_color(self.display_color())
        }
    }

    pub fn invalidate(&mut self) {
        self.mesh = None;
    }

    pub fn world_bounds(&self) -> (Vec3, Vec3) {
        let mesh = self.cached_unit_mesh();
        let m = self.matrix();
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for t in &mesh.tris {
            for v in &t.v {
                let p = m.transform_point3(v.p);
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
        if lo.x > hi.x {
            (self.pos, self.pos)
        } else {
            (lo, hi)
        }
    }

    pub fn euler_deg(&self) -> Vec3 {
        let (x, y, z) = self.rot.to_euler(EulerRot::XYZ);
        let r = |v: f32| (v.to_degrees() * 100.0).round() / 100.0 + 0.0;
        Vec3::new(r(x), r(y), r(z))
    }

    pub fn set_euler_deg(&mut self, e: Vec3) {
        self.rot = Quat::from_euler(EulerRot::XYZ, e.x.to_radians(), e.y.to_radians(), e.z.to_radians());
    }

    /// Ray hit distance against the world mesh.
    pub fn ray_hit(&self, o: Vec3, d: Vec3) -> Option<f32> {
        // Transform ray to unit space for speed.
        let m = self.matrix();
        let inv = m.inverse();
        let lo = inv.transform_point3(o);
        let ld = inv.transform_vector3(d);
        // Quick reject against the unit box (slightly padded, groups may exceed it slightly).
        if !ray_box(lo, ld, Vec3::new(-0.51, -0.51, -0.01), Vec3::new(0.51, 0.51, 1.01)) {
            return None;
        }
        let mesh = self.cached_unit_mesh();
        let mut best: Option<f32> = None;
        for t in &mesh.tris {
            if let Some(s) = geom::ray_tri(lo, ld, t.v[0].p, t.v[1].p, t.v[2].p) {
                if best.map_or(true, |b| s < b) {
                    best = Some(s);
                }
            }
        }
        // The parameter is the same in both spaces because the ray is mapped linearly.
        best
    }
}

fn ray_box(o: Vec3, d: Vec3, lo: Vec3, hi: Vec3) -> bool {
    let inv = d.recip();
    let t0 = (lo - o) * inv;
    let t1 = (hi - o) * inv;
    let tmin = t0.min(t1);
    let tmax = t0.max(t1);
    let enter = tmin.x.max(tmin.y).max(tmin.z);
    let exit = tmax.x.min(tmax.y).min(tmax.z);
    exit >= enter.max(0.0)
}

/// Bounding box of several shapes.
pub fn bounds_of<'a>(shapes: impl Iterator<Item = &'a Shape>) -> Option<(Vec3, Vec3)> {
    let mut out: Option<(Vec3, Vec3)> = None;
    for s in shapes {
        let (lo, hi) = s.world_bounds();
        out = Some(match out {
            None => (lo, hi),
            Some((a, b)) => (a.min(lo), b.max(hi)),
        });
    }
    out
}

/// Makes a group out of shapes (they keep their world placement).
pub fn make_group(children: Vec<Shape>, id: u64) -> Shape {
    let (lo, hi) = bounds_of(children.iter()).unwrap_or((Vec3::ZERO, Vec3::ONE));
    let base_pos = Vec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, lo.z);
    let base_size = (hi - lo).max(Vec3::splat(0.01));
    let solids: Vec<&Shape> = children.iter().filter(|c| !c.hole).collect();
    let all_holes = solids.is_empty();
    let first = solids.first().map(|s| s.color).unwrap_or(HOLE_COLOR);
    let same = solids.iter().all(|s| s.color == first && !(s.is_group() && s.multicolor));
    let mut g = Shape {
        id,
        kind: Kind::Group { children, base_pos, base_size },
        pos: base_pos,
        rot: Quat::IDENTITY,
        size: base_size,
        mirror: false,
        color: first,
        hole: all_holes,
        multicolor: !same && !all_holes,
        locked: false,
        hidden: false,
        mesh: None,
    };
    g.unit_mesh();
    g
}

/// Splits a group back into its parts, placed where the group is now.
pub fn ungroup(g: &Shape) -> Vec<Shape> {
    let Kind::Group { children, base_pos, base_size } = &g.kind else {
        return vec![g.clone()];
    };
    let gm = g.matrix()
        * Mat4::from_scale(base_size.max(Vec3::splat(1e-6)).recip())
        * Mat4::from_translation(-*base_pos);
    children
        .iter()
        .map(|c| {
            let mut c = c.clone();
            let m = gm * c.matrix();
            c.set_matrix(m);
            c
        })
        .collect()
}

#[derive(Serialize, Deserialize)]
pub struct DesignFile {
    pub format: String,
    pub version: u32,
    pub plane: [f32; 2],
    pub shapes: Vec<Shape>,
}
