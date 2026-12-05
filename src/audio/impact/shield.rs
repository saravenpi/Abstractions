//! The energy shield of the robot giving way: the blow that takes its last charge sounds the crack
//! of a broken guard, in the high ring of a crystal, on the body of the listener.

use bevy::prelude::*;

use super::kind::{Kind, Matter};
use super::pick::origin;
use super::rotor::Rotor;
use super::send;
use super::strike::Strike;
use super::tune::HAND_REACH;
use crate::audio::spatial::{Listener, Sound};
use crate::condition::Shield;

/// Level of the crack of a shield that breaks.
const LEVEL: f32 = 0.8;

/// Returns the sound of `shield` when it just lost its last charge, `was` being its charge when
/// it changed last: nothing while charge is left, and nothing for a shield taken off.
pub fn broke(was: f32, shield: &Shield) -> Option<Strike> {
    let gone = was > 0.0 && shield.now <= 0.0 && shield.max > 0.0;
    gone.then(|| Strike {
        heft: 1,
        ..Strike::of(Kind::Stagger, Matter::Crystal, LEVEL)
    })
}

/// Plays the break of the shield of the robot the moment a blow empties it.
pub fn shields(
    shield: Res<Shield>,
    listener: Res<Listener>,
    (mut was, mut rotor): (Local<f32>, ResMut<Rotor>),
    mut sounds: MessageWriter<Sound>,
) {
    let before = std::mem::replace(&mut *was, shield.now);
    let (Some(strike), Some(body)) = (broke(before, &shield), listener.body) else {
        return;
    };
    let from = origin(&listener, body, HAND_REACH);
    send(&mut sounds, rotor.turn(strike), from);
}
