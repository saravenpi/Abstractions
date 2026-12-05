//! The geomorph of a detail chunk: a chunk that changes level moves nothing on the screen.
//!
//! A chunk drawn on a finer grid than before arrives as a mesh that carries the shape of the grid it
//! replaces as its morph target, see [`morph_toward`], drawn at factor 1, and eases to its own shape.
//! A chunk that goes coarser first eases to the shape of the coarser grid, then swaps. A new chunk
//! carries the shape of its leaf node, the 8 m grid of the far level, so it replaces the node with
//! no jump either. Once at rest the chunk draws its plain mesh, which keeps its turf.
//!
//! The weight and the tag of a mesh are always written in the frame and the command that gives the
//! mesh, see [`drawn_at`], so a mesh never shows for a frame with the factor of the last one.

use std::collections::HashMap;

use bevy::camera::primitives::{Aabb, MeshAabb};
use bevy::camera::visibility::NoAutoAabb;
use bevy::math::Vec3A;
use bevy::mesh::MeshTag;
use bevy::mesh::morph::MeshMorphWeights;
use bevy::prelude::*;

use super::build::render_only;
use super::dig::ChunkMods;
use super::hole::drawn_mesh;
use super::morph::{Morphed, drawn_at, eased, step, write};
use super::plan::Loaded;
use crate::world::Terrain;
use crate::world::globe::ChunkId;
use crate::world::mesh::{Lod, morph_toward};

/// A mesh ready to hand to the main thread, with the box that holds it at every step of its morph.
pub type Baked = (Mesh, Option<Aabb>);

/// A terrain mesh of a detail chunk built off-thread, and the mesh that brings it in without a jump.
pub struct Shaped {
    /// The mesh the chunk draws at rest.
    pub plain: Baked,
    /// The finer of the two levels with the shape of the coarser as its morph target, or nothing when
    /// both levels share one grid.
    pub morphing: Option<Baked>,
}

#[cfg(test)]
impl Shaped {
    /// Returns a mesh that arrives as it is.
    pub fn plain(mesh: Mesh) -> Self {
        Self {
            plain: baked(mesh),
            morphing: None,
        }
    }
}

/// A detail chunk on its way between two levels.
pub struct Blend {
    /// The factor drawn: 0 for the finer shape, 1 for the coarser.
    pub(super) shown: f32,
    /// The factor it goes to: 0 when it went finer, 1 when it goes coarser.
    aim: f32,
    /// The plain mesh the chunk draws once the factor reaches its aim, and its box.
    then: (Handle<Mesh>, Option<Aabb>),
}

impl Blend {
    /// Returns the weight and the tag of the mesh at the factor drawn now.
    pub fn weights(&self) -> (MeshMorphWeights, MeshTag) {
        drawn_at(self.shown)
    }
}

/// Returns `mesh` with its box grown by the farthest its morph target moves a vertex, and without its
/// CPU copy once uploaded.
fn baked(mesh: Mesh) -> Baked {
    let shifts = mesh.morph_targets().into_iter().flatten();
    let reach = shifts.map(|s| s.position.length()).fold(0.0, f32::max);
    let aabb = mesh.get_aabb().map(|aabb| Aabb {
        half_extents: aabb.half_extents + Vec3A::splat(reach),
        ..aabb
    });
    (render_only(mesh), aabb)
}

/// Builds the mesh of chunk `coord` at level `lod` from its full grid of `heights` with the digs of
/// `mods`, and, when the chunk draws level `from` now on another grid, the finer of the two with the
/// shape of the coarser. Runs on any thread.
pub fn shaped(
    terrain: &Terrain,
    coord: IVec2,
    heights: (&[Vec<f32>], bool),
    (lod, from): (Lod, Lod),
    mods: &ChunkMods,
) -> Shaped {
    let mesh = |lod: Lod| drawn_mesh(terrain, coord, heights, lod, mods);
    let plain = mesh(lod);
    let morphing = (lod.stride() != from.stride())
        .then(|| {
            let other = mesh(from);
            match lod.stride() < from.stride() {
                true => morph_toward(&plain, &other),
                false => morph_toward(&other, &plain),
            }
        })
        .flatten();
    Shaped {
        plain: baked(plain),
        morphing: morphing.map(baked),
    }
}

/// Adds the meshes of `shaped` to `meshes` and returns the one a chunk draws first, its box, and the
/// blend it starts: from the coarser shape to its own when `finer`, the other way otherwise. A mesh
/// with nothing to morph is drawn at once.
pub fn opening(
    meshes: &mut Assets<Mesh>,
    shaped: Shaped,
    finer: bool,
) -> (Handle<Mesh>, Option<Aabb>, Option<Blend>) {
    let plain = (meshes.add(shaped.plain.0), shaped.plain.1);
    let Some((mesh, aabb)) = shaped.morphing else {
        return (plain.0, plain.1, None);
    };
    let (shown, aim) = [(0.0, 1.0), (1.0, 0.0)][usize::from(finer)];
    let blend = Blend {
        shown,
        aim,
        then: plain,
    };
    (meshes.add(mesh), aabb, Some(blend))
}

/// Gives `entity` the mesh `mesh` with its box `aabb`, at the factor of `blend`, or with no morph.
pub fn draw(
    commands: &mut Commands,
    entity: Entity,
    (mesh, aabb): (Handle<Mesh>, Option<Aabb>),
    blend: Option<&Blend>,
) {
    let mut chunk = commands.entity(entity);
    chunk.try_insert(Mesh3d(mesh));
    if let Some(aabb) = aabb {
        chunk.try_insert((aabb, NoAutoAabb));
    }
    match blend {
        Some(blend) => chunk.try_insert(blend.weights()),
        None => chunk.try_remove::<(MeshMorphWeights, MeshTag)>(),
    };
}

/// Moves the factor of chunk `l`, drawn on the screen, one frame of `delta` seconds towards its aim,
/// and swaps in its plain mesh once there. Returns true when it has no blend left.
fn ease(commands: &mut Commands, l: &mut Loaded, delta: f32, drawn: &mut Morphed) -> bool {
    let Some(blend) = l.detail.blend.as_mut() else {
        return true;
    };
    let next = eased(blend.shown, blend.aim, delta);
    if step(next) != step(blend.shown) {
        let Ok((mut weights, mut tag)) = drawn.get_mut(l.entity) else {
            return false;
        };
        write(&mut weights, &mut tag, step(next));
    }
    blend.shown = next;
    if next != blend.aim {
        return false;
    }
    let then = blend.then.clone();
    l.detail.blend = None;
    draw(commands, l.entity, then, None);
    true
}

/// Moves every detail chunk on the screen that is between two levels, see [`ease`]. A hidden chunk
/// waits in the shape it shows first. Returns true when none moves.
pub fn advance(
    commands: &mut Commands,
    loaded: &mut HashMap<ChunkId, Loaded>,
    delta: f32,
    drawn: &mut Morphed,
) -> bool {
    let mut rested = true;
    for l in loaded.values_mut().filter(|l| l.shown) {
        rested &= ease(commands, l, delta, drawn);
    }
    rested
}
