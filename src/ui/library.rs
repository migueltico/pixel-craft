use super::drag::{self, Item};
use super::forms::Kind;
use super::panels::icon;
use super::*;

#[derive(Default)]
pub(super) struct LibraryState {
    pub(super) focus: Option<Option<u32>>,
    closed: std::collections::HashSet<u32>,
    shown: Option<(String, String, Option<u32>, Option<usize>)>,
    reveal_active: bool,
}
impl Editor {
    pub(super) fn library_menu(&mut self, ui: &mut Ui, folder: Option<u32>) {
        let p = self.session.project();
        let dest = folder
            .and_then(|id| p.folders.iter().find(|f| f.id == id))
            .map_or(&p.name, |f| &f.name);
        ui.strong(dest);
        ui.separator();
        if ui.button("Crear sprite…").clicked() {
            self.begin_folder(Kind::Character, folder);
            ui.close_menu();
        }
        if ui.button("Nueva carpeta…").clicked() {
            self.begin_folder(Kind::Folder, folder);
            ui.close_menu();
        }
        if ui.button("Importar PNG…").clicked() {
            ui.close_menu();
            self.import_into(folder);
        }
        if folder.is_none() && ui.button("Tamaño para sprites nuevos…").clicked() {
            self.begin(Kind::CanvasDefault);
            ui.close_menu();
        }
        if folder.is_some() {
            ui.separator();
            if ui.button("Renombrar carpeta…").clicked() {
                self.begin_folder(Kind::RenameFolder, folder);
                ui.close_menu();
            }
            if ui.button("Quitar carpeta…").clicked() {
                self.begin_folder(Kind::RemoveFolder, folder);
                ui.close_menu();
            }
        }
    }
    pub(super) fn reveal_folder(&mut self, folder: Option<u32>) {
        if let Ok(path) = crate::catalog::path(self.session.project(), folder) {
            for f in path {
                self.library_state.closed.remove(&f.id);
            }
        }
    }
    pub(super) fn character_tree(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        p: &std::sync::Arc<Project>,
        s: Selection,
    ) {
        txt(ui, "Biblioteca", bold(19.), TEXT);
        ui.add_space(7.);
        let c = &p.characters[s.character];
        let key = (p.name.clone(), c.name.clone(), c.folder, s.clip);
        if self.library_state.shown.as_ref() != Some(&key) {
            self.reveal_folder(c.folder);
            ctx.data_mut(|d| d.insert_temp(Id::new(("sprite abierto", &p.name, &c.name)), true));
            self.library_state.shown = Some(key);
            self.library_state.reveal_active = true;
            self.library_state.focus = None;
        }
        if let Some(Some(id)) = self.library_state.focus
            && !p.folders.iter().any(|f| f.id == id)
        {
            self.library_state.focus = None;
        }
        ui.push_id("proyecto raíz", |ui| {
            let r = self.branch_row(ui, &p.name, 0, None, None);
            if r.clicked() || r.secondary_clicked() {
                self.library_state.focus = Some(None);
            }
            self.folder_drop(ui, &r, p, s, None);
            r.on_hover_text(format!("Proyecto · {}", p.name))
                .context_menu(|ui| self.library_menu(ui, None));
        });
        self.folder_contents(ui, ctx, p, s, None, 0);
    }
    fn branch_row(
        &mut self,
        ui: &mut Ui,
        label: &str,
        depth: usize,
        arrow: Option<&mut bool>,
        folder: Option<u32>,
    ) -> Response {
        let active = self.library_state.focus == Some(folder);
        let glyph = if folder.is_some() {
            Icon::Folder
        } else {
            Icon::Project
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            ui.add_space((depth.min(4) * 9) as f32);
            if let Some(open) = arrow
                && icon(
                    ui,
                    if *open { Icon::Down } else { Icon::Right },
                    &format!("{} {label}", if *open { "Contraer" } else { "Desplegar" }),
                    false,
                )
                .clicked()
            {
                *open = !*open;
            }
            let reserve = 33.;
            let (rect, r) = ui.allocate_exact_size(
                vec2((row_space(ui) - reserve).max(16.), 27.),
                Sense::click_and_drag(),
            );
            draw_row(ui, rect, &r, active);
            let pen = ui.painter_at(rect);
            glyph.paint(
                &pen,
                pos2(rect.left() + 11., rect.center().y),
                14.,
                if active { ACCENT } else { MUTED },
            );
            clipped_name(
                &pen,
                rect,
                23.,
                label,
                bold(13.),
                if active { TEXT } else { MUTED },
            );
            accessible(&r, label);
            let menu = ui.menu_button("+", |ui| self.library_menu(ui, folder));
            if menu.inner.is_some() {
                self.library_state.focus = Some(folder);
            }
            let destination = format!(
                "{} · {label}",
                if folder.is_some() {
                    "Añadir a esta carpeta"
                } else {
                    "Añadir al proyecto"
                }
            );
            accessible(&menu.response, &destination);
            menu.response.on_hover_text(destination);
            r
        })
        .inner
    }
    fn folder_drop(
        &mut self,
        ui: &Ui,
        r: &Response,
        p: &Project,
        s: Selection,
        folder: Option<u32>,
    ) {
        if let Some((item, _)) = drag::drop(ui, r, self.session.revision(), true, |v| {
            matches!(v, Item::Sprite(_) | Item::Folder(_))
        }) {
            self.reveal_folder(folder);
            match item {
                Item::Sprite(i) => self.edit_at(
                    sprite_target(s, i),
                    Edit::MoveSprite {
                        folder,
                        before: None,
                    },
                ),
                Item::Folder(id) if folder != Some(id) => {
                    if let Some(f) = p.folders.iter().find(|f| f.id == id) {
                        self.edit_at(
                            s,
                            Edit::SetFolder {
                                id: Some(id),
                                parent: folder,
                                name: f.name.clone(),
                            },
                        );
                    }
                }
                _ => {}
            }
        }
    }
    fn folder_contents(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        p: &std::sync::Arc<Project>,
        s: Selection,
        parent: Option<u32>,
        depth: usize,
    ) {
        for f in p.folders.iter().filter(|f| f.parent == parent) {
            ui.push_id(("folder", f.id), |ui| {
                let mut open = !self.library_state.closed.contains(&f.id);
                let r = self.branch_row(ui, &f.name, depth + 1, Some(&mut open), Some(f.id));
                if r.clicked() || r.secondary_clicked() {
                    self.library_state.focus = Some(Some(f.id));
                    open = true;
                }
                drag::source(&r, self.session.revision(), Item::Folder(f.id));
                self.folder_drop(ui, &r, p, s, Some(f.id));
                r.context_menu(|ui| self.library_menu(ui, Some(f.id)));
                if open {
                    self.library_state.closed.remove(&f.id);
                    self.folder_contents(ui, ctx, p, s, Some(f.id), depth + 1);
                } else {
                    self.library_state.closed.insert(f.id);
                }
            });
        }
        for (i, c) in p
            .characters
            .iter()
            .enumerate()
            .filter(|(_, c)| c.folder == parent)
        {
            let base = Selection {
                character: i,
                ..Default::default()
            };
            let id = Id::new(("sprite abierto", &p.name, &c.name));
            let mut open = ctx.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
            ui.push_id(id, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.;
                    ui.add_space(((depth + 1).min(4) * 9) as f32);
                    if icon(
                        ui,
                        if open { Icon::Down } else { Icon::Right },
                        &format!("{} {}", if open { "Contraer" } else { "Desplegar" }, c.name),
                        false,
                    )
                    .clicked()
                    {
                        open = !open;
                    }
                    let active = self.library_state.focus.is_none() && s.character == i;
                    let (r, response) = ui.allocate_exact_size(
                        vec2((row_space(ui) - 33.).max(16.), 31.),
                        Sense::click_and_drag(),
                    );
                    draw_row(ui, r, &response, active);
                    let pen = ui.painter_at(r);
                    let thumb = Rect::from_center_size(
                        pos2(r.left() + 14., r.center().y),
                        Vec2::splat(25.),
                    );
                    sprite(
                        &pen,
                        self.texture(ctx, p, base, 0),
                        [c.width, c.height],
                        thumb,
                    );
                    clipped_name(
                        &pen,
                        r,
                        30.,
                        &c.name,
                        bold(14.),
                        if active { TEXT } else { MUTED },
                    );
                    accessible(&response, &c.name);
                    if response.clicked() || response.secondary_clicked() {
                        self.select(base);
                        self.session.workspace.pan = [0., 0.];
                        open = true;
                    }
                    drag::source(&response, self.session.revision(), Item::Sprite(i));
                    if let Some((item, below)) =
                        drag::drop(ui, &response, self.session.revision(), false, |v| {
                            matches!(v,Item::Sprite(j) if *j!=i)
                                || matches!(v,Item::Clip(j,_) if *j!=i)
                        })
                    {
                        match item {
                            Item::Sprite(j) => {
                                let before = if below {
                                    p.characters
                                        .iter()
                                        .enumerate()
                                        .skip(i + 1)
                                        .find(|(_, v)| v.folder == c.folder)
                                        .map(|(j, _)| j)
                                } else {
                                    Some(i)
                                };
                                self.edit_at(
                                    sprite_target(s, j),
                                    Edit::MoveSprite {
                                        folder: c.folder,
                                        before,
                                    },
                                );
                            }
                            Item::Clip(j, k) => self.edit_at(
                                Selection {
                                    character: j,
                                    clip: Some(k),
                                    ..Default::default()
                                },
                                Edit::MoveClip {
                                    sprite: i,
                                    before: None,
                                },
                            ),
                            _ => {}
                        }
                    }
                    response
                        .on_hover_text(format!("Sprite · {} × {} px", c.width, c.height))
                        .context_menu(|ui| {
                            ui.strong(&c.name);
                            ui.separator();
                            for (label, kind) in [
                                ("Crear animación…", Kind::Clip),
                                ("Renombrar sprite…", Kind::RenameCharacter),
                                ("Duplicar sprite…", Kind::CopyCharacter),
                                ("Eliminar sprite…", Kind::RemoveCharacter),
                            ] {
                                if ui
                                    .add_enabled(
                                        kind != Kind::RemoveCharacter || p.characters.len() > 1,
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
                    if icon(
                        ui,
                        Icon::Plus,
                        &format!("Crear animación en {}", c.name),
                        false,
                    )
                    .clicked()
                    {
                        self.select(base);
                        self.begin(Kind::Clip);
                        open = true;
                    }
                });
                if open {
                    for (clip, label, count) in std::iter::once((None, "Pose base", None)).chain(
                        c.clips
                            .iter()
                            .enumerate()
                            .map(|(k, a)| (Some(k), a.name.as_str(), Some(a.frames.len()))),
                    ) {
                        let target = Selection {
                            clip,
                            layer: if s.character == i { s.layer } else { 0 },
                            ..base
                        };
                        ui.push_id(clip, |ui| {
                            ui.horizontal(|ui| {
                                ui.add_space(25. + ((depth + 1).min(4) * 9) as f32);
                                let (r, response) = ui.allocate_exact_size(
                                    vec2(row_space(ui), 25.),
                                    Sense::click_and_drag(),
                                );
                                draw_row(
                                    ui,
                                    r,
                                    &response,
                                    self.library_state.focus.is_none()
                                        && s.character == i
                                        && s.clip == clip,
                                );
                                accessible(&response, label);
                                let pen = ui.painter_at(r);
                                let selected = s.character == i && s.clip == clip;
                                if selected && self.library_state.reveal_active {
                                    response.scroll_to_me(Some(Align::Center));
                                    self.library_state.reveal_active = false;
                                }
                                let tint = if selected { ACCENT } else { MUTED };
                                (if clip.is_some() {
                                    Icon::Clip
                                } else {
                                    Icon::Base
                                })
                                .paint(
                                    &pen,
                                    pos2(r.left() + 11., r.center().y),
                                    13.,
                                    tint,
                                );
                                let mut textrect = r;
                                if let Some(n) = count {
                                    let size = pen.text(
                                        r.right_center() - vec2(5., 0.),
                                        Align2::RIGHT_CENTER,
                                        n.to_string(),
                                        mono(10.),
                                        tint,
                                    );
                                    textrect.max.x = size.left() - 4.;
                                }
                                clipped_name(
                                    &pen,
                                    textrect,
                                    24.,
                                    label,
                                    body(13.),
                                    if selected { TEXT } else { MUTED },
                                );
                                if response.clicked() || response.secondary_clicked() {
                                    self.select(target);
                                }
                                if let Some(k) = clip {
                                    drag::source(
                                        &response,
                                        self.session.revision(),
                                        Item::Clip(i, k),
                                    );
                                    if let Some((Item::Clip(j, from), below)) = drag::drop(
                                        ui,
                                        &response,
                                        self.session.revision(),
                                        false,
                                        |v| matches!(v,Item::Clip(j,q) if (*j,*q)!=(i,k)),
                                    ) {
                                        self.edit_at(
                                            Selection {
                                                character: j,
                                                clip: Some(from),
                                                ..Default::default()
                                            },
                                            Edit::MoveClip {
                                                sprite: i,
                                                before: Some(k + usize::from(below)),
                                            },
                                        );
                                    }
                                    response
                                        .on_hover_text(format!(
                                            "{} / {label} · {} ms",
                                            c.name,
                                            c.clips[k].total_ms()
                                        ))
                                        .context_menu(|ui| {
                                            ui.strong(format!("{} / {label}", c.name));
                                            ui.separator();
                                            for (label, kind) in [
                                                ("Duplicar animación…", Kind::CopyClip),
                                                ("Renombrar animación…", Kind::RenameClip),
                                                ("Eliminar animación…", Kind::RemoveClip),
                                            ] {
                                                if ui.button(label).clicked() {
                                                    self.select(target);
                                                    self.begin(kind);
                                                    ui.close_menu();
                                                }
                                            }
                                        });
                                } else {
                                    response.context_menu(|ui| {
                                        ui.strong(format!("{} / Pose base", c.name));
                                        ui.separator();
                                        if ui.button("Crear animación…").clicked() {
                                            self.select(target);
                                            self.begin(Kind::Clip);
                                            ui.close_menu();
                                        }
                                    });
                                }
                            });
                        });
                    }
                }
            });
            ctx.data_mut(|d| d.insert_temp(id, open));
        }
    }
}
pub(super) fn row_space(ui: &Ui) -> f32 {
    (ui.clip_rect().right().min(ui.max_rect().right()) - ui.next_widget_position().x).max(1.)
}
fn sprite_target(s: Selection, i: usize) -> Selection {
    if s.character == i {
        s
    } else {
        Selection {
            character: i,
            ..Default::default()
        }
    }
}
pub(super) fn draw_row(ui: &Ui, r: Rect, response: &Response, active: bool) {
    if active || response.hovered() {
        ui.painter()
            .rect_filled(r, 3, if active { SELECTED } else { RAISED });
    }
    if active {
        ui.painter()
            .rect_filled(Rect::from_min_size(r.min, vec2(2., r.height())), 0, ACCENT);
    }
}
pub(super) fn clipped_name(
    p: &Painter,
    r: Rect,
    offset: f32,
    name: &str,
    font: FontId,
    tint: Color32,
) {
    let mut job = eframe::egui::text::LayoutJob::simple(
        name.to_owned(),
        font,
        tint,
        (r.width() - offset - 3.).max(1.),
    );
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = p.layout_job(job);
    p.galley(
        pos2(r.left() + offset, r.center().y - galley.size().y / 2.),
        galley,
        tint,
    );
}
