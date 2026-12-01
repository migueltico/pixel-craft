use super::*;
use crate::rig;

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
            .filter(|b| c.layers[b.layer].visible)
            .filter_map(|b| {
                let p = rig::key(f, b.layer, &b.name)?.placement;
                let a = screen(p.pivot.map(|v| v as f32));
                let axis = screen(b.end(p)) - a;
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
                    self.session.workspace.edit_bone = Some(name.clone());
                    self.bones.choose(name);
                    return;
                }
                Err(e) => d.error = Some(e),
            }
        }
        self.bones.split = Some(d);
    }
    pub(super) fn capture_controls(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.bones.capture_area, false, "Selección exacta")
                .on_hover_text("Vincular los píxeles pintados de la selección actual.");
            ui.selectable_value(&mut self.bones.capture_area, true, "Área del hueso")
                .on_hover_text("Capturar píxeles alrededor de todo el tramo y sus puntas.");
        });
        if self.bones.capture_area {
            ui.add(Slider::new(&mut self.bones.reach, 1..=32).text("Alcance px"))
                .on_hover_text("Distancia máxima de captura desde el eje del hueso.");
        }
    }
    pub(super) fn binding_details(&mut self, ui: &mut Ui, c: &Character, s: Selection, name: &str) {
        ui.collapsing("Píxeles vinculados", |ui| {
            self.capture_controls(ui);
            let area = self.session.workspace.region.clone();
            let has_pixels = self.bones.capture_area || area.as_ref().is_some_and(|m| m.count() > 0);
            if ui.add_enabled(has_pixels && !self.bones.pending_pose(), Button::new("Incorporar píxeles"))
                .on_hover_text("Añadir al grupo de este cuadro los píxeles libres que entren en el área elegida.")
                .clicked()
            {
                self.edit(Edit::CaptureBone {
                    name: name.into(),
                    area,
                    reach: self.bones.capture_area.then_some(self.bones.reach),
                });
            }
        });
        let button = ui.button("Insertar articulación…").on_hover_text(
            "Dividir este hueso en dos. El clic derecho sobre un tramo elige el punto de corte.",
        );
        if button.clicked() {
            self.open_split(c, s, name, 0.5, button.rect.left_bottom());
        }
    }
}
pub(super) fn capsule(p: &Painter, a: Pos2, b: Pos2, r: f32) {
    let angle = (b - a).angle();
    let turn = std::f32::consts::PI;
    let points = (0..=14)
        .map(|i| b + Vec2::angled(angle - turn * 0.5 + turn * i as f32 / 14.) * r)
        .chain((0..=14).map(|i| a + Vec2::angled(angle + turn * 0.5 + turn * i as f32 / 14.) * r))
        .collect();
    p.add(Shape::convex_polygon(
        points,
        Color32::from_rgba_unmultiplied(255, 119, 36, 22),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(253, 139, 70, 160)),
    ));
}
