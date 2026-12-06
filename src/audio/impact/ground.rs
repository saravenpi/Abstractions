//! The ground: the footfalls of big animals, a tree chopped, and whether a knock on a rock bites.
//! The blows of mining themselves are heard through [`super::mining`].

use bevy::prelude::*;

use super::kind::{Kind, Matter};
use super::pick::{loud, origin, size};
use super::rotor::Rotor;
use super::strike::Strike;
use super::tune::{FOOT_MIN_KG, FOOT_REACH, PERSON_KG};
use super::{far, send};
use crate::audio::spatial::tune::HIT;
use crate::audio::spatial::{Listener, Sound};
use crate::craft::pack::{Foraged, HarvestTarget};

/// A foot of a heavy animal landing: send it where the foot meets the ground, with the weight of the
/// animal. Feet of animals under [`FOOT_MIN_KG`] are not heard.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Footfall {
    /// Where the foot lands, in render space.
    pub at: Vec3,
    /// Mass of the whole animal, in kilograms.
    pub weight_kg: f32,
}

/// Level of the sound of an axe in wood: the contact under it carries the energy.
const TOOL_LEVEL: f32 = 0.6;

/// Returns the sound of `foot` and its reach, or nothing for an animal too light to be heard. The
/// reach grows as the square root of the mass, so a ten-tonne animal is heard eleven times as far
/// as a person's step.
pub fn footfall(foot: &Footfall) -> Option<(Strike, f32)> {
    let kg = foot.weight_kg;
    (kg >= FOOT_MIN_KG).then(|| {
        let strike = Strike {
            size: size(kg),
            ..Strike::of(Kind::Footfall, Matter::Soil, loud(kg))
        };
        (strike, FOOT_REACH * (kg / PERSON_KG).sqrt())
    })
}

/// Plays every footfall of a heavy animal, from where the foot landed.
pub fn footfalls(
    mut feet: MessageReader<Footfall>,
    mut rotor: ResMut<Rotor>,
    mut sounds: MessageWriter<Sound>,
) {
    for foot in feet.read() {
        if let Some((strike, reach)) = footfall(foot) {
            send(&mut sounds, rotor.turn(strike), far(foot.at, reach));
        }
    }
}

/// Returns the recipe of a knock on a rock of a stone of `need` tier by a tool of `have`: a chip
/// when it bites, or the clank of a tool that bounces.
pub fn knock(have: u8, need: u8) -> Kind {
    if have < need { Kind::Clank } else { Kind::Chip }
}

/// Plays every swing of the robot that reached a tree or a placed prop: the axe in the wood. The
/// ground is heard through [`super::mining`].
pub fn forages(
    mut foraged: MessageReader<Foraged>,
    listener: Res<Listener>,
    mut rotor: ResMut<Rotor>,
    mut sounds: MessageWriter<Sound>,
) {
    for swing in foraged.read() {
        if matches!(swing.target, HarvestTarget::Ground | HarvestTarget::Face) {
            continue;
        }
        let strike = Strike::of(Kind::Chop, Matter::Wood, TOOL_LEVEL);
        send(
            &mut sounds,
            rotor.turn(strike),
            origin(&listener, swing.at, HIT.0),
        );
    }
}
