use super::*;
use crate::skeleton;
type Point = [i32; 2];

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Chain {
    #[serde(default)]
    pub envelope: Option<Influence>,
    pub names: Vec<String>,
    pub points: Vec<Point>,
    pub parent: Option<String>,
    pub area: Option<Area>,
    #[schemars(range(min = 1, max = 32))]
    pub reach: Option<u8>,
    #[serde(default = "default_radius")]
    pub radius: u8,
}

pub fn owned(c: &Character, s: Selection, label: &str) -> Result<Area> {
    let b = find(c, s.layer, label)?;
    let key = key(c.frame(s).ok_or("Cuadro inválido.")?, s.layer, label);
    let pixels = key.map(|k| render(b, k, c.width, c.height));
    Ok(Area::from_fn(c.width, c.height, |x, y| {
        pixels
            .as_ref()
            .is_some_and(|p| p.0[((y * c.width + x) * 4 + 3) as usize] > 0)
    }))
}
fn blank_key(p: Placement, parent_angle: i16) -> Key {
    Key {
        placement: p,
        parent_angle,
        variant: None,
        correction: None,
    }
}
pub fn create_chain(c: &mut Character, s: Selection, chain: Chain) -> Result<()> {
    if chain.names.is_empty()
        || chain.names.len() + 1 != chain.points.len()
        || c.bones.len() + chain.names.len() > 64
    {
        return Err("Una cadena necesita dos puntos o más, un nombre por tramo y hasta 64 huesos por sprite.".into());
    }
    if chain.envelope.is_some_and(|e| !e.valid())
        || chain.radius > 32
        || chain.points.iter().any(|&p| !inside(p, c.width, c.height))
        || chain.points.windows(2).any(|p| p[0] == p[1])
    {
        return Err("Los puntos consecutivos deben ser distintos y estar en el lienzo.".into());
    }
    let mut names: Vec<String> = Vec::new();
    for n in &chain.names {
        names.push(unique(
            n,
            c.bones
                .iter()
                .map(|b| b.name.as_str())
                .chain(names.iter().map(String::as_str)),
        )?);
    }
    if let Some(parent) = chain.parent.as_deref() {
        let b = skeleton::bone(c, parent)?;
        if b.tip != chain.points[0] {
            return Err("La cadena debe comenzar en la punta del padre.".into());
        }
    }
    let mut parent = chain.parent;
    for (name, ends) in names.iter().zip(chain.points.windows(2)) {
        let rest = Placement {
            pivot: ends[0],
            angle: 0,
        };
        let current_parent = parent.as_deref().and_then(|p| skeleton::bone(c, p).ok());
        let pose = current_parent.map_or(rest, |p| {
            let k = skeleton::world(c, c.frame(s).unwrap(), p);
            Placement {
                pivot: skeleton::joint(p, k),
                angle: k.angle,
            }
        });
        let blank = Cel::blank(c.width, c.height);
        c.bones.push(Bone {
            name: name.clone(),
            layer: s.layer,
            parent: parent.clone(),
            radius: chain.radius,
            reach: chain.envelope.map(Influence::legacy_reach).or(chain.reach),
            envelope: chain.envelope,
            claimed: None,
            tip: ends[1],
            rest: Stamp {
                reference: rest,
                parent_angle: 0,
                pixels: blank,
            },
            shapes: BTreeMap::new(),
        });
        let f = c.frame_mut(s)?;
        let plane = f.rigs.entry(s.layer).or_insert_with(|| Plane {
            background: f.cels[s.layer].clone(),
            keys: BTreeMap::new(),
        });
        plane.keys.insert(name.clone(), blank_key(pose, pose.angle));
        parent = Some(name.clone());
    }
    if chain.area.is_some() || chain.reach.is_some() || chain.envelope.is_some() {
        assign_groups(
            c,
            s,
            &names,
            chain.area.as_ref(),
            chain.reach,
            chain.envelope,
            false,
        )?;
    }
    Ok(())
}
pub fn assign(
    c: &mut Character,
    s: Selection,
    name: &str,
    area: Option<&Area>,
    reach: Option<u8>,
    envelope: Option<Influence>,
) -> Result<()> {
    let b = find(c, s.layer, name)?.clone();
    if area.is_none() && reach.is_none() && envelope.is_none() {
        return Err("Dibujá una selección o elegí el área del hueso.".into());
    }
    if key(c.frame(s).unwrap(), s.layer, name).is_none() {
        let f = c.frame(s).unwrap();
        let pose = skeleton::world(c, f, &b);
        let parent_angle = skeleton::parent(c, &b).map_or(0, |p| skeleton::world(c, f, p).angle);
        let blank = Cel::blank(c.width, c.height);
        let f = c.frame_mut(s)?;
        let plane = f.rigs.entry(s.layer).or_insert_with(|| Plane {
            background: f.cels[s.layer].clone(),
            keys: BTreeMap::new(),
        });
        let mut k = blank_key(pose, parent_angle);
        k.correction = Some(Stamp {
            reference: pose,
            parent_angle,
            pixels: blank,
        });
        plane.keys.insert(name.into(), k);
    }
    assign_groups(c, s, &[name.to_owned()], area, reach, envelope, true)
}

fn assign_groups(
    c: &mut Character,
    s: Selection,
    names: &[String],
    mask: Option<&Area>,
    reach: Option<u8>,
    envelope: Option<Influence>,
    require_paint: bool,
) -> Result<()> {
    let (w, h) = (c.width, c.height);
    if envelope.is_some_and(|e| !e.valid())
        || reach.is_some_and(|x| !(1..=32).contains(&x))
        || mask.is_some_and(|x| !x.valid(w, h))
    {
        return Err("Área de vinculación inválida.".into());
    }
    let f = c.frame(s).unwrap();
    let mut plane = f.rigs[&s.layer].clone();
    let before = f.cels[s.layer].clone();
    let mut images = layers(c, &plane, s.layer);
    let original = images.clone();
    let mut segments = Vec::new();
    for n in names {
        let bone = find(c, s.layer, n)?;
        let slot = images
            .iter()
            .position(|(name, _)| name == n)
            .ok_or("El hueso no está en el cuadro.")?;
        segments.push((slot, skeleton::rest_head(c, bone), bone.tip));
    }
    let profile = envelope.or_else(|| reach.map(Influence::uniform));
    let mut found = false;
    for (i, pixel) in before.0.chunks_exact(4).enumerate() {
        let (x, y) = (i as u32 % w, i as u32 / w);
        let offset = i * 4;
        let pos = [x as i32, y as i32];
        let picked = if pixel[3] > 0 && (profile.is_some() || mask.is_some_and(|m| m.has(x, y))) {
            segments
                .iter()
                .filter(|&&(_, a, b)| profile.is_none_or(|e| e.contains(pos, a, b)))
                .map(|&(slot, a, b)| (slot, skeleton::segment_distance(pos, a, b)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(slot, _)| slot)
        } else {
            None
        };
        if let Some(dest) = picked {
            found = true;
            let source = images.iter().rposition(|(_, im)| im.0[offset + 3] != 0);
            if source == Some(dest) {
                continue;
            }
            let dst = offset..offset + 4;
            // A single visible contributor can change owner without disturbing the backing art.
            if let Some(src) = source {
                let overlap = src > dest
                    && images[dest..src]
                        .iter()
                        .any(|(_, im)| im.0[offset + 3] != 0);
                if overlap {
                    // Consolidate only the contributors crossed by the change of ownership.
                    // Other bones and the background under this piece retain their artwork.
                    let mut color = [0; 4];
                    for (_, im) in &mut images[dest..=src] {
                        let rgba = im.0[dst.clone()].try_into().unwrap();
                        composite_pixel(&mut color, rgba);
                        if rgba[3] > 0 {
                            im.write()[dst.clone()].fill(0);
                        }
                    }
                    images[dest].1.write()[dst.clone()].copy_from_slice(&color);
                    preserve_composite(
                        &mut images,
                        &mut plane.background,
                        offset,
                        dest,
                        pixel.try_into().unwrap(),
                    );
                } else {
                    let rgba: [u8; 4] = images[src].1.0[dst.clone()].try_into().unwrap();
                    images[src].1.write()[dst.clone()].fill(0);
                    images[dest].1.write()[dst].copy_from_slice(&rgba);
                }
            } else {
                images[dest].1.write()[dst.clone()]
                    .copy_from_slice(&plane.background.0[dst.clone()]);
                plane.background.write()[dst].fill(0);
            }
        } else if require_paint {
            let slot = segments[0].0;
            if images[slot].1.0[offset + 3] == 0 {
                continue;
            }
            let rgba: [u8; 4] = images[slot].1.0[offset..offset + 4].try_into().unwrap();
            images[slot].1.write()[offset..offset + 4].fill(0);
            let under = images[..slot]
                .iter()
                .rposition(|(_, im)| im.0[offset + 3] != 0);
            if let Some(lower) = under {
                composite_pixel(&mut images[lower].1.write()[offset..offset + 4], rgba);
                let original_prefix =
                    stack_pixel(&original[..=slot], &f.rigs[&s.layer].background, offset);
                preserve_composite(
                    &mut images,
                    &mut plane.background,
                    offset,
                    lower,
                    original_prefix,
                );
            } else {
                composite_pixel(&mut plane.background.write()[offset..offset + 4], rgba);
            }
        }
    }
    if !found && require_paint {
        return Err("El área elegida no contiene píxeles pintados en esta capa.".into());
    }
    let mut modified = Vec::new();
    for ((name, image), (_, previous)) in images.into_iter().zip(original) {
        if image == previous && !names.contains(&name) {
            continue;
        }
        let b = c.bones.iter_mut().find(|b| b.name == name).unwrap();
        let old = b.clone();
        if names.contains(&name) {
            b.reach = profile.map(Influence::legacy_reach);
            if let Some(e) = profile {
                b.envelope = Some(e);
            }
        }
        let k = plane.keys.get_mut(&name).unwrap();
        let stamp = Stamp {
            reference: k.placement,
            parent_angle: k.parent_angle,
            pixels: image.clone(),
        };
        let at_rest = Key {
            placement: b.rest.reference,
            parent_angle: b.rest.parent_angle,
            variant: None,
            correction: Some(stamp.clone()),
        };
        b.rest.pixels = render(b, &at_rest, w, h);
        b.claimed = None;
        k.variant = None;
        k.correction = None;
        if render(b, k, w, h) != image {
            k.correction = Some(stamp);
        }
        if old.rest.pixels != b.rest.pixels {
            modified.push((old, b.clone()));
        }
    }
    // Existing keys keep their own image when a shared reference group is replaced.
    for f in c.all_frames_mut() {
        if let Some(plane) = f.rigs.get_mut(&s.layer) {
            for (old, new) in &modified {
                if let Some(k) = plane.keys.get_mut(&old.name)
                    && k.correction.is_none()
                    && k.variant.is_none()
                {
                    let image = render(old, k, w, h);
                    if image != render(new, k, w, h) {
                        k.correction = Some(Stamp {
                            reference: k.placement,
                            parent_angle: k.parent_angle,
                            pixels: image,
                        });
                    }
                }
            }
        }
    }
    store_plane(c, s, plane)
}

fn composite_pixel(dst: &mut [u8], src: [u8; 4]) {
    if src[3] != 0 {
        crate::effects::over(
            dst,
            [src[0], src[1], src[2]],
            src[3],
            crate::effects::Blend::Normal,
        );
    }
}

fn stack_pixel(images: &[(String, Cel)], background: &Cel, offset: usize) -> [u8; 4] {
    let r = offset..offset + 4;
    let mut color: [u8; 4] = background.0[r.clone()].try_into().unwrap();
    for (_, im) in images {
        composite_pixel(&mut color, im.0[r.clone()].try_into().unwrap());
    }
    color
}

// Integer alpha blending rounds after every layer. Preserve the visible color exactly
// when regrouping translucent samples would otherwise change it by a rounding step.
fn preserve_composite(
    images: &mut [(String, Cel)],
    background: &mut Cel,
    offset: usize,
    owner: usize,
    expected: [u8; 4],
) {
    let underneath = stack_pixel(&images[..owner], background, offset);
    let r = offset..offset + 4;
    let current: [u8; 4] = images[owner].1.0[r.clone()].try_into().unwrap();
    let mut composed = underneath;
    composite_pixel(&mut composed, current);
    if composed == expected {
        return;
    }
    if let Some(sample) = matching_sample(underneath, expected, current[3]) {
        images[owner].1.write()[r].copy_from_slice(&sample);
        return;
    }
    for (_, im) in &mut images[..owner] {
        if im.0[offset + 3] != 0 {
            im.write()[r.clone()].fill(0);
        }
    }
    background.write()[r.clone()].fill(0);
    images[owner].1.write()[r].copy_from_slice(&expected);
}

// Solve source-over against the existing backdrop before considering a flattened sample.
// The alpha nearest to the unadjusted group keeps translucent edges reusable in later poses.
fn matching_sample(back: [u8; 4], expected: [u8; 4], preferred: u8) -> Option<[u8; 4]> {
    (1..=u8::MAX)
        .filter_map(|alpha| {
            let source = i32::from(alpha) * 255;
            let background = i32::from(back[3]) * (255 - i32::from(alpha));
            let weight = source + background;
            if (weight + 127) / 255 != i32::from(expected[3]) {
                return None;
            }
            let mut sample = [0; 4];
            sample[3] = alpha;
            for i in 0..3 {
                let n = i32::from(expected[i]) * weight - i32::from(back[i]) * background;
                sample[i] = ((n + source / 2) / source).clamp(0, 255) as u8;
            }
            let mut rendered = back;
            composite_pixel(&mut rendered, sample);
            (rendered == expected).then_some(sample)
        })
        .min_by_key(|s| s[3].abs_diff(preferred))
}
