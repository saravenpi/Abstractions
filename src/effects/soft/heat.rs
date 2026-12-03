//! The colour of hot gas and sparks over their life. A hot thing starts at the colour it is given,
//! often a white-yellow, cools to orange within the first third of its life and reddens to a dim ember
//! by its end, as a black body cools: red is about 2000 K, yellow about 5000 K and white-blue past
//! 8000 K (<https://www.physicsforums.com/threads/hypersonic-aircraft-shock-layer-color.977307/post-6232676>).

use bevy::prelude::*;

use super::pool::Sprite;
use super::tune::{COOLING, TURN};

/// Returns the linear RGB colour that a hot sprite which started at `colour` glows with at `share` of
/// its life, 0 to 1: `colour` at its start, orange at [`TURN`], the dim red of [`COOLING`] at its end.
pub fn ramp(colour: [f32; 3], share: f32) -> [f32; 3] {
    let share = share.clamp(0.0, 1.0);
    let (orange, ember) = (Vec3::from_array(COOLING.0), Vec3::from_array(COOLING.1));
    let hue = if share < TURN {
        Vec3::from_array(colour).lerp(orange, share / TURN)
    } else {
        orange.lerp(ember, (share - TURN) / (1.0 - TURN))
    };
    hue.to_array()
}

/// Returns the linear RGB colour `sprite` is drawn with now: cooled along [`ramp`] when it glows, its
/// own colour when it is lit.
pub fn tint(sprite: &Sprite) -> [f32; 3] {
    match sprite.look.hot() {
        true => ramp(sprite.colour, sprite.share()),
        false => sprite.colour,
    }
}
