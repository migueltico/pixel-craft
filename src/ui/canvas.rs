use super::*;
use crate::pixels::Ink;
use crate::selection::{Area, Combine, Query, Shape};

struct BrushStroke {
    target: Selection,
    revision: u64,
    frame: FrameData,
    ink: Ink,
    pixel_perfect: bool,
    mask: Option<Area>,
    original: Cel,
    gradient: Option<pixels::Gradient>,
    size: u8,
    color: String,
    points: Vec<[i32; 2]>,
}
type FrameData = crate::project::Frame;
struct Marquee {
    start: [i32; 2],
    original: Option<Area>,
    shape: Shape,
    magic: bool,
    points: Vec<[i32; 2]>,
    moving: bool,
    offset: [i32; 2],
}
#[derive(Default)]
pub(super) struct Board {
    pub(super) zoom: u8,
    pub(super) hover: Option<[i32; 2]>,
    stroke: Option<BrushStroke>,
    marquee: Option<Marquee>,
    panning: Option<(Pos2, Vec2)>,
    active_button: Option<PointerButton>,
    temporary: Option<TextureHandle>,
}
impl Board {
    pub(super) fn reset_gesture(&mut self) {
        self.active_button = None;
        self.stroke = None;
        self.marquee = None;
        self.panning = None;
        self.temporary = None;
    }
}
fn pixel_at(pos: Pos2, r: Rect, scale: f32, c: &Character) -> [i32; 2] {
    [
        ((pos.x - r.left()) / scale)
            .floor()
            .clamp(0., (c.width - 1) as f32) as i32,
        ((pos.y - r.top()) / scale)
            .floor()
            .clamp(0., (c.height - 1) as f32) as i32,
    ]
}
impl Editor {
    pub(super) fn transform(&mut self, flip: bool, mut dx: i32, mut dy: i32) {
        let s = self.session.selection();
        let c = &self.session.project().characters[s.character];
        let region = self.session.workspace.region.clone();
        if let Some([x, y, w, h]) = region.as_ref().and_then(Area::bounds) {
            dx = dx.clamp(-(x as i32), (c.width - x - w) as i32);
            dy = dy.clamp(-(y as i32), (c.height - y - h) as i32);
        }
        let moved = region
            .as_ref()
            .map(|a| a.shifted(c.width, c.height, dx, dy, flip));
        match self.session.edit(
            s,
            Edit::Transform {
                flip,
                dx,
                dy,
                region,
            },
        ) {
            Ok(()) => {
                self.session.workspace.region = moved;
                self.after_edit();
            }
            Err(e) => self.note(e),
        }
    }
    fn preview_texture(&mut self, ctx: &Context, c: &Character, f: &FrameData) {
        let bitmap = ColorImage::from_rgba_unmultiplied(
            [c.width as usize, c.height as usize],
            &pixels::composite(c, f),
        );
        if let Some(t) = &mut self.board.temporary {
            t.set(bitmap, TextureOptions::NEAREST);
        } else {
            self.board.temporary =
                Some(ctx.load_texture("edición actual", bitmap, TextureOptions::NEAREST));
        }
    }
    fn begin_mark(&mut self, p: [i32; 2], pos: Pos2, tool: Tool) {
        let s = self.session.selection();
        let project = self.session.snapshot();
        let c = &project.characters[s.character];
        let w = &self.session.workspace;
        if tool == Tool::Hand {
            self.board.panning = Some((pos, Vec2::from(self.session.workspace.pan)));
            return;
        }
        let f = c.frame(s).unwrap();
        if tool == Tool::Picker {
            let bytes = pixels::composite(c, f);
            let i = ((p[1] as u32 * c.width + p[0] as u32) * 4) as usize;
            if bytes[i + 3] > 0 {
                self.session.workspace.color =
                    format!("#{:02X}{:02X}{:02X}", bytes[i], bytes[i + 1], bytes[i + 2]);
            } else {
                self.note("Ese píxel es transparente.");
            }
            return;
        }
        if !c.layers[s.layer].visible || c.layers[s.layer].opacity == 0 {
            self.note("Mostrá la capa en Capas para editar sus píxeles.");
            return;
        }
        if tool == Tool::ColorSelect {
            self.session.workspace.playing = false;
            self.pick_selection_color(p);
            return;
        }
        if tool == Tool::Bone {
            self.begin_bone(c, s, p);
            return;
        }
        if matches!(tool, Tool::Move | Tool::Select | Tool::Lasso | Tool::Magic) {
            let moving = tool == Tool::Move
                || (tool == Tool::Select
                    && w.selection_combine == Combine::Replace
                    && w.region
                        .as_ref()
                        .is_some_and(|a| a.has(p[0] as u32, p[1] as u32)));
            let shape = match tool {
                Tool::Lasso => Shape::Lasso,
                Tool::Select if w.selection_shape == Shape::Lasso => Shape::Rectangle,
                _ => w.selection_shape,
            };
            self.board.marquee = Some(Marquee {
                start: p,
                original: w.region.clone(),
                moving,
                shape,
                magic: tool == Tool::Magic,
                points: vec![],
                offset: [0, 0],
            });
            self.session.workspace.playing = false;
            return;
        }
        let ink = match tool {
            Tool::Fill => Ink::Fill,
            Tool::Eraser => Ink::Eraser,
            Tool::Line => Ink::Line,
            Tool::Rectangle => Ink::Rectangle,
            Tool::Ellipse => Ink::Ellipse,
            _ => Ink::Pencil,
        };
        let pixel_perfect =
            w.pixel_perfect && w.size == 1 && matches!(tool, Tool::Pencil | Tool::Eraser);
        let gradient = (tool == Tool::Gradient).then(|| pixels::Gradient {
            from: p,
            to: p,
            start_color: w.color.clone(),
            end_color: w.secondary.clone(),
            steps: w.gradient_steps,
            dither: w.dither,
            region: w.region.clone(),
        });
        let mask = w.region.clone();
        let original = crate::rig::target(c, s, w.edit_bone.as_deref())
            .unwrap_or_else(|_| f.cels[s.layer].clone());
        let mut frame = f.clone();
        frame.cels[s.layer] = original.clone();
        let size = w.size;
        let color = w.color.clone();
        self.session.workspace.playing = false;
        if ink == Ink::Fill {
            self.edit(Edit::Paint {
                tool: ink,
                region: mask,
                pixel_perfect: false,
                color,
                size,
                points: vec![p],
            });
            return;
        }
        self.board.stroke = Some(BrushStroke {
            target: s,
            revision: self.session.revision(),
            frame,
            mask,
            original,
            ink,
            pixel_perfect,
            gradient,
            size,
            color,
            points: vec![],
        });
    }
    fn move_mark(&mut self, ctx: &Context, p: [i32; 2], pos: Pos2) {
        if let Some((start, pan)) = self.board.panning {
            self.session.workspace.pan = (pan + (pos - start)).into();
            return;
        }
        let snap = self.session.snapshot();
        let s = self.session.selection();
        let c = &snap.characters[s.character];
        if self.bones.dragging() {
            self.move_bone(c, s, p);
            return;
        }
        if let Some(stroke) = &mut self.board.stroke {
            if stroke.target != s || stroke.revision != self.session.revision() {
                self.board.reset_gesture();
                return;
            }
            if stroke.points.last() == Some(&p) || stroke.points.len() >= 32768 {
                return;
            }
            let prev = stroke.points.last().copied().unwrap_or(p);
            let segment = if stroke.ink.shape() || stroke.gradient.is_some() {
                let first = stroke.points.first().copied().unwrap_or(p);
                stroke.points.clear();
                stroke.points.extend([first, p]);
                stroke.frame.cels[s.layer] = stroke.original.clone();
                [first, p]
            } else {
                stroke.points.push(p);
                [prev, p]
            };
            if stroke.pixel_perfect {
                stroke.frame.cels[s.layer] = stroke.original.clone();
            }
            let bytes = stroke.frame.cels[s.layer].write();
            let ink_color = rgb(&stroke.color).unwrap();
            let result = if let Some(g) = &mut stroke.gradient {
                g.to = p;
                g.draw(bytes, c.width, c.height)
            } else {
                pixels::brush(
                    bytes,
                    c.width,
                    c.height,
                    stroke.ink,
                    stroke.size,
                    if stroke.pixel_perfect {
                        &stroke.points
                    } else {
                        &segment
                    },
                    ink_color,
                    stroke.pixel_perfect,
                    stroke.mask.as_ref(),
                )
            };
            if result.is_ok() {
                let f = stroke.frame.clone();
                self.preview_raster(ctx, c, s, f);
            }
        } else if let Some(m) = &mut self.board.marquee {
            if m.moving {
                let (mut dx, mut dy) = (p[0] - m.start[0], p[1] - m.start[1]);
                if let Some([x, y, w, h]) = m.original.as_ref().and_then(Area::bounds) {
                    dx = dx.clamp(-(x as i32), (c.width - x - w) as i32);
                    dy = dy.clamp(-(y as i32), (c.height - y - h) as i32);
                }
                if [dx, dy] != m.offset {
                    m.offset = [dx, dy];
                    let mut frame = c.frame(s).unwrap().clone();
                    if let Ok(target) =
                        crate::rig::target(c, s, self.session.workspace.edit_bone.as_deref())
                    {
                        frame.cels[s.layer] = target;
                    }
                    let _ = pixels::transform(
                        frame.cels[s.layer].write(),
                        c.width,
                        c.height,
                        false,
                        dx,
                        dy,
                        m.original.as_ref(),
                    );
                    self.session.workspace.region = m
                        .original
                        .as_ref()
                        .map(|a| a.shifted(c.width, c.height, dx, dy, false));
                    self.preview_raster(ctx, c, s, frame);
                }
            } else if m.points.last() != Some(&p) && m.points.len() < 32768 {
                if m.shape != Shape::Lasso && m.points.len() == 2 {
                    m.points.pop();
                }
                m.points.push(p);
                let query = Query {
                    points: m.points.clone(),
                    shape: m.shape,
                    painted_only: m.magic,
                    combine: self.session.workspace.selection_combine,
                    ..Default::default()
                };
                if let Ok(mask) = query.select(
                    c.width,
                    c.height,
                    &c.frame(s).unwrap().cels[s.layer].0,
                    m.original.as_ref(),
                ) {
                    self.session.workspace.region = Some(mask);
                }
            }
        }
    }
    fn preview_raster(&mut self, ctx: &Context, c: &Character, s: Selection, f: FrameData) {
        if let Some(label) = self.session.workspace.edit_bone.as_deref() {
            let mut preview = c.clone();
            if let Ok(before) = crate::rig::target(c, s, Some(label))
                && crate::rig::finish_pixels(
                    &mut preview,
                    s,
                    Some(label),
                    &before,
                    f.cels[s.layer].clone(),
                )
                .is_ok()
            {
                self.preview_texture(ctx, &preview, preview.frame(s).unwrap());
            }
        } else {
            self.preview_texture(ctx, c, &f);
        }
    }
    fn finish_mark(&mut self) {
        if let Some(stroke) = self.board.stroke.take()
            && stroke.revision == self.session.revision()
            && !stroke.points.is_empty()
        {
            self.edit_at(
                stroke.target,
                if let Some(g) = stroke.gradient {
                    Edit::Gradient(g)
                } else {
                    Edit::Paint {
                        tool: stroke.ink,
                        region: stroke.mask,
                        pixel_perfect: stroke.pixel_perfect,
                        color: stroke.color,
                        size: stroke.size,
                        points: stroke.points,
                    }
                },
            );
        }
        if let Some(m) = self.board.marquee.take()
            && m.moving
        {
            self.session.workspace.region = m.original;
            if m.offset != [0, 0] {
                self.transform(false, m.offset[0], m.offset[1]);
            }
        }
        self.bones.release();
        self.board.temporary = None;
        self.board.panning = None;
    }
    pub(super) fn canvas(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let s = self.session.selection();
        let p = self.session.snapshot();
        let c = &p.characters[s.character];
        let area = ui.max_rect();
        let painter = ui.painter().with_clip_rect(area);
        let mut dot = area.top() + 9.;
        while dot < area.bottom() {
            let mut x = area.left() + 10.;
            while x < area.right() {
                painter.circle_filled(pos2(x, dot), 0.8, Color32::from_rgb(55, 50, 53));
                x += 15.;
            }
            dot += 15.;
        }
        let capacity = (((area.height() - 28.) / 32.).floor() as usize).clamp(1, Tool::ALL.len());
        let columns = Tool::ALL.len().div_ceil(capacity);
        let rows = Tool::ALL.len().div_ceil(columns);
        let dock = Rect::from_min_size(
            area.min + vec2(9., 8.),
            vec2(columns as f32 * 31. + 6., rows as f32 * 32. + 6.),
        );
        let inner = Rect::from_min_max(pos2(dock.right() + 5., area.top()), area.max);
        let dpi = ctx.pixels_per_point();
        let fit = (((inner.width() - 53.) * dpi / c.width as f32)
            .min((inner.height() - 58.) * dpi / c.height as f32))
        .floor()
        .clamp(1., 48.) as u8;
        self.board.zoom = if self.session.workspace.zoom == 0 {
            fit
        } else {
            self.session.workspace.zoom
        };
        let scale = self.board.zoom as f32 / dpi;
        let size = vec2(c.width as f32 * scale, c.height as f32 * scale);
        let limit = vec2(
            ((size.x - inner.width()) / 2. + 36.).max(0.),
            ((size.y - inner.height()) / 2. + 36.).max(0.),
        );
        let pan = Vec2::from(self.session.workspace.pan).clamp(-limit, limit);
        self.session.workspace.pan = pan.into();
        let min = inner.center() - size * 0.5 + pan;
        let min = pos2((min.x * dpi).round() / dpi, (min.y * dpi).round() / dpi);
        let rect = Rect::from_min_size(min, size);
        let visible = rect.intersect(inner);
        let response = ui.interact(visible, ui.id().with("lienzo"), Sense::click_and_drag());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, "Lienzo de dibujo"));
        let hover = ui.input(|i| i.pointer.hover_pos());
        self.board.hover = hover
            .filter(|p| visible.contains(*p))
            .map(|pos| pixel_at(pos, rect, scale, c));
        if response.hovered() {
            ctx.set_cursor_icon(if self.session.workspace.tool == Tool::Hand {
                CursorIcon::Grab
            } else {
                CursorIcon::Crosshair
            });
        }
        if self.form.is_none() && self.bones.split.is_none() {
            let mut changed = false;
            for event in ctx.input(|i| i.events.clone()) {
                match event {
                    Event::PointerButton {
                        pos,
                        button,
                        pressed: true,
                        modifiers,
                    } if self.board.active_button.is_none()
                        && visible.contains(pos)
                        && !dock.contains(pos)
                        && !ctx.is_context_menu_open()
                        && ctx.layer_id_at(pos) == Some(ui.layer_id()) =>
                    {
                        if self.session.workspace.tool == Tool::Bone
                            && button == PointerButton::Secondary
                            && modifiers.is_none()
                        {
                            if !self.split_at_pointer(c, s, pos, rect, scale) {
                                self.note("Hacé clic derecho sobre el tramo que querés dividir.");
                            }
                            ctx.request_repaint();
                            continue;
                        }
                        let pt = pixel_at(pos, rect, scale, c);
                        let column = match button {
                            PointerButton::Primary => 0,
                            PointerButton::Secondary => 1,
                            PointerButton::Middle => 2,
                            _ => continue,
                        };
                        let row = usize::from(modifiers.ctrl || modifiers.command)
                            + 2 * usize::from(modifiers.shift)
                            + 4 * usize::from(modifiers.alt);
                        let Some(tool) = self.session.workspace.bindings.0[row][column]
                            .resolve(self.session.workspace.tool)
                        else {
                            continue;
                        };
                        self.board.active_button = Some(button);
                        self.begin_mark(pt, pos, tool);
                        self.move_mark(&ctx, pt, pos);
                        changed = true;
                    }
                    Event::PointerMoved(pos)
                        if self.board.stroke.is_some()
                            || self.board.marquee.is_some()
                            || self.board.panning.is_some()
                            || self.bones.dragging() =>
                    {
                        self.move_mark(&ctx, pixel_at(pos, rect, scale, c), pos);
                        changed = true;
                    }
                    Event::PointerButton {
                        pos,
                        pressed: false,
                        button,
                        ..
                    } if self.board.active_button == Some(button) => {
                        self.move_mark(&ctx, pixel_at(pos, rect, scale, c), pos);
                        self.finish_mark();
                        self.board.active_button = None;
                        changed = true;
                    }
                    Event::MouseWheel { delta, .. }
                        if self.board.hover.is_some()
                            && self.session.workspace.tool == Tool::ColorSelect
                            && delta.y != 0. =>
                    {
                        self.tolerance_wheel(delta.y);
                        changed = true;
                    }
                    Event::WindowFocused(false) => {
                        if let Some(m) = self.board.marquee.take() {
                            self.session.workspace.region = m.original;
                        }
                        self.bones.release();
                        self.board.reset_gesture();
                    }
                    _ => {}
                }
            }
            if changed {
                ctx.request_repaint();
            }
        }
        let pen = painter.with_clip_rect(inner.intersect(area));
        checker(&pen, rect, (scale * 3.).max(3.));
        let fresh = self.session.snapshot();
        let c = &fresh.characters[s.character];
        let ghosts = if !self.session.workspace.playing {
            s.clip
                .map(|i| self.session.workspace.ghosts(&c.clips[i], s.frame))
                .unwrap_or_default()
        } else {
            vec![]
        };
        let front = self.session.workspace.onion_front;
        let draw_ghosts = |editor: &mut Self| {
            for g in &ghosts {
                let id = editor.texture(
                    &ctx,
                    &fresh,
                    Selection {
                        frame: g.frame,
                        ..s
                    },
                    if g.previous { 1 } else { 2 },
                );
                pen.image(id, rect, UV, Color32::from_white_alpha(g.alpha));
            }
        };
        if !front {
            draw_ghosts(self);
        }
        let bone_preview = self.pose_texture(&ctx, c, s);
        let id = self
            .board
            .temporary
            .as_ref()
            .map(|t| t.id())
            .or(bone_preview)
            .unwrap_or_else(|| self.texture(&ctx, &fresh, s, 0));
        pen.image(id, rect, UV, Color32::WHITE);
        if front {
            draw_ghosts(self);
        }
        if self.session.workspace.grid && scale >= 3. {
            let stroke = egui_stroke(0.6, Color32::from_rgba_unmultiplied(191, 173, 157, 46));
            for x in 1..c.width {
                let px = rect.left() + x as f32 * scale;
                pen.line_segment([pos2(px, rect.top()), pos2(px, rect.bottom())], stroke);
            }
            for y in 1..c.height {
                let py = rect.top() + y as f32 * scale;
                pen.line_segment([pos2(rect.left(), py), pos2(rect.right(), py)], stroke);
            }
        }
        pen.rect_stroke(
            rect,
            0,
            egui_stroke(1., Color32::from_rgb(112, 97, 91)),
            StrokeKind::Outside,
        );
        for (horizontal, max) in [(true, c.width), (false, c.height)] {
            let tick = (2f32.powf((48. / scale).max(1.).log2().ceil())) as usize;
            for value in (0..=max as usize).step_by(tick.max(1)) {
                let q = value as f32 * scale;
                let pos = if horizontal {
                    rect.left_top() + vec2(q, -10.)
                } else {
                    rect.left_top() + vec2(-10., q)
                };
                pen.text(
                    pos,
                    if horizontal {
                        Align2::CENTER_CENTER
                    } else {
                        Align2::RIGHT_CENTER
                    },
                    value,
                    mono(9.),
                    MUTED,
                );
            }
        }
        if let Some(mask) = &self.session.workspace.region {
            super::selection_tools::draw_contour(&pen, rect, scale, mask, c.width, c.height);
        }
        self.draw_bone(&pen, rect, scale, c, s);
        if let Some([x, y]) = self.board.hover
            && matches!(self.session.workspace.tool, Tool::Pencil | Tool::Eraser)
        {
            let n = self.session.workspace.size as i32;
            let off = (n - 1) / 2;
            let r = Rect::from_min_size(
                rect.min + vec2((x - off) as f32 * scale, (y - off) as f32 * scale),
                Vec2::splat(n as f32 * scale),
            )
            .intersect(rect);
            pen.rect_stroke(r, 0, egui_stroke(1., TEXT), StrokeKind::Inside);
        }
        painter.rect_filled(dock, 6, RAISED);
        painter.rect_stroke(dock, 6, egui_stroke(1., EDGE), StrokeKind::Inside);
        let mut dock_ui = ui.new_child(
            UiBuilder::new()
                .id_salt("herramientas")
                .max_rect(dock.shrink(4.)),
        );
        dock_ui.spacing_mut().item_spacing = vec2(2., 2.);
        for row in Tool::ALL.chunks(columns) {
            dock_ui.horizontal(|ui| {
                for &tool in row {
                    let tip = format!(
                        "{} ({})\n{}{}",
                        tool.label(),
                        tool.shortcut(),
                        tool.description(),
                        self.session.workspace.bindings.hint(tool)
                    );
                    let code = match tool {
                        Tool::Gradient | Tool::Move => ' ',
                        Tool::Pencil => '\u{e70f}',
                        Tool::Eraser => '\u{e75c}',
                        Tool::Fill => '\u{e790}',
                        Tool::Picker => '\u{ef3c}',
                        Tool::Lasso | Tool::Magic | Tool::ColorSelect => ' ',
                        Tool::Bone => ' ',
                        Tool::Select => '\u{f407}',
                        Tool::Hand => '\u{f271}',
                        _ => ' ',
                    };
                    let active = tool == self.session.workspace.tool;
                    let response = button(
                        ui,
                        code,
                        "",
                        &tip,
                        if active { Tone::Primary } else { Tone::Quiet },
                    );
                    if tool == Tool::Gradient {
                        let box_ = Rect::from_center_size(response.rect.center(), vec2(15., 12.));
                        for i in 0..5 {
                            let shade = if active { 40 + 20 * i } else { 62 + 38 * i };
                            let stripe = Rect::from_min_size(
                                box_.min + vec2(f32::from(i) * 3., 0.),
                                vec2(3., 12.),
                            );
                            ui.painter()
                                .rect_filled(stripe, 0, Color32::from_gray(shade));
                        }
                    }
                    if matches!(tool, Tool::Lasso | Tool::Magic | Tool::ColorSelect) {
                        let center = response.rect.center();
                        let point = |x, y| center + vec2(x, y);
                        let stroke = egui_stroke(1.5, if active { DARK } else { TEXT });
                        let painter = ui.painter();
                        match tool {
                            Tool::Lasso => {
                                let loop_points = [
                                    (-6., -3.),
                                    (-2., -6.),
                                    (4., -5.),
                                    (7., -1.),
                                    (5., 3.),
                                    (0., 4.),
                                    (-6., 1.),
                                    (-6., -3.),
                                ];
                                painter.add(eframe::egui::Shape::line(
                                    loop_points.into_iter().map(|(x, y)| point(x, y)).collect(),
                                    stroke,
                                ));
                                painter.add(eframe::egui::Shape::line(
                                    vec![
                                        point(-3., 3.),
                                        point(-5., 7.),
                                        point(-2., 8.),
                                        point(0., 6.),
                                    ],
                                    stroke,
                                ));
                            }
                            Tool::Magic => {
                                painter.line_segment([point(-6., 7.), point(4., -3.)], stroke);
                                for (x, y) in [(4., -5.), (-3., -5.), (6., 1.)] {
                                    painter.line_segment(
                                        [point(x - 1.8, y), point(x + 1.8, y)],
                                        stroke,
                                    );
                                    painter.line_segment(
                                        [point(x, y - 1.8), point(x, y + 1.8)],
                                        stroke,
                                    );
                                }
                            }
                            _ => {
                                for (x, y) in [(-4., 2.), (4., 2.), (0., -4.)] {
                                    painter.circle_stroke(point(x, y), 3.5, stroke);
                                }
                            }
                        }
                    }
                    if tool == Tool::Bone {
                        let center = response.rect.center();
                        let a = center + vec2(-5., 5.);
                        let b = center + vec2(5., -5.);
                        let col = if active { DARK } else { TEXT };
                        ui.painter().line_segment([a, b], Stroke::new(2.0_f32, col));
                        ui.painter()
                            .circle_stroke(a, 2.5, Stroke::new(1.4_f32, col));
                        ui.painter().circle_stroke(b, 2., Stroke::new(1.4_f32, col));
                    }
                    if tool == Tool::Move {
                        let center = response.rect.center();
                        let stroke = egui_stroke(1.2, if active { DARK } else { MUTED });
                        for dir in [Vec2::RIGHT, Vec2::LEFT, Vec2::UP, Vec2::DOWN] {
                            ui.painter().arrow(center, dir * 8., stroke);
                        }
                    }
                    if matches!(tool, Tool::Line | Tool::Rectangle | Tool::Ellipse) {
                        let box_ = Rect::from_center_size(response.rect.center(), vec2(13., 12.));
                        let stroke = egui_stroke(1.5, if active { DARK } else { MUTED });
                        match tool {
                            Tool::Line => {
                                ui.painter()
                                    .line_segment([box_.left_bottom(), box_.right_top()], stroke);
                            }
                            Tool::Rectangle => {
                                ui.painter()
                                    .rect_stroke(box_, 0, stroke, StrokeKind::Inside);
                            }
                            _ => {
                                ui.painter().circle_stroke(box_.center(), 6.3, stroke);
                            }
                        }
                    }
                    if response.clicked() {
                        self.set_tool(tool);
                    }
                }
            });
        }
        painter.text(
            area.left_bottom() + vec2(12., -9.),
            Align2::LEFT_BOTTOM,
            format!("{} × {} px", c.width, c.height),
            mono(10.),
            MUTED,
        );
    }
}
fn egui_stroke(width: f32, color: Color32) -> eframe::egui::Stroke {
    eframe::egui::Stroke::new(width, color)
}
