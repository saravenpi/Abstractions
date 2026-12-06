//! The physics of a voice between two players, as pure functions: the radio delay of light, its
//! static over distance, a planet between the two, and the colour the air gives.

use bevy::math::DVec3;

use super::tune::HOME_SOUND;
use crate::audio::talk::tune::{STATIC, TIMBRE_KEEP};
use crate::universe::SPEED_OF_LIGHT;

/// Returns the seconds light takes over `metres`: the delay of the radio.
pub fn light_delay(metres: f64) -> f64 {
    metres.max(0.0) / SPEED_OF_LIGHT
}

/// Returns the level of the static on the radio over `metres`: nothing up close, growing with the
/// logarithm of the distance up to its whole level.
pub fn static_level(metres: f64) -> f32 {
    let (near, far, whole) = STATIC;
    let share = (metres.max(near) / near).ln() / (far / near).ln();
    whole * share.clamp(0.0, 1.0) as f32
}

/// Returns true when one of `spheres`, each a centre and a radius in metres, lies across the line
/// from `a` to `b`. Leave out the bodies the two stand on or fly around: the radio goes over their
/// curve.
pub fn blocked(a: DVec3, b: DVec3, spheres: impl IntoIterator<Item = (DVec3, f64)>) -> bool {
    let line = b - a;
    let span = line.length_squared();
    spheres.into_iter().any(|(centre, radius)| {
        let along = match span > 0.0 {
            true => ((centre - a).dot(line) / span).clamp(0.0, 1.0),
            false => 0.0,
        };
        (a + line * along).distance_squared(centre) < radius * radius
    })
}

/// Returns the share of its highs a voice keeps in air whose speed of sound is `sound` metres per
/// second: one at home, less in slow air, more in fast air.
pub fn timbre(sound: f32) -> f32 {
    let share = if sound.is_finite() {
        sound / HOME_SOUND
    } else {
        1.0
    };
    share.clamp(TIMBRE_KEEP.0, TIMBRE_KEEP.1)
}

/// Returns the share of a voice the bodies of two players carry through a vacuum: through the hull
/// when they sit in the same ship, through touch when they are `metres` apart within `touch`.
pub fn contact(metres: f32, same_hull: bool, (touch, share, hull): (f32, f32, f32)) -> f32 {
    let touching = if metres <= touch { share } else { 0.0 };
    let hulled = if same_hull { hull } else { 0.0 };
    touching.max(hulled)
}
