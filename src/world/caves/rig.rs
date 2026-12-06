//! The shared setup of the cave tests: the first caves of a world, the triangles of a shell and of
//! the ground around its mouth and what a ray dropped on its collider finds.

use avian3d::prelude::*;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::kind::{CaveKind, Mouth};
use super::mesh::build_cave_shell;
use super::mouth::{Rim, rim};
use super::ore::Ores;
use super::plan::{CavePlan, CavePortal, build_plan, portal_in_cell};
use crate::world::mesh::{Frame, Lod, chunk_heights, chunk_mesh};
use crate::world::{CHUNK_SIZE, Terrain};

/// Metres within which two vertices are the same one: far over the rounding of two frames, far
/// under the 2 m grid.
const SAME: f32 = 2e-3;

/// Metres inside the hole radius within which every place is inside the rim, whatever its steps.
pub(super) const WELL_INSIDE: f32 = 2.3;

/// A triangle as its three corners.
pub(super) type Tri = [Vec3; 3];

/// Returns the first cave portals of `terrain`, at most `most`, found by scanning its 320 m cells.
pub(super) fn portals(terrain: &Terrain, most: usize) -> Vec<CavePortal> {
    let cells = (-8..=8).flat_map(|x| (-8..=8).map(move |z| IVec2::new(x, z)));
    let found: Vec<CavePortal> = cells
        .filter_map(|cell| portal_in_cell(terrain, cell))
        .take(most)
        .collect();
    assert!(!found.is_empty(), "no cave in the scanned cells");
    found
}

/// Returns the first caves of `terrain`, at most `most`, found by scanning its 320 m cells.
pub(super) fn caves(terrain: &Terrain, most: usize) -> Vec<CavePlan> {
    let found = portals(terrain, most).into_iter();
    found.map(|portal| build_plan(terrain, portal)).collect()
}

/// Returns the cave of the first portal of `terrain` built again as a cave of `kind` opening by
/// `mouth`, whatever the ground there would choose: every shape on the same ground.
pub(super) fn forced(terrain: &Terrain, kind: CaveKind, mouth: Mouth) -> CavePlan {
    let portal = portals(terrain, 1)[0];
    build_plan(
        terrain,
        CavePortal {
            kind,
            mouth,
            ..portal
        },
    )
}

/// Returns the triangles of `mesh`, a triangle list drawn by its indices, or in vertex order without.
pub(super) fn triangles(mesh: &Mesh) -> Vec<Tri> {
    let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("missing positions");
    };
    let order: Vec<usize> = mesh
        .indices()
        .map_or_else(|| (0..pos.len()).collect(), |i| i.iter().collect());
    let corners = order.as_chunks::<3>().0.iter();
    corners
        .map(|t| [t[0], t[1], t[2]].map(|i| Vec3::from(pos[i])))
        .collect()
}

/// Returns the triangles of the ground mesh of the chunk of the mouth of `plan` at level `lod`, in
/// `cave`, the frame of the cave: those within reach of the mouth and of the stones around it.
pub(super) fn ground(terrain: &Terrain, plan: &CavePlan, cave: &Frame, lod: Lod) -> Vec<Tri> {
    let coord = (plan.entry_xz / CHUNK_SIZE).floor().as_ivec2();
    let heights = chunk_heights(terrain, coord, lod.stride());
    let mesh = chunk_mesh(terrain, coord, &heights, lod);
    let chunk = Frame::at(terrain, (coord.as_vec2() + Vec2::splat(0.5)) * CHUNK_SIZE);
    let carried = |v: Vec3| cave.local(chunk.origin + chunk.rot * v.as_dvec3());
    let reach = plan.hole() + 16.0;
    let near = |t: &Tri| t.iter().any(|v| Vec2::new(v.x, v.z).length() < reach);
    let all = triangles(&mesh).into_iter().map(|t| t.map(carried));
    all.filter(near).collect()
}

/// Returns how many of `tris` have an edge from `a` to `b`, either way round.
pub(super) fn sharing(tris: &[Tri], a: Vec3, b: Vec3) -> usize {
    let has = |t: &Tri, p: Vec3| t.iter().any(|v| v.distance(p) < SAME);
    tris.iter().filter(|t| has(t, a) && has(t, b)).count()
}

/// Returns the rim of the mouth of `plan` and the shell built on it: its triangles and its collider.
pub(super) fn shell(terrain: &Terrain, plan: &CavePlan) -> (Rim, Vec<Tri>, Collider) {
    let frame = Frame::at(terrain, plan.entry_xz);
    let lip = rim(terrain, plan, &frame);
    let built = build_cave_shell(plan, &lip, &Ores::new(terrain, &frame));
    (lip, triangles(&built.mesh), built.collider)
}

/// Returns the height of the first face of `collider` under frame position `from`, if any.
pub(super) fn under(collider: &Collider, from: Vec3) -> Option<f32> {
    let hit = collider.cast_ray(Vec3::ZERO, Quat::IDENTITY, from, Vec3::NEG_Y, 40.0, true);
    hit.map(|(far, _)| from.y - far)
}
