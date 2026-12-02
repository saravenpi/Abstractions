//! Repair at the home base: the robot stands in the cradle of the repair station, in the repair bay
//! of the habitat, and starts it with the interact key. While it works every part mends, for free.
//! It stops when the robot is whole, when it steps out of the cradle, or on the same key.

use bevy::prelude::*;

use super::tune::STATION_RATE;
use crate::condition::{Condition, Part};
use crate::home::{Base, Bay, Fixture};
use crate::player::{Aimed, Interact, Player, Verb};
use crate::settings::{Persistent, Settings};
use crate::space::{Anchor, Frame};

/// The thing aimed at and the fixtures of the habitat.
type Aim<'w, 's> = (Res<'w, Aimed>, Query<'w, 's, &'static Fixture>);

/// The body of the robot of this machine.
type Robot<'w, 's> = Query<'w, 's, &'static Transform, With<Player>>;

/// Returns true when a robot at the render position `at` stands in the cradle of the repair station
/// of `base`, which is only read while the anchor is the round surface of its planet.
pub fn at_station(anchor: &Anchor, base: &Base, at: Vec3) -> bool {
    anchor.frame == Frame::Surface(base.body) && !anchor.flat && base.at_repair(anchor.to_frame(at))
}

/// Gives every part of the robot back its health, [`STATION_RATE`] a second, while the station works,
/// and stops the station once the robot is whole or has left the cradle.
pub fn tend(
    time: Res<Time>,
    (anchor, base): (Res<Anchor>, Res<Base>),
    player: Robot,
    (mut condition, mut bay): (ResMut<Condition>, ResMut<Bay>),
) {
    if !bay.working {
        return;
    }
    let here = |body: &Transform| at_station(&anchor, &base, body.translation);
    if condition.intact() || !player.single().is_ok_and(here) {
        bay.working = false;
        return;
    }
    for part in Part::ALL {
        condition.mend(part, STATION_RATE * time.delta_secs(), 1.0);
    }
}

/// Offers to start the repair station while a hurt robot stands in its cradle and aims at the
/// station, or to stop it while it works, and does it when the interact key is pressed.
pub fn press(
    (keys, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    (anchor, base, aim): (Res<Anchor>, Res<Base>, Aim),
    (player, condition): (Robot, Res<Condition>),
    (mut interact, mut bay): (ResMut<Interact>, ResMut<Bay>),
) {
    let here = |body: &Transform| at_station(&anchor, &base, body.translation);
    let station = aim.0.entity.and_then(|thing| aim.1.get(thing).ok());
    if station != Some(&Fixture::Cradle) || !player.single().is_ok_and(here) {
        return;
    }
    if condition.intact() && !bay.working {
        return;
    }
    let thing = if bay.working { "Stop repair" } else { "Repair" };
    interact.offer(Verb::Repair, thing);
    if interact.pressed(Verb::Repair, &keys, settings.controls.keys.ship.board) {
        bay.working = !bay.working;
    }
}
