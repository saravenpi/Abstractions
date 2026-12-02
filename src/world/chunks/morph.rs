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
use super::grow::path_of;
use super::nodes::Node;
use super::pace::Pace;
use super::reach::Reach;
use super::scene::Scene;
use crate::world::Terrain;
use crate::world::globe::ChunkId;
use crate::world::globe::quadtree::{Changes, Path, Tree, children, parent};

/// Seconds a node takes at most to go from its own shape to the shape of its parent, or back.
pub const MORPH_SECONDS: f32 = 0.4;

/// Steps the factor is drawn in: the tag of a mesh holds the step, the ground shader divides it by
/// this number, and the weight of the morph target is the same fraction. `ground.wesl` holds the
/// same value.
pub const STEPS: u32 = 255;

/// Metres the focus moves before the factors of nodes at rest are worked out again.
const STILL: f64 = 0.25;

/// The entities whose morph is written: the weight of the morph target and the tag of the mesh.
type Morphed<'w, 's> = Query<'w, 's, (&'static mut MeshMorphWeights, &'static mut MeshTag)>;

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
    let weights = MeshMorphWeights::Value { weights: vec![1.0] };
    (weights, MeshTag::new(STEPS))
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
fn write(weights: &mut MeshMorphWeights, tag: &mut MeshTag, step: u32) {
    if let MeshMorphWeights::Value { weights } = weights {
        weights.fill(step as f32 / STEPS as f32);
    }
    tag.value = step;
}

/// Moves `node` towards the factor `wanted` over a frame of `delta` seconds and writes the step it
/// reaches to its entity when the step changed. A node that is not on the screen jumps: to its own
/// shape when it is split, since it comes back when its children merge into it, and to the shape of
/// its parent when it is not, since it is new. Returns true when the node is at rest.
fn advance(node: &mut Node, (wanted, split): (f32, bool), delta: f32, drawn: &mut Morphed) -> bool {
    let Some(shown) = node.morph else {
        return true;
    };
    let rest = [f32::from(u8::from(!split)), wanted][usize::from(node.visible)];
    let next = match node.visible {
        true => eased(shown, wanted, delta),
        false => rest,
    };
    if step(next) != step(shown) {
        let Ok((mut weights, mut tag)) = drawn.get_mut(node.entity) else {
            return false;
        };
        write(&mut weights, &mut tag, step(next));
    }
    node.morph = Some(next);
    next == rest
}

impl Chunks {
    /// Takes out of `changes` the merge of every node whose children on the screen have not yet
    /// taken its shape whole, and returns true when it held one back. The children are on their
    /// way, see [`wanted`], and the merge passes a moment later with nothing left to move.
    ///
    /// A focus that flies fast holds nothing back: a merge frees the room the ground ahead needs,
    /// and that ground must be there before the fog shows it.
    pub(super) fn hold(&self, changes: &mut Changes) -> bool {
        if self.motion.pace != Pace::Calm {
            return false;
        }
        let before = changes.merges.len();
        let whole = |kid: ChunkId| {
            let node = self.nodes.live.get(&kid);
            node.is_none_or(|node| !node.visible || node.morph.is_none_or(|shown| shown >= 1.0))
        };
        changes
            .merges
            .retain(|id| children(*id).into_iter().all(whole));
        changes.merges.len() < before
    }
}

/// Moves the morph of every coarse node towards the factor the focus gives it. Once every node is
/// at rest nothing is worked out again until the focus moves by [`STILL`] metres or a node appears,
/// goes, splits or merges.
pub fn morph(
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
    let tree = &chunks.tree;
    let mut rested = true;
    for (id, node) in chunks.nodes.live.iter_mut() {
        let aim = match node.morph {
            Some(_) => (wanted(tree, &path, *id), tree.is_split(*id)),
            None => (0.0, false),
        };
        rested &= advance(node, aim, delta, &mut drawn);
    }
    chunks.nodes.rested = rested.then_some(key);
}
