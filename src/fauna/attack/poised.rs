//! Poise and stagger of animals. Every blow drains the poise of the animal it struck; a blow that
//! breaks it, or a parry of its attack, staggers it: the attack it was making stops where it is and
//! goes straight into its recovery, the opening the player can punish, and the body is thrown back
//! further than a flinch. A boss also breaks off its combo and its special and takes the whole rest
//! between two combos. A run of staggers enrages the animal (see `super::fight::brain::rage`). Only
//! the machine that steers an animal stops its attack; the others drain the same poise from the same
//! blows the hunt tells them, so the stagger reads the same on every screen.

use bevy::prelude::*;

use super::boss_mind::BossMind;
use super::fight::Grit;
use super::fight::brain::Brain;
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

/// What a stagger stops in an animal: the move it is making, and the combo and the special of a boss.
pub type Stops<'a> = (Option<Mut<'a, Attacking>>, Option<Mut<'a, BossMind>>);

/// Returns the share every wait between two attacks takes, from the "Combat" setting.
pub fn grit_of(grit: Option<&Grit>) -> f32 {
    grit.map_or(1.0, |grit| grit.0)
}

/// Breaks off the combo and the special `mind` is in and starts the whole rest between two combos,
/// stretched by `grit`: the opening a poise break, a parry, a stun or a sleep gives the player.
pub fn break_off(mind: &mut BossMind, grit: f32) {
    mind.plan.end();
    mind.active = None;
    mind.timer = 0.0;
    mind.special_cd = mind.cooldown() * grit;
}

/// Stops `attack` where it is and puts it in its recovery: it lands nothing more and the body stays
/// open for the whole of it.
pub fn stagger(attack: &mut Attacking) {
    attack.struck = true;
    attack.t = attack.t.max(attack.wind + attack.blow() + FOLLOW);
}

/// Returns the poise of `beast` of `mass` kilograms drained by `joules` at clock `now`, and whether
/// it broke. Its whole poise is scaled by `scale`, the "Combat" setting of now, keeping the share
/// it had left.
pub fn strain(
    poise: Option<Poise>,
    (mass, scale): (f32, f32),
    joules: f32,
    now: f32,
) -> (Poise, bool) {
    let whole = Poise::of(mass, scale);
    let mut poise = poise.map_or(whole, |poise| poise.rescaled(whole.max));
    let broke = poise.take(joules, now);
    (poise, broke)
}

/// Returns true when this machine steers `beast`: it is not told by another.
pub fn steered(beast: &Beast, remote: Option<&RemoteFauna>) -> bool {
    !remote.is_some_and(|r| r.contains(beast.lead.key()))
}

/// Throws the animal `entity` back along `push` in its own frame as a stagger, stops its attack and,
/// for a boss, breaks off its combo with a rest stretched by `grit`. The caller passes `stops` only
/// when this machine steers it. Each stagger counts toward the rage of the animal.
pub fn reel(commands: &mut Commands, entity: Entity, push: Vec3, stops: Stops, grit: f32) {
    commands
        .entity(entity)
        .insert(Flinch {
            push: push * STAGGER_PUSH,
            age: 0.0,
        })
        .queue(|mut animal: EntityWorldMut| {
            if let Some(mut brain) = animal.get_mut::<Brain>() {
                brain.rage.broke();
            }
        });
    let (attack, mind) = stops;
    if let Some(mut attack) = attack {
        stagger(&mut attack);
    }
    if let Some(mut mind) = mind {
        mind.plan.rage.broke();
        break_off(&mut mind, grit);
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
        Option<&'static mut BossMind>,
    ),
>;

/// The settings and the grit of the fights.
type Levels<'w> = (Option<Res<'w, Persistent<Settings>>>, Option<Res<'w, Grit>>);

/// Drains the poise of each animal the hunt told a blow on, and staggers the ones it breaks. The
/// poise scales by the setting of this machine: on the machine that steers the animal, which alone
/// stops its attack, that is the difficulty the animal fights by (see [`Combat`]).
pub fn batter(
    (mut commands, time, terrain): (Commands, Res<Time>, Res<Terrain>),
    ((settings, grit), remote): (Levels, Option<Res<RemoteFauna>>),
    mut beasts: Strained,
) {
    let scale = settings
        .map_or(Combat::Normal, |s| s.gameplay.combat)
        .poise();
    let grit = grit_of(grit.as_deref());
    let Some(life) = terrain.globe().life() else {
        return;
    };
    for (entity, beast, poise, attack, told, mind) in &mut beasts {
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
            let steers = steered(beast, remote.as_deref());
            let stops = (attack.filter(|_| steers), mind.filter(|_| steers));
            reel(&mut commands, entity, push, stops, grit);
        }
    }
}

/// Staggers every animal whose attack the robot parried, when this machine steers it.
pub fn parried(
    mut evades: MessageReader<Evade>,
    (mut commands, terrain, remote): (Commands, Res<Terrain>, Option<Res<RemoteFauna>>),
    grit: Option<Res<Grit>>,
    mut beasts: Strained,
) {
    let grit = grit_of(grit.as_deref());
    let Some(life) = terrain.globe().life() else {
        return;
    };
    for evade in evades.read() {
        let Evade::Parry { against, .. } = *evade else {
            continue;
        };
        let Ok((entity, beast, _, attack, _, mind)) = beasts.get_mut(against) else {
            continue;
        };
        let Some(species) = life.species.get(usize::from(beast.index)) else {
            continue;
        };
        let push = Vec3::Z * FLINCH_PUSH * species.body.length;
        let steers = steered(beast, remote.as_deref());
        let stops = (attack.filter(|_| steers), mind.filter(|_| steers));
        reel(&mut commands, entity, push, stops, grit);
    }
}
