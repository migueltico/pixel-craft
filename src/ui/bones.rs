mod editing;
use super::*;
use crate::rig::{self, Placement};

#[derive(Clone, Copy)]
enum Drag {
    Pivot([i32; 2], Placement),
    Tip,
    Goal,
}
#[derive(Default)]
pub(super) struct BoneEditor {
    pub(super) split: Option<super::bone_binding::SplitDialog>,
    pub(super) capture_area: bool,
    pub(super) reach: u8,
    pub(super) envelope: rig::Influence,
    context: Option<(Selection, u64, RigMode)>,
    structure: editing::Structure,
    active: Option<String>,
    name: String,
    preset_name: String,
    variant: Option<String>,
    pose: Option<Placement>,
    drag: Option<Drag>,
    preview: Option<TextureHandle>,
    changed: bool,
    parent: Option<String>,
    radius: u8,
    bend: crate::skeleton::Bend,
    goal: Option<[i32; 2]>,
    axes: Vec<(String, Placement)>,
}
impl BoneEditor {
    pub(super) fn pending_pose(&self) -> bool {
        self.changed
    }
    pub(super) fn cancel_drag(&mut self) {
        self.drag = None;
        self.pose = None;
        self.preview = None;
        self.axes.clear();
        self.goal = None;
        self.changed = false;
        self.variant = None;
        self.context = None;
    }
    pub(super) fn dragging(&self) -> bool {
        self.drag.is_some() || self.structure.dragging()
    }
    pub(super) fn release(&mut self) {
        self.structure.cancel_pointer();
        self.drag = None;
    }
    fn invalidate(&mut self) {
        self.changed = true;
        self.axes.clear();
        self.preview = None;
    }
}
impl Editor {
    fn sync_bones(&mut self, c: &Character, s: Selection) {
        let context = (s, self.session.revision(), self.session.workspace.rig_mode);
        let active = self.session.workspace.active_bone.clone();
        self.bones.structure.sync(s, context.1, context.2);
        if self.bones.context == Some(context) && self.bones.active == active {
            return;
        }
        let selected_changed = self.bones.active != active;
        self.bones.cancel_drag();
        self.bones.context = Some(context);
        self.bones.active = active;
        let first = self.bones.reach == 0;
        if first {
            self.bones.reach = 4;
            self.bones.radius = rig::default_radius();
            self.bones.capture_area = self.session.workspace.region.is_none();
        }
        if let Some(label) = self.bones.active.as_deref()
            && let Ok(b) = rig::find(c, s.layer, label)
        {
            self.bones.envelope = b
                .envelope
                .unwrap_or_else(|| rig::Influence::uniform(b.reach.unwrap_or(4)));
            self.bones.parent = b.parent.clone();
            self.bones.radius = b.radius;
            if selected_changed || first {
                self.bones.capture_area =
                    self.session.workspace.region.is_none() && b.reach.is_some();
                self.bones.reach = b.reach.unwrap_or(4);
                self.bones.name = b.name.clone();
            }
            let pose = crate::skeleton::world(c, c.frame(s).unwrap(), b);
            self.bones.goal = Some(crate::skeleton::joint(b, pose));
            self.bones.pose = Some(pose);
            self.bones.structure.owned = rig::owned(c, s, label).ok();
        } else {
            self.bones.structure.owned = None;
        }
    }
    pub(super) fn begin_bone(&mut self, c: &Character, s: Selection, point: [i32; 2]) {
        self.sync_bones(c, s);
        self.session.workspace.playing = false;
        if self.session.workspace.rig_mode == RigMode::Edit {
            self.begin_structure(c, s, point);
            return;
        }
        let Some((name, handle)) = self.bone_hit(c, s, point, true) else {
            return;
        };
        self.session.workspace.active_joint = handle;
        if self.bones.active.as_deref() != Some(&name) {
            if self.bones.changed {
                self.note("Aplicá o descartá la pose antes de elegir otro hueso.");
                return;
            }
            self.session.workspace.active_bone = Some(name);
            self.sync_bones(c, s);
        }
        if handle.is_none() {
            return;
        }
        if let Some(label) = &self.bones.active {
            let b = rig::find(c, s.layer, label).unwrap();
            if self.session.workspace.ik_mode && b.parent.is_some() {
                self.bones.drag = Some(Drag::Goal);
                return;
            }
            if let Some(pose) = self.bones.pose {
                self.bones.drag = Some(
                    if b.parent.is_none()
                        && (pose.pivot[0] - point[0]).abs() <= 1
                        && (pose.pivot[1] - point[1]).abs() <= 1
                    {
                        Drag::Pivot(point, pose)
                    } else {
                        Drag::Tip
                    },
                );
            }
        }
    }
    pub(super) fn move_bone(&mut self, c: &Character, s: Selection, point: [i32; 2]) {
        if self.session.workspace.rig_mode == RigMode::Edit {
            self.bones.structure.pointer_to(point);
            return;
        }
        match self.bones.drag {
            None => {}
            Some(Drag::Goal) => {
                if self.bones.goal != Some(point) {
                    self.bones.goal = Some(point);
                    self.bones.invalidate();
                }
            }
            Some(Drag::Pivot(a, p)) => {
                let pivot = [
                    (p.pivot[0] + point[0] - a[0]).clamp(0, c.width as i32 - 1),
                    (p.pivot[1] + point[1] - a[1]).clamp(0, c.height as i32 - 1),
                ];
                let pose = Placement { pivot, ..p };
                if self.bones.pose != Some(pose) {
                    self.bones.pose = Some(pose);
                    self.bones.invalidate();
                }
            }
            Some(Drag::Tip) => {
                let Some(p) = self.bones.pose else { return };
                let b = rig::find(c, s.layer, self.bones.active.as_deref().unwrap()).unwrap();
                if point != p.pivot {
                    let angle = |a: [i32; 2], b: [i32; 2]| {
                        ((b[1] - a[1]) as f32).atan2((b[0] - a[0]) as f32)
                    };
                    let degrees =
                        (angle(p.pivot, point) - angle(b.rest.reference.pivot, b.tip)).to_degrees();
                    let next = Placement {
                        angle: ((degrees + 180.).rem_euclid(360.) - 180.).round() as i16,
                        ..p
                    };
                    if self.bones.pose != Some(next) {
                        self.bones.pose = Some(next);
                        self.bones.invalidate();
                    }
                }
            }
        }
    }
    pub(super) fn pose_texture(
        &mut self,
        ctx: &Context,
        c: &Character,
        s: Selection,
    ) -> Option<TextureId> {
        if self.session.workspace.tool != Tool::Bone {
            return None;
        }
        self.sync_bones(c, s);
        if !self.bones.changed {
            return None;
        }
        if self.bones.preview.is_none() {
            let mut preview = c.clone();
            let label = self.bones.active.as_deref()?;
            if self.session.workspace.ik_mode && rig::find(c, s.layer, label).ok()?.parent.is_some()
            {
                rig::inverse(
                    &mut preview,
                    s,
                    label,
                    crate::skeleton::Goal {
                        target: self.bones.goal?,
                        links: self.session.workspace.ik_links,
                        bend: self.bones.bend,
                    },
                    self.bones.variant.as_deref(),
                )
                .ok()?;
            } else {
                rig::pose(
                    &mut preview,
                    s,
                    label,
                    self.bones.pose?,
                    self.bones.variant.as_deref(),
                )
                .ok()?;
            }
            let frame = preview.frame(s)?;
            self.bones.axes = preview
                .bones
                .iter()
                .filter_map(|b| {
                    rig::key(frame, b.layer, &b.name).map(|k| (b.name.clone(), k.placement))
                })
                .collect();
            let rgba = pixels::composite(&preview, preview.frame(s)?);
            self.bones.preview = Some(ctx.load_texture(
                "Previsualización del hueso",
                ColorImage::from_rgba_unmultiplied([c.width as usize, c.height as usize], &rgba),
                TextureOptions::NEAREST,
            ));
        }
        self.bones.preview.as_ref().map(TextureHandle::id)
    }
    pub(super) fn draw_bone(
        &self,
        pen: &Painter,
        rect: Rect,
        scale: f32,
        c: &Character,
        s: Selection,
    ) {
        if self.session.workspace.tool != Tool::Bone {
            return;
        }
        if self.session.workspace.rig_mode == RigMode::Edit {
            self.draw_structure(pen, rect, scale, c, s);
            return;
        }
        let pos = |p: [f32; 2]| rect.min + vec2((p[0] + 0.5) * scale, (p[1] + 0.5) * scale);
        let segment = |a: Pos2, b: Pos2, col: Color32, selected: bool| {
            pen.line_segment(
                [a, b],
                Stroke::new(if selected { 5.0_f32 } else { 3.0_f32 }, DARK),
            );
            pen.line_segment(
                [a, b],
                Stroke::new(if selected { 2.5_f32 } else { 1.5_f32 }, col),
            );
            for (node, r) in [(a, if selected { 5.5 } else { 3.5 }), (b, 3.5)] {
                pen.circle_filled(node, r + 1., DARK);
                pen.circle_filled(node, r, col);
            }
        };
        for selected in [false, true] {
            for bone in &c.bones {
                if !c.layers[bone.layer].visible
                    || (self.bones.active.as_deref() == Some(&bone.name)) != selected
                {
                    continue;
                }
                let p = self
                    .bones
                    .axes
                    .iter()
                    .find(|(n, _)| n == &bone.name)
                    .map(|(_, p)| *p)
                    .unwrap_or_else(|| crate::skeleton::world(c, c.frame(s).unwrap(), bone));
                let a = pos(p.pivot.map(|v| v as f32));
                let end = pos(bone.end(p));
                if selected && self.bones.capture_area {
                    super::bone_binding::influence(
                        pen,
                        rect,
                        scale,
                        c,
                        p.pivot,
                        bone.end(p).map(|v| v.round() as i32),
                        self.bones.envelope,
                    );
                }
                if selected && bone.parent.is_some() && bone.radius > 0 {
                    pen.circle_stroke(
                        a,
                        f32::from(bone.radius) * scale,
                        Stroke::new(1.0_f32, AMBER.gamma_multiply(0.65)),
                    );
                }
                segment(
                    a,
                    end,
                    if selected {
                        ACCENT
                    } else {
                        Color32::from_rgb(231, 206, 174)
                    },
                    selected,
                );
                if selected && let Some(joint) = self.session.workspace.active_joint {
                    let point = if joint == crate::rig::Joint::Head {
                        a
                    } else {
                        end
                    };
                    pen.circle_filled(point, 5., AMBER);
                    pen.circle_stroke(point, 6., Stroke::new(1.5_f32, Color32::WHITE));
                }
            }
        }
        if self.session.workspace.ik_mode
            && self.bones.changed
            && let Some(t) = self.bones.goal
        {
            let p = pos(t.map(|v| v as f32));
            pen.circle_stroke(p, 7., Stroke::new(1.5_f32, TEXT));
            pen.line_segment(
                [p - vec2(10., 0.), p + vec2(10., 0.)],
                Stroke::new(1.0_f32, TEXT),
            );
            pen.line_segment(
                [p - vec2(0., 10.), p + vec2(0., 10.)],
                Stroke::new(1.0_f32, TEXT),
            );
        }
    }
    fn joint_controls(&mut self, ui: &mut Ui, c: &Character, s: Selection, active: Option<&str>) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Padre");
            ComboBox::from_id_salt("padre del hueso")
                .selected_text(self.bones.parent.as_deref().unwrap_or("Raíz"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.bones.parent, None, "Raíz");
                    for b in &c.bones {
                        if active.is_some_and(|n| {
                            crate::skeleton::chain(c, &b.name)
                                .is_ok_and(|a| a.iter().any(|p| p.name == n))
                        }) {
                            continue;
                        }
                        ui.selectable_value(&mut self.bones.parent, Some(b.name.clone()), &b.name);
                    }
                });
        });
        if self.bones.parent.is_some() {
            ui.add(Slider::new(&mut self.bones.radius,0..=32).text("Influencia px")).on_hover_text("A esta distancia del pivote se mezclan el giro del padre y el del hijo. Con 0 px el grupo es rígido.");
        }
        if let Some(n) = active
            && let Ok(b) = rig::find(c, s.layer, n)
            && (b.parent != self.bones.parent || b.radius != self.bones.radius)
            && ui
                .button("Aplicar unión")
                .on_hover_text("Guardar el enlace y la influencia del sprite en sus animaciones.")
                .clicked()
        {
            self.edit(Edit::LinkBone {
                name: n.into(),
                parent: self.bones.parent.clone(),
                radius: self.bones.radius,
            });
            self.bones.cancel_drag();
        }
    }
    pub(super) fn bone_bar(&mut self, ui: &mut Ui, c: &Character, s: Selection) {
        self.sync_bones(c, s);
        self.rig_toolbar(ui, c, s);
    }
    pub(super) fn bone_inspector(&mut self, ui: &mut Ui, c: &Character, s: Selection) {
        self.sync_bones(c, s);
        if self.session.workspace.rig_mode == RigMode::Edit {
            self.structure_inspector(ui, c, s);
            return;
        }
        self.bone_picker(ui, c, s);
        let Some(label) = self.bones.active.clone() else {
            ui.label("Elegí un hueso del lienzo para posar.");
            return;
        };
        let Ok(b) = rig::find(c, s.layer, &label) else {
            return;
        };
        let key = rig::key(c.frame(s).unwrap(), s.layer, &label);
        let mut pose = self.bones.pose.unwrap_or(b.rest.reference);
        let mut changed = false;
        let has_parent = b.parent.is_some();
        line_title(ui, "Pose del cuadro");
        let ik = has_parent && self.session.workspace.ik_mode;
        if ik {
            let depth = crate::skeleton::chain(c, &label).map_or(2, |v| v.len());
            let mut links = self.session.workspace.ik_links.clamp(2, depth);
            ui.horizontal(|ui| {
                ui.label("Huesos de la cadena");
                changed |= ui
                    .add(DragValue::new(&mut links).range(2..=depth))
                    .changed();
            });
            if changed {
                self.session.workspace.ik_links = links;
            }
            let goal = self
                .bones
                .goal
                .get_or_insert(crate::skeleton::joint(b, pose));
            ui.horizontal_wrapped(|ui| {
                ui.label("Objetivo");
                changed |= ui
                    .add(
                        DragValue::new(&mut goal[0])
                            .range(0..=c.width as i32 - 1)
                            .prefix("X "),
                    )
                    .changed();
                changed |= ui
                    .add(
                        DragValue::new(&mut goal[1])
                            .range(0..=c.height as i32 - 1)
                            .prefix("Y "),
                    )
                    .changed();
            });
            let old = self.bones.bend;
            ui.horizontal_wrapped(|ui| {
                ui.label("Flexión");
                for (mode, t) in [
                    (crate::skeleton::Bend::Auto, "Auto"),
                    (crate::skeleton::Bend::Left, "Izq."),
                    (crate::skeleton::Bend::Right, "Der."),
                ] {
                    ui.selectable_value(&mut self.bones.bend, mode, t);
                }
            });
            changed |= old != self.bones.bend;
        } else {
            ui.add_enabled_ui(!has_parent, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Pivote");
                    changed |= ui
                        .add(
                            DragValue::new(&mut pose.pivot[0])
                                .range(0..=c.width as i32 - 1)
                                .prefix("X "),
                        )
                        .changed();
                    changed |= ui
                        .add(
                            DragValue::new(&mut pose.pivot[1])
                                .range(0..=c.height as i32 - 1)
                                .prefix("Y "),
                        )
                        .changed();
                })
            });
            changed|=ui.add(Slider::new(&mut pose.angle,-180..=180).text("Giro °")).on_hover_text("También podés arrastrar el extremo del hueso. El círculo del pivote traslada el grupo.").changed();
        }
        self.bones.pose = Some(pose);
        let old = self.bones.variant.clone();
        ComboBox::from_id_salt("postura del grupo")
            .selected_text(match self.bones.variant.as_deref() {
                None => "Píxeles del cuadro",
                Some("") => "Grupo original",
                Some(n) => n,
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.bones.variant, None, "Píxeles del cuadro");
                ui.selectable_value(
                    &mut self.bones.variant,
                    Some(String::new()),
                    "Grupo original",
                );
                for n in b.shapes.keys() {
                    ui.selectable_value(&mut self.bones.variant, Some(n.clone()), n);
                }
            });
        if old != self.bones.variant {
            if let Some(shape) = self.bones.variant.as_deref().and_then(|n| b.shapes.get(n)) {
                pose.angle = shape.reference.angle;
                self.bones.pose = Some(pose);
            }
            changed = true;
        }
        if changed {
            self.bones.invalidate();
        }
        let mut apply = None;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.bones.changed || key.is_none(),
                    Button::new("Aplicar aquí"),
                )
                .on_hover_text("Guardar esta pose únicamente en el cuadro actual.")
                .clicked()
            {
                apply = Some(false);
            }
            if ui
                .add_enabled(s.clip.is_some(), Button::new("+ Cuadro con pose"))
                .on_hover_text(
                    "Duplicar el cuadro, aplicar la pose en la copia y conservar el original.",
                )
                .clicked()
            {
                apply = Some(true);
            }
            if self.bones.changed && ui.small_button("Descartar").clicked() {
                self.bones.cancel_drag();
            }
        });
        if let Some(new_frame) = apply {
            let op = if ik {
                Edit::SolveIk {
                    name: label.clone(),
                    goal: crate::skeleton::Goal {
                        target: self.bones.goal.unwrap(),
                        links: self.session.workspace.ik_links,
                        bend: self.bones.bend,
                    },
                    new_frame,
                    variant: self.bones.variant.clone(),
                }
            } else {
                Edit::PoseBone {
                    name: label.clone(),
                    placement: pose,
                    new_frame,
                    variant: self.bones.variant.clone(),
                }
            };
            match self.session.edit(s, op) {
                Ok(()) => {
                    self.after_edit();
                    self.bones.cancel_drag();
                    self.session.workspace.region = None;
                    self.session.workspace.active_bone = Some(label.clone());
                }
                Err(e) => self.note(e),
            }
        }
        ui.add_space(6.);
        ui.add_enabled_ui(key.is_some() && !self.bones.changed,|ui|{
            if ui.button("Retocar con lápiz").on_hover_text("Los píxeles añadidos y borrados pasan a formar parte de este hueso en este cuadro.").clicked(){
                self.session.workspace.edit_bone=Some(label.clone());self.session.workspace.region=None;self.set_tool(Tool::Pencil);
            }
            ui.collapsing("Guardar una postura",|ui|{
                ui.add(TextEdit::singleline(&mut self.bones.preset_name).hint_text("Nombre de postura").desired_width(ui.available_width()));
                if ui.add_enabled(!self.bones.preset_name.trim().is_empty(),Button::new("Guardar postura")).on_hover_text("Guardar los píxeles corregidos y el ángulo para reutilizarlos en otras animaciones del sprite.").clicked(){
                    match self.session.edit(s,Edit::SaveBoneShape{name:label.clone(),preset:self.bones.preset_name.clone()}){Ok(())=>{self.bones.preset_name.clear();self.after_edit();}Err(e)=>self.note(e)}
                }
            });
        });
        ui.separator();
    }
}
