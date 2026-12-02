//! The sounds of a fight, from the messages of [`crate::combat`]: a blow that lands by its kind and
//! the matter it struck, a guard that takes it, a guard broken, a kill, a big limb thrown, a dodge
//! and a parry. The swing of a held tool keeps its whoosh from [`crate::audio::hit`], which knows
//! the speed of its tip.

use bevy::prelude::*;

use super::bodies::Bodies;
use super::kind::{Kind, Matter};
use super::pick::{blow, loud, origin, reach, size};
use super::rotor::Rotor;
use super::strike::Strike;
use super::tune::{FOOT_REACH, GUARD_SHARE, HAND_REACH, PERSON_KG};
use super::{far, send};
use crate::audio::hit::loudness;
use crate::audio::spatial::{Listener, Sound};
use crate::combat::{Evade, Hit, Phase, Swing};

/// Energy of a parry for its sound: two blades meeting at a firm blow.
const PARRY_JOULES: f32 = 400.0;

/// Returns the first strike of `hit` on `matter`: the blow by its kind, or the clank of the guard
/// that took it, quieter by what the guard kept from the air.
pub fn first(hit: &Hit, matter: Matter) -> Strike {
    let landed = blow(&hit.blow, &hit.weight, hit.joules, matter);
    match hit.guarded {
        true => Strike {
            kind: Kind::Guard,
            level: loudness(hit.joules * GUARD_SHARE),
            ..landed
        },
        false => landed,
    }
}

/// Returns what follows the first strike of `hit` on a body of `size`: the crack of a broken guard,
/// and the fall of a killed body.
pub fn after(hit: &Hit, matter: Matter, size: f32) -> impl Iterator<Item = Strike> {
    let level = loudness(hit.joules);
    let follow = [(hit.broke, Kind::Stagger), (hit.killed, Kind::Kill)];
    follow
        .into_iter()
        .filter(|(on, _)| *on)
        .map(move |(_, kind)| Strike {
            size,
            ..Strike::of(kind, matter, level)
        })
}

/// Plays every blow that landed, from where it landed: the first strike, then what follows it.
pub fn hits(
    mut hits: MessageReader<Hit>,
    bodies: Bodies,
    (listener, mut rotor): (Res<Listener>, ResMut<Rotor>),
    mut sounds: MessageWriter<Sound>,
) {
    for hit in hits.read() {
        let matter = bodies.matter(hit.on);
        let mass = bodies.species(hit.on).map_or(PERSON_KG, |s| s.history.mass);
        let from = origin(&listener, hit.at, reach(hit.joules));
        send(&mut sounds, rotor.turn(first(hit, matter)), from);
        for strike in after(hit, matter, size(mass)) {
            send(&mut sounds, rotor.turn(strike), from);
        }
    }
}

/// Plays the push of air of every animal that throws its body or a limb at a foe, as the strike
/// begins: low and long for a big animal, louder for a heavy attack.
pub fn swings(
    mut swings: MessageReader<Swing>,
    bodies: Bodies,
    mut rotor: ResMut<Rotor>,
    mut sounds: MessageWriter<Sound>,
) {
    let active = swings
        .read()
        .filter(|swing| matches!(swing.phase, Phase::Active));
    for swing in active {
        let (Some(species), Some(at)) = (bodies.species(swing.by), bodies.at(swing.by)) else {
            continue;
        };
        let kg = species.history.mass;
        let level = loud(kg) * if swing.heavy { 1.0 } else { 0.7 };
        let strike = Strike {
            size: size(kg),
            ..Strike::of(Kind::Lunge, Matter::Flesh, level)
        };
        let reach = FOOT_REACH * (kg / PERSON_KG).sqrt();
        send(&mut sounds, rotor.turn(strike), far(at, reach));
    }
}

/// Plays every dodge and every parry, from the body that made it.
pub fn evades(
    mut evades: MessageReader<Evade>,
    bodies: Bodies,
    (listener, mut rotor): (Res<Listener>, ResMut<Rotor>),
    mut sounds: MessageWriter<Sound>,
) {
    for evade in evades.read() {
        let (by, strike, metres) = match evade {
            Evade::Dodge { by } => (*by, Strike::of(Kind::Dodge, Matter::Robot, 0.5), HAND_REACH),
            Evade::Parry { by, .. } => (
                *by,
                Strike::of(Kind::Parry, Matter::Robot, loudness(PARRY_JOULES)),
                reach(PARRY_JOULES),
            ),
        };
        let Some(at) = bodies.at(by) else {
            continue;
        };
        send(
            &mut sounds,
            rotor.turn(strike),
            origin(&listener, at, metres),
        );
    }
}
