//! Weight and hit-stop: how hard a blow lands from its energy, and how long the world pauses after
//! it. Every hit sets the pause to the longest one under way, scaled by the hitstop setting, which
//! the robot reads and passes as a strength: this module depends on Bevy alone.

use bevy::prelude::*;

use super::tune::{STOP_SECONDS, WEIGHT_JOULES};
use super::{Hit, HitStop, Weight};

impl Weight {
    /// Returns the weight of a blow of `joules`: light under the first of [`WEIGHT_JOULES`],
    /// crushing from the second, heavy between.
    pub fn of(joules: f32) -> Self {
        match joules {
            j if j >= WEIGHT_JOULES[1] => Weight::Crushing,
            j if j >= WEIGHT_JOULES[0] => Weight::Heavy,
            _ => Weight::Light,
        }
    }

    /// Returns the seconds the world pauses after a blow of this weight, from [`STOP_SECONDS`].
    pub fn stop(self) -> f32 {
        STOP_SECONDS[self as usize]
    }
}

/// Returns the pause of `hit` at `strength`, 0 to 1 from the hitstop setting: a guarded blow
/// pauses half as long.
pub fn pause_of(hit: &Hit, strength: f32) -> f32 {
    let guarded = if hit.guarded { 0.5 } else { 1.0 };
    hit.weight.stop() * guarded * strength.clamp(0.0, 1.0)
}

/// Run condition: a hit-stop is under way.
pub fn stopped(stop: Res<HitStop>) -> bool {
    stop.left > 0.0
}

/// Lengthens `stop` to the longest pause of `hits` at `strength`, 0 to 1 from the hitstop setting.
pub fn lengthen<'a>(stop: &mut HitStop, hits: impl Iterator<Item = &'a Hit>, strength: f32) {
    let longest = hits.map(|hit| pause_of(hit, strength)).fold(0.0, f32::max);
    if longest > stop.left {
        stop.left = longest;
    }
}

/// Runs the hit-stop down by the real time of the frame.
pub fn tick(time: Res<Time<Real>>, mut stop: ResMut<HitStop>) {
    stop.left = (stop.left - time.delta_secs()).max(0.0);
}
