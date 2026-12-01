use super::*;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Cap {
    #[default]
    Round,
    Flat,
    Square,
    Ellipse,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Influence {
    #[schemars(range(min = 0, max = 64))]
    pub head: u8,
    #[schemars(range(min = 0, max = 64))]
    pub tip: u8,
    #[serde(default)]
    pub cap: Cap,
}
impl Default for Influence {
    fn default() -> Self {
        Self::uniform(4)
    }
}
impl Influence {
    pub fn uniform(r: u8) -> Self {
        Self {
            head: r,
            tip: r,
            cap: Cap::Round,
        }
    }
    pub fn valid(self) -> bool {
        self.head <= 64 && self.tip <= 64
    }
    pub fn legacy_reach(self) -> u8 {
        self.head.max(self.tip).clamp(1, 32)
    }
    pub fn contains(self, p: [i32; 2], a: [i32; 2], b: [i32; 2]) -> bool {
        let [x, y] = [f64::from(p[0] - a[0]), f64::from(p[1] - a[1])];
        let [dx, dy] = [f64::from(b[0] - a[0]), f64::from(b[1] - a[1])];
        let len = dx.hypot(dy);
        let (ra, rb) = (f64::from(self.head), f64::from(self.tip));
        if len == 0. {
            return x.hypot(y) <= ra.max(rb);
        }
        let along = (x * dx + y * dy) / len;
        let across = (x * dy - y * dx).abs() / len;
        let dr = rb - ra;
        match self.cap {
            Cap::Round => {
                let aa = len * len - dr * dr;
                let t = if aa > 0. {
                    ((along * len + ra * dr) / aa).clamp(0., 1.)
                } else if rb > ra {
                    1.
                } else {
                    0.
                };
                (along - len * t).hypot(across) <= ra + dr * t + 1e-8
            }
            Cap::Flat | Cap::Square => {
                let (lo, hi) = if self.cap == Cap::Square {
                    (-ra, len + rb)
                } else {
                    (0., len)
                };
                along >= lo - 1e-8
                    && along <= hi + 1e-8
                    && across <= ra + dr * (along / len).clamp(0., 1.) + 1e-8
            }
            Cap::Ellipse => {
                let t = (along + ra) / (len + ra + rb);
                (0. ..=1.).contains(&t)
                    && across <= (ra + dr * t) * (4. * t * (1. - t)).sqrt() + 1e-8
            }
        }
    }
    pub fn split(self, t: f32) -> (Self, Self) {
        let middle =
            (f32::from(self.head) + (f32::from(self.tip) - f32::from(self.head)) * t).round() as u8;
        (
            Self {
                tip: middle,
                ..self
            },
            Self {
                head: middle,
                ..self
            },
        )
    }
}
