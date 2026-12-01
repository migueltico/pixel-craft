use crate::project::{Character, Frame, Result, Selection};
use crate::rig::{self, Bone, Placement};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Bend {
    #[default]
    Auto,
    Left,
    Right,
}
fn two() -> usize {
    2
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Goal {
    pub target: [i32; 2],
    #[serde(default = "two")]
    #[schemars(range(min = 2, max = 64))]
    pub links: usize,
    #[serde(default)]
    pub bend: Bend,
}
pub fn bone<'a>(c: &'a Character, n: &str) -> Result<&'a Bone> {
    c.bones
        .iter()
        .find(|b| b.name == n)
        .ok_or_else(|| "No se encontró el hueso.".into())
}
pub fn current(f: &Frame, b: &Bone) -> Placement {
    rig::key(f, b.layer, &b.name).map_or(b.rest.reference, |k| k.placement)
}
pub fn world(c: &Character, f: &Frame, b: &Bone) -> Placement {
    if let Some(key) = rig::key(f, b.layer, &b.name) {
        return key.placement;
    }
    if let Some(p) = parent(c, b) {
        let pose = world(c, f, p);
        return Placement {
            pivot: joint(p, pose),
            angle: norm(b.rest.reference.angle + pose.angle - b.rest.parent_angle),
        };
    }
    b.rest.reference
}
pub fn parent<'a>(c: &'a Character, b: &Bone) -> Option<&'a Bone> {
    b.parent
        .as_deref()
        .and_then(|n| c.bones.iter().find(|p| p.name == n))
}
/// The joint shared in the editable skeleton, including older rigs linked after binding.
pub fn rest_head(c: &Character, b: &Bone) -> [i32; 2] {
    parent(c, b).map_or(b.rest.reference.pivot, |p| p.tip)
}
pub fn chain<'a>(c: &'a Character, label: &str) -> Result<Vec<&'a Bone>> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut next = Some(label);
    while let Some(n) = next {
        let b = bone(c, n)?;
        if !seen.insert(b.name.as_str()) {
            return Err("La unión crearía un ciclo en el esqueleto.".into());
        }
        out.push(b);
        next = b.parent.as_deref();
    }
    out.reverse();
    Ok(out)
}
fn norm(angle: i16) -> i16 {
    (angle + 180).rem_euclid(360) - 180
}
pub fn joint(b: &Bone, p: Placement) -> [i32; 2] {
    b.end(p).map(|x| x.round() as i32)
}

pub struct Change {
    pub name: String,
    pub layer: usize,
    pub pose: Placement,
    pub parent_angle: i16,
}
pub fn forward(
    c: &Character,
    s: Selection,
    label: &str,
    mut target: Placement,
    overrides: &BTreeMap<String, i16>,
) -> Result<Vec<Change>> {
    let f = c.frame(s).ok_or("Cuadro inválido.")?;
    let root = bone(c, label)?;
    let mut result = Vec::new();
    let ancestry = chain(c, label)?;
    for a in &ancestry[..ancestry.len() - 1] {
        if rig::key(f, a.layer, &a.name).is_none() {
            result.push(Change {
                name: a.name.clone(),
                layer: a.layer,
                pose: world(c, f, a),
                parent_angle: parent(c, a).map_or(0, |p| world(c, f, p).angle),
            });
        }
    }
    let mut before_parent = 0;
    if let Some(p) = parent(c, root) {
        let pose = world(c, f, p);
        target.pivot = joint(p, pose);
        before_parent = pose.angle;
    }
    let mut queue = vec![(root, target, before_parent)];
    while let Some((b, pose, parent_angle)) = queue.pop() {
        result.push(Change {
            name: b.name.clone(),
            layer: b.layer,
            pose,
            parent_angle,
        });
        for child in c
            .bones
            .iter()
            .filter(|a| a.parent.as_deref() == Some(&b.name))
        {
            let prev = current(f, child);
            let old_parent = rig::key(f, child.layer, &child.name)
                .map_or(child.rest.parent_angle, |k| k.parent_angle);
            let angle = overrides
                .get(&child.name)
                .copied()
                .unwrap_or_else(|| norm(prev.angle + pose.angle - old_parent));
            queue.push((
                child,
                Placement {
                    pivot: joint(b, pose),
                    angle,
                },
                pose.angle,
            ));
        }
    }
    Ok(result)
}
type V = [f64; 2];
fn plus(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1]]
}
fn minus(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1]]
}
fn times(a: V, s: f64) -> V {
    [a[0] * s, a[1] * s]
}
fn length(a: V) -> f64 {
    a[0].hypot(a[1])
}
fn cross(a: V, b: V) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn direction(a: V, fallback: V) -> V {
    let l = length(a);
    if l > 1e-9 { times(a, 1. / l) } else { fallback }
}
pub fn segment_distance(p: [i32; 2], a: [i32; 2], b: [i32; 2]) -> f64 {
    let delta = minus(b.map(f64::from), a.map(f64::from));
    let local = minus(p.map(f64::from), a.map(f64::from));
    let len = delta[0] * delta[0] + delta[1] * delta[1];
    let t = ((local[0] * delta[0] + local[1] * delta[1]) / len.max(1.)).clamp(0., 1.);
    length(minus(local, times(delta, t)))
}
/// Fixed-length solution in continuous pixels. Quantization happens only when placing the sprite.
fn solve(points: &mut [V], lengths: &[f64], goal: V, bend: Bend) {
    let n = lengths.len();
    let root = points[0];
    let delta = minus(goal, root);
    let axis = direction(delta, direction(minus(points[n], root), [1., 0.]));
    let normal = [-axis[1], axis[0]];
    let total: f64 = lengths.iter().sum();
    let longest = lengths.iter().copied().fold(0., f64::max);
    let dist = length(delta).clamp((2. * longest - total).max(0.), total);
    let end = plus(root, times(axis, dist));
    let old_side = cross(axis, minus(points[1], root));
    let sign = match bend {
        Bend::Left => -1.,
        Bend::Right => 1.,
        Bend::Auto => {
            if old_side < 0. {
                -1.
            } else {
                1.
            }
        }
    };
    if dist >= total - 1e-8 {
        for i in 0..n {
            points[i + 1] = plus(points[i], times(axis, lengths[i]));
        }
        return;
    }
    if n == 2 {
        let [a, b] = [lengths[0], lengths[1]];
        let along = if dist < 1e-9 {
            0.
        } else {
            ((a * a - b * b + dist * dist) / (2. * dist)).clamp(-a, a)
        };
        let height = (a * a - along * along).max(0.).sqrt();
        points[1] = plus(root, plus(times(axis, along), times(normal, sign * height)));
        points[2] = end;
        return;
    }
    // Seed a bend when a straight chain has no preferred folding direction. Mirror an
    // existing configuration only when the user explicitly requests the opposite side.
    let flat = points[1..n]
        .iter()
        .all(|p| cross(axis, minus(*p, root)).abs() < 0.05);
    if flat {
        for (i, p) in points.iter_mut().enumerate().take(n).skip(1) {
            let fraction = i as f64 / n as f64;
            *p = plus(
                *p,
                times(
                    normal,
                    sign * (std::f64::consts::PI * fraction).sin() * total * 0.22,
                ),
            );
        }
    } else if bend != Bend::Auto && old_side * sign < 0. {
        for p in &mut points[1..n] {
            *p = minus(*p, times(normal, 2. * cross(axis, minus(*p, root))));
        }
    }
    for _ in 0..96 {
        points[n] = end;
        for i in (0..n).rev() {
            points[i] = plus(
                points[i + 1],
                times(
                    direction(minus(points[i], points[i + 1]), times(axis, -1.)),
                    lengths[i],
                ),
            );
        }
        points[0] = root;
        for i in 0..n {
            points[i + 1] = plus(
                points[i],
                times(direction(minus(points[i + 1], points[i]), axis), lengths[i]),
            );
        }
        if length(minus(points[n], end)) < 0.008 {
            break;
        }
    }
}
pub fn inverse(c: &Character, s: Selection, label: &str, goal: Goal) -> Result<Vec<Change>> {
    let all = chain(c, label)?;
    if all.len() < 2
        || !(2..=64).contains(&goal.links)
        || goal.target.iter().any(|v| v.unsigned_abs() > 32768)
    {
        return Err("IK necesita al menos dos huesos unidos y un objetivo válido.".into());
    }
    let bones = &all[all.len().saturating_sub(goal.links)..];
    let frame = c.frame(s).ok_or("Cuadro inválido.")?;
    let anchor = world(c, frame, bones[0]);
    let mut points = vec![anchor.pivot.map(f64::from)];
    let mut lengths = Vec::new();
    let mut axes = Vec::new();
    for b in bones {
        let local = minus(b.tip.map(f64::from), b.rest.reference.pivot.map(f64::from));
        let rad = f64::from(world(c, frame, b).angle).to_radians();
        let (sin, cos) = rad.sin_cos();
        points.push(plus(
            *points.last().unwrap(),
            [
                local[0] * cos - local[1] * sin,
                local[0] * sin + local[1] * cos,
            ],
        ));
        lengths.push(length(local));
        axes.push(local[1].atan2(local[0]));
    }
    solve(&mut points, &lengths, goal.target.map(f64::from), goal.bend);
    let mut overrides = BTreeMap::new();
    for (i, b) in bones.iter().enumerate() {
        let v = minus(points[i + 1], points[i]);
        let angle = norm((v[1].atan2(v[0]) - axes[i]).to_degrees().round() as i16);
        overrides.insert(b.name.clone(), angle);
    }
    let root = bones[0];
    forward(
        c,
        s,
        &root.name,
        Placement {
            angle: overrides[&root.name],
            ..anchor
        },
        &overrides,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverse_preserves_lengths_and_finds_targets_from_straight_chains() {
        for lengths in [vec![4., 4.], vec![4., 4., 3.], vec![2., 3., 4., 2.]] {
            for bend in [Bend::Left, Bend::Right] {
                let mut points = vec![[0., 0.]];
                for &l in &lengths {
                    points.push(plus(*points.last().unwrap(), [l, 0.]));
                }
                let target = [4., 3.];
                solve(&mut points, &lengths, target, bend);
                assert!(length(minus(*points.last().unwrap(), target)) < 0.02);
                assert_eq!(points[0], [0., 0.]);
                for (pair, l) in points.windows(2).zip(&lengths) {
                    assert!((length(minus(pair[1], pair[0])) - l).abs() < 1e-7);
                }
                solve(&mut points, &lengths, [100., 0.], bend);
                assert!((points.last().unwrap()[0] - lengths.iter().sum::<f64>()).abs() < 1e-7);
            }
        }
        for bend in [Bend::Left, Bend::Right] {
            let mut p = [[0., 0.], [5., 0.], [7., 0.]];
            solve(&mut p, &[5., 2.], [0., 0.], bend);
            assert!((length(p[2]) - 3.).abs() < 1e-7);
            let mut p = [[0., 0.], [4., 0.], [8., 0.]];
            solve(&mut p, &[4., 4.], [4., 0.], bend);
            assert_eq!(p[1][1] > 0., bend == Bend::Right);
        }
    }
}
