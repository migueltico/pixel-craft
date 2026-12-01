use crate::{project::Clip, workspace::Workspace};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OnionMode {
    #[default]
    Tinted,
    Merged,
}
#[derive(Clone, Copy)]
pub struct Ghost {
    pub frame: usize,
    pub previous: bool,
    pub alpha: u8,
}
impl Workspace {
    pub fn playback_bounds(&self, clip: &Clip) -> (usize, usize) {
        self.active_tag
            .as_ref()
            .and_then(|name| clip.tags.iter().find(|t| &t.name == name))
            .map_or((0, clip.frames.len() - 1), |t| (t.from, t.to))
    }
    pub fn ghosts(&self, clip: &Clip, current: usize) -> Vec<Ghost> {
        let mut result = vec![];
        if !self.onion || self.onion_alpha == 0 {
            return result;
        }
        let (first, last) = if self.onion_wrap {
            self.playback_bounds(clip)
        } else {
            (0, clip.frames.len() - 1)
        };
        if !(first..=last).contains(&current) {
            return result;
        }
        let next = if self.onion_next {
            self.onion_next_count
        } else {
            0
        };
        let span = (last - first + 1) as i32;
        for distance in 1..=self.onion_previous.max(next) {
            for (previous, count) in [(true, self.onion_previous), (false, next)] {
                if distance > count {
                    continue;
                }
                let relative = current as i32 - first as i32
                    + (if previous { -1 } else { 1 }) * i32::from(distance);
                if !self.onion_wrap && !(0..span).contains(&relative) {
                    continue;
                }
                let frame = first + relative.rem_euclid(span) as usize;
                if frame == current || result.iter().any(|g: &Ghost| g.frame == frame) {
                    continue;
                }
                let alpha = (u32::from(self.onion_alpha) * 255 * u32::from(count + 1 - distance)
                    / (100 * u32::from(count))) as u8;
                result.push(Ghost {
                    frame,
                    previous,
                    alpha,
                });
            }
        }
        result.reverse();
        result
    }
}
