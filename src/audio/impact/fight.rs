//! The sounds of a fight, from the messages of [`crate::combat`]: a blow that lands by its kind and
//! the matter it struck, a guard that takes it, a guard broken, a kill, a big limb thrown, a dodge
//! and a parry. The swing of a held tool keeps its whoosh from [`crate::audio::hit`], which knows
//! the speed of its tip.

use bevy::prelude::*;

use super::bodies::Bodies;
use super::hurt::Hurting;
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

/// Writes into `out` the hits of one frame, those on the same body by the same kind of blow and
/// guard merged into one: the pellets of a shot, the hits of one sweep. Their energy adds up, the
/// heaviest weight counts, and a guard broken or a kill by any of them counts.
pub fn merge<'a>(hits: impl Iterator<Item = &'a Hit>, out: &mut Vec<Hit>) {
    out.clear();
    for hit in hits {
        let same = |m: &&mut Hit| (m.on, m.blow, m.guarded) == (hit.on, hit.blow, hit.guarded);
        match out.iter_mut().find(same) {
            Some(merged) => {
                merged.joules += hit.joules;
                merged.weight = merged.weight.max(hit.weight);
                merged.broke |= hit.broke;
                merged.killed |= hit.killed;
            }
            None => out.push(*hit),
        }
    }
}

/// Returns true for a hit a guard took as it parried the blow: the clang of the parry is its sound,
/// so the clank of the guard is not played over it. `parries` holds who parried and whose blow.
pub fn parried(hit: &Hit, parries: &[(Entity, Entity)]) -> bool {
    hit.guarded && parries.contains(&(hit.on, hit.by))
}

/// The reused lists of one frame: the merged hits and the parries, as who parried and whose blow.
type Scratch<'s> = (Local<'s, Vec<Hit>>, Local<'s, Vec<(Entity, Entity)>>);

/// Plays every blow that landed, from where it landed: the first strike, then what follows it.
/// The hits of one frame on one body merge into one strike, so the pellets of a shot sound as one.
/// A blow that hurt the robot of this machine is heard as its own plate and servos instead.
pub fn hits(
    (mut hits, mut evades): (MessageReader<Hit>, MessageReader<Evade>),
    bodies: Bodies,
    (listener, mut rotor, mut hurting): (Res<Listener>, ResMut<Rotor>, Hurting),
    (mut merged, mut parries): Scratch,
    mut sounds: MessageWriter<Sound>,
) {
    parries.clear();
    parries.extend(evades.read().filter_map(|evade| match evade {
        Evade::Parry { by, against } => Some((*by, *against)),
        Evade::Dodge { .. } => None,
    }));
    merge(hits.read(), &mut merged);
    let lost = hurting.read();
    for hit in merged.iter() {
        let matter = bodies.matter(hit.on);
        let mass = bodies.species(hit.on).map_or(PERSON_KG, |s| s.history.mass);
        let from = origin(&listener, hit.at, reach(hit.joules));
        let blow = match hurting.mine(hit, lost) {
            true => hurting.sound(hit, lost),
            false => (!parried(hit, &parries)).then(|| first(hit, matter)),
        };
        for strike in blow.into_iter().chain(after(hit, matter, size(mass))) {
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
