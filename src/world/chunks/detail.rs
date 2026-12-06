//! Per-chunk level of detail: terrain mesh swaps and ground cover on demand.

use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future::poll_once};

use super::Chunks;
use super::blend::{Blend, Shaped, draw, opening, shaped};
use super::budget::Spend;
use super::build::{dug_heights, ground_cover};
use super::dig::ChunkMods;
use super::dither::Way;
use super::plan::Loaded;
use super::scene::Scene;
use super::spawn::Spawner;
use super::turf::Turf;
use super::work::start_work;
use crate::world::Terrain;
use crate::world::mesh::Lod;

/// Most terrain meshes and ground covers rebuilt at the same time. A blend takes no room, so the
/// chunks easing to a new grid after a hard turn do not hold back the rebuilds a merge waits on.
const MAX_REMESH: usize = 4;

/// Detail state of one loaded chunk.
pub struct Detail {
    /// The level of its terrain mesh.
    pub(super) lod: Lod,
    /// Whether a cave mouth opens in it: its hole is cut in the finest grid only.
    pub(super) mouth: bool,
    /// The grass and flowers of the chunk.
    pub turf: Turf,
    /// The rebuild of its terrain at another level, with the level, while it runs.
    pub(super) remesh: Option<(Lod, Task<Shaped>)>,
    /// The way between two levels the terrain mesh is on, see [`super::blend`].
    pub(super) blend: Option<Blend>,
}

impl Detail {
    /// Starts at level `lod` with its ground cover, on the way `blend` from the shape of its leaf
    /// node when it has one; `mouth` when a cave mouth opens in it.
    pub fn new((lod, mouth): (Lod, bool), turf: Turf, blend: Option<Blend>) -> Self {
        Self {
            lod,
            mouth,
            turf,
            remesh: None,
            blend,
        }
    }

    /// Starts the task that does `work` for the chunk at `coord` of the chart `terrain`.
    pub(super) fn begin(
        &mut self,
        work: Work,
        (terrain, coord, mods): (Terrain, IVec2, ChunkMods),
        pool: &AsyncComputeTaskPool,
    ) {
        match work {
            Work::Terrain(lod) => {
                let from = self.lod;
                let task = pool.spawn(async move {
                    let (full, dug) = dug_heights(&terrain, coord, &mods);
                    shaped(&terrain, coord, (&full, dug), (lod, from), &mods)
                });
                self.remesh = Some((lod, task));
            }
            Work::Cover => self
                .turf
                .start(pool.spawn(async move { ground_cover(&terrain, coord) })),
        }
    }

    /// Returns true while a task rebuilds the terrain or the ground cover of the chunk, or its
    /// terrain is on its way between two levels.
    pub(super) fn busy(&self) -> bool {
        self.building() || self.blend.is_some()
    }

    /// Returns whether a rebuild of its terrain mesh or of its ground cover is running.
    fn building(&self) -> bool {
        self.remesh.is_some() || self.turf.building()
    }
}

/// Swaps in a finished terrain mesh, the budget allowing, on its way from the level drawn now:
/// at the shape of that level when it is finer, at its own shape when it is coarser, see
/// [`super::blend`]. Returns true when it did.
fn swap_finished(
    commands: &mut Commands,
    l: &mut Loaded,
    spawner: &mut Spawner,
    spend: &mut Spend,
) -> bool {
    let Some((lod, task)) = l.detail.remesh.as_mut() else {
        return false;
    };
    if !task.is_finished() || !spend.more() {
        return false;
    }
    let lod = *lod;
    let Some(built) = block_on(poll_once(task)) else {
        return false;
    };
    l.detail.remesh = None;
    let finer = lod.stride() < l.detail.lod.stride();
    l.detail.lod = lod;
    let (mesh, aabb, blend) = opening(&mut spawner.meshes, built, finer);
    draw(commands, l.entity, (mesh, aabb), blend.as_ref());
    l.detail.blend = blend;
    crate::debug::bump(commands, |counters| counters.swaps += 1);
    true
}

/// What a loaded chunk should rebuild: its terrain at another level, or its ground cover.
pub(super) enum Work {
    /// The terrain mesh at this level.
    Terrain(Lod),
    /// The ground cover.
    Cover,
}

/// Runs the per-frame detail work for every loaded chunk: ground cover follows the rings and
/// terrain meshes swap atomically within the frame budget, while newly appearing ground cover fades
/// in where visible. A swap wakes the morph, see [`super::morph`]: the blend it opens moves
/// only while the morph runs, and a morph at rest would leave it part way for good.
pub fn refine(
    mut commands: Commands,
    mut chunks: ResMut<Chunks>,
    mut spawner: Spawner,
    scene: Scene,
) {
    let Some(around) = scene.at().and_then(|at| chunks.around(&spawner, at)) else {
        return;
    };
    let cover = spawner.reach().cover();
    let mut spend = Spend::of(chunks.stretch.millis(spawner.shares().swaps));
    let (eye, now) = (scene.eye(), scene.now());
    let Chunks {
        loaded,
        fades,
        nodes,
        ..
    } = &mut *chunks;
    let mut busy = 0;
    for (id, l) in loaded.iter_mut() {
        let rings = (around.rank(*id), cover);
        let turf = &mut l.detail.turf;
        let grass = turf.tend(&mut commands, l.entity, rings, (&mut spawner, &mut spend));
        if swap_finished(&mut commands, l, &mut spawner, &mut spend) {
            nodes.rested = None;
        }
        if let Some(grass) = grass.filter(|_| l.shown && eye.is_some_and(|eye| eye.sees(*id))) {
            fades.begin(&mut commands, grass, vec![grass], (Way::In, now));
        }
        busy += usize::from(l.detail.building());
    }
    let room = MAX_REMESH.saturating_sub(busy);
    start_work(loaded, &around, &spawner, room, &nodes.held);
}
