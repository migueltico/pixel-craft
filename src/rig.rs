use crate::project::{Cel, Character, Frame, Result, Selection, name, unique};
use crate::selection::Area;
mod influence;
mod split;
mod structure;
mod weights;
pub use influence::{Cap, Influence};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
pub use split::split_bone;
use std::collections::BTreeMap;
pub use structure::{Joint, move_joint, rename_bone};
pub use weights::{Chain, assign, create_chain, owned};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Placement {
    pub pivot: [i32; 2],
    pub angle: i16,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stamp {
    #[serde(default)]
    pub parent_angle: i16,
    pub reference: Placement,
    pub pixels: Cel,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bone {
    pub name: String,
    pub layer: usize,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default = "default_radius")]
    pub radius: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reach: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claimed: Option<Cel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub envelope: Option<Influence>,
    pub tip: [i32; 2],
    pub rest: Stamp,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shapes: BTreeMap<String, Stamp>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Key {
    #[serde(default)]
    pub parent_angle: i16,
    pub placement: Placement,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correction: Option<Stamp>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plane {
    pub background: Cel,
    pub keys: BTreeMap<String, Key>,
}

pub fn default_radius() -> u8 {
    3
}
pub struct Link {
    pub parent: Option<String>,
    pub radius: u8,
}
fn inside(p: [i32; 2], w: u32, h: u32) -> bool {
    p[0] >= 0 && p[1] >= 0 && p[0] < w as i32 && p[1] < h as i32
}
fn valid_pose(p: Placement) -> bool {
    p.pivot.iter().all(|v| v.unsigned_abs() <= 32768) && (-180..=180).contains(&p.angle)
}
impl Bone {
    pub fn source<'a>(&'a self, k: &'a Key) -> &'a Stamp {
        k.correction
            .as_ref()
            .or_else(|| k.variant.as_ref().and_then(|n| self.shapes.get(n)))
            .unwrap_or(&self.rest)
    }
    pub fn end(&self, p: Placement) -> [f32; 2] {
        let [x, y] = self.rest.reference.pivot;
        let (s, c) = (p.angle as f32).to_radians().sin_cos();
        let dx = (self.tip[0] - x) as f32;
        let dy = (self.tip[1] - y) as f32;
        [
            p.pivot[0] as f32 + dx * c - dy * s,
            p.pivot[1] as f32 + dx * s + dy * c,
        ]
    }
}
fn render(bone: &Bone, key: &Key, w: u32, h: u32) -> Cel {
    let stamp = bone.source(key);
    let target = key.placement;
    let radius = if bone.parent.is_some() {
        f64::from(bone.radius)
    } else {
        0.
    };
    let driver = f64::from(key.parent_angle - stamp.parent_angle);
    if stamp.reference == target && (radius == 0. || driver == 0.) {
        return stamp.pixels.clone();
    }
    let mut image = Cel::blank(w, h);
    let out = image.write();
    let src = &stamp.pixels.0;
    let limb = f64::from(target.angle - stamp.reference.angle);
    let rigid = limb.to_radians().sin_cos();
    let joint_delta = (limb - driver + 180.).rem_euclid(360.) - 180.;
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let dx = f64::from(x - target.pivot[0]);
            let dy = f64::from(y - target.pivot[1]);
            let (sin, cos) = if radius > 0. && dx * dx + dy * dy < radius * radius {
                let t = dx.hypot(dy) / radius;
                let weight = t * t * (3. - 2. * t);
                (driver + joint_delta * weight).to_radians().sin_cos()
            } else {
                rigid
            };
            let sx = (f64::from(stamp.reference.pivot[0]) + cos * dx + sin * dy).round() as i32;
            let sy = (f64::from(stamp.reference.pivot[1]) - sin * dx + cos * dy).round() as i32;
            if inside([sx, sy], w, h) {
                let a = ((sy * w as i32 + sx) * 4) as usize;
                let b = ((y * w as i32 + x) * 4) as usize;
                out[b..b + 4].copy_from_slice(&src[a..a + 4]);
            }
        }
    }
    image
}
fn layers(c: &Character, plane: &Plane, layer: usize) -> Vec<(String, Cel)> {
    c.bones
        .iter()
        .filter(|b| b.layer == layer)
        .filter_map(|b| {
            plane
                .keys
                .get(&b.name)
                .map(|k| (b.name.clone(), render(b, k, c.width, c.height)))
        })
        .collect()
}
fn bake(c: &Character, plane: &Plane, layer: usize) -> Cel {
    let mut result = plane.background.clone();
    for (_, image) in layers(c, plane, layer) {
        for (out, src) in result
            .write()
            .chunks_exact_mut(4)
            .zip(image.0.chunks_exact(4))
        {
            if src[3] != 0 {
                crate::effects::over(
                    out,
                    [src[0], src[1], src[2]],
                    src[3],
                    crate::effects::Blend::Normal,
                );
            }
        }
    }
    result
}
fn store_plane(c: &mut Character, s: Selection, p: Plane) -> Result<()> {
    let image = bake(c, &p, s.layer);
    let frame = c.frame_mut(s)?;
    frame.cels[s.layer] = image;
    frame.rigs.insert(s.layer, p);
    Ok(())
}
pub fn key<'a>(frame: &'a Frame, layer: usize, bone: &str) -> Option<&'a Key> {
    frame.rigs.get(&layer)?.keys.get(bone)
}
pub fn find<'a>(c: &'a Character, layer: usize, label: &str) -> Result<&'a Bone> {
    c.bones
        .iter()
        .find(|b| b.layer == layer && b.name == label)
        .ok_or_else(|| "Elegí un hueso de la capa activa.".into())
}
pub fn target(c: &Character, s: Selection, bone: Option<&str>) -> Result<Cel> {
    let frame = c.frame(s).ok_or("El cuadro no existe.")?;
    if let Some(label) = bone {
        let b = find(c, s.layer, label)?;
        let k = key(frame, s.layer, label)
            .ok_or("Aplicá el hueso en este cuadro antes de retocarlo.")?;
        Ok(render(b, k, c.width, c.height))
    } else {
        Ok(frame.cels[s.layer].clone())
    }
}
pub enum Capture<'a> {
    Exact(&'a Area),
    Envelope(u8),
}
pub fn envelope(w: u32, h: u32, pivot: [i32; 2], tip: [i32; 2], reach: u8) -> Result<Area> {
    if !(1..=32).contains(&reach) {
        return Err("El alcance del hueso admite de 1 a 32 px.".into());
    }
    Ok(Area::from_fn(w, h, |x, y| {
        crate::skeleton::segment_distance([x as i32, y as i32], pivot, tip) <= f64::from(reach)
    }))
}
pub fn bind(
    c: &mut Character,
    s: Selection,
    label: &str,
    capture: Capture<'_>,
    pivot: [i32; 2],
    tip: [i32; 2],
    link: Link,
) -> Result<()> {
    if link.radius > 32 {
        return Err("La influencia admite de 0 a 32 px.".into());
    }
    let mut pivot = pivot;
    let mut parent_angle = 0;
    let mut parent_segment = None;
    if let Some(n) = link.parent.as_deref() {
        let b = crate::skeleton::bone(c, n)?.clone();
        let at = Selection {
            layer: b.layer,
            ..s
        };
        let p = crate::skeleton::current(c.frame(s).unwrap(), &b);
        if key(c.frame(s).unwrap(), b.layer, n).is_none() {
            pose(c, at, n, p, None)?;
        }
        parent_angle = p.angle;
        pivot = crate::skeleton::joint(&b, p);
        parent_segment = Some((p.pivot, pivot));
    }
    let generated;
    let (area, reach) = match capture {
        Capture::Exact(a) => (a, None),
        Capture::Envelope(r) => {
            generated = envelope(c.width, c.height, pivot, tip, r)?;
            (&generated, Some(r))
        }
    };
    let label = unique(label, c.bones.iter().map(|b| b.name.as_str()))?;
    if c.bones.len() >= 64
        || !area.valid(c.width, c.height)
        || !inside(pivot, c.width, c.height)
        || !inside(tip, c.width, c.height)
        || pivot == tip
    {
        return Err("El hueso necesita una selección y dos puntos distintos dentro del lienzo (hasta 64 huesos).".into());
    }
    let f = c.frame(s).unwrap();
    let mut plane = f.rigs.get(&s.layer).cloned().unwrap_or_else(|| Plane {
        background: f.cels[s.layer].clone(),
        keys: Default::default(),
    });
    let existing = layers(c, &plane, s.layer);
    let mut image = Cel::blank(c.width, c.height);
    let parent_pixels = link
        .parent
        .as_ref()
        .and_then(|n| existing.iter().find(|(label, _)| label == n))
        .map(|(_, im)| im.clone());
    let mut remainder = parent_pixels.clone();
    let mut claimed: Option<Cel> = None;
    let bytes = image.write();
    let backing = plane.background.write();
    let mut found = false;
    for (idx, src) in backing.chunks_exact_mut(4).enumerate() {
        let i = idx * 4;
        let x = idx as u32 % c.width;
        let y = idx as u32 / c.width;
        if !area.has(x, y) {
            continue;
        }
        if let (Some((pa, pb)), Some(parent), Some(left)) =
            (parent_segment, parent_pixels.as_ref(), remainder.as_mut())
            && parent.0[i + 3] != 0
            && existing
                .iter()
                .rev()
                .find(|(_, v)| v.0[i + 3] != 0)
                .is_some_and(|(id, _)| Some(id) == link.parent.as_ref())
        {
            let pixel = [x as i32, y as i32];
            if crate::skeleton::segment_distance(pixel, pivot, tip)
                < crate::skeleton::segment_distance(pixel, pa, pb)
            {
                bytes[i..i + 4].copy_from_slice(&parent.0[i..i + 4]);
                left.write()[i..i + 4].fill(0);
                claimed
                    .get_or_insert_with(|| Cel::blank(c.width, c.height))
                    .write()[i..i + 4]
                    .copy_from_slice(&parent.0[i..i + 4]);
                found = true;
            }
        } else if src[3] != 0 && !existing.iter().any(|(_, v)| v.0[i + 3] != 0) {
            bytes[i..i + 4].copy_from_slice(src);
            src.fill(0);
            found = true;
        }
    }
    if !found {
        return Err("La selección debe contener píxeles pintados libres en esta capa.".into());
    }
    if let (Some(n), Some(original), Some(left)) = (&link.parent, parent_pixels, remainder)
        && original != left
    {
        let k = plane.keys.get_mut(n).unwrap();
        k.correction = Some(Stamp {
            parent_angle: k.parent_angle,
            reference: k.placement,
            pixels: left,
        });
    }
    let placement = Placement { pivot, angle: 0 };
    c.bones.push(Bone {
        name: label.clone(),
        layer: s.layer,
        parent: link.parent,
        radius: link.radius,
        reach,
        claimed,
        tip,
        envelope: None,
        rest: Stamp {
            parent_angle,
            reference: placement,
            pixels: image,
        },
        shapes: Default::default(),
    });
    plane.keys.insert(
        label,
        Key {
            parent_angle,
            placement,
            variant: None,
            correction: None,
        },
    );
    store_plane(c, s, plane)
}
pub fn pose(
    c: &mut Character,
    s: Selection,
    label: &str,
    target: Placement,
    variant: Option<&str>,
) -> Result<()> {
    let b = find(c, s.layer, label)?;
    if !valid_pose(target) || (b.parent.is_none() && !inside(target.pivot, c.width, c.height)) {
        return Err(
            "El pivote raíz debe quedar dentro del lienzo y el giro entre −180 y 180°.".into(),
        );
    }
    let plan = crate::skeleton::forward(c, s, label, target, &BTreeMap::new())?;
    apply_plan(c, s, plan, label, variant)
}
pub fn inverse(
    c: &mut Character,
    s: Selection,
    label: &str,
    goal: crate::skeleton::Goal,
    variant: Option<&str>,
) -> Result<()> {
    find(c, s.layer, label)?;
    let plan = crate::skeleton::inverse(c, s, label, goal)?;
    apply_plan(c, s, plan, label, variant)
}
fn apply_plan(
    c: &mut Character,
    s: Selection,
    plan: Vec<crate::skeleton::Change>,
    active: &str,
    variant: Option<&str>,
) -> Result<()> {
    let frame = c.frame(s).unwrap();
    let mut planes = BTreeMap::<usize, Plane>::new();
    for change in plan {
        let b = crate::skeleton::bone(c, &change.name)?;
        let plane = planes.entry(change.layer).or_insert_with(|| {
            frame
                .rigs
                .get(&change.layer)
                .cloned()
                .unwrap_or_else(|| Plane {
                    background: frame.cels[change.layer].clone(),
                    keys: BTreeMap::new(),
                })
        });
        if !plane.keys.contains_key(&change.name) {
            let rest = &b.rest.pixels.0;
            if rest
                .chunks_exact(4)
                .zip(plane.background.0.chunks_exact(4))
                .all(|(a, b)| a[3] == 0 || a == b)
            {
                for (a, b) in rest
                    .chunks_exact(4)
                    .zip(plane.background.write().chunks_exact_mut(4))
                {
                    if a[3] != 0 {
                        b.fill(0);
                    }
                }
            }
        }
        let k = plane.keys.entry(change.name.clone()).or_insert(Key {
            placement: change.pose,
            parent_angle: change.parent_angle,
            variant: None,
            correction: None,
        });
        k.placement = change.pose;
        k.parent_angle = change.parent_angle;
        if change.name == active
            && let Some(n) = variant
        {
            if !n.is_empty() && !b.shapes.contains_key(n) {
                return Err("No existe esa postura guardada.".into());
            }
            k.variant = (!n.is_empty()).then(|| n.to_owned());
            k.correction = None;
        }
    }
    // A newly attached child may have borrowed pixels from the parent's original image.
    // When an older frame first uses that child, transfer the same matching pixels once.
    for child in c
        .bones
        .iter()
        .filter(|b| b.claimed.is_some() && key(frame, b.layer, &b.name).is_none())
    {
        let Some(plane) = planes.get_mut(&child.layer) else {
            continue;
        };
        if !plane.keys.contains_key(&child.name) {
            continue;
        }
        let Some(parent) = crate::skeleton::parent(c, child) else {
            continue;
        };
        let Some(new_parent) = plane.keys.get_mut(&parent.name) else {
            continue;
        };
        let mut previous = new_parent.clone();
        previous.placement = crate::skeleton::world(c, frame, parent);
        previous.parent_angle = crate::skeleton::parent(c, parent)
            .map_or(0, |p| crate::skeleton::world(c, frame, p).angle);
        let mut parent_pixels = render(parent, &previous, c.width, c.height);
        let mut borrowed = child.clone();
        borrowed.rest.pixels = child.claimed.as_ref().unwrap().clone();
        let at = Key {
            placement: crate::skeleton::world(c, frame, child),
            parent_angle: previous.placement.angle,
            variant: None,
            correction: None,
        };
        let overlap = render(&borrowed, &at, c.width, c.height);
        let mut changed = false;
        for (px, claim) in parent_pixels
            .write()
            .chunks_exact_mut(4)
            .zip(overlap.0.chunks_exact(4))
        {
            if claim[3] != 0 && px == claim {
                px.fill(0);
                changed = true;
            }
        }
        if changed {
            new_parent.correction = Some(Stamp {
                reference: previous.placement,
                parent_angle: previous.parent_angle,
                pixels: parent_pixels,
            });
        }
    }
    for (layer, plane) in planes {
        store_plane(c, Selection { layer, ..s }, plane)?;
    }
    Ok(())
}
pub fn link(c: &mut Character, s: Selection, label: &str, link: Link) -> Result<()> {
    let old = find(c, s.layer, label)?.clone();
    if link.radius > 32 {
        return Err("La influencia admite de 0 a 32 px.".into());
    }
    if let Some(n) = &link.parent
        && crate::skeleton::chain(c, n)?
            .iter()
            .any(|b| b.name == label)
    {
        return Err("Un hueso no puede unirse a sí mismo ni a un descendiente.".into());
    }
    if old.parent == link.parent && old.radius == link.radius {
        return Ok(());
    }
    let mut frames = vec![Selection {
        clip: None,
        frame: 0,
        ..s
    }];
    for (i, clip) in c.clips.iter().enumerate() {
        frames.extend((0..clip.frames.len()).map(|frame| Selection {
            clip: Some(i),
            frame,
            ..s
        }));
    }
    if old.parent != link.parent
        && let Some(parent) = &link.parent
    {
        let end = crate::skeleton::bone(c, parent)?.tip;
        structure::set_reference_joint(c, label.to_owned(), Joint::Head, end)?;
    }
    let old = find(c, s.layer, label)?.clone();
    let i = c.bones.iter().position(|b| b.name == label).unwrap();
    if old.parent != link.parent {
        c.bones[i].claimed = None;
    }
    c.bones[i].parent = link.parent.clone();
    c.bones[i].radius = link.radius;
    for at in frames {
        let frame = c.frame(at).unwrap();
        if let Some(k) = key(frame, at.layer, label).cloned() {
            let parent_angle = link
                .parent
                .as_deref()
                .and_then(|n| crate::skeleton::bone(c, n).ok())
                .map_or(0, |b| crate::skeleton::current(frame, b).angle);
            if old.parent != link.parent {
                let stamp = Stamp {
                    reference: k.placement,
                    parent_angle,
                    pixels: render(&old, &k, c.width, c.height),
                };
                c.frame_mut(at)?
                    .rigs
                    .get_mut(&at.layer)
                    .unwrap()
                    .keys
                    .get_mut(label)
                    .unwrap()
                    .correction = Some(stamp);
            }
            let plan = crate::skeleton::forward(c, at, label, k.placement, &BTreeMap::new())?;
            apply_plan(c, at, plan, label, None)?;
        }
    }
    Ok(())
}
pub fn capture_more(
    c: &mut Character,
    s: Selection,
    label: &str,
    capture: Capture<'_>,
) -> Result<()> {
    let b = find(c, s.layer, label)?.clone();
    let f = c.frame(s).unwrap();
    let mut plane = f
        .rigs
        .get(&s.layer)
        .cloned()
        .ok_or("Aplicá el hueso en este cuadro.")?;
    let previous = plane
        .keys
        .get(label)
        .cloned()
        .ok_or("Aplicá el hueso en este cuadro.")?;
    let region;
    let (mask, reach) = match capture {
        Capture::Exact(a) => (a, None),
        Capture::Envelope(r) => {
            region = envelope(
                c.width,
                c.height,
                previous.placement.pivot,
                crate::skeleton::joint(&b, previous.placement),
                r,
            )?;
            (&region, Some(r))
        }
    };
    if !mask.valid(c.width, c.height) {
        return Err("Máscara fuera del lienzo.".into());
    }
    let owned = layers(c, &plane, s.layer);
    let mut shape = render(&b, &previous, c.width, c.height);
    let mut changed = false;
    for (i, px) in plane.background.write().chunks_exact_mut(4).enumerate() {
        if px[3] > 0
            && mask.has(i as u32 % c.width, i as u32 / c.width)
            && !owned.iter().any(|(_, v)| v.0[i * 4 + 3] != 0)
        {
            shape.write()[i * 4..i * 4 + 4].copy_from_slice(px);
            px.fill(0);
            changed = true;
        }
    }
    if changed {
        plane.keys.get_mut(label).unwrap().correction = Some(Stamp {
            reference: previous.placement,
            parent_angle: previous.parent_angle,
            pixels: shape,
        });
    }
    c.bones.iter_mut().find(|b| b.name == label).unwrap().reach = reach;
    store_plane(c, s, plane)
}
pub fn save_shape(c: &mut Character, s: Selection, label: &str, preset: &str) -> Result<()> {
    let bone = find(c, s.layer, label)?;
    let preset = unique(preset, bone.shapes.keys().map(String::as_str))?;
    if bone.shapes.len() >= 32 {
        return Err("El hueso admite hasta 32 posturas guardadas.".into());
    }
    let frame = c.frame(s).unwrap();
    let k = key(frame, s.layer, label).ok_or("Aplicá el hueso en este cuadro.")?;
    let stamp = Stamp {
        parent_angle: k.parent_angle,
        reference: k.placement,
        pixels: render(bone, k, c.width, c.height),
    };
    c.bones
        .iter_mut()
        .find(|b| b.name == label)
        .unwrap()
        .shapes
        .insert(preset, stamp);
    Ok(())
}
/// Routes raster edits back to their owning pose. Explicit group edits also own newly painted pixels.
pub fn finish_pixels(
    c: &mut Character,
    s: Selection,
    bone: Option<&str>,
    before: &Cel,
    after: Cel,
) -> Result<()> {
    let Some(mut plane) = c.frame(s).unwrap().rigs.get(&s.layer).cloned() else {
        c.frame_mut(s)?.cels[s.layer] = after;
        return Ok(());
    };
    if let Some(label) = bone {
        let k = plane
            .keys
            .get_mut(label)
            .ok_or("El hueso no tiene una pose en este cuadro.")?;
        if before != &after {
            k.correction = Some(Stamp {
                parent_angle: k.parent_angle,
                reference: k.placement,
                pixels: after,
            });
        }
    } else {
        let mut images = layers(c, &plane, s.layer);
        let mut dirty = vec![false; images.len()];
        for (idx, (old, new)) in before
            .0
            .chunks_exact(4)
            .zip(after.0.chunks_exact(4))
            .enumerate()
        {
            if old == new {
                continue;
            }
            let i = idx * 4;
            if let Some(top) = images.iter().rposition(|(_, cel)| cel.0[i + 3] != 0) {
                if new[3] < 255 {
                    plane.background.write()[i..i + 4].fill(0);
                    for j in 0..top {
                        if images[j].1.0[i + 3] != 0 {
                            images[j].1.write()[i..i + 4].fill(0);
                            dirty[j] = true;
                        }
                    }
                }
                images[top].1.write()[i..i + 4].copy_from_slice(new);
                dirty[top] = true;
            } else {
                plane.background.write()[i..i + 4].copy_from_slice(new);
            }
        }
        for ((label, image), changed) in images.into_iter().zip(dirty) {
            if changed {
                let k = plane.keys.get_mut(&label).unwrap();
                k.correction = Some(Stamp {
                    parent_angle: k.parent_angle,
                    reference: k.placement,
                    pixels: image,
                });
            }
        }
    }
    store_plane(c, s, plane)
}
pub fn remap(c: &mut Character, mut map: impl FnMut(usize) -> Option<usize> + Copy) {
    c.bones.retain_mut(|b| {
        if let Some(n) = map(b.layer) {
            b.layer = n;
            true
        } else {
            false
        }
    });
    for f in c.all_frames_mut() {
        f.rigs = std::mem::take(&mut f.rigs)
            .into_iter()
            .filter_map(|(i, p)| map(i).map(|n| (n, p)))
            .collect();
    }
}
pub fn duplicate(c: &mut Character, layer: usize) {
    let mut names = Vec::new();
    for mut b in c.bones.clone().into_iter().filter(|b| b.layer == layer) {
        let original = b.name.clone();
        let prefix: String = original.chars().take(52).collect();
        let mut n = 2;
        loop {
            b.name = format!("{prefix} ({n})");
            if !c.bones.iter().any(|o| o.name.eq_ignore_ascii_case(&b.name)) {
                break;
            }
            n += 1;
        }
        b.layer = layer + 1;
        names.push((original, b.name.clone()));
        c.bones.push(b);
    }
    for b in c.bones.iter_mut().filter(|b| b.layer == layer + 1) {
        if let Some(parent) = &b.parent
            && let Some((_, new)) = names.iter().find(|(old, _)| old == parent)
        {
            b.parent = Some(new.clone());
        }
    }
    for f in c.all_frames_mut() {
        if let Some(mut p) = f.rigs.get(&layer).cloned() {
            p.keys = names
                .iter()
                .filter_map(|(old, new)| p.keys.get(old).cloned().map(|k| (new.clone(), k)))
                .collect();
            f.rigs.insert(layer + 1, p);
        }
    }
}
pub fn validate(c: &Character) -> Result<usize> {
    let size = (c.width * c.height * 4) as usize;
    let mut bytes = 0usize;
    let stamp_ok = |s: &Stamp| {
        s.pixels.0.len() == size
            && valid_pose(s.reference)
            && (-180..=180).contains(&s.parent_angle)
    };
    let mut names = std::collections::HashSet::new();
    for b in &c.bones {
        crate::skeleton::chain(c, &b.name)?;
        if b.envelope.is_some_and(|e| !e.valid())
            || b.reach.is_some_and(|r| !(1..=32).contains(&r))
            || b.claimed.as_ref().is_some_and(|cel| cel.0.len() != size)
            || b.radius > 32
            || c.bones.len() > 64
            || b.layer >= c.layers.len()
            || !names.insert(name(&b.name)?.to_lowercase())
            || !inside(b.tip, c.width, c.height)
            || b.rest.reference.angle != 0
            || b.tip == b.rest.reference.pivot
            || !stamp_ok(&b.rest)
            || b.shapes.len() > 32
        {
            return Err("Datos de hueso inválidos.".into());
        }
        for (n, st) in &b.shapes {
            name(n)?;
            if !stamp_ok(st) {
                return Err("Postura guardada inválida.".into());
            }
        }
        bytes += size * (1 + b.shapes.len() + usize::from(b.claimed.is_some()));
    }
    for f in std::iter::once(&c.base).chain(c.clips.iter().flat_map(|a| &a.frames)) {
        for (&layer, plane) in &f.rigs {
            if layer >= c.layers.len() || plane.background.0.len() != size || plane.keys.is_empty()
            {
                return Err("Grupo de cuadro inválido.".into());
            }
            bytes += size;
            for (label, k) in &plane.keys {
                let b = find(c, layer, label)?;
                if !valid_pose(k.placement)
                    || !(-180..=180).contains(&k.parent_angle)
                    || k.variant
                        .as_ref()
                        .is_some_and(|n| !b.shapes.contains_key(n))
                    || k.correction.as_ref().is_some_and(|v| !stamp_ok(v))
                {
                    return Err("Pose de cuadro inválida.".into());
                }
                if k.correction.is_some() {
                    bytes += size;
                }
            }
        }
    }
    Ok(bytes)
}
#[cfg(test)]
mod influence_tests {
    use super::*;
    #[test]
    fn joint_weights_follow_the_parent_near_the_pivot_and_the_child_at_the_tip() {
        let mut pixels = Cel::blank(20, 20);
        for y in 8..=14 {
            pixels.write()[(y * 20 + 8) * 4..(y * 20 + 8) * 4 + 4]
                .copy_from_slice(&[220, 120, 34, 255]);
        }
        let rest = Placement {
            pivot: [8, 8],
            angle: 0,
        };
        let mut b = Bone {
            name: "Pie".into(),
            envelope: None,
            layer: 0,
            parent: Some("Pierna".into()),
            radius: 6,
            reach: None,
            claimed: None,
            tip: [8, 14],
            rest: Stamp {
                reference: rest,
                parent_angle: 0,
                pixels,
            },
            shapes: Default::default(),
        };
        let k = Key {
            placement: Placement { angle: 90, ..rest },
            parent_angle: 0,
            variant: None,
            correction: None,
        };
        let weighted = render(&b, &k, 20, 20);
        b.radius = 0;
        let rigid = render(&b, &k, 20, 20);
        let alpha = |im: &Cel, x: usize, y: usize| im.0[(y * 20 + x) * 4 + 3];
        assert_eq!(alpha(&weighted, 8, 9), 255);
        assert_eq!(alpha(&rigid, 8, 9), 0);
        assert_eq!(alpha(&weighted, 2, 8), 255);
        assert_eq!(alpha(&rigid, 2, 8), 255);
    }
}
