//! Geomorphing of the coarse nodes: every node on the screen is drawn part way between its own
//! shape and the shape its parent draws, by the distance of the focus, so a split or a merge of
//! the quadtree moves nothing.
//!
//! The mesh of a node carries the shape of its parent in plain vertex attributes, see
//! [`crate::world::mesh::morphing_mesh`]. The tag of the mesh holds the factor, and the vertex stages of
//! the ground mix the two shapes by it, position, normal and colour, in every pass that draws the mesh.
//! Nothing else is drawn, no mesh is built for it, and no Bevy morph target is used: their weights and
//! targets lived in one storage buffer shared by every mesh, which grew with the terrain.
//!
//! The factor a node wants follows the distance, see [`crate::world::globe::quadtree::View::morph`].
//! The factor it is drawn with moves towards it at a bounded speed, so a node that arrives late or a
//! focus that flies fast still shows no step. A focus that leaps, a respawn or a teleport, shows
//! nothing smooth to hide: there every morph lands at once until the ground at the spot is at rest,
//! so no ground is drawn in the shape of a coarser level, above or below where it rests.

use bevy::mesh::MeshTag;
use bevy::prelude::*;

use super::Chunks;
use super::blend;
use super::budget::{Budget, COVERED};
use super::grow::path_of;
use super::nodes::Node;
use super::reach::Reach;
use super::scene::Scene;
use crate::world::Terrain;
use crate::world::globe::ChunkId;
use crate::world::globe::quadtree::{Path, Tree, parent};

/// Seconds a node takes at most to go from its own shape to the shape of its parent, or back.
pub const MORPH_SECONDS: f32 = 0.4;

/// Steps the factor is drawn in: the tag of a mesh holds the step, and the vertex stages of the ground
/// divide it by this number. `ground/parent.wesl` holds the same value.
pub const STEPS: u32 = 255;

/// Metres the focus moves before the factors of nodes at rest are worked out again.
const STILL: f64 = 0.25;

/// The entities whose morph is written: the tag of the mesh.
pub(super) type Morphed<'w, 's> = Query<'w, 's, &'static mut MeshTag>;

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
pub fn as_parent() -> MeshTag {
    drawn_at(1.0)
}

/// Returns the tag of a mesh drawn at `factor`: the one value the vertices, the normals and the colours
/// all read, so they never differ for a frame.
pub fn drawn_at(factor: f32) -> MeshTag {
    MeshTag::new(step(factor))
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

/// Writes the step `step` to the tag of a node, in place.
pub(super) fn write(tag: &mut MeshTag, step: u32) {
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
        let Ok(mut tag) = drawn.get_mut(node.entity) else {
            return false;
        };
        write(&mut tag, step(next));
    }
    node.morph = Some(next);
    next == wanted
}

/// Moves the morph of every coarse node on the screen towards the factor the focus gives it, and
/// of every detail chunk between two levels, see [`super::blend`]. Once everything is at rest
/// nothing is worked out again until the focus moves by [`STILL`] metres or a node appears, goes,
/// splits or merges. A leaf with a detail chunk goes to its own shape, the shape the chunk shows
/// first. A node on the screen that comes to rest in its own shape asks the draw cut to look again:
/// its children, or its detail chunk, may now take its place. Behind the loading or the boot screen,
/// with the [`COVERED`] budget, nothing shows, so every morph lands at once and the ground settles
/// without waiting a morph for each level. After a leap of the focus they land at once too, until
/// the ground at the spot it reached is at rest: see [`Chunks::land`].
pub fn morph(
    mut commands: Commands,
    mut chunks: ResMut<Chunks>,
    scene: Scene,
    (terrain, reach, budget): (Res<Terrain>, Option<Res<Reach>>, Option<Res<Budget>>),
    mut drawn: Morphed,
) {
    let Some(at) = scene.at().filter(|_| !chunks.far.active()) else {
        return;
    };
    let key = ((at / STILL).floor().as_ivec3(), chunks.stamp);
    if chunks.nodes.rested == Some(key) {
        chunks.land(at);
        return;
    }
    let reach = reach.as_deref().copied().unwrap_or(Reach::of(None));
    let path = path_of(&chunks, &terrain, at, &reach);
    let covered = budget.is_none_or(|budget| budget.0 == COVERED) || chunks.motion.leapt;
    let delta = [scene.delta() as f32, f32::INFINITY][usize::from(covered)];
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
    chunks.land(at);
    if landed && chunks.drawn.is_some() {
        chunks.redraw();
    }
}
