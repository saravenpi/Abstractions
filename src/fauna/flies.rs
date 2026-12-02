//! The carcasses near the robot, told to the small life of `crate::effects` so its flies come to
//! them after a while.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;

use super::gate::living;
use super::herds::Herds;
use super::tune::SCAN;
use crate::effects::Carrion;
use crate::screens::playing;
use crate::space::Clock;

/// Registers the telling of the carcasses, as often as the scan of the animals, on a living planet
/// in play.
pub(super) fn plugin(app: &mut App) {
    let every = Duration::from_secs_f32(SCAN);
    app.init_resource::<Carrion>().add_systems(
        Update,
        tell.run_if(on_timer(every)).run_if(playing).run_if(living),
    );
}

/// Copies into [`Carrion`] the first of the carcasses with meat left that the herds show, those of
/// the hunts and those of the kills of players, each with where it lies and when it died.
pub fn tell(herds: Res<Herds>, clock: Res<Clock>, mut carrion: ResMut<Carrion>) {
    let now = clock.seconds;
    let fresh = herds
        .carcasses
        .iter()
        .chain(&herds.slain)
        .filter(|c| now < c.meat);
    let mut told = Carrion::default();
    for (spot, carcass) in told.spots.iter_mut().zip(fresh) {
        *spot = (carcass.at, carcass.since);
        told.len += 1;
    }
    carrion.set_if_neq(told);
}
