//! The attacks of animals, for everyone: the client that steers an animal starts its attacks and says
//! which move starts, and the others start the same one, so the wind-up and the lunge play in step. A
//! move told while another plays replaces it: the largest animal cuts its moves short to string them
//! into combos.

use abstractions_net::wire::Attack;
use bevy::prelude::*;

use super::tune::ATTACK_LATE;
use crate::fauna::{Attacking, Beast, Creature, Dead, Grit, Lead};
use crate::net::hunt::Hunted;
use crate::net::hunt::blows::key_of;
use crate::net::hunt::hooks::{self, Echoes};
use crate::net::link::Link;
use crate::space::{Clock, Location};
use crate::world::Terrain;

/// Run condition: some animal began an attack this frame.
pub fn began(started: Query<(), Added<Attacking>>) -> bool {
    !started.is_empty()
}

/// Tells the server of each attack an animal this machine steers began, but not of the ones it
/// played because another machine told them.
pub fn send(
    (mut link, mut hunted): (ResMut<Link>, ResMut<Hunted>),
    (location, clock): (Res<Location>, Res<Clock>),
    started: Query<(Entity, &Creature, &Attacking), Added<Attacking>>,
) {
    let Some(you) = link.you else {
        return;
    };
    for (entity, creature, attacking) in &started {
        if let Some(at) = hunted.played.attacks.iter().position(|e| *e == entity) {
            hunted.played.attacks.swap_remove(at);
            continue;
        }
        let attack = Attack {
            animal: key_of(&location, creature),
            kind: attacking.wire(),
            target: Some(you),
            started: clock.seconds,
        };
        hooks::send_attack(&mut link, attack);
    }
}

/// Returns the move `told` makes an animal of `beast` begin on this machine, `now` seconds into the
/// universe, its wind-up stretched by `grit`, held and feinted as told, or nothing when the move is
/// unknown or too late.
fn begin(
    told: &Attack,
    (beast, terrain): (&Beast, &Terrain),
    (now, grit): (f64, f32),
) -> Option<Attacking> {
    let globe = terrain.globe();
    let species = globe.life()?.species.get(usize::from(beast.index))?;
    let late = now - told.started;
    let (mv, (hold, feint)) = Attacking::unwire(told.kind).filter(|_| late < ATTACK_LATE)?;
    let maker = (species.body.length, species.boss);
    let mut attack = Attacking::varied(mv, maker, (globe.gravity() as f32, grit), (0.0, feint));
    attack.hold = hold * attack.wind;
    attack.t = late.max(0.0) as f32;
    Some(attack)
}

/// The animals drawn here that are alive, and whether each is attacking.
type Living<'w, 's> = Query<'w, 's, (Entity, &'static Beast, Has<Attacking>), Without<Dead>>;

/// Starts the attacks the others told on the animals drawn here, in place of any they play.
pub fn play(
    (mut echoes, mut hunted): (ResMut<Echoes>, ResMut<Hunted>),
    (location, clock, terrain): (Res<Location>, Res<Clock>, Res<Terrain>),
    (beasts, grit): (Living, Option<Res<Grit>>),
    mut commands: Commands,
) {
    let grit = grit.as_deref().map_or(1.0, |grit| grit.0);
    for told in std::mem::take(&mut echoes.attacks) {
        let (herd, slot) = (told.animal.herd, told.animal.slot);
        let drawn =
            |b: &Beast| matches!(b.lead, Lead::Herd { id, slot: s } if id == herd && s == slot);
        let found = beasts.iter().find(|(_, b, _)| drawn(b));
        let begun = found.and_then(|(e, b, was)| {
            Some((e, was, begin(&told, (b, &terrain), (clock.seconds, grit))?))
        });
        let Some((entity, was, attack)) = begun.filter(|_| told.animal.body == location.body)
        else {
            continue;
        };
        commands.entity(entity).insert(attack);
        if !was {
            hooks::keep(&mut hunted.played.attacks, entity);
        }
    }
}
