use super::panels::icon;
use super::*;

impl Editor {
    pub(super) fn document_bar(&mut self, ctx: &Context) {
        let project = self.session.snapshot();
        let selection = self.session.selection();
        let character = &project.characters[selection.character];
        let compact = ctx.available_rect().width() < 900.;
        let height = if compact { 86. } else { 64. };
        TopBottomPanel::top("documento activo")
            .exact_height(height)
            .frame(frame(Color32::from_rgb(39, 35, 38), 10, 0))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let head = Rect::from_min_max(
                    full.min,
                    pos2(
                        full.right(),
                        if compact {
                            full.top() + 39.
                        } else {
                            full.bottom()
                        },
                    ),
                );
                let view_width = if head.width() < 440. { 152. } else { 223. };
                let views =
                    Rect::from_min_max(pos2(head.right() - view_width, head.top()), head.max);
                let title_width = if compact {
                    views.left() - head.left() - 8.
                } else {
                    (head.width() * 0.16).clamp(116., 198.)
                };
                let title = Rect::from_min_size(head.min, vec2(title_width.max(1.), head.height()));
                let clip = selection
                    .clip
                    .map(|i| character.clips[i].name.as_str())
                    .unwrap_or("Pose base");
                let painter = ui.painter_at(title);
                let title_line = |text: &str, y: f32, size: FontId, col: Color32| {
                    let mut job =
                        text::LayoutJob::simple(text.to_owned(), size, col, title.width().max(1.));
                    job.wrap.max_rows = 1;
                    job.wrap.break_anywhere = true;
                    let line = painter.layout_job(job);
                    painter.galley(pos2(title.left() + 1., y - line.size().y / 2.), line, col);
                };
                title_line(
                    &format!("Sprite · {}", character.name),
                    title.center().y - if compact { 8. } else { 10. },
                    body(12.),
                    AMBER,
                );
                title_line(
                    clip,
                    title.center().y + if compact { 8. } else { 10. },
                    bold(if compact { 15. } else { 19. }),
                    TEXT,
                );
                let mut path = vec![project.name.clone()];
                if let Ok(folders) = crate::catalog::path(&project, character.folder) {
                    path.extend(folders.into_iter().map(|f| f.name.clone()));
                }
                path.extend([character.name.clone(), clip.to_owned()]);
                if selection.clip.is_some() {
                    path.push(format!("Cuadro {}", selection.frame + 1));
                }
                path.push(character.layers[selection.layer].name.clone());
                let path = path.join(" / ");
                let r = ui.interact(title, ui.id().with("documento"), Sense::hover());
                accessible(&r, &path);
                r.on_hover_text(path);
                let mut view = ui.new_child(
                    UiBuilder::new()
                        .id_salt("vista del lienzo")
                        .max_rect(views)
                        .layout(Layout::right_to_left(Align::Center)),
                );
                view.spacing_mut().item_spacing.x = 1.;
                self.view_options(&mut view, view_width < 180.);
                let strip = if compact {
                    let y = head.bottom();
                    ui.painter().line_segment(
                        [pos2(full.left(), y), pos2(full.right(), y)],
                        Stroke::new(1.0_f32, EDGE),
                    );
                    Rect::from_min_max(pos2(full.left(), y + 1.), full.max)
                } else {
                    Rect::from_min_max(
                        pos2(title.right() + 8., full.top()),
                        pos2(views.left() - 8., full.bottom()),
                    )
                };
                let width = strip.width();
                // Keep the contextual controls next to each other above the drawing, including at minimum window size.
                let center = strip.center().x;
                let reserved = match self.session.workspace.tool {
                    Tool::Magic | Tool::Select => 588.,
                    Tool::Lasso | Tool::ColorSelect => 480.,
                    Tool::Bone => 460.,
                    Tool::Gradient => 410.,
                    _ => 320.,
                };
                let left = if compact {
                    strip.left()
                } else {
                    (center - reserved / 2.).max(strip.left())
                };
                let bounds = Rect::from_min_max(pos2(left, strip.top()), strip.max);
                let mut bar = ui.new_child(
                    UiBuilder::new()
                        .id_salt("opciones de herramienta")
                        .max_rect(bounds)
                        .layout(Layout::left_to_right(Align::Center)),
                );
                bar.set_clip_rect(strip.intersect(ui.clip_rect()));
                bar.spacing_mut().item_spacing = vec2(4., 3.);
                bar.spacing_mut().button_padding = vec2(6., 4.);
                let usable = width.min(bounds.width());
                ScrollArea::horizontal()
                    .id_salt(("acciones", self.session.workspace.tool.shortcut()))
                    .auto_shrink([true, true])
                    .show(&mut bar, |ui| {
                        ui.horizontal(|ui| self.tool_options(ui, character, selection, usable));
                    });
            });
    }
    fn view_options(&mut self, ui: &mut Ui, compact: bool) {
        if icon(ui, Icon::Plus, "Acercar", false).clicked() {
            self.zoom(1);
        }
        if button(
            ui,
            None,
            &format!("{}×", self.board.zoom.max(1)),
            "Ajustar lienzo",
            Tone::Quiet,
        )
        .clicked()
        {
            self.fit_canvas();
        }
        if icon(ui, Icon::Minus, "Alejar", false).clicked() {
            self.zoom(-1);
        }
        ui.menu_button("Lienzo", |ui| self.pattern_menu(ui, compact))
            .response
            .on_hover_text("Mosaico, simetría y centro del dibujo.");
        if !compact {
            if icon(
                ui,
                Icon::Layers,
                "Piel de cebolla (O). Comparar los cuadros vecinos.",
                self.session.workspace.onion,
            )
            .clicked()
            {
                self.session.workspace.onion ^= true;
            }
            if icon(
                ui,
                Icon::Grid,
                "Cuadrícula (G). Mostrar el límite de cada píxel.",
                self.session.workspace.grid,
            )
            .clicked()
            {
                self.session.workspace.grid ^= true;
            }
        }
    }
    fn pattern_menu(&mut self, ui: &mut Ui, compact: bool) {
        use crate::pattern::Axes;
        let s = self.session.selection();
        let c = &self.session.project().characters[s.character];
        let (w, h) = (c.width, c.height);
        let pattern = &mut self.session.workspace.pattern;
        for (label, axes) in [
            ("Mosaico", &mut pattern.tile),
            ("Espejo", &mut pattern.mirror),
        ] {
            ui.strong(label);
            ui.horizontal(|ui| {
                for (value, name) in [
                    (Axes::Off, "Ninguno"),
                    (Axes::X, "X"),
                    (Axes::Y, "Y"),
                    (Axes::Both, "X e Y"),
                ] {
                    ui.selectable_value(axes, value, name)
                        .on_hover_text(match (label, value) {
                            ("Mosaico", Axes::X) => "Repetir a izquierda y derecha.",
                            ("Mosaico", Axes::Y) => "Repetir arriba y abajo.",
                            ("Mosaico", Axes::Both) => "Pintar en nueve copias de un mismo tile.",
                            ("Espejo", Axes::X) => "Reflejar de izquierda a derecha.",
                            ("Espejo", Axes::Y) => "Reflejar de arriba abajo.",
                            ("Espejo", Axes::Both) => "Reflejar en los dos ejes.",
                            _ => "Desactivar.",
                        });
                }
            });
            ui.separator();
        }
        ui.strong("Simetría radial");
        ui.horizontal(|ui| {
            for n in [1, 2, 4, 8] {
                ui.selectable_value(&mut pattern.radial, n, format!("{n}×"));
            }
        });
        if pattern.mirror != Axes::Off || pattern.radial > 1 {
            ui.horizontal(|ui| {
                ui.label("Centro");
                let [x, y] = pattern.center2(w, h);
                let (mut x, mut y) = (x as f32 / 2., y as f32 / 2.);
                let a = ui.add(
                    DragValue::new(&mut x)
                        .prefix("X ")
                        .range(0.0..=(w - 1) as f32)
                        .speed(0.5),
                );
                let b = ui.add(
                    DragValue::new(&mut y)
                        .prefix("Y ")
                        .range(0.0..=(h - 1) as f32)
                        .speed(0.5),
                );
                if a.changed() || b.changed() {
                    pattern.center = Some([(x * 2.).round() as i32, (y * 2.).round() as i32]);
                }
                if ui.small_button("Centrar").clicked() {
                    pattern.center = None;
                }
            });
        }
        ui.separator();
        if ui.button("Ajustar a la ventana").clicked() {
            self.fit_canvas();
            ui.close_menu();
        }
        if compact {
            ui.checkbox(&mut self.session.workspace.grid, "Cuadrícula");
            ui.checkbox(&mut self.session.workspace.onion, "Piel de cebolla");
        }
    }
    fn fit_canvas(&mut self) {
        self.session.workspace.zoom = 0;
        self.session.workspace.pan = [0., 0.];
    }
    fn tool_options(&mut self, ui: &mut Ui, c: &Character, s: Selection, width: f32) {
        let tool = self.session.workspace.tool;
        match tool {
            Tool::Select | Tool::Lasso | Tool::Magic | Tool::ColorSelect => {
                self.selection_bar(ui, c, s, width);
                return;
            }
            Tool::Pencil | Tool::Eraser | Tool::Line | Tool::Rectangle | Tool::Ellipse => {
                ui.label("Trazo");
                ui.add(
                    DragValue::new(&mut self.session.workspace.size)
                        .range(1..=8)
                        .suffix(" px"),
                )
                .on_hover_text("Grosor en píxeles de la herramienta activa.");
                if matches!(tool, Tool::Pencil | Tool::Eraser) {
                    let active =
                        self.session.workspace.pixel_perfect && self.session.workspace.size == 1;
                    if ui
                        .selectable_label(active, "Píxel perfecto")
                        .on_hover_text("Limpiar esquinas con un trazo de un píxel.")
                        .clicked()
                    {
                        self.session.workspace.pixel_perfect = !active;
                        if !active {
                            self.session.workspace.size = 1;
                        }
                    }
                }
                if tool != Tool::Eraser {
                    edit_color(ui, &mut self.session.workspace.color, "Color del trazo");
                }
                if let Some(name) = self.session.workspace.edit_bone.clone() {
                    ui.separator();
                    if ui
                        .button(format!("Terminar · {name}"))
                        .on_hover_text("Terminar el retoque de este hueso y volver a la capa.")
                        .clicked()
                    {
                        self.session.workspace.edit_bone = None;
                    }
                }
            }
            Tool::Gradient => {
                let w = &mut self.session.workspace;
                edit_color(ui, &mut w.color, "Color inicial del degradado");
                if ui
                    .small_button("⇄")
                    .on_hover_text("Intercambiar inicio y fin (X).")
                    .clicked()
                {
                    std::mem::swap(&mut w.color, &mut w.secondary);
                }
                edit_color(ui, &mut w.secondary, "Color final del degradado");
                ui.separator();
                ui.label("Niveles");
                ui.add(DragValue::new(&mut w.gradient_steps).range(2..=64))
                    .on_hover_text("Cantidad de tonos entre los extremos.");
                ui.checkbox(&mut w.dither, "Tramado")
                    .on_hover_text("Alternar píxeles de tonos vecinos.");
            }
            Tool::Move => {
                for (label, tip, dx, dy, flip) in [
                    ("←", "Mover un píxel a la izquierda", -1, 0, false),
                    ("→", "Mover un píxel a la derecha", 1, 0, false),
                    ("↑", "Mover un píxel arriba", 0, -1, false),
                    ("↓", "Mover un píxel abajo", 0, 1, false),
                    ("Voltear", "Reflejar horizontalmente", 0, 0, true),
                ] {
                    if ui.button(label).on_hover_text(tip).clicked() {
                        self.transform(flip, dx, dy);
                    }
                }
            }
            Tool::Bone => {
                self.bone_bar(ui, c, s);
                return;
            }
            Tool::Hand => {
                if ui
                    .button("Centrar lienzo")
                    .on_hover_text("Centrar el sprite y ajustar el zoom a la ventana.")
                    .clicked()
                {
                    self.fit_canvas();
                }
            }
            Tool::Fill | Tool::Picker => {
                ui.label("Color principal");
                edit_color(
                    ui,
                    &mut self.session.workspace.color,
                    "Color principal de dibujo",
                );
                if ui
                    .button("Intercambiar")
                    .on_hover_text("Intercambiar los colores principal y secundario (X).")
                    .clicked()
                {
                    let w = &mut self.session.workspace;
                    std::mem::swap(&mut w.color, &mut w.secondary);
                }
            }
        }
        if let Some(mask) = &self.session.workspace.region {
            let count = mask.count();
            ui.menu_button(format!("{count} px"), |ui| self.mask_actions(ui, c, s))
                .response
                .on_hover_text("Acciones sobre la selección activa.");
        }
    }
}
