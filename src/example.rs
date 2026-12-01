use crate::project::*;
use std::sync::Arc;

fn frames(bytes: &[u8], duration_ms: u32) -> Vec<Frame> {
    let sheet = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .expect("PNG de ejemplo")
        .to_rgba8();
    (0..sheet.width() / 48)
        .map(|i| {
            let cel = image::imageops::crop_imm(&sheet, i * 48, 0, 48, 48)
                .to_image()
                .into_raw();
            Frame {
                duration_ms,
                phase: None,
                rigs: Default::default(),
                cels: vec![Cel(Arc::new(cel))],
            }
        })
        .collect()
}
fn character(label: &str, bytes: &[u8], idle: &str, duration: u32) -> Character {
    let mut frames = frames(bytes, duration);
    let mut c = Character::new(label, 48, 48).expect("Sprite de ejemplo");
    c.base = frames[0].clone();
    if frames.len() > 2 {
        let mut walk = frames.split_off(2);
        for (i, f) in walk.iter_mut().enumerate() {
            f.phase = Some(i as u8);
            f.duration_ms = 125;
        }
        c.clips.push(Clip {
            name: "Caminata".into(),
            guide: Guide::Walk,
            tags: vec![Tag {
                name: "Zancada".into(),
                from: 0,
                to: 1,
                color: "#FF822A".into(),
            }],
            frames: walk,
        });
    }
    c.clips.push(Clip {
        name: idle.into(),
        guide: Guide::Free,
        tags: vec![],
        frames,
    });
    c
}
pub fn project() -> Project {
    let fox = character("Lumbre", include_bytes!("../art/lumbre.png"), "Reposo", 350);
    let mut p = Project::new("Bosque de Ámbar", fox).expect("Proyecto de ejemplo");
    p.characters.push(character(
        "Musgo",
        include_bytes!("../art/musgo.png"),
        "Respirar",
        400,
    ));
    p.characters.push(character(
        "Chispa",
        include_bytes!("../art/chispa.png"),
        "Flotar",
        180,
    ));
    for (id, label) in [(1, "Fauna"), (2, "Entorno")] {
        p.folders.push(crate::catalog::Folder {
            id,
            name: label.into(),
            parent: None,
        });
    }
    for (sprite, folder) in p.characters.iter_mut().zip([1, 2, 2]) {
        sprite.folder = Some(folder);
    }
    for (name, range) in [("Pelaje", 2..7), ("Vegetación", 24..28), ("Cielo", 28..32)] {
        let palette = p.colors.current_mut();
        palette.groups.push(crate::palettes::Group {
            name: name.into(),
            colors: palette.colors[range].to_vec(),
        });
    }
    p
}
pub fn selection() -> Selection {
    Selection {
        clip: Some(0),
        ..Selection::default()
    }
}
/// A separate editable example leaves the original walk and the user's project independent.
pub fn articulated() -> Result<(Project, Selection)> {
    use crate::{
        rig,
        selection::{Area, Shape, outline},
        skeleton::{Bend, Goal},
    };
    let mut project = project();
    project.name = "Lumbre · Estudio de IK".into();
    let c = &mut project.characters[0];
    c.base = c.clips[0].frames[0].clone();
    c.base.phase = None;
    let base = Selection::default();
    let leg = outline(
        Shape::Lasso,
        &[
            [23, 31],
            [30, 32],
            [31, 35],
            [33, 37],
            [38, 38],
            [38, 42],
            [32, 42],
            [30, 40],
            [27, 39],
            [26, 37],
            [24, 36],
        ],
        c.width,
        c.height,
    )?;
    for (name, area, pivot, tip, parent, radius) in [
        ("Muslo", leg, [24, 32], [29, 36], None, 0),
        (
            "Pierna",
            Area::Rect([27, 34, 12, 9]),
            [29, 36],
            [34, 39],
            Some("Muslo"),
            3,
        ),
        (
            "Pie",
            Area::Rect([32, 37, 7, 6]),
            [34, 39],
            [37, 40],
            Some("Pierna"),
            2,
        ),
    ] {
        rig::bind(
            c,
            base,
            name,
            rig::Capture::Exact(&area),
            pivot,
            tip,
            rig::Link {
                parent: parent.map(str::to_owned),
                radius,
            },
        )?;
    }
    let selection = Selection {
        clip: Some(c.clips.len()),
        ..base
    };
    c.clips.push(Clip {
        name: "Paso articulado".into(),
        guide: Guide::Free,
        tags: vec![],
        frames: vec![c.base.clone(); 3],
    });
    for (i, target) in [(1, [34, 35]), (2, [33, 40])] {
        rig::inverse(
            c,
            Selection {
                frame: i,
                ..selection
            },
            "Pie",
            Goal {
                target,
                links: 3,
                bend: Bend::Right,
            },
            None,
        )?;
    }
    project.validate()?;
    Ok((project, selection))
}
