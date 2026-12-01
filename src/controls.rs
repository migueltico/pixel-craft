use crate::workspace::Tool;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Binding {
    Active,
    Disabled,
    Tool(Tool),
}
impl Binding {
    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "Herramienta activa",
            Self::Disabled => "Sin acción",
            Self::Tool(tool) => tool.label(),
        }
    }
    pub fn resolve(self, active: Tool) -> Option<Tool> {
        match self {
            Self::Active => Some(active),
            Self::Disabled => None,
            Self::Tool(t) => Some(t),
        }
    }
}
/// Each row contains left, right and middle buttons. The row index is Ctrl=1, Shift=2, Alt=4, combined by addition.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct Bindings(pub [[Binding; 3]; 8]);
impl Default for Bindings {
    fn default() -> Self {
        use Binding::{Active, Disabled, Tool as Use};
        let mut rows = [[Disabled; 3]; 8];
        rows[0] = [Active, Use(Tool::Eraser), Use(Tool::Hand)];
        rows[1] = [Use(Tool::Picker), Use(Tool::Picker), Use(Tool::Hand)];
        rows[2] = [Use(Tool::Line), Disabled, Use(Tool::Hand)];
        rows[4] = [Use(Tool::Picker), Disabled, Use(Tool::Hand)];
        Self(rows)
    }
}
pub const MODIFIERS: [&str; 8] = [
    "Sin modificador",
    "Ctrl",
    "Mayús",
    "Ctrl + Mayús",
    "Alt",
    "Ctrl + Alt",
    "Mayús + Alt",
    "Ctrl + Mayús + Alt",
];
pub const BUTTONS: [&str; 3] = ["Clic izquierdo", "Clic derecho", "Clic central"];
impl Bindings {
    pub fn hint(&self, tool: Tool) -> String {
        let mut names = Vec::new();
        for (row, actions) in self.0.iter().enumerate() {
            for (i, action) in actions.iter().enumerate() {
                if *action == Binding::Tool(tool) && (tool != Tool::Hand || row == 0) {
                    names.push(if row == 0 {
                        BUTTONS[i].to_owned()
                    } else {
                        format!("{} + {}", MODIFIERS[row], BUTTONS[i].to_lowercase())
                    });
                }
            }
        }
        if names.is_empty() {
            String::new()
        } else {
            format!("\n{}", names.join(" · "))
        }
    }
}
