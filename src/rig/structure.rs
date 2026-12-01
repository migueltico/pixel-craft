use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Joint {
    Head,
    Tip,
}

fn rotate_offset(delta: [i32; 2], angle: i16) -> [i32; 2] {
    let (sin, cos) = f64::from(angle).to_radians().sin_cos();
    let [x, y] = delta.map(f64::from);
    [
        (x * cos - y * sin).round() as i32,
        (x * sin + y * cos).round() as i32,
    ]
}
fn shift(origin: [i32; 2], offset: [i32; 2]) -> [i32; 2] {
    [origin[0] + offset[0], origin[1] + offset[1]]
}

/// The head of a connected child is the same editable joint as its parent's tip.
pub fn move_joint(
    c: &mut Character,
    s: Selection,
    label: &str,
    joint: Joint,
    to: [i32; 2],
) -> Result<()> {
    if !inside(to, c.width, c.height) {
        return Err("El punto debe estar dentro del lienzo.".into());
    }
    let selected = find(c, s.layer, label)?;
    let (owner, joint) = match (joint, &selected.parent) {
        (Joint::Head, Some(parent)) => (parent.clone(), Joint::Tip),
        _ => (label.to_owned(), joint),
    };
    set_reference_joint(c, owner, joint, to)
}

pub(super) fn set_reference_joint(
    c: &mut Character,
    owner: String,
    joint: Joint,
    to: [i32; 2],
) -> Result<()> {
    let root = c
        .bones
        .iter()
        .position(|b| b.name == owner)
        .ok_or("Falta el hueso.")?;
    let start = &c.bones[root];
    let from = if joint == Joint::Head {
        start.rest.reference.pivot
    } else {
        start.tip
    };
    if from == to {
        return Ok(());
    }
    let blocked = match joint {
        Joint::Head => to == start.tip,
        Joint::Tip => {
            to == start.rest.reference.pivot
                || c.bones
                    .iter()
                    .any(|b| b.parent.as_deref() == Some(&owner) && b.tip == to)
        }
    };
    if blocked {
        return Err("Dejá al menos un píxel entre dos articulaciones consecutivas.".into());
    }

    let old = c.bones.clone();
    let mut order = vec![root];
    let mut next = 0;
    while next < order.len() {
        let parent = &old[order[next]].name;
        order.extend(
            old.iter()
                .enumerate()
                .filter(|(_, b)| b.parent.as_ref() == Some(parent))
                .map(|(i, _)| i),
        );
        next += 1;
    }
    for &i in &order {
        let b = &mut c.bones[i];
        if i == root && joint == Joint::Tip {
            b.tip = to;
        }
        if (i == root && joint == Joint::Head)
            || (joint == Joint::Tip && b.parent.as_ref() == Some(&owner))
        {
            let previous = b.rest.reference.pivot;
            let delta = [to[0] - previous[0], to[1] - previous[1]];
            b.rest.reference.pivot = to;
            for shape in b.shapes.values_mut() {
                shape.reference.pivot = shift(
                    shape.reference.pivot,
                    rotate_offset(delta, shape.reference.angle),
                );
            }
        }
    }
    let (w, h) = (c.width, c.height);
    let bones = &c.bones;
    for frame in
        std::iter::once(&mut c.base).chain(c.clips.iter_mut().flat_map(|clip| &mut clip.frames))
    {
        let mut joints: BTreeMap<String, ([i32; 2], i16)> = BTreeMap::new();
        for &i in &order {
            let b = &bones[i];
            let before = &old[i];
            let current = key(frame, b.layer, &b.name).cloned();
            let mut placement = current.as_ref().map_or(b.rest.reference, |k| k.placement);
            if let Some(&(pivot, angle)) = b.parent.as_ref().and_then(|p| joints.get(p)) {
                placement.pivot = pivot;
                if current.is_none() {
                    placement.angle = (angle - b.rest.parent_angle + 180_i16).rem_euclid(360) - 180;
                }
            } else if i == root && joint == Joint::Head && current.is_some() {
                let delta = [to[0] - from[0], to[1] - from[1]];
                placement.pivot = shift(placement.pivot, rotate_offset(delta, placement.angle));
            }
            joints.insert(
                b.name.clone(),
                (crate::skeleton::joint(b, placement), placement.angle),
            );
            let Some(k) = current else {
                continue;
            };
            let changed = placement != k.placement || before.rest.reference != b.rest.reference;
            if changed {
                let pixels = render(before, &k, w, h);
                let mut updated = Key { placement, ..k };
                if render(b, &updated, w, h) != pixels {
                    updated.correction = Some(Stamp {
                        reference: placement,
                        parent_angle: updated.parent_angle,
                        pixels,
                    });
                }
                frame
                    .rigs
                    .get_mut(&b.layer)
                    .unwrap()
                    .keys
                    .insert(b.name.clone(), updated);
            }
        }
    }
    Ok(())
}
pub fn rename_bone(c: &mut Character, s: Selection, label: &str, new: &str) -> Result<()> {
    find(c, s.layer, label)?;
    let value = unique(
        new,
        c.bones
            .iter()
            .filter(|b| b.name != label)
            .map(|b| b.name.as_str()),
    )?;
    if value == label {
        return Ok(());
    }
    for b in &mut c.bones {
        if b.name == label {
            b.name = value.clone();
        }
        if b.parent.as_deref() == Some(label) {
            b.parent = Some(value.clone());
        }
    }
    for frame in c.all_frames_mut() {
        if let Some(plane) = frame.rigs.get_mut(&s.layer)
            && let Some(key) = plane.keys.remove(label)
        {
            plane.keys.insert(value.clone(), key);
        }
    }
    Ok(())
}
