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
    Lasso,
    Magic,
    ColorSelect,
    Bone,
    Hand,
    Line,
    Rectangle,
    Ellipse,
    Gradient,
    Move,
}
impl Tool {
    pub const ALL: [Self; 15] = [
        Self::Pencil,
        Self::Eraser,
        Self::Line,
        Self::Rectangle,
        Self::Ellipse,
        Self::Fill,
        Self::Picker,
        Self::Select,
        Self::Lasso,
        Self::Magic,
        Self::ColorSelect,
        Self::Bone,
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
            Self::Lasso => "Q",
            Self::Magic => "W",
            Self::ColorSelect => "C",
            Self::Bone => "K",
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
            Self::Lasso => "Rodeá los píxeles a mano alzada. Al soltar se cierra el contorno.",
            Self::Magic => {
                "Arrastrá un marco o un lazo para seleccionar únicamente los píxeles pintados de la capa."
            }
            Self::ColorSelect => {
                "Tocá un color en el lienzo. La rueda ajusta la tolerancia. Opciones permite acumular muestras."
            }
            Self::Bone => {
                "Edición: clic para encadenar puntos, Enter o Esc para guardar los tramos marcados. Arrastrá un punto para ajustarlo. Pose: mové la cadena en el cuadro actual."
            }
            Self::Select => {
                "Arrastrá un marco y luego arrastrá dentro para mover sus píxeles. Las flechas ajustan un píxel."
            }
            Self::Hand => {
                "Arrastrá para desplazar el lienzo. También podés arrastrar con la rueda presionada."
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
            Self::Select => "Marco de selección",
            Self::Lasso => "Lazo",
            Self::Magic => "Selector mágico",
            Self::ColorSelect => "Selección por color",
            Self::Bone => "Huesos",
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
    Rig,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RigMode {
    #[default]
    Edit,
    Pose,
}
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Workspace {
    #[serde(default = "show_guides")]
    pub pattern_guides: bool,
    #[serde(default = "one")]
    #[schemars(range(min = 0, max = 1))]
    pub frame_number_origin: u8,
    #[serde(default)]
    pub pattern: crate::pattern::Pattern,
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
    /// Pixel mask: [x,y,width,height] or {"runs":[[y,left,right],...]}. Null clears it.
    pub region: Option<crate::selection::Area>,
    #[serde(default)]
    pub selection_shape: crate::selection::Shape,
    #[serde(default)]
    pub selection_combine: crate::selection::Combine,
    #[serde(default)]
    pub tolerance: u8,
    /// Structure editing or per-frame posing.
    #[serde(default)]
    pub rig_mode: RigMode,
    /// Selected segment in the active layer.
    #[serde(default)]
    pub active_bone: Option<String>,
    #[serde(default)]
    pub active_joint: Option<crate::rig::Joint>,
    /// Named group to receive raster edits on this frame and layer.
    pub edit_bone: Option<String>,
    #[serde(default)]
    pub ik_mode: bool,
    #[serde(default = "default_ik_links")]
    pub ik_links: usize,
    pub tab: Tab,
    pub playing: bool,
    pub preview_running: bool,
}
fn show_guides() -> bool {
    true
}
fn one() -> u8 {
    1
}
fn default_ik_links() -> usize {
    2
}
impl Default for Workspace {
    fn default() -> Self {
        Self {
            pattern_guides: true,
            frame_number_origin: 1,
            pattern: Default::default(),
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
            selection_shape: Default::default(),
            selection_combine: Default::default(),
            tolerance: 18,
            edit_bone: None,
            rig_mode: RigMode::Edit,
            active_bone: None,
            active_joint: None,
            ik_mode: false,
            ik_links: default_ik_links(),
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
            if k == "pattern"
                && let Some(fields) = v.as_object()
            {
                for (field, value) in fields {
                    full[k][field] = value.clone();
                }
            } else {
                full[k] = v.clone();
            }
        }
        let next: Self = serde_json::from_value(full).map_err(|e| e.to_string())?;
        next.pattern.validate()?;
        if next.frame_number_origin > 1 {
            return Err("La numeración empieza en 0 o en 1.".into());
        }
        if next.pan.iter().any(|v| !v.is_finite()) {
            return Err("El desplazamiento del lienzo es inválido.".into());
        }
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
        if !(2..=64).contains(&next.ik_links)
            || next.tolerance > 100
            || next
                .region
                .as_ref()
                .is_some_and(|a| !a.valid(width, height))
        {
            return Err("Máscara o tolerancia fuera de rango.".into());
        }
        if !(1..=8).contains(&next.size) || next.zoom > 48 || next.onion_alpha > 100 {
            return Err("El pincel admite 1–8 px, el zoom 0–48 y la intensidad 0–100.".into());
        }
        *self = next;
        Ok(())
    }
}
