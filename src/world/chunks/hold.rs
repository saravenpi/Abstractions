//! Merges held back while the children on the screen take the shape of their parent, so a merge
//! moves nothing, at every pace of the focus.

use super::Chunks;
use super::morph::MORPH_SECONDS;
use crate::world::globe::ChunkId;
use crate::world::globe::quadtree::{Changes, children};

/// Seconds past [`MORPH_SECONDS`] a merge may still wait: the frame in which its children land on
/// the shape of their parent comes after the frame that asked for it.
const SLACK: f64 = 0.1;

/// Seconds a merge waits at most, whatever its children show: a detail chunk that leaves coarsens
/// to the grid of its node first, a level or two of [`MORPH_SECONDS`] each after its rebuild, which
/// goes first in the queue, see [`super::work::start_work`]. Longer, and the merges behind a fast
/// focus keep the nodes the ground ahead needs (`tests_fly::fast`); shorter, and a fast turn low
/// merges over a chunk still on a finer grid (`tests_dive`).
const LONGEST: f64 = 2.5;

impl Chunks {
    /// Returns true when the child `kid` of a merging node shows the shape of its parent whole:
    /// drawn as a node at factor 1, not on the screen, or with no morph. A child drawn by its detail
    /// chunk is not: the chunk shows the child's own shape until it goes.
    fn whole(&self, kid: ChunkId) -> bool {
        let chunked = self.loaded.get(&kid).is_some_and(|loaded| loaded.shown);
        let node = self.nodes.live.get(&kid);
        let drawn =
            node.is_none_or(|node| !node.visible || node.morph.is_none_or(|shown| shown >= 1.0));
        drawn && !chunked
    }

    /// Takes out of `changes` the merge of every node whose children on the screen have not yet
    /// taken its shape whole, and returns true when it held one back. The children are on their
    /// way, see [`super::morph`], and the merge passes a moment later with nothing left to move.
    pub(super) fn hold(&mut self, changes: &mut Changes, now: f64) -> bool {
        let before = changes.merges.len();
        let asked = changes.merges.clone();
        self.nodes.held.retain(|id, _| asked.contains(id));
        let waits: Vec<ChunkId> = asked
            .into_iter()
            .filter(|id| self.waits(*id, now))
            .collect();
        changes.merges.retain(|id| !waits.contains(id));
        changes.merges.len() < before
    }

    /// Returns true when the merge of `id` waits at `now` seconds. It waits at any pace, but never
    /// longer than its children need to morph, [`MORPH_SECONDS`], from the frame it was first asked
    /// or the last frame a detail chunk of a child still coarsened to the grid of its node, see
    /// [`Chunks::leaving`], and never longer than [`LONGEST`] in all. A chunk already on that grid
    /// buys no more time: the merges behind a fast focus free the room the ground ahead needs.
    fn waits(&mut self, id: ChunkId, now: f64) -> bool {
        let kids = children(id);
        if kids.iter().all(|kid| self.whole(*kid)) {
            return false;
        }
        let leaving = kids.iter().any(|kid| self.leaving(*kid));
        let (first, clear) = self.nodes.held.entry(id).or_insert((now, now));
        if leaving {
            *clear = now;
        }
        now - *clear < f64::from(MORPH_SECONDS) + SLACK && now - *first < LONGEST
    }
}
