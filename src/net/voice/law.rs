//! The physics of a voice between two players, as pure functions: the delay of light, the colour
//! the air gives, and what touch carries through a vacuum.

use super::tune::HOME_SOUND;
use crate::audio::talk::tune::TIMBRE_KEEP;
use crate::universe::SPEED_OF_LIGHT;

/// Returns the seconds light takes over `metres`: the delay of the radio.
pub fn light_delay(metres: f64) -> f64 {
    metres.max(0.0) / SPEED_OF_LIGHT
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
