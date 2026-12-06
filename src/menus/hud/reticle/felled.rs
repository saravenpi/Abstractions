//! The kills of the local robot, for the hit mark: how long ago it last killed an animal.

use bevy::prelude::*;

use crate::avatar::Own;
use crate::combat::Hit;

/// Seconds the hit mark of a kill shows.
const KILL_LIFE: f32 = 0.6;

/// How long ago the local robot last killed an animal.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Felled {
    /// Seconds since that kill.
    pub age: f32,
}

impl Default for Felled {
    /// No kill yet.
    fn default() -> Self {
        Self { age: KILL_LIFE }
    }
}

impl Felled {
    /// Returns how far the hit mark of the last kill has faded, 1 fresh to 0 gone, or nothing
    /// once it is gone.
    pub fn shown(&self) -> Option<f32> {
        let left = 1.0 - self.age / KILL_LIFE;
        (left > 0.0).then_some(left)
    }
}

/// Marks every kill of the local robot fresh, and ages the last one.
pub fn fell(
    (mut hits, own): (MessageReader<Hit>, Own),
    time: Res<Time>,
    mut felled: ResMut<Felled>,
) {
    let body = own.body().map(|(_, body)| body);
    if hits.read().any(|hit| hit.killed && Some(hit.by) == body) {
        felled.age = 0.0;
        return;
    }
    if felled.shown().is_some() {
        felled.age += time.delta_secs();
    }
}

/// Run condition: a kill was told or its mark still shows.
pub fn felling(hits: MessageReader<Hit>, felled: Res<Felled>) -> bool {
    !hits.is_empty() || felled.shown().is_some()
}
