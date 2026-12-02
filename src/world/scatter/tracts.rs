//! What the tracts of a place let its forest field grow: closed forest in the forest tracts, open woods,
//! scattered trees on savanna and steppe, no tree on tundra and alpine meadow, and none over the tree line.
//! A chunk reads its tracts at its four corners, so two neighbours meet without a step.

use bevy::prelude::*;

use super::forest::ease;
use super::tune::ROOM;
use crate::world::{Blend, CHUNK_SIZE, Lines, Terrain, Tract};

/// What the tracts of one chunk let stand.
pub struct Tracts {
    /// Share of the forest density and of the lone trees at each corner: low x and low z first, then high x,
    /// then low x and high z, then high x and high z.
    corners: [[f32; 2]; 4],
    /// Chart position of the low corner of the chunk.
    corner: Vec2,
}

/// Returns the share of the forest density and of the lone trees of open ground tract `tract` keeps.
pub(super) fn room(tract: Tract) -> [f32; 2] {
    ROOM.iter()
        .find(|(t, _)| *t == tract)
        .map_or([1.0, 1.0], |(_, r)| *r)
}

/// Returns the shares the tracts of `blend` keep, each by its share of the place.
fn mixed(blend: &Blend) -> [f32; 2] {
    let held = blend.tracts.iter().zip(blend.shares);
    held.fold([0.0; 2], |[f, l], (t, s)| {
        let [rf, rl] = room(*t);
        [f + s * rf, l + s * rl]
    })
}

/// Returns the share of trees that stand `height` metres above sea level under the tree line of `lines`:
/// all of them below the alpine band, none above it, eased as the alpine meadow fades in.
pub fn below(lines: Lines, height: f32) -> f32 {
    1.0 - ease(lines.tree - lines.band, lines.tree + lines.band, height)
}

/// Returns the share of the forest density and of the lone trees at chart position `w` of `terrain`,
/// `height` metres above sea level, read from the locale there: one place, for a reader without a chunk.
pub fn room_at(terrain: &Terrain, w: Vec2, height: f32) -> [f32; 2] {
    terrain.locale(w.x, w.y).map_or([1.0; 2], |l| {
        mixed(&l.blend).map(|share| share * below(l.lines, height))
    })
}

impl Tracts {
    /// Returns the tracts of chunk `coord` of `terrain`, or nothing on the legacy plane, which has none.
    pub fn new(terrain: &Terrain, coord: IVec2) -> Option<Self> {
        let corner = coord.as_vec2() * CHUNK_SIZE;
        let read = |i: usize| {
            let at = corner + Vec2::new((i & 1) as f32, (i >> 1) as f32) * CHUNK_SIZE;
            terrain.locale(at.x, at.y).map(|l| mixed(&l.blend))
        };
        Some(Self {
            corners: [read(0)?, read(1)?, read(2)?, read(3)?],
            corner,
        })
    }

    /// Returns the share of the forest density and of the lone trees at chart position `w`, `height` metres
    /// above sea level under `lines`: the corners mixed by where `w` lies, and nothing over the tree line.
    pub fn at(&self, w: Vec2, height: f32, lines: Lines) -> [f32; 2] {
        let t = ((w - self.corner) / CHUNK_SIZE).clamp(Vec2::ZERO, Vec2::ONE);
        let [a, b, c, d] = self.corners;
        let cut = below(lines, height);
        std::array::from_fn(|k| {
            let low = a[k] + (b[k] - a[k]) * t.x;
            let high = c[k] + (d[k] - c[k]) * t.x;
            (low + (high - low) * t.y) * cut
        })
    }
}
