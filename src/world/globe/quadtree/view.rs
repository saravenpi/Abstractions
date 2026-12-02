//! The view a selection is made for: where the focus is and how far detail must reach.

use std::f64::consts::FRAC_PI_2;

use bevy::math::DVec3;

use super::morph::factor;
use super::{MERGE, SPLIT, parent};
use crate::world::globe::{ChunkId, Face};

/// Share of its width that a node reaches from its middle towards a corner, rounded up.
const HALF_DIAGONAL: f64 = 0.75;

/// What the quadtree is selected for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// Focus position in metres from the planet centre, in the planet frame.
    pub focus: DVec3,
    /// Sea level radius of the planet in metres.
    pub radius: f64,
    /// Deepest level a node may have.
    pub deepest: u8,
    /// Distance from the focus, in metres, within which every node is split down to `deepest`.
    pub reach: f64,
    /// Most splits one selection may ask for.
    pub budget: usize,
    /// How many times its width away a node splits: [`SPLIT`] at the default render distance.
    pub split: f64,
}

/// Returns the node of `level` that holds unit direction `dir`.
pub fn leaf_at(dir: DVec3, level: u8) -> ChunkId {
    let (face, u, v) = Face::locate(dir);
    let n = (1u64 << level) as f64;
    let cell = |c: f64| ((c + 1.0) * 0.5 * n).floor().clamp(0.0, n - 1.0) as u32;
    ChunkId {
        face,
        level,
        x: cell(u),
        y: cell(v),
    }
}

impl View {
    /// Returns the width in metres of a node of `level`, measured through the face centre.
    pub fn arc(&self, level: u8) -> f64 {
        self.radius * FRAC_PI_2 / (1u64 << level) as f64
    }

    /// Returns the distance in metres from the focus to the middle of `id` at sea level.
    pub fn distance(&self, id: ChunkId) -> f64 {
        (id.dir(0.5, 0.5) * self.radius).distance(self.focus)
    }

    /// Returns the range of `id`: the distance in metres under which it splits.
    ///
    /// It is the distance at which the node is `1 / split` radians wide to the focus, so every
    /// node on the screen keeps its cells under one size in pixels: a screen-space error. The
    /// distance is the straight line from the focus, which grows without a step as the focus
    /// climbs. Within the detail reach every node splits whatever its size.
    pub fn range(&self, id: ChunkId) -> f64 {
        let arc = self.arc(id.level);
        (arc * self.split).max(self.reach + arc * HALF_DIAGONAL)
    }

    /// Returns the morph factor of `id`: how far it has taken the shape its parent draws, by the
    /// [`factor`] of the distance from the focus to that parent within the range of the parent. It
    /// is 1 from where the parent splits to where it merges, so neither changes anything on the
    /// screen. A whole face has no parent and keeps its shape.
    pub fn morph(&self, id: ChunkId) -> f32 {
        parent(id).map_or(0.0, |up| factor(self.distance(up), self.range(up)))
    }

    /// Returns true when the leaf `id`, `near` metres from where detail is wanted, should split.
    pub fn splits_from(&self, id: ChunkId, near: f64) -> bool {
        id.level < self.deepest && near < self.range(id)
    }

    /// Returns true when the split node `id`, `near` metres from where detail is wanted, should
    /// merge.
    pub fn merges_from(&self, id: ChunkId, near: f64) -> bool {
        near > self.range(id) * (MERGE / SPLIT)
    }

    /// Returns true when the leaf `id` should split.
    #[cfg(test)]
    pub fn splits(&self, id: ChunkId) -> bool {
        self.splits_from(id, self.distance(id))
    }
}
