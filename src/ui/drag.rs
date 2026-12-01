use super::*;
#[derive(Clone, PartialEq)]
pub(super) enum Item {
    Folder(u32),
    Sprite(usize),
    Clip(usize, usize),
    Layer(usize, usize),
    Swatch(String),
    Group(String),
}
pub(super) fn source(r: &Response, rev: u64, item: Item) {
    r.dnd_set_drag_payload((rev, item));
    if r.dragged() {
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
    let payload = r.dnd_hover_payload::<(u64, Item)>()?;
    if payload.0 != rev || !accept(&payload.1) {
        return None;
    }
    let below = ui
        .input(|i| i.pointer.hover_pos())
        .is_some_and(|p| p.y > r.rect.center().y);
    if into {
        ui.painter()
            .rect_stroke(r.rect, 2, Stroke::new(1.5_f32, ACCENT), StrokeKind::Inside);
    } else {
        let y = if below { r.rect.bottom() } else { r.rect.top() };
        ui.painter().line_segment(
            [pos2(r.rect.left(), y), pos2(r.rect.right(), y)],
            Stroke::new(2.0_f32, ACCENT),
        );
    }
    r.dnd_release_payload::<(u64, Item)>()
        .map(|v| (v.1.clone(), below))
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
