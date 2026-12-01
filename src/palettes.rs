use crate::project::{DEFAULT_PALETTE, Project, Result, name, rgb, unique};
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
pub fn validate_colors(colors: &[String]) -> Result<()> {
    if colors.is_empty() || colors.len() > 256 {
        return Err("Una paleta admite entre 1 y 256 colores.".into());
    }
    for c in colors {
        rgb(c)?;
    }
    Ok(())
}
pub fn save(
    banks: &mut Vec<Palette>,
    label: &str,
    colors: &[String],
    groups: &[Group],
) -> Result<()> {
    let label = name(label)?;
    let eq = |n: &str| n.to_lowercase() == label.to_lowercase();
    if PRESETS.iter().any(|(n, _)| eq(n)) || banks.iter().any(|p| eq(&p.name)) {
        return Err("Elegí un nombre de paleta distinto.".into());
    }
    if banks.len() >= 32 {
        return Err("El proyecto admite hasta 32 paletas propias.".into());
    }
    validate_colors(colors)?;
    banks.push(Palette {
        name: label,
        groups: groups.to_vec(),
        colors: colors.to_vec(),
    });
    Ok(())
}
pub fn lookup(banks: &[Palette], label: &str) -> Result<Palette> {
    if let Some(p) = banks.iter().find(|p| p.name == label) {
        return Ok(p.clone());
    }
    PRESETS
        .iter()
        .find(|(n, _)| *n == label)
        .map(|(n, c)| Palette {
            name: (*n).into(),
            groups: vec![],
            colors: c.iter().map(|v| v.to_string()).collect(),
        })
        .ok_or_else(|| "No se encontró la paleta.".into())
}
pub fn validate_groups(groups: &[Group], colors: &[String]) -> Result<()> {
    if groups.len() > 256 {
        return Err("La paleta admite hasta 256 categorías.".into());
    }
    let mut names = std::collections::HashSet::new();
    let mut claimed = std::collections::HashSet::new();
    for group in groups {
        if !names.insert(name(&group.name)?.to_lowercase()) {
            return Err("Hay categorías de color repetidas.".into());
        }
        for hex in &group.colors {
            if !colors.iter().any(|c| c.eq_ignore_ascii_case(hex))
                || !claimed.insert(hex.to_ascii_uppercase())
            {
                return Err("Hay muestras con una categoría inválida.".into());
            }
        }
    }
    Ok(())
}
pub fn group(p: &mut Project, old: Option<&str>, new: &str) -> Result<()> {
    let name = unique(
        new,
        p.palette_groups
            .iter()
            .filter(|g| Some(g.name.as_str()) != old)
            .map(|g| g.name.as_str()),
    )?;
    if let Some(old) = old {
        p.palette_groups
            .iter_mut()
            .find(|g| g.name == old)
            .ok_or("La categoría ya no existe.")?
            .name = name;
    } else {
        p.palette_groups.push(Group {
            name,
            colors: vec![],
        });
    }
    Ok(())
}
pub fn remove_group(p: &mut Project, name: &str) -> Result<()> {
    let i = p
        .palette_groups
        .iter()
        .position(|g| g.name == name)
        .ok_or("La categoría ya no existe.")?;
    p.palette_groups.remove(i);
    Ok(())
}
pub fn move_group(p: &mut Project, name: &str, before: Option<&str>) -> Result<()> {
    let idx = |n: &str| {
        p.palette_groups
            .iter()
            .position(|g| g.name == n)
            .ok_or("La categoría ya no existe.")
    };
    let from = idx(name)?;
    let to = before
        .map(idx)
        .transpose()?
        .unwrap_or(p.palette_groups.len());
    let item = p.palette_groups.remove(from);
    p.palette_groups.insert(to - usize::from(from < to), item);
    Ok(())
}
pub fn remove_swatch(p: &mut Project, color: &str) -> Result<()> {
    if p.palette.len() <= 1 {
        return Err("La paleta necesita al menos una muestra.".into());
    }
    let at = p
        .palette
        .iter()
        .position(|c| c.eq_ignore_ascii_case(color))
        .ok_or("La muestra ya no existe.")?;
    p.palette.remove(at);
    for g in &mut p.palette_groups {
        g.colors.retain(|c| !c.eq_ignore_ascii_case(color));
    }
    Ok(())
}
pub fn move_swatch(
    p: &mut Project,
    color: &str,
    group: Option<&str>,
    before: Option<&str>,
) -> Result<()> {
    let dest = group
        .map(|n| {
            p.palette_groups
                .iter()
                .position(|g| g.name == n)
                .ok_or("La categoría ya no existe.")
        })
        .transpose()?;
    let index = |hex: &str| {
        p.palette
            .iter()
            .position(|c| c.eq_ignore_ascii_case(hex))
            .ok_or("La muestra ya no existe.")
    };
    let from = index(color)?;
    let to = before.map(index).transpose()?.unwrap_or(p.palette.len());
    let color = p.palette.remove(from);
    p.palette.insert(to - usize::from(from < to), color.clone());
    for g in &mut p.palette_groups {
        g.colors.retain(|c| !c.eq_ignore_ascii_case(&color));
    }
    if let Some(i) = dest {
        p.palette_groups[i].colors.push(color);
    }
    Ok(())
}
