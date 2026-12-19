//! Small 2D drawing helpers: view cube, palette pictures, handle icons, labels.

use super::{Camera, ACCENT};
use crate::i18n::{t, Lang};
use crate::scene::{self, Proto};
use eframe::egui::{self, pos2, vec2, Color32, Pos2, Rect, Stroke};
use glam::{Mat3, Mat4, Vec3};

pub(super) struct Thumb {
    tris: Vec<([Pos2; 3], f32)>,
    color: [f32; 3],
    hole: bool,
}

pub(super) fn to_c32(c: [f32; 3]) -> Color32 {
    Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8)
}

pub(super) fn axis_color(axis: usize) -> Color32 {
    [Color32::from_rgb(205, 60, 60), Color32::from_rgb(50, 150, 60), Color32::from_rgb(40, 40, 45)][axis]
}

pub(super) fn rot_icon(painter: &egui::Painter, p: Pos2, col: Color32) {
    painter.circle(p, 10.5, Color32::from_rgba_unmultiplied(255, 255, 255, 230), Stroke::new(1.0, Color32::from_gray(190)));
    let a_start: f32 = -0.4;
    let a_end: f32 = a_start + 4.6;
    let pts: Vec<Pos2> = (0..=16)
        .map(|i| {
            let a = a_start + i as f32 / 16.0 * (a_end - a_start);
            p + vec2(a.cos(), a.sin()) * 6.0
        })
        .collect();
    let end = *pts.last().unwrap();
    painter.add(egui::Shape::line(pts, Stroke::new(2.0, col)));
    let tangent = vec2(-a_end.sin(), a_end.cos());
    let normal = vec2(a_end.cos(), a_end.sin());
    painter.add(egui::Shape::convex_polygon(
        vec![end + tangent * 4.0, end + normal * 3.5 - tangent * 1.0, end - normal * 3.5 - tangent * 1.0],
        col,
        Stroke::NONE,
    ));
}

pub(super) fn dashed(painter: &egui::Painter, a: Pos2, b: Pos2, stroke: Stroke) {
    let len = a.distance(b);
    if len < 1.0 {
        return;
    }
    let n = (len / 6.0).ceil() as usize;
    for i in (0..n).step_by(2) {
        let t0 = i as f32 / n as f32;
        let t1 = ((i + 1) as f32 / n as f32).min(1.0);
        painter.line_segment([a.lerp(b, t0), a.lerp(b, t1)], stroke);
    }
}

pub(super) fn label_box(painter: &egui::Painter, p: Pos2, text: &str) {
    let galley = painter.layout_no_wrap(text.to_string(), egui::FontId::proportional(12.0), Color32::from_gray(20));
    let r = Rect::from_center_size(p, galley.size() + vec2(10.0, 4.0));
    painter.rect(r, 4.0, Color32::from_rgba_unmultiplied(255, 255, 255, 235), Stroke::new(1.0, ACCENT), egui::StrokeKind::Middle);
    painter.galley(r.min + vec2(5.0, 2.0), galley, Color32::from_gray(20));
}

pub(super) fn paint_background(painter: &egui::Painter, rect: Rect) {
    let mut mesh = egui::Mesh::default();
    let top = Color32::from_rgb(250, 251, 253);
    let bottom = Color32::from_rgb(214, 221, 231);
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

// ----- view cube

const CUBE_FACES: [(Vec3, &str); 6] = [
    (Vec3::X, "RIGHT"),
    (Vec3::NEG_X, "LEFT"),
    (Vec3::Y, "BACK"),
    (Vec3::NEG_Y, "FRONT"),
    (Vec3::Z, "TOP"),
    (Vec3::NEG_Z, "BOTTOM"),
];

fn cube_face_quads(view: &Mat3, rect: Rect) -> Vec<(usize, [Pos2; 4], f32)> {
    let c = rect.center();
    let s = rect.width() * 0.29;
    let proj = |p: Vec3| {
        let v = *view * p;
        pos2(c.x + v.x * s, c.y - v.y * s)
    };
    let mut out = Vec::new();
    for (i, (n, _)) in CUBE_FACES.iter().enumerate() {
        let facing = (*view * *n).z;
        if facing <= 0.02 {
            continue;
        }
        let (u, v) = if n.z.abs() > 0.5 { (Vec3::X, Vec3::Y) } else { (n.cross(Vec3::Z), Vec3::Z) };
        let corners = [*n - u - v, *n + u - v, *n + u + v, *n - u + v].map(proj);
        out.push((i, corners, facing));
    }
    out.sort_by(|a, b| a.2.total_cmp(&b.2));
    out
}

pub(super) fn view_cube_face_at(view: &Mat3, rect: Rect, p: Pos2) -> Option<usize> {
    let quads = cube_face_quads(view, rect);
    quads.iter().rev().find(|(_, q, _)| point_in_quad(p, q)).map(|(i, _, _)| *i)
}

fn point_in_quad(p: Pos2, q: &[Pos2; 4]) -> bool {
    let mut sign = 0.0f32;
    for i in 0..4 {
        let a = q[i];
        let b = q[(i + 1) % 4];
        let cr = (b - a).x * (p - a).y - (b - a).y * (p - a).x;
        if cr.abs() < 1e-6 {
            continue;
        }
        if sign == 0.0 {
            sign = cr.signum();
        } else if cr.signum() != sign {
            return false;
        }
    }
    true
}

pub(super) fn paint_view_cube(painter: &egui::Painter, view: &Mat3, rect: Rect, lang: Lang, hover: Option<Pos2>) {
    let hovered = hover.and_then(|p| view_cube_face_at(view, rect, p));
    painter.circle_filled(rect.center(), rect.width() * 0.5, Color32::from_rgba_unmultiplied(255, 255, 255, 110));
    for (i, q, facing) in cube_face_quads(view, rect) {
        let shade = 0.80 + 0.20 * facing;
        let base = if hovered == Some(i) { [0.70, 0.82, 1.0] } else { [0.97, 0.97, 0.98] };
        let col = Color32::from_rgb((base[0] * shade * 255.0) as u8, (base[1] * shade * 255.0) as u8, (base[2] * shade * 255.0) as u8);
        painter.add(egui::Shape::convex_polygon(q.to_vec(), col, Stroke::new(1.0, Color32::from_gray(120))));
        if facing > 0.35 {
            let center = pos2((q[0].x + q[2].x) * 0.5, (q[0].y + q[2].y) * 0.5);
            let size = 8.5 + 2.5 * facing;
            painter.text(center, egui::Align2::CENTER_CENTER, t(lang, CUBE_FACES[i].1), egui::FontId::proportional(size), Color32::from_gray(60));
        }
    }
    let o = rect.left_bottom() + vec2(4.0, -4.0);
    for (axis, col) in [(Vec3::X, Color32::from_rgb(210, 60, 60)), (Vec3::Y, Color32::from_rgb(60, 160, 70)), (Vec3::Z, Color32::from_rgb(50, 100, 220))] {
        let v = *view * axis;
        painter.line_segment([o, o + vec2(v.x, -v.y) * 14.0], Stroke::new(2.0, col));
    }
}

// ----- palette pictures (drawn once with a tiny software renderer)

pub(super) fn make_thumb(p: Proto) -> Thumb {
    let s = p.make(0);
    let mesh = scene::unit_mesh_for(&s.kind);
    let size = s.size / s.size.max_element();
    let m = Mat4::from_scale(size) * Mat4::from_translation(Vec3::new(0.0, 0.0, -0.5));
    let mesh = mesh.transformed(&m);
    let cam = Camera { target: Vec3::ZERO, yaw: -115f32.to_radians(), pitch: 30f32.to_radians(), dist: 3.0, ortho: true };
    let view = cam.view();
    let fwd = (cam.target - cam.eye()).normalize();
    let light = Vec3::new(0.35, -0.55, 1.0).normalize();
    let mut tris: Vec<([Pos2; 3], f32, f32)> = Vec::new();
    for t in &mesh.tris {
        let n = (t.v[1].p - t.v[0].p).cross(t.v[2].p - t.v[0].p).normalize_or_zero();
        if n.dot(fwd) >= 0.0 {
            continue;
        }
        let pts = t.v.map(|v| {
            let q = view.transform_point3(v.p);
            pos2(q.x, -q.y)
        });
        let depth = t.v.iter().map(|v| view.transform_point3(v.p).z).sum::<f32>() / 3.0;
        let shade = 0.45 + 0.45 * n.dot(light).max(0.0) + 0.2 * (-n.dot(fwd)).max(0.0);
        tris.push((pts, depth, shade));
    }
    tris.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut lo = pos2(f32::MAX, f32::MAX);
    let mut hi = pos2(f32::MIN, f32::MIN);
    for (pts, _, _) in &tris {
        for p in pts {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
    }
    let ext = (hi - lo).max_elem().max(1e-6);
    let mid = lo + (hi - lo) * 0.5;
    let tris = tris
        .into_iter()
        .map(|(pts, _, sh)| (pts.map(|p| pos2((p.x - mid.x) / ext, (p.y - mid.y) / ext)), sh))
        .collect();
    Thumb { tris, color: s.display_color(), hole: s.hole }
}

pub(super) fn draw_thumb(painter: &egui::Painter, th: &Thumb, rect: Rect) {
    let mut mesh = egui::Mesh::default();
    let c = rect.center();
    let s = rect.width().min(rect.height());
    for (pts, shade) in &th.tris {
        let col = th.color;
        let a = if th.hole { 170 } else { 255 };
        let k = shade.min(1.15);
        let cc = Color32::from_rgba_unmultiplied(
            (col[0] * k * 255.0).min(255.0) as u8,
            (col[1] * k * 255.0).min(255.0) as u8,
            (col[2] * k * 255.0).min(255.0) as u8,
            a,
        );
        let i = mesh.vertices.len() as u32;
        for p in pts {
            mesh.colored_vertex(pos2(c.x + p.x * s, c.y + p.y * s), cc);
        }
        mesh.add_triangle(i, i + 1, i + 2);
    }
    painter.add(egui::Shape::mesh(mesh));
    if th.hole {
        let r = Rect::from_center_size(c, vec2(s, s) * 0.95);
        let st = Stroke::new(1.0, Color32::from_gray(150));
        dashed(painter, r.left_top(), r.right_top(), st);
        dashed(painter, r.right_top(), r.right_bottom(), st);
        dashed(painter, r.right_bottom(), r.left_bottom(), st);
        dashed(painter, r.left_bottom(), r.left_top(), st);
    }
}
