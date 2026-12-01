use crate::{
    pixels::{self, Ink},
    project::{Result, rgb},
    selection::{self, Area},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Axes {
    #[default]
    Off,
    X,
    Y,
    Both,
}
impl Axes {
    pub fn x(self) -> bool {
        matches!(self, Self::X | Self::Both)
    }
    pub fn y(self) -> bool {
        matches!(self, Self::Y | Self::Both)
    }
    pub fn extent(self) -> [i32; 2] {
        [self.x() as i32, self.y() as i32]
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Pattern {
    pub tile: Axes,
    pub mirror: Axes,
    /// Number of rotational copies: 1, 2, 4, or 8.
    pub radial: u8,
    /// Twice the pivot coordinates in pixels. Null centers on the sprite.
    pub center: Option<[i32; 2]>,
}
impl Default for Pattern {
    fn default() -> Self {
        Self {
            tile: Axes::Off,
            mirror: Axes::Off,
            radial: 1,
            center: None,
        }
    }
}
impl Pattern {
    pub fn validate(self) -> Result<()> {
        if !matches!(self.radial, 1 | 2 | 4 | 8)
            || self
                .center
                .is_some_and(|p| p.into_iter().any(|v| !(0..=254).contains(&v)))
        {
            return Err(
                "La simetría admite 1, 2, 4 u 8 sectores y un centro dentro del lienzo.".into(),
            );
        }
        Ok(())
    }
    pub fn center2(self, w: u32, h: u32) -> [i32; 2] {
        let dims = [w as i32 - 1, h as i32 - 1];
        let c = self.center.unwrap_or(dims);
        [c[0].clamp(0, 2 * dims[0]), c[1].clamp(0, 2 * dims[1])]
    }
    pub fn inside(self, p: [i32; 2], w: u32, h: u32) -> bool {
        let e = self.tile.extent();
        let dims = [w as i32, h as i32];
        (0..2).all(|i| (-e[i] * dims[i]..(1 + e[i]) * dims[i]).contains(&p[i]))
    }
    pub fn wrap(self, mut p: [i32; 2], w: u32, h: u32) -> Option<[i32; 2]> {
        for (i, (repeat, n)) in [(self.tile.x(), w as i32), (self.tile.y(), h as i32)]
            .into_iter()
            .enumerate()
        {
            if repeat {
                p[i] = p[i].rem_euclid(n);
            } else if !(0..n).contains(&p[i]) {
                return None;
            }
        }
        Some(p)
    }
    fn orbit(self, p: [i32; 2], w: u32, h: u32, mut visit: impl FnMut([i32; 2])) {
        let center = self.center2(w, h).map(|x| x as f64 / 2.);
        let vector = [f64::from(p[0]) - center[0], f64::from(p[1]) - center[1]];
        for f in 0..=u8::from(self.mirror.x()) {
            for g in 0..=u8::from(self.mirror.y()) {
                let x = if f == 1 { -vector[0] } else { vector[0] };
                let y = if g == 1 { -vector[1] } else { vector[1] };
                for k in 0..self.radial {
                    let (sin, cos) = match k * 8 / self.radial {
                        0 => (0., 1.),
                        2 => (1., 0.),
                        4 => (0., -1.),
                        6 => (-1., 0.),
                        n => (std::f64::consts::FRAC_PI_4 * f64::from(n)).sin_cos(),
                    };
                    visit([
                        (center[0] + x * cos - y * sin).round() as i32,
                        (center[1] + x * sin + y * cos).round() as i32,
                    ]);
                }
            }
        }
    }
    /// Wrap before reflection so a stroke produces identical pixels from every visible tile.
    pub fn images(self, p: [i32; 2], w: u32, h: u32, mut visit: impl FnMut([i32; 2])) {
        if let Some(base) = self.wrap(p, w, h) {
            self.orbit(base, w, h, |v| {
                if let Some(q) = self.wrap(v, w, h) {
                    visit(q);
                }
            });
        }
    }
    pub fn gradient_point(
        self,
        p: [i32; 2],
        w: u32,
        h: u32,
        from: [i32; 2],
        to: [i32; 2],
    ) -> [i32; 2] {
        if self == Self::default() {
            return p;
        }
        let mid = [(from[0] + to[0]) as f64 / 2., (from[1] + to[1]) as f64 / 2.];
        let mut best = (i64::MAX, [i32::MAX; 2]);
        self.orbit(p, w, h, |mut q| {
            for (i, (repeat, n)) in [(self.tile.x(), w as i32), (self.tile.y(), h as i32)]
                .into_iter()
                .enumerate()
            {
                if repeat {
                    q[i] += ((mid[i] - q[i] as f64) / n as f64).round() as i32 * n;
                }
            }
            let ds = (0..2)
                .map(|i| i64::from(2 * q[i] - from[i] - to[i]).pow(2))
                .sum();
            best = best.min((ds, q));
        });
        best.1
    }
    pub fn selection_shape(
        self,
        shape: selection::Shape,
        pts: &[[i32; 2]],
        w: u32,
        h: u32,
    ) -> Result<Area> {
        if pts
            .iter()
            .all(|&[x, y]| (0..w as i32).contains(&x) && (0..h as i32).contains(&y))
        {
            return selection::outline(shape, pts, w, h);
        }
        if pts.iter().any(|&p| !self.inside(p, w, h)) {
            return Err("El gesto sale del mosaico.".into());
        }
        let [ex, ey] = self.tile.extent();
        let ext_w = (1 + 2 * ex as u32) * w;
        let ext_h = (1 + 2 * ey as u32) * h;
        let points: Vec<_> = pts
            .iter()
            .map(|&[x, y]| [x + ex * w as i32, y + ey * h as i32])
            .collect();
        let full = selection::outline(shape, &points, ext_w, ext_h)?;
        Ok(Area::from_fn(w, h, |x, y| {
            (0..=2 * ey as u32).any(|j| (0..=2 * ex as u32).any(|i| full.has(x + i * w, y + j * h)))
        }))
    }
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stroke {
    pub pattern: Pattern,
    pub tool: Ink,
    pub size: u8,
    pub color: String,
    pub points: Vec<[i32; 2]>,
    #[serde(default)]
    pub pixel_perfect: bool,
    pub region: Option<Area>,
}
impl Stroke {
    pub fn draw(&self, bytes: &mut [u8], w: u32, h: u32) -> Result<()> {
        self.pattern.brush(
            bytes,
            w,
            h,
            self.tool,
            self.size,
            &self.points,
            rgb(&self.color)?,
            self.pixel_perfect,
            self.region.as_ref(),
        )
    }
}
impl Pattern {
    #[allow(clippy::too_many_arguments)]
    pub fn brush(
        self,
        bytes: &mut [u8],
        w: u32,
        h: u32,
        ink: Ink,
        size: u8,
        points: &[[i32; 2]],
        mut color: [u8; 4],
        perfect: bool,
        area: Option<&Area>,
    ) -> Result<()> {
        if self == Self::default() {
            return pixels::brush(bytes, w, h, ink, size, points, color, perfect, area);
        }
        self.validate()?;
        if points.is_empty()
            || points.len() > 32768
            || !(1..=8).contains(&size)
            || points.iter().any(|&p| !self.inside(p, w, h))
            || area.is_some_and(|a| !a.valid(w, h))
        {
            return Err("Revisá el trazo, la máscara y los límites del mosaico.".into());
        }
        let within = |[x, y]: [i32; 2]| area.is_none_or(|a| a.has(x as u32, y as u32));
        let offset = |[x, y]: [i32; 2]| ((y as u32 * w + x as u32) * 4) as usize;
        if ink == Ink::Fill {
            let mut seeds = Vec::new();
            self.images(points[0], w, h, |p| {
                if within(p) && !seeds.contains(&p) {
                    seeds.push(p);
                }
            });
            let source = bytes.to_vec();
            let mut visited = vec![false; (w * h) as usize];
            for p in seeds {
                let start = offset(p);
                let paint = &source[start..start + 4];
                if paint == color {
                    continue;
                }
                let mut todo = vec![p];
                while let Some(q) = todo.pop() {
                    let i = offset(q);
                    if visited[i / 4] || !within(q) || source[i..i + 4] != *paint {
                        continue;
                    }
                    visited[i / 4] = true;
                    bytes[i..i + 4].copy_from_slice(&color);
                    let [x, y] = q;
                    todo.extend(
                        [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]]
                            .into_iter()
                            .filter_map(|v| self.wrap(v, w, h)),
                    );
                }
            }
            return Ok(());
        }
        if ink == Ink::Eraser {
            color = [0; 4];
        }
        let mut stamped = vec![false; (w * h) as usize];
        let start = (1 - size as i32) / 2;
        let mut stamp = |x: i32, y: i32| {
            for dy in start..start + size as i32 {
                for dx in start..start + size as i32 {
                    let Some(base) = self.wrap([x + dx, y + dy], w, h) else {
                        continue;
                    };
                    if std::mem::replace(&mut stamped[offset(base) / 4], true) {
                        continue;
                    }
                    self.images(base, w, h, |q| {
                        if within(q) {
                            let i = offset(q);
                            bytes[i..i + 4].copy_from_slice(&color);
                        }
                    });
                }
            }
        };
        if perfect && size == 1 && matches!(ink, Ink::Pencil | Ink::Eraser) {
            for [x, y] in pixels::perfect(points) {
                stamp(x, y);
            }
        } else {
            pixels::plot(ink, points, stamp);
        }
        Ok(())
    }
}
