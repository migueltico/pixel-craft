use super::*;

impl Editor {
    pub(in crate::ui::bones) fn rig_toolbar(&mut self, ui: &mut Ui, c: &Character, s: Selection) {
        let edit = self.session.workspace.rig_mode == RigMode::Edit;
        for (mode, title, tip) in [
            (
                RigMode::Edit,
                "Editar esqueleto",
                "Dibujar cadenas y arrastrar articulaciones en reposo.",
            ),
            (
                RigMode::Pose,
                "Posar",
                "Mover el esqueleto y aplicar la pose al cuadro elegido.",
            ),
        ] {
            let enabled = (mode == RigMode::Pose || !self.bones.changed)
                && (mode == RigMode::Edit
                    || c.bones.iter().any(|b| b.layer == s.layer)
                    || self.bones.structure.points.len() > 1);
            if ui
                .add_enabled(
                    enabled,
                    Button::new(title).selected(self.session.workspace.rig_mode == mode),
                )
                .on_hover_text(tip)
                .on_disabled_hover_text(if self.bones.changed {
                    "Aplicá o descartá la pose en el inspector."
                } else {
                    "Creá una cadena para poder posarla."
                })
                .clicked()
                && self.session.workspace.rig_mode != mode
            {
                if self.bones.structure.drawing() && !self.finish_chain() {
                    return;
                }
                self.session.workspace.rig_mode = mode;
                self.session.workspace.edit_bone = None;
                self.bones.cancel_drag();
                if self.session.workspace.active_bone.is_none()
                    && let Some(b) = c.bones.iter().find(|b| b.layer == s.layer)
                {
                    self.session.workspace.active_bone = Some(b.name.clone());
                }
                return;
            }
        }
        ui.separator();
        if edit && self.bones.structure.drawing() {
            if ui
                .add_enabled(
                    self.bones.structure.points.len() >= 2,
                    Button::new("Terminar ↵"),
                )
                .on_hover_text("Guardar los tramos ya marcados (Enter o Esc).")
                .clicked()
            {
                self.finish_chain();
            }
            if ui
                .button("Descartar trazo")
                .on_hover_text("Descartar todos los puntos de la cadena en curso.")
                .clicked()
            {
                self.bones.structure.clear();
            }
        } else if edit {
            if ui
                .button("+ Cadena")
                .on_hover_text("Marcar puntos en el lienzo para crear una cadena independiente.")
                .clicked()
            {
                self.start_chain(None);
            }
            if let Some(n) = self.bones.active.clone()
                && let Ok(b) = rig::find(c, s.layer, &n)
                && ui
                    .button("Continuar")
                    .on_hover_text("Crear una rama desde la punta de este hueso.")
                    .clicked()
            {
                self.start_chain(Some((&n, b.tip)));
            }
            if !self.bones.capture_area
                && let Some(name) = self.bones.active.clone()
                && self
                    .session
                    .workspace
                    .region
                    .as_ref()
                    .is_some_and(|m| m.count() > 0)
                && ui
                    .button("Vincular selección")
                    .on_hover_text(format!("Asignar la selección actual a {name}."))
                    .clicked()
            {
                self.bind_pixels(&name);
            }
        } else if self
            .bones
            .active
            .as_deref()
            .is_some_and(|n| rig::find(c, s.layer, n).is_ok_and(|b| b.parent.is_some()))
        {
            let was = self.session.workspace.ik_mode;
            ui.selectable_value(&mut self.session.workspace.ik_mode, false, "Giro (FK)")
                .on_hover_text("Girar el hueso y sus descendientes.");
            ui.selectable_value(&mut self.session.workspace.ik_mode, true, "Objetivo (IK)")
                .on_hover_text("Arrastrar el extremo para doblar la cadena.");
            if was != self.session.workspace.ik_mode {
                self.bones.cancel_drag();
            }
        }
    }
    pub(in crate::ui::bones) fn bone_picker(&mut self, ui: &mut Ui, c: &Character, s: Selection) {
        let old = self.session.workspace.active_bone.clone();
        let mut selected = old.clone();
        ui.add_enabled_ui(!self.bones.changed, |ui| {
            ComboBox::from_id_salt("hueso activo")
                .width(ui.available_width() - 9.)
                .selected_text(selected.as_deref().unwrap_or("Elegir hueso"))
                .show_ui(ui, |ui| {
                    for b in c.bones.iter().filter(|b| b.layer == s.layer) {
                        ui.selectable_value(&mut selected, Some(b.name.clone()), &b.name);
                    }
                })
                .response
                .on_hover_text(
                    "Elegir el hueso activo de esta capa. También podés hacer clic sobre el tramo.",
                );
        });
        if selected != old {
            self.session.workspace.active_bone = selected;
            self.session.workspace.active_joint = None;
            self.sync_bones(c, s);
        }
    }
    pub(in crate::ui::bones) fn structure_inspector(
        &mut self,
        ui: &mut Ui,
        c: &Character,
        s: Selection,
    ) {
        let drawing = self.bones.structure.drawing();
        if !drawing && c.bones.iter().any(|b| b.layer == s.layer) {
            self.bone_picker(ui, c, s);
        }
        if drawing || self.bones.active.is_none() {
            line_title(ui, "Nueva cadena");
            ui.add(
                TextEdit::singleline(&mut self.bones.name)
                    .hint_text("Nombre de los tramos")
                    .desired_width(ui.available_width()),
            )
            .on_hover_text("Opcional. Los tramos siguientes reciben un número.");
            ui.label(if self.bones.structure.points.is_empty() {
                "Marcá el origen y luego cada articulación.".into()
            } else {
                format!(
                    "{} puntos · Enter o Esc para terminar",
                    self.bones.structure.points.len()
                )
            });
            ui.add_space(5.);
        }
        if !drawing
            && let Some(active) = self.bones.active.clone()
            && let Ok(b) = crate::rig::find(c, s.layer, &active)
        {
            ui.horizontal_wrapped(|ui| {
                for (j, l) in [
                    (None, "Tramo"),
                    (Some(Joint::Head), "Origen"),
                    (Some(Joint::Tip), "Punta"),
                ] {
                    ui.selectable_value(&mut self.session.workspace.active_joint, j, l)
                        .on_hover_text("Elegir el elemento para editar.");
                }
            });
            if let Some(j) = self.session.workspace.active_joint {
                let mut xy = if j == Joint::Head {
                    crate::skeleton::rest_head(c, b)
                } else {
                    b.tip
                };
                ui.horizontal(|ui| {
                    let x = ui.add(
                        DragValue::new(&mut xy[0])
                            .range(0..=c.width as i32 - 1)
                            .prefix("X "),
                    );
                    let y = ui.add(
                        DragValue::new(&mut xy[1])
                            .range(0..=c.height as i32 - 1)
                            .prefix("Y "),
                    );
                    if x.changed() || y.changed() {
                        self.edit(Edit::MoveBoneJoint {
                            name: active.clone(),
                            joint: j,
                            to: xy,
                        });
                    }
                });
            }
        }
        line_title(ui, "Vínculo de píxeles");
        self.capture_controls(ui, !drawing && self.bones.active.is_some());
        let active = self.bones.active.clone();
        if !self.bones.capture_area {
            let count = self
                .session
                .workspace
                .region
                .as_ref()
                .map_or(0, PixelArea::count);
            ui.horizontal_wrapped(|ui| {
                if self.bones.structure.picking {
                    if ui
                        .button("Volver al esqueleto")
                        .on_hover_text("Conservar la selección y volver a los puntos del hueso.")
                        .clicked()
                    {
                        self.set_tool(Tool::Bone);
                    }
                } else if ui
                    .add_enabled(!drawing, Button::new("Elegir con lazo"))
                    .on_hover_text("Rodear los píxeles pintados de esta capa para vincularlos.")
                    .on_disabled_hover_text("Terminá la cadena para cambiar su selección.")
                    .clicked()
                {
                    self.session.workspace.selection_shape = RegionShape::Lasso;
                    self.session.workspace.selection_combine = Combine::Replace;
                    self.bones.structure.picking = true;
                    self.set_tool(Tool::Magic);
                    self.session.workspace.tab = Tab::Rig;
                }
                if count > 0 {
                    ui.label(format!("{count} px seleccionados"));
                }
            });
        }
        let Some(name) = active.filter(|_| !drawing) else {
            return;
        };
        let bound = self
            .bones
            .structure
            .owned
            .as_ref()
            .map_or(0, PixelArea::count);
        let valid = self.bones.capture_area
            || self
                .session
                .workspace
                .region
                .as_ref()
                .is_some_and(|m| m.count() > 0);
        let label = if self.bones.capture_area {
            "Vincular área"
        } else {
            "Vincular selección"
        };
        if ui
            .add_enabled(valid, Button::new(label))
            .on_hover_text(format!(
                "Reemplazar los píxeles que mueve {name} en este cuadro."
            ))
            .on_disabled_hover_text("Dibujá la selección con el lazo o con otro selector.")
            .clicked()
        {
            self.bind_pixels(&name);
            return;
        }
        let mut show = !self.bones.structure.hide_pixels;
        if ui
            .checkbox(&mut show, format!("Mostrar vínculo · {bound} px"))
            .on_hover_text("Resaltar en naranja los píxeles que pertenecen a este hueso.")
            .changed()
        {
            self.bones.structure.hide_pixels = !show;
        }
        ui.add_space(5.);
        ui.separator();
        ui.collapsing("Propiedades del hueso", |ui| {
            ui.add(
                TextEdit::singleline(&mut self.bones.name)
                    .hint_text("Nombre del hueso")
                    .desired_width(ui.available_width()),
            );
            if ui
                .add_enabled(
                    !self.bones.name.trim().is_empty() && self.bones.name.trim() != name,
                    Button::new("Renombrar"),
                )
                .clicked()
            {
                let new = self.bones.name.trim().to_owned();
                match self.session.edit(
                    s,
                    Edit::RenameBone {
                        name: name.clone(),
                        new: new.clone(),
                    },
                ) {
                    Ok(()) => {
                        self.session.workspace.active_bone = Some(new);
                        self.after_edit();
                    }
                    Err(e) => self.note(e),
                }
            }
            self.joint_controls(ui, c, s, Some(&name));
        });
        let split = ui
            .button("Insertar articulación…")
            .on_hover_text("Dividir este tramo en dos. También podés hacer clic derecho sobre él.");
        if split.clicked() {
            self.open_split(c, s, &name, 0.5, split.rect.left_bottom());
        }
    }
}
