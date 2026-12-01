use crate::project::{DEFAULT_PALETTE, Result, name, rgb};
use serde::{Deserialize, Serialize};
pub const PRESETS: &[(&str, &[&str])] = &[
    ("Bosque de Ámbar", &DEFAULT_PALETTE),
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
pub struct Palette {
    pub name: String,
    pub colors: Vec<String>,
}
pub fn validate_colors(colors: &[String]) -> Result<()> {
    if colors.is_empty() || colors.len() > 64 {
        return Err("Una paleta admite entre 1 y 64 colores.".into());
    }
    for c in colors {
        rgb(c)?;
    }
    Ok(())
}
pub fn save(banks: &mut Vec<Palette>, label: &str, colors: &[String]) -> Result<()> {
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
        colors: colors.to_vec(),
    });
    Ok(())
}
pub fn lookup(banks: &[Palette], label: &str) -> Result<Vec<String>> {
    if let Some(p) = banks.iter().find(|p| p.name == label) {
        return Ok(p.colors.clone());
    }
    PRESETS
        .iter()
        .find(|(n, _)| *n == label)
        .map(|(_, c)| c.iter().map(|v| v.to_string()).collect())
        .ok_or_else(|| "No se encontró la paleta.".into())
}
