use super::*;
use crate::pattern::{Axes, Pattern};

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Radial,
    Mirror,
    Tile,
}
impl Mode {
    fn name(self) -> &'static str {
        match self {
            Self::Radial => "Radial",
            Self::Mirror => "Espejo",
            Self::Tile => "Mosaico",
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Radial => "Simetría radial",
            Self::Mirror => "Dibujo en espejo",
            Self::Tile => "Mosaico editable",
        }
    }
    fn icon(self) -> Icon {
        match self {
            Self::Radial => Icon::Radial,
            Self::Mirror => Icon::Mirror,
            Self::Tile => Icon::Tile,
        }
    }
    fn value(self, p: Pattern) -> Option<&'static str> {
        if self == Self::Radial {
            return match p.radial {
                2 => Some("2×"),
                4 => Some("4×"),
                8 => Some("8×"),
                _ => None,
            };
        }
        match if self == Self::Tile { p.tile } else { p.mirror } {
            Axes::Off => None,
            Axes::X => Some("X"),
            Axes::Y => Some("Y"),
            Axes::Both => Some("XY"),
        }
    }
}
impl Editor {
    pub(super) fn pattern_controls(&mut self, ui: &mut Ui, small: bool, c: &Character) {
        // Right-to-left header: keep Radial closest to the drawing tools.
        for mode in [Mode::Tile, Mode::Mirror, Mode::Radial] {
            let value = mode.value(self.session.workspace.pattern);
            let id = ui.make_persistent_id(mode.title());
            let open = ui.memory(|m| m.is_popup_open(id));
            let compact_icon = small && mode != Mode::Radial;
            let label = if compact_icon {
                value.unwrap_or("").to_string()
            } else {
                match value {
                    Some(v) => format!("{} {v}", mode.name()),
                    None => mode.name().into(),
                }
            };
            let width = if compact_icon {
                if value.is_some() { 46. } else { 32. }
            } else if small {
                if value.is_some() { 82. } else { 67. }
            } else if value.is_some() {
                98.
            } else {
                84.
            };
            let (rect, r) = ui.allocate_exact_size(vec2(width, 30.), Sense::click());
            let active = value.is_some();
            let tint = if active { ACCENT } else { TEXT };
            let fill = if active {
                SELECTED
            } else if open || r.hovered() {
                RAISED
            } else {
                Color32::TRANSPARENT
            };
            let pen = ui.painter();
            pen.rect_filled(rect, 4, fill);
            if active || open || r.has_focus() {
                pen.rect_stroke(
                    rect,
                    4,
                    Stroke::new(1.0_f32, if active { ACCENT } else { EDGE }),
                    StrokeKind::Inside,
                );
            }
            let center = if label.is_empty() {
                rect.center()
            } else {
                rect.left_center() + vec2(13., 0.)
            };
            mode.icon().paint(pen, center, 17., tint);
            if !label.is_empty() {
                pen.text(
                    rect.left_center() + vec2(25., 0.),
                    Align2::LEFT_CENTER,
                    &label,
                    body(12.),
                    tint,
                );
            }
            if !small {
                Icon::Down.paint(pen, rect.right_center() - vec2(7., 0.), 9., MUTED);
            }
            r.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, active, mode.title()));
            let r = r
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(format!(
                    "{} · {}",
                    mode.title(),
                    value.unwrap_or("Desactivado")
                ));
            if r.clicked() {
                ui.memory_mut(|m| m.toggle_popup(id));
            }
            eframe::egui::popup::popup_below_widget(
                ui,
                id,
                &r,
                eframe::egui::popup::PopupCloseBehavior::CloseOnClickOutside,
                |ui| {
                    ui.set_min_width(212.);
                    ui.strong(mode.title());
                    ui.separator();
                    let w = &mut self.session.workspace;
                    if mode == Mode::Radial {
                        ui.horizontal(|ui| {
                            for (n, label) in [(1, "Desactivada"), (2, "2×"), (4, "4×"), (8, "8×")]
                            {
                                ui.selectable_value(&mut w.pattern.radial, n, label)
                                    .on_hover_text(if n == 1 {
                                        "Un solo trazo.".into()
                                    } else {
                                        format!("Repetir el trazo en {n} sectores.")
                                    });
                            }
                        });
                    } else {
                        let axes = if mode == Mode::Tile {
                            &mut w.pattern.tile
                        } else {
                            &mut w.pattern.mirror
                        };
                        for (value, label) in [
                            (Axes::Off, "Desactivado"),
                            (Axes::X, "Horizontal"),
                            (Axes::Y, "Vertical"),
                            (Axes::Both, "Ambos ejes"),
                        ] {
                            ui.selectable_value(axes, value, label);
                        }
                    }
                    if mode != Mode::Tile && mode.value(w.pattern).is_some() {
                        ui.separator();
                        ui.label("Centro de simetría");
                        let [x, y] = w.pattern.center2(c.width, c.height);
                        let (mut x, mut y) = (x as f32 / 2., y as f32 / 2.);
                        ui.horizontal(|ui| {
                            let rx = ui.add(
                                DragValue::new(&mut x)
                                    .prefix("X ")
                                    .range(0.0..=(c.width - 1) as f32)
                                    .speed(0.5),
                            );
                            let ry = ui.add(
                                DragValue::new(&mut y)
                                    .prefix("Y ")
                                    .range(0.0..=(c.height - 1) as f32)
                                    .speed(0.5),
                            );
                            if rx.changed() || ry.changed() {
                                w.pattern.center =
                                    Some([(x * 2.).round() as i32, (y * 2.).round() as i32]);
                            }
                            if ui.small_button("Centrar").clicked() {
                                w.pattern.center = None;
                            }
                        });
                        ui.checkbox(&mut w.pattern_guides, "Mostrar guías");
                    }
                },
            );
        }
    }
    pub(super) fn navigation_rect(inner: Rect) -> Rect {
        let width = if inner.width() >= 310. { 256. } else { 189. };
        Rect::from_min_size(
            inner.right_bottom() - vec2(width + 9., 42.),
            vec2(width, 34.),
        )
    }
    pub(super) fn canvas_navigation(&mut self, ui: &mut Ui, rect: Rect) {
        let pen = ui.painter();
        pen.rect_filled(rect, 6, PANEL);
        pen.rect_stroke(rect, 6, Stroke::new(1.0_f32, EDGE), StrokeKind::Inside);
        let mut nav = ui.new_child(
            UiBuilder::new()
                .id_salt("navegar lienzo")
                .max_rect(rect.shrink2(vec2(3., 2.)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        nav.spacing_mut().item_spacing.x = 0.;
        let normal = rect.width() > 200.;
        let icon = super::panels::icon;
        if normal {
            if icon(
                &mut nav,
                Icon::Grid,
                "Cuadrícula (G)",
                self.session.workspace.grid,
            )
            .clicked()
            {
                self.session.workspace.grid ^= true;
            }
            if icon(
                &mut nav,
                Icon::Layers,
                "Piel de cebolla (O)",
                self.session.workspace.onion,
            )
            .clicked()
            {
                self.session.workspace.onion ^= true;
            }
            nav.separator();
        }
        if icon(&mut nav, Icon::Minus, "Alejar", false).clicked() {
            self.zoom(-1);
        }
        let (r, _) = nav.allocate_exact_size(vec2(31., 26.), Sense::hover());
        nav.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            format!("{}×", self.board.zoom.max(1)),
            mono(11.),
            TEXT,
        );
        if icon(&mut nav, Icon::Plus, "Acercar", false).clicked() {
            self.zoom(1);
        }
        nav.separator();
        let fit = self.session.workspace.zoom == 0 && self.session.workspace.pan == [0., 0.];
        if button(
            &mut nav,
            Some(Icon::Fit),
            "Ajustar",
            "Ajustar a la ventana",
            if fit { Tone::Selected } else { Tone::Quiet },
        )
        .clicked()
        {
            self.session.workspace.zoom = 0;
            self.session.workspace.pan = [0., 0.];
        }
    }
}
