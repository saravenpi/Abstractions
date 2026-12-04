//! The jolt of a blow on stone or ground: the world pauses on the one hit-stop clock of a fight,
//! longer the harder the stone, at the strength of the hitstop setting, and the camera is kicked by
//! the hardness, harder when the blow breaks.

use bevy::prelude::*;

use super::Hewn;
use super::crack::mohs;
use super::tune::{KICK_BREAK, STOP};
use crate::combat::HitStop;
use crate::settings::{Persistent, Settings};
use crate::view::Kick;

/// Returns the seconds the world pauses after a blow on stone of `mohs` hardness, at `strength`, 0
/// to 1 from the hitstop setting.
pub fn pause(mohs: f32, strength: f32) -> f32 {
    (STOP.0 + STOP.1 * mohs.max(0.0)) * strength.clamp(0.0, 1.0)
}

/// Returns how hard a blow on stone of `mohs` hardness kicks the camera, as a share of the full
/// kick: a tenth for each degree of Mohs, more when it `broke` the stone.
pub fn kick(mohs: f32, broke: bool) -> f32 {
    let share = (mohs / 10.0).clamp(0.0, 1.0);
    match broke {
        true => share * KICK_BREAK,
        false => share,
    }
}

/// Pauses the world and kicks the camera for every blow judged on stone or ground this frame.
pub(crate) fn jolt(
    mut hewn: MessageReader<Hewn>,
    settings: Option<Res<Persistent<Settings>>>,
    mut stop: Option<ResMut<HitStop>>,
    mut kicks: MessageWriter<Kick>,
) {
    let strength = settings.as_ref().map_or(1.0, |s| s.gameplay.hitstop);
    for blow in hewn.read() {
        let hard = mohs(blow.outer, blow.mineral);
        if let Some(stop) = stop.as_deref_mut() {
            stop.left = stop.left.max(pause(hard, strength));
        }
        kicks.write(Kick(kick(hard, blow.broke)));
    }
}
