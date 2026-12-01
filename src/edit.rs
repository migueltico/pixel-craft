use crate::pixels::{self, Ink};
use crate::project::*;
use serde::Deserialize;

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// Zero-based target. Omit to continue with the selection returned by the previous operation.
    pub selection: Option<Selection>,
    /// Optional named bone to retouch, including any newly painted pixels.
    #[serde(default)]
    pub bone: Option<String>,
    pub operation: Edit,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Edit {
    SetCanvasDefault {
        width: u32,
        height: u32,
    },
    /// Replace a rectangle on the active layer with raw RGBA8 in row-major order, encoded as base64.
    SetPixels {
        x: u32,
        y: u32,
        #[schemars(range(min = 1, max = 128))]
        width: u32,
        #[schemars(range(min = 1, max = 128))]
        height: u32,
        rgba: String,
    },
    /// Create a connected chain in rest coordinates. Exact pixels are distributed to the nearest segment.
    CreateBoneChain(crate::rig::Chain),
    /// Move a structural joint in rest coordinates while preserving all frame drawings.
    MoveBoneJoint {
        name: String,
        joint: crate::rig::Joint,
        to: [i32; 2],
    },
    /// Replace the named group's pixels with the active selection or capsule.
    SetBoneEnvelope {
        name: String,
        envelope: crate::rig::Influence,
    },
    AssignBone {
        #[serde(default)]
        envelope: Option<crate::rig::Influence>,
        name: String,
        area: Option<crate::selection::Area>,
        reach: Option<u8>,
    },
    RenameBone {
        name: String,
        new: String,
    },
    /// Bind painted pixels from an exact mask, or from the capsule when reach is specified.
    BindBone {
        name: String,
        area: Option<crate::selection::Area>,
        #[schemars(range(min = 1, max = 32))]
        reach: Option<u8>,
        pivot: [i32; 2],
        tip: [i32; 2],
        parent: Option<String>,
        #[serde(default = "crate::rig::default_radius")]
        radius: u8,
    },
    /// Add free pixels to the current frame's bone group without changing the drawing.
    CaptureBone {
        name: String,
        area: Option<crate::selection::Area>,
        #[schemars(range(min = 1, max = 32))]
        reach: Option<u8>,
    },
    /// Split at an interior fraction of a straight segment. The new distal bone inherits its children.
    SplitBone {
        name: String,
        child: String,
        #[schemars(range(min = 0.0, max = 1.0))]
        at: f32,
    },
    LinkBone {
        name: String,
        parent: Option<String>,
        #[serde(default = "crate::rig::default_radius")]
        radius: u8,
    },
    SolveIk {
        name: String,
        goal: crate::skeleton::Goal,
        #[serde(default)]
        new_frame: bool,
        variant: Option<String>,
    },
    PoseBone {
        name: String,
        placement: crate::rig::Placement,
        #[serde(default)]
        new_frame: bool,
        variant: Option<String>,
    },
    SaveBoneShape {
        name: String,
        preset: String,
    },
    Gradient(pixels::Gradient),
    PatternStroke(crate::pattern::Stroke),
    Paint {
        tool: Ink,
        region: Option<crate::selection::Area>,
        #[serde(default)]
        pixel_perfect: bool,
        color: String,
        #[schemars(range(min = 1, max = 8))]
        size: u8,
        #[schemars(length(min = 1, max = 32768))]
        points: Vec<[i32; 2]>,
    },
    Transform {
        flip: bool,
        dx: i32,
        dy: i32,
        region: Option<crate::selection::Area>,
    },
    AddCharacter {
        name: String,
        #[schemars(range(min = 1, max = 128))]
        width: u32,
        #[schemars(range(min = 1, max = 128))]
        height: u32,
    },
    CreateSprite {
        name: String,
        width: u32,
        height: u32,
        folder: Option<u32>,
    },
    SetFolder {
        id: Option<u32>,
        parent: Option<u32>,
        name: String,
    },
    RemoveFolder {
        id: u32,
    },
    MoveSprite {
        folder: Option<u32>,
        before: Option<usize>,
    },
    MoveClip {
        sprite: usize,
        before: Option<usize>,
    },
    SetPaletteGroup {
        original: Option<String>,
        name: String,
    },
    RemovePaletteGroup {
        name: String,
    },
    MovePaletteGroup {
        name: String,
        before: Option<String>,
    },
    MoveSwatch {
        color: String,
        group: Option<String>,
        before: Option<String>,
    },
    RemoveSwatch {
        color: String,
    },
    CopyCharacter {
        name: String,
    },
    RemoveCharacter,
    RenameProject {
        name: String,
    },
    RenameCharacter {
        name: String,
    },
    AddClip {
        name: String,
        #[serde(default)]
        guide: Guide,
    },
    /// Set the number of frames and exact total duration. Shrinking removes trailing frames; undo restores them.
    ConfigureClip {
        #[schemars(range(min = 1, max = 128))]
        frames: usize,
        #[schemars(range(min = 20, max = 1280000))]
        total_ms: u32,
        #[serde(default)]
        spacing: crate::timing::Spacing,
        #[serde(default)]
        new_frames: crate::timing::NewFrames,
    },
    CopyClip {
        name: String,
    },
    RenameClip {
        name: String,
    },
    RemoveClip,
    AddFrame {
        mode: FrameMode,
    },
    MoveFrame {
        to: usize,
    },
    RemoveFrame,
    Duration {
        #[schemars(range(min = 20, max = 10000))]
        ms: u32,
        all: bool,
    },
    AddLayer {
        name: String,
    },
    LayerVisibility {
        layer: usize,
        visible: bool,
    },
    SetLayer {
        name: Option<String>,
        visible: Option<bool>,
        opacity: Option<u8>,
    },
    MoveLayer {
        to: usize,
    },
    RemoveLayer,
    MergeNextFrame,
    SetTag {
        original: Option<String>,
        tag: Tag,
    },
    RemoveTag {
        name: String,
    },
    SetEffects {
        effects: crate::effects::Effects,
    },
    DuplicateLayer {
        name: String,
    },
    CreatePalette {
        name: String,
        preset: Option<String>,
    },
    DuplicatePalette {
        source: String,
        name: String,
    },
    RenamePalette {
        source: String,
        name: String,
    },
    RemovePalette {
        name: String,
    },
    MovePalette {
        name: String,
        before: Option<String>,
    },
    TransferSwatch {
        source: String,
        palette: String,
        color: String,
        group: Option<String>,
    },
    TransferPaletteGroup {
        source: String,
        palette: String,
        name: String,
    },
    SavePalette {
        name: String,
    },
    UsePalette {
        name: String,
    },
    SetPalette {
        colors: Vec<String>,
    },
    AddSwatch {
        color: String,
    },
}
impl Edit {
    pub fn with_selection(mut self, active: Option<&crate::selection::Area>) -> Self {
        let target = match &mut self {
            Self::Paint { region, .. }
            | Self::PatternStroke(crate::pattern::Stroke { region, .. })
            | Self::Transform { region, .. }
            | Self::Gradient(pixels::Gradient { region, .. }) => region,
            Self::CreateBoneChain(chain) => &mut chain.area,
            Self::AssignBone { area, .. }
            | Self::BindBone { area, .. }
            | Self::CaptureBone { area, .. } => area,
            _ => return self,
        };
        if target.is_none() {
            *target = active.cloned();
        }
        self
    }
}
#[derive(Deserialize, PartialEq, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FrameMode {
    Next,
    Copy,
    Blank,
}

pub fn insert_character(p: &mut Project, mut c: Character) -> Result<Selection> {
    c.name = unique(&c.name, p.characters.iter().map(|c| c.name.as_str()))?;
    if p.characters.len() >= 64 {
        return Err("El proyecto ya tiene 64 sprites.".into());
    }
    p.characters.push(c);
    Ok(Selection {
        character: p.characters.len() - 1,
        ..Selection::default()
    })
}

#[cfg(test)]
pub fn apply(p: &mut Project, s: Selection, op: Edit) -> Result<Selection> {
    apply_target(p, s, op, None)
}
pub fn apply_target(
    p: &mut Project,
    mut s: Selection,
    op: Edit,
    bone: Option<&str>,
) -> Result<Selection> {
    p.check_selection(s)?;
    match op {
        Edit::SetCanvasDefault { width, height } => {
            dimensions(width, height)?;
            p.canvas_default = Some([width, height]);
        }
        Edit::RenameProject { name: value } => p.name = name(&value)?,
        Edit::CreatePalette { name, preset } => p.colors.create(&name, preset.as_deref())?,
        Edit::DuplicatePalette { source, name } => p.colors.duplicate(&source, &name)?,
        Edit::RenamePalette { source, name } => p.colors.rename(&source, &name)?,
        Edit::RemovePalette { name } => p.colors.remove(&name)?,
        Edit::MovePalette { name, before } => p.colors.reorder(&name, before.as_deref())?,
        Edit::TransferSwatch {
            source,
            palette,
            color,
            group,
        } => p
            .colors
            .transfer_color(&source, &palette, &color, group.as_deref())?,
        Edit::TransferPaletteGroup {
            source,
            palette,
            name,
        } => p.colors.transfer_group(&source, &palette, &name)?,
        Edit::SavePalette { name } => {
            let copy = p.colors.current().clone();
            p.colors.insert(copy, &name)?;
        }
        Edit::UsePalette { name } => p.colors.use_named(&name)?,
        Edit::SetPaletteGroup { original, name } => p
            .colors
            .current_mut()
            .set_group(original.as_deref(), &name)?,
        Edit::RemovePaletteGroup { name } => p.colors.current_mut().remove_group(&name)?,
        Edit::MovePaletteGroup { name, before } => p
            .colors
            .current_mut()
            .move_group(&name, before.as_deref())?,
        Edit::MoveSwatch {
            color,
            group,
            before,
        } => p
            .colors
            .current_mut()
            .move_color(&color, group.as_deref(), before.as_deref())?,
        Edit::RemoveSwatch { color } => p.colors.current_mut().remove_color(&color)?,
        Edit::SetFolder { id, parent, name } => crate::catalog::folder(p, id, parent, &name)?,
        Edit::RemoveFolder { id } => crate::catalog::dissolve(p, id)?,
        Edit::MoveSprite { folder, before } => {
            return crate::catalog::move_sprite(p, s, folder, before);
        }
        Edit::MoveClip { sprite, before } => {
            return crate::catalog::move_clip(p, s, sprite, before);
        }
        Edit::CreateSprite {
            name,
            width,
            height,
            folder,
        } => {
            crate::catalog::path(p, folder)?;
            let mut c = Character::new(&name, width, height)?;
            c.folder = folder;
            return insert_character(p, c);
        }
        Edit::SetPalette { colors } => {
            crate::palettes::validate_colors(&colors)?;
            let pal = p.colors.current_mut();
            pal.colors = colors;
            pal.groups.clear();
        }
        Edit::AddSwatch { color } => p.colors.current_mut().add(&color)?,
        Edit::AddCharacter {
            name,
            width,
            height,
        } => return insert_character(p, Character::new(&name, width, height)?),
        Edit::CopyCharacter { name } => {
            let mut copy = p.characters[s.character].clone();
            copy.name = name;
            return insert_character(p, copy);
        }
        Edit::RenameCharacter { name } => {
            let label = unique(
                &name,
                p.characters
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != s.character)
                    .map(|(_, c)| c.name.as_str()),
            )?;
            p.characters[s.character].name = label;
        }
        Edit::RemoveCharacter => {
            if p.characters.len() == 1 {
                return Err("El proyecto necesita al menos un sprite.".into());
            }
            p.characters.remove(s.character);
            s = Selection {
                character: s.character.min(p.characters.len() - 1),
                ..Selection::default()
            };
        }
        raster @ (Edit::SetPixels { .. }
        | Edit::Paint { .. }
        | Edit::PatternStroke(_)
        | Edit::Gradient(_)
        | Edit::Transform { .. }) => {
            let c = &mut p.characters[s.character];
            if bone.is_some() || c.frame(s).unwrap().rigs.contains_key(&s.layer) {
                let before = crate::rig::target(c, s, bone)?;
                c.frame_mut(s)?.cels[s.layer] = before.clone();
                edit_character(c, s, raster)?;
                let after = c.frame(s).unwrap().cels[s.layer].clone();
                crate::rig::finish_pixels(c, s, bone, &before, after)?;
            } else {
                edit_character(c, s, raster)?;
            }
        }
        other => return edit_character(&mut p.characters[s.character], s, other),
    }
    Ok(s)
}

fn edit_character(c: &mut Character, mut s: Selection, op: Edit) -> Result<Selection> {
    match op {
        Edit::CreateBoneChain(chain) => {
            editable(c, s)?;
            crate::rig::create_chain(c, s, chain)?;
        }
        Edit::MoveBoneJoint { name, joint, to } => {
            editable(c, s)?;
            crate::rig::move_joint(c, s, &name, joint, to)?;
        }
        Edit::SetBoneEnvelope { name, envelope } => {
            editable(c, s)?;
            if !envelope.valid() {
                return Err("Los radios admiten entre 0 y 64 px.".into());
            }
            crate::rig::find(c, s.layer, &name)?;
            c.bones
                .iter_mut()
                .find(|b| b.name == name)
                .unwrap()
                .envelope = Some(envelope);
        }
        Edit::AssignBone {
            name,
            area,
            reach,
            envelope,
        } => {
            editable(c, s)?;
            crate::rig::assign(c, s, &name, area.as_ref(), reach, envelope)?;
        }
        Edit::RenameBone { name, new } => {
            editable(c, s)?;
            crate::rig::rename_bone(c, s, &name, &new)?;
        }
        Edit::BindBone {
            name,
            area,
            reach,
            pivot,
            tip,
            parent,
            radius,
        } => {
            editable(c, s)?;
            crate::rig::bind(
                c,
                s,
                &name,
                if let Some(r) = reach {
                    crate::rig::Capture::Envelope(r)
                } else {
                    crate::rig::Capture::Exact(
                        area.as_ref()
                            .ok_or("Seleccioná primero los píxeles del hueso.")?,
                    )
                },
                pivot,
                tip,
                crate::rig::Link { parent, radius },
            )?;
        }
        Edit::PoseBone {
            name,
            placement,
            new_frame,
            variant,
        } => {
            editable(c, s)?;
            if new_frame {
                s = edit_character(
                    c,
                    s,
                    Edit::AddFrame {
                        mode: FrameMode::Copy,
                    },
                )?;
            }
            crate::rig::pose(c, s, &name, placement, variant.as_deref())?;
        }
        Edit::CaptureBone { name, area, reach } => {
            editable(c, s)?;
            let scope = if let Some(r) = reach {
                crate::rig::Capture::Envelope(r)
            } else {
                crate::rig::Capture::Exact(
                    area.as_ref()
                        .ok_or("Elegí una selección para ampliar el grupo.")?,
                )
            };
            crate::rig::capture_more(c, s, &name, scope)?;
        }
        Edit::SplitBone { name, child, at } => {
            editable(c, s)?;
            crate::rig::split_bone(c, s, &name, &child, at)?;
        }
        Edit::LinkBone {
            name,
            parent,
            radius,
        } => {
            editable(c, s)?;
            crate::rig::link(c, s, &name, crate::rig::Link { parent, radius })?;
        }
        Edit::SolveIk {
            name,
            goal,
            new_frame,
            variant,
        } => {
            editable(c, s)?;
            if new_frame {
                s = edit_character(
                    c,
                    s,
                    Edit::AddFrame {
                        mode: FrameMode::Copy,
                    },
                )?;
            }
            crate::rig::inverse(c, s, &name, goal, variant.as_deref())?;
        }
        Edit::SaveBoneShape { name, preset } => crate::rig::save_shape(c, s, &name, &preset)?,
        Edit::SetPixels {
            x,
            y,
            width,
            height,
            rgba,
        } => {
            use base64::{Engine, engine::general_purpose::STANDARD};
            editable(c, s)?;
            if width == 0
                || height == 0
                || x >= c.width
                || y >= c.height
                || width > c.width - x
                || height > c.height - y
            {
                return Err("El rectángulo RGBA sale del lienzo.".into());
            }
            let count = (width * height * 4) as usize;
            if rgba.len() != count.div_ceil(3) * 4 {
                return Err("El bloque RGBA no coincide con sus dimensiones.".into());
            }
            let pixels = STANDARD.decode(rgba).map_err(|e| e.to_string())?;
            if pixels.len() != count {
                return Err("Cantidad de bytes RGBA inválida.".into());
            }
            let stride = c.width;
            let target = c.frame_mut(s)?.cels[s.layer].write();
            for row in 0..height {
                let offset = (((y + row) * stride + x) * 4) as usize;
                let src = (row * width * 4) as usize;
                let n = (width * 4) as usize;
                target[offset..offset + n].copy_from_slice(&pixels[src..src + n]);
            }
        }
        Edit::PatternStroke(stroke) => {
            editable(c, s)?;
            let (w, h) = (c.width, c.height);
            stroke.draw(c.frame_mut(s)?.cels[s.layer].write(), w, h)?;
        }
        Edit::Gradient(g) => {
            editable(c, s)?;
            let (w, h) = (c.width, c.height);
            g.draw(c.frame_mut(s)?.cels[s.layer].write(), w, h)?;
        }
        Edit::Paint {
            tool,
            region,
            pixel_perfect,
            color,
            size,
            points,
        } => {
            editable(c, s)?;
            let (w, h) = (c.width, c.height);
            let cel = &mut c.frame_mut(s)?.cels[s.layer];
            pixels::brush(
                cel.write(),
                w,
                h,
                tool,
                size,
                &points,
                rgb(&color)?,
                pixel_perfect,
                region.as_ref(),
            )?;
        }
        Edit::Transform {
            flip,
            dx,
            dy,
            region,
        } => {
            editable(c, s)?;
            let (w, h) = (c.width, c.height);
            pixels::transform(
                c.frame_mut(s)?.cels[s.layer].write(),
                w,
                h,
                flip,
                dx,
                dy,
                region.as_ref(),
            )?;
        }
        Edit::AddClip { name, guide } => {
            let label = unique(&name, c.clips.iter().map(|a| a.name.as_str()))?;
            let mut first = c.base.clone();
            first.phase = (guide == Guide::Walk).then_some(0);
            c.clips.push(Clip {
                name: label,
                guide,
                tags: vec![],
                frames: vec![first],
            });
            s.clip = Some(c.clips.len() - 1);
            s.frame = 0;
        }
        Edit::CopyClip { name } => {
            let mut clip = c.clips[s.clip.ok_or("Elige una animación para duplicarla.")?].clone();
            clip.name = unique(&name, c.clips.iter().map(|a| a.name.as_str()))?;
            c.clips.push(clip);
            s.clip = Some(c.clips.len() - 1);
        }
        Edit::RenameClip { name } => {
            let i = s.clip.ok_or("Selecciona una animación.")?;
            c.clips[i].name = unique(
                &name,
                c.clips
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, c)| c.name.as_str()),
            )?;
        }
        Edit::RemoveClip => {
            c.clips.remove(s.clip.ok_or("Selecciona una animación.")?);
            s.clip = None;
            s.frame = 0;
        }
        Edit::AddLayer { name: label } => {
            if c.layers.len() >= 16 {
                return Err("El sprite ya tiene 16 capas.".into());
            }
            let plane = Cel::blank(c.width, c.height);
            let layer = Layer {
                name: name(&label)?,
                visible: true,
                opacity: 255,
                effects: Default::default(),
            };
            c.layers.push(layer);
            for f in c.all_frames_mut() {
                f.cels.push(plane.clone());
            }
            s.layer = c.layers.len() - 1;
        }
        Edit::LayerVisibility { layer, visible } => {
            c.layers.get_mut(layer).ok_or("La capa no existe.")?.visible = visible;
        }
        Edit::SetLayer {
            name: value,
            visible,
            opacity,
        } => {
            let l = &mut c.layers[s.layer];
            if let Some(value) = value {
                l.name = name(&value)?;
            }
            if let Some(value) = visible {
                l.visible = value;
            }
            if let Some(value) = opacity {
                l.opacity = value;
            }
        }
        Edit::SetEffects { effects } => {
            if !effects.valid() {
                return Err("Valores del efecto fuera de rango.".into());
            }
            c.layers[s.layer].effects = effects;
        }
        Edit::DuplicateLayer { name: label } => {
            if c.layers.len() >= 16 {
                return Err("Un sprite admite 16 capas.".into());
            }
            let mut copy = c.layers[s.layer].clone();
            copy.name = name(&label)?;
            crate::rig::remap(c, |l| Some(if l > s.layer { l + 1 } else { l }));
            c.layers.insert(s.layer + 1, copy);
            crate::rig::duplicate(c, s.layer);
            for frame in c.all_frames_mut() {
                frame.cels.insert(s.layer + 1, frame.cels[s.layer].clone());
            }
            s.layer += 1;
        }
        Edit::RemoveLayer => {
            if c.layers.len() == 1 {
                return Err("Conserva al menos una capa en el sprite.".into());
            }
            let orphans = c
                .bones
                .iter()
                .filter(|b| {
                    b.layer != s.layer
                        && crate::skeleton::parent(c, b).is_some_and(|p| p.layer == s.layer)
                })
                .map(|b| (b.name.clone(), b.layer, b.radius))
                .collect::<Vec<_>>();
            for (label, layer, radius) in orphans {
                crate::rig::link(
                    c,
                    Selection { layer, ..s },
                    &label,
                    crate::rig::Link {
                        parent: None,
                        radius,
                    },
                )?;
            }
            crate::rig::remap(c, |l| {
                if l == s.layer {
                    None
                } else {
                    Some(l - usize::from(l > s.layer))
                }
            });
            c.layers.remove(s.layer);
            for f in c.all_frames_mut() {
                f.cels.remove(s.layer);
            }
            s.layer = s.layer.min(c.layers.len() - 1);
        }
        Edit::MoveLayer { to } => {
            if to >= c.layers.len() {
                return Err("Esa posición de capa no existe.".into());
            }
            crate::rig::remap(c, |l| {
                Some(if l == s.layer {
                    to
                } else if s.layer < l && l <= to {
                    l - 1
                } else if to <= l && l < s.layer {
                    l + 1
                } else {
                    l
                })
            });
            let layer = c.layers.remove(s.layer);
            c.layers.insert(to, layer);
            for f in c.all_frames_mut() {
                let cel = f.cels.remove(s.layer);
                f.cels.insert(to, cel);
            }
            s.layer = to;
        }
        other => {
            let clip = &mut c.clips[s
                .clip
                .ok_or("Primero crea una animación desde la pose base.")?];
            match other {
                Edit::AddFrame { mode } => {
                    if clip.frames.len() >= MAX_FRAMES {
                        return Err("La animación ya contiene 128 cuadros.".into());
                    }
                    let mut next = clip.frames[s.frame].clone();
                    if mode == FrameMode::Blank {
                        next.cels.fill(Cel::blank(c.width, c.height));
                        next.rigs.clear();
                    }
                    if mode != FrameMode::Copy && clip.guide == Guide::Walk {
                        next.phase = Some((next.phase.unwrap_or(0) + 1) % 4);
                    }
                    s.frame += 1;
                    clip.tag_insert(s.frame);
                    clip.frames.insert(s.frame, next);
                }
                Edit::ConfigureClip {
                    frames,
                    total_ms,
                    spacing,
                    new_frames,
                } => {
                    clip.configure(frames, total_ms, spacing, new_frames, [c.width, c.height])?;
                    s.frame = s.frame.min(frames - 1);
                }
                Edit::SetTag { original, tag } => clip.put_tag(original.as_deref(), tag)?,
                Edit::RemoveTag { name } => {
                    let i = clip
                        .tags
                        .iter()
                        .position(|t| t.name == name)
                        .ok_or("No se encontró la etiqueta.")?;
                    clip.tags.remove(i);
                }
                Edit::MergeNextFrame => {
                    if s.frame + 1 >= clip.frames.len() {
                        return Err("Seleccioná un cuadro con otro a continuación.".into());
                    }
                    let duration =
                        clip.frames[s.frame].duration_ms + clip.frames[s.frame + 1].duration_ms;
                    if duration > crate::timing::MAX_MS {
                        return Err(
                            "La fusión supera 10 000 ms. Ajustá las duraciones primero.".into()
                        );
                    }
                    let next = clip.frames.remove(s.frame + 1);
                    // Tags containing only the consumed frame now point at the surviving exposure.
                    for t in &mut clip.tags {
                        if t.from > s.frame {
                            t.from -= 1;
                        }
                        if t.to > s.frame {
                            t.to -= 1;
                        }
                    }
                    let target = &mut clip.frames[s.frame];
                    let original = target.cels.clone();
                    target.duration_ms = duration;
                    for (dst, src) in target.cels.iter_mut().zip(next.cels) {
                        for (d, v) in dst.write().chunks_exact_mut(4).zip(src.0.chunks_exact(4)) {
                            crate::effects::over(
                                d,
                                [v[0], v[1], v[2]],
                                v[3],
                                crate::effects::Blend::Normal,
                            );
                        }
                    }
                    for (layer, before) in original.into_iter().enumerate() {
                        let target = Selection { layer, ..s };
                        if c.frame(s).unwrap().rigs.contains_key(&layer) {
                            let after = c.frame(s).unwrap().cels[layer].clone();
                            crate::rig::finish_pixels(c, target, None, &before, after)?;
                        }
                    }
                }
                Edit::RemoveFrame => {
                    if clip.frames.len() == 1 {
                        return Err("Conserva al menos un cuadro en la animación.".into());
                    }
                    clip.tag_remove(s.frame);
                    clip.frames.remove(s.frame);
                    s.frame = s.frame.min(clip.frames.len() - 1);
                }
                Edit::MoveFrame { to } => {
                    if to >= clip.frames.len() {
                        return Err("Esa posición de cuadro no existe.".into());
                    }
                    let frame = clip.frames.remove(s.frame);
                    clip.frames.insert(to, frame);
                    s.frame = to;
                }
                Edit::Duration { ms, all } => {
                    if !(20..=10_000).contains(&ms) {
                        return Err("La duración debe estar entre 20 y 10 000 ms.".into());
                    }
                    if all {
                        for f in &mut clip.frames {
                            f.duration_ms = ms;
                        }
                    } else {
                        clip.frames[s.frame].duration_ms = ms;
                    }
                }
                _ => return Err("La operación no corresponde a una animación.".into()),
            }
        }
    }
    Ok(s)
}
fn editable(c: &Character, s: Selection) -> Result<()> {
    if !c.layers[s.layer].visible || c.layers[s.layer].opacity == 0 {
        return Err("Muestra la capa y aumenta su opacidad para editarla.".into());
    }
    Ok(())
}
