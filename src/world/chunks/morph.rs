//! Geomorphing of the coarse nodes: every node on the screen is drawn part way between its own
//! shape and the shape its parent draws, by the distance of the focus, so a split or a merge of
//! the quadtree moves nothing.
//!
//! The mesh of a node carries the shape of its parent as a morph target, see
//! [`crate::world::mesh::morphing_mesh`]. Its weight moves the vertices and turns the normals in
//! every pass that draws the mesh, and the tag of the mesh gives the ground shader the same
//! factor for the colours. Nothing else is drawn and no mesh is built for it.
//!
//! The factor a node wants follows the distance, see [`crate::world::globe::quadtree::View::morph`].
//! The factor it is drawn with moves towards it at a bounded speed, so a node that arrives late or a
//! focus that jumps still shows no step.

use bevy::mesh::MeshTag;
use bevy::mesh::morph::MeshMorphWeights;
use bevy::prelude::*;

use super::Chunks;
use super::blend;
use super::grow::path_of;
use super::nodes::Node;
use super::reach::Reach;
use super::scene::Scene;
use crate::world::Terrain;
use crate::world::globe::ChunkId;
use crate::world::globe::quadtree::{Path, Tree, parent};

/// Seconds a node takes at most to go from its own shape to the shape of its parent, or back.
pub const MORPH_SECONDS: f32 = 0.4;

/// Steps the factor is drawn in: the tag of a mesh holds the step, the ground shader divides it by
/// this number, and the weight of the morph target is the same fraction. `ground.wesl` holds the
/// same value.
pub const STEPS: u32 = 255;

/// Metres the focus moves before the factors of nodes at rest are worked out again.
const STILL: f64 = 0.25;

/// The entities whose morph is written: the weight of the morph target and the tag of the mesh.
pub(super) type Morphed<'w, 's> =
    Query<'w, 's, (&'static mut MeshMorphWeights, &'static mut MeshTag)>;

/// Returns the step a node at `factor` is drawn at, from 0 to [`STEPS`].
pub fn step(factor: f32) -> u32 {
    (factor.clamp(0.0, 1.0) * STEPS as f32).round() as u32
}

/// Returns the factor a node drawn at `shown` is drawn at after a frame of `delta` seconds on its
/// way to `wanted`: no farther than the frame allows, and exactly `wanted` once within reach.
pub fn eased(shown: f32, wanted: f32, delta: f32) -> f32 {
    let most = delta.max(0.0) / MORPH_SECONDS;
    match (wanted - shown).abs() <= most {
        true => wanted,
        false => shown + most.copysign(wanted - shown),
    }
}

/// Returns what a node whose mesh morphs is spawned with: drawn whole in the shape of its parent.
pub fn as_parent() -> (MeshMorphWeights, MeshTag) {
    drawn_at(1.0)
}

/// Returns the weight and the tag of a mesh drawn at `factor`, written together so the vertices
/// and the colours never differ for a frame.
pub fn drawn_at(factor: f32) -> (MeshMorphWeights, MeshTag) {
    let step = step(factor);
    let weights = MeshMorphWeights::Value {
        weights: vec![step as f32 / STEPS as f32],
    };
    (weights, MeshTag::new(step))
}

/// Returns the factor node `id` should be drawn at. A node that is split, or about to be, keeps its
/// own shape, which is the shape its children arrive in. A node whose parent merges takes the
/// shape of that parent whole. In between the distance of the focus decides.
fn wanted(tree: &Tree, path: &Path, id: ChunkId) -> f32 {
    if tree.is_split(id) {
        return 0.0;
    }
    if parent(id).is_some_and(|up| path.merges(up)) {
        return 1.0;
    }
    match path.splits(id) {
        true => 0.0,
        false => path.view.morph(id),
    }
}

/// Writes the step `step` to the weight and the tag of a node, in place.
pub(super) fn write(weights: &mut MeshMorphWeights, tag: &mut MeshTag, step: u32) {
    if let MeshMorphWeights::Value { weights } = weights {
        weights.fill(step as f32 / STEPS as f32);
    }
    tag.value = step;
}

/// Moves `node` towards the factor `wanted` over a frame of `delta` seconds and writes the step it
/// reaches to its entity when the step changed. A node that is not on the screen keeps the factor
/// it was last drawn at: a parent hidden under its children is wholly its own shape, the shape
/// they take before they merge into it, and a new node is wholly its parent's, which it replaces.
/// Returns true when the node is at rest.
fn advance(node: &mut Node, wanted: f32, delta: f32, drawn: &mut Morphed) -> bool {
    let Some(shown) = node.morph.filter(|_| node.visible) else {
        return true;
    };
    let next = eased(shown, wanted, delta);
    if step(next) != step(shown) {
        let Ok((mut weights, mut tag)) = drawn.get_mut(node.entity) else {
            return false;
        };
        write(&mut weights, &mut tag, step(next));
    }
    node.morph = Some(next);
    next == wanted
}

/// Moves the morph of every coarse node on the screen towards the factor the focus gives it, and
/// of every detail chunk between two levels, see [`super::blend`]. Once everything is at rest
/// nothing is worked out again until the focus moves by [`STILL`] metres or a node appears, goes,
/// splits or merges. A leaf with a detail chunk goes to its own shape, the shape the chunk shows
/// first. A node on the screen that comes to rest in its own shape asks the draw cut to look again:
/// its children, or its detail chunk, may now take its place.
pub fn morph(
    mut commands: Commands,
    mut chunks: ResMut<Chunks>,
    scene: Scene,
    (terrain, reach): (Res<Terrain>, Option<Res<Reach>>),
    mut drawn: Morphed,
) {
    let Some(at) = scene.at().filter(|_| !chunks.far.active()) else {
        return;
    };
    let key = ((at / STILL).floor().as_ivec3(), chunks.stamp);
    if chunks.nodes.rested == Some(key) {
        return;
    }
    let reach = reach.as_deref().copied().unwrap_or(Reach::of(None));
    let path = path_of(&chunks, &terrain, at, &reach);
    let delta = scene.delta() as f32;
    let chunks = &mut *chunks;
    let (tree, mut rested, mut landed) = (&chunks.tree, true, false);
    for (id, node) in chunks.nodes.live.iter_mut() {
        let before = node.morph.filter(|_| node.visible);
        let aim = [wanted(tree, &path, *id), 0.0][usize::from(chunks.loaded.contains_key(id))];
        rested &= advance(node, aim, delta, &mut drawn);
        landed |= before.is_some_and(|shown| shown > 0.0) && node.morph == Some(0.0);
    }
    rested &= blend::advance(&mut commands, &mut chunks.loaded, delta, &mut drawn);
    chunks.nodes.rested = rested.then_some(key);
    if landed && chunks.drawn.is_some() {
        chunks.redraw();
    }
}
