//! The far planet: past the hand-over the world drops its quadtree and the sky draws the planet.

use bevy::prelude::*;

use super::Chunks;
use super::dither::Way;
use super::scene::Scene;
use super::spawn::Spawner;
use super::stretch::Stretch;
use crate::world::globe::far::{Range, seen};
use crate::world::globe::{ChunkId, Face};

/// Whether the sky draws the planet instead of the quadtree.
#[derive(Default)]
pub struct FarView {
    active: bool,
}

impl FarView {
    /// Returns true while the sky draws the planet instead of the quadtree.
    pub fn active(&self) -> bool {
        self.active
    }

    /// Forgets the hand-over, so the quadtree streams again where the focus is near.
    pub fn clear(&mut self, _commands: &mut Commands) {
        *self = Self::default();
    }
}

/// Returns true when the six whole faces have a mesh, so the quadtree can draw the full globe.
fn covered(chunks: &Chunks) -> bool {
    Face::ALL.iter().all(|face| {
        chunks.nodes.has(ChunkId {
            face: *face,
            level: 0,
            x: 0,
            y: 0,
        })
    })
}

impl Chunks {
    /// Returns true when the world already draws an opaque surface over the whole planet through
    /// all six root quadtree faces. Until then the sky draws the whole ball of the planet.
    pub fn covers_globe(&self) -> bool {
        self.drawn.is_some() && covered(self)
    }
}

/// Drops the quadtree and the detail chunks at the hand-over, and lets the nodes on the screen
/// dither out over a fade instead of vanishing on one frame, under the veil the sky draws whole
/// over them there. Hidden nodes go at once. `now` is the time of the fades in seconds.
fn hand_over(chunks: &mut Chunks, commands: &mut Commands, now: f64) {
    let live = std::mem::take(&mut chunks.nodes.live);
    let span = chunks.fades.span;
    chunks.drop_near(commands);
    chunks.fades.span = span;
    for node in live.into_values() {
        match node.visible {
            true => {
                let at = (Way::Leave, now);
                chunks
                    .fades
                    .begin(commands, node.entity, vec![node.entity], at);
            }
            false => commands.entity(node.entity).try_despawn(),
        }
    }
}

/// Drops the quadtree beyond the hand-over of a radius and a half, where the sky draws the planet,
/// and streams it again under a radius and two fifths. While the quadtree has not covered the globe
/// yet the sky draws the whole ball of the planet.
///
/// As the first step of the chain that sees the focus, it also notes how the focus moves and
/// how far the budget of the frame stretches for the work that waits.
pub fn watch_far(
    mut commands: Commands,
    mut chunks: ResMut<Chunks>,
    scene: Scene,
    spawner: Spawner,
) {
    let chunks = &mut *chunks;
    let (at, waiting) = (
        scene.at(),
        chunks.pending.len() + chunks.nodes.building.len(),
    );
    chunks.motion.advance(at, scene.delta());
    chunks.stretch = Stretch::of(waiting, scene.delta());
    let globe = spawner.terrain.globe();
    let seen = at.map_or(Range::Beyond, |at| seen(globe, at, chunks.far.active));
    let far = seen != Range::Near;
    if far && !chunks.far.active {
        hand_over(chunks, &mut commands, scene.now());
    }
    chunks.far.active = far;
}
