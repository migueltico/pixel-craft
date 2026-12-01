use crate::project::{Cel, Clip, MAX_FRAMES, Result, Tag, name, rgb};
use schemars::JsonSchema;
use serde::Deserialize;

pub const MIN_MS: u32 = 20;
pub const MAX_MS: u32 = 10000;

#[derive(Clone, Copy, PartialEq, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Spacing {
    /// Scale the existing frame exposures, respecting the allowed duration of each frame.
    #[default]
    Proportional,
    /// Distribute the total evenly. Any extra milliseconds go to the first frames.
    Uniform,
}
#[derive(Clone, Copy, PartialEq, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum NewFrames {
    #[default]
    Repeat,
    Blank,
}
impl Clip {
    pub fn validate_tags(&self) -> Result<()> {
        if self.tags.len() > 32 {
            return Err("Una animación admite hasta 32 etiquetas.".into());
        }
        let mut names = std::collections::HashSet::new();
        for t in &self.tags {
            name(&t.name)?;
            rgb(&t.color)?;
            if t.from > t.to || t.to >= self.frames.len() || !names.insert(t.name.to_lowercase()) {
                return Err("La etiqueta requiere un rango válido y un nombre único.".into());
            }
        }
        Ok(())
    }
    pub fn put_tag(&mut self, original: Option<&str>, mut tag: Tag) -> Result<()> {
        tag.name = name(&tag.name)?;
        if let Some(name) = original {
            let slot = self
                .tags
                .iter_mut()
                .find(|t| t.name == name)
                .ok_or("No se encontró la etiqueta.")?;
            *slot = tag;
        } else {
            self.tags.push(tag);
        }
        self.validate_tags()
    }
    pub fn tag_insert(&mut self, index: usize) {
        for t in &mut self.tags {
            if index <= t.from {
                t.from += 1;
            }
            if index <= t.to {
                t.to += 1;
            }
        }
    }
    pub fn tag_remove(&mut self, index: usize) {
        self.tags.retain(|t| t.from != index || t.to != index);
        for t in &mut self.tags {
            if index < t.from {
                t.from -= 1;
            }
            if index <= t.to {
                t.to -= 1;
            }
        }
    }

    pub fn total_ms(&self) -> u32 {
        self.frames.iter().map(|frame| frame.duration_ms).sum()
    }
    pub fn start_ms(&self, frame: usize) -> u32 {
        self.frames.iter().take(frame).map(|f| f.duration_ms).sum()
    }
    pub fn average_fps(&self) -> f64 {
        self.frames.len() as f64 * 1000.0 / self.total_ms() as f64
    }
    pub fn configure(
        &mut self,
        frames: usize,
        total: u32,
        spacing: Spacing,
        extension: NewFrames,
        size: [u32; 2],
    ) -> Result<()> {
        if !(1..=MAX_FRAMES).contains(&frames) {
            return Err(format!(
                "La animación admite entre 1 y {MAX_FRAMES} cuadros."
            ));
        }
        let count = frames as u32;
        if !(MIN_MS * count..=MAX_MS * count).contains(&total) {
            return Err(format!(
                "Con {count} cuadros, la duración total debe estar entre {} y {} ms.",
                MIN_MS * count,
                MAX_MS * count
            ));
        }
        if frames > self.frames.len() {
            let mut next = self.frames.last().unwrap().clone();
            if extension == NewFrames::Blank {
                next.cels.fill(Cel::blank(size[0], size[1]));
                next.phase = None;
                next.rigs.clear();
            }
            self.frames.resize(frames, next);
        } else {
            self.frames.truncate(frames);
            self.tags.retain(|t| t.from < frames);
            for t in &mut self.tags {
                t.to = t.to.min(frames - 1);
            }
        }
        if spacing == Spacing::Uniform {
            for (i, frame) in self.frames.iter_mut().enumerate() {
                frame.duration_ms = total / count + u32::from((i as u32) < total % count);
            }
            return Ok(());
        }
        // Find a common rate with bounded exposures, then allocate the remaining whole milliseconds.
        let scaled =
            |ms: u32, rate: f64| (f64::from(ms) * rate).clamp(MIN_MS as f64, MAX_MS as f64);
        let mut low = 0.0;
        let mut high = MAX_MS as f64 / MIN_MS as f64;
        for _ in 0..56 {
            let mid = (low + high) * 0.5;
            let sum = self
                .frames
                .iter()
                .map(|f| scaled(f.duration_ms, mid))
                .sum::<f64>();
            if sum <= total as f64 {
                low = mid;
            } else {
                high = mid;
            }
        }
        let mut remaining = total;
        let mut fractions = Vec::with_capacity(frames);
        for (i, frame) in self.frames.iter_mut().enumerate() {
            let precise = scaled(frame.duration_ms, low);
            frame.duration_ms = precise.floor() as u32;
            remaining -= frame.duration_ms;
            if frame.duration_ms < MAX_MS {
                fractions.push((i, precise.fract()));
            }
        }
        fractions.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        for (i, _) in fractions.into_iter().take(remaining as usize) {
            self.frames[i].duration_ms += 1;
        }
        Ok(())
    }
}
