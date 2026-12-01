use crate::project::{Result, rgb};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    Pencil,
    Eraser,
    Fill,
    Picker,
    Select,
    Hand,
    Line,
    Rectangle,
    Ellipse,
    Gradient,
    Move,
}
impl Tool {
    pub const ALL: [Self; 11] = [
        Self::Pencil,
        Self::Eraser,
        Self::Line,
        Self::Rectangle,
        Self::Ellipse,
        Self::Fill,
        Self::Picker,
        Self::Select,
        Self::Hand,
        Self::Gradient,
        Self::Move,
    ];
    pub fn shortcut(self) -> &'static str {
        match self {
            Self::Gradient => "D",
            Self::Move => "V",
            Self::Pencil => "B",
            Self::Eraser => "E",
            Self::Line => "L",
            Self::Rectangle => "R",
            Self::Ellipse => "U",
            Self::Fill => "F",
            Self::Picker => "I",
            Self::Select => "M",
            Self::Hand => "H",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Gradient => {
                "Arrastrá desde el color principal al secundario. Rellena la selección o toda la capa."
            }
            Self::Move => {
                "Arrastrá el contenido de la capa activa o los píxeles seleccionados para cambiar su posición."
            }
            Self::Pencil => {
                "Arrastrá para pintar en la capa activa con el color y el tamaño elegidos."
            }
            Self::Eraser => "Arrastrá para volver transparentes los píxeles de la capa activa.",
            Self::Line => {
                "Arrastrá entre dos puntos para trazar una recta. Al soltar se aplica el trazo."
            }
            Self::Rectangle => {
                "Arrastrá de una esquina a la opuesta para dibujar un contorno rectangular."
            }
            Self::Ellipse => {
                "Arrastrá para delimitar el óvalo. Un marco cuadrado produce un círculo."
            }
            Self::Fill => "Pintá una zona conectada del mismo color en la capa activa.",
            Self::Picker => "Tomá el color visible de un píxel, incluida la mezcla de las capas.",
            Self::Select => {
                "Arrastrá un marco y luego arrastrá dentro para mover sus píxeles. Las flechas ajustan un píxel."
            }
            Self::Hand => {
                "Arrastrá para recorrer el lienzo ampliado y ver los píxeles de sus bordes."
            }
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Gradient => "Degradado",
            Self::Move => "Mover",
            Self::Pencil => "Lápiz",
            Self::Eraser => "Borrador",
            Self::Fill => "Relleno",
            Self::Picker => "Cuentagotas",
            Self::Select => "Seleccionar y mover",
            Self::Hand => "Mano",
            Self::Line => "Línea",
            Self::Rectangle => "Rectángulo",
            Self::Ellipse => "Elipse",
        }
    }
}
#[derive(Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Tab {
    #[serde(alias = "guide")]
    Animation,
    #[serde(alias = "precision")]
    Drawing,
    Onion,
}
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Workspace {
    #[serde(default)]
    pub bindings: crate::controls::Bindings,
    pub tool: Tool,
    pub pixel_perfect: bool,
    pub secondary: String,
    #[schemars(range(min = 2, max = 64))]
    pub gradient_steps: u8,
    pub dither: bool,
    pub onion_mode: crate::onion::OnionMode,
    pub onion_front: bool,
    pub onion_layer_only: bool,
    pub onion_wrap: bool,
    #[schemars(range(min = 0, max = 8))]
    pub onion_previous: u8,
    #[schemars(range(min = 0, max = 8))]
    pub onion_next_count: u8,
    pub tint_previous: String,
    pub tint_next: String,
    /// Name of the tag to loop, or null to play the whole animation.
    pub active_tag: Option<String>,
    pub color: String,
    #[schemars(range(min = 1, max = 8))]
    pub size: u8,
    pub grid: bool,
    pub onion: bool,
    pub onion_next: bool,
    #[schemars(range(min = 0, max = 100))]
    pub onion_alpha: u8,
    /// Zero selects fit-to-window. Manual integer zoom ranges from 1 to 48.
    #[schemars(range(min = 0, max = 48))]
    pub zoom: u8,
    /// Pan offset in logical screen units from the center of the workspace.
    pub pan: [f32; 2],
    /// Active rectangular selection [x,y,width,height], or null to clear.
    pub region: Option<[u32; 4]>,
    pub tab: Tab,
    pub playing: bool,
    pub preview_running: bool,
}
impl Default for Workspace {
    fn default() -> Self {
        Self {
            bindings: Default::default(),
            tool: Tool::Pencil,
            pixel_perfect: false,
            secondary: "#FFE5AC".into(),
            gradient_steps: 8,
            dither: false,
            onion_mode: Default::default(),
            onion_front: false,
            onion_layer_only: false,
            onion_wrap: false,
            onion_previous: 1,
            onion_next_count: 1,
            tint_previous: "#FF963D".into(),
            tint_next: "#78A7FA".into(),
            active_tag: None,
            color: crate::project::DEFAULT_PALETTE[4].into(),
            size: 1,
            grid: false,
            onion: false,
            onion_next: false,
            onion_alpha: 33,
            zoom: 0,
            pan: [0., 0.],
            region: None,
            tab: Tab::Animation,
            playing: false,
            preview_running: true,
        }
    }
}
impl Workspace {
    pub fn patch(&mut self, patch: serde_json::Value, width: u32, height: u32) -> Result<()> {
        let mut full = serde_json::to_value(&*self).map_err(|e| e.to_string())?;
        for (k, v) in patch
            .as_object()
            .ok_or("Se espera un objeto de propiedades.")?
        {
            full[k] = v.clone();
        }
        let next: Self = serde_json::from_value(full).map_err(|e| e.to_string())?;
        for color in [
            &next.color,
            &next.secondary,
            &next.tint_previous,
            &next.tint_next,
        ] {
            rgb(color)?;
        }
        if next.onion_previous > 8
            || next.onion_next_count > 8
            || !(2..=64).contains(&next.gradient_steps)
        {
            return Err(
                "La cebolla admite hasta 8 cuadros por lado y el degradado de 2 a 64 niveles."
                    .into(),
            );
        }
        if next.region.is_some_and(|[x, y, w, h]| {
            w == 0 || h == 0 || x >= width || y >= height || w > width - x || h > height - y
        }) {
            return Err("La selección rectangular sale del personaje activo.".into());
        }
        if !(1..=8).contains(&next.size) || next.zoom > 48 || next.onion_alpha > 100 {
            return Err("El pincel admite 1–8 px, el zoom 0–48 y la intensidad 0–100.".into());
        }
        *self = next;
        Ok(())
    }
}
