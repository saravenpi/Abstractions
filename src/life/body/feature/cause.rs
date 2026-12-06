//! The causes of anatomy: how dangerous a species is, how cold its world, how much its belly sags,
//! and from these which focal features it wants, in order.
//!
//! Features come from the plan and the physics, never from the dice alone (rule 4 of
//! `handoff/PLAN-creature-realism.md`). Venom and the rung of the planet do not reach a body as it is
//! built, so the armoured builds stand for the armoured animals of an old world.

use super::super::rules::{cold, gravity};
use super::FeatureKind;
use super::donor::Donor;
use super::tune::{GIANT, HEAVY, MANE_COLD, RIDGE_DANGER, SAG_DECADES};
use crate::life::{Guild, History, Role, World};
use crate::universe::STANDARD_GRAVITY;

/// What the anatomy of a species follows from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cause {
    /// How dangerous the species is, 0 (harmless) to 1 (as dangerous as a boss).
    pub danger: f32,
    /// How cold its world is, -1 (hot) to 1 (cold).
    pub cold: f32,
    /// How much its belly sags, 0 to 1: more for heavy animals under strong gravity.
    pub sag: f32,
}

/// Returns the causes of the anatomy of a species of `role` and `history` on `world`.
///
/// Danger grows with the decades of mass up to the lightest boss of the world, [`GIANT`] times the
/// gravity factor `web::boss` uses, at the pace the guild sets: a hunter of half the decades is half
/// as dangerous, a grazer of the same mass far less. Every boss is at least that heavy, so every boss
/// has a danger of 1.
pub fn cause(role: &Role, history: &History, world: &World) -> Cause {
    let heavy = (STANDARD_GRAVITY as f32 / world.gravity.max(1.0))
        .powi(3)
        .clamp(HEAVY.0, HEAVY.1);
    let decades = history.mass.max(1.0).log10();
    let size = (decades / (GIANT * heavy).log10()).clamp(0.0, 1.0);
    let sag = (decades / SAG_DECADES * gravity(world).sqrt()).clamp(0.0, 1.0);
    Cause {
        danger: size.powf(1.0 / threat(role.guild)),
        cold: cold(world),
        sag,
    }
}

/// Returns how fast danger rises with mass for `guild`, 0 to 1: hunters at once, ambushers almost,
/// scavengers and big plant eaters slowly, the rest least.
fn threat(guild: Guild) -> f32 {
    match guild {
        Guild::Hunter => 1.0,
        Guild::Ambusher => 0.9,
        Guild::Scavenger => 0.6,
        Guild::Grazer | Guild::Browser => 0.45,
        _ => 0.35,
    }
}

/// Skeletal archetypes built on reptiles: the theropod, the hexapod stalker, the behemoth, the
/// sprawler and the shelled build.
const REPTILES: [u8; 5] = [5, 6, 7, 8, 11];

/// Returns the focal features a species of skeletal `archetype`, eating as `guild`, wants by `cause`,
/// first preferred: a mane in the cold, horns on a charger, a ridge down the back on a reptile build
/// that is dangerous or lies in ambush, a crest it can raise on an ambusher, plates on the armoured
/// builds (the behemoth, the sprawler and the shelled), then the features of its donor animals.
pub fn wanted(archetype: u8, guild: Guild, cause: Cause, donor: &Donor) -> Vec<FeatureKind> {
    let armed = cause.danger >= RIDGE_DANGER || guild == Guild::Ambusher;
    let rules = [
        (cause.cold >= MANE_COLD, FeatureKind::Mane),
        (archetype == 4, FeatureKind::Horn),
        (REPTILES.contains(&archetype) && armed, FeatureKind::Spike),
        (guild == Guild::Ambusher, FeatureKind::Crest),
        (matches!(archetype, 7 | 8 | 11), FeatureKind::Plate),
    ];
    let caused = rules.into_iter().filter(|(holds, _)| *holds);
    caused.map(|(_, kind)| kind).chain(donor.focal).collect()
}
