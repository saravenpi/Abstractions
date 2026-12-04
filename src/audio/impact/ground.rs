//! The ground: the footfalls of big animals, a rock knapped, the ground dug and a tree chopped. The
//! tool that strikes keeps the ring of its contact from [`crate::audio::Impact`]; these add what
//! breaks, crumbles and falls, in the voice of what was struck: soil thuds, stone rings short and
//! crystal rings high and long. A blow that only cracks sounds lighter than the one that breaks.

use bevy::prelude::*;

use super::kind::{Kind, Matter};
use super::pick::{loud, origin, size};
use super::rotor::Rotor;
use super::strike::Strike;
use super::tune::{FOOT_MIN_KG, FOOT_REACH, PERSON_KG};
use super::{far, send};
use crate::audio::Outer;
use crate::audio::spatial::tune::HIT;
use crate::audio::spatial::{Listener, Sound};
use crate::craft::Held;
use crate::craft::pack::crack::outer_of;
use crate::craft::pack::tier::{mineral_tier, tool_tier};
use crate::craft::pack::{Foraged, HarvestTarget, Hewn, Knocked};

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

/// Plays the clank of every knock of the robot on a rock its tool is too soft for, in the voice of
/// the stone; a blow that bites is heard through [`hews`].
pub fn knocks(
    mut knocked: MessageReader<Knocked>,
    (held, listener): (Option<Res<Held>>, Res<Listener>),
    mut rotor: ResMut<Rotor>,
    mut sounds: MessageWriter<Sound>,
) {
    let have = held.as_deref().map_or(0, tool_tier);
    for blow in knocked.read() {
        let Some(stone) = blow.rock.stone() else {
            continue;
        };
        let kind = knock(have, mineral_tier(stone));
        if kind != Kind::Clank {
            continue;
        }
        let strike = Strike::of(kind, Matter::of(outer_of(stone)), TOOL_LEVEL);
        send(
            &mut sounds,
            rotor.turn(strike),
            origin(&listener, blow.at, HIT.0),
        );
    }
}

/// Plays every swing of the robot that reached a tree or a placed prop: the axe in the wood. The
/// ground is heard through [`hews`].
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

/// Returns the sound of a blow `hewn` on stone or ground: chips off stone and crystal, a dig in
/// soil, in the voice of what was struck; the blow that breaks is heavier and louder.
pub fn hew(hewn: &Hewn) -> Strike {
    let kind = match hewn.outer {
        Outer::Soil => Kind::Dig,
        _ => Kind::Chip,
    };
    let (heft, level) = match hewn.broke {
        true => (2, TOOL_LEVEL * 1.3),
        false => (0, TOOL_LEVEL * 0.75),
    };
    Strike {
        heft,
        ..Strike::of(kind, Matter::of(hewn.outer), level)
    }
}

/// Plays every blow of the robot judged on stone or ground, from where it landed.
pub fn hews(
    mut hewn: MessageReader<Hewn>,
    listener: Res<Listener>,
    mut rotor: ResMut<Rotor>,
    mut sounds: MessageWriter<Sound>,
) {
    for blow in hewn.read() {
        send(
            &mut sounds,
            rotor.turn(hew(blow)),
            origin(&listener, blow.at, HIT.0),
        );
    }
}
