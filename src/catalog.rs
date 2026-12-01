use crate::project::*;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Folder {
    pub id: u32,
    pub name: String,
    pub parent: Option<u32>,
}

pub fn path(p: &Project, mut parent: Option<u32>) -> Result<Vec<&Folder>> {
    let mut out: Vec<&Folder> = Vec::new();
    while let Some(id) = parent {
        if out.iter().any(|f| f.id == id) {
            return Err("Una carpeta no puede contenerse a sí misma.".into());
        }
        let f = p
            .folders
            .iter()
            .find(|f| f.id == id)
            .ok_or("La carpeta ya no existe.")?;
        out.push(f);
        parent = f.parent;
    }
    out.reverse();
    Ok(out)
}
pub fn validate(p: &Project) -> Result<()> {
    if p.folders.len() > 256 {
        return Err("El proyecto admite hasta 256 carpetas.".into());
    }
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    for f in &p.folders {
        if f.id == 0
            || !ids.insert(f.id)
            || !names.insert((f.parent, name(&f.name)?.to_lowercase()))
        {
            return Err("Hay carpetas repetidas.".into());
        }
        path(p, Some(f.id))?;
    }
    for c in &p.characters {
        if c.folder.is_some_and(|id| !ids.contains(&id)) {
            return Err("La carpeta del sprite ya no existe.".into());
        }
    }
    Ok(())
}
pub fn folder(p: &mut Project, id: Option<u32>, parent: Option<u32>, label: &str) -> Result<()> {
    if path(p, parent)?.iter().any(|f| Some(f.id) == id) {
        return Err("La carpeta no se puede mover dentro de sí misma.".into());
    }
    let label = unique(
        label,
        p.folders
            .iter()
            .filter(|f| f.parent == parent && Some(f.id) != id)
            .map(|f| f.name.as_str()),
    )?;
    if let Some(id) = id {
        let f = p
            .folders
            .iter_mut()
            .find(|f| f.id == id)
            .ok_or("No existe la carpeta.")?;
        f.name = label;
        f.parent = parent;
    } else {
        let id = (1..)
            .find(|id| p.folders.iter().all(|f| f.id != *id))
            .unwrap();
        p.folders.push(Folder {
            id,
            name: label,
            parent,
        });
    }
    Ok(())
}
pub fn dissolve(p: &mut Project, id: u32) -> Result<()> {
    let index = p
        .folders
        .iter()
        .position(|f| f.id == id)
        .ok_or("No existe la carpeta.")?;
    let parent = p.folders.remove(index).parent;
    for c in &mut p.characters {
        if c.folder == Some(id) {
            c.folder = parent;
        }
    }
    for f in &mut p.folders {
        if f.parent == Some(id) {
            f.parent = parent;
        }
    }
    Ok(())
}
pub fn move_sprite(
    p: &mut Project,
    mut s: Selection,
    folder: Option<u32>,
    before: Option<usize>,
) -> Result<Selection> {
    path(p, folder)?;
    if let Some(to) = before
        && p.characters.get(to).is_none_or(|c| c.folder != folder)
    {
        return Err("El sprite de destino está en otra carpeta.".into());
    }
    p.characters[s.character].folder = folder;
    let end = before.unwrap_or(p.characters.len());
    let to = end - usize::from(s.character < end);
    let sprite = p.characters.remove(s.character);
    p.characters.insert(to, sprite);
    s.character = to;
    Ok(s)
}
pub fn move_clip(
    p: &mut Project,
    mut s: Selection,
    dest: usize,
    before: Option<usize>,
) -> Result<Selection> {
    let from = s.clip.ok_or("Elegí una animación para moverla.")?;
    let src = &p.characters[s.character];
    let dst = p
        .characters
        .get(dest)
        .ok_or("El sprite de destino ya no existe.")?;
    let target = before.unwrap_or(dst.clips.len());
    if target > dst.clips.len() {
        return Err("La posición de animación ya no existe.".into());
    }
    if s.character == dest {
        let to = target - usize::from(from < target);
        let list = &mut p.characters[dest].clips;
        let clip = list.remove(from);
        list.insert(to, clip);
        s.clip = Some(to);
        return Ok(s);
    }
    if (src.width, src.height) != (dst.width, dst.height) {
        return Err(
            "Los dos sprites necesitan un lienzo del mismo tamaño para trasladar la animación."
                .into(),
        );
    }
    unique(
        &src.clips[from].name,
        dst.clips.iter().map(|c| c.name.as_str()),
    )?;
    // Match drawing layers by name and carry missing layers and the rigs used by the clip.
    // Merge layer stacks in their original compositing order. An incompatible shared stack is ambiguous.
    let mut layers = dst.layers.clone();
    let mut cursor = 0;
    for (i, layer) in src.layers.iter().enumerate() {
        if let Some(index) = layers
            .iter()
            .position(|l| l.name.eq_ignore_ascii_case(&layer.name))
        {
            if index < cursor || &layers[index] != layer {
                return Err("Las capas compartidas deben tener el mismo orden y propiedades. Podés renombrar una para mantener ambas.".into());
            }
            cursor = index + 1;
        } else {
            let next = src.layers[i + 1..]
                .iter()
                .find_map(|s| {
                    layers
                        .iter()
                        .position(|l| l.name.eq_ignore_ascii_case(&s.name))
                })
                .unwrap_or(layers.len());
            if next < cursor {
                return Err("El orden de las capas compartidas no coincide.".into());
            }
            layers.insert(next, layer.clone());
            cursor = next + 1;
        }
    }
    if layers.len() > 16 {
        return Err("El sprite de destino superaría 16 capas.".into());
    }
    let indices = |old: &[Layer]| {
        old.iter()
            .map(|l| {
                layers
                    .iter()
                    .position(|a| a.name.eq_ignore_ascii_case(&l.name))
                    .unwrap()
            })
            .collect::<Vec<_>>()
    };
    let map = indices(&src.layers);
    let old_map = indices(&dst.layers);
    let mut clip = src.clips[from].clone();
    let mut bones = dst.bones.clone();
    for bone in &mut bones {
        bone.layer = old_map[bone.layer];
    }
    let mut required = HashSet::new();
    for f in &clip.frames {
        for plane in f.rigs.values() {
            for n in plane.keys.keys() {
                for b in crate::skeleton::chain(src, n)? {
                    required.insert(b.name.as_str());
                }
            }
        }
    }
    for b in src
        .bones
        .iter()
        .filter(|b| required.contains(b.name.as_str()))
    {
        let mut moved = b.clone();
        moved.layer = map[b.layer];
        if let Some(old) = bones
            .iter()
            .find(|b| b.name.eq_ignore_ascii_case(&moved.name))
        {
            if old != &moved {
                return Err("El destino ya tiene otro hueso con ese nombre.".into());
            }
        } else {
            bones.push(moved);
        }
    }
    let blank = Cel::blank(src.width, src.height);
    let count = layers.len();
    let remap = |f: &mut Frame, old: &[usize]| {
        let mut cels = vec![blank.clone(); count];
        for (index, cel) in f.cels.drain(..).enumerate() {
            cels[old[index]] = cel;
        }
        f.cels = cels;
        f.rigs = std::mem::take(&mut f.rigs)
            .into_iter()
            .map(|(i, plane)| (old[i], plane))
            .collect();
    };
    for f in &mut clip.frames {
        remap(f, &map);
    }
    p.characters[s.character].clips.remove(from);
    let dst = &mut p.characters[dest];
    dst.layers = layers;
    dst.bones = bones;
    for f in dst.all_frames_mut() {
        remap(f, &old_map);
    }
    dst.clips.insert(target, clip);
    s.layer = map[s.layer];
    s.character = dest;
    s.clip = Some(target);
    Ok(s)
}
