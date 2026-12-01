use crate::project::{Result, rgb};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A legacy rectangle [x,y,width,height] or sorted inclusive [y,left,right] spans.
/// An empty span list means an active selection containing zero pixels.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum Area {
    Rect([u32; 4]),
    Pixels { runs: Vec<[u32; 3]> },
}
impl From<[u32; 4]> for Area {
    fn from(r: [u32; 4]) -> Self {
        Self::Rect(r)
    }
}
impl Area {
    pub fn valid(&self, w: u32, h: u32) -> bool {
        match self {
            Self::Rect([x, y, a, b]) => {
                *x < w && *y < h && *a > 0 && *b > 0 && *a <= w - x && *b <= h - y
            }
            Self::Pixels { runs } => {
                runs.len() <= (w * h) as usize
                    && runs.iter().all(|&[y, l, r]| y < h && l <= r && r < w)
                    && runs
                        .windows(2)
                        .all(|p| p[0][0] < p[1][0] || (p[0][0] == p[1][0] && p[0][2] < p[1][1]))
            }
        }
    }
    pub fn has(&self, x: u32, y: u32) -> bool {
        match self {
            Self::Rect([l, t, w, h]) => x >= *l && y >= *t && x - l < *w && y - t < *h,
            Self::Pixels { runs } => {
                let n = runs.partition_point(|&[row, _, end]| row < y || (row == y && end < x));
                runs.get(n)
                    .is_some_and(|&[row, left, _]| row == y && left <= x)
            }
        }
    }
    pub fn count(&self) -> u32 {
        match self {
            Self::Rect([_, _, w, h]) => w * h,
            Self::Pixels { runs } => runs.iter().map(|r| r[2] - r[1] + 1).sum(),
        }
    }
    pub fn bounds(&self) -> Option<[u32; 4]> {
        match self {
            Self::Rect(r) => Some(*r),
            Self::Pixels { runs } => {
                let top = runs.first()?[0];
                let bottom = runs.last()?[0];
                let left = runs.iter().map(|r| r[1]).min()?;
                let right = runs.iter().map(|r| r[2]).max()?;
                Some([left, top, right - left + 1, bottom - top + 1])
            }
        }
    }
    pub fn from_fn(w: u32, h: u32, mut keep: impl FnMut(u32, u32) -> bool) -> Self {
        let mut runs = Vec::new();
        for y in 0..h {
            let mut start = None;
            for x in 0..=w {
                if x < w && keep(x, y) {
                    start.get_or_insert(x);
                } else if let Some(l) = start.take() {
                    runs.push([y, l, x - 1]);
                }
            }
        }
        Self::Pixels { runs }
    }
    pub fn shifted(&self, w: u32, h: u32, dx: i32, dy: i32, flip: bool) -> Self {
        let Some([left, _, width, _]) = self.bounds() else {
            return self.clone();
        };
        Self::from_fn(w, h, |x, y| {
            let mut x = x as i32 - dx;
            let y = y as i32 - dy;
            if flip {
                x = (2 * left + width - 1) as i32 - x;
            }
            x >= 0 && y >= 0 && self.has(x as u32, y as u32)
        })
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    #[default]
    Rectangle,
    Ellipse,
    Lasso,
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Combine {
    #[default]
    Replace,
    Add,
    Subtract,
    Intersect,
}
#[derive(Clone, Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Query {
    /// Optional rectangle or exact spans limiting the search.
    pub area: Option<Area>,
    pub shape: Shape,
    /// Rectangle and ellipse use two corners. A lasso closes its stroke automatically.
    pub points: Vec<[i32; 2]>,
    pub painted_only: bool,
    /// Any sample may match. Fully transparent pixels are excluded when filtering.
    pub colors: Vec<String>,
    #[schemars(range(min = 0, max = 100))]
    pub tolerance: u8,
    pub combine: Combine,
}
fn color_match(pixel: [u8; 3], sample: [u8; 4], tolerance: u8) -> bool {
    if tolerance == 0 {
        return pixel == sample[..3];
    }
    // A cylindrical hue distance keeps light and dark shades related. Neutral colors
    // have no hue; chroma and value still distinguish them near the gray axis.
    fn components([r, g, b]: [u8; 3]) -> [f32; 3] {
        let [r, g, b] = [r, g, b].map(|v| f32::from(v) / 255.);
        let high = r.max(g).max(b);
        let low = r.min(g).min(b);
        let d = high - low;
        let hue = if d == 0. {
            0.
        } else if high == r {
            ((g - b) / d).rem_euclid(6.)
        } else if high == g {
            (b - r) / d + 2.
        } else {
            (r - g) / d + 4.
        };
        [hue, if high > 0. { d / high } else { 0. }, high]
    }
    let [h, s, v] = components(pixel);
    let [h2, s2, v2] = components([sample[0], sample[1], sample[2]]);
    let delta = (h - h2).abs();
    let hue = delta.min(6. - delta) / 3. * s.min(s2);
    let distance = (hue * 1.8)
        .max((s - s2).abs() * 0.42)
        .max((v - v2).abs() * 0.40)
        .min(1.);
    distance <= f32::from(tolerance) / 100.
}
pub fn outline(shape: Shape, points: &[[i32; 2]], w: u32, h: u32) -> Result<Area> {
    if points.is_empty()
        || points.len() > 32768
        || points
            .iter()
            .any(|&[x, y]| x < 0 || y < 0 || x >= w as i32 || y >= h as i32)
    {
        return Err("El contorno debe estar dentro del lienzo.".into());
    }
    let a = points[0];
    let b = points[points.len() - 1];
    let rect = [
        a[0].min(b[0]) as u32,
        a[1].min(b[1]) as u32,
        a[0].abs_diff(b[0]) + 1,
        a[1].abs_diff(b[1]) + 1,
    ];
    match shape {
        Shape::Rectangle => Ok(Area::Rect(rect)),
        Shape::Ellipse => {
            let [l, t, r, d] = rect;
            Ok(Area::from_fn(w, h, |x, y| {
                let ax = (2. * (x as f64 - l as f64) + 1. - r as f64) / r as f64;
                let ay = (2. * (y as f64 - t as f64) + 1. - d as f64) / d as f64;
                ax * ax + ay * ay <= 1.
            }))
        }
        Shape::Lasso => {
            let mut grid = vec![false; (w * h) as usize];
            let mut crossings = vec![Vec::<f64>::new(); h as usize];
            for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
                grid[(a[1] as u32 * w + a[0] as u32) as usize] = true;
                crate::pixels::raster_line(a, b, |x, y| {
                    grid[(y as u32 * w + x as u32) as usize] = true
                });
                for y in a[1].min(b[1])..a[1].max(b[1]) {
                    crossings[y as usize].push(
                        f64::from(a[0])
                            + f64::from(y - a[1]) * f64::from(b[0] - a[0]) / f64::from(b[1] - a[1]),
                    );
                }
            }
            for (y, edges) in crossings.iter_mut().enumerate() {
                edges.sort_by(f64::total_cmp);
                for pair in edges.chunks_exact(2) {
                    for x in pair[0].ceil() as usize..pair[1].ceil() as usize {
                        grid[y * w as usize + x] = true;
                    }
                }
            }
            Ok(Area::from_fn(w, h, |x, y| grid[(y * w + x) as usize]))
        }
    }
}
impl Query {
    pub fn select(&self, w: u32, h: u32, pixels: &[u8], prior: Option<&Area>) -> Result<Area> {
        if self.tolerance > 100
            || self.colors.len() > 32
            || self.area.as_ref().is_some_and(|a| !a.valid(w, h))
        {
            return Err("Revisá el área, las muestras de color y la tolerancia (0–100).".into());
        }
        let shape = if self.points.is_empty() {
            None
        } else {
            Some(outline(self.shape, &self.points, w, h)?)
        };
        let samples = self
            .colors
            .iter()
            .map(|s| rgb(s))
            .collect::<Result<Vec<_>>>()?;
        Ok(Area::from_fn(w, h, |x, y| {
            let i = ((y * w + x) * 4) as usize;
            let px = &pixels[i..i + 4];
            let hit = self.area.as_ref().is_none_or(|a| a.has(x, y))
                && shape.as_ref().is_none_or(|a| a.has(x, y))
                && (!(self.painted_only || !samples.is_empty()) || px[3] != 0)
                && (samples.is_empty()
                    || samples
                        .iter()
                        .any(|&s| color_match([px[0], px[1], px[2]], s, self.tolerance)));
            let old = prior.is_some_and(|a| a.has(x, y));
            match self.combine {
                Combine::Replace => hit,
                Combine::Add => old || hit,
                Combine::Subtract => old && !hit,
                Combine::Intersect => old && hit,
            }
        }))
    }
}
