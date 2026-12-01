use super::forms::{Intent, Kind};
use super::*;

fn menu_title(label: &str) -> eframe::egui::text::LayoutJob {
    let mut title = eframe::egui::text::LayoutJob::default();
    title.append(
        label,
        0.,
        TextFormat {
            font_id: bold(14.),
            color: TEXT,
            ..Default::default()
        },
    );
    title.append(
        "\u{e70d}",
        7.,
        TextFormat {
            font_id: glyph(10.),
            color: MUTED,
            ..Default::default()
        },
    );
    title
}
fn menu(ui: &mut Ui, label: &str) -> bool {
    let r = ui.button(label).clicked();
    if r {
        ui.close_menu();
    }
    r
}
pub(super) fn icon(ui: &mut Ui, code: u32, tip: &str, selected: bool) -> Response {
    button(
        ui,
        char::from_u32(code).unwrap_or(' '),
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
                    let project_label = menu_title(&short(&name, 25));
                    ui.menu_button(project_label, |ui| {
                        if menu(ui, "Nuevo proyecto…") {
                            self.begin(Kind::New);
                        }
                        if menu(ui, "Abrir proyecto…") {
                            self.request_replace(Intent::Open);
                        }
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
                        if menu(ui, "Atajos del editor") {
                            self.begin(Kind::Keys);
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if button(
                            ui,
                            '\u{e898}',
                            "Exportar",
                            "Exportar sprites",
                            Tone::Primary,
                        )
                        .clicked()
                        {
                            self.begin(Kind::Export);
                        }
                        if button(ui, '\u{e74e}', "Guardar", "Guardar proyecto", Tone::Soft)
                            .clicked()
                        {
                            self.save(false);
                        }
                        ui.add_space(3.);
                        ui.separator();
                        ui.add_enabled_ui(self.session.can_redo(), |ui| {
                            if icon(ui, 0xe7a6, "Rehacer (Ctrl+Y)", false).clicked() {
                                self.travel(true);
                            }
                        });
                        ui.add_enabled_ui(self.session.can_undo(), |ui| {
                            if icon(ui, 0xe7a7, "Deshacer (Ctrl+Z)", false).clicked() {
                                self.travel(false);
                            }
                        });
                        ui.separator();
                        if button(ui, '\u{e71b}', "IA", "Conectar una IA por MCP", Tone::Quiet)
                            .clicked()
                        {
                            self.begin(Kind::Connect);
                        }
                        if icon(ui, 0xe765, "Atajos del editor (F1). Configurá los botones del ratón y consultá la función de cada herramienta.", false).clicked() {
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
                        txt(ui, &c.layers[s.layer].name, body(11.5), MUTED);
                        ui.separator();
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
        let c = &p.characters[s.character];
        SidePanel::left("biblioteca")
            .default_width(218.)
            .width_range(198. ..=320.)
            .frame(frame(PANEL, 13, 12))
            .show(ctx, |ui| {
                ui.set_min_width(ui.available_width());
                let full = ui.max_rect();
                let palette_h = if full.height() < 520. { 129. } else { 160. };
                let top =
                    Rect::from_min_max(full.min, pos2(full.right(), full.bottom() - palette_h));
                let mut top_ui = ui.new_child(UiBuilder::new().id_salt("lista").max_rect(top));
                top_ui.set_clip_rect(top.intersect(ui.clip_rect()));
                ScrollArea::vertical()
                    .id_salt("assets")
                    .auto_shrink([false, false])
                    .show(&mut top_ui, |ui| {
                        ui.horizontal(|ui| {
                            txt(ui, "\u{e8f1}", glyph(16.), MUTED);
                            txt(ui, "Biblioteca", bold(19.), TEXT);
                        });
                        ui.add_space(10.);
                        ui.horizontal(|ui| {
                            line_title(ui, "Personajes");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon(ui, 0xe710, "Crear personaje", false).clicked() {
                                    self.begin(Kind::Character);
                                }
                                if icon(ui, 0xe8b5, "Importar personaje PNG", false).clicked() {
                                    self.import();
                                }
                            });
                        });
                        for (i, person) in p.characters.iter().enumerate() {
                            let (r, resp) = row(ui, 50., i == s.character, &person.name);
                            let chip = Rect::from_center_size(
                                pos2(r.left() + 25., r.center().y),
                                Vec2::splat(37.),
                            );
                            let fills = [
                                Color32::from_rgb(67, 55, 51),
                                Color32::from_rgb(57, 49, 47),
                                Color32::from_rgb(57, 58, 69),
                            ];
                            ui.painter().rect_filled(chip, 5, fills[i % 3]);
                            let tex = self.texture(
                                ctx,
                                &p,
                                Selection {
                                    character: i,
                                    ..Default::default()
                                },
                                0,
                            );
                            sprite(
                                ui.painter(),
                                tex,
                                [person.width, person.height],
                                chip.shrink(1.),
                            );
                            let pen = ui.painter().with_clip_rect(r.shrink(2.));
                            pen.text(
                                pos2(r.left() + 51., r.center().y - 8.),
                                Align2::LEFT_CENTER,
                                &person.name,
                                bold(14.),
                                if i == s.character { ACCENT } else { TEXT },
                            );
                            pen.text(
                                pos2(r.left() + 51., r.center().y + 10.),
                                Align2::LEFT_CENTER,
                                format!(
                                    "{} {}",
                                    person.clips.len(),
                                    if person.clips.len() == 1 {
                                        "animación"
                                    } else {
                                        "animaciones"
                                    }
                                ),
                                body(11.5),
                                MUTED,
                            );
                            if resp.clicked() {
                                self.session.workspace.pan = [0.0, 0.0];
                                self.select(Selection {
                                    character: i,
                                    clip: (!person.clips.is_empty()).then_some(0),
                                    ..Default::default()
                                });
                            }
                            resp.context_menu(|ui| {
                                for (title, kind) in [
                                    ("Renombrar…", Kind::RenameCharacter),
                                    ("Duplicar…", Kind::CopyCharacter),
                                    ("Eliminar…", Kind::RemoveCharacter),
                                ] {
                                    if kind == Kind::RemoveCharacter && p.characters.len() == 1 {
                                        continue;
                                    }
                                    if menu(ui, title) {
                                        self.select(Selection {
                                            character: i,
                                            clip: (!person.clips.is_empty()).then_some(0),
                                            ..Default::default()
                                        });
                                        self.begin(kind);
                                    }
                                }
                            });
                        }
                        ui.add_space(13.);
                        ui.horizontal(|ui| {
                            line_title(ui, "Animaciones");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon(ui, 0xe710, "Crear animación", false).clicked() {
                                    self.begin(Kind::Clip);
                                }
                            });
                        });
                        for (index, label, count) in std::iter::once((None, "Pose base", None))
                            .chain(
                                c.clips
                                    .iter()
                                    .enumerate()
                                    .map(|(i, a)| (Some(i), a.name.as_str(), Some(a.frames.len()))),
                            )
                        {
                            let selected = s.clip == index;
                            let (r, resp) = row(ui, 31., selected, label);
                            let fg = if selected { ACCENT } else { MUTED };
                            ui.painter().text(
                                pos2(r.left() + 12., r.center().y),
                                Align2::CENTER_CENTER,
                                if index.is_none() {
                                    '\u{e8b9}'
                                } else {
                                    '\u{e8b2}'
                                },
                                glyph(13.),
                                fg,
                            );
                            let pen = ui.painter().with_clip_rect(Rect::from_min_max(
                                r.min,
                                pos2(r.right() - 25., r.bottom()),
                            ));
                            pen.text(
                                pos2(r.left() + 28., r.center().y),
                                Align2::LEFT_CENTER,
                                label,
                                body(13.5),
                                fg,
                            );
                            if let Some(n) = count {
                                ui.painter().text(
                                    pos2(r.right() - 8., r.center().y),
                                    Align2::RIGHT_CENTER,
                                    n,
                                    mono(11.),
                                    fg,
                                );
                            }
                            if resp.clicked() {
                                self.select(Selection {
                                    clip: index,
                                    frame: 0,
                                    ..s
                                });
                            }
                            if index.is_some() {
                                resp.context_menu(|ui| {
                                    for (title, kind) in [
                                        ("Duplicar animación…", Kind::CopyClip),
                                        ("Renombrar…", Kind::RenameClip),
                                        ("Eliminar…", Kind::RemoveClip),
                                    ] {
                                        if menu(ui, title) {
                                            self.select(Selection {
                                                clip: index,
                                                frame: 0,
                                                ..s
                                            });
                                            self.begin(kind);
                                        }
                                    }
                                });
                            }
                        }
                    });
                let mut palette = ui.new_child(UiBuilder::new().id_salt("paleta").max_rect(
                    Rect::from_min_max(pos2(full.left(), top.bottom() + 6.), full.max),
                ));
                let ui = &mut palette;
                ui.separator();
                ui.horizontal(|ui| {
                    ui.menu_button(menu_title("Paletas"),|ui|{
                        for &(name,_) in crate::palettes::PRESETS{if menu(ui,name){self.edit(Edit::UsePalette{name:name.into()});}}
                        if !p.palettes.is_empty(){ui.separator();}
                        for palette in &p.palettes{if menu(ui,&palette.name){self.edit(Edit::UsePalette{name:palette.name.clone()});}}
                        ui.separator();if menu(ui,"Guardar paleta propia…"){self.begin(Kind::Palette);}
                    }).response.on_hover_text("Elige muestras del proyecto o guarda una paleta propia.");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon(ui, 0xe710, "Añadir color", false).clicked() {
                            self.begin(Kind::Color);
                        }
                    });
                });
                let width = (ui.available_width() - 5. * 5.) / 6.;
                let swatch_h = if palette_h < 140. { 18. } else { 23. };
                ScrollArea::vertical()
                    .id_salt("muestras")
                    .max_height(swatch_h * 3. + 10.)
                    .show(ui, |ui| {
                        for row in p.palette.chunks(6) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 5.;
                                for hex in row {
                                    let (r, res) = ui
                                        .allocate_exact_size(vec2(width, swatch_h), Sense::click());
                                    ui.painter().rect_filled(r, 3, color(hex));
                                    if hex.eq_ignore_ascii_case(&self.session.workspace.color)
                                        || res.has_focus()
                                    {
                                        ui.painter().rect_stroke(
                                            r.shrink(1.),
                                            3,
                                            Stroke::new(1.4_f32, TEXT),
                                            StrokeKind::Inside,
                                        );
                                    }
                                    accessible(&res, hex);
                                    if res.secondary_clicked(){self.session.workspace.secondary=hex.clone();}
                                    if res.on_hover_text(format!("{hex} · Clic izquierdo para el color principal, derecho para el secundario.")).clicked() {
                                        self.session.workspace.color = hex.clone();
                                    }
                                }
                            });
                        }
                    });
                if button(
                    ui,
                    '\u{e790}',
                    &self.session.workspace.color,
                    "Elegir color de dibujo",
                    Tone::Quiet,
                )
                .clicked()
                {
                    self.begin(Kind::Color);
                }
            });
    }
    pub(super) fn document_bar(&mut self, ctx: &Context) {
        let p = self.session.snapshot();
        let s = self.session.selection();
        let c = &p.characters[s.character];
        TopBottomPanel::top("documento activo")
            .exact_height(68.)
            .frame(frame(Color32::from_rgb(39, 35, 38), 16, 0))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let w = (ui.available_width() - 188.).max(90.);
                    let (r, _) = ui.allocate_exact_size(vec2(w, 55.), Sense::hover());
                    let painter = ui.painter().with_clip_rect(r);
                    painter.text(
                        r.left_top() + vec2(0., 8.),
                        Align2::LEFT_TOP,
                        format!(
                            "{}   /   {}",
                            c.name,
                            if s.clip.is_some() {
                                "Animación"
                            } else {
                                "Personaje"
                            }
                        ),
                        body(12.),
                        MUTED,
                    );
                    painter.text(
                        r.left_top() + vec2(0., 25.),
                        Align2::LEFT_TOP,
                        s.clip
                            .map(|i| c.clips[i].name.as_str())
                            .unwrap_or("Pose base"),
                        bold(23.),
                        TEXT,
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon(ui, 0xe710, "Acercar", false).clicked() {
                            self.zoom(1);
                        }
                        if button(
                            ui,
                            ' ',
                            &format!("{}×", self.board.zoom.max(1)),
                            "Ajustar lienzo",
                            Tone::Quiet,
                        )
                        .clicked()
                        {
                            self.session.workspace.zoom = 0;
                            self.session.workspace.pan = [0.0, 0.0];
                        }
                        if icon(ui, 0xe738, "Alejar", false).clicked() {
                            self.zoom(-1);
                        }
                        if icon(
                            ui,
                            0xe81e,
                            "Piel de cebolla (O). Superpone el cuadro anterior para comparar siluetas.",
                            self.session.workspace.onion,
                        )
                        .clicked()
                        {
                            self.session.workspace.onion ^= true;
                        }
                        if icon(ui, 0xf0e2, "Cuadrícula (G). Muestra el límite de cada píxel cuando ampliás el lienzo.", self.session.workspace.grid).clicked()
                        {
                            self.session.workspace.grid ^= true;
                        }
                        if ctx.screen_rect().width()>1120. && matches!(self.session.workspace.tool,Tool::Pencil|Tool::Eraser) {
                            let active=self.session.workspace.pixel_perfect;
                            if button(ui,' ',"Píxel perfecto","Píxel perfecto. Limpia las esquinas del lápiz o borrador de un píxel.",if active{Tone::Selected}else{Tone::Quiet}).clicked(){
                                self.session.workspace.pixel_perfect = !active;
                                if !active { self.session.workspace.size = 1; }
                            }
                        }
                    });
                });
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
