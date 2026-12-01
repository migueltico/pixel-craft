use crate::pixels::{self, Ink};
use crate::project::*;
use serde::Deserialize;

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// Zero-based target. Omit to continue with the selection returned by the previous operation.
    pub selection: Option<Selection>,
    pub operation: Edit,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Edit {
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
    Gradient(pixels::Gradient),
    Paint {
        tool: Ink,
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
        region: Option<[u32; 4]>,
    },
    AddCharacter {
        name: String,
        #[schemars(range(min = 1, max = 128))]
        width: u32,
        #[schemars(range(min = 1, max = 128))]
        height: u32,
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
        return Err("El proyecto ya tiene 64 personajes.".into());
    }
    p.characters.push(c);
    Ok(Selection {
        character: p.characters.len() - 1,
        ..Selection::default()
    })
}

pub fn apply(p: &mut Project, mut s: Selection, op: Edit) -> Result<Selection> {
    p.check_selection(s)?;
    match op {
        Edit::RenameProject { name: value } => p.name = name(&value)?,
        Edit::SavePalette { name } => crate::palettes::save(&mut p.palettes, &name, &p.palette)?,
        Edit::UsePalette { name } => p.palette = crate::palettes::lookup(&p.palettes, &name)?,
        Edit::SetPalette { colors } => {
            crate::palettes::validate_colors(&colors)?;
            p.palette = colors;
        }
        Edit::AddSwatch { color } => {
            rgb(&color)?;
            let color = color.to_ascii_uppercase();
            if !p.palette.iter().any(|c| c.eq_ignore_ascii_case(&color)) {
                p.palette.push(color);
            }
        }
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
                return Err("El proyecto necesita al menos un personaje.".into());
            }
            p.characters.remove(s.character);
            s = Selection {
                character: s.character.min(p.characters.len() - 1),
                ..Selection::default()
            };
        }
        other => return edit_character(&mut p.characters[s.character], s, other),
    }
    Ok(s)
}

fn edit_character(c: &mut Character, mut s: Selection, op: Edit) -> Result<Selection> {
    match op {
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
        Edit::Gradient(g) => {
            editable(c, s)?;
            let (w, h) = (c.width, c.height);
            g.draw(c.frame_mut(s)?.cels[s.layer].write(), w, h)?;
        }
        Edit::Paint {
            tool,
            pixel_perfect,
            color,
            size,
            points,
        } => {
            editable(c, s)?;
            let (w, h) = (c.width, c.height);
            let cel = &mut c.frame_mut(s)?.cels[s.layer];
            if pixel_perfect && size == 1 && matches!(tool, Ink::Pencil | Ink::Eraser) {
                pixels::paint_perfect(cel.write(), w, h, tool, &points, rgb(&color)?)?;
            } else {
                pixels::paint(cel.write(), w, h, tool, size, &points, rgb(&color)?)?;
            }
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
                region,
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
                return Err("El personaje ya tiene 16 capas.".into());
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
                return Err("Un personaje admite 16 capas.".into());
            }
            let mut copy = c.layers[s.layer].clone();
            copy.name = name(&label)?;
            c.layers.insert(s.layer + 1, copy);
            for frame in c.all_frames_mut() {
                frame.cels.insert(s.layer + 1, frame.cels[s.layer].clone());
            }
            s.layer += 1;
        }
        Edit::RemoveLayer => {
            if c.layers.len() == 1 {
                return Err("Conserva al menos una capa en el personaje.".into());
            }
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
