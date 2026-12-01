use super::forms::Kind;
use super::panels::icon;
use super::*;

impl Editor {
    pub(super) fn layer_properties(&mut self, ui: &mut Ui, c: &Character, s: Selection) {
        ui.horizontal(|ui| {
            line_title(ui, "Capas del sprite");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon(ui, Icon::Plus, "Añadir capa", false).clicked() {
                    self.begin(Kind::Layer);
                }
            });
        });
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = vec2(3., 2.);
            for (index, layer) in c.layers.iter().enumerate().rev() {
                ui.push_id(("capa", index), |ui| {
                    ui.horizontal(|ui| {
                        let tip = if layer.visible {
                            "Ocultar esta capa en todos los cuadros del sprite"
                        } else {
                            "Mostrar esta capa en todos los cuadros del sprite"
                        };
                        if icon(
                            ui,
                            if layer.visible {
                                Icon::Eye
                            } else {
                                Icon::EyeOff
                            },
                            tip,
                            false,
                        )
                        .clicked()
                        {
                            self.edit(Edit::LayerVisibility {
                                layer: index,
                                visible: !layer.visible,
                            });
                        }
                        let (rect, response) = row(ui, 29., s.layer == index, &layer.name);
                        let painter = ui.painter_at(rect);
                        painter.text(
                            rect.left_center() + vec2(8., 0.),
                            Align2::LEFT_CENTER,
                            &layer.name,
                            body(13.),
                            if layer.visible { TEXT } else { MUTED },
                        );
                        self.layer_drag(ui, &response, s, index);
                        if response.clicked() {
                            self.select(Selection { layer: index, ..s });
                        }
                        response.context_menu(|ui| {
                            self.layer_actions(ui, c, Selection { layer: index, ..s })
                        });
                    });
                });
            }
        });
        ui.add_space(8.);
        ui.separator();
        ui.add_space(5.);
        let layer = &c.layers[s.layer];
        object_title(ui, &layer.name, "Capa activa");
        let mut opacity = layer.opacity;
        ui.horizontal(|ui| {
            ui.label("Opacidad");
            ui.spacing_mut().slider_width = (ui.available_width() - 62.).clamp(35., 110.);
            if ui
                .add(
                    Slider::new(&mut opacity, 0..=255)
                        .custom_formatter(|v, _| format!("{:.1} %", v * 100. / 255.))
                        .custom_parser(|text| {
                            text.trim()
                                .trim_end_matches('%')
                                .trim()
                                .replace(',', ".")
                                .parse::<f64>()
                                .ok()
                                .map(|percent| percent * 255. / 100.)
                        }),
                )
                .on_hover_text("Transparencia de esta capa en todo el sprite.")
                .changed()
            {
                self.edit(Edit::SetLayer {
                    name: None,
                    visible: None,
                    opacity: Some(opacity),
                });
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .button("Efectos…")
                .on_hover_text("Ajustar tono, saturación, brillo, contraste y mezcla.")
                .clicked()
            {
                self.begin(Kind::Effects);
            }
            ui.menu_button("Organizar", |ui| self.layer_actions(ui, c, s))
                .response
                .on_hover_text("Duplicar, ordenar o cambiar el nombre de la capa.");
        });
    }
    fn layer_actions(&mut self, ui: &mut Ui, c: &Character, target: Selection) {
        let layer = target.layer;
        ui.strong(format!("{} / {}", c.name, c.layers[layer].name));
        ui.separator();
        if ui.button("Renombrar capa…").clicked() {
            ui.close_menu();
            self.select(target);
            self.begin(Kind::RenameLayer);
        }
        if ui.button("Duplicar capa").clicked() {
            ui.close_menu();
            let stem: String = c.layers[layer].name.chars().take(54).collect();
            let name = (1..)
                .map(|i| {
                    if i == 1 {
                        format!("{stem} copia")
                    } else {
                        format!("{stem} copia {i}")
                    }
                })
                .find(|n| {
                    c.layers
                        .iter()
                        .all(|l| l.name.to_lowercase() != n.to_lowercase())
                })
                .unwrap();
            self.edit_at(target, Edit::DuplicateLayer { name });
        }
        if ui
            .add_enabled(layer + 1 < c.layers.len(), Button::new("Subir capa"))
            .clicked()
        {
            ui.close_menu();
            self.edit_at(target, Edit::MoveLayer { to: layer + 1 });
        }
        if ui
            .add_enabled(layer > 0, Button::new("Bajar capa"))
            .clicked()
        {
            ui.close_menu();
            self.edit_at(target, Edit::MoveLayer { to: layer - 1 });
        }
        ui.separator();
        if ui
            .add_enabled(c.layers.len() > 1, Button::new("Eliminar capa…"))
            .clicked()
        {
            ui.close_menu();
            self.select(target);
            self.begin(Kind::RemoveLayer);
        }
    }
}
