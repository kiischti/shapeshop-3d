//! The 3D workspace: mouse handling, handles, drawing.

use super::draw::*;
use super::*;
use crate::render::push_vert;
use eframe::egui::{vec2, Color32, Sense, Stroke};

impl App {
    fn build_gpu(&mut self, ghost: Option<(Proto, Vec3)>) {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for s in &self.shapes {
            hash_shape(s, &mut h);
        }
        self.plane[0].to_bits().hash(&mut h);
        self.plane[1].to_bits().hash(&mut h);
        if let Some((p, at)) = ghost {
            (p as u32).hash(&mut h);
            for v in at.to_array() {
                v.to_bits().hash(&mut h);
            }
        }
        let fp = h.finish();
        if fp == self.gpu_fp {
            return;
        }
        self.gpu_fp = fp;
        let mut g = SceneGpu { version: self.gpu.version.wrapping_add(1), ..Default::default() };

        for s in &self.shapes {
            if s.hidden {
                continue;
            }
            let m = s.world_mesh();
            let (buf, alpha) = if s.hole { (&mut g.transparent, 0.42) } else { (&mut g.opaque, 1.0) };
            for tri in &m.tris {
                let c = [tri.color[0], tri.color[1], tri.color[2], alpha];
                for v in &tri.v {
                    push_vert(buf, v.p, v.n, c);
                }
            }
        }
        if let Some((p, at)) = ghost {
            let mut s = p.make(0);
            s.pos = at;
            let m = s.world_mesh();
            let col = s.display_color();
            for tri in &m.tris {
                for v in &tri.v {
                    push_vert(&mut g.transparent, v.p, v.n, [col[0], col[1], col[2], 0.5]);
                }
            }
        }

        // Workplane and grid (1 mm lines, stronger every 10 mm)
        let (w, l) = (self.plane[0] * 0.5, self.plane[1] * 0.5);
        let pc = [0.80, 0.87, 0.96, 0.90];
        let q = [Vec3::new(-w, -l, 0.0), Vec3::new(w, -l, 0.0), Vec3::new(w, l, 0.0), Vec3::new(-w, l, 0.0)];
        for i in [0, 1, 2, 0, 2, 3] {
            push_vert(&mut g.plane, q[i], Vec3::Z, pc);
        }
        let minor = [0.62, 0.72, 0.86, 0.55];
        let major = [0.36, 0.52, 0.76, 0.85];
        let z = 0.02;
        let mut line = |a: Vec3, b: Vec3, c: [f32; 4]| {
            push_vert(&mut g.lines, a, Vec3::Z, c);
            push_vert(&mut g.lines, b, Vec3::Z, c);
        };
        let mut x = -w.floor();
        while x <= w + 1e-3 {
            let c = if (x.round() as i64) % 10 == 0 { major } else { minor };
            line(Vec3::new(x, -l, z), Vec3::new(x, l, z), c);
            x += 1.0;
        }
        let mut y = -l.floor();
        while y <= l + 1e-3 {
            let c = if (y.round() as i64) % 10 == 0 { major } else { minor };
            line(Vec3::new(-w, y, z), Vec3::new(w, y, z), c);
            y += 1.0;
        }
        let border = [0.20, 0.38, 0.66, 1.0];
        for i in 0..4 {
            line(q[i] + Vec3::Z * z, q[(i + 1) % 4] + Vec3::Z * z, border);
        }
        self.gpu = Arc::new(g);
    }

    fn handles(&self, view: &View) -> Vec<(Handle, Pos2)> {
        let mut out = Vec::new();
        if !matches!(self.drag, Drag::None) || self.placing.is_some() {
            return out;
        }
        let sel: Vec<&Shape> = self.selected().filter(|s| !s.hidden).collect();
        if sel.is_empty() || sel.iter().any(|s| s.locked) {
            return out;
        }
        if sel.len() == 1 {
            let s = sel[0];
            let m = s.matrix();
            let w = |x: f32, y: f32, z: f32| view.project(m.transform_point3(Vec3::new(x, y, z)));
            for (sx, sy) in [(-1i8, -1i8), (1, -1), (1, 1), (-1, 1)] {
                if let Some(p) = w(sx as f32 * 0.5, sy as f32 * 0.5, 0.0) {
                    out.push((Handle::Corner(sx, sy), p));
                }
            }
            for sg in [-1i8, 1] {
                if let Some(p) = w(sg as f32 * 0.5, 0.0, 0.0) {
                    out.push((Handle::Edge(0, sg), p));
                }
                if let Some(p) = w(0.0, sg as f32 * 0.5, 0.0) {
                    out.push((Handle::Edge(1, sg), p));
                }
            }
            if let Some(p) = w(0.0, 0.0, 1.0) {
                out.push((Handle::Top, p));
            }
        }
        let (lo, hi) = scene::bounds_of(sel.iter().copied()).unwrap();
        let c = (lo + hi) * 0.5;
        if let Some(p) = view.project(Vec3::new(c.x, c.y, hi.z)) {
            out.push((Handle::Lift, p + vec2(0.0, -34.0)));
        }
        for axis in 0..3 {
            if let Some(p) = rot_handle_pos(axis, lo, hi, view) {
                out.push((Handle::Rotate(axis), p));
            }
        }
        out
    }

    fn start_handle_drag(&mut self, h: Handle, view: &View, pointer: Pos2) {
        let sel: Vec<Shape> = self.selected().cloned().collect();
        if sel.is_empty() {
            return;
        }
        let (lo, hi) = scene::bounds_of(sel.iter()).unwrap();
        let c = (lo + hi) * 0.5;
        let (o, d) = view.ray(pointer);
        self.push_undo();
        match h {
            Handle::Lift => {
                let anchor = Vec3::new(c.x, c.y, hi.z);
                let s0 = line_param(anchor, Vec3::Z, o, d).unwrap_or(0.0);
                self.drag = Drag::Lift { anchor, s0, starts: sel.iter().map(|s| (s.id, s.pos)).collect(), delta: 0.0 };
            }
            Handle::Rotate(axis) => {
                let n = axis_vec(axis);
                let hit = ray_plane(o, d, c, n).or_else(|| ray_plane(o, -d, c, n)).unwrap_or(c + Vec3::X);
                let a0 = plane_angle(axis, hit - c);
                let radius = (hi - lo).length() * 0.5 + 6.0;
                self.drag = Drag::Rotate {
                    axis,
                    center: c,
                    radius,
                    a0,
                    starts: sel.iter().map(|s| (s.id, s.pos, s.rot)).collect(),
                    angle: 0.0,
                };
            }
            _ => {
                let s = sel[0].clone();
                let m = s.matrix();
                let local = match h {
                    Handle::Corner(sx, sy) => Vec3::new(sx as f32 * 0.5, sy as f32 * 0.5, 0.0),
                    Handle::Edge(0, sg) => Vec3::new(sg as f32 * 0.5, 0.0, 0.0),
                    Handle::Edge(_, sg) => Vec3::new(0.0, sg as f32 * 0.5, 0.0),
                    _ => Vec3::new(0.0, 0.0, 1.0),
                };
                let anchor = m.transform_point3(local);
                self.drag = Drag::Resize { handle: h, start: s, anchor };
            }
        }
    }

    fn update_resize(&mut self, handle: Handle, start: &Shape, anchor: Vec3, o: Vec3, d: Vec3, uniform: bool) {
        let rot = start.rot;
        let ax = rot * Vec3::X;
        let ay = rot * Vec3::Y;
        let az = rot * Vec3::Z;
        let snap = self.snap;
        let min = 0.1;
        let mut ns = start.size;
        let mut npos = start.pos;
        match handle {
            Handle::Corner(sx, sy) => {
                if let Some(hit) = ray_plane(o, d, anchor, az).or_else(|| ray_plane(o, -d, anchor, az)) {
                    let delta = hit - anchor;
                    let dx = delta.dot(ax * sx as f32);
                    let dy = delta.dot(ay * sy as f32);
                    let mut nx = snap_to(start.size.x + dx, snap).max(min);
                    let mut ny = snap_to(start.size.y + dy, snap).max(min);
                    if uniform {
                        let f = (nx / start.size.x).max(ny / start.size.y);
                        nx = start.size.x * f;
                        ny = start.size.y * f;
                        ns.z = start.size.z * f;
                    }
                    ns.x = nx;
                    ns.y = ny;
                    npos = start.pos
                        + ax * (sx as f32 * (nx - start.size.x) * 0.5)
                        + ay * (sy as f32 * (ny - start.size.y) * 0.5);
                }
            }
            Handle::Edge(axis, sg) => {
                let a = if axis == 0 { ax } else { ay } * sg as f32;
                if let Some(s) = line_param(anchor, a, o, d) {
                    let n = snap_to(start.size[axis] + s, snap).max(min);
                    if uniform {
                        ns = start.size * (n / start.size[axis]);
                    } else {
                        ns[axis] = n;
                    }
                    npos = start.pos + a * ((n - start.size[axis]) * 0.5);
                }
            }
            Handle::Top => {
                if let Some(s) = line_param(anchor, az, o, d) {
                    let n = snap_to(start.size.z + s, snap).max(min);
                    if uniform {
                        ns = start.size * (n / start.size.z);
                    } else {
                        ns.z = n;
                    }
                }
            }
            _ => {}
        }
        if let Some(sh) = self.find_mut(start.id) {
            sh.size = ns;
            sh.pos = npos;
        }
    }

    fn on_primary_drag_start(&mut self, view: &View, handles: &[(Handle, Pos2)], start: Pos2, cube_rect: Rect, mods: egui::Modifiers) {
        if cube_rect.contains(start) {
            self.drag = Drag::ViewCube;
            return;
        }
        if self.placing.is_some() {
            return; // placing happens on click
        }
        if let Some(h) = handle_at(handles, start) {
            self.start_handle_drag(h, view, start);
            return;
        }
        let (o, d) = view.ray(start);
        let Some((i, t)) = self.pick(o, d) else {
            self.drag = Drag::BoxSelect { start };
            return;
        };
        let id = self.shapes[i].id;
        if !self.is_sel(id) {
            if mods.shift {
                self.sel.push(id);
            } else {
                self.sel = vec![id];
            }
        }
        if self.selected().any(|s| s.locked) {
            return;
        }
        self.push_undo();
        if mods.alt {
            // Alt-drag leaves a copy behind.
            let mut copies: Vec<Shape> = self.selected().cloned().collect();
            for c in &mut copies {
                self.renumber(c);
            }
            self.shapes.extend(copies);
        }
        let hit = o + d * t;
        self.drag = Drag::Move {
            plane_z: hit.z,
            start_hit: hit,
            starts: self.selected().map(|s| (s.id, s.pos)).collect(),
            delta: Vec3::ZERO,
        };
    }

    fn on_drag_update(&mut self, view: &View, p: Pos2, mods: egui::Modifiers) {
        let (o, d) = view.ray(p);
        let snap = self.snap;
        let drag = std::mem::replace(&mut self.drag, Drag::None);
        self.drag = match drag {
            Drag::Move { plane_z, start_hit, starts, delta } => {
                let mut dl = delta;
                if let Some(h) = ray_plane(o, d, Vec3::new(0.0, 0.0, plane_z), Vec3::Z) {
                    let lim = self.plane[0].max(self.plane[1]) * 3.0;
                    let v = (h - start_hit).clamp(Vec3::splat(-lim), Vec3::splat(lim));
                    dl = Vec3::new(snap_to(v.x, snap), snap_to(v.y, snap), 0.0);
                    for (id, p0) in &starts {
                        if let Some(s) = self.find_mut(*id) {
                            s.pos = *p0 + dl;
                        }
                    }
                }
                Drag::Move { plane_z, start_hit, starts, delta: dl }
            }
            Drag::Lift { anchor, s0, starts, delta } => {
                let mut dz = delta;
                if let Some(s) = line_param(anchor, Vec3::Z, o, d) {
                    dz = snap_to(s - s0, snap);
                    for (id, p0) in &starts {
                        if let Some(sh) = self.find_mut(*id) {
                            sh.pos.z = p0.z + dz;
                        }
                    }
                }
                Drag::Lift { anchor, s0, starts, delta: dz }
            }
            Drag::Resize { handle, start, anchor } => {
                self.update_resize(handle, &start, anchor, o, d, mods.shift);
                Drag::Resize { handle, start, anchor }
            }
            Drag::Rotate { axis, center, radius, a0, starts, angle } => {
                let n = axis_vec(axis);
                let mut ang = angle;
                if let Some(h) = ray_plane(o, d, center, n).or_else(|| ray_plane(o, -d, center, n)) {
                    let a = plane_angle(axis, h - center) - a0;
                    let step = if mods.shift { 1f32 } else { 15f32 }.to_radians();
                    ang = (a / step).round() * step;
                    let q = Quat::from_axis_angle(n, ang);
                    for (id, p0, r0) in &starts {
                        if let Some(s) = self.find_mut(*id) {
                            s.pos = center + q * (*p0 - center);
                            s.rot = (q * *r0).normalize();
                        }
                    }
                }
                Drag::Rotate { axis, center, radius, a0, starts, angle: ang }
            }
            other => other,
        };
    }

    fn on_click(&mut self, view: &View, p: Pos2, cube_rect: Rect, mods: egui::Modifiers) {
        if cube_rect.contains(p) {
            if let Some(face) = view_cube_face_at(&cube_view(&self.cam), cube_rect, p) {
                let (yaw, pitch) = match face {
                    0 => (0.0f32, 0.0f32),
                    1 => (180f32.to_radians(), 0.0),
                    2 => (90f32.to_radians(), 0.0),
                    3 => (-90f32.to_radians(), 0.0),
                    4 => (-90f32.to_radians(), 89.5f32.to_radians()),
                    _ => (-90f32.to_radians(), -89.5f32.to_radians()),
                };
                self.cam.yaw = yaw;
                self.cam.pitch = pitch;
            }
            return;
        }
        if let Some(proto) = self.placing {
            if let Some(at) = self.placement_point(view, p) {
                self.place(proto, at);
            }
            self.placing = None;
            return;
        }
        let (o, d) = view.ray(p);
        match self.pick(o, d) {
            Some((i, _)) => {
                let id = self.shapes[i].id;
                if mods.shift || mods.command {
                    if let Some(k) = self.sel.iter().position(|x| *x == id) {
                        self.sel.remove(k);
                    } else {
                        self.sel.push(id);
                    }
                } else {
                    self.sel = vec![id];
                }
            }
            None => {
                if !mods.shift {
                    self.sel.clear();
                }
            }
        }
    }

    pub(super) fn viewport(&mut self, ui: &mut egui::Ui) {
        let rect = ui.available_rect_before_wrap();
        let resp = ui.allocate_rect(rect, Sense::click_and_drag());
        let view = View::new(&self.cam, rect);
        let pointer = ui.ctx().pointer_latest_pos();
        let hover = resp.hover_pos();
        let mods = ui.input(|i| i.modifiers);

        let handles = self.handles(&view);
        self.hover_handle = hover.and_then(|p| handle_at(&handles, p));
        let cube_rect = Rect::from_min_size(rect.min + vec2(14.0, 14.0), vec2(96.0, 96.0));

        // ---- mouse input
        if resp.drag_started_by(egui::PointerButton::Primary) {
            let start = ui.input(|i| i.pointer.press_origin()).or(hover).unwrap_or(rect.center());
            self.on_primary_drag_start(&view, &handles, start, cube_rect, mods);
        }
        if resp.drag_started_by(egui::PointerButton::Secondary) {
            self.drag = if mods.shift { Drag::Pan } else { Drag::Orbit };
        }
        if resp.drag_started_by(egui::PointerButton::Middle) {
            self.drag = Drag::Pan;
        }

        if resp.dragged() {
            let delta = resp.drag_delta();
            match &self.drag {
                Drag::Orbit | Drag::ViewCube => {
                    self.cam.yaw -= delta.x * 0.008;
                    self.cam.pitch = (self.cam.pitch + delta.y * 0.008).clamp(-1.55, 1.55);
                }
                Drag::Pan => {
                    let scale = self.cam.dist * (FOV * 0.5).tan() * 2.0 / rect.height();
                    let fwd = (self.cam.target - self.cam.eye()).normalize();
                    let right = fwd.cross(Vec3::Z).normalize_or_zero();
                    let up = right.cross(fwd);
                    self.cam.target += (-right * delta.x + up * delta.y) * scale;
                }
                _ => {
                    if let Some(p) = pointer {
                        self.on_drag_update(&view, p, mods);
                    }
                }
            }
        }

        let mut box_rect: Option<Rect> = None;
        if let Drag::BoxSelect { start } = self.drag {
            if let Some(p) = pointer {
                box_rect = Some(Rect::from_two_pos(start, p));
            }
        }

        if resp.drag_stopped() || (!ui.input(|i| i.pointer.any_down()) && !matches!(self.drag, Drag::None)) {
            if let (Drag::BoxSelect { .. }, Some(r)) = (&self.drag, box_rect) {
                let inside: Vec<u64> = self
                    .shapes
                    .iter()
                    .filter(|s| !s.hidden)
                    .filter(|s| {
                        let (lo, hi) = s.world_bounds();
                        view.project((lo + hi) * 0.5).map_or(false, |p| r.contains(p))
                    })
                    .map(|s| s.id)
                    .collect();
                if !mods.shift {
                    self.sel.clear();
                }
                for id in inside {
                    if !self.sel.contains(&id) {
                        self.sel.push(id);
                    }
                }
            }
            self.drag = Drag::None;
        }

        if resp.clicked_by(egui::PointerButton::Primary) {
            if let Some(p) = hover {
                self.on_click(&view, p, cube_rect, mods);
            }
        }

        // Palette drag & drop release
        if self.palette_drag && ui.input(|i| i.pointer.any_released()) {
            self.palette_drag = false;
            if let (Some(proto), Some(p)) = (self.placing, pointer) {
                if rect.contains(p) {
                    if let Some(at) = self.placement_point(&view, p) {
                        self.place(proto, at);
                    }
                    self.placing = None;
                }
            }
        }

        // Zoom towards the mouse
        if resp.contains_pointer() {
            let (scroll, zoom) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let mut f = (-scroll * 0.0018).exp();
            if zoom != 1.0 {
                f /= zoom;
            }
            if (f - 1.0).abs() > 1e-4 {
                if let Some(p) = pointer {
                    let (o, d) = view.ray(p);
                    let target = self.pick(o, d).map(|(_, t)| o + d * t).or_else(|| ray_plane(o, d, Vec3::ZERO, Vec3::Z));
                    let nd = (self.cam.dist * f).clamp(5.0, 5000.0);
                    let real_f = nd / self.cam.dist;
                    if let Some(hp) = target {
                        self.cam.target = hp + (self.cam.target - hp) * real_f;
                    }
                    self.cam.dist = nd;
                }
            }
        }

        // Cursor
        if self.hover_handle.is_some() || matches!(self.drag, Drag::Resize { .. } | Drag::Rotate { .. } | Drag::Lift { .. }) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        } else if matches!(self.drag, Drag::Move { .. }) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
        } else if self.placing.is_some() && hover.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Copy);
        }

        // ---- paint
        let view = View::new(&self.cam, rect);
        self.ensure_meshes();
        let ghost = match (self.placing, pointer) {
            (Some(p), Some(pt)) if rect.contains(pt) => self.placement_point(&view, pt).map(|at| (p, at)),
            _ => None,
        };
        self.build_gpu(ghost);
        let painter = ui.painter_at(rect);
        paint_background(&painter, rect);
        if let Some(r) = self.renderer.clone() {
            let gpu = self.gpu.clone();
            let vp = view.vp;
            let eye = view.eye;
            let cb = egui::PaintCallback {
                rect,
                callback: Arc::new(eframe::egui_glow::CallbackFn::new(move |_info, painter| {
                    if let Ok(mut r) = r.lock() {
                        r.paint(painter.gl(), &gpu, vp, eye);
                    }
                })),
            };
            painter.add(cb);
        } else {
            painter.text(rect.center(), egui::Align2::CENTER_CENTER, "OpenGL is not available", egui::FontId::proportional(18.0), Color32::RED);
        }

        self.paint_overlays(&painter, &view, box_rect);
        paint_view_cube(&painter, &cube_view(&self.cam), cube_rect, self.lang, hover);
    }

    fn paint_overlays(&self, painter: &egui::Painter, view: &View, box_rect: Option<Rect>) {
        let blue = Stroke::new(1.5, ACCENT);
        // Selection outlines
        for s in self.selected() {
            if s.hidden {
                continue;
            }
            let m = s.matrix();
            let c: Vec<Option<Pos2>> = (0..8)
                .map(|i| {
                    let x = if i & 1 == 0 { -0.5 } else { 0.5 };
                    let y = if i & 2 == 0 { -0.5 } else { 0.5 };
                    let z = if i & 4 == 0 { 0.0 } else { 1.0 };
                    view.project(m.transform_point3(Vec3::new(x, y, z)))
                })
                .collect();
            let stroke = if s.locked { Stroke::new(1.5, Color32::from_gray(140)) } else { blue };
            for (a, b) in [(0, 1), (1, 3), (3, 2), (2, 0), (4, 5), (5, 7), (7, 6), (6, 4), (0, 4), (1, 5), (2, 6), (3, 7)] {
                if let (Some(p), Some(q)) = (c[a], c[b]) {
                    dashed(painter, p, q, stroke);
                }
            }
            if s.locked {
                if let Some(p) = c[7] {
                    label_box(painter, p + vec2(18.0, -10.0), self.tr("Locked"));
                }
            }
        }

        // Handles
        for (h, p) in self.handles(view) {
            let hot = self.hover_handle == Some(h);
            match h {
                Handle::Corner(..) | Handle::Edge(..) | Handle::Top => {
                    let sz = if matches!(h, Handle::Corner(..)) { 10.0 } else { 8.0 };
                    let r = Rect::from_center_size(p, vec2(sz, sz));
                    let fill = if hot { ACCENT } else { Color32::WHITE };
                    painter.rect(r, 1.5, fill, Stroke::new(1.5, Color32::from_gray(40)), egui::StrokeKind::Middle);
                }
                Handle::Lift => {
                    let col = if hot { ACCENT } else { Color32::from_gray(30) };
                    painter.line_segment([p + vec2(0.0, 6.0), p + vec2(0.0, 22.0)], Stroke::new(1.5, col));
                    painter.add(egui::Shape::convex_polygon(
                        vec![p + vec2(0.0, -9.0), p + vec2(7.0, 6.0), p + vec2(-7.0, 6.0)],
                        col,
                        Stroke::NONE,
                    ));
                }
                Handle::Rotate(axis) => {
                    let col = if hot { ACCENT } else { axis_color(axis) };
                    rot_icon(painter, p, col);
                }
            }
        }

        // Dimension labels while resizing or hovering a size handle
        let show_dims = matches!(self.drag, Drag::Resize { .. })
            || matches!(self.hover_handle, Some(Handle::Corner(..) | Handle::Edge(..) | Handle::Top));
        if show_dims && self.sel.len() == 1 {
            if let Some(s) = self.find(self.sel[0]) {
                let m = s.matrix();
                let lab = |at: Vec3, v: f32| {
                    if let Some(p) = view.project(m.transform_point3(at)) {
                        label_box(painter, p, &format!("{:.2}", v));
                    }
                };
                lab(Vec3::new(0.0, -0.5, 0.0), s.size.x);
                lab(Vec3::new(0.5, 0.0, 0.0), s.size.y);
                lab(Vec3::new(-0.5, -0.5, 0.5), s.size.z);
            }
        }

        match &self.drag {
            Drag::Lift { anchor, delta, .. } => {
                if let Some(p) = view.project(*anchor + Vec3::Z * *delta) {
                    if let Some(s) = self.selected().next() {
                        let (lo, _) = s.world_bounds();
                        label_box(painter, p + vec2(36.0, -20.0), &format!("Z {:.2}", lo.z));
                    }
                }
            }
            Drag::Move { delta, starts, .. } => {
                if let Some((id, _)) = starts.first() {
                    if let Some(s) = self.find(*id) {
                        let (lo, hi) = s.world_bounds();
                        if let Some(p) = view.project(Vec3::new((lo.x + hi.x) * 0.5, lo.y, lo.z)) {
                            label_box(painter, p + vec2(0.0, 18.0), &format!("ΔX {:.1}  ΔY {:.1}", delta.x, delta.y));
                        }
                    }
                }
            }
            Drag::Rotate { axis, center, radius, angle, .. } => {
                let (u, v) = plane_basis(*axis);
                let col = axis_color(*axis);
                let pts: Vec<Pos2> = (0..=72)
                    .filter_map(|i| {
                        let a = i as f32 / 72.0 * std::f32::consts::TAU;
                        view.project(*center + (u * a.cos() + v * a.sin()) * *radius)
                    })
                    .collect();
                painter.add(egui::Shape::line(pts, Stroke::new(2.0, col)));
                for i in 0..24 {
                    let a = i as f32 / 24.0 * std::f32::consts::TAU;
                    let dir = u * a.cos() + v * a.sin();
                    let len = if i % 6 == 0 { 0.86 } else { 0.93 };
                    if let (Some(p), Some(q)) = (view.project(*center + dir * *radius), view.project(*center + dir * *radius * len)) {
                        painter.line_segment([p, q], Stroke::new(1.5, col));
                    }
                }
                if let Some(p) = view.project(*center) {
                    label_box(painter, p, &format!("{:.0}°", angle.to_degrees()));
                }
            }
            _ => {}
        }

        if let Some(r) = box_rect {
            painter.rect(r, 0.0, Color32::from_rgba_unmultiplied(38, 120, 220, 30), Stroke::new(1.0, ACCENT), egui::StrokeKind::Middle);
        }
    }
}

fn handle_at(handles: &[(Handle, Pos2)], p: Pos2) -> Option<Handle> {
    handles
        .iter()
        .filter(|(_, hp)| hp.distance(p) < 11.0)
        .min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p)))
        .map(|(h, _)| *h)
}

fn cube_view(cam: &Camera) -> glam::Mat3 {
    glam::Mat3::from_mat4(cam.view())
}

fn axis_vec(axis: usize) -> Vec3 {
    [Vec3::X, Vec3::Y, Vec3::Z][axis]
}

fn plane_basis(axis: usize) -> (Vec3, Vec3) {
    match axis {
        0 => (Vec3::Y, Vec3::Z),
        1 => (Vec3::Z, Vec3::X),
        _ => (Vec3::X, Vec3::Y),
    }
}

fn plane_angle(axis: usize, v: Vec3) -> f32 {
    let (u, w) = plane_basis(axis);
    v.dot(w).atan2(v.dot(u))
}

fn rot_handle_pos(axis: usize, lo: Vec3, hi: Vec3, view: &View) -> Option<Pos2> {
    let c = (lo + hi) * 0.5;
    let half = (hi - lo) * 0.5;
    let to_eye = view.eye - c;
    let sx = if to_eye.x >= 0.0 { 1.0 } else { -1.0 };
    let sy = if to_eye.y >= 0.0 { 1.0 } else { -1.0 };
    let base = match axis {
        // turning around X: the handle sits on the Y side, half way up
        0 => Vec3::new(c.x, c.y + sy * half.y, c.z),
        1 => Vec3::new(c.x + sx * half.x, c.y, c.z),
        _ => Vec3::new(c.x + sx * half.x, c.y + sy * half.y, lo.z),
    };
    let p = view.project(base)?;
    let pc = view.project(c)?;
    let dir = (p - pc).normalized();
    let dir = if dir.x.is_finite() && dir.y.is_finite() { dir } else { vec2(1.0, 0.0) };
    Some(p + dir * 24.0)
}
