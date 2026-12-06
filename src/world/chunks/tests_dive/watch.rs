//! What a dive records every frame: each node and detail chunk on the screen with the factor it is
//! drawn at, every jump of a factor faster than a morph allows, every swap that changes the shape on
//! the screen, every mesh whose tag, the factor its vertex stages read, is not the factor counted, and
//! what the frame cost.

use std::collections::{HashMap, HashSet};

use bevy::mesh::MeshTag;
use bevy::prelude::*;

use super::super::Chunks;
use super::super::morph::{MORPH_SECONDS, STEPS, step};
use super::super::plan::Loaded;
use super::super::tests_fly::rig::Laps;
use super::shape::at;
use crate::world::globe::ChunkId;
use crate::world::globe::quadtree::{children, parent};

/// The nodes on the screen and the factor each is drawn at.
type Shown = HashMap<ChunkId, Option<f32>>;

/// The detail chunks on the screen, with the stride of their grid and their blend factor.
type Drawn = HashMap<ChunkId, (usize, Option<f32>)>;

/// Grid stride of the far level, the grid of a leaf node.
const LEAF_STRIDE: usize = 4;

/// What a frame cost the streaming chain.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cost {
    /// Processor milliseconds of the chain on the main thread.
    pub millis: f64,
    /// Nodes that got a mesh.
    pub born: usize,
    /// Nodes that lost theirs.
    pub gone: usize,
    /// Meshes added.
    pub meshes: usize,
    /// Bytes of vertices of the meshes added, the parent shape of those that morph included.
    pub bytes: usize,
    /// Meshes added with a Bevy morph target, which no terrain mesh may have.
    pub targets: usize,
}

/// The record of a flight.
#[derive(Default)]
pub struct Watch {
    /// The nodes on the screen last frame and the factor each was drawn at.
    nodes: Shown,
    /// The chunks on the screen last frame, with the stride of their grid and their blend factor.
    chunks: Drawn,
    /// The meshes seen so far.
    meshes: HashSet<AssetId<Mesh>>,
    /// The nodes that had a mesh last frame.
    live: HashSet<ChunkId>,
    /// The nodes that have a mesh and no other shape than their parent's own, the deepest levels,
    /// which share one grid: those of the last frame, and while a frame is looked at, of it too.
    flat: HashSet<ChunkId>,
    /// Every swap or jump the player could see, in words.
    pub pops: Vec<String>,
    /// The cost of every frame.
    pub costs: Vec<Cost>,
}

impl Watch {
    /// Notes what a frame of `delta` seconds drew and cost in `world`. The first frame only sets the
    /// record: what it holds was built before the flight, not in that frame.
    pub fn look(&mut self, world: &World, delta: f32) {
        let chunks = world.resource::<Chunks>();
        let visible = chunks.nodes.live.iter().filter(|(_, n)| n.visible);
        let nodes: Shown = visible.map(|(id, n)| (*id, n.morph)).collect();
        let shown = chunks.loaded.iter().filter(|(_, l)| l.shown);
        let blend = |l: &Loaded| l.detail.blend.as_ref().map(|b| b.shown);
        let drawn: Drawn = shown
            .map(|(id, l)| (*id, (l.detail.lod.stride(), blend(l))))
            .collect();
        let most = delta / MORPH_SECONDS + 1.0 / STEPS as f32;
        let flat = chunks.nodes.live.iter().filter(|(_, n)| n.morph.is_none());
        let flat: HashSet<ChunkId> = flat.map(|(id, _)| *id).collect();
        self.flat.extend(flat.iter().copied());
        let first = self.live.is_empty();
        self.tags(world);
        if !first {
            self.jumps(&nodes, &drawn, most);
            self.nodes_joined(&nodes, &drawn, most);
            self.chunks_joined(&nodes, &drawn, most);
        }
        let live: HashSet<ChunkId> = chunks.nodes.live.keys().copied().collect();
        let mut cost = self.added(world.resource::<Assets<Mesh>>());
        cost.millis = world.resource::<Laps>().millis.iter().sum();
        cost.born = live.difference(&self.live).count();
        cost.gone = self.live.difference(&live).count();
        if !first {
            self.costs.push(cost);
        }
        self.flat = flat;
        (self.nodes, self.chunks, self.live) = (nodes, drawn, live);
    }

    /// Notes every factor on the screen in both frames that moved more than `most`, what a frame
    /// allows with one step of slack. A chunk that changed its grid is checked by
    /// [`Self::chunks_joined`].
    fn jumps(&mut self, nodes: &Shown, drawn: &Drawn, most: f32) {
        let mut check = |what: &str, id: &ChunkId, before: Option<f32>, now: Option<f32>| {
            let (Some(before), Some(now)) = (before, now) else {
                return;
            };
            if (now - before).abs() > most {
                self.pops
                    .push(format!("{what} {id:?} jumped from {before} to {now}"));
            }
        };
        for (id, now) in nodes {
            check("node", id, self.nodes.get(id).copied().flatten(), *now);
        }
        for (id, (stride, now)) in drawn {
            let before = self.chunks.get(id).filter(|(was, _)| was == stride);
            check("chunk", id, before.and_then(|(_, f)| *f), *now);
        }
    }

    /// Notes every node that joined the screen in a shape other than the one it replaced: children
    /// in place of a parent drawn part way, a parent in place of children or of a detail chunk not
    /// in its shape. A chunk on the grid of its leaf with no blend has the shape of that leaf, and a
    /// flat leaf has the shape of its parent, so a parent may replace such chunks of flat children.
    fn nodes_joined(&mut self, nodes: &Shown, drawn: &Drawn, most: f32) {
        let left = |id: &ChunkId| {
            self.nodes
                .get(id)
                .filter(|_| !nodes.contains_key(id))
                .copied()
        };
        let mut pops = Vec::new();
        for (id, now) in nodes.iter().filter(|(id, _)| !self.nodes.contains_key(*id)) {
            let up = parent(*id).and_then(|up| left(&up));
            let kids: Vec<Option<f32>> = children(*id).iter().filter_map(left).collect();
            let unchunked = self.chunks.get(id).filter(|_| !drawn.contains_key(id));
            let fine = match (up, kids.is_empty(), unchunked) {
                (Some(before), _, _) => at(*now, 1.0, most) && at(before, 0.0, 0.0),
                (None, false, _) => {
                    at(*now, 0.0, most) && kids.iter().all(|kid| at(*kid, 1.0, 0.0))
                }
                (None, true, Some((stride, blend))) => {
                    at(*now, 0.0, most) && *stride == LEAF_STRIDE && blend.is_none()
                }
                (None, true, None) => true,
            };
            if !fine || self.unlike(*id, drawn, *now) {
                pops.push(format!(
                    "node {id:?} joined at {now:?} over {up:?} {kids:?} {unchunked:?}"
                ));
            }
        }
        self.pops.extend(pops);
    }

    /// Returns true when a chunk of a child of `id` left the screen as `id`, drawn at `now`, joined in
    /// another shape: a chunk off the grid of its leaf, mid-blend, or over a leaf with a shape of its own.
    fn unlike(&self, id: ChunkId, drawn: &Drawn, now: Option<f32>) -> bool {
        children(id).iter().any(|kid| {
            let left = self.chunks.get(kid).filter(|_| !drawn.contains_key(kid));
            let alike = left.is_some_and(|chunk| *chunk == (LEAF_STRIDE, None))
                && self.flat.contains(kid)
                && at(now, 0.0, 0.0);
            left.is_some() && !alike
        })
    }

    /// Returns the factor of the node a chunk replaced: its leaf, or the nearest node above it that
    /// left the screen when every node in between has no other shape than that one, since the
    /// deepest levels share one grid.
    fn replaced(&self, nodes: &Shown, id: ChunkId) -> Option<Option<f32>> {
        let mut here = Some(id);
        while let Some(node) = here {
            let left = self.nodes.get(&node).filter(|_| !nodes.contains_key(&node));
            if let Some(factor) = left {
                return Some(*factor);
            }
            here = parent(node).filter(|_| self.flat.contains(&node));
        }
        None
    }

    /// Notes every chunk that joined the screen in a shape other than the node it replaced, or
    /// changed its grid without starting a morph from the shape it showed.
    fn chunks_joined(&mut self, nodes: &Shown, drawn: &Drawn, most: f32) {
        let mut pops = Vec::new();
        for (id, (stride, blend)) in drawn {
            let blended = |end: f32| blend.is_some_and(|f| (f - end).abs() <= most);
            let first = blended(1.0) || (*stride == LEAF_STRIDE && blend.is_none());
            let fine = match self.chunks.get(id) {
                Some((was, _)) if was == stride => true,
                Some((was, _)) => blended([0.0, 1.0][usize::from(stride < was)]),
                None => {
                    self.replaced(nodes, *id)
                        .is_some_and(|node| at(node, 0.0, 0.0))
                        && first
                }
            };
            if !fine {
                pops.push(format!(
                    "chunk {id:?} showed at stride {stride} blend {blend:?}"
                ));
            }
        }
        self.pops.extend(pops);
    }

    /// Notes every node and detail chunk on the screen whose tag is not the step of the factor it is
    /// drawn at: the vertex stages would draw it in another shape than the one counted. A mesh with no
    /// other shape has no tag.
    fn tags(&mut self, world: &World) {
        let chunks = world.resource::<Chunks>();
        let nodes = chunks.nodes.live.iter().filter(|(_, n)| n.visible);
        let nodes = nodes.map(|(id, n)| (*id, n.entity, n.morph));
        let blend = |l: &Loaded| l.detail.blend.as_ref().map(|b| b.shown);
        let shown = chunks.loaded.iter().filter(|(_, l)| l.shown);
        let chunks = shown.map(|(id, l)| (*id, l.entity, blend(l)));
        for (id, entity, factor) in nodes.chain(chunks) {
            let tag = world.get::<MeshTag>(entity).map(|tag| tag.value);
            if tag != factor.map(step) {
                self.pops
                    .push(format!("{id:?} drawn at {factor:?} with the tag {tag:?}"));
            }
        }
    }

    /// Returns the count and the bytes of the meshes added since the last frame.
    fn added(&mut self, meshes: &Assets<Mesh>) -> Cost {
        let mut cost = Cost::default();
        let new: Vec<AssetId<Mesh>> = meshes
            .ids()
            .filter(|id| !self.meshes.contains(id))
            .collect();
        for mesh in new.iter().filter_map(|id| meshes.get(*id)) {
            cost.meshes += 1;
            cost.bytes += mesh.get_vertex_buffer_size();
            cost.targets += usize::from(mesh.morph_targets().is_some());
        }
        self.meshes.extend(new);
        cost
    }
}
