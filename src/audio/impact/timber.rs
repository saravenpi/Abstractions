//! A tree that falls: the blow that fells it adds a heavy crack of wood where the axe struck, low
//! and long for a tall tree and heard from far, over the chop every blow already makes.

use bevy::prelude::*;

use super::kind::{Kind, Matter};
use super::rotor::Rotor;
use super::strike::Strike;
use super::tune::{FELL_REACH, PERSON_M, SIZES};
use super::{far, send};
use crate::audio::spatial::Sound;
use crate::craft::pack::{Foraged, HarvestTarget};
use crate::world::trees::Felled;

/// Returns the sound of a tree `tall` metres high going down: the heaviest chop in wood at full
/// level, as big as the tree is against a person.
pub fn fall(tall: f32) -> Strike {
    Strike {
        heft: 2,
        size: (tall / PERSON_M).clamp(SIZES.0, SIZES.1),
        ..Strike::of(Kind::Chop, Matter::Wood, 1.0)
    }
}

/// Returns the sound of the tree `swing` struck when that blow felled it, as `felled` stands after
/// the blow, and nothing for a tree still standing or any other target.
pub fn felling(swing: &Foraged, felled: &Felled) -> Option<Strike> {
    let HarvestTarget::Tree(tree) = swing.target else {
        return None;
    };
    felled
        .gone(tree.id)
        .then(|| fall(tree.at.distance(tree.top)))
}

/// Plays the fall of every tree a swing of the robot just felled, from where the axe struck.
pub fn falls(
    mut foraged: MessageReader<Foraged>,
    felled: Res<Felled>,
    mut rotor: ResMut<Rotor>,
    mut sounds: MessageWriter<Sound>,
) {
    for swing in foraged.read() {
        if let Some(strike) = felling(swing, &felled) {
            send(&mut sounds, rotor.turn(strike), far(swing.at, FELL_REACH));
        }
    }
}
