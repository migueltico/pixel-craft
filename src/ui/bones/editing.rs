mod controls;
use super::*;
use crate::rig::{Chain, Joint};
use crate::selection::{Area as PixelArea, Combine, Shape as RegionShape};

type Point = [i32; 2];
type Hit = (String, Option<Joint>);

#[derive(Clone)]
enum Pointer {
    Place {
        start: Point,
        now: Point,
    },
    Move {
        name: String,
        joint: Joint,
        press: Point,
        from: Point,
        to: Point,
    },
}

#[derive(Default)]
pub(super) struct Structure {
    context: Option<(Selection, u64, RigMode)>,
    armed: bool,
    points: Vec<Point>,
    parent: Option<String>,
    pointer: Option<Pointer>,
    picking: bool,
    hide_pixels: bool,
    pub(super) owned: Option<PixelArea>,
}
impl Structure {
    pub(super) fn sync(&mut self, s: Selection, revision: u64, mode: RigMode) {
        let next = Some((s, revision, mode));
        if self.context.is_some() && next != self.context {
            self.clear();
            self.picking = false;
        }
        self.context = next;
    }
    fn clear(&mut self) {
        self.armed = false;
        self.points.clear();
        self.parent = None;
        self.pointer = None;
    }
    fn drawing(&self) -> bool {
        self.armed || !self.points.is_empty() || matches!(self.pointer, Some(Pointer::Place { .. }))
    }
    pub(super) fn dragging(&self) -> bool {
        self.pointer.is_some()
    }
    pub(super) fn cancel_pointer(&mut self) {
        self.pointer = None;
    }
    pub(super) fn pointer_to(&mut self, point: Point) {
        match self.pointer.as_mut() {
            Some(Pointer::Move {
                press, from, to, ..
            }) => *to = [from[0] + point[0] - press[0], from[1] + point[1] - press[1]],
            Some(Pointer::Place { now, .. }) => *now = point,
            None => {}
        }
    }
    fn push(&mut self, point: Point) {
        if self.points.last() != Some(&point) {
            self.points.push(point);
        }
    }
}

impl Editor {
    pub(in crate::ui) fn choosing_bone_pixels(&self) -> bool {
        self.bones.structure.picking
    }
    pub(in crate::ui) fn leaving_bone_tool(&mut self, t: Tool) {
        self.bones.structure.clear();
        if !matches!(
            t,
            Tool::Magic | Tool::Select | Tool::Lasso | Tool::ColorSelect
        ) {
            self.bones.structure.picking = false;
        }
    }
    pub(in crate::ui) fn bone_cursor(&self, c: &Character, s: Selection, p: Point) -> CursorIcon {
        if matches!(self.bones.structure.pointer, Some(Pointer::Move { .. }))
            || self.bones.drag.is_some()
        {
            return CursorIcon::Grabbing;
        }
        if self.bones.structure.drawing() {
            return CursorIcon::Crosshair;
        }
        match self.bone_hit(c, s, p, self.session.workspace.rig_mode == RigMode::Pose) {
            Some((_, Some(_))) => CursorIcon::Grab,
            Some((_, None)) => CursorIcon::PointingHand,
            None => CursorIcon::Crosshair,
        }
    }
    pub(super) fn bone_hit(
        &self,
        c: &Character,
        s: Selection,
        point: Point,
        posed: bool,
    ) -> Option<Hit> {
        let tolerance = (7.0 / f64::from(self.board.zoom.max(1))).clamp(0.51, 2.0);
        let mut best = None;
        let mut rank = (3, u64::MAX, true, true);
        for b in c
            .bones
            .iter()
            .filter(|b| b.layer == s.layer && c.layers[b.layer].visible)
        {
            let (a, z) = if posed {
                let p = self
                    .bones
                    .axes
                    .iter()
                    .find(|(n, _)| n == &b.name)
                    .map_or_else(
                        || crate::skeleton::world(c, c.frame(s).unwrap(), b),
                        |(_, p)| *p,
                    );
                (p.pivot, crate::skeleton::joint(b, p))
            } else {
                (crate::skeleton::rest_head(c, b), b.tip)
            };
            for (handle, distance) in [
                (
                    Some(Joint::Head),
                    crate::skeleton::segment_distance(point, a, a),
                ),
                (
                    Some(Joint::Tip),
                    crate::skeleton::segment_distance(point, z, z),
                ),
                (None, crate::skeleton::segment_distance(point, a, z)),
            ] {
                let candidate = (
                    u8::from(handle.is_none()),
                    (distance * 1000.).round() as u64,
                    self.bones.active.as_deref() != Some(&b.name),
                    handle != Some(Joint::Tip),
                );
                if distance <= tolerance && candidate < rank {
                    rank = candidate;
                    best = Some((b.name.clone(), handle));
                }
            }
        }
        best
    }
    pub(super) fn begin_structure(&mut self, c: &Character, s: Selection, p: Point) {
        if !self.bones.structure.drawing()
            && let Some((name, joint)) = self.bone_hit(c, s, p, false)
        {
            self.session.workspace.active_bone = Some(name.clone());
            self.session.workspace.active_joint = joint;
            self.sync_bones(c, s);
            if let Some(joint) = joint {
                let b = rig::find(c, s.layer, &name).unwrap();
                let (name, joint) = if joint == Joint::Head
                    && let Some(parent) = &b.parent
                {
                    (parent.clone(), Joint::Tip)
                } else {
                    (name, joint)
                };
                let owner = crate::skeleton::bone(c, &name).unwrap();
                let from = if joint == Joint::Head {
                    owner.rest.reference.pivot
                } else {
                    owner.tip
                };
                self.bones.structure.pointer = Some(Pointer::Move {
                    name,
                    joint,
                    press: p,
                    from,
                    to: from,
                });
            }
            return;
        }
        if !self.bones.structure.drawing() && self.bones.active.is_some() {
            self.start_chain(None);
        }
        self.bones.structure.pointer = Some(Pointer::Place { start: p, now: p });
    }
    pub(in crate::ui) fn finish_bone_pointer(&mut self) {
        match self.bones.structure.pointer.take() {
            Some(Pointer::Place { start, now }) => {
                if self.bones.structure.points.is_empty() {
                    self.bones.structure.push(start);
                }
                self.bones.structure.push(now);
            }
            Some(Pointer::Move {
                name,
                joint,
                from,
                to,
                ..
            }) if from != to => self.edit(Edit::MoveBoneJoint { name, joint, to }),
            _ => {}
        }
        self.bones.release();
    }
    fn start_chain(&mut self, parent: Option<(&str, Point)>) {
        self.bones.structure.clear();
        self.bones.structure.armed = true;
        self.session.workspace.active_joint = None;
        if self.bones.active.is_some() {
            self.bones.name.clear();
        }
        if let Some((name, tip)) = parent {
            self.bones.structure.parent = Some(name.to_owned());
            self.bones.structure.points.push(tip);
        } else {
            self.session.workspace.active_bone = None;
        }
    }
    fn finish_chain(&mut self) -> bool {
        let d = &self.bones.structure;
        if d.points.len() < 2 {
            self.note("Marcá un segundo punto para terminar la cadena.");
            return false;
        }
        let s = self.session.selection();
        let c = &self.session.project().characters[s.character];
        let stem = self.bones.name.trim();
        let mut names: Vec<String> = Vec::new();
        let mut serial = if stem.is_empty() { 1 } else { 0 };
        for _ in 1..d.points.len() {
            loop {
                let base = if stem.is_empty() { "Hueso" } else { stem };
                let suffix = if serial == 0 {
                    String::new()
                } else {
                    format!(" {serial}")
                };
                let name = format!(
                    "{}{suffix}",
                    base.chars().take(64 - suffix.len()).collect::<String>()
                );
                serial = if serial == 0 { 2 } else { serial + 1 };
                if c.bones.iter().all(|b| !b.name.eq_ignore_ascii_case(&name))
                    && !names.contains(&name)
                {
                    names.push(name);
                    break;
                }
            }
        }
        let last = names.last().unwrap().clone();
        let chain = Chain {
            names,
            envelope: self.bones.capture_area.then_some(self.bones.envelope),
            points: d.points.clone(),
            parent: d.parent.clone(),
            area: (!self.bones.capture_area)
                .then(|| self.session.workspace.region.clone())
                .flatten(),
            reach: self.bones.capture_area.then_some(self.bones.reach),
            radius: self.bones.radius,
        };
        match self.session.edit(s, Edit::CreateBoneChain(chain)) {
            Ok(()) => {
                self.bones.structure.clear();
                self.bones.name.clear();
                self.session.workspace.active_bone = Some(last);
                self.session.workspace.active_joint = Some(Joint::Tip);
                self.session.workspace.edit_bone = None;
                self.after_edit();
                true
            }
            Err(e) => {
                self.note(e);
                false
            }
        }
    }
    pub(in crate::ui) fn rig_key(&mut self, key: Key) -> bool {
        if self.session.workspace.tool != Tool::Bone {
            return false;
        }
        if self.session.workspace.rig_mode == RigMode::Pose
            && self.bones.changed
            && key == Key::Escape
        {
            self.bones.cancel_drag();
            self.board.reset_gesture();
            return true;
        }
        if !self.bones.structure.drawing() {
            return false;
        }
        match key {
            Key::Enter | Key::Escape => {
                self.bones.structure.cancel_pointer();
                if self.bones.structure.points.len() >= 2 {
                    self.finish_chain();
                } else {
                    self.bones.structure.clear();
                }
                self.board.reset_gesture();
            }
            Key::Backspace => {
                self.bones.structure.points.pop();
                if self.bones.structure.points.is_empty() {
                    self.bones.structure.parent = None;
                }
            }
            _ => return false,
        }
        true
    }
    fn bind_pixels(&mut self, name: &str) {
        let reach = self.bones.capture_area.then_some(self.bones.reach);
        let area = if reach.is_none() {
            self.session.workspace.region.clone()
        } else {
            None
        };
        match self.session.edit(
            self.session.selection(),
            Edit::AssignBone {
                name: name.into(),
                envelope: self.bones.capture_area.then_some(self.bones.envelope),
                area,
                reach,
            },
        ) {
            Ok(()) => {
                self.session.workspace.region = None;
                self.bones.structure.picking = false;
                self.set_tool(Tool::Bone);
                self.bones.structure.hide_pixels = false;
                self.after_edit();
                let s = self.session.selection();
                let c = &self.session.project().characters[s.character];
                let count = rig::owned(c, s, name).map_or(0, |a| a.count());
                self.note(format!("{name} · {count} píxeles vinculados"));
            }
            Err(e) => self.note(e),
        }
    }
    pub(super) fn draw_structure(
        &self,
        pen: &Painter,
        rect: Rect,
        scale: f32,
        c: &Character,
        s: Selection,
    ) {
        let d = &self.bones.structure;
        let pos =
            |p: Point| rect.min + vec2((p[0] as f32 + 0.5) * scale, (p[1] as f32 + 0.5) * scale);
        if !d.hide_pixels
            && !d.drawing()
            && let Some(PixelArea::Pixels { runs }) = &d.owned
        {
            for &[y, left, right] in runs {
                let corner = rect.min + vec2(left as f32 * scale, y as f32 * scale);
                pen.rect_filled(
                    Rect::from_min_size(corner, vec2((right - left + 1) as f32 * scale, scale)),
                    0,
                    Color32::from_rgba_unmultiplied(255, 147, 64, 83),
                );
            }
        }
        let segment = |a: Point, b: Point, selected: bool, root: bool| {
            let (a, b) = (pos(a), pos(b));
            let col = if selected {
                ACCENT
            } else {
                Color32::from_rgb(236, 208, 179)
            };
            pen.line_segment(
                [a, b],
                Stroke::new(if selected { 5.0_f32 } else { 3.5_f32 }, DARK),
            );
            pen.line_segment(
                [a, b],
                Stroke::new(if selected { 2.8_f32 } else { 1.6_f32 }, col),
            );
            let r = if selected { 5. } else { 3.5 };
            if root {
                pen.rect_filled(
                    Rect::from_center_size(a, Vec2::splat(2. * (r + 1.))),
                    2,
                    DARK,
                );
                pen.rect_filled(Rect::from_center_size(a, Vec2::splat(2. * r)), 2, col);
            } else {
                pen.circle_filled(a, r + 1., DARK);
                pen.circle_filled(a, r, col);
            }
            pen.circle_filled(b, r + 1., DARK);
            pen.circle_filled(b, r, col);
        };
        for selected in [false, true] {
            for b in c.bones.iter().filter(|b| {
                b.layer == s.layer
                    && c.layers[b.layer].visible
                    && (Some(&b.name) == self.bones.active.as_ref()) == selected
            }) {
                let (mut a, mut z) = (crate::skeleton::rest_head(c, b), b.tip);
                if let Some(Pointer::Move {
                    name, joint, to, ..
                }) = &d.pointer
                {
                    if *joint == Joint::Tip && &b.name == name {
                        z = *to;
                    }
                    if (*joint == Joint::Head && &b.name == name)
                        || (*joint == Joint::Tip && b.parent.as_ref() == Some(name))
                    {
                        a = *to;
                    }
                }
                if selected && self.bones.capture_area && !d.drawing() {
                    super::super::bone_binding::influence(
                        pen,
                        rect,
                        scale,
                        c,
                        a,
                        z,
                        self.bones.envelope,
                    );
                }
                segment(a, z, selected, b.parent.is_none());
                if selected && let Some(joint) = self.session.workspace.active_joint {
                    let p = pos(if joint == Joint::Head { a } else { z });
                    pen.circle_filled(p, 5.0, Color32::from_rgb(255, 232, 166));
                    pen.circle_stroke(p, 8., Stroke::new(1.5_f32, TEXT));
                }
            }
        }
        let mut points = d.points.clone();
        let fixed = points.len();
        if let Some(Pointer::Place { start, now }) = d.pointer {
            if points.is_empty() {
                points.push(start);
            }
            points.push(now);
        } else if !points.is_empty()
            && let Some(p) = self.board.hover
            && points.last() != Some(&p)
        {
            points.push(p);
        }
        for (i, pair) in points.windows(2).enumerate() {
            if self.bones.capture_area {
                super::super::bone_binding::influence(
                    pen,
                    rect,
                    scale,
                    c,
                    pair[0],
                    pair[1],
                    self.bones.envelope,
                );
            }
            if i + 1 >= fixed {
                pen.add(Shape::dashed_line(
                    &[pos(pair[0]), pos(pair[1])],
                    Stroke::new(1.5_f32, AMBER),
                    5.,
                    4.,
                ));
            } else {
                segment(pair[0], pair[1], true, i == 0 && d.parent.is_none());
            }
        }
        if let Some(&p) = d.points.last() {
            pen.circle_stroke(pos(p), 7., Stroke::new(1.0_f32, TEXT));
        }
    }
}
