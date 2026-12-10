//! Chunk streaming: a quadtree of coarse terrain nodes over the whole planet, and detail chunks
//! with props and colliders built off-thread around the focus.

mod blend;
mod budget;
mod build;
mod calm;
mod cut;
mod detail;
mod dig;
pub mod dither;
mod drawn;
mod embed;
mod face;
mod fade;
mod far;
mod fine;
mod finery;
mod floor;
mod grow;
mod hold;
mod hole;
mod horizon;
mod lane;
mod mend;
mod morph;
mod motion;
mod near;
mod nodes;
mod pace;
mod place;
mod plan;
mod reach;
mod ready;
mod scene;
mod settle;
mod sight;
mod spawn;
mod stream;
mod stretch;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_bodies;
#[cfg(test)]
mod tests_bore;
#[cfg(test)]
mod tests_caps;
#[cfg(test)]
mod tests_dive;
#[cfg(test)]
mod tests_drawn;
#[cfg(test)]
mod tests_dug;
#[cfg(test)]
mod tests_embed;
#[cfg(test)]
mod tests_fade;
#[cfg(test)]
mod tests_fly;
#[cfg(test)]
mod tests_grow;
#[cfg(test)]
mod tests_handover;
#[cfg(test)]
mod tests_hide;
#[cfg(test)]
mod tests_horizon;
#[cfg(test)]
mod tests_lane;
#[cfg(test)]
mod tests_leap;
#[cfg(test)]
mod tests_morph;
#[cfg(test)]
mod tests_mouth;
#[cfg(test)]
mod tests_ranges;
#[cfg(test)]
mod tests_reach;
#[cfg(test)]
mod tests_ready;
#[cfg(test)]
mod tests_remesh;
#[cfg(test)]
mod tests_rocks;
#[cfg(test)]
mod tests_shadow;
#[cfg(test)]
mod tests_stream;
mod turf;
mod warm;
mod work;

use std::collections::HashMap;

use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::tasks::Task;

pub use self::budget::{Budget, follow_setting, set_budget};
use self::build::ChunkData;
#[cfg(test)]
pub(in crate::world) use self::build::planted;
pub use self::calm::{Calm, watch_calm};
pub use self::cut::show;
pub use self::detail::refine;
pub use self::dig::{mend_digs, note_trees};
pub use self::drawn::Drawn;
pub use self::face::{follow_face, rehome};
use self::fade::Fades;
use self::far::FarView;
pub use self::far::watch_far;
pub use self::fine::near_looks;
pub use self::grow::grow;
pub use self::hole::mend_cuts;
pub use self::horizon::horizon;
use self::lane::Lane;
pub use self::mend::{mend, mending, note};
pub use self::morph::morph;
use self::motion::Motion;
pub use self::near::leaf_arc;
use self::near::{Around, Course};
use self::nodes::Nodes;
pub use self::place::{Sited, due, place, pose};
use self::plan::Loaded;
pub use self::reach::{Reach, STEPS};
pub use self::ready::mark_ready;
use self::spawn::Spawner;
pub use self::stream::{collect, stream};
use self::stretch::Stretch;
use super::globe::quadtree::Tree;
use super::globe::{ChunkId, Face};
use super::ground::GroundMaterial;
use super::props::PropAssets;
use crate::render::Warm;

/// Finished chunks turned into entities per frame once the world is ready, at the default render
/// distance and the time budget allowing.
const FRAME_BUDGET: usize = 2;

/// What the detail chunks were last settled for: nothing to do until one of these changes.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Settled {
    face: Option<Face>,
    lane: Lane,
    rings: i32,
    revision: u64,
}

/// The quadtree, its coarse nodes, and the detail chunks that exist or are still being generated.
#[derive(Resource, Default)]
pub struct Chunks {
    tree: Tree,
    revision: u64,
    nodes: Nodes,
    far: FarView,
    loaded: HashMap<ChunkId, Loaded>,
    pending: HashMap<ChunkId, Task<ChunkData>>,
    settled: Option<Settled>,
    stamp: u64,
    grown: Option<((IVec3, IVec3), u64, i32)>,
    drawn: Option<u64>,
    motion: Motion,
    fades: Fades,
    stretch: Stretch,
    owed: bool,
}

impl Chunks {
    /// Forgets every chunk and cancels running tasks.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Despawns the quadtree nodes and the detail chunks and cancels their tasks.
    fn drop_near(&mut self, commands: &mut Commands) {
        for loaded in self.loaded.values() {
            commands.entity(loaded.entity).try_despawn();
        }
        self.nodes.clear(commands);
        self.fades.clear(commands);
        let far = std::mem::take(&mut self.far);
        *self = Self {
            far,
            revision: self.revision + 1,
            ..default()
        };
    }

    /// Despawns every chunk and cancels running tasks, so the streamer builds them all again.
    pub fn rebuild(&mut self, commands: &mut Commands) {
        self.drop_near(commands);
        self.far.clear(commands);
    }

    /// Notes that a node or a chunk appeared or went: the draw cut and the quadtree look again.
    fn touch(&mut self) {
        self.stamp += 1;
    }

    /// Returns the chunk coordinates around a focus at planet position `at`, with the lane to
    /// the point it will reach at its speed and the detail its pace leaves time for. A planet
    /// without ground has no detail chunk, so nothing around any focus.
    fn around(&self, spawner: &Spawner, at: DVec3) -> Option<Around> {
        if !spawner.terrain.globe().has_ground() {
            return None;
        }
        let course = Course {
            ahead: self.motion.ahead(at, spawner.terrain.globe().radius()),
            rings: spawner.reach().rings,
            pace: self.motion.pace,
        };
        Around::along(&spawner.terrain, at, &course)
    }

    /// Returns the chunks whose generation task is done.
    fn finished(&self) -> Vec<ChunkId> {
        let done = self.pending.iter().filter(|(_, task)| task.is_finished());
        done.map(|(c, _)| *c).collect()
    }
}

/// Creates the shared material.
pub fn setup_assets(
    mut commands: Commands,
    mut mats: ResMut<Assets<GroundMaterial>>,
    mut images: ResMut<Assets<Image>>,
    warm: Option<ResMut<Warm>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
) {
    let assets = PropAssets::new(&mut mats, &mut images);
    if let (Some(mut warm), Some(mut meshes)) = (warm, meshes) {
        warm::nodes(&mut warm, &mut meshes, &assets.material);
    }
    commands.insert_resource(assets);
}

/// Drops every chunk of the planet that was streamed before the planet changed.
pub fn change_planet(mut commands: Commands, mut chunks: ResMut<Chunks>) {
    chunks.rebuild(&mut commands);
}
