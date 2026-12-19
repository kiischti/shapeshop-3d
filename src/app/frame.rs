//! The per-frame layout, keyboard shortcuts, view buttons and the check picture.

use super::*;
use eframe::egui::{vec2, Color32, Stroke};

impl App {
    fn view_buttons(&mut self, ctx: &egui::Context, rect: Rect) {
        let lang = self.lang;
        let tr = |s| t(lang, s);
        egui::Area::new(egui::Id::unique("viewbtns")).fixed_pos(rect.min + vec2(14.0, 124.0)).show(ctx, |ui| {
            egui::Frame::window(ui.style()).inner_margin(4.0).corner_radius(8.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 4.0);
                let b = |ui: &mut egui::Ui, txt: &str, tip: &str| {
                    ui.add_sized([118.0, 24.0], egui::Button::new(txt)).on_hover_text(tip).clicked()
                };
                if b(ui, tr("Home view"), tr("Go back to the starting view")) {
                    self.cam = Camera { ortho: self.cam.ortho, ..Camera::home() };
                }
                if b(ui, tr("Fit all"), tr("Show everything (F fits the selection)")) {
                    self.fit_view(false);
                }
                if b(ui, tr("Zoom in"), "+") {
                    self.cam.dist = (self.cam.dist / 1.25).max(5.0);
                }
                if b(ui, tr("Zoom out"), "-") {
                    self.cam.dist = (self.cam.dist * 1.25).min(5000.0);
                }
                let label = if self.cam.ortho { tr("Flat view") } else { tr("Depth view") };
                if b(ui, label, tr("Switch between perspective and flat (orthographic) view")) {
                    self.cam.ortho = !self.cam.ortho;
                }
            });
        });

        // Snap & workplane settings (bottom-right of the 3D view)
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::unique("gridbox"))
            .anchor(egui::Align2::RIGHT_BOTTOM, vec2(rect.right() - screen.right() - 12.0, rect.bottom() - screen.bottom() - 12.0))
            .show(ctx, |ui| {
                egui::Frame::window(ui.style()).inner_margin(8.0).corner_radius(8.0).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(tr("Workplane"));
                        ui.add(egui::DragValue::new(&mut self.plane[0]).range(50.0..=1000.0).speed(1.0).suffix(" mm"));
                        ui.label("×");
                        ui.add(egui::DragValue::new(&mut self.plane[1]).range(50.0..=1000.0).speed(1.0).suffix(" mm"));
                        ui.separator();
                        ui.label(tr("Snap grid"));
                        let snaps = [0.0f32, 0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0];
                        let name = |v: f32| if v == 0.0 { t(lang, "Off").to_string() } else { format!("{v} mm") };
                        egui::ComboBox::from_id_salt("snap").selected_text(name(self.snap)).show_ui(ui, |ui| {
                            for s in snaps {
                                ui.selectable_value(&mut self.snap, s, name(s));
                            }
                        });
                    });
                });
            });
    }

    fn keyboard(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        use egui::{Key, KeyboardShortcut as KS, Modifiers as M};
        let mut copy = false;
        let mut cut = false;
        let mut paste: Option<String> = None;
        ctx.input(|i| {
            for e in &i.events {
                match e {
                    egui::Event::Copy => copy = true,
                    egui::Event::Cut => cut = true,
                    egui::Event::Paste(t) => paste = Some(t.clone()),
                    _ => {}
                }
            }
        });
        let sc = |m: M, k: Key| ctx.input_mut(|i| i.consume_shortcut(&KS::new(m, k)));
        let cs = M::COMMAND | M::SHIFT;
        if sc(cs, Key::Z) || sc(M::COMMAND, Key::Y) {
            self.do_redo();
        }
        if sc(M::COMMAND, Key::Z) {
            self.do_undo();
        }
        if sc(cs, Key::G) {
            self.ungroup_selection();
        }
        if sc(M::COMMAND, Key::G) {
            self.group_selection();
        }
        if sc(cs, Key::S) {
            self.cmd_save(true);
        }
        if sc(M::COMMAND, Key::S) {
            self.cmd_save(false);
        }
        if sc(M::COMMAND, Key::O) {
            self.cmd_open();
        }
        if sc(M::COMMAND, Key::E) {
            self.cmd_export(false);
        }
        if sc(M::COMMAND, Key::D) {
            self.cmd_duplicate();
        }
        if sc(M::COMMAND, Key::A) {
            self.sel = self.shapes.iter().filter(|s| !s.hidden).map(|s| s.id).collect();
        }
        if copy || sc(M::COMMAND, Key::C) {
            self.cmd_copy(ctx);
        }
        if cut || sc(M::COMMAND, Key::X) {
            self.cmd_copy(ctx);
            self.cmd_delete();
        }
        if let Some(p) = paste {
            self.cmd_paste(Some(&p));
        } else if sc(M::COMMAND, Key::V) {
            self.cmd_paste(None);
        }
        if sc(M::NONE, Key::Delete) || sc(M::NONE, Key::Backspace) {
            self.cmd_delete();
        }
        if sc(M::NONE, Key::Escape) {
            if self.placing.is_some() {
                self.placing = None;
            } else {
                self.sel.clear();
            }
        }
        if sc(M::NONE, Key::H) {
            self.set_hole(true);
        }
        if sc(M::NONE, Key::S) {
            self.set_hole(false);
        }
        if sc(M::NONE, Key::D) {
            self.drop_to_plane();
        }
        if sc(M::NONE, Key::F) {
            self.fit_view(true);
        }
        if sc(M::NONE, Key::Plus) || sc(M::NONE, Key::Equals) {
            self.cam.dist = (self.cam.dist / 1.25).max(5.0);
        }
        if sc(M::NONE, Key::Minus) {
            self.cam.dist = (self.cam.dist * 1.25).min(5000.0);
        }
        // Arrow keys move the selection relative to the view (Cmd/Ctrl+up/down lifts).
        let (step, lift) = ctx.input(|i| (if i.modifiers.shift { 10.0 } else { self.snap.max(0.1) }, i.modifiers.command));
        let yaw = self.cam.yaw;
        let fwd = -Vec3::new(yaw.cos(), yaw.sin(), 0.0);
        let fwd = if fwd.x.abs() > fwd.y.abs() { Vec3::new(fwd.x.signum(), 0.0, 0.0) } else { Vec3::new(0.0, fwd.y.signum(), 0.0) };
        let right = fwd.cross(Vec3::Z);
        let mut d = Vec3::ZERO;
        ctx.input(|i| {
            for e in &i.events {
                if let egui::Event::Key { key, pressed: true, .. } = e {
                    match key {
                        Key::ArrowUp => d += if lift { Vec3::Z } else { fwd },
                        Key::ArrowDown => d -= if lift { Vec3::Z } else { fwd },
                        Key::ArrowLeft => d -= right,
                        Key::ArrowRight => d += right,
                        _ => {}
                    }
                }
            }
        });
        if d != Vec3::ZERO {
            self.nudge(d * step);
        }
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let tr = |s| t(lang, s);
        ui.horizontal(|ui| {
            let hint = if self.placing.is_some() {
                tr("Click on the workplane to place the shape. Esc cancels.")
            } else if matches!(self.drag, Drag::Rotate { .. }) {
                tr("Rotating in 15° steps. Hold Shift for 1° steps.")
            } else if matches!(self.drag, Drag::Resize { .. }) {
                tr("Hold Shift to keep the proportions.")
            } else if self.sel.is_empty() {
                tr("Right-drag: turn the view · Shift+right-drag or middle-drag: slide · Scroll: zoom · Drag on empty space: select several")
            } else {
                tr("Drag shapes to move them · White squares: resize · Black cone: lift · Curved arrows: rotate · Alt-drag: copy")
            };
            ui.label(egui::RichText::new(hint).small());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let name = self
                    .path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| tr("Untitled design").to_string());
                let dirty = self.design_fp() != self.saved_fp;
                ui.label(
                    egui::RichText::new(format!("{}{}  ·  {} {}", name, if dirty { " •" } else { "" }, self.shapes.len(), tr("shapes")))
                        .small()
                        .weak(),
                );
            });
        });
    }

    fn screenshot_step(&mut self, ctx: &egui::Context) {
        let Some(shot) = &mut self.shot else { return };
        ctx.request_repaint();
        if self.frame >= 120 && !shot.requested {
            shot.requested = true;
            let slot = shot.result.clone();
            ctx.request_screenshot(move |img| {
                *slot.lock().unwrap() = Some(img);
            });
        }
        let img = shot.result.lock().unwrap().take();
        if let Some(img) = img {
            let [w, h] = img.resolution();
            let bytes: Vec<u8> = img.pixels().iter().flat_map(|c| [c.r(), c.g(), c.b(), 255]).collect();
            if let Some(dir) = shot.path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                if let Err(e) = buf.save(&shot.path) {
                    eprintln!("could not save screenshot: {e}");
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.frame > 3000 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.frame += 1;
        self.ensure_meshes();

        if !ctx.input(|i| i.pointer.any_down()) {
            // An edit session (inspector typing, nudging) ends when nothing is held.
            let typing = ctx.egui_wants_keyboard_input() || ctx.input(|i| !i.keys_down.is_empty());
            if !typing {
                self.edit_session = false;
            }
        }
        self.keyboard(&ctx);

        egui::Panel::top("toolbar")
            .frame(
                egui::Frame::default()
                    .fill(Color32::WHITE)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .stroke(Stroke::new(1.0, Color32::from_gray(220))),
            )
            .show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status")
            .frame(egui::Frame::default().fill(Color32::WHITE).inner_margin(egui::Margin::symmetric(10, 4)))
            .show(ui, |ui| self.status_bar(ui));
        egui::Panel::right("palette")
            .resizable(false)
            .exact_size(226.0)
            .frame(egui::Frame::default().fill(Color32::from_rgb(246, 247, 250)).inner_margin(egui::Margin::same(10)))
            .show(ui, |ui| self.palette(ui));
        let mut vp_rect = Rect::NOTHING;
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| {
            vp_rect = ui.available_rect_before_wrap();
            self.viewport(ui);
        });

        self.view_buttons(&ctx, vp_rect);

        if !self.sel.is_empty() {
            let pos = pos2(vp_rect.right() - 12.0, vp_rect.top() + 12.0);
            egui::Area::new(egui::Id::unique("inspector")).pivot(egui::Align2::RIGHT_TOP).fixed_pos(pos).show(&ctx, |ui| {
                egui::Frame::window(ui.style()).inner_margin(12.0).corner_radius(10.0).show(ui, |ui| {
                    ui.set_width(268.0);
                    self.inspector(ui);
                });
            });
        }

        if self.confirm_new {
            let lang = self.lang;
            let tr = |s| t(lang, s);
            let mut close = false;
            let mut go = false;
            egui::Modal::new(egui::Id::unique("confirm_new")).show(&ctx, |ui| {
                ui.set_width(320.0);
                ui.heading(tr("Start a new design?"));
                ui.label(tr("Everything on the workplane will be removed. Save first if you want to keep it."));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(tr("Start new")).clicked() {
                        go = true;
                    }
                    if ui.button(tr("Cancel")).clicked() {
                        close = true;
                    }
                });
            });
            if go {
                self.cmd_new();
            }
            if go || close {
                self.confirm_new = false;
            }
        }

        // Short messages ("Saved." etc.)
        let now = ctx.input(|i| i.time);
        let mut expired = false;
        if let Some((msg, t0)) = &mut self.toast {
            if *t0 == 0.0 {
                *t0 = now;
            }
            if now - *t0 > 3.0 {
                expired = true;
            } else {
                let msg = msg.clone();
                egui::Area::new(egui::Id::unique("toast")).anchor(egui::Align2::CENTER_TOP, vec2(0.0, 60.0)).show(&ctx, |ui| {
                    egui::Frame::window(ui.style()).inner_margin(10.0).show(ui, |ui| {
                        ui.label(msg);
                    });
                });
                ctx.request_repaint();
            }
        }
        if expired {
            self.toast = None;
        }

        let title = match &self.path {
            Some(p) => format!("ShapeShop 3D — {}", p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()),
            None => "ShapeShop 3D".to_string(),
        };
        if ctx.input(|i| i.viewport().title.as_deref() != Some(title.as_str())) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        }

        self.screenshot_step(&ctx);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.shot.is_some() {
            return;
        }
        storage.set_string("lang", self.lang.code().to_string());
        storage.set_string("snap", self.snap.to_string());
        storage.set_string("slicer", self.slicer_path.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default());
        if let Ok(json) = serde_json::to_string(&self.design_file()) {
            storage.set_string("design", json);
        }
        storage.set_string("path", self.path.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default());
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.93, 0.94, 0.96, 1.0]
    }
}
