use super::forms::{Intent, Kind};
use super::*;

fn menu(ui: &mut Ui, label: &str) -> bool {
    let r = ui.button(label).clicked();
    if r {
        ui.close_menu();
    }
    r
}
pub(super) fn icon(ui: &mut Ui, icon: Icon, tip: &str, selected: bool) -> Response {
    button(
        ui,
        Some(icon),
        "",
        tip,
        if selected {
            Tone::Selected
        } else {
            Tone::Quiet
        },
    )
}
impl Editor {
    pub(super) fn header(&mut self, ctx: &Context) {
        TopBottomPanel::top("barra principal")
            .exact_height(58.)
            .frame(frame(Color32::from_rgb(29, 27, 30), 16, 0))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.image((self.logo.id(), Vec2::splat(33.)));
                    ui.add_space(3.);
                    txt(ui, "Pixel Craft", bold(24.), TEXT);
                    ui.add_space(8.);
                    ui.separator();
                    ui.add_space(5.);
                    let name = self.session.project().name.clone();

                    ui.menu_button("Archivo", |ui| {
                        if menu(ui, "Nuevo proyecto…") {
                            self.begin(Kind::New);
                        }
                        if menu(ui, "Abrir proyecto…") {
                            self.request_replace(Intent::Open);
                        }
                        if menu(ui,"Guardar"){self.save(false);}
                        if menu(ui, "Guardar como…") {
                            self.save(true);
                        }
                        if menu(ui, "Renombrar proyecto…") {
                            self.begin(Kind::RenameProject);
                        }
                        ui.separator();
                        if menu(ui, "Abrir ejemplo") {
                            self.request_replace(Intent::Example);
                        }
                        if menu(ui,"Abrir ejemplo de IK"){self.request_replace(Intent::IkExample);}
                        if menu(ui, "Atajos del editor") {
                            self.begin(Kind::Keys);
                        }
                    });
                    if ui.available_width()>555.{
                        txt(ui,&format!("Proyecto · {}",short(&name,26)),body(13.),MUTED).on_hover_text(&name);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if button(
                            ui,
                            Some(Icon::Export),
                            "Exportar",
                            "Exportar sprites",
                            Tone::Primary,
                        )
                        .clicked()
                        {
                            self.begin(Kind::Export);
                        }
                        if button(ui, Some(Icon::Save), "Guardar", "Guardar proyecto", Tone::Soft)
                            .clicked()
                        {
                            self.save(false);
                        }
                        ui.add_space(3.);
                        ui.separator();
                        ui.add_enabled_ui(self.session.can_redo(), |ui| {
                            if icon(ui, Icon::Redo, "Rehacer (Ctrl+Y)", false).clicked() {
                                self.travel(true);
                            }
                        });
                        ui.add_enabled_ui(self.session.can_undo(), |ui| {
                            if icon(ui, Icon::Undo, "Deshacer (Ctrl+Z)", false).clicked() {
                                self.travel(false);
                            }
                        });
                        ui.separator();
                        if button(ui, Some(Icon::Link), "IA", "Conectar una IA por MCP", Tone::Quiet)
                            .clicked()
                        {
                            self.begin(Kind::Connect);
                        }
                        if icon(ui, Icon::Keys, "Atajos del editor (F1). Configurá los botones del ratón y consultá la función de cada herramienta.", false).clicked() {
                            self.begin(Kind::Keys);
                        }
                    });
                });
            });
    }
    pub(super) fn footer(&mut self, ctx: &Context) {
        TopBottomPanel::bottom("barra de estado")
            .exact_height(25.)
            .frame(frame(BG, 13, 0))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(7., 8.), Sense::hover());
                    ui.painter().circle_filled(
                        r.center(),
                        3.,
                        if self.session.dirty() { AMBER } else { ACCENT },
                    );
                    txt(
                        ui,
                        if self.session.dirty() {
                            "Cambios sin guardar"
                        } else if self.session.file.is_some() {
                            "Proyecto guardado"
                        } else {
                            "Ejemplo editable"
                        },
                        body(11.5),
                        MUTED,
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let s = self.session.selection();
                        let c = &self.session.project().characters[s.character];
                        txt(
                            ui,
                            &format!("Capa · {}", short(&c.layers[s.layer].name, 28)),
                            body(11.5),
                            TEXT,
                        );
                        if s.clip.is_some() {
                            ui.separator();
                            txt(
                                ui,
                                &format!(
                                    "Cuadro {}",
                                    s.frame
                                        + usize::from(self.session.workspace.frame_number_origin)
                                ),
                                mono(11.),
                                AMBER,
                            );
                        }
                        ui.separator();
                        if let Some(mask) = &self.session.workspace.region {
                            txt(
                                ui,
                                &format!("{} px seleccionados", mask.count()),
                                body(11.5),
                                TEXT,
                            );
                            ui.separator();
                        }
                        let coords = self
                            .board
                            .hover
                            .map(|[x, y]| format!("{x}, {y}"))
                            .unwrap_or_else(|| "—, —".into());
                        txt(ui, &coords, mono(10.5), MUTED);
                        ui.separator();
                        let w = &self.session.workspace;
                        let label = if matches!(w.tool, Tool::Pencil | Tool::Eraser) {
                            format!("{} · {} px", w.tool.label(), w.size)
                        } else {
                            w.tool.label().into()
                        };
                        txt(ui, &label, body(11.5), MUTED);
                    });
                });
            });
    }
    pub(super) fn library(&mut self, ctx: &Context) {
        let p = self.session.snapshot();
        let s = self.session.selection();
        SidePanel::left("biblioteca")
            .default_width(246.)
            .width_range(198. ..=320.)
            .frame(frame(PANEL, 13, 12))
            .show(ctx, |ui| {
                ui.set_min_width(ui.available_width());
                let full = ui.max_rect();
                let max = (full.height() - 110.).max(100.);
                let h = self
                    .swatches
                    .height
                    .unwrap_or((full.height() * 0.43).clamp(215., 430.))
                    .clamp(100., max);
                let y = full.bottom() - h;
                let top = Rect::from_min_max(full.min, pos2(full.right(), y - 5.));
                let mut tree = ui.new_child(
                    UiBuilder::new()
                        .id_salt("biblioteca de sprites")
                        .max_rect(top),
                );
                tree.set_clip_rect(top.intersect(ui.clip_rect()));
                ScrollArea::vertical()
                    .id_salt("árbol del proyecto")
                    .auto_shrink([false, false])
                    .show(&mut tree, |ui| self.character_tree(ui, ctx, &p, s));
                let divider =
                    Rect::from_min_max(pos2(full.left(), y - 4.), pos2(full.right(), y + 4.));
                let grip = ui
                    .interact(divider, ui.id().with("altura de paleta"), Sense::drag())
                    .on_hover_cursor(CursorIcon::ResizeVertical);
                ui.painter().hline(
                    divider.x_range(),
                    y,
                    Stroke::new(
                        if grip.hovered() { 2.0_f32 } else { 1.0_f32 },
                        if grip.hovered() { ACCENT } else { EDGE },
                    ),
                );
                if grip.dragged()
                    && let Some(pos) = grip.interact_pointer_pos()
                {
                    self.swatches.height = Some((full.bottom() - pos.y).clamp(100., max));
                }
                let area = Rect::from_min_max(pos2(full.left(), y + 8.), full.max);
                let mut colors = ui.new_child(
                    UiBuilder::new()
                        .id_salt("paleta de proyecto")
                        .max_rect(area),
                );
                colors.set_clip_rect(area.intersect(ui.clip_rect()));
                self.palette_panel(&mut colors, &p);
            });
    }
}
fn short(s: &str, limit: usize) -> String {
    if s.chars().count() > limit {
        format!("{}…", s.chars().take(limit - 1).collect::<String>())
    } else {
        s.into()
    }
}
