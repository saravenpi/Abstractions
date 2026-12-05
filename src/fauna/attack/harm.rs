//! Harm: a blow that lands on an animal hurts it by its energy, pushes the part it struck, and breaks
//! that part when it carries more than the part can take. A blow that kills hands the animal to
//! [`super::slay`]: it falls and stays as a carcass.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::boss_mind::BossMind;
use super::fight::Grit;
use super::fracture::{breaks, detaches};
use super::gesture::Flinch;
use super::poised::{Stops, grit_of, reel, steered, strain};
use super::slay::slay;
use super::timing::Attacking;
use super::tune::FLINCH_PUSH;
use crate::avatar::strike::Hit;
use crate::combat::{self, Poise, Weight};
use crate::craft::build::Intent;
use crate::craft::harvest::{Cut, Harvest};
use crate::craft::matter::Grade;
use crate::fauna::beast::Beast;
use crate::fauna::herds::Herds;
use crate::fauna::sync::RemoteFauna;
use crate::fauna::want::Lead;
use crate::life::Species;
use crate::settings::{Combat, Persistent, Settings};
use crate::space::{Anchor, Clock};
use crate::world::Terrain;

/// An animal that was killed: blows and spears pass through it while it lies.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Dead;

/// The blows an animal took, which grade its tissue when it dies.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Wounds {
    /// Blows landed.
    pub hits: u8,
    /// True when one of them crushed.
    pub blunt: bool,
}

/// What harm reads and writes besides the animals.
#[derive(SystemParam)]
pub struct Harm<'w> {
    herds: ResMut<'w, Herds>,
    clock: Res<'w, Clock>,
    terrain: Res<'w, Terrain>,
    anchor: Res<'w, Anchor>,
    time: Res<'w, Time>,
    remote: Option<Res<'w, RemoteFauna>>,
    settings: Option<Res<'w, Persistent<Settings>>>,
    grit: Option<Res<'w, Grit>>,
}

/// A living animal a blow finds: its body, its wounds, its poise, the attack it is making and the
/// mind of a boss.
type Struck = (
    &'static mut Beast,
    Option<&'static mut Wounds>,
    Option<&'static Poise>,
    Option<&'static mut Attacking>,
    Option<&'static mut BossMind>,
);

/// Returns what the robot struck is told: the hit of `hit`, whether it broke the poise and
/// whether it killed.
fn told(hit: &Hit, broke: bool, killed: bool) -> combat::Hit {
    let blow = match (hit.item, hit.intent) {
        (u32::MAX, intent) => hit.load.blow(intent == Intent::Crush),
        (_, Intent::Cut) => combat::Blow::Slash,
        (_, Intent::Pierce | Intent::Throw) => combat::Blow::Pierce,
        (_, Intent::Crush) => combat::Blow::Blunt,
    };
    combat::Hit {
        by: hit.attacker,
        on: hit.victim,
        at: hit.at,
        normal: -hit.along,
        blow,
        weight: Weight::of(hit.blow.energy * hit.outcome.harm()),
        joules: hit.blow.energy * hit.outcome.harm(),
        guarded: false,
        broke,
        killed,
    }
}

/// Counts the blow `hit` into the `wounds` of its victim and returns the count.
fn wound(commands: &mut Commands, hit: &Hit, wounds: Option<Mut<Wounds>>) -> Wounds {
    let blunt = hit.intent == Intent::Crush;
    match wounds {
        Some(mut w) => {
            w.hits = w.hits.saturating_add(1);
            w.blunt |= blunt;
            *w
        }
        None => {
            let first = Wounds { hits: 1, blunt };
            commands.entity(hit.victim).insert(first);
            first
        }
    }
}

/// Returns the unit way `hit` moved in the frame of `beast`.
fn way(hit: &Hit, anchor: &Anchor, beast: &Beast) -> Vec3 {
    let way = anchor.to_frame(hit.at + hit.along) - anchor.to_frame(hit.at);
    (beast.spot.rot.inverse() * way)
        .as_vec3()
        .normalize_or_zero()
}

/// Pushes the body of `beast` that `hit` struck along the blow, by more the harder it hit.
fn flinch(
    commands: &mut Commands,
    (hit, anchor): (&Hit, &Anchor),
    (beast, species): (&Beast, &Species),
) {
    let along = way(hit, anchor, beast);
    let share = (hit.blow.energy / beast.wits.health.max.max(1e-3))
        .sqrt()
        .min(1.0)
        * hit.outcome.harm();
    let push = along * FLINCH_PUSH * species.body.length * share;
    commands
        .entity(hit.victim)
        .insert(Flinch { push, age: 0.0 });
}

/// Breaks the part `index` of `beast` when the blow carried more than it can take, a glance only its
/// share: it is marked broken, and a part on a stalk of its own falls off and gives its tissue at
/// once.
fn snap(
    commands: &mut Commands,
    (hit, wounds): (&Hit, Wounds),
    (beast, species): (&mut Beast, &Species),
    (index, asks): (usize, &mut MessageWriter<Harvest>),
) {
    if beast.wits.broken.has(index) || !breaks(species, index, hit.blow.energy * hit.outcome.harm())
    {
        return;
    }
    beast.wits.broken = beast.wits.broken.with(index);
    if detaches(species.body.parts[index].kind) {
        commands.entity(hit.part).despawn();
        beast.parts[index] = None;
        asks.write(Harvest(Cut {
            species: beast.index,
            part: index as u8,
            kill: Grade::of(wounds.hits, wounds.blunt),
        }));
    }
}

/// Drains the poise of `beast` of `species` by `hit` and staggers it along the blow when it breaks;
/// only the machine that steers it stops what `stops` holds. Returns whether it broke.
fn unbalance(
    commands: &mut Commands,
    (hit, ctx): (&Hit, &Harm),
    (beast, species): (&Beast, &Species),
    (poise, stops): (Option<&Poise>, Stops),
) -> bool {
    let scale = ctx
        .settings
        .as_deref()
        .map_or(Combat::Normal, |s| s.gameplay.combat)
        .poise();
    let joules = hit.blow.energy * hit.outcome.harm();
    let now = ctx.time.elapsed_secs();
    let (left, broke) = strain(poise.copied(), (species.history.mass, scale), joules, now);
    commands.entity(hit.victim).insert(left);
    if broke {
        let push = way(hit, &ctx.anchor, beast) * FLINCH_PUSH * species.body.length;
        let steers = steered(beast, ctx.remote.as_deref());
        let (attack, mind) = stops;
        let stops = (attack.filter(|_| steers), mind.filter(|_| steers));
        reel(
            commands,
            hit.victim,
            push,
            stops,
            grit_of(ctx.grit.as_deref()),
        );
    }
    broke
}

/// Pushes `beast` of `species` along `hit`, drains its poise and maybe breaks the part it struck,
/// and returns whether its poise broke. The stagger of a broken poise comes after the flinch, so it
/// is the push that shows.
fn shake(
    commands: &mut Commands,
    (hit, ctx, now): (&Hit, &Harm, Wounds),
    (beast, species): (&mut Beast, &Species),
    (poise, stops): (Option<&Poise>, Stops),
    asks: &mut MessageWriter<Harvest>,
) -> bool {
    let part = beast.parts.iter().position(|p| *p == Some(hit.part));
    if part.is_some() {
        flinch(commands, (hit, &*ctx.anchor), (&*beast, species));
    }
    let broke = unbalance(commands, (hit, ctx), (&*beast, species), (poise, stops));
    if let Some(part) = part {
        snap(commands, (hit, now), (beast, species), (part, asks));
    }
    broke
}

/// Takes the energy of each blow that landed from the health of the animal struck, pushes and maybe
/// breaks the part it struck, drains its poise and staggers it when that breaks, lets an animal with
/// no health left fall and become a carcass, and tells each blow as a [`combat::Hit`].
pub fn harm(
    mut commands: Commands,
    mut hits: MessageReader<Hit>,
    mut ctx: Harm,
    mut beasts: Query<Struck, Without<Dead>>,
    (mut asks, mut told_hits): (MessageWriter<Harvest>, MessageWriter<combat::Hit>),
) {
    let globe = ctx.terrain.globe().clone();
    let Some(life) = globe.life() else { return };
    for hit in hits.read() {
        let Ok((mut beast, wounds, poise, attack, mind)) = beasts.get_mut(hit.victim) else {
            continue;
        };
        let species = life.species.get(usize::from(beast.index));
        if !matches!(beast.lead, Lead::Herd { .. }) {
            continue;
        }
        let now = wound(&mut commands, hit, wounds);
        let stops = (poise, (attack, mind));
        let shaken = species.map(|sp| ((hit, &ctx, now), (&mut *beast, sp), stops));
        let broke = shaken.is_some_and(|(a, b, c)| shake(&mut commands, a, b, c, &mut asks));
        beast.wits.provoked = beast.temper.grudge;
        let killed = beast.wits.health.hurt(hit.blow.energy * hit.outcome.harm());
        told_hits.write(told(hit, broke, killed));
        if killed {
            let (herds, kill) = (&mut *ctx.herds, Grade::of(now.hits, now.blunt));
            let dead = (hit.victim, &mut *beast);
            slay(
                &mut commands,
                dead,
                (herds, ctx.clock.seconds),
                (&*ctx.terrain, kill, true),
            );
        }
    }
}
