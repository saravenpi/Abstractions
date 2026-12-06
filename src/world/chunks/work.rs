//! Which loaded chunks rebuild their terrain or their ground cover now.

use std::collections::HashMap;

use bevy::tasks::AsyncComputeTaskPool;

use super::detail::Work;
use super::dig::spawner_mods;
use super::near::Around;
use super::plan::Loaded;
use super::spawn::Spawner;
use crate::world::globe::ChunkId;
use crate::world::globe::quadtree::parent;
use crate::world::mesh::{Rings, leaf_coord};

/// Returns what chunk `l` at `rank` rings should rebuild now, if anything: its terrain when
/// `rings` ask for another level, else its ground cover within a ring of `cover`. Away from a
/// `calm` focus only a coarser terrain is built.
fn stale(l: &Loaded, rank: i32, (rings, cover): (&Rings, i32), calm: bool) -> Option<Work> {
    if l.detail.busy() {
        return None;
    }
    let next = rings.next(l.detail.lod, rank);
    if next != l.detail.lod {
        let coarser = next.stride() > l.detail.lod.stride();
        return (calm || coarser).then_some(Work::Terrain(next));
    }
    (calm && l.detail.turf.wanted(rank, cover)).then_some(Work::Cover)
}

/// Starts rebuilds for chunks whose wanted level changed or whose ground cover is missing,
/// nearest to the line of flight first, while `room` allows. A focus that flies fast only
/// coarsens: finer terrain and ground cover would not show, but a finer chunk that leaves the
/// lane must reach the grid of its node before it goes, or the ground would jump. So must a chunk
/// whose node waits to merge into its parent, one of `held`, whatever ring it is in. Both are
/// ranked out of every ring and rebuilt first: a merge waits for them.
pub fn start_work(
    loaded: &mut HashMap<ChunkId, Loaded>,
    around: &Around,
    spawner: &Spawner,
    room: usize,
    held: &HashMap<ChunkId, (f64, f64)>,
) {
    let calm = around.pace.covers();
    let want = (&spawner.rings(), spawner.reach().cover());
    let mut todo: Vec<(i32, ChunkId, Work)> = loaded
        .iter()
        .filter_map(|(id, l)| {
            let merging = parent(*id).is_some_and(|up| held.contains_key(&up));
            let rank = [i32::MAX, around.rank(*id)][usize::from(around.keeps(*id) && !merging)];
            stale(l, rank, want, calm).map(|work| (rank, *id, work))
        })
        .collect();
    todo.sort_by_key(|(rank, ..)| (*rank != i32::MAX, *rank));
    let mods = spawner_mods(spawner);
    let pool = AsyncComputeTaskPool::get();
    for (_, id, work) in todo.into_iter().take(room) {
        let terrain = spawner.view(id);
        let coord = leaf_coord(&terrain, id);
        if let Some(l) = loaded.get_mut(&id) {
            l.detail.begin(work, (terrain, coord, mods.clone()), pool);
        }
    }
}
