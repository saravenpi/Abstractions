//! Weight and hit-stop: how hard a blow lands from its energy, and how long the world pauses after
//! it. Every hit sets the pause to the longest one under way, scaled by the hitstop setting, which
//! the robot reads and passes as a strength: this module depends on Bevy alone.
//!
//! The pause is the one clock of a hit: the strike, the animal struck, the reactions and the
//! effects all stand still on it. It grows with the energy the blow put in, after armour and the
//! glance of an edge, as the hitlag of Smash grows with damage, to a cap
//! (https://www.ssbwiki.com/Hitlag); a guarded blow and a round pause less, as Sakurai gives
//! projectiles less (https://sourcegaming.info/2015/11/11/thoughts-on-hitstop-sakurais-famitsu-column-vol-490-1/).

use bevy::prelude::*;

use super::tune::{GUARD_STOP, SHOT_STOP, STOP_FRAMES, WEIGHT_JOULES};
use super::{Blow, Hit, HitStop, Weight};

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
}

/// Returns the seconds the world pauses after a blow of `joules`, before the guard, the kind and
/// the setting: [`STOP_FRAMES`] frames at 60 a second, growing with the square root of the joules
/// to a cap, and nothing for a blow of no energy.
pub fn seconds(joules: f32) -> f32 {
    if joules <= 0.0 {
        return 0.0;
    }
    let [base, per, most] = STOP_FRAMES;
    (base + per * joules.sqrt()).min(most) / 60.0
}

/// Returns the longest pause a blow brings, in seconds.
pub fn longest() -> f32 {
    STOP_FRAMES[2] / 60.0
}

/// Returns the pause of `hit` at `strength`, 0 to 1 from the hitstop setting: a guarded blow
/// pauses [`GUARD_STOP`] as long and a round [`SHOT_STOP`].
pub fn pause_of(hit: &Hit, strength: f32) -> f32 {
    let guarded = if hit.guarded { GUARD_STOP } else { 1.0 };
    let shot = if hit.blow == Blow::Shot {
        SHOT_STOP
    } else {
        1.0
    };
    seconds(hit.joules) * guarded * shot * strength.clamp(0.0, 1.0)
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
