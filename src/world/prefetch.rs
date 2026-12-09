//! Preparing the ground of the body a route flies to before the ship arrives. The ship names the body
//! in [`Prefetch`]; the world builds the drainage of that planet on a task. The drainage reads the heights
//! of the whole planet, and entering a planet starts it only then, so the first chunks may wait for it.

use bevy::prelude::*;
use bevy::tasks::AsyncComputeTaskPool;

use super::{Globe, Planet};
use crate::universe::{BodyId, Universe};

/// The body the ship flies a route to, while it is near enough to arrive soon, and nothing otherwise.
/// The ship writes it. The world reads it when it changes.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Prefetch(pub Option<BodyId>);

/// Returns the body whose ground to prepare: the one `hint` names, unless it is the streamed planet
/// `streamed`, which is already built.
pub fn wanted(hint: Option<BodyId>, streamed: Option<BodyId>) -> Option<BodyId> {
    hint.filter(|body| streamed != Some(*body))
}

/// Starts the drainage of the body the hint names on the task pool, once each time the hint changes.
/// A task cannot be stopped half way, so a hint that ends lets its build finish. Its drainage stays
/// in the cache of drainages, which keeps the last few planets.
pub(super) fn warm(
    prefetch: Res<Prefetch>,
    universe: Option<Res<Universe>>,
    planet: Option<Res<Planet>>,
) {
    let streamed = planet.map(|planet| planet.body);
    let (Some(body), Some(universe)) = (wanted(prefetch.0, streamed), universe) else {
        return;
    };
    let Some(pool) = AsyncComputeTaskPool::try_get() else {
        return;
    };
    let spec = universe.planet(body);
    pool.spawn(async move { Globe::of(&spec).warm_drainage() })
        .detach();
}

#[cfg(test)]
#[path = "prefetch_tests.rs"]
mod tests;
