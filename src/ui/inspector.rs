use super::forms::Kind;
use super::*;
use crate::edit::FrameMode;

impl Editor {
    pub(super) fn inspector(&mut self, ctx: &Context) {
        let p = self.session.snapshot();
        let s = self.session.selection();
        let c = &p.characters[s.character];
        let clip = s.clip.map(|i| &c.clips[i]);
        SidePanel::right("inspector")
            .default_width(260.)
            .width_range(198. ..=380.)
            .frame(frame(PANEL, 14, 13))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    txt(ui, "\u{e9e9}", glyph(14.), ACCENT);
                    txt(ui, "Inspector", bold(17.), TEXT);
                });
                ui.add_space(6.);
                frame(BG, 3, 3).corner_radius(6).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.;
                        for (tab, name, tip) in [
                            (
                                Tab::Animation,
                                "Animación",
                                "Duraciones, cuadros y etiquetas de bucle.",
                            ),
                            (
                                Tab::Drawing,
                                "Capas",
                                "Capas, efectos y ajustes de la herramienta.",
                            ),
                            (
                                Tab::Onion,
                                "Cebolla",
                                "Cuadros de referencia, tintes y posición respecto al sprite.",
                            ),
                        ] {
                            if button(
                                ui,
                                ' ',
                                name,
                                tip,
                                if self.session.workspace.tab == tab {
                                    Tone::Selected
                                } else {
                                    Tone::Quiet
                                },
                            )
                            .clicked()
                            {
                                self.session.workspace.tab = tab;
                            }
                        }
                    });
                });
                ui.add_space(6.);
                ScrollArea::vertical()
                    .id_salt("propiedades")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match self.session.workspace.tab {
                            Tab::Animation => self.animation_properties(ui, clip, s),
                            Tab::Drawing => self.precision(ui, c, s),
                            Tab::Onion => self.onion_controls(ui, clip),
                        }
                        ui.add_space(10.);
                        ui.separator();
                        ui.add_space(6.);
                        ui.horizontal(|ui| {
                            line_title(ui, "Vista previa");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let run = self.session.workspace.preview_running;
                                ui.add_enabled_ui(clip.is_some_and(|a| a.frames.len() > 1), |ui| {
                                    if button(
                                        ui,
                                        if run { '\u{e769}' } else { '\u{e768}' },
                                        "",
                                        "Reproducir o pausar vista previa",
                                        Tone::Quiet,
                                    )
                                    .clicked()
                                    {
                                        self.session.workspace.preview_running = !run;
                                    }
                                });
                            });
                        });
                        let height = if ctx.screen_rect().height() < 675. {
                            87.
                        } else {
                            124.
                        };
                        let (r, _) = ui.allocate_exact_size(
                            vec2(ui.available_width(), height),
                            Sense::hover(),
                        );
                        checker(ui.painter(), r, 8.);
                        ui.painter().rect_stroke(
                            r,
                            3,
                            Stroke::new(1.0_f32, EDGE),
                            StrokeKind::Inside,
                        );
                        let idx = clip
                            .map(|a| self.preview_frame.min(a.frames.len() - 1))
                            .unwrap_or(0);
                        let tex = self.texture(ctx, &p, Selection { frame: idx, ..s }, 0);
                        sprite(ui.painter(), tex, [c.width, c.height], r.shrink(4.));
                        ui.horizontal(|ui| {
                            txt(ui, &c.name, body(12.), MUTED);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let speed = clip
                                    .map(|a| {
                                        let total: u32 =
                                            a.frames.iter().map(|f| f.duration_ms).sum();
                                        let rate = 1000. * a.frames.len() as f64 / total as f64;
                                        let avg = a
                                            .frames
                                            .iter()
                                            .any(|f| f.duration_ms != a.frames[0].duration_ms);
                                        format!(
                                            "{} fps{}",
                                            if rate.fract() < 0.01 {
                                                format!("{rate:.0}")
                                            } else {
                                                format!("{rate:.1}")
                                            },
                                            if avg { " prom." } else { "" }
                                        )
                                    })
                                    .unwrap_or_else(|| "Pose base".into());
                                txt(ui, &speed, mono(10.5), MUTED);
                            });
                        });
                    });
            });
    }
    fn animation_properties(&mut self, ui: &mut Ui, clip: Option<&Clip>, s: Selection) {
        let Some(clip) = clip else {
            line_title(ui, "Pose base");
            if button(
                ui,
                '\u{e710}',
                "Crear animación",
                "Copiá esta pose al primer cuadro de un nuevo clip.",
                Tone::Selected,
            )
            .clicked()
            {
                self.begin(Kind::Clip);
            }
            return;
        };
        ui.add_space(5.);
        txt(ui, "Duración total", body(12.), MUTED);
        txt(
            ui,
            &super::timeline::timecode(clip.total_ms()),
            mono(25.),
            ACCENT,
        );
        ui.horizontal(|ui| {
            txt(
                ui,
                &format!("{} cuadros", clip.frames.len()),
                body(13.),
                TEXT,
            );
            ui.separator();
            txt(
                ui,
                &format!("{:.2} fps medios", clip.average_fps()),
                body(13.),
                TEXT,
            );
        });
        ui.add_space(5.);
        if button(ui, '\u{e713}', "Configurar animación", "Ajustá la cantidad de cuadros, el tiempo total o los FPS y elegí cómo repartir las duraciones.", Tone::Soft).clicked() {
            self.begin(Kind::Rate);
        }
        ui.add_space(7.);
        ui.separator();
        ui.add_space(4.);
        line_title(ui, &format!("Cuadro {:02}", s.frame + 1));
        ui.horizontal(|ui| {
            ui.label("Entrada");
            txt(
                ui,
                &super::timeline::timecode(clip.start_ms(s.frame)),
                mono(12.),
                MUTED,
            );
        });
        let mut ms = clip.frames[s.frame].duration_ms;
        ui.horizontal(|ui| {
            ui.label("Duración");
            if ui.add(DragValue::new(&mut ms).range(20..=10000).suffix(" ms").update_while_editing(false))
                .on_hover_text("Tiempo en pantalla de este cuadro. Hacé clic para escribir o arrastrá para ajustar.").changed() {
                self.edit(Edit::Duration{ms, all:false});
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .small_button("Duplicar")
                .on_hover_text("Insertá una copia editable después de este cuadro.")
                .clicked()
            {
                self.add_frame(FrameMode::Copy);
            }
            if ui
                .small_button("Vacío")
                .on_hover_text("Insertá un cuadro transparente con las capas del personaje.")
                .clicked()
            {
                self.add_frame(FrameMode::Blank);
            }
            if ui
                .add_enabled(clip.frames.len() > 1, Button::new("Eliminar").small())
                .on_hover_text("Quitá el cuadro seleccionado. Deshacer lo recupera.")
                .clicked()
            {
                self.begin(Kind::RemoveFrame);
            }
        });
        if ui.add_enabled(s.frame+1<clip.frames.len(),Button::new("Fusionar con el siguiente").small()).on_hover_text("Superpone el cuadro siguiente al actual en cada capa y suma sus duraciones. Deshacer recupera ambos.").clicked(){self.edit(Edit::MergeNextFrame);}
        ui.add_space(5.);
        ui.separator();
        ui.horizontal(|ui| {
            line_title(ui, "Bucle");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(
                    ui,
                    '\u{e710}',
                    "",
                    "Crear una etiqueta con un rango de cuadros",
                    Tone::Quiet,
                )
                .clicked()
                {
                    self.begin(Kind::Tag);
                }
            });
        });
        let old = self.session.workspace.active_tag.clone();
        let mut selected = old.clone();
        ComboBox::from_id_salt("etiqueta de bucle")
            .selected_text(old.as_deref().unwrap_or("Animación completa"))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut selected, None, "Animación completa");
                for t in &clip.tags {
                    ui.selectable_value(
                        &mut selected,
                        Some(t.name.clone()),
                        format!("{} · {}–{}", t.name, t.from + 1, t.to + 1),
                    );
                }
            })
            .response
            .on_hover_text("Repite únicamente los cuadros de la etiqueta elegida.");
        if selected != old {
            self.session.workspace.active_tag = selected;
            let (first, last) = self.session.workspace.playback_bounds(clip);
            if !(first..=last).contains(&s.frame) {
                self.select(Selection { frame: first, ..s });
            }
        }
        if let Some(name) = &self.session.workspace.active_tag
            && let Some(t) = clip.tags.iter().find(|t| &t.name == name)
        {
            ui.horizontal(|ui| {
                if ui.small_button("Editar etiqueta").clicked() {
                    self.edit_tag(t);
                }
                if ui
                    .small_button("Quitar etiqueta")
                    .on_hover_text("Elimina el rango y conserva sus cuadros.")
                    .clicked()
                {
                    self.edit(Edit::RemoveTag {
                        name: t.name.clone(),
                    });
                }
            });
        }
    }
    fn precision(&mut self, ui: &mut Ui, c: &Character, s: Selection) {
        ui.horizontal(|ui| {
            line_title(ui, "Capas del personaje");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, '\u{e710}', "", "Añadir capa", Tone::Quiet).clicked() {
                    self.begin(Kind::Layer);
                }
            });
        });
        for (i, l) in c.layers.iter().enumerate().rev() {
            ui.horizontal(|ui| {
                let visibility = if l.visible { '\u{e890}' } else { '\u{ed1a}' };
                if button(
                    ui,
                    visibility,
                    "",
                    if l.visible {
                        "Ocultar capa"
                    } else {
                        "Mostrar capa"
                    },
                    Tone::Quiet,
                )
                .clicked()
                {
                    self.edit_at(
                        Selection { layer: i, ..s },
                        Edit::SetLayer {
                            name: None,
                            visible: Some(!l.visible),
                            opacity: None,
                        },
                    );
                }
                let (r, resp) = row(ui, 25., s.layer == i, &l.name);
                ui.painter().with_clip_rect(r).text(
                    r.left_center() + vec2(7., 0.),
                    Align2::LEFT_CENTER,
                    &l.name,
                    body(13.),
                    TEXT,
                );
                if resp.clicked() {
                    self.select(Selection { layer: i, ..s });
                }
                resp.context_menu(|ui| {
                    for (label, kind) in [
                        ("Renombrar…", Kind::RenameLayer),
                        ("Eliminar…", Kind::RemoveLayer),
                    ] {
                        if (kind != Kind::RemoveLayer || c.layers.len() > 1)
                            && ui.button(label).clicked()
                        {
                            ui.close_menu();
                            self.select(Selection { layer: i, ..s });
                            self.begin(kind);
                        }
                    }
                });
            });
        }
        if button(
            ui,
            '\u{e771}',
            "Efectos de capa",
            "Ajustá tono, saturación, brillo, contraste y modo de fusión con vista previa.",
            Tone::Soft,
        )
        .clicked()
        {
            self.begin(Kind::Effects);
        }
        if ui
            .small_button("Duplicar capa")
            .on_hover_text("Copia esta capa y sus píxeles en todas las poses y animaciones.")
            .clicked()
        {
            self.edit(Edit::DuplicateLayer {
                name: format!("{} copia", c.layers[s.layer].name),
            });
        }
        let mut opacity = c.layers[s.layer].opacity;
        ui.horizontal(|ui| {
            ui.label("Opacidad");
            if ui
                .add(DragValue::new(&mut opacity).range(0..=255))
                .on_hover_text("0 es transparente y 255 es opaco")
                .changed()
            {
                self.edit(Edit::SetLayer {
                    name: None,
                    visible: None,
                    opacity: Some(opacity),
                });
            }
        });
        if c.layers.len() > 1 {
            ui.horizontal(|ui| {
                if s.layer + 1 < c.layers.len()
                    && ui
                        .small_button("Subir capa")
                        .on_hover_text(
                            "Mueve esta capa delante de la siguiente en todas las poses.",
                        )
                        .clicked()
                {
                    self.edit(Edit::MoveLayer { to: s.layer + 1 });
                }
                if s.layer > 0
                    && ui
                        .small_button("Bajar capa")
                        .on_hover_text("Mueve esta capa detrás de la anterior en todas las poses.")
                        .clicked()
                {
                    self.edit(Edit::MoveLayer { to: s.layer - 1 });
                }
            });
        }
        ui.add_space(4.);
        ui.separator();
        line_title(ui, "Dibujo");
        ui.horizontal(|ui| {
            ui.label("Pincel");
            ui.add(
                DragValue::new(&mut self.session.workspace.size)
                    .range(1..=8)
                    .suffix(" px"),
            );
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            for (code, tip, dx, dy, flip) in [
                ('↔', "Voltear horizontalmente", 0, 0, true),
                ('←', "Mover a la izquierda", -1, 0, false),
                ('→', "Mover a la derecha", 1, 0, false),
                ('↑', "Mover arriba", 0, -1, false),
                ('↓', "Mover abajo", 0, 1, false),
            ] {
                if ui
                    .small_button(code.to_string())
                    .on_hover_text(tip)
                    .clicked()
                {
                    self.transform(flip, dx, dy);
                }
            }
        });
        self.brush_controls(ui);
    }
    fn brush_controls(&mut self, ui: &mut Ui) {
        let w = &mut self.session.workspace;
        ui.checkbox(&mut w.pixel_perfect,"Píxel perfecto").on_hover_text("Con lápiz o borrador de 1 px, limpia los escalones en las esquinas de una línea libre.");
        if w.tool == Tool::Gradient {
            ui.horizontal(|ui| {
                ui.label("Inicio");
                edit_color(ui, &mut w.color, "Color inicial del degradado");
                ui.label("Fin");
                edit_color(ui, &mut w.secondary, "Color final del degradado");
            });
            ui.horizontal(|ui| {
                ui.label("Niveles");
                ui.add(DragValue::new(&mut w.gradient_steps).range(2..=64));
            });
            ui.checkbox(&mut w.dither, "Tramado")
                .on_hover_text("Alterna píxeles de niveles vecinos para suavizar el degradado.");
        }
    }
    fn onion_controls(&mut self, ui: &mut Ui, clip: Option<&Clip>) {
        use crate::onion::OnionMode;
        let w = &mut self.session.workspace;
        ui.add_enabled_ui(clip.is_some(),|ui|{
            ui.checkbox(&mut w.onion,"Piel de cebolla (O)").on_hover_text("Superpone referencias al editar. Reproducir oculta las referencias.");
            ui.add_space(5.);
            line_title(ui,"Cuadros de referencia");
            ui.horizontal(|ui|{ui.label("Anteriores");ui.add(DragValue::new(&mut w.onion_previous).range(0..=8));});
            ui.horizontal(|ui|{
                ui.checkbox(&mut w.onion_next,"Siguientes").on_hover_text("Incluye las poses que siguen al cuadro actual.");
                ui.add_enabled(w.onion_next,DragValue::new(&mut w.onion_next_count).range(0..=8));
            });
            ui.checkbox(&mut w.onion_layer_only,"Solo capa actual").on_hover_text("Aísla la capa seleccionada en todos los cuadros de referencia.");
            ui.checkbox(&mut w.onion_wrap,"Recorrer el bucle").on_hover_text("Al cruzar un extremo, continúa por el otro extremo de la etiqueta activa o del clip completo.");
            ui.add_space(4.);ui.separator();
            line_title(ui,"Composición");
            ui.horizontal(|ui|{
                ui.selectable_value(&mut w.onion_mode,OnionMode::Tinted,"Tintes").on_hover_text("Colorea las siluetas anteriores y siguientes por separado.");
                ui.selectable_value(&mut w.onion_mode,OnionMode::Merged,"Fusionar cuadros").on_hover_text("Superpone los cuadros con sus colores originales. Solo afecta a la referencia.");
            });
            if w.onion_mode==OnionMode::Tinted{ui.horizontal(|ui|{edit_color(ui,&mut w.tint_previous,"Tinte anterior");ui.label("Anterior");edit_color(ui,&mut w.tint_next,"Tinte siguiente");ui.label("Siguiente");});}
            ui.horizontal(|ui|{ui.label("Opacidad");ui.add(DragValue::new(&mut w.onion_alpha).range(0..=100).suffix(" %")).on_hover_text("Las referencias más alejadas se dibujan con menor opacidad.");});
            ui.horizontal(|ui|{
                ui.selectable_value(&mut w.onion_front,false,"Detrás").on_hover_text("Dibuja las referencias detrás del sprite actual.");
                ui.selectable_value(&mut w.onion_front,true,"Delante").on_hover_text("Superpone las referencias al sprite actual.");
            });
        });
    }
}
