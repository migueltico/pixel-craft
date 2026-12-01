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
                cels: vec![Cel(Arc::new(cel))],
            }
        })
        .collect()
}
fn character(label: &str, bytes: &[u8], idle: &str, duration: u32) -> Character {
    let mut frames = frames(bytes, duration);
    let mut c = Character::new(label, 48, 48).expect("Personaje de ejemplo");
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
    p
}
pub fn selection() -> Selection {
    Selection {
        clip: Some(0),
        ..Selection::default()
    }
}
