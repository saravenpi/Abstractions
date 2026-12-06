//! Which loaded chunks rebuild their terrain or their ground cover now.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::tasks::AsyncComputeTaskPool;

use super::detail::Work;
use super::dig::spawner_mods;
use super::near::Around;
use super::plan::Loaded;
use super::spawn::Spawner;
use crate::world::Terrain;
use crate::world::caves::plan::portal_in_chunk;
use crate::world::globe::ChunkId;
use crate::world::globe::quadtree::parent;
use crate::world::mesh::{Lod, Rings, leaf_coord};

/// Rings of chunks from the focus within which the chunk of a cave mouth draws the finest grid, the
/// only grid its hole is cut in: a cave streams in within 160 m of its mouth and goes past 190 m,
/// inside four rings of 64 m chunks. A coarser grid would close the mouth under a sheet of ground the
/// collider does not have, and leave the rim of the mouth standing off it. A count of rings.
pub(super) const MOUTH_RINGS: i32 = 4;

/// Returns the finest level when a chunk holding a cave mouth, `mouth`, drawing `current` now, lies
/// `rank` rings away: within [`MOUTH_RINGS`], or one ring past while it already draws the finest, so
/// a focus that paces the border changes nothing. Nothing otherwise.
pub(super) fn mouth_level(mouth: bool, current: Lod, rank: i32) -> Option<Lod> {
    let reach = MOUTH_RINGS + i32::from(current == Lod::Near);
    (mouth && rank <= reach).then_some(Lod::Near)
}

/// Returns the level a new chunk `coord` of `terrain` lying `rank` rings away is built at: `lod`, or
/// the finest when a cave mouth opens in it within [`MOUTH_RINGS`]. Runs on any thread.
pub(super) fn built_level(terrain: &Terrain, coord: IVec2, (lod, rank): (Lod, i32)) -> Lod {
    let mouth = portal_in_chunk(terrain, coord).is_some();
    mouth_level(mouth, lod, rank).unwrap_or(lod)
}

/// Returns what chunk `l` at `rank` rings should rebuild now, if anything: its terrain when
/// `rings` ask for another level, or the finest for a cave mouth, see [`mouth_level`], else its
/// ground cover within a ring of `cover`. Away from a `calm` focus only a coarser terrain is built,
/// and the finest for a cave mouth: its cave streams in at any pace.
fn stale(l: &Loaded, rank: i32, (rings, cover): (&Rings, i32), calm: bool) -> Option<Work> {
    if l.detail.busy() {
        return None;
    }
    let (lod, mouth) = (l.detail.lod, l.detail.mouth);
    let next = mouth_level(mouth, lod, rank).unwrap_or_else(|| rings.next(lod, rank));
    if next != lod {
        let coarser = next.stride() > lod.stride();
        return (calm || coarser || mouth).then_some(Work::Terrain(next));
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
