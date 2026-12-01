use super::*;
use crate::selection::{Area, Combine, Query, Shape};

#[derive(Default)]
pub(super) struct SelectionTools {
    context: Option<(Selection, u64)>,
    prior: Option<Area>,
    samples: Vec<String>,
    multiple: bool,
    limited: bool,
}
impl Editor {
    pub(super) fn start_color_selection(&mut self) {
        self.selection_tools = SelectionTools {
            context: Some((self.session.selection(), self.session.revision())),
            prior: self.session.workspace.region.clone(),
            limited: self.session.workspace.region.is_some(),
            ..Default::default()
        };
    }
    fn ensure_color_context(&mut self) {
        if self.selection_tools.context != Some((self.session.selection(), self.session.revision()))
        {
            self.start_color_selection();
        }
    }
    fn update_colors(&mut self) {
        if self.selection_tools.samples.is_empty() {
            self.session.workspace.region = self.selection_tools.prior.clone();
            return;
        }
        let s = self.session.selection();
        let p = self.session.snapshot();
        let c = &p.characters[s.character];
        let query = Query {
            area: if self.selection_tools.limited {
                self.selection_tools.prior.clone()
            } else {
                None
            },
            colors: self.selection_tools.samples.clone(),
            tolerance: self.session.workspace.tolerance,
            combine: self.session.workspace.selection_combine,
            ..Default::default()
        };
        if let Ok(result) = query.select(
            c.width,
            c.height,
            &c.frame(s).unwrap().cels[s.layer].0,
            self.selection_tools.prior.as_ref(),
        ) {
            self.session.workspace.region = Some(result);
        }
    }
    pub(super) fn pick_selection_color(&mut self, p: [i32; 2]) {
        self.ensure_color_context();
        let s = self.session.selection();
        let c = &self.session.project().characters[s.character];
        let index = ((p[1] as u32 * c.width + p[0] as u32) * 4) as usize;
        let px = &c.frame(s).unwrap().cels[s.layer].0[index..index + 4];
        if px[3] == 0 {
            self.note("Tocá un píxel pintado para tomar una muestra.");
            return;
        }
        let color = format!("#{:02X}{:02X}{:02X}", px[0], px[1], px[2]);
        if !self.selection_tools.multiple {
            self.selection_tools.samples.clear();
        }
        if !self.selection_tools.samples.contains(&color) && self.selection_tools.samples.len() < 32
        {
            self.selection_tools.samples.push(color);
        }
        self.update_colors();
    }
    pub(super) fn tolerance_wheel(&mut self, delta: f32) {
        self.ensure_color_context();
        self.session.workspace.tolerance = (i16::from(self.session.workspace.tolerance)
            + if delta > 0. { 2 } else { -2 })
        .clamp(0, 100) as u8;
        self.update_colors();
    }
    pub(super) fn selection_bar(&mut self, ui: &mut Ui, c: &Character, s: Selection, width: f32) {
        let tool = self.session.workspace.tool;
        if matches!(tool, Tool::Magic | Tool::Select) {
            let mut shape = self.session.workspace.selection_shape;
            if tool == Tool::Select && shape == Shape::Lasso {
                shape = Shape::Rectangle;
            }
            let options = &[
                (Shape::Rectangle, "Marco"),
                (Shape::Ellipse, "Elipse"),
                (Shape::Lasso, "Lazo mágico"),
            ][..if tool == Tool::Magic { 3 } else { 2 }];
            if width >= 575. {
                for &(value, label) in options {
                    ui.selectable_value(&mut shape, value, label)
                        .on_hover_text(shape_tip(value, tool));
                }
            } else {
                let current = options.iter().find(|(v, _)| *v == shape).unwrap().1;
                ComboBox::from_id_salt("contorno de selección")
                    .width(76.)
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        for &(value, label) in options {
                            ui.selectable_value(&mut shape, value, label)
                                .on_hover_text(shape_tip(value, tool));
                        }
                    })
                    .response
                    .on_hover_text("Forma del contorno de selección.");
            }
            if tool == Tool::Magic
                || self.session.workspace.selection_shape != Shape::Lasso
                || shape != Shape::Rectangle
            {
                self.session.workspace.selection_shape = shape;
            }
            ui.separator();
        }
        let previous = self.session.workspace.selection_combine;
        let modes = [
            (
                Combine::Replace,
                "Nueva",
                "Reemplazar la selección con el siguiente trazo.",
            ),
            (
                Combine::Add,
                "Sumar",
                "Añadir los píxeles del siguiente trazo a la selección.",
            ),
            (
                Combine::Subtract,
                "Restar",
                "Quitar los píxeles del siguiente trazo de la selección.",
            ),
            (
                Combine::Intersect,
                "Intersecar",
                "Conservar solo los píxeles comunes a las dos selecciones.",
            ),
        ];
        for &(mode, label, tip) in &modes[..if width >= 515. { 4 } else { 3 }] {
            ui.selectable_value(&mut self.session.workspace.selection_combine, mode, label)
                .on_hover_text(tip);
        }
        if tool == Tool::ColorSelect {
            self.ensure_color_context();
            if width >= 460. {
                ui.separator();
                self.color_range(ui);
            }
        }
        ui.menu_button(if width >= 440. { "Opciones" } else { "…" }, |ui| {
            if width < 515. {
                let (mode, label, tip) = modes[3];
                if ui
                    .selectable_value(&mut self.session.workspace.selection_combine, mode, label)
                    .on_hover_text(tip)
                    .clicked()
                {
                    ui.close_menu();
                }
            }
            if tool == Tool::ColorSelect {
                if width < 460. {
                    self.color_range(ui);
                }
                self.color_samples(ui);
            }
            self.mask_actions(ui, c, s);
        })
        .response
        .on_hover_text("Más opciones de selección y acciones sobre los píxeles seleccionados.");
        if tool == Tool::ColorSelect && previous != self.session.workspace.selection_combine {
            self.update_colors();
        }
    }
    fn color_range(&mut self, ui: &mut Ui) {
        ui.label("Tolerancia");
        if ui
            .add(
                DragValue::new(&mut self.session.workspace.tolerance)
                    .range(0..=100)
                    .suffix(" %"),
            )
            .on_hover_text("Con 0 se exige el mismo RGB. La rueda sobre el lienzo ajusta el rango.")
            .changed()
        {
            self.update_colors();
        }
    }
    fn color_samples(&mut self, ui: &mut Ui) {
        ui.checkbox(&mut self.selection_tools.multiple, "Acumular muestras")
            .on_hover_text("Añadir cada color que toqués al conjunto.");
        let mut changed = false;
        if self.selection_tools.prior.is_some() {
            changed |= ui
                .checkbox(
                    &mut self.selection_tools.limited,
                    "Dentro de la selección inicial",
                )
                .changed();
        }
        let mut remove = None;
        ui.horizontal_wrapped(|ui| {
            for (i, hex) in self.selection_tools.samples.iter().enumerate() {
                let (r, response) = ui.allocate_exact_size(vec2(22., 19.), Sense::click());
                ui.painter().rect_filled(r, 3, color(hex));
                if response
                    .on_hover_text(format!("{hex} · Quitar muestra"))
                    .clicked()
                {
                    remove = Some(i);
                }
            }
        });
        if let Some(i) = remove {
            self.selection_tools.samples.remove(i);
            changed = true;
        }
        if changed {
            self.update_colors();
        }
    }
    pub(super) fn mask_actions(&mut self, ui: &mut Ui, c: &Character, s: Selection) {
        let mask = self.session.workspace.region.clone();
        if let Some(mask) = mask {
            ui.label(format!("{} px seleccionados", mask.count()));
            if ui
                .button("Solo pintados")
                .on_hover_text("Ajustar la selección a los píxeles con opacidad.")
                .clicked()
            {
                self.session.workspace.region = Query {
                    area: Some(mask.clone()),
                    painted_only: true,
                    ..Default::default()
                }
                .select(
                    c.width,
                    c.height,
                    &c.frame(s).unwrap().cels[s.layer].0,
                    None,
                )
                .ok();
                ui.close_menu();
            }
            if ui
                .button("Degradado")
                .on_hover_text("Sombrear dentro de esta selección.")
                .clicked()
            {
                self.set_tool(Tool::Gradient);
                ui.close_menu();
            }
            if ui
                .add_enabled(mask.count() > 0, Button::new("Usar con huesos"))
                .on_hover_text("Ir al esqueleto con esta selección para crear una cadena o vincular un hueso existente.")
                .clicked()
            {
                self.session.workspace.rig_mode = RigMode::Edit;
                self.bones.capture_area = false;
                self.set_tool(Tool::Bone);
                ui.close_menu();
            }
            if ui
                .button("Quitar selección")
                .on_hover_text("Deseleccionar (Esc).")
                .clicked()
            {
                self.session.workspace.region = None;
                self.selection_tools = Default::default();
                ui.close_menu();
            }
        } else {
            ui.add_enabled(false, Button::new("Sin selección"));
        }
    }
}
fn shape_tip(shape: Shape, tool: Tool) -> &'static str {
    match (shape, tool) {
        (Shape::Lasso, Tool::Magic) => {
            "Rodeá el elemento. Al soltar, el contorno se ajusta a sus píxeles pintados y respeta los huecos."
        }
        (Shape::Rectangle, Tool::Magic) => {
            "Capturar solo los píxeles pintados dentro del rectángulo."
        }
        (Shape::Ellipse, Tool::Magic) => "Capturar solo los píxeles pintados dentro de la elipse.",
        (Shape::Rectangle, _) => "Seleccionar entre dos esquinas.",
        (Shape::Ellipse, _) => "Seleccionar dentro del óvalo.",
        _ => "Rodear a mano alzada.",
    }
}
pub(super) fn draw_contour(pen: &Painter, rect: Rect, scale: f32, mask: &Area, w: u32, h: u32) {
    let Some([left, top, width, height]) = mask.bounds() else {
        return;
    };
    let mut lines = Vec::new();
    let mut edge = |x: u32, y: u32, dx: f32, dy: f32| {
        let a = rect.min + vec2(x as f32 * scale, y as f32 * scale);
        lines.push([a, a + vec2(dx, dy) * scale]);
    };
    for y in top..top + height {
        for x in left..left + width {
            if !mask.has(x, y) {
                continue;
            }
            if x == 0 || !mask.has(x - 1, y) {
                edge(x, y, 0., 1.);
            }
            if y == 0 || !mask.has(x, y - 1) {
                edge(x, y, 1., 0.);
            }
            if x + 1 == w || !mask.has(x + 1, y) {
                edge(x + 1, y, 0., 1.);
            }
            if y + 1 == h || !mask.has(x, y + 1) {
                edge(x, y + 1, 1., 0.);
            }
        }
    }
    for (thick, col) in [(2.5_f32, DARK), (1.0_f32, AMBER)] {
        for &line in &lines {
            pen.line_segment(line, Stroke::new(thick, col));
        }
    }
}
