//! The editor window: toolbar, 3D workspace, shape library and inspector.

mod draw;
mod frame;
mod ui;
mod viewport;

use crate::geom::{self, Mesh};
use crate::i18n::{t, Lang};
use crate::render::{Renderer, SceneGpu};
use crate::scene::{self, DesignFile, Kind, Proto, Shape, PALETTE};
use eframe::egui::{self, pos2, Pos2, Rect};
use glam::{Mat4, Quat, Vec3};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use draw::{make_thumb, Thumb};

const FOV: f32 = 0.785; // 45 degrees
const ACCENT: egui::Color32 = egui::Color32::from_rgb(38, 120, 220);
const CLIP_PREFIX: &str = "SHAPESHOP3D:";

// ---------------------------------------------------------------------------
// Camera and screen mapping

#[derive(Clone, Copy)]
struct Camera {
    target: Vec3,
    yaw: f32,
    pitch: f32,
    dist: f32,
    ortho: bool,
}

impl Camera {
    fn home() -> Camera {
        Camera { target: Vec3::ZERO, yaw: -115f32.to_radians(), pitch: 38f32.to_radians(), dist: 330.0, ortho: false }
    }
    fn eye(&self) -> Vec3 {
        self.target
            + self.dist * Vec3::new(self.pitch.cos() * self.yaw.cos(), self.pitch.cos() * self.yaw.sin(), self.pitch.sin())
    }
    fn view(&self) -> Mat4 {
        Mat4::look_at_rh(self.eye(), self.target, Vec3::Z)
    }
    fn proj(&self, aspect: f32) -> Mat4 {
        if self.ortho {
            let h = self.dist * (FOV * 0.5).tan();
            Mat4::orthographic_rh_gl(-h * aspect, h * aspect, -h, h, -20000.0, 20000.0)
        } else {
            Mat4::perspective_rh_gl(FOV, aspect, (self.dist * 0.01).max(0.05), self.dist * 20.0 + 3000.0)
        }
    }
}

#[derive(Clone, Copy)]
struct View {
    rect: Rect,
    vp: Mat4,
    inv: Mat4,
    eye: Vec3,
}

impl View {
    fn new(cam: &Camera, rect: Rect) -> View {
        let aspect = rect.width() / rect.height().max(1.0);
        let vp = cam.proj(aspect) * cam.view();
        View { rect, vp, inv: vp.inverse(), eye: cam.eye() }
    }
    fn project(&self, p: Vec3) -> Option<Pos2> {
        let c = self.vp * p.extend(1.0);
        if c.w <= 1e-5 {
            return None;
        }
        let n = c.truncate() / c.w;
        Some(pos2(
            self.rect.left() + (n.x + 1.0) * 0.5 * self.rect.width(),
            self.rect.top() + (1.0 - n.y) * 0.5 * self.rect.height(),
        ))
    }
    fn ray(&self, s: Pos2) -> (Vec3, Vec3) {
        let nx = (s.x - self.rect.left()) / self.rect.width() * 2.0 - 1.0;
        let ny = 1.0 - (s.y - self.rect.top()) / self.rect.height() * 2.0;
        let a = self.inv.project_point3(Vec3::new(nx, ny, -1.0));
        let b = self.inv.project_point3(Vec3::new(nx, ny, 1.0));
        (a, (b - a).normalize_or_zero())
    }
}

fn ray_plane(o: Vec3, d: Vec3, p: Vec3, n: Vec3) -> Option<Vec3> {
    let den = d.dot(n);
    if den.abs() < 1e-6 {
        return None;
    }
    let t = (p - o).dot(n) / den;
    (t > 0.0).then(|| o + d * t)
}

/// Parameter along the line p + a*s closest to the ray o + d*t.
fn line_param(p: Vec3, a: Vec3, o: Vec3, d: Vec3) -> Option<f32> {
    let w = p - o;
    let aa = a.dot(a);
    let b = a.dot(d);
    let c = d.dot(d);
    let dd = a.dot(w);
    let e = d.dot(w);
    let den = aa * c - b * b;
    (den.abs() > 1e-6).then(|| (b * e - c * dd) / den)
}

fn snap_to(v: f32, step: f32) -> f32 {
    if step <= 0.0 {
        v
    } else {
        (v / step).round() * step
    }
}

// ---------------------------------------------------------------------------
// Interaction state

#[derive(Clone, Copy, PartialEq, Debug)]
enum Handle {
    Corner(i8, i8),
    Edge(usize, i8),
    Top,
    Lift,
    Rotate(usize),
}

enum Drag {
    None,
    Orbit,
    Pan,
    BoxSelect { start: Pos2 },
    Move { plane_z: f32, start_hit: Vec3, starts: Vec<(u64, Vec3)>, delta: Vec3 },
    Lift { anchor: Vec3, s0: f32, starts: Vec<(u64, Vec3)>, delta: f32 },
    Resize { handle: Handle, start: Shape, anchor: Vec3 },
    Rotate { axis: usize, center: Vec3, radius: f32, a0: f32, starts: Vec<(u64, Vec3, Quat)>, angle: f32 },
    ViewCube,
}

struct Shot {
    path: PathBuf,
    requested: bool,
    result: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
}

pub struct App {
    shapes: Vec<Shape>,
    sel: Vec<u64>,
    next_id: u64,
    undo: Vec<Vec<Shape>>,
    redo: Vec<Vec<Shape>>,
    cam: Camera,
    snap: f32,
    plane: [f32; 2],
    lang: Lang,
    drag: Drag,
    placing: Option<Proto>,
    palette_drag: bool,
    clipboard: Vec<Shape>,
    path: Option<PathBuf>,
    saved_fp: u64,
    renderer: Option<Arc<Mutex<Renderer>>>,
    gpu: Arc<SceneGpu>,
    gpu_fp: u64,
    thumbs: Vec<Thumb>,
    shot: Option<Shot>,
    frame: u64,
    confirm_new: bool,
    edit_session: bool,
    toast: Option<(String, f64)>,
    hover_handle: Option<Handle>,
    slicer_path: Option<PathBuf>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<PathBuf>, open_file: Option<PathBuf>) -> App {
        ui::apply_style(&cc.egui_ctx);
        let renderer = cc.gl.as_ref().and_then(|gl| Renderer::new(gl)).map(|r| Arc::new(Mutex::new(r)));

        let mut app = App {
            shapes: Vec::new(),
            sel: Vec::new(),
            next_id: 1,
            undo: Vec::new(),
            redo: Vec::new(),
            cam: Camera::home(),
            snap: 1.0,
            plane: [200.0, 200.0],
            lang: Lang::En,
            drag: Drag::None,
            placing: None,
            palette_drag: false,
            clipboard: Vec::new(),
            path: None,
            saved_fp: 0,
            renderer,
            gpu: Arc::new(SceneGpu::default()),
            gpu_fp: u64::MAX,
            thumbs: Proto::ALL.iter().map(|p| make_thumb(*p)).collect(),
            shot: screenshot.map(|path| Shot { path, requested: false, result: Arc::new(Mutex::new(None)) }),
            frame: 0,
            confirm_new: false,
            edit_session: false,
            toast: None,
            hover_handle: None,
            slicer_path: None,
        };

        if app.shot.is_some() {
            app.sample_scene();
            if let Ok(l) = std::env::var("SHAPESHOP_LANG") {
                app.lang = Lang::from_code(&l);
            }
        } else if let Some(storage) = cc.storage {
            if let Some(l) = storage.get_string("lang") {
                app.lang = Lang::from_code(&l);
            }
            if let Some(p) = storage.get_string("slicer").filter(|p| !p.is_empty()) {
                app.slicer_path = Some(PathBuf::from(p));
            }
            if let Some(s) = storage.get_string("snap").and_then(|s| s.parse().ok()) {
                app.snap = s;
            }
            if let Some(json) = storage.get_string("design") {
                if let Ok(d) = serde_json::from_str::<DesignFile>(&json) {
                    app.load_design(d);
                }
            }
            if let Some(p) = storage.get_string("path") {
                if !p.is_empty() && !app.shapes.is_empty() {
                    app.path = Some(PathBuf::from(p));
                }
            }
        }
        if let Some(f) = open_file {
            app.open_path(&f);
        }
        app.saved_fp = app.design_fp();
        app
    }

    fn tr(&self, s: &'static str) -> &'static str {
        t(self.lang, s)
    }

    fn new_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    fn renumber(&mut self, s: &mut Shape) {
        s.id = self.new_id();
        if let Kind::Group { children, .. } = &mut s.kind {
            let mut kids = std::mem::take(children);
            for c in &mut kids {
                self.renumber(c);
            }
            if let Kind::Group { children, .. } = &mut s.kind {
                *children = kids;
            }
        }
    }

    /// A small example design used for the check picture.
    fn sample_scene(&mut self) {
        let add = |app: &mut App, p: Proto, pos: Vec3, size: Vec3, color: Option<[f32; 3]>| -> u64 {
            let id = app.new_id();
            let mut s = p.make(id);
            s.pos = pos;
            s.size = size;
            if let Some(c) = color {
                s.color = c;
            }
            app.shapes.push(s);
            id
        };
        add(self, Proto::Box, Vec3::new(-45.0, 15.0, 0.0), Vec3::new(36.0, 30.0, 22.0), Some(PALETTE[0]));
        add(self, Proto::Roof, Vec3::new(-45.0, 15.0, 22.0), Vec3::new(36.0, 34.0, 16.0), Some(PALETTE[3]));
        // A mug: cylinder with a cylinder hole, grouped.
        let a = add(self, Proto::Cylinder, Vec3::new(30.0, 35.0, 0.0), Vec3::new(30.0, 30.0, 30.0), Some(PALETTE[5]));
        let b = add(self, Proto::CylinderHole, Vec3::new(30.0, 35.0, 3.0), Vec3::new(24.0, 24.0, 30.0), None);
        self.sel = vec![a, b];
        self.group_selection();
        add(self, Proto::Torus, Vec3::new(60.0, -20.0, 0.0), Vec3::new(26.0, 26.0, 7.0), Some(PALETTE[1]));
        let t = add(self, Proto::Text, Vec3::new(-15.0, -60.0, 0.0), Vec3::new(60.0, 14.0, 4.0), Some(PALETTE[6]));
        if let Some(s) = self.find_mut(t) {
            s.kind = Kind::Text { text: "Hello".into() };
            let (_, r) = geom::unit_text("Hello");
            s.size.x = s.size.y * r;
            s.invalidate();
        }
        let sp = add(self, Proto::Star, Vec3::new(5.0, -15.0, 0.0), Vec3::new(30.0, 28.5, 8.0), Some(PALETTE[2]));
        self.sel = vec![sp];
        self.undo.clear();
    }

    // ----- design bookkeeping

    fn find(&self, id: u64) -> Option<&Shape> {
        self.shapes.iter().find(|s| s.id == id)
    }
    fn find_mut(&mut self, id: u64) -> Option<&mut Shape> {
        self.shapes.iter_mut().find(|s| s.id == id)
    }
    fn is_sel(&self, id: u64) -> bool {
        self.sel.contains(&id)
    }
    fn selected(&self) -> impl Iterator<Item = &Shape> {
        self.shapes.iter().filter(|s| self.sel.contains(&s.id))
    }

    fn push_undo(&mut self) {
        self.undo.push(self.shapes.clone());
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
    fn do_undo(&mut self) {
        if let Some(s) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.shapes, s));
            self.clean_selection();
        }
    }
    fn do_redo(&mut self) {
        if let Some(s) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.shapes, s));
            self.clean_selection();
        }
    }
    fn clean_selection(&mut self) {
        let ids: Vec<u64> = self.shapes.iter().map(|s| s.id).collect();
        self.sel.retain(|i| ids.contains(i));
    }

    fn ensure_meshes(&mut self) {
        for s in &mut self.shapes {
            s.unit_mesh();
        }
    }

    fn design_fp(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for s in &self.shapes {
            hash_shape(s, &mut h);
        }
        h.finish()
    }

    fn design_file(&self) -> DesignFile {
        DesignFile { format: "shapeshop3d".into(), version: 1, plane: self.plane, shapes: self.shapes.clone() }
    }

    fn load_design(&mut self, d: DesignFile) {
        self.shapes = d.shapes;
        self.plane = d.plane;
        self.sel.clear();
        self.undo.clear();
        self.redo.clear();
        fn max_id(s: &Shape) -> u64 {
            let mut m = s.id;
            if let Kind::Group { children, .. } = &s.kind {
                for c in children {
                    m = m.max(max_id(c));
                }
            }
            m
        }
        self.next_id = self.shapes.iter().map(max_id).max().unwrap_or(0) + 1;
        self.ensure_meshes();
    }

    fn open_path(&mut self, p: &std::path::Path) {
        match std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<DesignFile>(&s).ok()) {
            Some(d) => {
                self.load_design(d);
                self.path = Some(p.to_path_buf());
                self.saved_fp = self.design_fp();
                self.fit_view(false);
            }
            None => self.notify(self.tr("Could not open this file.")),
        }
    }

    fn notify(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), 0.0));
    }

    // ----- file commands

    fn cmd_new(&mut self) {
        self.push_undo();
        self.shapes.clear();
        self.sel.clear();
        self.path = None;
        self.saved_fp = self.design_fp();
        self.cam = Camera::home();
    }

    fn cmd_open(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter(self.tr("ShapeShop design"), &["s3d", "json"]).pick_file() {
            self.open_path(&p);
        }
    }

    fn cmd_save(&mut self, save_as: bool) {
        let path = match (&self.path, save_as) {
            (Some(p), false) => Some(p.clone()),
            _ => rfd::FileDialog::new()
                .add_filter(self.tr("ShapeShop design"), &["s3d"])
                .set_file_name("design.s3d")
                .save_file(),
        };
        if let Some(mut p) = path {
            if p.extension().is_none() {
                p.set_extension("s3d");
            }
            let json = serde_json::to_string(&self.design_file()).unwrap_or_default();
            match std::fs::write(&p, json) {
                Ok(_) => {
                    self.path = Some(p);
                    self.saved_fp = self.design_fp();
                    self.notify(self.tr("Saved."));
                }
                Err(_) => self.notify(self.tr("Could not save the file.")),
            }
        }
    }

    fn export_mesh(&self, only_selection: bool) -> Mesh {
        let mut mesh = Mesh::default();
        for s in &self.shapes {
            if s.hidden || s.hole || (only_selection && !self.sel.contains(&s.id)) {
                continue;
            }
            mesh.append(s.world_mesh());
        }
        mesh
    }

    fn cmd_export(&mut self, only_selection: bool) {
        let mesh = self.export_mesh(only_selection);
        if mesh.tris.is_empty() {
            self.notify(self.tr("Nothing to export: add a solid shape first."));
            return;
        }
        if let Some(mut p) = rfd::FileDialog::new().add_filter("STL", &["stl"]).set_file_name("design.stl").save_file() {
            if p.extension().is_none() {
                p.set_extension("stl");
            }
            match geom::write_stl(&mesh, &p) {
                Ok(_) => self.notify(self.tr("Exported for 3D printing.")),
                Err(_) => self.notify(self.tr("Could not save the file.")),
            }
        }
    }

    /// Exports the solid shapes to a temporary STL and opens it in PrusaSlicer.
    fn cmd_send_to_slicer(&mut self, choose_location: bool) {
        if choose_location {
            if let Some(p) = rfd::FileDialog::new().set_title(self.tr("Where is PrusaSlicer installed?")).pick_file() {
                self.slicer_path = Some(p);
            } else {
                return;
            }
        }
        let mesh = self.export_mesh(false);
        if mesh.tris.is_empty() {
            self.notify(self.tr("Nothing to export: add a solid shape first."));
            return;
        }
        let dir = std::env::temp_dir().join("shapeshop3d");
        let _ = std::fs::create_dir_all(&dir);
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "design".into());
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let file = dir.join(format!("{name}-{stamp}.stl"));
        if geom::write_stl(&mesh, &file).is_err() {
            self.notify(self.tr("Could not save the file."));
            return;
        }
        if crate::slicer::open_in_prusaslicer(&file, self.slicer_path.as_deref()) {
            self.notify(self.tr("Sent to PrusaSlicer."));
        } else if !choose_location {
            self.notify(self.tr("PrusaSlicer was not found. Please show where it is installed."));
            self.cmd_send_to_slicer(true);
        } else {
            self.notify(self.tr("PrusaSlicer could not be started."));
        }
    }

    fn cmd_import(&mut self) {
        let Some(p) = rfd::FileDialog::new().add_filter("STL", &["stl"]).pick_file() else {
            return;
        };
        let Some(mesh) = std::fs::read(&p).ok().and_then(|b| geom::read_stl(&b)) else {
            self.notify(self.tr("Could not open this file."));
            return;
        };
        let (lo, hi) = mesh.bounds().unwrap_or((Vec3::ZERO, Vec3::ONE));
        let unit = mesh.fit_unit();
        let mut flat = Vec::with_capacity(unit.tris.len() * 9);
        for t in &unit.tris {
            for v in &t.v {
                flat.extend([v.p.x, v.p.y, v.p.z]);
            }
        }
        self.push_undo();
        let id = self.new_id();
        let mut s = Proto::Box.make(id);
        s.kind = Kind::Imported {
            name: p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
            tris: Arc::new(flat),
        };
        s.size = (hi - lo).max(Vec3::splat(0.1));
        s.color = PALETTE[10];
        s.invalidate();
        self.shapes.push(s);
        self.sel = vec![id];
    }

    // ----- edit commands

    fn cmd_delete(&mut self) {
        if self.sel.is_empty() {
            return;
        }
        self.push_undo();
        let sel = self.sel.clone();
        self.shapes.retain(|s| !sel.contains(&s.id) || s.locked);
        self.clean_selection();
    }

    fn cmd_duplicate(&mut self) {
        if self.sel.is_empty() {
            return;
        }
        self.push_undo();
        let mut copies: Vec<Shape> = self.selected().cloned().collect();
        for c in &mut copies {
            self.renumber(c);
            c.locked = false;
        }
        self.sel = copies.iter().map(|c| c.id).collect();
        self.shapes.extend(copies);
    }

    fn cmd_copy(&mut self, ctx: &egui::Context) {
        self.clipboard = self.selected().cloned().collect();
        if !self.clipboard.is_empty() {
            if let Ok(json) = serde_json::to_string(&self.clipboard) {
                ctx.copy_text(format!("{CLIP_PREFIX}{json}"));
            }
        }
    }

    fn cmd_paste(&mut self, text: Option<&str>) {
        let mut items = self.clipboard.clone();
        if let Some(t) = text.and_then(|t| t.strip_prefix(CLIP_PREFIX)) {
            if let Ok(v) = serde_json::from_str::<Vec<Shape>>(t) {
                items = v;
            }
        }
        if items.is_empty() {
            return;
        }
        self.push_undo();
        let off = Vec3::new(10.0, 10.0, 0.0);
        for c in &mut items {
            self.renumber(c);
            c.pos += off;
            c.locked = false;
        }
        self.clipboard = items.clone();
        self.sel = items.iter().map(|c| c.id).collect();
        self.shapes.extend(items);
        self.ensure_meshes();
    }

    fn group_selection(&mut self) {
        let parts: Vec<Shape> = self.selected().filter(|s| !s.hidden).cloned().collect();
        if parts.len() < 2 {
            self.notify(self.tr("Select two or more shapes to group them."));
            return;
        }
        self.push_undo();
        let idx = self.shapes.iter().position(|s| self.sel.contains(&s.id)).unwrap_or(0);
        let ids: Vec<u64> = parts.iter().map(|p| p.id).collect();
        self.shapes.retain(|s| !ids.contains(&s.id));
        let id = self.new_id();
        let g = scene::make_group(parts, id);
        self.shapes.insert(idx.min(self.shapes.len()), g);
        self.sel = vec![id];
    }

    fn ungroup_selection(&mut self) {
        let groups: Vec<Shape> = self.selected().filter(|s| s.is_group()).cloned().collect();
        if groups.is_empty() {
            return;
        }
        self.push_undo();
        let mut new_sel = Vec::new();
        for g in groups {
            let Some(idx) = self.shapes.iter().position(|s| s.id == g.id) else { continue };
            self.shapes.remove(idx);
            let mut kids = scene::ungroup(&g);
            for (k, c) in kids.iter_mut().enumerate() {
                self.renumber(c);
                new_sel.push(c.id);
                self.shapes.insert(idx + k, c.clone());
            }
        }
        self.sel = new_sel;
        self.ensure_meshes();
    }

    fn editable_sel(&self) -> Vec<u64> {
        self.selected().filter(|s| !s.locked).map(|s| s.id).collect()
    }

    fn align(&mut self, axis: usize, mode: i32) {
        let ids = self.editable_sel();
        let Some((lo, hi)) = scene::bounds_of(self.selected()) else { return };
        if ids.len() < 2 {
            return;
        }
        self.push_undo();
        for id in ids {
            let s = self.find_mut(id).unwrap();
            let (a, b) = s.world_bounds();
            let d = match mode {
                -1 => lo[axis] - a[axis],
                0 => (lo[axis] + hi[axis]) * 0.5 - (a[axis] + b[axis]) * 0.5,
                _ => hi[axis] - b[axis],
            };
            s.pos[axis] += d;
        }
    }

    fn mirror(&mut self, axis: usize) {
        let ids = self.editable_sel();
        let Some((lo, hi)) = scene::bounds_of(self.selected()) else { return };
        if ids.is_empty() {
            return;
        }
        self.push_undo();
        let c = (lo + hi) * 0.5;
        let mut sc = Vec3::ONE;
        sc[axis] = -1.0;
        let refl = Mat4::from_translation(c) * Mat4::from_scale(sc) * Mat4::from_translation(-c);
        for id in ids {
            let s = self.find_mut(id).unwrap();
            let m = refl * s.matrix();
            s.set_matrix(m);
        }
    }

    fn drop_to_plane(&mut self) {
        let ids = self.editable_sel();
        if ids.is_empty() {
            return;
        }
        self.push_undo();
        for id in ids {
            let s = self.find_mut(id).unwrap();
            let (a, _) = s.world_bounds();
            s.pos.z -= a.z;
        }
    }

    fn nudge(&mut self, d: Vec3) {
        let ids = self.editable_sel();
        if ids.is_empty() {
            return;
        }
        if !self.edit_session {
            self.push_undo();
            self.edit_session = true;
        }
        for id in ids {
            if let Some(s) = self.find_mut(id) {
                s.pos += d;
            }
        }
    }

    fn set_hole(&mut self, hole: bool) {
        let ids = self.editable_sel();
        if ids.is_empty() {
            return;
        }
        self.push_undo();
        for id in ids {
            self.find_mut(id).unwrap().hole = hole;
        }
    }

    fn set_color(&mut self, c: [f32; 3]) {
        let ids = self.editable_sel();
        if ids.is_empty() {
            return;
        }
        self.push_undo();
        for id in ids {
            let s = self.find_mut(id).unwrap();
            s.color = c;
            s.hole = false;
            s.multicolor = false;
        }
    }

    fn fit_view(&mut self, only_sel: bool) {
        let b = if only_sel && !self.sel.is_empty() {
            scene::bounds_of(self.selected())
        } else {
            scene::bounds_of(self.shapes.iter().filter(|s| !s.hidden))
        };
        let (lo, hi) = b.unwrap_or((
            Vec3::new(-self.plane[0] * 0.5, -self.plane[1] * 0.5, 0.0),
            Vec3::new(self.plane[0] * 0.5, self.plane[1] * 0.5, 0.0),
        ));
        let r = ((hi - lo).length() * 0.5).max(10.0);
        self.cam.target = (lo + hi) * 0.5;
        self.cam.dist = r / (FOV * 0.5).sin() * 1.1;
    }

    fn place(&mut self, proto: Proto, at: Vec3) {
        self.push_undo();
        let id = self.new_id();
        let mut s = proto.make(id);
        s.pos = at;
        s.unit_mesh();
        self.shapes.push(s);
        self.sel = vec![id];
    }

    /// Where a new shape would land for a given screen point.
    fn placement_point(&self, view: &View, p: Pos2) -> Option<Vec3> {
        let (o, d) = view.ray(p);
        if let Some((i, t)) = self.pick(o, d) {
            let mut hit = o + d * t;
            let (_, hi) = self.shapes[i].world_bounds();
            hit.z = hit.z.min(hi.z);
            hit.x = snap_to(hit.x, self.snap);
            hit.y = snap_to(hit.y, self.snap);
            return Some(hit);
        }
        ray_plane(o, d, Vec3::ZERO, Vec3::Z).map(|h| Vec3::new(snap_to(h.x, self.snap), snap_to(h.y, self.snap), 0.0))
    }

    fn pick(&self, o: Vec3, d: Vec3) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for (i, s) in self.shapes.iter().enumerate() {
            if s.hidden {
                continue;
            }
            if let Some(t) = s.ray_hit(o, d) {
                if best.map_or(true, |b| t < b.1) {
                    best = Some((i, t));
                }
            }
        }
        best
    }
}

fn hash_shape(s: &Shape, h: &mut impl Hasher) {
    s.id.hash(h);
    for v in s.pos.to_array().iter().chain(s.size.to_array().iter()).chain(s.rot.to_array().iter()).chain(s.color.iter()) {
        v.to_bits().hash(h);
    }
    (s.hole, s.mirror, s.multicolor, s.hidden, s.locked).hash(h);
    match &s.mesh {
        Some(m) => (Arc::as_ptr(m) as usize).hash(h),
        None => 0usize.hash(h),
    }
    if let Kind::Text { text } = &s.kind {
        text.hash(h);
    }
}
