use super::*;

pub(super) struct SplitDialog {
    source: String,
    child: String,
    percent: f32,
    selection: Selection,
    revision: u64,
    position: Pos2,
    error: Option<String>,
}

impl Editor {
    pub(super) fn open_split(
        &mut self,
        c: &Character,
        s: Selection,
        name: &str,
        t: f32,
        pos: Pos2,
    ) {
        if self.bones.pending_pose() {
            self.note("Aplicá o descartá la pose antes de insertar una articulación.");
            return;
        }
        if !c.layers[s.layer].visible {
            self.note("Mostrá la capa para editar su esqueleto.");
            return;
        }
        let child = (2..)
            .map(|i| {
                let suffix = format!(" {i}");
                let stem: String = name.chars().take(64 - suffix.len()).collect();
                format!("{stem}{suffix}")
            })
            .find(|candidate| {
                c.bones
                    .iter()
                    .all(|b| b.name.to_lowercase() != candidate.to_lowercase())
            })
            .unwrap();
        self.session.workspace.playing = false;
        self.bones.split = Some(SplitDialog {
            source: name.to_owned(),
            child,
            percent: (100. * t).clamp(1., 99.),
            selection: s,
            revision: self.session.revision(),
            position: pos,
            error: None,
        });
    }
    pub(super) fn split_at_pointer(
        &mut self,
        c: &Character,
        s: Selection,
        pos: Pos2,
        rect: Rect,
        scale: f32,
    ) -> bool {
        let f = c.frame(s).unwrap();
        let screen = |p: [f32; 2]| rect.min + vec2((p[0] + 0.5) * scale, (p[1] + 0.5) * scale);
        let closest = c
            .bones
            .iter()
            .filter(|b| {
                c.layers[b.layer].visible
                    && (self.session.workspace.rig_mode == RigMode::Pose || b.layer == s.layer)
            })
            .filter_map(|b| {
                let (head, tip) = if self.session.workspace.rig_mode == RigMode::Edit {
                    (crate::skeleton::rest_head(c, b), b.tip.map(|v| v as f32))
                } else {
                    let p = crate::skeleton::world(c, f, b);
                    (p.pivot, b.end(p))
                };
                let a = screen(head.map(|v| v as f32));
                let axis = screen(tip) - a;
                if axis.length_sq() < 0.01 {
                    return None;
                }
                let t = ((pos - a).dot(axis) / axis.length_sq()).clamp(0., 1.);
                let distance = pos.distance(a + axis * t);
                (distance <= 8.).then_some((b, t, distance))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((bone, t, _)) = closest else {
            return false;
        };
        self.open_split(
            c,
            Selection {
                layer: bone.layer,
                ..s
            },
            &bone.name,
            t,
            pos,
        );
        true
    }
    pub(super) fn bone_dialog(&mut self, ctx: &Context) {
        let Some(mut d) = self.bones.split.take() else {
            return;
        };
        if self.session.revision() != d.revision {
            self.note("El documento cambió. Volvé a elegir el punto del hueso.");
            return;
        }
        let mut insert = false;
        let mut cancel = ctx.input(|i| i.key_pressed(Key::Escape));
        Window::new("Insertar articulación")
            .id(Id::new("dividir segmento de hueso"))
            .collapsible(false)
            .resizable(false)
            .default_width(265.)
            .current_pos(d.position)
            .constrain(true)
            .show(ctx, |ui| {
                ui.label(format!("Tramo · {}", d.source));
                ui.label("Nombre del nuevo hueso");
                ui.add(TextEdit::singleline(&mut d.child).desired_width(ui.available_width()));
                ui.add(
                    Slider::new(&mut d.percent, 1.0..=99.0)
                        .text("Posición %")
                        .max_decimals(1),
                )
                .on_hover_text("Distancia desde el pivote. 50 % divide el tramo por la mitad.");
                if let Some(error) = &d.error {
                    ui.colored_label(AMBER, error);
                }
                ui.horizontal(|ui| {
                    insert = ui
                        .add_enabled(!d.child.trim().is_empty(), Button::new("Insertar"))
                        .on_hover_text(
                            "Repartir los píxeles entre los dos tramos en todos los cuadros.",
                        )
                        .clicked();
                    cancel |= ui.button("Cancelar").clicked();
                });
            });
        if cancel {
            return;
        }
        if insert {
            let name = d.child.trim().to_owned();
            match self.session.edit(
                d.selection,
                Edit::SplitBone {
                    name: d.source.clone(),
                    child: name.clone(),
                    at: d.percent / 100.,
                },
            ) {
                Ok(()) => {
                    self.after_edit();
                    self.session.workspace.rig_mode = RigMode::Edit;
                    self.session.workspace.active_bone = Some(name);
                    self.session.workspace.active_joint = Some(crate::rig::Joint::Head);
                    self.bones.cancel_drag();
                    return;
                }
                Err(e) => d.error = Some(e),
            }
        }
        self.bones.split = Some(d);
    }
    pub(super) fn capture_controls(&mut self, ui: &mut Ui, existing: bool) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.bones.capture_area, false, "Selección exacta")
                .on_hover_text("Vincular los píxeles pintados de la selección.");
            ui.selectable_value(&mut self.bones.capture_area, true, "Área del hueso")
                .on_hover_text("Vincular los píxeles dentro del perfil del tramo.");
        });
        if !self.bones.capture_area {
            return;
        }
        let e = &mut self.bones.envelope;
        let mut commit = false;
        let j = if existing {
            self.session.workspace.active_joint
        } else {
            None
        };
        for (joint, v, title) in [
            (crate::rig::Joint::Head, &mut e.head, "Radio del origen"),
            (crate::rig::Joint::Tip, &mut e.tip, "Radio de la punta"),
        ] {
            if j.is_none() || j == Some(joint) {
                let r = ui.add(Slider::new(v, 0..=64).text(title).suffix(" px"));
                commit |= r.drag_stopped() || r.changed() && !r.dragged();
            }
        }
        use crate::rig::Cap;
        let caps = [
            (Cap::Round, "Redondo"),
            (Cap::Flat, "Recto"),
            (Cap::Square, "Cuadrado"),
            (Cap::Ellipse, "Elipse"),
        ];
        ComboBox::from_label("Perfil")
            .selected_text(caps.iter().find(|(c, _)| *c == e.cap).unwrap().1)
            .show_ui(ui, |ui| {
                for (cap, label) in caps {
                    commit |= ui.selectable_value(&mut e.cap, cap, label).changed();
                }
            });
        let value = *e;
        self.bones.reach = value.legacy_reach();
        if commit
            && existing
            && let Some(name) = self.session.workspace.active_bone.clone()
            && {
                let s = self.session.selection();
                let c = &self.session.project().characters[s.character];
                crate::rig::find(c, s.layer, &name).is_ok_and(|b| {
                    b.envelope
                        .unwrap_or_else(|| crate::rig::Influence::uniform(b.reach.unwrap_or(4)))
                        != value
                })
            }
        {
            self.edit(Edit::SetBoneEnvelope {
                name,
                envelope: value,
            });
        }
    }
}
pub(super) fn influence(
    p: &Painter,
    r: Rect,
    scale: f32,
    c: &Character,
    a: [i32; 2],
    b: [i32; 2],
    e: crate::rig::Influence,
) {
    let mask = crate::selection::Area::from_fn(c.width, c.height, |x, y| {
        e.contains([x as i32, y as i32], a, b)
    });
    if let crate::selection::Area::Pixels { runs } = &mask {
        for &[y, l, h] in runs {
            let at = r.min + vec2(l as f32 * scale, y as f32 * scale);
            p.rect_filled(
                Rect::from_min_size(at, vec2((h - l + 1) as f32 * scale, scale)),
                0,
                Color32::from_rgba_unmultiplied(255, 133, 38, 32),
            );
        }
    }
    for path in super::outline::paths(&mask) {
        let points = path
            .iter()
            .map(|&[x, y]| r.min + vec2(x as f32, y as f32) * scale)
            .collect();
        p.add(Shape::line(points, Stroke::new(1.0_f32, AMBER)));
    }
}
