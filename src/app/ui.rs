//! Toolbar, shape library and inspector panels.

use super::draw::*;
use super::*;
use eframe::egui::{vec2, Color32, Sense, Stroke};

pub(super) fn apply_style(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.selection.bg_fill = ACCENT;
    style.visuals.panel_fill = Color32::from_rgb(246, 247, 250);
    style.visuals.window_fill = Color32::WHITE;
    style.spacing.item_spacing = vec2(6.0, 6.0);
    style.spacing.button_padding = vec2(8.0, 4.0);
    ctx.set_global_style(style);
}

impl App {
    pub(super) fn toolbar(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let tr = |s| t(lang, s);
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            let c = r.center();
            ui.painter().add(egui::Shape::convex_polygon(
                vec![c + vec2(0.0, -8.0), c + vec2(8.0, -3.5), c + vec2(8.0, 5.0), c + vec2(0.0, 9.0), c + vec2(-8.0, 5.0), c + vec2(-8.0, -3.5)],
                ACCENT,
                Stroke::NONE,
            ));
            ui.painter().line_segment([c + vec2(-8.0, -3.5), c + vec2(0.0, 1.0)], Stroke::new(1.5, Color32::WHITE));
            ui.painter().line_segment([c + vec2(8.0, -3.5), c + vec2(0.0, 1.0)], Stroke::new(1.5, Color32::WHITE));
            ui.painter().line_segment([c + vec2(0.0, 1.0), c + vec2(0.0, 9.0)], Stroke::new(1.5, Color32::WHITE));
            ui.label(egui::RichText::new("ShapeShop 3D").strong().size(16.0).color(ACCENT));
            ui.separator();
            if ui.button(tr("New")).on_hover_text(tr("Start a new empty design")).clicked() {
                if self.shapes.is_empty() {
                    self.cmd_new();
                } else {
                    self.confirm_new = true;
                }
            }
            if ui.button(tr("Open…")).on_hover_text("Ctrl/Cmd+O").clicked() {
                self.cmd_open();
            }
            if ui.button(tr("Save")).on_hover_text("Ctrl/Cmd+S").clicked() {
                self.cmd_save(false);
            }
            if ui.button(tr("Save as…")).clicked() {
                self.cmd_save(true);
            }
            ui.menu_button(tr("Export STL"), |ui| {
                if ui.button(tr("Everything")).clicked() {
                    ui.close();
                    self.cmd_export(false);
                }
                if ui.add_enabled(!self.sel.is_empty(), egui::Button::new(tr("Selected shapes"))).clicked() {
                    ui.close();
                    self.cmd_export(true);
                }
            });
            let send = ui
                .add(egui::Button::new(egui::RichText::new(tr("Send to PrusaSlicer")).color(Color32::WHITE)).fill(Color32::from_rgb(237, 106, 30)))
                .on_hover_text(tr("Opens your design in PrusaSlicer, ready to slice. Right-click to choose where PrusaSlicer is installed."));
            if send.clicked() {
                self.cmd_send_to_slicer(false);
            }
            if send.secondary_clicked() {
                self.cmd_send_to_slicer(true);
            }
            if ui.button(tr("Import STL")).clicked() {
                self.cmd_import();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut l = self.lang;
                egui::ComboBox::from_id_salt("lang").selected_text(l.name()).show_ui(ui, |ui| {
                    for x in [Lang::En, Lang::Fr, Lang::De] {
                        ui.selectable_value(&mut l, x, x.name());
                    }
                });
                self.lang = l;
                ui.label(tr("Language"));
            });
        });
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_space(4.0);
            if ui.add_enabled(!self.undo.is_empty(), egui::Button::new(tr("Undo"))).on_hover_text("Ctrl/Cmd+Z").clicked() {
                self.do_undo();
            }
            if ui.add_enabled(!self.redo.is_empty(), egui::Button::new(tr("Redo"))).on_hover_text("Ctrl/Cmd+Y").clicked() {
                self.do_redo();
            }
            ui.separator();
            let has = !self.sel.is_empty();
            if ui.add_enabled(has, egui::Button::new(tr("Copy"))).on_hover_text("Ctrl/Cmd+C").clicked() {
                let ctx = ui.ctx().clone();
                self.cmd_copy(&ctx);
            }
            if ui.add_enabled(!self.clipboard.is_empty(), egui::Button::new(tr("Paste"))).on_hover_text("Ctrl/Cmd+V").clicked() {
                self.cmd_paste(None);
            }
            if ui.add_enabled(has, egui::Button::new(tr("Duplicate"))).on_hover_text("Ctrl/Cmd+D").clicked() {
                self.cmd_duplicate();
            }
            if ui.add_enabled(has, egui::Button::new(tr("Delete"))).on_hover_text("Delete").clicked() {
                self.cmd_delete();
            }
            ui.separator();
            let n = self.sel.len();
            if ui.add_enabled(n >= 2, egui::Button::new(tr("Group"))).on_hover_text("Ctrl/Cmd+G").clicked() {
                self.group_selection();
            }
            let has_group = self.selected().any(|s| s.is_group());
            if ui.add_enabled(has_group, egui::Button::new(tr("Ungroup"))).on_hover_text("Ctrl/Cmd+Shift+G").clicked() {
                self.ungroup_selection();
            }
            ui.add_enabled_ui(n >= 2, |ui| {
                ui.menu_button(tr("Align"), |ui| {
                    for (axis, name) in [(0, "X"), (1, "Y"), (2, "Z")] {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(name).strong());
                            if ui.button(tr("Min")).clicked() {
                                self.align(axis, -1);
                            }
                            if ui.button(tr("Center")).clicked() {
                                self.align(axis, 0);
                            }
                            if ui.button(tr("Max")).clicked() {
                                self.align(axis, 1);
                            }
                        });
                    }
                });
            });
            ui.add_enabled_ui(has, |ui| {
                ui.menu_button(tr("Mirror"), |ui| {
                    for (axis, name) in [(0, tr("Flip left/right (X)")), (1, tr("Flip front/back (Y)")), (2, tr("Flip upside down (Z)"))] {
                        if ui.button(name).clicked() {
                            self.mirror(axis);
                        }
                    }
                });
            });
            if ui.add_enabled(has, egui::Button::new(tr("Drop to plane"))).on_hover_text("D").clicked() {
                self.drop_to_plane();
            }
            if self.shapes.iter().any(|s| s.hidden) && ui.button(tr("Show all")).clicked() {
                self.push_undo();
                for s in &mut self.shapes {
                    s.hidden = false;
                }
            }
        });
    }

    pub(super) fn palette(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.heading(self.tr("Shapes"));
        ui.label(egui::RichText::new(self.tr("Drag a shape onto the workplane, or click it and then click where it goes.")).small().weak());
        ui.add_space(4.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            let cell = vec2(98.0, 92.0);
            egui::Grid::new("palette").spacing(vec2(6.0, 6.0)).show(ui, |ui| {
                for (i, p) in Proto::ALL.iter().enumerate() {
                    let (rect, resp) = ui.allocate_exact_size(cell, Sense::click_and_drag());
                    let active = self.placing == Some(*p);
                    let bg = if active {
                        Color32::from_rgb(214, 230, 252)
                    } else if resp.hovered() {
                        Color32::from_rgb(236, 241, 250)
                    } else {
                        Color32::WHITE
                    };
                    let painter = ui.painter_at(rect);
                    painter.rect(
                        rect.shrink(1.0),
                        8.0,
                        bg,
                        Stroke::new(1.0, if active { ACCENT } else { Color32::from_gray(215) }),
                        egui::StrokeKind::Inside,
                    );
                    let thumb_rect = Rect::from_center_size(rect.center() - vec2(0.0, 10.0), vec2(60.0, 56.0));
                    draw_thumb(&painter, &self.thumbs[i], thumb_rect);
                    painter.text(
                        pos2(rect.center().x, rect.bottom() - 12.0),
                        egui::Align2::CENTER_CENTER,
                        t(self.lang, p.label()),
                        egui::FontId::proportional(12.0),
                        Color32::from_gray(50),
                    );
                    if resp.drag_started() {
                        self.placing = Some(*p);
                        self.palette_drag = true;
                    } else if resp.clicked() {
                        self.placing = if active { None } else { Some(*p) };
                    }
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                    }
                    if i % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
        });
    }

    pub(super) fn inspector(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let tr = |s| t(lang, s);
        let ids: Vec<u64> = self.sel.clone();
        let n = ids.len();
        let Some(first) = self.find(ids[0]).cloned() else { return };
        let title = if n > 1 { format!("{} {}", n, tr("shapes selected")) } else { kind_label(lang, &first) };
        ui.label(egui::RichText::new(title).strong().size(15.0));
        let locked = n == 1 && first.locked;
        ui.add_enabled_ui(!locked, |ui| {
            ui.horizontal(|ui| {
                let solid = !first.hole;
                if ui.selectable_label(solid, tr("Solid")).clicked() && !solid {
                    self.set_hole(false);
                }
                if ui
                    .selectable_label(!solid, tr("Hole"))
                    .on_hover_text(tr("Holes cut away from solids when you group them."))
                    .clicked()
                    && solid
                {
                    self.set_hole(true);
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                for c in PALETTE {
                    let (r, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
                    let sel = !first.hole && !first.multicolor && first.color == c;
                    ui.painter().rect(
                        r,
                        4.0,
                        to_c32(c),
                        Stroke::new(if sel { 2.5 } else { 1.0 }, if sel { ACCENT } else { Color32::from_gray(160) }),
                        egui::StrokeKind::Inside,
                    );
                    if resp.clicked() {
                        self.set_color(c);
                    }
                }
                let mut c = first.color;
                if ui.color_edit_button_rgb(&mut c).changed() {
                    if !self.edit_session {
                        self.push_undo();
                        self.edit_session = true;
                    }
                    for id in self.editable_sel() {
                        let s = self.find_mut(id).unwrap();
                        s.color = c;
                        s.hole = false;
                        s.multicolor = false;
                    }
                }
            });
            if n == 1 && first.is_group() && !first.hole {
                let mut mc = first.multicolor;
                if ui.checkbox(&mut mc, tr("Keep original colors")).changed() {
                    self.push_undo();
                    self.find_mut(first.id).unwrap().multicolor = mc;
                }
            }
        });

        if n != 1 {
            return;
        }
        ui.separator();
        let mut s = first.clone();
        let mut changed = false;
        ui.add_enabled_ui(!locked, |ui| {
            egui::Grid::new("dims").num_columns(4).spacing(vec2(6.0, 2.0)).show(ui, |ui| {
                let dv = |ui: &mut egui::Ui, v: &mut f32, min: f32| {
                    ui.add_sized([58.0, 20.0], egui::DragValue::new(v).speed(0.5).range(min..=10000.0).max_decimals(2)).changed()
                };
                ui.label(tr("Size"));
                changed |= dv(ui, &mut s.size.x, 0.1);
                changed |= dv(ui, &mut s.size.y, 0.1);
                changed |= dv(ui, &mut s.size.z, 0.1);
                ui.end_row();
                ui.label("");
                ui.label(egui::RichText::new(tr("width")).small().weak());
                ui.label(egui::RichText::new(tr("depth")).small().weak());
                ui.label(egui::RichText::new(tr("height")).small().weak());
                ui.end_row();
                ui.label(tr("Position"));
                changed |= dv(ui, &mut s.pos.x, -10000.0);
                changed |= dv(ui, &mut s.pos.y, -10000.0);
                changed |= dv(ui, &mut s.pos.z, -10000.0);
                ui.end_row();
                ui.label("");
                ui.label(egui::RichText::new("X").small().weak());
                ui.label(egui::RichText::new("Y").small().weak());
                ui.label(egui::RichText::new(tr("Z (lift)")).small().weak());
                ui.end_row();
                ui.label(tr("Rotation"));
                let mut e = s.euler_deg();
                let mut rc = false;
                for k in 0..3 {
                    rc |= ui
                        .add_sized(
                            [58.0, 20.0],
                            egui::DragValue::new(&mut e[k]).speed(1.0).range(-360.0..=360.0).suffix("°").max_decimals(1),
                        )
                        .changed();
                }
                if rc {
                    s.set_euler_deg(e);
                    changed = true;
                }
                ui.end_row();
            });
            ui.label(egui::RichText::new(tr("All sizes in millimetres.")).small().weak());

            // Shape-specific settings
            let mut kind_changed = false;
            let mut new_text: Option<String> = None;
            let slider_row = |ui: &mut egui::Ui, label: &str, w: egui::Slider| -> bool {
                ui.horizontal(|ui| {
                    ui.label(label);
                    ui.add(w).changed()
                })
                .inner
            };
            match &mut s.kind {
                Kind::Cylinder { sides } | Kind::Sphere { sides } | Kind::HalfSphere { sides } => {
                    kind_changed |= slider_row(ui, tr("Sides"), egui::Slider::new(sides, 3..=64));
                }
                Kind::Cone { sides, top } => {
                    kind_changed |= slider_row(ui, tr("Sides"), egui::Slider::new(sides, 3..=64));
                    kind_changed |= slider_row(ui, tr("Top size"), egui::Slider::new(top, 0.0..=1.0));
                }
                Kind::Torus { sides, thickness } => {
                    kind_changed |= slider_row(ui, tr("Sides"), egui::Slider::new(sides, 6..=64));
                    kind_changed |= slider_row(ui, tr("Thickness"), egui::Slider::new(thickness, 0.05..=0.95));
                }
                Kind::Tube { sides, wall } => {
                    kind_changed |= slider_row(ui, tr("Sides"), egui::Slider::new(sides, 3..=64));
                    kind_changed |= slider_row(ui, tr("Wall"), egui::Slider::new(wall, 0.02..=0.98));
                }
                Kind::Polygon { sides } => {
                    kind_changed |= slider_row(ui, tr("Sides"), egui::Slider::new(sides, 3..=20));
                }
                Kind::Star { points, inner } => {
                    kind_changed |= slider_row(ui, tr("Points"), egui::Slider::new(points, 3..=12));
                    kind_changed |= slider_row(ui, tr("Inner size"), egui::Slider::new(inner, 0.1..=0.95));
                }
                Kind::Text { text } => {
                    ui.label(tr("Text"));
                    let mut tx = text.clone();
                    if ui.add(egui::TextEdit::multiline(&mut tx).desired_rows(1).desired_width(240.0)).changed() {
                        new_text = Some(tx);
                    }
                }
                _ => {}
            }
            if let Some(tx) = new_text {
                let (_, ratio) = geom::unit_text(&tx);
                let lines = tx.lines().count().max(1) as f32;
                let line_h = s.size.y / text_lines(&first).max(1.0);
                s.kind = Kind::Text { text: tx };
                s.size.y = line_h * lines;
                s.size.x = (s.size.y * ratio).max(0.5);
                kind_changed = true;
            }
            if kind_changed {
                s.invalidate();
                changed = true;
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            let mut lk = s.locked;
            if ui.checkbox(&mut lk, tr("Lock")).on_hover_text(tr("A locked shape cannot be moved or changed.")).changed() {
                s.locked = lk;
                changed = true;
            }
            let mut hd = s.hidden;
            if ui.checkbox(&mut hd, tr("Hide")).changed() {
                s.hidden = hd;
                changed = true;
            }
        });
        if changed {
            if !self.edit_session {
                self.push_undo();
                self.edit_session = true;
            }
            if let Some(dst) = self.find_mut(s.id) {
                *dst = s;
                dst.unit_mesh();
            }
        }
    }
}

fn text_lines(s: &Shape) -> f32 {
    match &s.kind {
        Kind::Text { text } => text.lines().count().max(1) as f32,
        _ => 1.0,
    }
}

pub(super) fn kind_label(lang: Lang, s: &Shape) -> String {
    let key = match &s.kind {
        Kind::Box => "Box",
        Kind::Cylinder { .. } => "Cylinder",
        Kind::Sphere { .. } => "Sphere",
        Kind::Cone { .. } => "Cone",
        Kind::Pyramid => "Pyramid",
        Kind::Roof => "Roof",
        Kind::Wedge => "Wedge",
        Kind::HalfSphere { .. } => "Half sphere",
        Kind::Torus { .. } => "Torus",
        Kind::Tube { .. } => "Tube",
        Kind::Polygon { .. } => "Polygon",
        Kind::Star { .. } => "Star",
        Kind::Heart => "Heart",
        Kind::Text { .. } => "Text",
        Kind::Imported { name, .. } => return format!("{} ({})", t(lang, "Imported"), name),
        Kind::Group { .. } => "Group",
    };
    let mut l = t(lang, key).to_string();
    if s.hole {
        l = format!("{} · {}", l, t(lang, "Hole"));
    }
    l
}
