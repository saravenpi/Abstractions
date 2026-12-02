//! The kills of this machine's robot and the parts it cut from carcasses, sent to the server.
//!
//! A kill is read from the carcass the fauna lays when an animal dies, and a cut from the parts
//! taken of that carcass, so the fauna needs no change. What the server told is already in
//! [`Hunted`], and is not sent back. A kill the server does not tell back within [`RESEND`]
//! seconds is sent once more.

use abstractions_net::wire::{Act, AnimalKey, ClientMsg, Kill};
use bevy::prelude::*;

use super::Hunted;
use crate::fauna::{Herds, carcass_key};
use crate::life::hunt::{Carcass, RECOVERY};
use crate::net::link::Link;
use crate::space::Location;

/// Seconds a kill waits for the server to tell it back before it is sent once more.
const RESEND: f64 = 3.0;

/// Returns the key of the animal of `carcass` on the body the player is at.
pub fn animal(location: &Location, carcass: &Carcass) -> AnimalKey {
    AnimalKey {
        body: location.body,
        herd: carcass.herd,
        slot: carcass.slot,
    }
}

/// Tells the server of each kill of this machine it does not know yet, and once more of each kill
/// it did not tell back in time.
pub fn kills(
    (mut link, mut hunted): (ResMut<Link>, ResMut<Hunted>),
    herds: Res<Herds>,
    location: Option<Res<Location>>,
    time: Res<Time>,
) {
    let Some(location) = location else {
        return;
    };
    let now = time.elapsed_secs_f64();
    for kill in due(&mut hunted.unheard, now) {
        link.send(ClientMsg::Hunt(Act::Kill(kill)));
    }
    for carcass in &herds.slain {
        let key = carcass_key(carcass);
        if !hunted.known.insert(key) {
            continue;
        }
        let grade = herds.carved.iter().find(|c| c.key == key);
        let lasts = (carcass.bones - carcass.since).max(RECOVERY);
        let kill = Kill {
            animal: animal(&location, carcass),
            species: carcass.species,
            at: carcass.at.to_array(),
            since: carcass.since,
            grade: grade.map_or(2, |c| c.kill as u8),
            lasts: lasts as f32,
        };
        link.send(ClientMsg::Hunt(Act::Kill(kill)));
        hunted.unheard.push((kill, now));
    }
}

/// Returns the kills of `unheard` sent [`RESEND`] seconds or more before `now`, and forgets them:
/// each is sent once more, never twice.
pub(super) fn due(unheard: &mut Vec<(Kill, f64)>, now: f64) -> Vec<Kill> {
    let (late, wait): (Vec<_>, Vec<_>) = unheard
        .drain(..)
        .partition(|(_, sent)| now - sent >= RESEND);
    *unheard = wait;
    late.into_iter().map(|(kill, _)| kill).collect()
}

/// Tells the server of each part cut from a carcass that it does not know of yet.
pub fn carves(
    (mut link, mut hunted): (ResMut<Link>, ResMut<Hunted>),
    herds: Res<Herds>,
    location: Option<Res<Location>>,
) {
    let Some(location) = location else {
        return;
    };
    for cut in &herds.carved {
        let sent = hunted.taken.entry(cut.key).or_insert(0);
        let fresh = cut.taken & !*sent;
        *sent |= fresh;
        let found = herds.slain.iter().find(|c| carcass_key(c) == cut.key);
        let Some(carcass) = found.filter(|_| fresh != 0) else {
            continue;
        };
        for part in (0..64u8).filter(|part| fresh >> part & 1 == 1) {
            let animal = animal(&location, carcass);
            link.send(ClientMsg::Hunt(Act::Carve { animal, part }));
        }
    }
}
