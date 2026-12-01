use super::forms::Kind;
use super::*;
use crate::edit::FrameMode;

impl Editor {
    pub(super) fn inspector(&mut self, ctx: &Context) {
        let p = self.session.snapshot();
        let s = self.session.selection();
        let c = &p.characters[s.character];
        let clip = s.clip.map(|i| &c.clips[i]);
        SidePanel::right("inspector").default_width(267.).width_range(198. ..=380.)
            .frame(frame(PANEL,12,10)).show(ctx,|ui|{
                txt(ui,"Inspector",bold(19.),TEXT);
                ui.add_space(5.);
                let tabs=[(Tab::Drawing,"Capas"),(Tab::Animation,"Animación"),(Tab::Onion,"Cebolla"),(Tab::Rig,"Huesos")];
                let mut selected=self.session.workspace.tab;
                if ui.available_width()>=224. {
                    ui.horizontal(|ui|{
                        ui.spacing_mut().item_spacing.x=1.;
                        ui.spacing_mut().button_padding=vec2(5.,4.);
                        for (t,name) in tabs {
                            let r=ui.selectable_value(&mut selected,t,name);
                            if t==selected {ui.painter().line_segment([r.rect.left_bottom()+vec2(4.,1.),r.rect.right_bottom()+vec2(-4.,1.)],Stroke::new(2.0_f32,ACCENT));}
                        }
                    });
                }else{
                    ComboBox::from_id_salt("sección del inspector").width(ui.available_width()-10.)
                        .selected_text(tabs.iter().find(|(t,_)|*t==selected).unwrap().1).show_ui(ui,|ui|{
                            for (t,n) in tabs{ui.selectable_value(&mut selected,t,n);}
                        });
                }
                if selected!=self.session.workspace.tab && selected==Tab::Rig {self.set_tool(Tool::Bone);}
                self.session.workspace.tab=selected;
                ui.add_space(5.);ui.separator();
                if let Some(clip)=clip {
                    TopBottomPanel::bottom("monitor de animación").frame(frame(PANEL,0,4)).show_inside(ui,|ui|{
                        CollapsingHeader::new(RichText::new("Vista previa").font(bold(13.)))
                            .id_salt("monitor plegable").default_open(ctx.screen_rect().height()>630.)
                            .show(ui,|ui|{
                                let height=(ctx.screen_rect().height()*0.13).clamp(65.,150.);
                                let (rect,_)=ui.allocate_exact_size(vec2(ui.available_width(),height),Sense::hover());
                                checker(ui.painter(),rect,8.);
                                let index=self.preview_frame.min(clip.frames.len()-1);
                                let tex=self.texture(ctx,&p,Selection{frame:index,..s},0);
                                sprite(ui.painter(),tex,[c.width,c.height],rect.shrink(5.));
                                ui.horizontal(|ui|{
                                    let w=&mut self.session.workspace;
                                    if ui.add_enabled(clip.frames.len()>1,Button::new(if w.preview_running{"Pausar"}else{"Reproducir"}).small())
                                        .on_hover_text("Controlar la vista previa mientras seguís dibujando.").clicked(){w.preview_running^=true;}
                                    txt(ui,&format!("{:.1} fps",clip.average_fps()),mono(11.),MUTED);
                                });
                            });
                    });
                }
                ScrollArea::vertical().id_salt(("propiedades",selected as u8)).auto_shrink([false,false]).show(ui,|ui|{
                    ui.add_space(5.);
                    match selected {
                        Tab::Drawing=>self.layer_properties(ui,c,s),
                        Tab::Animation=>self.animation_properties(ui,clip,s),
                        Tab::Onion=>self.onion_controls(ui,clip),
                        Tab::Rig=>self.bone_inspector(ui,c,s),
                    }
                    ui.add_space(8.);
                });
            });
    }
    fn animation_properties(&mut self, ui: &mut Ui, clip: Option<&Clip>, s: Selection) {
        let Some(clip) = clip else {
            line_title(ui, "Pose base");
            if button(
                ui,
                Some(Icon::Plus),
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
        let origin = usize::from(self.session.workspace.frame_number_origin);
        object_title(ui, &clip.name, "Animación activa");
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
        if button(ui, Some(Icon::Tuning), "Configurar animación", "Ajustá la cantidad de cuadros, el tiempo total o los FPS y elegí cómo repartir las duraciones.", Tone::Soft).clicked() {
            self.begin(Kind::Rate);
        }
        ui.add_space(7.);
        ui.separator();
        ui.add_space(4.);
        line_title(ui, &format!("Cuadro {:02}", s.frame + origin));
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
                .on_hover_text("Insertá un cuadro transparente con las capas del sprite.")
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
        ui.collapsing("Etiquetas de bucle", |ui| {
            ui.horizontal(|ui| {
                ui.label("Rango de reproducción");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if button(
                        ui,
                        Some(Icon::Plus),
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
                            format!("{} · {}–{}", t.name, t.from + origin, t.to + origin),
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
        });
    }
    fn onion_controls(&mut self, ui: &mut Ui, clip: Option<&Clip>) {
        use crate::onion::OnionMode;
        let Some(clip) = clip else {
            ui.label("La piel de cebolla compara cuadros de una animación.");
            if ui.button("Crear animación…").clicked() {
                self.begin(Kind::Clip);
            }
            return;
        };
        object_title(ui, &clip.name, "Referencias de animación");
        let w = &mut self.session.workspace;
        ui.checkbox(&mut w.onion, "Piel de cebolla")
            .on_hover_text("Mostrar las poses vecinas al editar (O).");
        ui.add_space(4.);
        ui.separator();
        line_title(ui, "Cuadros de referencia");
        Grid::new("distancias de cebolla")
            .num_columns(2)
            .spacing(vec2(12., 5.))
            .show(ui, |ui| {
                ui.label("Anteriores");
                ui.add(DragValue::new(&mut w.onion_previous).range(0..=8));
                ui.end_row();
                ui.checkbox(&mut w.onion_next, "Siguientes")
                    .on_hover_text("Comparar también las poses posteriores.");
                ui.add_enabled(
                    w.onion_next,
                    DragValue::new(&mut w.onion_next_count).range(0..=8),
                );
                ui.end_row();
            });
        ui.checkbox(&mut w.onion_layer_only, "Solo capa actual")
            .on_hover_text("Aislar la capa elegida en todas las referencias.");
        ui.checkbox(&mut w.onion_wrap, "Recorrer el bucle")
            .on_hover_text("Continuar por el otro extremo de la etiqueta o animación.");
        ui.add_space(4.);
        ui.separator();
        line_title(ui, "Aspecto");
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut w.onion_mode, OnionMode::Tinted, "Tintes")
                .on_hover_text("Dar un color propio a cada dirección.");
            ui.selectable_value(&mut w.onion_mode, OnionMode::Merged, "Color original")
                .on_hover_text("Fusionar las referencias conservando sus colores.");
        });
        Grid::new("aspecto de cebolla")
            .num_columns(2)
            .spacing(vec2(12., 5.))
            .show(ui, |ui| {
                if w.onion_mode == OnionMode::Tinted {
                    ui.label("Tinte anterior");
                    edit_color(ui, &mut w.tint_previous, "Elegir tinte anterior");
                    ui.end_row();
                    ui.label("Tinte siguiente");
                    edit_color(ui, &mut w.tint_next, "Elegir tinte siguiente");
                    ui.end_row();
                }
                ui.label("Opacidad");
                ui.add(
                    DragValue::new(&mut w.onion_alpha)
                        .range(0..=100)
                        .suffix(" %"),
                )
                .on_hover_text("Atenuar las referencias más lejanas.");
                ui.end_row();
            });
        ui.horizontal_wrapped(|ui| {
            ui.label("Posición");
            ui.selectable_value(&mut w.onion_front, false, "Detrás")
                .on_hover_text("Dibujar las referencias detrás del sprite.");
            ui.selectable_value(&mut w.onion_front, true, "Delante")
                .on_hover_text("Superponer las referencias al sprite.");
        });
    }
}
