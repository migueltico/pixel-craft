use super::drag::{self, Item};
use super::forms::Kind;
use super::*;
#[derive(Default)]
pub(super) struct Swatches {
    pub(super) height: Option<f32>,
    pub(super) active: Option<String>,
}
impl Editor {
    pub(super) fn palette_panel(&mut self, ui: &mut Ui, p: &Project) {
        if self
            .swatches
            .active
            .as_ref()
            .is_some_and(|n| p.palette_groups.iter().all(|g| &g.name != n))
        {
            self.swatches.active = None;
        }
        ui.horizontal(|ui| {
            txt(ui, "Paleta", bold(17.), TEXT);
            txt(
                ui,
                &format!("{} colores", p.palette.len()),
                mono(10.),
                MUTED,
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.menu_button("+", |ui| {
                    if ui.button("Añadir color…").clicked() {
                        self.begin(Kind::Color);
                        ui.close_menu();
                    }
                    if ui.button("Nueva categoría…").clicked() {
                        self.begin_group(Kind::Group, None);
                        ui.close_menu();
                    }
                    if ui.button("Guardar paleta propia…").clicked() {
                        self.begin(Kind::Palette);
                        ui.close_menu();
                    }
                })
                .response
                .on_hover_text("Añadir un color, crear una categoría o guardar esta paleta.");
            });
        });
        let active = p
            .palettes
            .iter()
            .find(|pal| pal.colors == p.palette && pal.groups == p.palette_groups)
            .map(|pal| pal.name.as_str())
            .or_else(|| {
                crate::palettes::PRESETS
                    .iter()
                    .find(|(_, colors)| p.palette_groups.is_empty() && *colors == p.palette)
                    .map(|(n, _)| *n)
            })
            .unwrap_or("Paleta del proyecto");
        ComboBox::from_id_salt("banco de paletas")
            .width(ui.available_width() - 4.)
            .selected_text(active)
            .show_ui(ui, |ui| {
                for &(name, colors) in crate::palettes::PRESETS {
                    if p.palettes.iter().any(|b| b.name == name) {
                        continue;
                    }
                    if ui
                        .selectable_label(active == name, format!("{name}   ·   {}", colors.len()))
                        .clicked()
                    {
                        self.edit(Edit::UsePalette { name: name.into() });
                        self.swatches.active = None;
                    }
                }
                if !p.palettes.is_empty() {
                    ui.separator();
                }
                for pal in &p.palettes {
                    if ui.selectable_label(active == pal.name, &pal.name).clicked() {
                        self.edit(Edit::UsePalette {
                            name: pal.name.clone(),
                        });
                        self.swatches.active = None;
                    }
                }
            })
            .response
            .on_hover_text(
                "Cambiar las muestras disponibles. Los píxeles del sprite conservan sus colores.",
            );
        ui.add_space(5.);
        let height = (ui.available_height() - 37.).max(26.);
        ScrollArea::vertical()
            .id_salt("categorías de paleta")
            .max_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for group in p
                    .palette_groups
                    .iter()
                    .map(Some)
                    .chain(std::iter::once(None))
                {
                    let group_name = group.map(|g| g.name.as_str());
                    ui.push_id(group_name, |ui| {
                        let mut open = true;
                        if !p.palette_groups.is_empty() {
                            let id = ui.id().with("plegada");
                            open = !ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
                            let label = group_name.unwrap_or("Sin categoría");
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.;
                                if super::panels::icon(
                                    ui,
                                    if open { Icon::Down } else { Icon::Right },
                                    &format!(
                                        "{} {label}",
                                        if open { "Contraer" } else { "Desplegar" }
                                    ),
                                    false,
                                )
                                .clicked()
                                {
                                    open = !open;
                                    ui.ctx().data_mut(|d| d.insert_temp(id, !open));
                                }
                                let (rect, r) = row(
                                    ui,
                                    22.,
                                    group_name == self.swatches.active.as_deref(),
                                    label,
                                );
                                ui.painter_at(rect).text(
                                    rect.left_center() + vec2(5., 0.),
                                    Align2::LEFT_CENTER,
                                    label,
                                    bold(12.),
                                    MUTED,
                                );
                                if r.clicked() {
                                    self.swatches.active = group_name.map(str::to_owned);
                                }
                                if let Some(n) = group_name {
                                    drag::source(
                                        &r,
                                        self.session.revision(),
                                        Item::Group(n.into()),
                                    );
                                }
                                if let Some((item, below)) =
                                    drag::drop(ui, &r, self.session.revision(), true, |v| {
                                        matches!(v, Item::Swatch(_) | Item::Group(_))
                                    })
                                {
                                    match item {
                                        Item::Swatch(hex) => self.edit(Edit::MoveSwatch {
                                            color: hex,
                                            group: group_name.map(str::to_owned),
                                            before: None,
                                        }),
                                        Item::Group(name) => {
                                            let before = if below {
                                                group_name
                                                    .and_then(|n| {
                                                        p.palette_groups
                                                            .iter()
                                                            .position(|g| g.name == n)
                                                    })
                                                    .and_then(|i| p.palette_groups.get(i + 1))
                                                    .map(|g| g.name.clone())
                                            } else {
                                                group_name.map(str::to_owned)
                                            };
                                            self.edit(Edit::MovePaletteGroup { name, before });
                                        }
                                        _ => {}
                                    }
                                }
                                r.context_menu(|ui| {
                                    ui.strong(label);
                                    ui.separator();
                                    if ui.button("Añadir color…").clicked() {
                                        self.begin_group(
                                            Kind::Color,
                                            group_name.map(str::to_owned),
                                        );
                                        ui.close_menu();
                                    }
                                    if let Some(n) = group_name {
                                        if ui.button("Renombrar categoría…").clicked() {
                                            self.begin_group(Kind::RenameGroup, Some(n.into()));
                                            ui.close_menu();
                                        }
                                        if ui
                                            .button("Disolver categoría")
                                            .on_hover_text(
                                                "Conservar sus colores en Sin categoría.",
                                            )
                                            .clicked()
                                        {
                                            self.edit(Edit::RemovePaletteGroup { name: n.into() });
                                            ui.close_menu();
                                        }
                                    }
                                });
                            });
                        }
                        if !open {
                            return;
                        }
                        let colors: Vec<_> = p
                            .palette
                            .iter()
                            .filter(|hex| {
                                p.palette_groups
                                    .iter()
                                    .find(|g| g.colors.iter().any(|c| c.eq_ignore_ascii_case(hex)))
                                    .map(|g| g.name.as_str())
                                    == group_name
                            })
                            .collect();
                        let columns = ((ui.available_width() + 3.) / 26.).floor().max(4.) as usize;
                        let side = ((ui.available_width() - (columns - 1) as f32 * 3.)
                            / columns as f32)
                            .floor()
                            .clamp(12., 30.);
                        ui.scope(|ui| {
                            ui.spacing_mut().item_spacing = vec2(3., 3.);
                            for line in colors.chunks(columns) {
                                ui.horizontal(|ui| {
                                    for hex in line {
                                        let (rect, r) = ui.allocate_exact_size(
                                            vec2(side, side),
                                            Sense::click_and_drag(),
                                        );
                                        let hex = hex.as_str();
                                        accessible(&r, hex);
                                        ui.painter().rect_filled(rect, 3, color(hex));
                                        if hex.eq_ignore_ascii_case(&self.session.workspace.color) {
                                            ui.painter().rect_stroke(
                                                rect.shrink(1.),
                                                3,
                                                Stroke::new(2.0_f32, TEXT),
                                                StrokeKind::Inside,
                                            );
                                        }
                                        if hex
                                            .eq_ignore_ascii_case(&self.session.workspace.secondary)
                                        {
                                            ui.painter().circle_filled(
                                                rect.right_bottom() - vec2(4., 4.),
                                                2.2,
                                                TEXT,
                                            );
                                        }
                                        if r.clicked() {
                                            self.session.workspace.color = hex.into();
                                            self.swatches.active = group_name.map(str::to_owned);
                                        }
                                        if r.secondary_clicked() {
                                            self.session.workspace.secondary = hex.into();
                                        }
                                        drag::source(
                                            &r,
                                            self.session.revision(),
                                            Item::Swatch(hex.into()),
                                        );
                                        if let Some((Item::Swatch(color), _)) = drag::drop(
                                            ui,
                                            &r,
                                            self.session.revision(),
                                            true,
                                            |v| matches!(v,Item::Swatch(c) if c!=hex),
                                        ) {
                                            self.edit(Edit::MoveSwatch {
                                                color,
                                                group: group_name.map(str::to_owned),
                                                before: Some(hex.into()),
                                            });
                                        }
                                        r.on_hover_text(format!(
                                            "{hex} · Arrastrar para ordenar o cambiar de categoría."
                                        ))
                                        .context_menu(
                                            |ui| {
                                                ui.strong(format!(
                                                    "{} / {hex}",
                                                    group_name.unwrap_or("Sin categoría")
                                                ));
                                                ui.separator();
                                                ui.menu_button("Mover a categoría", |ui| {
                                                    for to in p
                                                        .palette_groups
                                                        .iter()
                                                        .map(|g| Some(g.name.as_str()))
                                                        .chain(std::iter::once(None))
                                                    {
                                                        if ui
                                                            .button(to.unwrap_or("Sin categoría"))
                                                            .clicked()
                                                        {
                                                            self.edit(Edit::MoveSwatch {
                                                                color: hex.into(),
                                                                group: to.map(str::to_owned),
                                                                before: None,
                                                            });
                                                            ui.close_menu();
                                                        }
                                                    }
                                                });
                                                if ui
                                                    .add_enabled(
                                                        p.palette.len() > 1,
                                                        Button::new("Quitar muestra"),
                                                    )
                                                    .clicked()
                                                {
                                                    self.edit(Edit::RemoveSwatch {
                                                        color: hex.into(),
                                                    });
                                                    ui.close_menu();
                                                }
                                            },
                                        );
                                    }
                                });
                            }
                        });
                    });
                }
            });
        if button(
            ui,
            Some(Icon::Fill),
            &self.session.workspace.color,
            "Elegir color de dibujo",
            Tone::Quiet,
        )
        .clicked()
        {
            self.begin(Kind::Color);
        }
    }
}
