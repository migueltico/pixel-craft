use super::forms::Kind;
use super::panels::icon;
use super::*;

impl Editor {
    pub(super) fn character_tree(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        project: &std::sync::Arc<Project>,
        s: Selection,
    ) {
        ui.horizontal(|ui|{
            txt(ui,"Biblioteca",bold(19.),TEXT);
            ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                ui.menu_button("Añadir",|ui|{
                    if ui.button("Crear personaje…").clicked(){ui.close_menu();self.begin(Kind::Character);}
                    if ui.button("Importar PNG…").clicked(){ui.close_menu();self.import();}
                    ui.separator();
                    if ui.button("Crear animación…").clicked(){ui.close_menu();self.begin(Kind::Clip);}
                }).response.on_hover_text("Crear un personaje, importar un sprite o añadir una animación al personaje activo.");
            });
        });
        ui.add_space(7.);
        line_title(ui, "Personajes");
        ui.add_space(3.);
        let active_name = &project.characters[s.character].name;
        let focus_id = ui.id().with("personaje visible");
        let active_id = Id::new(("rama de biblioteca", &project.name, active_name));
        ctx.data_mut(|data| {
            if data.get_temp::<Id>(focus_id) != Some(active_id) {
                data.insert_temp(active_id, true);
                data.insert_temp(focus_id, active_id);
            }
        });
        for (i, person) in project.characters.iter().enumerate() {
            let id = Id::new(("rama de biblioteca", &project.name, &person.name));
            let mut open = ctx.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
            let base = Selection {
                character: i,
                ..Default::default()
            };
            ui.push_id(id, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.;
                    let marker = if open { 0xe70d } else { 0xe76c };
                    if icon(
                        ui,
                        marker,
                        &format!(
                            "{} {}",
                            if open { "Contraer" } else { "Desplegar" },
                            person.name
                        ),
                        false,
                    )
                    .clicked()
                    {
                        open = !open;
                    }
                    let active = i == s.character;
                    let (r, response) = row(ui, 30., false, &person.name);
                    let thumbnail = Rect::from_center_size(
                        pos2(r.left() + 13., r.center().y),
                        Vec2::splat(25.),
                    );
                    let tex = self.texture(ctx, project, base, 0);
                    sprite(ui.painter(), tex, [person.width, person.height], thumbnail);
                    ui.painter_at(r.shrink2(vec2(1., 0.))).text(
                        pos2(r.left() + 32., r.center().y),
                        Align2::LEFT_CENTER,
                        &person.name,
                        bold(14.),
                        if active { TEXT } else { MUTED },
                    );
                    if response.clicked() {
                        open = true;
                        self.session.workspace.pan = [0., 0.];
                        self.select(base);
                    }
                    response
                        .on_hover_text(format!(
                            "{} · {} × {} px",
                            person.name, person.width, person.height
                        ))
                        .context_menu(|ui| {
                            for (label, kind) in [
                                ("Crear animación…", Kind::Clip),
                                ("Renombrar personaje…", Kind::RenameCharacter),
                                ("Duplicar personaje…", Kind::CopyCharacter),
                                ("Eliminar personaje…", Kind::RemoveCharacter),
                            ] {
                                if ui
                                    .add_enabled(
                                        kind != Kind::RemoveCharacter
                                            || project.characters.len() > 1,
                                        Button::new(label),
                                    )
                                    .clicked()
                                {
                                    ui.close_menu();
                                    self.select(base);
                                    self.begin(kind);
                                    open = true;
                                }
                            }
                        });
                });
                if open {
                    ui.scope(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.;
                        let start = ui.cursor().top();
                        for (clip, label, count) in std::iter::once((None, "Pose base", None))
                            .chain(
                                person
                                    .clips
                                    .iter()
                                    .enumerate()
                                    .map(|(i, a)| (Some(i), a.name.as_str(), Some(a.frames.len()))),
                            )
                        {
                            let target = Selection {
                                clip,
                                layer: if s.character == i { s.layer } else { 0 },
                                ..base
                            };
                            let selected = s.character == i && s.clip == clip;
                            ui.horizontal(|ui| {
                                ui.add_space(29.);
                                let (r, response) = row(ui, 27., selected, label);
                                let tone = if selected { ACCENT } else { MUTED };
                                let p = ui.painter_at(r);
                                p.text(
                                    pos2(r.left() + 12., r.center().y),
                                    Align2::CENTER_CENTER,
                                    if clip.is_some() {
                                        '\u{e8b2}'
                                    } else {
                                        '\u{e8b9}'
                                    },
                                    glyph(12.),
                                    tone,
                                );
                                let fg = if selected { TEXT } else { MUTED };
                                let text_width =
                                    p.layout_no_wrap(label.to_owned(), body(13.), fg).size().x;
                                let mut right = r.right() - 5.;
                                if let Some(n) = count {
                                    let full = format!("{n} cuadros");
                                    let full_width =
                                        p.layout_no_wrap(full.clone(), mono(10.), tone).size().x;
                                    let caption = if text_width + full_width + 40. <= r.width() {
                                        full
                                    } else {
                                        n.to_string()
                                    };
                                    let size = p.text(
                                        pos2(right, r.center().y),
                                        Align2::RIGHT_CENTER,
                                        caption,
                                        mono(10.),
                                        tone,
                                    );
                                    right = size.left() - 8.;
                                }
                                let left = r.left() + 25.;
                                let mut title = eframe::egui::text::LayoutJob::simple(
                                    label.to_owned(),
                                    body(13.),
                                    fg,
                                    (right - left).max(1.),
                                );
                                title.wrap.max_rows = 1;
                                title.wrap.break_anywhere = true;
                                let galley = p.layout_job(title);
                                p.galley(
                                    pos2(left, r.center().y - galley.size().y / 2.),
                                    galley,
                                    fg,
                                );
                                if response.clicked() {
                                    self.select(target);
                                }
                                if let Some(index) = clip {
                                    let clip = &person.clips[index];
                                    response
                                        .on_hover_text(format!(
                                            "{} · {} cuadros · {} ms",
                                            clip.name,
                                            clip.frames.len(),
                                            clip.total_ms()
                                        ))
                                        .context_menu(|ui| {
                                            for (item, kind) in [
                                                ("Duplicar animación…", Kind::CopyClip),
                                                ("Renombrar animación…", Kind::RenameClip),
                                                ("Eliminar animación…", Kind::RemoveClip),
                                            ] {
                                                if ui.button(item).clicked() {
                                                    ui.close_menu();
                                                    self.select(target);
                                                    self.begin(kind);
                                                }
                                            }
                                        });
                                }
                            });
                        }
                        let x = ui.max_rect().left() + 16.;
                        ui.painter().line_segment(
                            [pos2(x, start), pos2(x, ui.cursor().top() - 3.)],
                            Stroke::new(1.0_f32, EDGE),
                        );
                    });
                }
            });
            ctx.data_mut(|d| d.insert_temp(id, open));
        }
    }
}
