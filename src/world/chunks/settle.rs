//! Where the draw cut stops: a node gives way to its four children, or to its detail chunk, only
//! once it draws its own shape whole, the shape they first show. So the ground never jumps by the
//! rest of a morph, and no level is skipped on the way down.

use std::collections::HashSet;

use super::Chunks;
use crate::world::globe::quadtree::{Tree, children};
use crate::world::globe::{ChunkId, Face};

/// What the cut asks of each node: whether its mesh exists, and whether it draws its own shape at
/// rest, the shape its four children take when they first show.
pub struct Ready<'a> {
    /// Returns true when the mesh of a node exists.
    pub has: &'a dyn Fn(ChunkId) -> bool,
    /// Returns true when a node is drawn whole in its own shape, or has no other shape.
    pub settled: &'a dyn Fn(ChunkId) -> bool,
}

/// Adds to `out` the nodes drawn under `id`: its children when all four have a mesh and `id` is
/// settled, or has no mesh to draw, else itself. A node still part way to the shape of its parent
/// stays on the screen until it is wholly its own, so its children never arrive in a shape it does
/// not show, and no level is skipped on the way down.
fn descend(tree: &Tree, ready: &Ready, id: ChunkId, out: &mut HashSet<ChunkId>) {
    let kids = children(id);
    let own = (ready.has)(id);
    let opens = !own || (ready.settled)(id);
    if tree.is_split(id) && opens && kids.iter().all(|kid| (ready.has)(*kid)) {
        for kid in kids {
            descend(tree, ready, kid, out);
        }
    } else if own {
        out.insert(id);
    }
}

/// Returns the nodes to draw: the deepest nodes of `tree` whose mesh exists, as far down as
/// whole groups of four children are ready and their parent is settled, see [`Ready`]. No drawn
/// node covers another.
pub fn cut_of(tree: &Tree, ready: &Ready) -> HashSet<ChunkId> {
    let mut out = HashSet::new();
    for face in Face::ALL {
        let root = ChunkId {
            face,
            level: 0,
            x: 0,
            y: 0,
        };
        descend(tree, ready, root, &mut out);
    }
    out
}

/// Returns the nodes to draw when every node with a mesh is settled: the deepest nodes of `tree`
/// whose mesh exists, as far down as whole groups of four children are ready.
#[cfg(test)]
pub fn visible(tree: &Tree, has: &dyn Fn(ChunkId) -> bool) -> HashSet<ChunkId> {
    cut_of(
        tree,
        &Ready {
            has,
            settled: &|_| true,
        },
    )
}

impl Chunks {
    /// Returns true when node `id` draws its own shape whole, or has no other shape to draw.
    pub(super) fn settled(&self, id: ChunkId) -> bool {
        let node = self.nodes.live.get(&id);
        node.is_none_or(|node| node.morph.is_none_or(|shown| shown <= 0.0))
    }

    /// Asks the draw cut to look again on the next frame, while what it drew stays drawn and the
    /// globe stays covered: the stamp it last drew for only ever grows, so one less never matches.
    pub(super) fn redraw(&mut self) {
        self.drawn = Some(self.stamp.wrapping_sub(1));
    }

    /// Returns the draw cut: the nodes on the screen, each drawn by its node or its detail chunk.
    pub fn cut(&self) -> HashSet<ChunkId> {
        let ready = Ready {
            has: &|id| self.nodes.has(id),
            settled: &|id| self.settled(id),
        };
        cut_of(&self.tree, &ready)
    }

    /// Returns true when the detail chunk of `id` draws in place of its node: it is loaded and the
    /// node is settled in its own shape, which is the shape the chunk shows first.
    pub(super) fn chunk_drawn(&self, id: ChunkId) -> bool {
        self.loaded.contains_key(&id) && self.settled(id)
    }
}
