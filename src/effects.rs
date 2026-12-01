use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Blend {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Add,
}
impl Blend {
    pub const ALL: [Self; 5] = [
        Self::Normal,
        Self::Multiply,
        Self::Screen,
        Self::Overlay,
        Self::Add,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Multiply => "Multiplicar",
            Self::Screen => "Trama",
            Self::Overlay => "Superponer",
            Self::Add => "Suma",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Effects {
    #[schemars(range(min=-180,max=180))]
    pub hue: i16,
    #[schemars(range(min = 0, max = 200))]
    pub saturation: u16,
    #[schemars(range(min=-100,max=100))]
    pub brightness: i16,
    #[schemars(range(min=-100,max=100))]
    pub contrast: i16,
    pub blend: Blend,
}
impl Default for Effects {
    fn default() -> Self {
        Self {
            hue: 0,
            saturation: 100,
            brightness: 0,
            contrast: 0,
            blend: Blend::Normal,
        }
    }
}
impl Effects {
    pub fn valid(self) -> bool {
        self.hue.unsigned_abs() <= 180
            && self.saturation <= 200
            && self.brightness.unsigned_abs() <= 100
            && self.contrast.unsigned_abs() <= 100
    }
    pub fn color(self, src: &[u8]) -> [u8; 3] {
        if self.hue == 0 && self.saturation == 100 && self.brightness == 0 && self.contrast == 0 {
            return [src[0], src[1], src[2]];
        }
        let [r, g, b] = [src[0], src[1], src[2]].map(|v| f32::from(v) / 255.);
        let min = r.min(g).min(b);
        let value = r.max(g).max(b);
        let d = value - min;
        let hue = if d == 0. {
            0.
        } else if value == r {
            (g - b) / d
        } else if value == g {
            2. + (b - r) / d
        } else {
            4. + (r - g) / d
        };
        let hue = (hue + f32::from(self.hue) / 60.).rem_euclid(6.);
        let saturation = if value == 0. {
            0.
        } else {
            (d / value * f32::from(self.saturation) / 100.).min(1.)
        };
        let chroma = value * saturation;
        let x = chroma * (1. - (hue.rem_euclid(2.) - 1.).abs());
        let rgb = match hue as u8 {
            0 => [chroma, x, 0.],
            1 => [x, chroma, 0.],
            2 => [0., chroma, x],
            3 => [0., x, chroma],
            4 => [x, 0., chroma],
            _ => [chroma, 0., x],
        };
        rgb.map(|v| {
            let base = v + value - chroma;
            let c = f32::from(self.contrast) / 100.;
            let contrast = if c < 0. {
                1. + c
            } else {
                1. / (1. - c).max(0.001)
            };
            (((base - 0.5) * contrast + 0.5 + f32::from(self.brightness) / 100.).clamp(0., 1.)
                * 255.)
                .round() as u8
        })
    }
}
// Straight-alpha source-over, with blend color weighted by the backdrop's coverage.
pub fn over(dst: &mut [u8], rgb: [u8; 3], alpha: u8, mode: Blend) {
    let a = u32::from(alpha);
    if a == 0 {
        return;
    }
    let backdrop = u32::from(dst[3]);
    let b = backdrop * (255 - a);
    let weight = a * 255 + b;
    for i in 0..3 {
        let s = u32::from(rgb[i]);
        let d = u32::from(dst[i]);
        let mix = match mode {
            Blend::Normal => s,
            Blend::Multiply => (d * s + 127) / 255,
            Blend::Screen => 255 - ((255 - d) * (255 - s) + 127) / 255,
            Blend::Overlay if d < 128 => (2 * d * s + 127) / 255,
            Blend::Overlay => 255 - (2 * (255 - d) * (255 - s) + 127) / 255,
            Blend::Add => (s + d).min(255),
        };
        let source = (s * (255 - backdrop) + mix * backdrop + 127) / 255;
        dst[i] = ((source * a * 255 + d * b + weight / 2) / weight) as u8;
    }
    dst[3] = ((weight + 127) / 255) as u8;
}
