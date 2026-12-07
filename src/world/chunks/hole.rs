//! Chunks with dug regions: the finest mesh cut where a region draws the ground, and the chunks cut
//! again when a footprint grows.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::Chunks;
use super::dig::{ChunkMods, remesh_dug_chunk, spawner_mods};
use super::embed::Embedding;
use super::spawn::Spawner;
use crate::world::Terrain;
use crate::world::globe::ChunkId;
use crate::world::mesh::{Lod, chunk_mesh_cut, leaf_coord, subsample};
use crate::world::vox::Recut;

/// Returns the mesh of chunk `coord` at `lod` from its full grid of `heights`, the craters tinted when
/// `dug`, and the footprint of its region left out at the finest level.
pub(super) fn drawn_mesh(
    terrain: &Terrain,
    coord: IVec2,
    (heights, dug): (&[Vec<f32>], bool),
    lod: Lod,
    mods: &ChunkMods,
) -> Mesh {
    let foot = mods.cuts.of(terrain, coord);
    let radius = terrain.globe().radius();
    let taken = |dir: DVec3| mods.digs.depth_at(mods.planet, dir, radius);
    let cut = (foot, Some(&taken as &dyn Fn(DVec3) -> f32));
    let mut mesh = chunk_mesh_cut(terrain, coord, &subsample(heights, lod.stride()), lod, cut);
    if dug {
        let frame = Embedding::of(terrain, coord).frame();
        mods.digs
            .tint_mesh(&mut mesh, mods.planet, &frame, terrain.globe());
    }
    mesh
}

impl Chunks {
    /// Returns every loaded leaf chunk: what a probe logs beside the regions.
    pub fn leaves_loaded(&self) -> impl Iterator<Item = ChunkId> + '_ {
        self.loaded.keys().copied()
    }

    /// Returns the terrain entity of leaf chunk `id` and whether it draws its finest mesh, while it is
    /// loaded.
    pub fn leaf(&self, id: ChunkId) -> Option<(Entity, bool)> {
        let loaded = self.loaded.get(&id)?;
        Some((loaded.entity, loaded.detail.lod == Lod::Near))
    }
}

/// Cuts again the mesh and the collider of every loaded chunk whose footprint a region grew.
pub fn mend_cuts(
    mut commands: Commands,
    mut chunks: ResMut<Chunks>,
    mut spawner: Spawner,
    mut cut: MessageReader<Recut>,
) {
    let ids: Vec<ChunkId> = cut.read().map(|recut| recut.0).collect();
    let mods = spawner_mods(&spawner);
    for id in ids {
        let view = spawner.view(id);
        let coord = leaf_coord(&view, id);
        if let Some(loaded) = chunks.loaded.get_mut(&id) {
            remesh_dug_chunk(&mut commands, &mut spawner, loaded, (&view, coord, &mods));
        } else if chunks.pending.remove(&id).is_some() {
            chunks.settled = None;
        }
    }
}
