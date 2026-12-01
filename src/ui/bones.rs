use super::*;
use crate::rig::{self, Placement};

#[derive(Clone, Copy)]
enum Drag {
    Bind([i32; 2]),
    Pivot([i32; 2], Placement),
    Tip,
    Goal,
}
#[derive(Default)]
pub(super) struct BoneEditor {
    pub(super) split: Option<super::bone_binding::SplitDialog>,
    pub(super) capture_area: bool,
    pub(super) reach: u8,
    context: Option<(Selection, u64)>,
    active: Option<String>,
    name: String,
    preset_name: String,
    variant: Option<String>,
    axis: Option<([i32; 2], [i32; 2])>,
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
    pub(super) fn choose(&mut self, name: String) {
        self.active = Some(name);
        self.cancel_drag();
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
    pub(super) fn new_group(&mut self) {
        *self = Self {
            reach: 4,
            radius: crate::rig::default_radius(),
            ..Self::default()
        };
    }
    pub(super) fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub(super) fn release(&mut self) {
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
        if self.bones.reach == 0 {
            self.bones.reach = 4;
            self.bones.radius = rig::default_radius();
            self.bones.capture_area = self.session.workspace.region.is_none();
        }
        let context = (s, self.session.revision());
        if self.bones.context != Some(context) {
            if self
                .bones
                .context
                .is_some_and(|(old, _)| old.character != s.character || old.layer != s.layer)
            {
                self.bones.active = None;
                self.bones.name.clear();
            }
            self.bones.cancel_drag();
            self.bones.axis = None;
            self.bones.context = Some(context);

            if let Some(n) = &self.session.workspace.edit_bone {
                self.bones.active = Some(n.clone());
            }
            if let Some(label) = self.bones.active.as_ref() {
                if let Ok(b) = rig::find(c, s.layer, label) {
                    self.bones.parent = b.parent.clone();
                    self.bones.radius = b.radius;
                    self.bones.capture_area = b.reach.is_some();
                    self.bones.reach = b.reach.unwrap_or(4);
                    let k = crate::skeleton::current(c.frame(s).unwrap(), b);
                    self.bones.goal = Some(crate::skeleton::joint(b, k));
                    self.bones.pose = Some(
                        rig::key(c.frame(s).unwrap(), s.layer, label)
                            .map_or(b.rest.reference, |k| k.placement),
                    );
                } else {
                    self.bones.active = None;
                }
            }
        }
    }
    pub(super) fn begin_bone(&mut self, c: &Character, s: Selection, point: [i32; 2]) {
        self.sync_bones(c, s);
        self.session.workspace.playing = false;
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
        } else {
            let pivot = self
                .bones
                .parent
                .as_deref()
                .and_then(|n| crate::skeleton::bone(c, n).ok())
                .map_or(point, |b| {
                    crate::skeleton::joint(b, crate::skeleton::current(c.frame(s).unwrap(), b))
                });
            self.bones.axis = Some((pivot, point));
            self.bones.drag = Some(Drag::Bind(pivot));
        }
    }
    pub(super) fn move_bone(&mut self, c: &Character, s: Selection, point: [i32; 2]) {
        match self.bones.drag {
            None => {}
            Some(Drag::Goal) => {
                self.bones.goal = Some(point);
                self.bones.invalidate();
            }
            Some(Drag::Bind(a)) => self.bones.axis = Some((a, point)),
            Some(Drag::Pivot(a, p)) => {
                let pivot = [
                    (p.pivot[0] + point[0] - a[0]).clamp(0, c.width as i32 - 1),
                    (p.pivot[1] + point[1] - a[1]).clamp(0, c.height as i32 - 1),
                ];
                self.bones.pose = Some(Placement { pivot, ..p });
                self.bones.invalidate();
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
                    self.bones.pose = Some(Placement {
                        angle: ((degrees + 180.).rem_euclid(360.) - 180.).round() as i16,
                        ..p
                    });
                    self.bones.invalidate();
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
                let placement = self
                    .bones
                    .axes
                    .iter()
                    .find(|(n, _)| n == &bone.name)
                    .map(|(_, p)| *p)
                    .or_else(|| {
                        rig::key(c.frame(s).unwrap(), bone.layer, &bone.name).map(|k| k.placement)
                    });
                if let Some(p) = placement {
                    let a = pos(p.pivot.map(|v| v as f32));
                    let end = pos(bone.end(p));
                    if selected && self.bones.capture_area {
                        super::bone_binding::capsule(
                            pen,
                            a,
                            end,
                            f32::from(self.bones.reach) * scale,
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
                }
            }
        }
        if self.bones.active.is_none()
            && let Some((a, b)) = self.bones.axis
        {
            let a = pos(a.map(|v| v as f32));
            let b = pos(b.map(|v| v as f32));
            if self.bones.capture_area {
                super::bone_binding::capsule(pen, a, b, f32::from(self.bones.reach) * scale);
            }
            segment(a, b, ACCENT, true);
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
                .on_hover_text(
                    "Guardar el enlace y la influencia del personaje en sus animaciones.",
                )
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
        let previous = self.bones.active.clone();
        ComboBox::from_id_salt("grupo de hueso")
            .width(105.)
            .selected_text(self.bones.active.as_deref().unwrap_or("Nuevo hueso"))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.bones.active, None, "Nuevo hueso");
                for b in c.bones.iter().filter(|b| b.layer == s.layer) {
                    ui.selectable_value(&mut self.bones.active, Some(b.name.clone()), &b.name);
                }
            });
        if previous != self.bones.active {
            self.session.workspace.edit_bone = None;
            self.bones.cancel_drag();
            self.sync_bones(c, s);
        }

        ui.separator();
        if let Some(label) = self.bones.active.as_deref() {
            if rig::find(c, s.layer, label).is_ok_and(|b| b.parent.is_some()) {
                let was = self.session.workspace.ik_mode;
                ui.selectable_value(&mut self.session.workspace.ik_mode, false, "Giro (FK)")
                    .on_hover_text("Girar el hueso y sus descendientes.");
                ui.selectable_value(&mut self.session.workspace.ik_mode, true, "Objetivo (IK)")
                    .on_hover_text("Mover el extremo para doblar la cadena.");
                if was != self.session.workspace.ik_mode {
                    self.bones.cancel_drag();
                }
            }
        } else {
            ui.selectable_value(&mut self.bones.capture_area, false, "Selección exacta")
                .on_hover_text("Vincular únicamente los píxeles de la selección.");
            ui.selectable_value(&mut self.bones.capture_area, true, "Área del hueso")
                .on_hover_text("Capturar píxeles en todo el alcance del tramo.");
        }
        if self.session.workspace.tab != Tab::Rig && ui.button("Propiedades").clicked() {
            self.session.workspace.tab = Tab::Rig;
        }
    }
    pub(super) fn bone_inspector(&mut self, ui: &mut Ui, c: &Character, s: Selection) {
        self.sync_bones(c, s);
        let active = self.bones.active.clone();
        let Some(label) = active else {
            line_title(ui, "Nuevo hueso");
            ui.add(
                TextEdit::singleline(&mut self.bones.name)
                    .hint_text("Nombre del hueso")
                    .desired_width(ui.available_width()),
            );
            if self.bones.capture_area {
                ui.add(Slider::new(&mut self.bones.reach, 1..=32).text("Alcance px"))
                    .on_hover_text("Distancia máxima desde el tramo para vincular píxeles.");
            }
            self.joint_controls(ui, c, s, None);
            let mask = self.session.workspace.region.clone();
            let tip = if !self.bones.capture_area && mask.as_ref().is_none_or(|m| m.count() == 0) {
                "Seleccioná los píxeles de la articulación."
            } else {
                "Arrastrá en el lienzo desde la articulación hasta la punta."
            };
            if self.bones.axis.is_none() {
                ui.label(tip);
            }
            let can = (self.bones.capture_area || mask.as_ref().is_some_and(|a| a.count() > 0))
                && self.bones.axis.is_some_and(|(a, b)| a != b)
                && !self.bones.name.trim().is_empty();
            if ui
                .add_enabled(can, Button::new("Crear hueso"))
                .on_hover_text(tip)
                .clicked()
            {
                let (pivot, tip) = self.bones.axis.unwrap();
                let label = self.bones.name.trim().to_owned();
                match self.session.edit(
                    s,
                    Edit::BindBone {
                        name: label.clone(),
                        area: mask,
                        reach: self.bones.capture_area.then_some(self.bones.reach),
                        pivot,
                        tip,
                        parent: self.bones.parent.clone(),
                        radius: self.bones.radius,
                    },
                ) {
                    Ok(()) => {
                        self.after_edit();
                        self.session.workspace.edit_bone = Some(label.clone());
                        self.bones.active = Some(label);
                        self.bones.cancel_drag();
                        self.bones.name.clear();
                        self.session.workspace.region = None;
                    }
                    Err(e) => self.note(e),
                }
            }
            ui.separator();
            return;
        };
        let b = rig::find(c, s.layer, &label).unwrap();
        let key = rig::key(c.frame(s).unwrap(), s.layer, &label);
        let mut pose = self.bones.pose.unwrap_or(b.rest.reference);
        let mut changed = false;
        let has_parent = b.parent.is_some();
        object_title(ui, &label, "Pose del hueso");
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
                    self.session.workspace.edit_bone = Some(label.clone());
                }
                Err(e) => self.note(e),
            }
        }
        ui.add_space(6.);
        ui.collapsing("Unión con el padre", |ui| {
            self.joint_controls(ui, c, s, Some(&label))
        });
        self.binding_details(ui, c, s, &label);
        ui.add_enabled_ui(key.is_some() && !self.bones.changed,|ui|{
            if ui.button("Retocar con lápiz").on_hover_text("Los píxeles añadidos y borrados pasan a formar parte de este hueso en este cuadro.").clicked(){
                self.session.workspace.edit_bone=Some(label.clone());self.session.workspace.region=None;self.set_tool(Tool::Pencil);
            }
            ui.collapsing("Guardar una postura",|ui|{
                ui.add(TextEdit::singleline(&mut self.bones.preset_name).hint_text("Nombre de postura").desired_width(ui.available_width()));
                if ui.add_enabled(!self.bones.preset_name.trim().is_empty(),Button::new("Guardar postura")).on_hover_text("Guardar los píxeles corregidos y el ángulo para reutilizarlos en otras animaciones del personaje.").clicked(){
                    match self.session.edit(s,Edit::SaveBoneShape{name:label.clone(),preset:self.bones.preset_name.clone()}){Ok(())=>{self.bones.preset_name.clear();self.after_edit();}Err(e)=>self.note(e)}
                }
            });
        });
        ui.separator();
    }
}
