use crate::project::{Character, Frame, Result};
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize, PartialEq, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Ink {
    Pencil,
    Eraser,
    Fill,
    Line,
    Rectangle,
    Ellipse,
}
impl Ink {
    pub fn shape(self) -> bool {
        matches!(self, Self::Line | Self::Rectangle | Self::Ellipse)
    }
}

pub fn paint(
    data: &mut [u8],
    w: u32,
    h: u32,
    tool: Ink,
    size: u8,
    points: &[[i32; 2]],
    mut color: [u8; 4],
) -> Result<()> {
    if points.is_empty() || points.len() > 32_768 || !(1..=8).contains(&size) {
        return Err("El trazo o el tamaño de pincel es inválido.".into());
    }
    if points
        .iter()
        .any(|&[x, y]| x < 0 || y < 0 || x >= w as i32 || y >= h as i32)
    {
        return Err("El trazo está fuera del lienzo.".into());
    }
    if tool == Ink::Fill {
        let [x, y] = points[0];
        flood(
            data,
            w as usize,
            x as usize + y as usize * w as usize,
            color,
            None,
        );
        return Ok(());
    }
    if tool == Ink::Eraser {
        color = [0; 4];
    }
    let offset = (size as i32 - 1) / 2;
    let stamp = |x: i32, y: i32| {
        for py in (y - offset).max(0)..(y - offset + size as i32).min(h as i32) {
            for px in (x - offset).max(0)..(x - offset + size as i32).min(w as i32) {
                let i = (py as usize * w as usize + px as usize) * 4;
                data[i..i + 4].copy_from_slice(&color);
            }
        }
    };
    plot(tool, points, stamp);
    Ok(())
}
pub(crate) fn plot(tool: Ink, points: &[[i32; 2]], mut stamp: impl FnMut(i32, i32)) {
    let first = points[0];
    let last = *points.last().unwrap();
    let corners = [first, [last[0], first[1]], last, [first[0], last[1]], first];
    let endpoints = [first, last];
    let points = match tool {
        Ink::Line => &endpoints[..],
        Ink::Rectangle => &corners[..],
        Ink::Ellipse if first[0] == last[0] || first[1] == last[1] => &endpoints[..],
        Ink::Ellipse => {
            let center = [
                (first[0] + last[0]) as f64 / 2.,
                (first[1] + last[1]) as f64 / 2.,
            ];
            let radius = [
                first[0].abs_diff(last[0]) as f64 / 2.,
                first[1].abs_diff(last[1]) as f64 / 2.,
            ];
            // Scan both axes so narrow and wide arcs meet on the integer pixel grid.
            for axis in 0..2 {
                let other = 1 - axis;
                for n in first[axis].min(last[axis])..=first[axis].max(last[axis]) {
                    let t = (n as f64 - center[axis]) / radius[axis];
                    let extent = radius[other] * (1.0 - t * t).max(0.).sqrt();
                    for edge in [center[other] - extent, center[other] + extent] {
                        let v = edge.round() as i32;
                        if axis == 0 {
                            stamp(n, v);
                        } else {
                            stamp(v, n);
                        }
                    }
                }
            }
            return;
        }
        _ => points,
    };
    stamp(points[0][0], points[0][1]);
    for pair in points.windows(2) {
        raster_line(pair[0], pair[1], &mut stamp);
    }
}
pub(crate) fn raster_line(from: [i32; 2], to: [i32; 2], mut stamp: impl FnMut(i32, i32)) {
    let [mut x, mut y] = from;
    let [tx, ty] = to;
    let dx = (tx - x).abs();
    let dy = -(ty - y).abs();
    let sx = (tx - x).signum();
    let sy = (ty - y).signum();
    let mut error = dx + dy;
    while x != tx || y != ty {
        let twice = 2 * error;
        if twice >= dy {
            error += dy;
            x += sx;
        }
        if twice <= dx {
            error += dx;
            y += sy;
        }
        stamp(x, y);
    }
}
pub fn perfect(points: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let mut kept: Vec<[i32; 2]> = Vec::new();
    let mut last = None;
    let mut push = |x, y| {
        let point = [x, y];
        if last == Some(point) {
            return;
        }
        last = Some(point);
        if let [.., a, b] = kept.as_slice() {
            let orthogonal =
                |p: [i32; 2], q: [i32; 2]| p[0].abs_diff(q[0]) + p[1].abs_diff(q[1]) == 1;
            if orthogonal(*a, *b) && orthogonal(*b, point) && a[0] != x && a[1] != y {
                kept.pop();
            }
        }
        kept.push(point);
    };
    if let Some(first) = points.first() {
        push(first[0], first[1]);
    }
    for pair in points.windows(2) {
        raster_line(pair[0], pair[1], &mut push);
    }
    kept
}
pub fn paint_perfect(
    data: &mut [u8],
    w: u32,
    h: u32,
    ink: Ink,
    points: &[[i32; 2]],
    color: [u8; 4],
) -> Result<()> {
    if points.is_empty()
        || points.len() > 32768
        || points
            .iter()
            .any(|&[x, y]| x < 0 || y < 0 || x >= w as i32 || y >= h as i32)
    {
        return Err("Trazo píxel perfecto inválido.".into());
    }
    let color = if ink == Ink::Eraser { [0; 4] } else { color };
    for [x, y] in perfect(points) {
        let offset = (y as usize * w as usize + x as usize) * 4;
        data[offset..offset + 4].copy_from_slice(&color);
    }
    Ok(())
}
#[derive(Clone, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Gradient {
    #[serde(default)]
    pub pattern: crate::pattern::Pattern,
    pub from: [i32; 2],
    pub to: [i32; 2],
    pub start_color: String,
    pub end_color: String,
    #[schemars(range(min = 2, max = 64))]
    pub steps: u8,
    #[serde(default)]
    pub dither: bool,
    pub region: Option<crate::selection::Area>,
}
impl Gradient {
    pub fn draw(&self, bytes: &mut [u8], w: u32, h: u32) -> Result<()> {
        self.pattern.validate()?;
        let a = crate::project::rgb(&self.start_color)?;
        let b = crate::project::rgb(&self.end_color)?;
        if !(2..=64).contains(&self.steps)
            || [self.from, self.to]
                .iter()
                .any(|&p| !self.pattern.inside(p, w, h))
        {
            return Err(
                "Los extremos del degradado deben estar en el lienzo y los niveles entre 2 y 64."
                    .into(),
            );
        }
        let full = crate::selection::Area::Rect([0, 0, w, h]);
        let area = self.region.as_ref().unwrap_or(&full);
        if !area.valid(w, h) {
            return Err("La máscara sale del lienzo.".into());
        }
        let Some([left, top, width, height]) = area.bounds() else {
            return Ok(());
        };
        if width == 0
            || height == 0
            || left >= w
            || top >= h
            || width > w - left
            || height > h - top
        {
            return Err("La región del degradado sale del lienzo.".into());
        }
        let dx = (self.to[0] - self.from[0]) as f32;
        let dy = (self.to[1] - self.from[1]) as f32;
        let denom = (dx * dx + dy * dy).max(1.);
        let levels = f32::from(self.steps - 1);
        const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
        for y in top..top + height {
            for x in left..left + width {
                if !area.has(x, y) {
                    continue;
                }
                let [sx, sy] =
                    self.pattern
                        .gradient_point([x as i32, y as i32], w, h, self.from, self.to);
                let t = (((sx - self.from[0]) as f32 * dx + (sy - self.from[1]) as f32 * dy)
                    / denom)
                    .clamp(0., 1.)
                    * levels;
                let threshold = if self.dither {
                    (f32::from(BAYER[sy.rem_euclid(4) as usize][sx.rem_euclid(4) as usize]) + 0.5)
                        / 16.
                } else {
                    0.5
                };
                let v = (t.floor() + f32::from(t.fract() >= threshold)) / levels;
                let i = ((y * w + x) * 4) as usize;
                for ch in 0..3 {
                    bytes[i + ch] = (f32::from(a[ch]) + (f32::from(b[ch]) - f32::from(a[ch])) * v)
                        .round() as u8;
                }
                bytes[i + 3] = 255;
            }
        }
        Ok(())
    }
}
fn flood(
    data: &mut [u8],
    width: usize,
    start: usize,
    color: [u8; 4],
    area: Option<&crate::selection::Area>,
) {
    let previous: [u8; 4] = data[start * 4..start * 4 + 4].try_into().unwrap();
    if previous == color {
        return;
    }
    let count = data.len() / 4;
    let mut stack = vec![start];
    while let Some(p) = stack.pop() {
        if area.is_some_and(|a| !a.has((p % width) as u32, (p / width) as u32))
            || data[p * 4..p * 4 + 4] != previous
        {
            continue;
        }
        data[p * 4..p * 4 + 4].copy_from_slice(&color);
        if !p.is_multiple_of(width) {
            stack.push(p - 1);
        }
        if p % width + 1 < width {
            stack.push(p + 1);
        }
        if p >= width {
            stack.push(p - width);
        }
        if p + width < count {
            stack.push(p + width);
        }
    }
}
pub fn transform(
    bytes: &mut [u8],
    w: u32,
    h: u32,
    flip: bool,
    dx: i32,
    dy: i32,
    region: Option<&crate::selection::Area>,
) -> Result<()> {
    if dx.unsigned_abs() > w || dy.unsigned_abs() > h {
        return Err("El desplazamiento supera el lienzo.".into());
    }
    let full = crate::selection::Area::Rect([0, 0, w, h]);
    let area = region.unwrap_or(&full);
    if !area.valid(w, h) {
        return Err("La máscara sale del lienzo.".into());
    }
    let Some([left, top, width, height]) = area.bounds() else {
        return Ok(());
    };
    if width == 0 || height == 0 || left >= w || top >= h || width > w - left || height > h - top {
        return Err("La selección sale del lienzo.".into());
    }
    let old = bytes.to_vec();
    for y in top..top + height {
        for x in left..left + width {
            if area.has(x, y) {
                let start = ((y * w + x) * 4) as usize;
                bytes[start..start + 4].fill(0);
            }
        }
    }
    for y in top as i32..(top + height) as i32 {
        for x in left as i32..(left + width) as i32 {
            if !area.has(x as u32, y as u32) {
                continue;
            }
            let nx = if flip {
                (2 * left + width - 1) as i32 - x
            } else {
                x
            } + dx;
            let ny = y + dy;
            if nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 {
                let from = ((y * w as i32 + x) * 4) as usize;
                let to = ((ny * w as i32 + nx) * 4) as usize;
                if old[from + 3] != 0 {
                    bytes[to..to + 4].copy_from_slice(&old[from..from + 4]);
                }
            }
        }
    }
    Ok(())
}
pub fn composite(c: &Character, f: &Frame) -> Vec<u8> {
    compose(c, f, None)
}
pub fn compose(c: &Character, f: &Frame, only: Option<usize>) -> Vec<u8> {
    let mut out = vec![0; (c.width * c.height * 4) as usize];
    for (i, (layer, cel)) in c.layers.iter().zip(&f.cels).enumerate() {
        if !layer.visible || layer.opacity == 0 || only.is_some_and(|j| j != i) {
            continue;
        }
        for (dst, src) in out.chunks_exact_mut(4).zip(cel.0.chunks_exact(4)) {
            if src[3] == 0 {
                continue;
            }
            let a = ((u32::from(src[3]) * u32::from(layer.opacity) + 127) / 255) as u8;
            crate::effects::over(dst, layer.effects.color(src), a, layer.effects.blend);
        }
    }
    out
}
#[allow(clippy::too_many_arguments)]
pub fn brush(
    bytes: &mut [u8],
    w: u32,
    h: u32,
    ink: Ink,
    size: u8,
    points: &[[i32; 2]],
    color: [u8; 4],
    perfect: bool,
    area: Option<&crate::selection::Area>,
) -> Result<()> {
    if area.is_some_and(|a| !a.valid(w, h)) {
        return Err("La máscara sale del lienzo.".into());
    }
    if ink == Ink::Fill && area.is_some() {
        let &[x, y] = points.first().ok_or("El relleno necesita un origen.")?;
        if x < 0
            || y < 0
            || x >= w as i32
            || y >= h as i32
            || points.len() > 32768
            || !(1..=8).contains(&size)
        {
            return Err("Relleno fuera de rango.".into());
        }
        flood(
            bytes,
            w as usize,
            (y as u32 * w + x as u32) as usize,
            color,
            area,
        );
        return Ok(());
    }
    let original = area.map(|_| bytes.to_vec());
    if perfect && size == 1 && matches!(ink, Ink::Pencil | Ink::Eraser) {
        paint_perfect(bytes, w, h, ink, points, color)?;
    } else {
        paint(bytes, w, h, ink, size, points, color)?;
    }
    if let (Some(mask), Some(old)) = (area, original) {
        for (i, px) in bytes.chunks_exact_mut(4).enumerate() {
            if !mask.has(i as u32 % w, i as u32 / w) {
                px.copy_from_slice(&old[i * 4..i * 4 + 4]);
            }
        }
    }
    Ok(())
}
