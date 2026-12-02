//! Poise and stagger of animals. Every blow drains the poise of the animal it struck; a blow that
//! breaks it, or a parry of its attack, staggers it: the attack it was making stops where it is and
//! goes straight into its recovery, the opening the player can punish, and the body is thrown back
//! further than a flinch. Only the machine that steers an animal stops its attack; the others drain
//! the same poise from the same blows the hunt tells them, so the stagger reads the same on every
//! screen.

use bevy::prelude::*;

use super::gesture::Flinch;
use super::timing::Attacking;
use super::tune::{FLINCH_PUSH, FOLLOW};
use crate::combat::{Evade, Poise};
use crate::fauna::beast::Beast;
use crate::fauna::sync::RemoteFauna;
use crate::settings::{Combat, Persistent, Settings};
use crate::world::Terrain;

/// How many times further than a flinch a stagger throws the body, unitless.
const STAGGER_PUSH: f32 = 2.0;

/// The joules of a blow the hunt told of another player, waiting to drain the poise of the animal.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Battered(pub f32);

/// Stops `attack` where it is and puts it in its recovery: it lands nothing more and the body stays
/// open for the whole of it.
pub fn stagger(attack: &mut Attacking) {
    attack.struck = true;
    attack.t = attack.t.max(attack.wind + attack.blow() + FOLLOW);
}

/// Returns the poise of `beast` of `mass` kilograms drained by `joules` at clock `now`, and whether
/// it broke. An animal struck for the first time gets its whole poise, scaled by `scale`.
pub fn strain(
    poise: Option<Poise>,
    (mass, scale): (f32, f32),
    joules: f32,
    now: f32,
) -> (Poise, bool) {
    let mut poise = poise.unwrap_or_else(|| Poise::of(mass, scale));
    let broke = poise.take(joules, now);
    (poise, broke)
}

/// Returns true when this machine steers `beast`: it is not told by another.
pub fn steered(beast: &Beast, remote: Option<&RemoteFauna>) -> bool {
    !remote.is_some_and(|r| r.contains(beast.lead.key()))
}

/// Throws the animal `entity` back along `push` in its own frame as a stagger, and stops its
/// `attack`, which the caller passes only when this machine steers it.
pub fn reel(commands: &mut Commands, entity: Entity, push: Vec3, attack: Option<Mut<Attacking>>) {
    commands.entity(entity).insert(Flinch {
        push: push * STAGGER_PUSH,
        age: 0.0,
    });
    if let Some(mut attack) = attack {
        stagger(&mut attack);
    }
}

/// The animals the poise of a told blow or a parry reaches.
type Strained<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Beast,
        Option<&'static Poise>,
        Option<&'static mut Attacking>,
        Option<&'static Battered>,
    ),
>;

/// Drains the poise of each animal the hunt told a blow on, and staggers the ones it breaks. The
/// poise scales by the setting of this machine: on the machine that steers the animal, which alone
/// stops its attack, that is the difficulty the animal fights by (see [`Combat`]).
pub fn batter(
    (mut commands, time, terrain): (Commands, Res<Time>, Res<Terrain>),
    (settings, remote): (Option<Res<Persistent<Settings>>>, Option<Res<RemoteFauna>>),
    mut beasts: Strained,
) {
    let scale = settings
        .map_or(Combat::Normal, |s| s.gameplay.combat)
        .poise();
    let Some(life) = terrain.globe().life() else {
        return;
    };
    for (entity, beast, poise, attack, told) in &mut beasts {
        let Some(Battered(joules)) = told.copied() else {
            continue;
        };
        commands.entity(entity).remove::<Battered>();
        let Some(species) = life.species.get(usize::from(beast.index)) else {
            continue;
        };
        let mass = (species.history.mass, scale);
        let (left, broke) = strain(poise.copied(), mass, joules, time.elapsed_secs());
        commands.entity(entity).insert(left);
        if broke {
            let push = Vec3::Z * FLINCH_PUSH * species.body.length;
            let attack = attack.filter(|_| steered(beast, remote.as_deref()));
            reel(&mut commands, entity, push, attack);
        }
    }
}

/// Staggers every animal whose attack the robot parried, when this machine steers it.
pub fn parried(
    mut evades: MessageReader<Evade>,
    (mut commands, terrain, remote): (Commands, Res<Terrain>, Option<Res<RemoteFauna>>),
    mut beasts: Strained,
) {
    let Some(life) = terrain.globe().life() else {
        return;
    };
    for evade in evades.read() {
        let Evade::Parry { against, .. } = *evade else {
            continue;
        };
        let Ok((entity, beast, _, attack, _)) = beasts.get_mut(against) else {
            continue;
        };
        let Some(species) = life.species.get(usize::from(beast.index)) else {
            continue;
        };
        let push = Vec3::Z * FLINCH_PUSH * species.body.length;
        let attack = attack.filter(|_| steered(beast, remote.as_deref()));
        reel(&mut commands, entity, push, attack);
    }
}
