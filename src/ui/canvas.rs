use super::*;
use crate::pattern::{Axes, Pattern};
use crate::pixels::Ink;
use crate::selection::{Area, Combine, Query, Shape};

struct BrushStroke {
    pattern: Pattern,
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
    outline: super::outline::Outline,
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
fn pixel_at(pos: Pos2, r: Rect, scale: f32, c: &Character, tile: Axes) -> [i32; 2] {
    let offset = (pos - r.min) / scale;
    let [ex, ey] = tile.extent();
    let axis =
        |v: f32, n: u32, e: i32| (v.floor() as i32).clamp(-e * n as i32, (1 + e) * n as i32 - 1);
    [axis(offset.x, c.width, ex), axis(offset.y, c.height, ey)]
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
        let local = w.pattern.wrap(p, c.width, c.height).unwrap();
        let f = c.frame(s).unwrap();
        if tool == Tool::Picker {
            let bytes = pixels::composite(c, f);
            let i = ((local[1] as u32 * c.width + local[0] as u32) * 4) as usize;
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
            self.pick_selection_color(local);
            return;
        }
        if tool == Tool::Bone {
            self.begin_bone(c, s, local);
            return;
        }
        if matches!(tool, Tool::Move | Tool::Select | Tool::Lasso | Tool::Magic) {
            let moving = tool == Tool::Move
                || (tool == Tool::Select
                    && w.selection_combine == Combine::Replace
                    && w.region
                        .as_ref()
                        .is_some_and(|a| a.has(local[0] as u32, local[1] as u32)));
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
            pattern: w.pattern,
            from: p,
            to: p,
            start_color: w.color.clone(),
            end_color: w.secondary.clone(),
            steps: w.gradient_steps,
            dither: w.dither,
            region: w.region.clone(),
        });
        let pattern = w.pattern;
        let mask = w.region.clone();
        let original = crate::rig::target(c, s, w.edit_bone.as_deref())
            .unwrap_or_else(|_| f.cels[s.layer].clone());
        let mut frame = f.clone();
        frame.cels[s.layer] = original.clone();
        let size = w.size;
        let color = w.color.clone();
        self.session.workspace.playing = false;
        if ink == Ink::Fill {
            self.edit(Edit::PatternStroke(crate::pattern::Stroke {
                pattern,
                tool: ink,
                region: mask,
                pixel_perfect: false,
                color,
                size,
                points: vec![p],
            }));
            return;
        }
        self.board.stroke = Some(BrushStroke {
            pattern,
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
            self.move_bone(
                c,
                s,
                [
                    p[0].clamp(0, c.width as i32 - 1),
                    p[1].clamp(0, c.height as i32 - 1),
                ],
            );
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
                stroke.pattern.brush(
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
                let Ok(outline) = self
                    .session
                    .workspace
                    .pattern
                    .selection_shape(m.shape, &m.points, c.width, c.height)
                else {
                    return;
                };
                let query = Query {
                    area: Some(outline),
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
                    Edit::PatternStroke(crate::pattern::Stroke {
                        pattern: stroke.pattern,
                        tool: stroke.ink,
                        region: stroke.mask,
                        pixel_perfect: stroke.pixel_perfect,
                        color: stroke.color,
                        size: stroke.size,
                        points: stroke.points,
                    })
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
        self.finish_bone_pointer();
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
        let navigation = Self::navigation_rect(inner);
        let dpi = ctx.pixels_per_point();
        let pattern = self.session.workspace.pattern;
        let [ex, ey] = pattern.tile.extent();
        let fit = (((inner.width() - 53.) * dpi / (c.width as f32 * (1 + 2 * ex) as f32))
            .min((inner.height() - 58.) * dpi / (c.height as f32 * (1 + 2 * ey) as f32)))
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
            ((size.x * (1 + 2 * ex) as f32 + inner.width()) / 2. - 24.).max(0.),
            ((size.y * (1 + 2 * ey) as f32 + inner.height()) / 2. - 24.).max(0.),
        );
        let pan = Vec2::from(self.session.workspace.pan).clamp(-limit, limit);
        self.session.workspace.pan = pan.into();
        let min = inner.center() - size * 0.5 + pan;
        let min = pos2((min.x * dpi).round() / dpi, (min.y * dpi).round() / dpi);
        let rect = Rect::from_min_size(min, size);
        let reach = vec2(ex as f32 * size.x, ey as f32 * size.y);
        let visible = Rect::from_min_max(rect.min - reach, rect.max + reach).intersect(inner);
        let response = ui.interact(visible, ui.id().with("lienzo"), Sense::click_and_drag());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, "Lienzo de dibujo"));
        let hover = ui.input(|i| i.pointer.hover_pos());
        let world_hover = hover
            .filter(|p| visible.contains(*p) && !navigation.contains(*p))
            .map(|pos| pixel_at(pos, rect, scale, c, pattern.tile));
        self.board.hover = world_hover.and_then(|p| pattern.wrap(p, c.width, c.height));
        if self.board.panning.is_some() {
            ctx.set_cursor_icon(CursorIcon::Grabbing);
        } else if self.form.is_none()
            && !ctx.is_context_menu_open()
            && hover.is_some_and(|p| inner.contains(p) && !navigation.contains(p))
            && self.session.workspace.tool == Tool::Hand
        {
            ctx.set_cursor_icon(CursorIcon::Grab);
        } else if response.hovered()
            && let Some(pt) = world_hover
        {
            let cursor = match self.session.workspace.tool {
                Tool::Bone if pattern.wrap(pt, c.width, c.height) != Some(pt) => {
                    CursorIcon::NotAllowed
                }
                Tool::Bone => self.bone_cursor(c, s, pt),
                Tool::Move => {
                    if self.board.marquee.is_some() {
                        CursorIcon::Grabbing
                    } else {
                        CursorIcon::Grab
                    }
                }
                Tool::Select
                    if self.session.workspace.selection_combine == Combine::Replace
                        && self.board.hover.is_some_and(|[x, y]| {
                            self.session
                                .workspace
                                .region
                                .as_ref()
                                .is_some_and(|a| a.has(x as u32, y as u32))
                        }) =>
                {
                    CursorIcon::Move
                }
                _ => CursorIcon::Crosshair,
            };
            ctx.set_cursor_icon(cursor);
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
                        && inner.contains(pos)
                        && !navigation.contains(pos)
                        && !ctx.memory(|m| m.any_popup_open())
                        && !dock.contains(pos)
                        && !ctx.is_context_menu_open()
                        && ctx.layer_id_at(pos) == Some(ui.layer_id()) =>
                    {
                        if self.session.workspace.tool == Tool::Bone
                            && rect.contains(pos)
                            && button == PointerButton::Secondary
                            && modifiers.is_none()
                        {
                            if !self.split_at_pointer(c, s, pos, rect, scale) {
                                self.note("Hacé clic derecho sobre el tramo que querés dividir.");
                            }
                            ctx.request_repaint();
                            continue;
                        }
                        let pt = pixel_at(pos, rect, scale, c, pattern.tile);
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
                        if tool != Tool::Hand
                            && (!visible.contains(pos)
                                || (tool == Tool::Bone && !rect.contains(pos)))
                        {
                            continue;
                        }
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
                        self.move_mark(&ctx, pixel_at(pos, rect, scale, c, pattern.tile), pos);
                        changed = true;
                    }
                    Event::PointerButton {
                        pos,
                        pressed: false,
                        button,
                        ..
                    } if self.board.active_button == Some(button) => {
                        self.move_mark(&ctx, pixel_at(pos, rect, scale, c, pattern.tile), pos);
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
        let mut tiles = Vec::new();
        for j in -ey..=ey {
            for i in -ex..=ex {
                let tile = rect.translate(vec2(i as f32 * size.x, j as f32 * size.y));
                if tile.intersects(inner) {
                    tiles.push(tile);
                    checker(&pen, tile, (scale * 3.).max(3.));
                }
            }
        }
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
                for &tile in &tiles {
                    pen.image(id, tile, UV, Color32::from_white_alpha(g.alpha));
                }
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
        for &tile in &tiles {
            pen.image(id, tile, UV, Color32::WHITE);
        }
        if front {
            draw_ghosts(self);
        }
        for &rect in &tiles {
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
        }
        if pattern.tile != Axes::Off {
            pen.rect_stroke(rect, 0, egui_stroke(1.4, ACCENT), StrokeKind::Outside);
        }
        if self.session.workspace.pattern_guides
            && (pattern.mirror != Axes::Off || pattern.radial > 1)
        {
            let [x, y] = pattern.center2(c.width, c.height);
            let pivot = rect.min + vec2((x + 1) as f32, (y + 1) as f32) * (scale / 2.);
            let stroke = egui_stroke(1., Color32::from_rgba_unmultiplied(255, 171, 94, 160));
            if pattern.mirror.x() {
                pen.extend(eframe::egui::Shape::dashed_line(
                    &[pos2(pivot.x, rect.top()), pos2(pivot.x, rect.bottom())],
                    stroke,
                    4.,
                    4.,
                ));
            }
            if pattern.mirror.y() {
                pen.extend(eframe::egui::Shape::dashed_line(
                    &[pos2(rect.left(), pivot.y), pos2(rect.right(), pivot.y)],
                    stroke,
                    4.,
                    4.,
                ));
            }
            if pattern.radial > 1 {
                let guide = pen.with_clip_rect(rect.intersect(pen.clip_rect()));
                let radius = rect.size().length();
                for i in 0..pattern.radial {
                    let angle = std::f32::consts::TAU * f32::from(i) / f32::from(pattern.radial)
                        - std::f32::consts::FRAC_PI_2;
                    guide.extend(eframe::egui::Shape::dashed_line(
                        &[pivot, pivot + Vec2::angled(angle) * radius],
                        stroke,
                        5.,
                        5.,
                    ));
                }
                guide.circle_filled(pivot, 3., DARK);
                guide.circle_stroke(pivot, 4., stroke);
            }
        }
        if pattern.tile == Axes::Off {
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
        }
        if let Some(mask) = &self.session.workspace.region
            && !tiles.is_empty()
        {
            let time = ctx.input(|i| i.time);
            for &tile in &tiles {
                self.board.outline.paint(&pen, tile, scale, mask, time);
            }
            if mask.bounds().is_some() {
                ctx.request_repaint_after(Duration::from_millis(80));
            }
        }
        self.draw_bone(&pen, rect, scale, c, s);
        if let Some([x, y]) = world_hover
            && matches!(self.session.workspace.tool, Tool::Pencil | Tool::Eraser)
        {
            let n = self.session.workspace.size as i32;
            let off = (n - 1) / 2;
            let mut previews = Vec::new();
            pattern.images([x, y], c.width, c.height, |center| {
                if !previews.contains(&center) {
                    previews.push(center);
                }
            });
            for tile in &tiles {
                for &[px, py] in &previews {
                    let ring = Rect::from_min_size(
                        tile.min + vec2((px - off) as f32, (py - off) as f32) * scale,
                        Vec2::splat(n as f32 * scale),
                    )
                    .intersect(*tile);
                    pen.rect_stroke(ring, 0, egui_stroke(1., TEXT), StrokeKind::Inside);
                }
            }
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
                    let active = tool == self.session.workspace.tool;
                    let response = button(
                        ui,
                        None,
                        "",
                        &tip,
                        if active { Tone::Primary } else { Tone::Quiet },
                    );
                    Icon::from(tool).paint(
                        ui.painter(),
                        response.rect.center(),
                        18.,
                        if active { DARK } else { TEXT },
                    );
                    if response.clicked() {
                        self.set_tool(tool);
                    }
                }
            });
        }
        self.canvas_navigation(ui, navigation);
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
