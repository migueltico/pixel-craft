use crate::{pixels::composite, project::*};
use serde::{Deserialize, Serialize};
use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Deserialize, schemars::JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    Frame,
    Clip,
    Character,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub scope: Scope,
    #[schemars(range(min = 1, max = 64))]
    pub columns: u32,
    pub godot: bool,
}
#[derive(Serialize, Deserialize)]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub duration_ms: u32,
}
#[derive(Serialize, Deserialize)]
pub struct Animation {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<crate::project::Tag>,
    pub name: String,
    pub frames: Vec<Region>,
}
#[derive(Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub image: String,
    pub character: String,
    pub width: u32,
    pub height: u32,
    pub columns: u32,
    pub animations: Vec<Animation>,
}

pub fn folder_name(label: &str) -> String {
    let stem: String = label
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("{}-sprites", stem.trim_matches('_'))
}
pub fn write_atlas(
    parent: &Path,
    project: &Project,
    s: Selection,
    opts: &Options,
) -> Result<PathBuf> {
    project.check_selection(s)?;
    if !(1..=64).contains(&opts.columns) {
        return Err("El atlas admite entre 1 y 64 columnas.".into());
    }
    let c = &project.characters[s.character];
    let base = ("Pose base", std::slice::from_ref(&c.base));
    let clips: Vec<(&str, &[Frame])> = match opts.scope {
        Scope::Frame => vec![(
            s.clip.map(|i| c.clips[i].name.as_str()).unwrap_or(base.0),
            std::slice::from_ref(c.frame(s).unwrap()),
        )],
        Scope::Clip => vec![
            s.clip
                .map(|i| (c.clips[i].name.as_str(), c.clips[i].frames.as_slice()))
                .unwrap_or(base),
        ],
        Scope::Character if !c.clips.is_empty() => c
            .clips
            .iter()
            .map(|a| (a.name.as_str(), a.frames.as_slice()))
            .collect(),
        Scope::Character => vec![base],
    };
    let total: u32 = clips.iter().map(|(_, frames)| frames.len() as u32).sum();
    let cols = opts.columns.min(total);
    let width = cols * c.width;
    let height = total.div_ceil(cols) * c.height;
    if width > 16384 || height > 16384 {
        return Err("El atlas supera 16 384 px en un lado. Ajusta el número de columnas.".into());
    }
    let staging = tempfile::tempdir_in(parent).map_err(|e| e.to_string())?;
    let mut bitmap = image::RgbaImage::new(width, height);
    let mut manifest = Manifest {
        version: 1,
        image: "sprites.png".into(),
        character: c.name.clone(),
        width,
        height,
        columns: cols,
        animations: vec![],
    };
    let mut index = 0;
    for (name, frames) in clips {
        let tags = if matches!(opts.scope, Scope::Frame) {
            vec![]
        } else {
            c.clips
                .iter()
                .find(|clip| clip.name == name)
                .map(|clip| clip.tags.clone())
                .unwrap_or_default()
        };
        let mut animation = Animation {
            tags,
            name: name.into(),
            frames: vec![],
        };
        for frame in frames {
            let x = index % cols * c.width;
            let y = index / cols * c.height;
            let src = image::RgbaImage::from_raw(c.width, c.height, composite(c, frame))
                .ok_or("Celda inválida.")?;
            image::imageops::replace(&mut bitmap, &src, x.into(), y.into());
            animation.frames.push(Region {
                x,
                y,
                w: c.width,
                h: c.height,
                duration_ms: frame.duration_ms,
            });
            index += 1;
        }
        manifest.animations.push(animation);
    }
    bitmap
        .save(staging.path().join("sprites.png"))
        .map_err(|e| e.to_string())?;
    fs::write(
        staging.path().join("animaciones.json"),
        serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    if opts.godot {
        fs::write(
            staging.path().join("animaciones.tres"),
            godot_resource(&manifest),
        )
        .map_err(|e| e.to_string())?;
    }
    let stem = folder_name(&c.name);
    for suffix in 1..=9999 {
        let label = if suffix == 1 {
            stem.clone()
        } else {
            format!("{stem}-{suffix:02}")
        };
        let dest = parent.join(label);
        if dest.exists() {
            continue;
        }
        match fs::rename(staging.path(), &dest) {
            Ok(()) => return Ok(dest),
            Err(_) if dest.exists() => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("Elige otra carpeta de exportación.".into())
}
fn godot_resource(m: &Manifest) -> String {
    let count: usize = m.animations.iter().map(|a| a.frames.len()).sum();
    let mut out = format!(
        "[gd_resource type=\"SpriteFrames\" load_steps={} format=3]\n\n[ext_resource type=\"Texture2D\" path=\"sprites.png\" id=\"1\"]\n",
        count + 2
    );
    let mut animations = vec![];
    let mut i = 0;
    for a in &m.animations {
        let mut frames = vec![];
        for r in &a.frames {
            writeln!(&mut out,"\n[sub_resource type=\"AtlasTexture\" id=\"Frame_{i}\"]\natlas = ExtResource(\"1\")\nregion = Rect2({}, {}, {}, {})",r.x,r.y,r.w,r.h).unwrap();
            // At 10 fps, a Godot duration of 1.25 reproduces 125 ms.
            frames.push(format!(
                "{{\"duration\": {:.2}, \"texture\": SubResource(\"Frame_{i}\")}}",
                r.duration_ms as f64 / 100.0
            ));
            i += 1;
        }
        let label = serde_json::to_string(&a.name).unwrap();
        animations.push(format!(
            "{{\"frames\": [{}], \"loop\": true, \"name\": &{}, \"speed\": 10.0}}",
            frames.join(", "),
            label
        ));
    }
    writeln!(
        &mut out,
        "\n[resource]\nanimations = [{}]",
        animations.join(",\n")
    )
    .unwrap();
    out
}
