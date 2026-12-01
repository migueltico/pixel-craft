use crate::project::{DEFAULT_PALETTE, Result, name, rgb, unique};
use serde::{Deserialize, Serialize};
pub const PRESETS: &[(&str, &[&str])] = &[
    ("Bosque de Ámbar", &DEFAULT_PALETTE),
    (
        "Atelier · 64",
        &[
            "#191923", "#39383F", "#58575B", "#787677", "#979693", "#B7B5AF", "#D6D4CB", "#F6F3E7",
            "#29213C", "#443855", "#60506E", "#7B6787", "#977FA1", "#B296BA", "#CEAED3", "#E9C5EC",
            "#4A233C", "#64354D", "#7E485E", "#985A6F", "#B16C7F", "#CB7E90", "#E591A1", "#FFA3B2",
            "#492B32", "#634241", "#7D5850", "#976F5F", "#B1866E", "#CB9D7D", "#E5B38C", "#FFCA9B",
            "#4E3D29", "#665537", "#7F6D45", "#978553", "#AF9E61", "#C7B66F", "#E0CE7D", "#F8E68B",
            "#203D3B", "#375445", "#4E6A50", "#65815A", "#7D9764", "#94AE6E", "#ABC479", "#C2DB83",
            "#163947", "#29525C", "#3D6B70", "#508485", "#649D9A", "#77B6AF", "#8BCFC3", "#9EE8D8",
            "#202D53", "#35466C", "#4A6084", "#5F799D", "#7593B5", "#8AACCE", "#9FC6E6", "#B4DFFF",
        ],
    ),
    (
        "Tierra y cielo · 48",
        &[
            "#202D46", "#3B495F", "#556577", "#708190", "#8B9DA8", "#A6B9C1", "#C0D5D9", "#DBF1F2",
            "#243E52", "#335567", "#426C7C", "#518391", "#609BA5", "#6FB2BA", "#7EC9CF", "#8DE0E4",
            "#23372E", "#3A4D37", "#506440", "#677A49", "#7D9051", "#94A65A", "#AABD63", "#C1D36C",
            "#41322E", "#5A483B", "#735E49", "#8C7456", "#A68963", "#BF9F70", "#D8B57E", "#F1CB8B",
            "#552D32", "#6C3D3B", "#844D45", "#9B5D4E", "#B26C57", "#C97C60", "#E18C6A", "#F89C73",
            "#392D47", "#52415D", "#6A5672", "#836A88", "#9B7F9E", "#B493B4", "#CCA8C9", "#E5BCDF",
        ],
    ),
    (
        "Neón nocturno",
        &[
            "#100C20", "#282040", "#483273", "#8644B7", "#D14ED6", "#FF72BB", "#FF8548", "#FFD379",
            "#51EAC4", "#3585CF", "#D8E5FE", "#FFFFFF",
        ],
    ),
    (
        "Brasa",
        &[
            "#21151C", "#432031", "#70283C", "#A33839", "#CD4C32", "#F56D29", "#FFA43F", "#FFCF77",
            "#FFF1B5",
        ],
    ),
    (
        "Grafito",
        &[
            "#111116", "#29292F", "#47474E", "#686872", "#8B8990", "#ADABB1", "#D1CED0", "#F4F0ED",
        ],
    ),
    (
        "Mar de noche",
        &[
            "#101B2A", "#182C46", "#1D4661", "#28617A", "#408594", "#65A9AA", "#9ECDD0", "#D8EBE2",
        ],
    ),
];
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub name: String,
    pub colors: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Palette {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
    pub name: String,
    pub colors: Vec<String>,
}

/// The active index points into the same ordered collection that the editor displays.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "PaletteFile")]
pub struct Library {
    #[serde(rename = "active_palette")]
    pub active: usize,
    pub palettes: Vec<Palette>,
}
#[derive(Deserialize)]
struct PaletteFile {
    active_palette: Option<usize>,
    #[serde(default)]
    palettes: Vec<Palette>,
    palette: Option<Vec<String>>,
    #[serde(default)]
    palette_groups: Vec<Group>,
}
impl TryFrom<PaletteFile> for Library {
    type Error = String;
    fn try_from(file: PaletteFile) -> Result<Self> {
        let mut palettes = file.palettes;
        let active = if let Some(i) = file.active_palette {
            i
        } else {
            let colors = file.palette.ok_or("Falta la paleta del proyecto.")?;
            if let Some(i) = palettes
                .iter()
                .position(|p| p.colors == colors && p.groups == file.palette_groups)
            {
                i
            } else {
                let base = PRESETS
                    .iter()
                    .find(|(_, swatches)| file.palette_groups.is_empty() && *swatches == colors)
                    .map_or("Paleta del proyecto", |(name, _)| *name);
                let label = available_name(base, &palettes);
                palettes.push(Palette {
                    name: label,
                    colors,
                    groups: file.palette_groups,
                });
                palettes.len() - 1
            }
        };
        let library = Self { active, palettes };
        library.validate()?;
        Ok(library)
    }
}

pub fn preset(label: &str) -> Result<Palette> {
    let (name, colors) = PRESETS
        .iter()
        .find(|(n, _)| *n == label)
        .ok_or("No existe esa paleta predefinida.")?;
    Ok(Palette {
        name: (*name).into(),
        colors: colors.iter().map(|s| s.to_string()).collect(),
        groups: vec![],
    })
}
pub fn available_name(base: &str, palettes: &[Palette]) -> String {
    for n in 1.. {
        let tail = if n == 1 {
            String::new()
        } else {
            format!(" {n}")
        };
        let candidate = format!(
            "{}{tail}",
            base.chars().take(64 - tail.len()).collect::<String>()
        );
        if palettes
            .iter()
            .all(|p| p.name.to_lowercase() != candidate.to_lowercase())
        {
            return candidate;
        }
    }
    unreachable!()
}
impl Default for Library {
    fn default() -> Self {
        Self {
            active: 0,
            palettes: vec![preset(PRESETS[0].0).expect("Paleta inicial")],
        }
    }
}
impl Library {
    pub fn current(&self) -> &Palette {
        &self.palettes[self.active]
    }
    pub fn current_mut(&mut self) -> &mut Palette {
        &mut self.palettes[self.active]
    }
    fn index(&self, label: &str) -> Result<usize> {
        self.palettes
            .iter()
            .position(|p| p.name == label)
            .ok_or_else(|| "Esa paleta ya no existe.".into())
    }
    pub fn validate(&self) -> Result<()> {
        if self.active >= self.palettes.len() || self.palettes.len() > 64 {
            return Err("El proyecto necesita entre 1 y 64 paletas y una paleta activa.".into());
        }
        let mut names = std::collections::HashSet::new();
        for p in &self.palettes {
            if !names.insert(name(&p.name)?.to_lowercase()) {
                return Err("Hay paletas con el mismo nombre.".into());
            }
            validate_colors(&p.colors)?;
            validate_groups(&p.groups, &p.colors)?;
        }
        Ok(())
    }
    pub fn insert(&mut self, mut bank: Palette, label: &str) -> Result<()> {
        if self.palettes.len() >= 64 {
            return Err("El proyecto admite hasta 64 paletas.".into());
        }
        bank.name = unique(label, self.palettes.iter().map(|p| p.name.as_str()))?;
        self.palettes.insert(0, bank);
        self.active = 0;
        Ok(())
    }
    pub fn create(&mut self, label: &str, template: Option<&str>) -> Result<()> {
        let bank = match template {
            Some(n) => preset(n)?,
            None => Palette {
                name: String::new(),
                colors: vec![],
                groups: vec![],
            },
        };
        self.insert(bank, label)
    }
    pub fn use_named(&mut self, label: &str) -> Result<()> {
        if let Ok(i) = self.index(label) {
            self.active = i;
            Ok(())
        } else {
            self.create(label, Some(label))?;
            self.reorder(label, None)
        }
    }
    pub fn duplicate(&mut self, source: &str, label: &str) -> Result<()> {
        let bank = self.palettes[self.index(source)?].clone();
        self.insert(bank, label)
    }
    pub fn rename(&mut self, source: &str, label: &str) -> Result<()> {
        let i = self.index(source)?;
        let name = unique(
            label,
            self.palettes
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, p)| p.name.as_str()),
        )?;
        self.palettes[i].name = name;
        Ok(())
    }
    pub fn remove(&mut self, source: &str) -> Result<()> {
        let i = self.index(source)?;
        if self.palettes.len() == 1 {
            return Err("El proyecto necesita una paleta.".into());
        }
        self.palettes.remove(i);
        self.active = if self.active == i {
            i.min(self.palettes.len() - 1)
        } else {
            self.active - usize::from(self.active > i)
        };
        Ok(())
    }
    pub fn reorder(&mut self, source: &str, before: Option<&str>) -> Result<()> {
        let current = self.current().name.clone();
        let i = self.index(source)?;
        let end = before
            .map(|name| self.index(name))
            .transpose()?
            .unwrap_or(self.palettes.len());
        let p = self.palettes.remove(i);
        self.palettes.insert(end - usize::from(i < end), p);
        self.active = self.index(&current)?;
        Ok(())
    }
    pub fn transfer_color(
        &mut self,
        source: &str,
        dest: &str,
        color: &str,
        group: Option<&str>,
    ) -> Result<()> {
        let (a, b) = (self.index(source)?, self.index(dest)?);
        if a == b {
            return self.palettes[a].move_color(color, group, None);
        }
        let color = self.palettes[a]
            .colors
            .iter()
            .find(|c| c.eq_ignore_ascii_case(color))
            .ok_or("La muestra ya no existe.")?
            .clone();
        let mut target = self.palettes[b].clone();
        target.add(&color)?;
        target.move_color(&color, group, None)?;
        self.palettes[a].remove_color(&color)?;
        self.palettes[b] = target;
        self.active = b;
        Ok(())
    }
    pub fn transfer_group(&mut self, source: &str, dest: &str, group: &str) -> Result<()> {
        let (a, b) = (self.index(source)?, self.index(dest)?);
        if a == b {
            return Err("Elegí otra paleta de destino.".into());
        }
        let i = self.palettes[a].group_index(group)?;
        let mut target = self.palettes[b].clone();
        target.set_group(None, group)?;
        let colors: Vec<_> = self.palettes[a]
            .colors
            .iter()
            .filter(|c| self.palettes[a].groups[i].contains(c))
            .cloned()
            .collect();
        for c in &colors {
            if target.groups.iter().any(|g| g.contains(c)) {
                return Err(format!(
                    "La muestra {c} ya pertenece a una categoría de «{dest}»."
                ));
            }
            target.add(c)?;
            target.move_color(c, Some(group), None)?;
        }
        self.palettes[a].groups.remove(i);
        self.palettes[a]
            .colors
            .retain(|c| !colors.iter().any(|m| m.eq_ignore_ascii_case(c)));
        self.palettes[b] = target;
        self.active = b;
        Ok(())
    }
}
pub fn validate_colors(colors: &[String]) -> Result<()> {
    if colors.len() > 256 {
        return Err("Una paleta admite hasta 256 colores.".into());
    }
    for c in colors {
        rgb(c)?;
    }
    Ok(())
}
impl Group {
    pub fn contains(&self, hex: &str) -> bool {
        self.colors.iter().any(|c| c.eq_ignore_ascii_case(hex))
    }
}
pub fn validate_groups(groups: &[Group], colors: &[String]) -> Result<()> {
    if groups.len() > 256 {
        return Err("La paleta admite hasta 256 categorías.".into());
    }
    let mut names = std::collections::HashSet::new();
    let mut claimed = std::collections::HashSet::new();
    for g in groups {
        if !names.insert(name(&g.name)?.to_lowercase()) {
            return Err("Hay categorías de color repetidas.".into());
        }
        for c in &g.colors {
            if !colors.iter().any(|v| v.eq_ignore_ascii_case(c))
                || !claimed.insert(c.to_ascii_uppercase())
            {
                return Err("Hay muestras con una categoría inválida.".into());
            }
        }
    }
    Ok(())
}
impl Palette {
    fn group_index(&self, n: &str) -> Result<usize> {
        self.groups
            .iter()
            .position(|g| g.name == n)
            .ok_or_else(|| "La categoría ya no existe.".into())
    }
    fn color_index(&self, n: &str) -> Result<usize> {
        self.colors
            .iter()
            .position(|c| c.eq_ignore_ascii_case(n))
            .ok_or_else(|| "La muestra ya no existe.".into())
    }
    pub fn set_group(&mut self, old: Option<&str>, new: &str) -> Result<()> {
        let name = unique(
            new,
            self.groups
                .iter()
                .filter(|g| Some(g.name.as_str()) != old)
                .map(|g| g.name.as_str()),
        )?;
        if let Some(old) = old {
            let i = self.group_index(old)?;
            self.groups[i].name = name;
        } else {
            if self.groups.len() >= 256 {
                return Err("La paleta admite hasta 256 categorías.".into());
            }
            self.groups.push(Group {
                name,
                colors: vec![],
            });
        }
        Ok(())
    }
    pub fn remove_group(&mut self, name: &str) -> Result<()> {
        let i = self.group_index(name)?;
        self.groups.remove(i);
        Ok(())
    }
    pub fn move_group(&mut self, n: &str, before: Option<&str>) -> Result<()> {
        let i = self.group_index(n)?;
        let to = before
            .map(|g| self.group_index(g))
            .transpose()?
            .unwrap_or(self.groups.len());
        let g = self.groups.remove(i);
        self.groups.insert(to - usize::from(i < to), g);
        Ok(())
    }
    pub fn add(&mut self, hex: &str) -> Result<()> {
        rgb(hex)?;
        if self.color_index(hex).is_err() {
            if self.colors.len() >= 256 {
                return Err("La paleta ya tiene 256 muestras.".into());
            }
            self.colors.push(hex.to_ascii_uppercase());
        }
        Ok(())
    }
    pub fn remove_color(&mut self, hex: &str) -> Result<()> {
        let i = self.color_index(hex)?;
        self.colors.remove(i);
        for g in &mut self.groups {
            g.colors.retain(|c| !c.eq_ignore_ascii_case(hex));
        }
        Ok(())
    }
    pub fn move_color(
        &mut self,
        color: &str,
        group: Option<&str>,
        before: Option<&str>,
    ) -> Result<()> {
        let dest = group.map(|n| self.group_index(n)).transpose()?;
        let i = self.color_index(color)?;
        let to = before
            .map(|c| self.color_index(c))
            .transpose()?
            .unwrap_or(self.colors.len());
        let hex = self.colors.remove(i);
        self.colors.insert(to - usize::from(i < to), hex.clone());
        for g in &mut self.groups {
            g.colors.retain(|c| !c.eq_ignore_ascii_case(&hex));
        }
        if let Some(i) = dest {
            let group = &mut self.groups[i];
            let at = before
                .and_then(|n| group.colors.iter().position(|v| v.eq_ignore_ascii_case(n)))
                .unwrap_or(group.colors.len());
            group.colors.insert(at, hex);
        }
        Ok(())
    }
}
