//! The attacks of the largest animal of a planet, heard: the stomp shakes the ground with a boom and
//! a rolling tail, a charge breaks into a run over a rumble, a spit leaves the mouth with a hork.
//!
//! It only reads [`BossMind`]: each attack sets `sent` once, when its forefeet land, its first stride
//! falls or its globs leave the mouth. Every machine runs the attack, the ones told of it too, so
//! every player hears it at the same moment. The thud of the feet and the splash of the globs stay
//! the [`crate::audio::Impact`] the attack sends.

use bevy::prelude::*;

use super::kind::{Kind, Matter};
use super::pick::{loud, size};
use super::rotor::Rotor;
use super::strike::Strike;
use super::tune::{FOOT_REACH, PERSON_KG, QUAKE_REACH};
use super::{far, send};
use crate::audio::spatial::Sound;
use crate::fauna::{Beast, BossMind, BossSpecial};
use crate::space::Anchor;
use crate::world::Terrain;

/// Whether each largest animal had sent its attack, last frame and this one. The two lists swap
/// every frame, so nothing is allocated once they have grown.
#[derive(Debug, Default)]
pub struct Seen {
    /// Last frame.
    was: Vec<(Entity, bool)>,
    /// This frame.
    now: Vec<(Entity, bool)>,
}

/// Returns the sound of `special` by an animal of `kg`, and its reach: a stomp carries
/// [`QUAKE_REACH`] times as far as a footfall, a run twice, a spit as far.
pub fn of_special(special: BossSpecial, kg: f32) -> (Strike, f32) {
    let (kind, farther) = match special {
        BossSpecial::Stomp | BossSpecial::Quake | BossSpecial::Crush | BossSpecial::Rift => {
            (Kind::Quake, QUAKE_REACH)
        }
        BossSpecial::Charge | BossSpecial::Pounce | BossSpecial::Kick => (Kind::Stampede, 2.0),
        BossSpecial::Spit | BossSpecial::Roar => (Kind::Spew, 1.0),
    };
    let strike = Strike {
        size: size(kg),
        ..Strike::of(kind, Matter::Soil, loud(kg))
    };
    (strike, farther * FOOT_REACH * (kg / PERSON_KG).sqrt())
}

/// Plays each attack of a largest animal on the frame it sends what it sends once, from the animal.
pub fn bosses(
    bosses: Query<(Entity, &Beast, &BossMind)>,
    (terrain, anchor): (Option<Res<Terrain>>, Option<Res<Anchor>>),
    (mut seen, mut rotor): (Local<Seen>, ResMut<Rotor>),
    mut sounds: MessageWriter<Sound>,
) {
    let (Some(terrain), Some(anchor)) = (terrain, anchor) else {
        return;
    };
    let life = terrain.globe().life();
    let seen = &mut *seen;
    seen.now.clear();
    for (entity, beast, mind) in &bosses {
        let sent = mind.sent && mind.active.is_some();
        seen.now.push((entity, sent));
        let before = seen.was.iter().any(|&(was, on)| was == entity && on);
        let species = life.and_then(|life| life.species.get(usize::from(beast.index)));
        let (Some(special), Some(species), false) = (mind.active, species, before || !sent) else {
            continue;
        };
        let (strike, reach) = of_special(special, species.history.mass);
        let at = anchor.to_render(beast.spot.planet(beast.motion.root.at));
        send(&mut sounds, rotor.turn(strike), far(at, reach));
    }
    std::mem::swap(&mut seen.was, &mut seen.now);
}
