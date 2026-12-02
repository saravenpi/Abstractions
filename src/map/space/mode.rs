//! Which picture the charts are shown as, the 3D view of space or the flat chart, and the keys
//! of the 3D view that are not a motion of the hands.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::orbit::Orbit;
use crate::computer::{RESET_KEY, Typing};
use crate::map::level::Level;

/// The key that swaps the 3D view of space and the flat chart.
pub const FLAT_KEY: KeyCode = KeyCode::KeyP;

/// The key that looks from straight above with north up.
pub const TOP_KEY: KeyCode = KeyCode::KeyO;

/// Run condition: the map shows a chart in 3D.
pub fn in_space(level: Option<Res<Level>>, orbit: Option<Res<Orbit>>) -> bool {
    level.is_some_and(|level| *level == Level::Chart) && orbit.is_some_and(|orbit| orbit.on)
}

/// Run condition: the map shows a flat chart, or there is no map.
pub fn flat_chart(level: Option<Res<Level>>, orbit: Option<Res<Orbit>>) -> bool {
    level.is_none_or(|level| *level == Level::Chart) && !orbit.is_some_and(|orbit| orbit.on)
}

/// Swaps the 3D view and the flat chart, looks from straight above with north up and frames
/// the chart again on their keys, unless a search or a name is typed.
pub(super) fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    typing: Option<Res<Typing>>,
    mut orbit: ResMut<Orbit>,
) {
    if typing.is_some_and(|typing| !typing.is_off()) {
        return;
    }
    if keys.just_pressed(FLAT_KEY) {
        orbit.on = !orbit.on;
    }
    if keys.just_pressed(TOP_KEY) {
        (orbit.goal.yaw, orbit.goal.pitch) = (0.0, FRAC_PI_2);
    }
    if keys.just_pressed(RESET_KEY) {
        (orbit.shown, orbit.led) = (None, None);
    }
}

/// Starts the view anew each time the map opens: framed again, from where it opens.
pub fn fresh(mut orbit: ResMut<Orbit>) {
    *orbit = Orbit {
        on: orbit.on,
        ..default()
    };
}
