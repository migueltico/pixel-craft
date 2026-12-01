use super::*;
use crate::selection::Area as Mask;

type Vertex = [u32; 2];

/// Clockwise outer paths and counterclockwise holes. Keep diagonal islands separate.
pub(super) fn paths(mask: &Mask) -> Vec<Vec<Vertex>> {
    let Some([left, top, width, height]) = mask.bounds() else {
        return vec![];
    };
    let (right, bottom) = (left + width, top + height);
    if matches!(mask, Mask::Rect(_)) {
        return vec![vec![
            [left, top],
            [right, top],
            [right, bottom],
            [left, bottom],
            [left, top],
        ]];
    }
    let stride = width as usize + 1;
    let index = |x: u32, y: u32| (y - top) as usize * stride + (x - left) as usize;
    let mut edges = vec![0u8; stride * (height as usize + 1)];
    for y in top..bottom {
        for x in left..right {
            if !mask.has(x, y) {
                continue;
            }
            if y == top || !mask.has(x, y - 1) {
                edges[index(x, y)] |= 1;
            }
            if x + 1 == right || !mask.has(x + 1, y) {
                edges[index(x + 1, y)] |= 2;
            }
            if y + 1 == bottom || !mask.has(x, y + 1) {
                edges[index(x + 1, y + 1)] |= 4;
            }
            if x == left || !mask.has(x - 1, y) {
                edges[index(x, y + 1)] |= 8;
            }
        }
    }
    let mut paths = Vec::new();
    for y in top..=bottom {
        for x in left..=right {
            while edges[index(x, y)] != 0 {
                let start = [x, y];
                let mut p = start;
                let mut dir = edges[index(x, y)].trailing_zeros() as u8;
                let mut path = vec![start];
                loop {
                    edges[index(p[0], p[1])] &= !(1 << dir);
                    match dir {
                        0 => p[0] += 1,
                        1 => p[1] += 1,
                        2 => p[0] -= 1,
                        _ => p[1] -= 1,
                    }
                    if p == start {
                        path.push(p);
                        break;
                    }
                    let outgoing = edges[index(p[0], p[1])];
                    let next = [(dir + 1) % 4, dir, (dir + 3) % 4]
                        .into_iter()
                        .find(|d| outgoing & (1 << d) != 0)
                        .expect("closed pixel perimeter");
                    if next != dir {
                        path.push(p);
                    }
                    dir = next;
                }
                paths.push(path);
            }
        }
    }
    paths
}

#[derive(Default)]
pub(super) struct Outline {
    cached: Option<(Mask, Vec<Vec<Vertex>>)>,
}
impl Outline {
    pub(super) fn paint(
        &mut self,
        painter: &Painter,
        rect: Rect,
        scale: f32,
        mask: &Mask,
        time: f64,
    ) {
        if self.cached.as_ref().is_none_or(|(old, _)| old != mask) {
            self.cached = Some((mask.clone(), paths(mask)));
        }
        let phase = (time * 16.).rem_euclid(8.) as f32;
        for path in &self.cached.as_ref().unwrap().1 {
            let pts: Vec<_> = path
                .iter()
                .map(|&[x, y]| rect.min + vec2(x as f32, y as f32) * scale)
                .collect();
            if !Rect::from_points(&pts)
                .expand(2.)
                .intersects(painter.clip_rect())
            {
                continue;
            }
            painter.add(Shape::line(
                pts.clone(),
                Stroke::new(1.8_f32, Color32::from_gray(20)),
            ));
            let perimeter: f32 = pts.windows(2).map(|p| p[0].distance(p[1])).sum();
            let cycle = perimeter / (perimeter / 8.).round().max(1.);
            let mut travelled = 0.;
            let white = Stroke::new(1.3_f32, Color32::WHITE);
            for edge in pts.windows(2) {
                let delta = edge[1] - edge[0];
                let len = delta.length();
                if len <= f32::EPSILON {
                    continue;
                }
                let advance = delta / len;
                let mut start = (phase / 8. * cycle - travelled).rem_euclid(cycle) - cycle;
                while start < len {
                    let from = start.max(0.);
                    let to = (start + cycle / 2.).min(len);
                    if to > from {
                        painter.line_segment(
                            [edge[0] + from * advance, edge[0] + to * advance],
                            white,
                        );
                    }
                    start += cycle;
                }
                travelled += len;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_three_by_three_mask_has_closed_paths_of_exactly_its_exposed_edges() {
        for pattern in 0u32..512 {
            let selected = |x: u32, y: u32| pattern & (1 << (y * 3 + x)) != 0;
            let mask = Mask::from_fn(3, 3, selected);
            let expected = (0..3)
                .flat_map(|y| (0..3).map(move |x| (x, y)))
                .filter(|&(x, y)| selected(x, y))
                .map(|(x, y)| {
                    u32::from(x == 0 || !selected(x - 1, y))
                        + u32::from(y == 0 || !selected(x, y - 1))
                        + u32::from(x == 2 || !selected(x + 1, y))
                        + u32::from(y == 2 || !selected(x, y + 1))
                })
                .sum::<u32>();
            let loops = paths(&mask);
            for path in &loops {
                assert_eq!(path.first(), path.last());
            }
            let length = loops
                .iter()
                .flat_map(|p| p.windows(2))
                .map(|b| b[1][0].abs_diff(b[0][0]) + b[1][1].abs_diff(b[0][1]))
                .sum::<u32>();
            assert_eq!(expected, length, "{pattern}");
        }
        let ring = Mask::from_fn(3, 3, |x, y| x != 1 || y != 1);
        assert_eq!(paths(&ring).len(), 2);
        let diagonal = Mask::from_fn(3, 3, |x, y| x == y);
        assert_eq!(paths(&diagonal).len(), 3);
    }
}
