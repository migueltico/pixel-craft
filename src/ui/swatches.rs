use super::drag::{self, Item, Placement};
use super::forms::Kind;
use super::library::{clipped_name, draw_row, row_space};
use super::*;
use crate::palettes::Palette;

#[derive(Default)]
pub(super) struct Swatches {
    pub(super) height: Option<f32>,
    pub(super) active: Option<String>,
    owner: Option<String>,
    folded: bool,
    scroll_to: bool,
}
impl Swatches {
    pub(super) fn reveal(&mut self, name: String) {
        self.owner = Some(name);
        self.active = None;
        self.folded = false;
        self.scroll_to = true;
    }
}
impl Editor {
    pub(super) fn palette_batch(&mut self, owner: &str, mut ops: Vec<Edit>) -> Result<()> {
        if self.session.project().colors.current().name != owner {
            ops.insert(0, Edit::UsePalette { name: owner.into() });
        }
        self.session.batch(
            ops.into_iter()
                .map(|operation| crate::edit::Step {
                    selection: None,
                    bone: None,
                    operation,
                })
                .collect(),
        )
    }
    fn palette_move(&mut self, op: Edit, message: String) {
        match self.session.edit(self.session.selection(), op) {
            Ok(()) => {
                self.after_edit();
                self.note(message);
            }
            Err(e) => self.note(e),
        }
    }
    pub(super) fn palette_panel(&mut self, ui: &mut Ui, p: &Project) {
        let current = p.colors.current();
        if self.swatches.owner.as_deref() != Some(&current.name) {
            self.swatches.reveal(current.name.clone());
        }
        if self
            .swatches
            .active
            .as_ref()
            .is_some_and(|name| current.groups.iter().all(|g| &g.name != name))
        {
            self.swatches.active = None;
        }
        ui.horizontal(|ui| {
            txt(ui, "Paletas", bold(17.), TEXT);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(
                    ui,
                    Some(Icon::Plus),
                    "Nueva paleta",
                    "Nueva paleta",
                    Tone::Soft,
                )
                .clicked()
                {
                    self.begin(Kind::Palette);
                }
            });
        });
        ui.add_space(3.);
        let h = (ui.available_height() - 36.).max(28.);
        ScrollArea::vertical()
            .id_salt("biblioteca de paletas")
            .max_height(h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.;
                if let Some(payload) = eframe::egui::DragAndDrop::payload::<(u64, Item)>(ui.ctx())
                    && matches!(
                        payload.1,
                        Item::Palette(_) | Item::Group(_, _) | Item::Swatch(_, _)
                    )
                    && let Some(cursor) = ui.ctx().pointer_interact_pos()
                    && ui.clip_rect().contains(cursor)
                {
                    let clip = ui.clip_rect();
                    let delta = (clip.top() + 20. - cursor.y).max(0.)
                        - (cursor.y - clip.bottom() + 20.).max(0.);
                    if delta != 0. {
                        ui.scroll_with_delta_animation(
                            vec2(0., delta),
                            eframe::egui::style::ScrollAnimation::none(),
                        );
                        ui.ctx().request_repaint();
                    }
                }
                for (index, bank) in p.colors.palettes.iter().enumerate() {
                    ui.push_id(&bank.name, |ui| {
                        self.palette_heading(ui, p, bank, index);
                        if bank.name == current.name && !self.swatches.folded {
                            let siblings = p.colors.palettes.len().min(3) as f32;
                            let room = (h - 31. * siblings - 6.).max(60.);
                            ScrollArea::vertical()
                                .id_salt("muestras de la paleta")
                                .max_height(room)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    ui.indent("categorías", |ui| {
                                        if bank.colors.is_empty() && bank.groups.is_empty() {
                                            if ui.button("Añadir primer color…").clicked() {
                                                self.begin_palette(Kind::Color, &bank.name, None);
                                            }
                                        } else {
                                            for g in &bank.groups {
                                                self.palette_group(ui, p, bank, Some(&g.name));
                                            }
                                            self.palette_group(ui, p, bank, None);
                                        }
                                    })
                                });
                        }
                    });
                }
            });
        let hex = self.session.workspace.color.clone();
        ui.horizontal(|ui| {
            let (sample, _) = ui.allocate_exact_size(vec2(17., 17.), Sense::hover());
            ui.painter().rect_filled(sample, 3, color(&hex));
            ui.painter()
                .rect_stroke(sample, 3, Stroke::new(1.0_f32, EDGE), StrokeKind::Inside);
            if button(ui, None, &hex, "Elegir color de dibujo", Tone::Quiet).clicked() {
                self.begin(Kind::Color);
            }
        });
    }
    fn palette_heading(&mut self, ui: &mut Ui, p: &Project, bank: &Palette, index: usize) {
        let name = &bank.name;
        let active = p.colors.current().name == *name;
        let rev = self.session.revision();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            let width = (row_space(ui) - 52.).max(35.);
            let (rect, r) = ui.allocate_exact_size(vec2(width, 28.), Sense::click_and_drag());
            draw_row(ui, rect, &r, active);
            let tone = if active { ACCENT } else { TEXT };
            (if active && !self.swatches.folded {
                Icon::Down
            } else {
                Icon::Right
            })
            .paint(ui.painter(), rect.left_center() + vec2(9., 0.), 10., tone);
            let text_width = ui
                .painter()
                .layout_no_wrap(name.clone(), bold(13.), tone)
                .size()
                .x;
            let count_width = if text_width + 45. <= width { 23. } else { 0. };
            let title_offset = if text_width + 41. + count_width <= width {
                Icon::ColorPalette.paint(
                    ui.painter(),
                    rect.left_center() + vec2(25., 0.),
                    15.,
                    tone,
                );
                37.
            } else {
                19.
            };
            let count = bank.colors.len().to_string();
            let title = Rect::from_min_max(rect.min, rect.max - vec2(count_width, 0.));
            clipped_name(ui.painter(), title, title_offset, name, bold(13.), tone);
            if count_width > 0. {
                ui.painter().text(
                    rect.right_center() - vec2(4., 0.),
                    Align2::RIGHT_CENTER,
                    count,
                    mono(10.),
                    MUTED,
                );
            }
            r.widget_info(|| {
                WidgetInfo::selected(WidgetType::Button, true, active, format!("Paleta {name}"))
            });
            if r.clicked() {
                if active {
                    self.swatches.folded = !self.swatches.folded;
                } else {
                    self.edit(Edit::UsePalette { name: name.clone() });
                    self.swatches.reveal(name.clone());
                }
            }
            if active && self.swatches.scroll_to {
                r.scroll_to_me(Some(Align::Min));
                self.swatches.scroll_to = false;
            }
            drag::source(&r, rev, Item::Palette(name.clone()));
            let bank_drag = r
                .dnd_hover_payload::<(u64, Item)>()
                .is_some_and(|p| matches!(p.1, Item::Palette(_)));
            if let Some((item, below)) = drag::drop(ui, &r, rev, !bank_drag, |v| match v {
                Item::Palette(n) | Item::Group(n, _) => n != name,
                Item::Swatch(n, _) => n != name || !bank.groups.is_empty(),
                _ => false,
            }) {
                match item {
                    Item::Palette(from) => {
                        let before = p
                            .colors
                            .palettes
                            .get(index + usize::from(below))
                            .map(|p| p.name.clone());
                        self.palette_move(
                            Edit::MovePalette {
                                name: from.clone(),
                                before,
                            },
                            format!("Paleta «{from}» reordenada."),
                        );
                    }
                    Item::Group(source, group) => self.move_bank_group(&source, name, &group),
                    Item::Swatch(source, hex) => self.place_swatch(&source, name, &hex, None, None),
                    _ => {}
                }
            }
            r.on_hover_text(format!("{name} · {} colores", bank.colors.len()))
                .context_menu(|ui| self.manage_bank(ui, p, name));
            let add = ui
                .menu_button("+", |ui| {
                    ui.strong(name);
                    ui.separator();
                    for (title, kind) in [
                        ("Añadir color…", Kind::Color),
                        ("Nueva categoría…", Kind::Group),
                    ] {
                        if ui.button(title).clicked() {
                            self.begin_palette(kind, name, None);
                            ui.close_menu();
                        }
                    }
                })
                .response;
            accessible(&add, &format!("Añadir a {name}"));
            add.on_hover_text(format!("Añadir a «{name}»"));
            let more = ui
                .menu_button("···", |ui| self.manage_bank(ui, p, name))
                .response;
            accessible(&more, &format!("Opciones de {name}"));
            more.on_hover_text(format!("Opciones de «{name}»"));
        });
    }
    fn manage_bank(&mut self, ui: &mut Ui, p: &Project, name: &str) {
        ui.strong(name);
        ui.separator();
        for (title, kind) in [
            ("Renombrar paleta…", Kind::RenamePalette),
            ("Duplicar paleta…", Kind::DuplicatePalette),
            ("Eliminar paleta…", Kind::RemovePalette),
        ] {
            if ui
                .add_enabled(
                    kind != Kind::RemovePalette || p.colors.palettes.len() > 1,
                    Button::new(title),
                )
                .clicked()
            {
                self.begin_palette(kind, name, None);
                ui.close_menu();
            }
        }
    }
    fn move_bank_group(&mut self, source: &str, dest: &str, group: &str) {
        self.palette_move(
            Edit::TransferPaletteGroup {
                source: source.into(),
                palette: dest.into(),
                name: group.into(),
            },
            format!("Categoría «{group}» movida a «{dest}»."),
        );
    }
    fn place_swatch(
        &mut self,
        source: &str,
        bank: &str,
        hex: &str,
        group: Option<&str>,
        before: Option<&str>,
    ) {
        let group_name = group.map(str::to_owned);
        let op = if source == bank {
            Edit::MoveSwatch {
                color: hex.into(),
                group: group_name,
                before: before.map(str::to_owned),
            }
        } else {
            Edit::TransferSwatch {
                source: source.into(),
                palette: bank.into(),
                color: hex.into(),
                group: group_name,
            }
        };
        self.palette_move(
            op,
            format!("{hex} → {bank} / {}", group.unwrap_or("Sin categoría")),
        );
    }
    fn palette_group(&mut self, ui: &mut Ui, p: &Project, bank: &Palette, group: Option<&str>) {
        let label = group.unwrap_or("Sin categoría");
        let members: Vec<_> = bank
            .colors
            .iter()
            .filter(|c| {
                bank.groups
                    .iter()
                    .find(|g| g.contains(c))
                    .map(|g| g.name.as_str())
                    == group
            })
            .map(String::as_str)
            .collect();
        ui.push_id(group, |ui| {
            let collapsed_id = ui.id().with("plegada");
            let mut folded = ui
                .ctx()
                .data(|d| d.get_temp::<bool>(collapsed_id).unwrap_or(false));
            if !bank.groups.is_empty() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.;
                    let width = (row_space(ui) - 28.).max(25.);
                    let (rect, r) =
                        ui.allocate_exact_size(vec2(width, 24.), Sense::click_and_drag());
                    let selected = group.is_some() && group == self.swatches.active.as_deref();
                    draw_row(ui, rect, &r, selected);
                    let tint = if selected { AMBER } else { TEXT };
                    (if folded { Icon::Right } else { Icon::Down }).paint(
                        ui.painter(),
                        rect.left_center() + vec2(8., 0.),
                        9.,
                        tint,
                    );
                    clipped_name(
                        ui.painter(),
                        Rect::from_min_max(rect.min, rect.max - vec2(22., 0.)),
                        19.,
                        label,
                        body(12.),
                        tint,
                    );
                    ui.painter().text(
                        rect.right_center() - vec2(3., 0.),
                        Align2::RIGHT_CENTER,
                        members.len(),
                        mono(10.),
                        MUTED,
                    );
                    accessible(&r, &format!("Categoría {label}"));
                    if r.clicked() {
                        folded = !folded;
                        self.swatches.active = group.map(str::to_owned);
                        ui.ctx().data_mut(|d| d.insert_temp(collapsed_id, folded));
                    }
                    if let Some(name) = group {
                        drag::source(
                            &r,
                            self.session.revision(),
                            Item::Group(bank.name.clone(), name.into()),
                        );
                    }
                    let sorting = r
                        .dnd_hover_payload::<(u64, Item)>()
                        .is_some_and(|p| matches!(p.1, Item::Group(_, _)));
                    if let Some((item, below)) =
                        drag::drop(ui, &r, self.session.revision(), !sorting, |v| match v {
                            Item::Swatch(_, _) => true,
                            Item::Group(owner, n) => {
                                owner == &bank.name && Some(n.as_str()) != group
                            }
                            _ => false,
                        })
                    {
                        match item {
                            Item::Swatch(source, hex) => {
                                self.place_swatch(&source, &bank.name, &hex, group, None)
                            }
                            Item::Group(_, name) => {
                                let before = group
                                    .and_then(|g| bank.groups.iter().position(|v| v.name == g))
                                    .and_then(|i| bank.groups.get(i + usize::from(below)))
                                    .map(|g| g.name.clone());
                                self.palette_move(
                                    Edit::MovePaletteGroup {
                                        name: name.clone(),
                                        before,
                                    },
                                    format!("Categoría «{name}» reordenada."),
                                );
                            }
                            _ => {}
                        }
                    }
                    r.on_hover_text(format!("{} / {label}", bank.name))
                        .context_menu(|ui| self.group_actions(ui, p, bank, group));
                    let menu = ui
                        .menu_button("···", |ui| self.group_actions(ui, p, bank, group))
                        .response;
                    accessible(&menu, &format!("Opciones de categoría {label}"));
                    menu.on_hover_text(format!("Opciones de «{label}»"));
                });
            }
            if folded && !bank.groups.is_empty() {
                return;
            }
            let columns = ((row_space(ui) + 3.) / 24.).floor().max(1.) as usize;
            let side = ((row_space(ui) - (columns - 1) as f32 * 3.) / columns as f32)
                .floor()
                .clamp(12., 28.);
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing = vec2(3., 3.);
                for (line, colors) in members.chunks(columns).enumerate() {
                    ui.horizontal(|ui| {
                        for (offset, hex) in colors.iter().enumerate() {
                            let next = members.get(line * columns + offset + 1).copied();
                            self.swatch_tile(ui, p, bank, group, hex, next, side);
                        }
                    });
                }
            });
        });
    }
    fn group_actions(&mut self, ui: &mut Ui, p: &Project, bank: &Palette, group: Option<&str>) {
        ui.strong(group.unwrap_or("Sin categoría"));
        ui.separator();
        if ui.button("Añadir color…").clicked() {
            self.begin_palette(Kind::Color, &bank.name, group);
            ui.close_menu();
        }
        if let Some(name) = group {
            if ui.button("Renombrar categoría…").clicked() {
                self.begin_palette(Kind::RenameGroup, &bank.name, group);
                ui.close_menu();
            }
            if p.colors.palettes.len() > 1 {
                ui.menu_button("Mover a paleta", |ui| {
                    for dest in &p.colors.palettes {
                        if dest.name != bank.name && ui.button(&dest.name).clicked() {
                            self.move_bank_group(&bank.name, &dest.name, name);
                            ui.close_menu();
                        }
                    }
                });
            }
            if ui
                .button("Disolver categoría")
                .on_hover_text("Pasar las muestras a Sin categoría.")
                .clicked()
            {
                self.edit(Edit::RemovePaletteGroup { name: name.into() });
                ui.close_menu();
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn swatch_tile(
        &mut self,
        ui: &mut Ui,
        p: &Project,
        bank: &Palette,
        group: Option<&str>,
        hex: &str,
        next: Option<&str>,
        side: f32,
    ) {
        let (rect, r) = ui.allocate_exact_size(Vec2::splat(side), Sense::click_and_drag());
        accessible(&r, hex);
        let pen = ui.painter();
        pen.rect_filled(rect, 3, color(hex));
        let primary = hex.eq_ignore_ascii_case(&self.session.workspace.color);
        if primary || r.hovered() {
            pen.rect_stroke(
                rect,
                3,
                Stroke::new(if primary { 3.0_f32 } else { 2.0_f32 }, DARK),
                StrokeKind::Inside,
            );
            pen.rect_stroke(
                rect.shrink(1.),
                2,
                Stroke::new(1.0_f32, Color32::WHITE),
                StrokeKind::Inside,
            );
        }
        if primary {
            pen.line_segment(
                [
                    rect.left_top() + vec2(4., 6.),
                    rect.left_top() + vec2(6., 8.),
                ],
                Stroke::new(1.8_f32, Color32::WHITE),
            );
            pen.line_segment(
                [
                    rect.left_top() + vec2(6., 8.),
                    rect.left_top() + vec2(10., 4.),
                ],
                Stroke::new(1.8_f32, Color32::WHITE),
            );
        }
        if hex.eq_ignore_ascii_case(&self.session.workspace.secondary) {
            let dot = rect.right_bottom() - vec2(5., 5.);
            pen.circle_filled(dot, 3., DARK);
            pen.circle_filled(dot, 1.7, Color32::WHITE);
        }
        if r.clicked() {
            self.session.workspace.color = hex.into();
            self.swatches.active = group.map(str::to_owned);
        }
        if r.secondary_clicked() {
            self.session.workspace.secondary = hex.into();
        }
        let rev = self.session.revision();
        drag::source(&r, rev, Item::Swatch(bank.name.clone(), hex.into()));
        if let Some((Item::Swatch(source, from), after)) = drag::drop_at(
            ui,
            &r,
            rev,
            Placement::Swatches,
            |v| matches!(v,Item::Swatch(owner,c) if owner==&bank.name && c!=hex),
        ) {
            self.place_swatch(
                &source,
                &bank.name,
                &from,
                group,
                if after { next } else { Some(hex) },
            );
        }
        r.on_hover_text(format!(
            "{hex} · {} / {}",
            bank.name,
            group.unwrap_or("Sin categoría")
        ))
        .context_menu(|ui| {
            ui.strong(hex);
            ui.separator();
            if !bank.groups.is_empty() {
                ui.menu_button("Mover a categoría", |ui| {
                    for to in bank
                        .groups
                        .iter()
                        .map(|g| Some(g.name.as_str()))
                        .chain(std::iter::once(None))
                    {
                        if ui
                            .add_enabled(to != group, Button::new(to.unwrap_or("Sin categoría")))
                            .clicked()
                        {
                            self.place_swatch(&bank.name, &bank.name, hex, to, None);
                            ui.close_menu();
                        }
                    }
                });
            }
            if p.colors.palettes.len() > 1 {
                ui.menu_button("Mover a paleta", |ui| {
                    for dest in &p.colors.palettes {
                        if dest.name != bank.name && ui.button(&dest.name).clicked() {
                            self.place_swatch(&bank.name, &dest.name, hex, None, None);
                            ui.close_menu();
                        }
                    }
                });
            }
            if ui.button("Quitar muestra").clicked() {
                self.edit(Edit::RemoveSwatch { color: hex.into() });
                ui.close_menu();
            }
        });
    }
}
