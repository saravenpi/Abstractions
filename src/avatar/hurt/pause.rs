//! The hit-stop of every hit of a fight, on the robot or by it, at the strength of the hitstop
//! setting: the shared clock of [`crate::combat::HitStop`] that animation and effects read.

use bevy::prelude::*;

use crate::combat::{Hit, HitStop, lengthen};
use crate::settings::{Persistent, Settings};

/// Starts or lengthens the hit-stop from the hits of this frame.
pub fn pause(
    mut hits: MessageReader<Hit>,
    settings: Option<Res<Persistent<Settings>>>,
    mut stop: ResMut<HitStop>,
) {
    let strength = settings.map_or(1.0, |s| s.gameplay.hitstop);
    lengthen(&mut *stop, hits.read(), strength);
}
