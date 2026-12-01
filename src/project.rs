use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::{collections::HashSet, sync::Arc};

pub type Result<T> = std::result::Result<T, String>;
pub const MAX_SIDE: u32 = 128;
pub const CANVAS_PRESETS: [u32; 8] = [8, 16, 24, 32, 48, 64, 96, 128];
pub const MAX_RAW: usize = 16 * 1024 * 1024;
pub const MAX_FRAMES: usize = 128;
pub const DEFAULT_PALETTE: [&str; 32] = [
    "#282736", "#514052", "#875B59", "#AD5847", "#E88A47", "#FFB85E", "#FFE5AC", "#92DFC1",
    "#489991", "#27565A", "#74A985", "#B0C9C8", "#191925", "#343348", "#65546A", "#A895A2",
    "#DDD3CD", "#FFF4DB", "#643B32", "#98522D", "#BD7841", "#E5A064", "#FFE07C", "#EFE7AD",
    "#31463B", "#476745", "#81A858", "#C1CF79", "#32485F", "#47748A", "#80ACBC", "#C6E0DE",
];

// Duplicating a pose or retaining an undo step shares its pixels until the first edit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Cel(pub Arc<Vec<u8>>);

impl Cel {
    pub fn blank(w: u32, h: u32) -> Self {
        Self(Arc::new(vec![0; (w * h * 4) as usize]))
    }
    pub fn write(&mut self) -> &mut [u8] {
        Arc::make_mut(&mut self.0).as_mut_slice()
    }
}
impl Serialize for Cel {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&STANDARD.encode(self.0.as_slice()))
    }
}
impl<'de> Deserialize<'de> for Cel {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        if value.len() > ((MAX_SIDE * MAX_SIDE * 4) as usize).div_ceil(3) * 4 {
            return Err(D::Error::custom("La celda excede el tamaño admitido."));
        }
        Ok(Self(Arc::new(
            STANDARD.decode(value).map_err(D::Error::custom)?,
        )))
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Project {
    #[serde(deserialize_with = "read_version")]
    pub version: u32,
    pub name: String,
    pub palette: Vec<String>,
    #[serde(default)]
    pub palettes: Vec<crate::palettes::Palette>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub folders: Vec<crate::catalog::Folder>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub palette_groups: Vec<crate::palettes::Group>,
    #[serde(default)]
    pub canvas_default: Option<[u32; 2]>,
    pub characters: Vec<Character>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Character {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<u32>,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub layers: Vec<Layer>,
    pub base: Frame,
    pub clips: Vec<Clip>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bones: Vec<crate::rig::Bone>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub opacity: u8,
    #[serde(default)]
    pub effects: crate::effects::Effects,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Clip {
    pub name: String,
    pub guide: Guide,
    #[serde(default)]
    pub tags: Vec<Tag>,
    pub frames: Vec<Frame>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Tag {
    pub name: String,
    pub from: usize,
    pub to: usize,
    pub color: String,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Guide {
    Walk,
    #[default]
    Free,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Frame {
    pub duration_ms: u32,
    pub phase: Option<u8>,
    pub cels: Vec<Cel>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub rigs: std::collections::BTreeMap<usize, crate::rig::Plane>,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Selection {
    pub character: usize,
    pub clip: Option<usize>,
    pub frame: usize,
    pub layer: usize,
}

fn read_version<'de, D: Deserializer<'de>>(input: D) -> std::result::Result<u32, D::Error> {
    let version = u32::deserialize(input)?;
    Ok(if matches!(version, 1..=3) { 4 } else { version })
}
pub fn name(value: &str) -> Result<String> {
    let s = value.trim();
    if s.is_empty() || s.chars().count() > 64 || s.chars().any(char::is_control) {
        return Err("Usa un nombre de 1 a 64 caracteres.".into());
    }
    Ok(s.to_owned())
}
pub fn unique<'a>(value: &str, others: impl Iterator<Item = &'a str>) -> Result<String> {
    let value = name(value)?;
    let key = value.to_lowercase();
    if others.into_iter().any(|s| s.to_lowercase() == key) {
        return Err("Ya existe un elemento con ese nombre.".into());
    }
    Ok(value)
}
pub fn dimensions(w: u32, h: u32) -> Result<()> {
    if !(1..=MAX_SIDE).contains(&w) || !(1..=MAX_SIDE).contains(&h) {
        return Err(format!(
            "Cada lado debe medir entre 1 y {MAX_SIDE} píxeles."
        ));
    }
    Ok(())
}
pub fn rgb(s: &str) -> Result<[u8; 4]> {
    let hex = s
        .strip_prefix('#')
        .filter(|s| s.len() == 6 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .ok_or("Usa un color hexadecimal de seis dígitos.")?;
    let n = u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
    Ok([(n >> 16) as u8, (n >> 8) as u8, n as u8, 255])
}
impl Character {
    pub fn new(label: &str, width: u32, height: u32) -> Result<Self> {
        dimensions(width, height)?;
        Ok(Self {
            name: name(label)?,
            folder: None,
            width,
            height,
            layers: vec![Layer {
                name: "Dibujo".into(),
                visible: true,
                opacity: 255,
                effects: Default::default(),
            }],
            base: Frame {
                duration_ms: 125,
                phase: None,
                cels: vec![Cel::blank(width, height)],
                rigs: Default::default(),
            },
            clips: vec![],
            bones: vec![],
        })
    }
    pub fn frame(&self, s: Selection) -> Option<&Frame> {
        match s.clip {
            Some(i) => self.clips.get(i)?.frames.get(s.frame),
            None if s.frame == 0 => Some(&self.base),
            None => None,
        }
    }
    pub fn frame_mut(&mut self, s: Selection) -> Result<&mut Frame> {
        match s.clip {
            Some(i) => self
                .clips
                .get_mut(i)
                .and_then(|c| c.frames.get_mut(s.frame)),
            None if s.frame == 0 => Some(&mut self.base),
            None => None,
        }
        .ok_or("El fotograma seleccionado ya no existe.".into())
    }
    pub fn all_frames_mut(&mut self) -> impl Iterator<Item = &mut Frame> {
        std::iter::once(&mut self.base).chain(self.clips.iter_mut().flat_map(|c| &mut c.frames))
    }
}
impl Project {
    pub fn sprite_size(&self) -> [u32; 2] {
        self.canvas_default
            .unwrap_or_else(|| [self.characters[0].width, self.characters[0].height])
    }

    pub fn new(label: &str, character: Character) -> Result<Self> {
        Ok(Self {
            version: 4,
            folders: vec![],
            palette_groups: vec![],
            canvas_default: Some([character.width, character.height]),
            name: name(label)?,
            palettes: vec![],
            palette: DEFAULT_PALETTE.iter().map(|s| s.to_string()).collect(),
            characters: vec![character],
        })
    }
    pub fn check_selection(&self, s: Selection) -> Result<()> {
        let c = self
            .characters
            .get(s.character)
            .ok_or("Selecciona un sprite válido.")?;
        if c.frame(s).is_none() || s.layer >= c.layers.len() {
            return Err("La selección cambió. Vuelve a elegir el cuadro y la capa.".into());
        }
        Ok(())
    }
    pub fn validate(&self) -> Result<()> {
        if self.version != 4 {
            return Err("Esta versión del archivo requiere otro lector de Pixel Craft.".into());
        }
        name(&self.name)?;
        if self.characters.is_empty()
            || self.characters.len() > 64
            || self.palette.is_empty()
            || self.palette.len() > 256
        {
            return Err("El proyecto admite de 1 a 64 sprites y de 1 a 256 colores.".into());
        }
        if self.palettes.len() > 32 {
            return Err("Demasiadas paletas.".into());
        }
        crate::catalog::validate(self)?;
        if let Some([w, h]) = self.canvas_default {
            dimensions(w, h)?;
        }
        crate::palettes::validate_groups(&self.palette_groups, &self.palette)?;
        let mut palette_names = HashSet::new();
        for p in &self.palettes {
            name(&p.name)?;
            crate::palettes::validate_colors(&p.colors)?;
            crate::palettes::validate_groups(&p.groups, &p.colors)?;
            if !palette_names.insert(p.name.to_lowercase()) {
                return Err("Nombres de paleta repetidos.".into());
            }
        }
        for swatch in &self.palette {
            rgb(swatch)?;
        }
        let mut total = 0;
        let mut people = HashSet::new();
        for c in &self.characters {
            if !people.insert(name(&c.name)?.to_lowercase()) {
                return Err("Hay nombres de sprite repetidos.".into());
            }
            dimensions(c.width, c.height)?;
            if c.layers.is_empty() || c.layers.len() > 16 || c.clips.len() > 64 {
                return Err("Un sprite admite 16 capas y 64 animaciones.".into());
            }
            for l in &c.layers {
                if !l.effects.valid() {
                    return Err("Valores de efectos fuera de rango.".into());
                }
                name(&l.name)?;
            }
            let mut names = HashSet::new();
            for clip in &c.clips {
                clip.validate_tags()?;
                if !names.insert(name(&clip.name)?.to_lowercase())
                    || clip.frames.is_empty()
                    || clip.frames.len() > MAX_FRAMES
                {
                    return Err(
                        "Cada animación necesita un nombre único y de 1 a 128 cuadros.".into(),
                    );
                }
            }
            total += crate::rig::validate(c)?;
            let bytes = (c.width * c.height * 4) as usize;
            for f in std::iter::once(&c.base).chain(c.clips.iter().flat_map(|a| &a.frames)) {
                if !(20..=10_000).contains(&f.duration_ms)
                    || f.phase.is_some_and(|n| n >= 4)
                    || f.cels.len() != c.layers.len()
                    || f.cels.iter().any(|cel| cel.0.len() != bytes)
                {
                    return Err(
                        "Las dimensiones, capas o tiempos de un fotograma son inválidos.".into(),
                    );
                }
                total += bytes * f.cels.len();
                if total > MAX_RAW {
                    return Err("Este proyecto supera 16 MiB de píxeles. Divide los sprites entre dos proyectos.".into());
                }
            }
        }
        Ok(())
    }
}
