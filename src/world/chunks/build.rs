//! Worker thread side of chunk streaming: everything a chunk needs, built without touching the world.

use std::sync::Arc;

use avian3d::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::{Aabb, MeshAabb};
use bevy::prelude::*;

use super::blend::Shaped;
use super::dig::ChunkMods;
use super::embed::Embedding;
use super::horizon::Bounds;
use crate::world::Terrain;
use crate::world::blades::tune::PAD_MARGIN;
use crate::world::canopy::Canopy;
#[cfg(test)]
use crate::world::canopy::canopy_on;
use crate::world::caves::plan::portal_in_chunk;
use crate::world::caves::{keep_rim, keeps_grass};
use crate::world::globe::ChunkId;
use crate::world::mesh::{
    Frame, Lod, Relief, cells_of, chunk_heights, chunk_patch, morphing_mesh, node_frame,
    parent_reach,
};
#[cfg(test)]
use crate::world::mesh::{chunk_mesh, subsample};
#[cfg(test)]
use crate::world::propmesh::merge_props_on;
use crate::world::props::build_grass_on;
#[cfg(test)]
use crate::world::props::{stone_collider_on, trunk_collider_on};
use crate::world::rocks::{Stand, Taken, key, spare};
use crate::world::scatter::{Placement, Rig, Scatter, scatter_over};
use crate::world::vox::cuts_cell;

/// Radius in metres around the reserved ground of a planet kept free of plants.
const RESERVE_CLEARING: f64 = 3.0;

/// Metres past the hole of a cave mouth kept free of rocks and plants other than grass: where its
/// boulders stand.
const CAVE_CLEARING: f32 = 3.0;

/// Everything a worker thread produces for one chunk.
pub struct ChunkData {
    pub(super) heights: Collider,
    pub(super) shaped: Shaped,
    pub(super) grass: Option<Mesh>,
    pub(super) props: Option<Mesh>,
    pub(super) bodies: Option<Collider>,
    pub(super) stone_bodies: Option<Collider>,
    pub(super) lod: (Lod, bool),
    pub(super) frame: Frame,
    pub(super) turfed: bool,
    pub(super) canopy: Canopy,
    pub(super) stand: Stand,
}

/// What a worker thread produces for one coarse quadtree node.
pub struct NodeData {
    pub(super) mesh: Mesh,
    pub(super) frame: Frame,
    pub(super) bounds: Bounds,
    pub(super) aabb: Option<Aabb>,
    /// Whether the mesh carries the shape of the parent of the node, see
    /// [`crate::world::mesh::parent_reach`].
    pub(super) morphs: bool,
    /// What the node drew, when its children morph to it.
    pub(super) relief: Option<Arc<Relief>>,
}

/// Drops the CPU copy of a mesh once it is uploaded to the GPU.
pub fn render_only(mut mesh: Mesh) -> Mesh {
    mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
    mesh
}

/// Builds the terrain-only mesh of quadtree node `id`, which morphs to the shape its parent draws
/// when `over`, the relief of that parent, is given. Its box and its bounds hold it at every step
/// of the morph. Taking the shape from the relief reads no ground, so it costs the node nothing
/// that counts beside its own mesh.
///
/// `terrain` must be the face chart view of the face of the node.
pub fn coarse(terrain: &Terrain, over: Option<&Relief>, id: ChunkId) -> NodeData {
    let ((mesh, relief), frame) = (morphing_mesh(terrain, over, id), node_frame(terrain, id));
    let morphs = parent_reach(&mesh);
    let reach = morphs.unwrap_or(0.0);
    let mut bounds = Bounds::of((id, cells_of(terrain, id)), &mesh, &frame);
    bounds.radii.0 -= f64::from(reach);
    bounds.radii.1 += f64::from(reach);
    let aabb = mesh.get_aabb().map(|aabb| Aabb {
        half_extents: aabb.half_extents + Vec3A::splat(reach),
        ..aabb
    });
    NodeData {
        bounds,
        aabb,
        morphs: morphs.is_some(),
        relief: relief.map(Arc::new),
        mesh: render_only(mesh),
        frame,
    }
}

/// Returns the ground collider of chunk `coord`: the triangles of its finest mesh, in its frame, less the
/// cells of a cave mouth and of footprint `foot`, whose ground a cave or a region holds.
pub(super) fn ground(terrain: &Terrain, coord: IVec2, heights: &[Vec<f32>], foot: u64) -> Collider {
    let patch = chunk_patch(terrain, coord, heights);
    let portal = portal_in_chunk(terrain, coord);
    let origin = coord.as_vec2() * crate::world::CHUNK_SIZE;
    let step = crate::world::CHUNK_SIZE / patch.cells() as f32;
    let tris = patch.triangles_kept(|i, j, _| {
        let mouth = portal.is_some_and(|portal| portal.cuts(origin, step, (i, j)));
        !mouth && !cuts_cell(foot, step, (i, j))
    });
    Collider::trimesh_with_config(
        patch.positions().to_vec(),
        tris,
        TrimeshFlags::FIX_INTERNAL_EDGES,
    )
}

/// Returns the full grid of ground heights of chunk `coord` with the digs of `mods` taken out, and
/// whether any dig reached it. The rim of a cave mouth keeps its heights, see [`keep_rim`].
pub(super) fn dug_heights(
    terrain: &Terrain,
    coord: IVec2,
    mods: &ChunkMods,
) -> (Vec<Vec<f32>>, bool) {
    let mut heights = chunk_heights(terrain, coord, 1);
    let dug = mods
        .digs
        .apply_to_grid(terrain, coord, mods.planet, &mut heights);
    if dug {
        keep_rim(terrain, coord, &mut heights);
    }
    (heights, dug)
}

/// Removes from `scatter` the props and only the props on the reserved ground of the planet, measured in metres
/// on the sea level sphere. The ground cover keeps to the base, except on the square of the landing pad.
fn clear(scatter: &mut Scatter, terrain: &Terrain, warp: &Embedding) {
    let sea = |p: Vec3| warp.point(Vec3::new(p.x, 0.0, p.z));
    let frame = warp.frame();
    let reach = f64::from(crate::world::CHUNK_SIZE) * 2.0 + RESERVE_CLEARING;
    let Some(reserve) = terrain
        .globe()
        .reserve()
        .filter(|r| r.covers(frame.origin, reach))
    else {
        return;
    };
    let free = |p: &Placement, disc: bool| {
        let planet = frame.origin + frame.rot * sea(p.pos).as_dvec3();
        let off_disc = !reserve.covers(planet, RESERVE_CLEARING);
        (off_disc || !disc) && !terrain.globe().on_pad(planet, PAD_MARGIN)
    };
    scatter.props.retain(|p| free(p, true));
    scatter.grass.retain(|p| free(p, false));
}

/// Returns the scatter of chunk `coord` over its `heights`, cleared on the reserved ground and left
/// without the rocks of `taken`, and the embedding that places it. The grass around a cave mouth
/// thins out toward its lip, see [`keeps_grass`].
pub(in crate::world) fn planted(
    terrain: &Terrain,
    coord: IVec2,
    heights: &[Vec<f32>],
    taken: &Taken,
) -> (Scatter, Embedding) {
    let warp = Embedding::of(terrain, coord);
    let mut scatter = scatter_over(terrain, coord, heights);
    clear(&mut scatter, terrain, &warp);
    if let Some(portal) = portal_in_chunk(terrain, coord) {
        let centre = crate::world::scatter::chunk_center(coord);
        let clear_r = portal.hole() + CAVE_CLEARING;
        let at = |p: &Placement| centre + Vec2::new(p.pos.x, p.pos.z);
        scatter
            .props
            .retain(|p| at(p).distance(portal.entry_xz) >= clear_r);
        scatter.grass.retain(|p| keeps_grass(&portal, at(p)));
    }
    spare(&mut scatter.props, key(terrain, coord), taken);
    (scatter, warp)
}

/// Builds the ground cover mesh of chunk `coord` alone, for a chunk that was generated without
/// it. None when nothing small grows there.
pub fn ground_cover(terrain: &Terrain, coord: IVec2) -> Option<Mesh> {
    let (scatter, warp) = planted(
        terrain,
        coord,
        &chunk_heights(terrain, coord, 1),
        &Taken::default(),
    );
    let (embed, turn) = (|p| warp.point(p), |p| warp.turn(p));
    let rig = Rig {
        embed: &embed,
        turn: &turn,
    };
    (!scatter.grass.is_empty()).then(|| render_only(build_grass_on(&scatter, &rig)))
}

/// Generates the mesh at level `lod`, the colliders and the merged props of chunk `coord`, all in the
/// frame of the chunk: the main thread only inserts them. The ground cover is built only when `turfed` is
/// set. The rocks of `taken` are left out or drawn smaller.
///
/// `terrain` is the face chart view of the face of the chunk. Runs on any thread.
#[cfg(test)]
pub fn generate(
    terrain: &Terrain,
    coord: IVec2,
    (lod, turfed): (Lod, bool),
    taken: &Taken,
) -> ChunkData {
    let heights = chunk_heights(terrain, coord, 1);
    let (scatter, warp) = planted(terrain, coord, &heights, taken);
    let mesh = chunk_mesh(terrain, coord, &subsample(&heights, lod.stride()), lod);
    let (embed, turn) = (|p| warp.point(p), |p| warp.turn(p));
    let rig = Rig {
        embed: &embed,
        turn: &turn,
    };
    let grass = || render_only(build_grass_on(&scatter, &rig));
    let props = || render_only(merge_props_on(&scatter.props, &rig));
    let frame = warp.frame();
    ChunkData {
        shaped: Shaped::plain(mesh),
        grass: (turfed && !scatter.grass.is_empty()).then(grass),
        props: (!scatter.props.is_empty()).then(props),
        bodies: trunk_collider_on(&scatter.props, &rig),
        stone_bodies: stone_collider_on(&scatter.props, &rig),
        heights: ground(terrain, coord, &heights, 0),
        canopy: canopy_on(terrain, coord, (&scatter.props, &scatter.grass), &rig),
        stand: Stand::of(key(terrain, coord), &scatter.props, &rig, taken),
        lod: (lod, portal_in_chunk(terrain, coord).is_some()),
        frame,
        turfed,
    }
}
