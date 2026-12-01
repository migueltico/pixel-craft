use super::*;

fn partition(
    pixels: &Cel,
    width: u32,
    height: u32,
    pivot: [i32; 2],
    end: [f32; 2],
    at: f32,
) -> (Cel, Cel) {
    let start = pivot.map(|v| v as f32);
    let axis = [end[0] - start[0], end[1] - start[1]];
    let cut = at * (axis[0] * axis[0] + axis[1] * axis[1]);
    let mut proximal = pixels.clone();
    let mut distal = Cel::blank(width, height);
    let left = proximal.write();
    let right = distal.write();
    for (i, px) in pixels.0.chunks_exact(4).enumerate() {
        if px[3] == 0 {
            continue;
        }
        let x = (i as u32 % width) as f32 - start[0];
        let y = (i as u32 / width) as f32 - start[1];
        if x * axis[0] + y * axis[1] >= cut {
            right[4 * i..4 * i + 4].copy_from_slice(px);
            left[4 * i..4 * i + 4].fill(0);
        }
    }
    (proximal, distal)
}
fn split_stamp(
    old: &Bone,
    proximal: &Bone,
    stamp: &Stamp,
    w: u32,
    h: u32,
    at: f32,
) -> (Stamp, Stamp) {
    let pose = stamp.reference;
    let (left, right) = partition(&stamp.pixels, w, h, pose.pivot, old.end(pose), at);
    (
        Stamp {
            pixels: left,
            ..stamp.clone()
        },
        Stamp {
            pixels: right,
            reference: Placement {
                pivot: crate::skeleton::joint(proximal, pose),
                ..pose
            },
            parent_angle: pose.angle,
        },
    )
}
/// Align descendants after rounding the new joint to the pixel grid. Rebasing the
/// stamp keeps a previously corrected drawing intact when a pivot shifts one pixel.
fn reconnect(frame: &mut Frame, tail: &Bone, descendants: &[Bone], w: u32, h: u32) {
    let Some(distal) = key(frame, tail.layer, &tail.name) else {
        return;
    };
    let mut endpoints = BTreeMap::from([(
        tail.name.as_str(),
        crate::skeleton::joint(tail, distal.placement),
    )]);
    for bone in descendants {
        let Some(pivot) = bone
            .parent
            .as_deref()
            .and_then(|p| endpoints.get(p))
            .copied()
        else {
            continue;
        };
        let Some(k) = frame
            .rigs
            .get_mut(&bone.layer)
            .and_then(|plane| plane.keys.get_mut(&bone.name))
        else {
            continue;
        };
        if k.placement.pivot != pivot {
            let pixels = render(bone, k, w, h);
            k.placement.pivot = pivot;
            k.correction = Some(Stamp {
                reference: k.placement,
                parent_angle: k.parent_angle,
                pixels,
            });
        }
        endpoints.insert(&bone.name, crate::skeleton::joint(bone, k.placement));
    }
}
pub fn split_bone(
    c: &mut Character,
    s: Selection,
    label: &str,
    child: &str,
    at: f32,
) -> Result<()> {
    let child = unique(child, c.bones.iter().map(|b| b.name.as_str()))?;
    if c.bones.len() >= 64 {
        return Err("Un sprite admite hasta 64 huesos.".into());
    }
    if !(at > 0. && at < 1.) {
        return Err("Elegí un punto interior del hueso.".into());
    }
    let original = find(c, s.layer, label)?.clone();
    let pivot = original.rest.reference.pivot;
    let mid = std::array::from_fn(|i| {
        (pivot[i] as f32 + at * (original.tip[i] - pivot[i]) as f32).round() as i32
    });
    if mid == pivot || mid == original.tip {
        return Err(
            "En ese punto no queda un píxel de separación entre las articulaciones.".into(),
        );
    }
    let (w, h) = (c.width, c.height);
    let mut first = original.clone();
    first.tip = mid;
    first.envelope = original.envelope.map(|e| e.split(at).0);
    let (rest_left, rest_right) = split_stamp(&original, &first, &original.rest, w, h, at);
    first.rest = rest_left;
    let mut tail = Bone {
        name: child.clone(),
        layer: s.layer,
        parent: Some(label.to_owned()),
        radius: default_radius(),
        reach: original.reach,
        envelope: original.envelope.map(|e| e.split(at).1),
        claimed: None,
        tip: original.tip,
        rest: rest_right,
        shapes: Default::default(),
    };
    for (n, shape) in &original.shapes {
        let (a, b) = split_stamp(&original, &first, shape, w, h, at);
        first.shapes.insert(n.clone(), a);
        tail.shapes.insert(n.clone(), b);
    }
    let mut descendants = Vec::new();
    let mut pending = vec![label.to_owned()];
    while let Some(parent) = pending.pop() {
        for b in c
            .bones
            .iter()
            .filter(|b| b.parent.as_deref() == Some(&parent))
        {
            pending.push(b.name.clone());
            let mut descendant = b.clone();
            if parent == label {
                descendant.parent = Some(child.clone());
            }
            descendants.push(descendant);
        }
    }
    // Split the actual posed image. A corrected frame remains byte-for-byte identical, even
    // when its old joint was feathered or its extra pixels were painted at a different angle.
    for frame in c.all_frames_mut() {
        let Some(plane) = frame.rigs.get_mut(&s.layer) else {
            continue;
        };
        let Some(old) = plane.keys.get(label).cloned() else {
            continue;
        };
        let posed = Stamp {
            reference: old.placement,
            parent_angle: old.parent_angle,
            pixels: render(&original, &old, w, h),
        };
        let (a, b) = split_stamp(&original, &first, &posed, w, h, at);
        let mut left_key = Key {
            correction: None,
            ..old.clone()
        };
        if render(&first, &left_key, w, h) != a.pixels {
            left_key.correction = Some(a);
        }
        let mut right_key = Key {
            placement: b.reference,
            parent_angle: old.placement.angle,
            variant: old.variant.clone(),
            correction: None,
        };
        if render(&tail, &right_key, w, h) != b.pixels {
            right_key.correction = Some(b);
        }
        plane.keys.insert(label.to_owned(), left_key);
        plane.keys.insert(child.clone(), right_key);
        reconnect(frame, &tail, &descendants, w, h);
    }
    let idx = c.bones.iter().position(|b| b.name == label).unwrap();
    for b in &mut c.bones {
        if b.parent.as_deref() == Some(label) {
            b.parent = Some(child.clone());
        }
    }
    c.bones[idx] = first;
    c.bones.insert(idx + 1, tail);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subdivision_preserves_drawings_timings_corrected_presets_and_shared_joints() {
        let (mut p, s) = crate::example::articulated().unwrap();
        let c = &mut p.characters[0];
        let posed = Selection { frame: 1, ..s };
        save_shape(c, posed, "Pierna", "Flexión").unwrap();
        let original = c.clone();
        split_bone(c, s, "Pierna", "Tobillo", 0.5).unwrap();
        let chain = crate::skeleton::chain(c, "Pie").unwrap();
        assert_eq!(
            chain.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(),
            ["Muslo", "Pierna", "Tobillo", "Pie"]
        );
        let proximal = find(c, 0, "Pierna").unwrap();
        let distal = find(c, 0, "Tobillo").unwrap();
        let saved = &original
            .bones
            .iter()
            .find(|b| b.name == "Pierna")
            .unwrap()
            .shapes["Flexión"]
            .pixels;
        for (i, pixel) in saved.0.chunks_exact(4).enumerate() {
            let left = &proximal.shapes["Flexión"].pixels.0[i * 4..i * 4 + 4];
            let right = &distal.shapes["Flexión"].pixels.0[i * 4..i * 4 + 4];
            assert!(left[3] == 0 || right[3] == 0);
            assert_eq!(if left[3] > 0 { left } else { right }, pixel);
        }
        let frames = |c: &Character| {
            std::iter::once(c.base.clone())
                .chain(c.clips.iter().flat_map(|clip| clip.frames.clone()))
                .collect::<Vec<_>>()
        };
        for (before, after) in frames(&original).iter().zip(frames(c)) {
            assert_eq!(before.duration_ms, after.duration_ms);
            assert_eq!(before.cels, after.cels);
            if let Some(plane) = after.rigs.get(&s.layer) {
                assert_eq!(bake(c, plane, s.layer), after.cels[s.layer]);
                for pair in chain.windows(2) {
                    if let Some(child) = key(&after, pair[1].layer, &pair[1].name) {
                        assert_eq!(
                            child.placement.pivot,
                            crate::skeleton::joint(
                                pair[0],
                                crate::skeleton::current(&after, pair[0])
                            )
                        );
                    }
                }
            }
        }
        let old = c.frame(s).unwrap().cels.clone();
        inverse(
            c,
            s,
            "Pie",
            crate::skeleton::Goal {
                target: [30, 36],
                links: 4,
                bend: crate::skeleton::Bend::Right,
            },
            None,
        )
        .unwrap();
        assert_ne!(c.frame(s).unwrap().cels, old);
        assert_eq!(
            c.frame(posed).unwrap().cels,
            original.frame(posed).unwrap().cels
        );
        assert!(split_bone(c, s, "Pierna", "Pie", 0.5).is_err());
        assert!(split_bone(c, s, "Pierna", "Imposible", 0.).is_err());
        assert!(split_bone(c, s, "Pierna", "Imposible", 0.001).is_err());
        p.validate().unwrap();
    }
}
