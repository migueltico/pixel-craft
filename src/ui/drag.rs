use super::*;
#[derive(Clone, PartialEq)]
pub(super) enum Item {
    Folder(u32),
    Sprite(usize),
    Clip(usize, usize),
    Layer(usize, usize),
    Palette(String),
    Swatch(String, String),
    Group(String, String),
}
pub(super) fn source(r: &Response, rev: u64, item: Item) {
    r.dnd_set_drag_payload((rev, item));
    if r.hovered() && !r.ctx.input(|i| i.pointer.any_down()) {
        r.ctx.set_cursor_icon(CursorIcon::Grab);
    }
    if r.dragged() {
        r.ctx
            .layer_painter(r.layer_id)
            .with_clip_rect(r.interact_rect)
            .rect_filled(r.rect, 2, Color32::from_rgba_unmultiplied(22, 19, 22, 65));
        r.ctx.set_cursor_icon(CursorIcon::Grabbing);
    }
}
pub(super) fn drop(
    ui: &Ui,
    r: &Response,
    rev: u64,
    into: bool,
    accept: impl Fn(&Item) -> bool,
) -> Option<(Item, bool)> {
    drop_at(
        ui,
        r,
        rev,
        if into {
            Placement::Inside
        } else {
            Placement::Rows
        },
        accept,
    )
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Placement {
    Inside,
    Rows,
    Swatches,
}
pub(super) fn drop_at(
    ui: &Ui,
    r: &Response,
    rev: u64,
    placement: Placement,
    accept: impl Fn(&Item) -> bool,
) -> Option<(Item, bool)> {
    let payload = r.dnd_hover_payload::<(u64, Item)>()?;
    if payload.0 != rev || !accept(&payload.1) {
        return None;
    }
    let pos = ui.input(|i| i.pointer.interact_pos())?;
    let below = if placement == Placement::Swatches {
        pos.x > r.rect.center().x
    } else {
        pos.y > r.rect.center().y
    };
    let p = ui.painter();
    let rect = r.rect;
    match placement {
        Placement::Inside => {
            p.rect_filled(rect, 3, Color32::from_rgba_unmultiplied(255, 132, 51, 32));
            p.rect_stroke(rect, 3, Stroke::new(2.0_f32, ACCENT), StrokeKind::Inside);
        }
        Placement::Rows | Placement::Swatches => {
            let line = if placement == Placement::Swatches {
                let x = if below {
                    rect.right() - 1.
                } else {
                    rect.left() + 1.
                };
                [pos2(x, rect.top()), pos2(x, rect.bottom())]
            } else {
                let y = if below {
                    rect.bottom() - 1.
                } else {
                    rect.top() + 1.
                };
                [pos2(rect.left() + 2., y), pos2(rect.right() - 2., y)]
            };
            p.line_segment(line, Stroke::new(5.0_f32, DARK));
            p.line_segment(line, Stroke::new(2.5_f32, ACCENT));
            p.circle_filled(line[0], 2.5, ACCENT);
        }
    }
    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    r.dnd_release_payload::<(u64, Item)>()
        .map(|v| (v.1.clone(), below))
}
pub(super) fn feedback(ctx: &Context, project: &Project, revision: u64) {
    let Some(payload) = eframe::egui::DragAndDrop::payload::<(u64, Item)>(ctx) else {
        return;
    };
    let Some(mouse) = ctx.pointer_interact_pos() else {
        return;
    };
    if payload.0 != revision {
        return;
    }
    let (icon, name) = match &payload.1 {
        Item::Folder(id) => (
            Icon::Folder,
            project
                .folders
                .iter()
                .find(|f| f.id == *id)
                .map(|v| v.name.as_str()),
        ),
        Item::Sprite(i) => (
            Icon::Base,
            project.characters.get(*i).map(|v| v.name.as_str()),
        ),
        Item::Clip(c, i) => (
            Icon::Clip,
            project
                .characters
                .get(*c)
                .and_then(|c| c.clips.get(*i))
                .map(|v| v.name.as_str()),
        ),
        Item::Layer(c, i) => (
            Icon::Layers,
            project
                .characters
                .get(*c)
                .and_then(|c| c.layers.get(*i))
                .map(|v| v.name.as_str()),
        ),
        Item::Palette(n) | Item::Group(_, n) | Item::Swatch(_, n) => {
            (Icon::ColorPalette, Some(n.as_str()))
        }
    };
    let Some(name) = name else {
        return;
    };
    let pen = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("elemento arrastrado")));
    let galley = pen.layout_no_wrap(name.to_owned(), bold(12.), TEXT);
    let size = vec2((galley.size().x + 38.).min(255.), 29.);
    let screen = ctx.screen_rect().shrink(4.);
    let offset = (mouse + vec2(14., -size.y - 6.))
        .max(screen.min)
        .min(screen.max - size);
    let rect = Rect::from_min_size(offset, size);
    pen.rect_filled(rect, 4, PANEL);
    pen.rect_stroke(rect, 4, Stroke::new(1.3_f32, ACCENT), StrokeKind::Inside);
    let center = rect.left_center() + vec2(14., 0.);
    if matches!(payload.1, Item::Swatch(_, _)) {
        pen.circle_filled(center, 6., color(name));
        pen.circle_stroke(center, 6., Stroke::new(1.0_f32, TEXT));
    } else {
        icon.paint(&pen, center, 15., ACCENT);
    }
    super::library::clipped_name(&pen, rect, 28., name, bold(12.), TEXT);
    ctx.set_cursor_icon(CursorIcon::Grabbing);
}
impl Editor {
    pub(super) fn layer_drag(&mut self, ui: &Ui, r: &Response, s: Selection, i: usize) {
        let rev = self.session.revision();
        source(r, rev, Item::Layer(s.character, i));
        if let Some((Item::Layer(_, from), below)) = drop(
            ui,
            r,
            rev,
            false,
            |t| matches!(t,Item::Layer(c,l) if *c==s.character && *l!=i),
        ) {
            // The uppermost visible row is the highest compositing index.
            let slot = i + usize::from(!below);
            self.edit_at(
                Selection { layer: from, ..s },
                Edit::MoveLayer {
                    to: slot - usize::from(from < slot),
                },
            );
        }
    }
}
