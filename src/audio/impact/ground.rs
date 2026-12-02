//! The ground: the footfalls of big animals, a rock knapped, the ground dug and a tree chopped. The
//! tool that strikes keeps the ring of its contact from [`crate::audio::Impact`]; these add what
//! breaks, crumbles and falls.

use bevy::prelude::*;

use super::kind::{Kind, Matter};
use super::pick::{loud, origin, size};
use super::rotor::Rotor;
use super::strike::Strike;
use super::tune::{FOOT_MIN_KG, FOOT_REACH, PERSON_KG};
use super::{far, send};
use crate::audio::spatial::tune::HIT;
use crate::audio::spatial::{Listener, Sound};
use crate::craft::Held;
use crate::craft::pack::tier::{mineral_tier, tool_tier};
use crate::craft::pack::{Foraged, HarvestTarget, Knocked};
use crate::world::rocks::mineral_of;

/// A foot of a heavy animal landing: send it where the foot meets the ground, with the weight of the
/// animal. Feet of animals under [`FOOT_MIN_KG`] are not heard.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Footfall {
    /// Where the foot lands, in render space.
    pub at: Vec3,
    /// Mass of the whole animal, in kilograms.
    pub weight_kg: f32,
}

/// Level of the sounds of a pick, an axe and a spade: the contact under them carries the energy.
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

/// Returns the recipe of a knock on a rock of a stone of `need` tier by a tool of `have`: a piece
/// breaks off, or the tool bounces.
pub fn knock(have: u8, need: u8) -> Kind {
    if have < need { Kind::Clank } else { Kind::Chip }
}

/// Plays every knock of the robot on a rock: chips and grit when a piece breaks off, a clank when
/// the tool is too soft for the stone.
pub fn knocks(
    mut knocked: MessageReader<Knocked>,
    (held, listener): (Option<Res<Held>>, Res<Listener>),
    mut rotor: ResMut<Rotor>,
    mut sounds: MessageWriter<Sound>,
) {
    let have = held.as_deref().map_or(0, tool_tier);
    for blow in knocked.read() {
        let Some(stone) = mineral_of(blow.rock.plant) else {
            continue;
        };
        let strike = Strike::of(knock(have, mineral_tier(stone)), Matter::Stone, TOOL_LEVEL);
        send(
            &mut sounds,
            rotor.turn(strike),
            origin(&listener, blow.at, HIT.0),
        );
    }
}

/// Plays every swing of the robot that reached a tree or the ground: the axe in the wood, the
/// spade in the soil.
pub fn forages(
    mut foraged: MessageReader<Foraged>,
    listener: Res<Listener>,
    mut rotor: ResMut<Rotor>,
    mut sounds: MessageWriter<Sound>,
) {
    for swing in foraged.read() {
        let (kind, matter) = match swing.target {
            HarvestTarget::Tree(_) => (Kind::Chop, Matter::Wood),
            HarvestTarget::Ground => (Kind::Dig, Matter::Soil),
        };
        let strike = Strike::of(kind, matter, TOOL_LEVEL);
        send(
            &mut sounds,
            rotor.turn(strike),
            origin(&listener, swing.at, HIT.0),
        );
    }
}
