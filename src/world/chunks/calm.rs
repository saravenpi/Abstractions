//! Whether the streaming around the focus has caught up: what the boot screen waits for.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::Chunks;
use crate::world::vox::{Lit, Vox};
use crate::world::{Planet, Terrain};

/// True while every detail chunk within the render distance of the focus exists and no coarse
/// node is being built: the world around the player is complete.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Calm(pub bool);

/// Optional voxel state checked alongside chunk streaming so loaded dug regions finish before
/// declaring the world calm.
#[derive(SystemParam)]
pub struct VoxelCalm<'w> {
    /// Current planet being streamed.
    planet: Option<Res<'w, Planet>>,
    /// Dug regions on the world.
    vox: Option<Res<'w, Vox>>,
    /// Active voxel meshing jobs and hosts.
    lit: Option<Res<'w, Lit>>,
}

impl VoxelCalm<'_> {
    /// Returns true when voxel state is absent or idle with every loaded region hosted.
    fn ready(&self, chunks: &Chunks, leaf: u8) -> bool {
        let (Some(planet), Some(vox), Some(lit)) = (&self.planet, &self.vox, &self.lit) else {
            return true;
        };
        lit.ready_for(vox, planet.body, chunks, leaf)
    }
}

/// Notes whether the streaming has caught up with the focus. A planet without ground has no detail
/// chunk to wait for: it has caught up once its quadtree is grown.
pub fn watch_calm(
    chunks: Res<Chunks>,
    terrain: Res<Terrain>,
    voxels: VoxelCalm,
    mut calm: ResMut<Calm>,
) {
    let deck = !terrain.globe().has_ground() && chunks.grown.is_some();
    let detail = chunks.settled.is_some() || deck;
    let leaf = terrain.globe().leaf_level();
    let wanted = Calm(
        detail && chunks.pending.is_empty() && chunks.nodes.idle() && voxels.ready(&chunks, leaf),
    );
    calm.set_if_neq(wanted);
}
