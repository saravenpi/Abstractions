//! Chunk building and live mending with felled trees and carved terrain craters.

use bevy::camera::primitives::MeshAabb;
use bevy::prelude::*;

use super::Chunks;
use super::blend::{draw, shaped};
use super::build::{ChunkData, dug_heights, ground, planted, render_only};
use super::hole::drawn_mesh;
use super::plan::Loaded;
use super::spawn::Spawner;
use crate::universe::BodyId;
use crate::world::Terrain;
use crate::world::canopy::canopy_on;
use crate::world::caves::plan::portal_in_chunk;
use crate::world::digs::{DigStamp, Digs, TerrainDug};
use crate::world::mesh::{Lod, leaf_coord};
use crate::world::propmesh::merge_props_on;
use crate::world::props::{build_grass_on, stone_collider_on, trunk_collider_on};
use crate::world::rocks::{Stand, Taken, key};
use crate::world::scatter::Rig;
use crate::world::trees::{Felled, Tree, TreeChopped, spare_trees};
use crate::world::vox::Cuts;

/// Dynamic world modifications sampled asynchronously by chunk worker tasks.
#[derive(Clone, Default)]
pub struct ChunkMods {
    /// Body currently being streamed.
    pub planet: BodyId,
    /// Quarried rocks.
    pub taken: Taken,
    /// Chopped and felled trees.
    pub felled: Felled,
    /// Carved terrain dig craters.
    pub digs: Digs,
    /// The footprints of the dug regions, cut out of the height field.
    pub cuts: Cuts,
}

/// Captures [`ChunkMods`] from a streaming [`Spawner`].
pub(super) fn spawner_mods(spawner: &Spawner) -> ChunkMods {
    let planet = spawner
        .planet
        .as_deref()
        .map_or(BodyId::default(), |p| p.body);
    ChunkMods {
        planet,
        cuts: spawner
            .vox
            .as_deref()
            .map(|vox| vox.cuts(planet))
            .unwrap_or_default(),
        taken: spawner.taken.as_deref().cloned().unwrap_or_default(),
        felled: spawner.felled.as_deref().cloned().unwrap_or_default(),
        digs: spawner.digs.as_deref().cloned().unwrap_or_default(),
    }
}

/// Builds a full chunk asynchronously with `taken` rocks, `felled` trees, and `digs` applied. A chunk
/// finer than its leaf node also gets the mesh that brings it in from the shape of that node, the
/// grid of the far level, see [`super::blend`].
pub fn generate_mods(
    terrain: &Terrain,
    coord: IVec2,
    (lod, turfed): (Lod, bool),
    mods: &ChunkMods,
) -> ChunkData {
    let (heights, dug) = dug_heights(terrain, coord, mods);
    let (mut scatter, warp) = planted(terrain, coord, &heights, &mods.taken);
    spare_trees(&mut scatter.props, key(terrain, coord), &mods.felled);
    let shaped = shaped(terrain, coord, (&heights, dug), (lod, Lod::Far), mods);
    let frame = warp.frame();
    let (embed, turn) = (|p| warp.point(p), |p| warp.turn(p));
    let rig = Rig {
        embed: &embed,
        turn: &turn,
    };
    let grass = || render_only(build_grass_on(&scatter, &rig));
    let props = || render_only(merge_props_on(&scatter.props, &rig));
    ChunkData {
        shaped,
        grass: (turfed && !scatter.grass.is_empty()).then(grass),
        props: (!scatter.props.is_empty()).then(props),
        bodies: trunk_collider_on(&scatter.props, &rig),
        stone_bodies: stone_collider_on(&scatter.props, &rig),
        heights: ground(terrain, coord, &heights, mods.cuts.of(terrain, coord)),
        canopy: canopy_on(terrain, coord, (&scatter.props, &scatter.grass), &rig),
        stand: Stand::with_trees(
            key(terrain, coord),
            &scatter.props,
            &rig,
            &mods.taken,
            &mods.felled,
        ),
        lod: (lod, portal_in_chunk(terrain, coord).is_some()),
        frame,
        turfed,
    }
}

/// Rebuilds the mesh and height collider of one loaded chunk overlapped by a new dig crater. A chunk
/// on its way between two levels lands on its own at once, and a rebuild at another level it still
/// runs is dropped: built from the ground before the dig, it would draw that ground over the dug
/// collider. The next refine starts it again from the dug ground.
pub(super) fn remesh_dug_chunk(
    commands: &mut Commands,
    spawner: &mut Spawner,
    l: &mut Loaded,
    (view, coord, mods): (&Terrain, IVec2, &ChunkMods),
) {
    let (heights, dug) = dug_heights(view, coord, mods);
    let foot = mods.cuts.of(view, coord);
    l.heights = ground(view, coord, &heights, foot);
    if l.solid {
        commands.entity(l.entity).try_insert(l.heights.clone());
    }
    let mesh = drawn_mesh(view, coord, (&heights, dug), l.detail.lod, mods);
    let aabb = mesh.get_aabb();
    let handle = spawner.meshes.add(render_only(mesh));
    l.detail.blend = None;
    l.detail.remesh = None;
    draw(commands, l.entity, (handle, aabb), None);
}

impl Chunks {
    /// Returns the choppable tree hit at `at` on chunk props entity `props`.
    pub fn tree_under(&self, props: Entity, at: Vec3) -> Option<Tree> {
        let held = self.loaded.values().find(|l| l.props == Some(props))?;
        held.stand.near_tree(at)
    }

    /// Returns true if `entity` is a streamed terrain chunk collider entity.
    pub fn is_terrain(&self, entity: Entity) -> bool {
        self.loaded.values().any(|l| l.entity == entity)
    }
}

/// Propagates chopped trees into loaded chunk stands and queues visual/collider repair when felled.
pub fn note_trees(mut chunks: ResMut<Chunks>, mut told: MessageReader<TreeChopped>) {
    let Chunks { loaded, owed, .. } = &mut *chunks;
    for chop in told.read() {
        loaded
            .values_mut()
            .any(|l| l.stand.fell(chop.id, chop.power));
    }
    *owed |= loaded.values().any(|l| l.stand.dirty());
}

/// Returns true if any crater in `stamps` overlaps chunk `id`.
fn hits(view: &Terrain, coord: IVec2, mods: &ChunkMods, stamps: &[DigStamp]) -> bool {
    stamps
        .iter()
        .any(|s| mods.planet == s.planet && mods.digs.overlaps_chunk(view, coord, s))
}

/// Rebuilds loaded chunk terrain meshes and height colliders overlapped by fresh [`TerrainDug`] stamps,
/// and drops any matching in-flight chunk tasks so they rebuild with the craters.
pub fn mend_digs(
    mut commands: Commands,
    mut chunks: ResMut<Chunks>,
    mut spawner: Spawner,
    mut dug: MessageReader<TerrainDug>,
) {
    let stamps: Vec<_> = dug.read().map(|m| m.0).collect();
    if stamps.is_empty() {
        return;
    }
    let mods = spawner_mods(&spawner);
    let Chunks {
        loaded,
        pending,
        settled,
        ..
    } = &mut *chunks;
    for (id, l) in loaded.iter_mut() {
        let view = spawner.view(*id);
        let coord = leaf_coord(&view, *id);
        if hits(&view, coord, &mods, &stamps) {
            remesh_dug_chunk(&mut commands, &mut spawner, l, (&view, coord, &mods));
        }
    }
    let had = pending.len();
    pending.retain(|id, _| {
        let view = spawner.view(*id);
        !hits(&view, leaf_coord(&view, *id), &mods, &stamps)
    });
    if pending.len() != had {
        *settled = None;
    }
}
