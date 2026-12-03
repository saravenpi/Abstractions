//! A kill: the animal goes into the kill ledger with where and when, leaves a carcass that every
//! player sees, and falls where it stood. An animal of a cave falls on the floor of its chamber and
//! leaves no carcass to the surface: its carcass is the body lying in the cave.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::Dead;
use super::boss_loot::BossSlain;
use super::rest::lying;
use super::slump::Slump;
use super::tune::LEAN;
use crate::craft::matter::Grade;
use crate::fauna::beast::Beast;
use crate::fauna::cave::floor_or;
use crate::fauna::herds::Herds;
use crate::fauna::want::{Lead, carcass_key};
use crate::life::Species;
use crate::life::hunt::{self, Carcass};
use crate::world::Terrain;

/// What was taken from one carcass and how cleanly its animal was killed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Carved {
    /// Identity of the carcass.
    pub key: u64,
    /// The parts taken, a bit for each part index.
    pub taken: u64,
    /// How cleanly it was killed.
    pub kill: Grade,
}

/// Returns the fall of `beast` of `species` at its place, lying on the side its key chooses.
fn fall(beast: &Beast, species: &Species, (key, ground): (u64, f32)) -> Slump {
    let root = &beast.motion.root;
    let ahead = (root.turn * Vec3::NEG_Z)
        .with_y(0.0)
        .normalize_or(Vec3::NEG_Z);
    let body = &species.body;
    let pivot = Vec3::new(root.at.x, root.place.y.max(ground), root.at.z);
    let axis = if key & 1 == 0 { ahead } else { -ahead };
    let turn = Quat::from_axis_angle(axis, std::f32::consts::FRAC_PI_2);
    Slump {
        pivot,
        axis,
        side: lying(body, &beast.motion.pose(body), (pivot, turn)),
        length: 2.0 * body.height,
        angle: LEAN.0,
        rate: LEAN.1,
        rest: std::f32::consts::FRAC_PI_2,
        air: pivot.y - ground,
        fell: 0.0,
        sink: 0.0,
    }
}

/// Records the death of the animal `entity`, whose `beast` of `species` was killed with `kill`: in
/// the ledger of its herd at universe time `now`, as a carcass at the place it stood, and as a body
/// that falls and stays.
pub fn slay(
    commands: &mut Commands,
    (entity, beast): (Entity, &mut Beast),
    (herds, now): (&mut Herds, f64),
    (terrain, kill): (&Terrain, Grade),
) {
    let Lead::Herd { id, slot } = beast.lead else {
        return;
    };
    let Some(life) = terrain.globe().life() else {
        return;
    };
    let Some(species) = life.species.get(usize::from(beast.index)) else {
        return;
    };
    let at = beast.spot.planet(beast.motion.root.at).normalize();
    let carcass = hunt::slain(life, (id, slot, beast.index), at, now);
    let key = carcass_key(&carcass);
    let spot = beast.spot;
    let ground = floor_or(beast.cave.as_ref(), beast.motion.root.at.xz(), |p| {
        spot.ground(terrain, p)
    });
    record(herds, carcass, (kill, beast.cave.is_some()), now);
    commands
        .entity(entity)
        .insert((Dead, fall(beast, species, (key, ground))));
    if species.boss {
        told(commands, beast, species);
    }
    beast.lead = Lead::Carcass { key, at };
}

/// Records `carcass`, killed with `kill` at universe time `now`, in the ledger and with how it was
/// killed; a carcass on the surface also joins the slain that scavengers come to. One in a cave,
/// `below`, does not: what comes to the slain walks the ground over the cave.
fn record(herds: &mut Herds, carcass: Carcass, (kill, below): (Grade, bool), now: f64) {
    let key = carcass_key(&carcass);
    herds.ledger.kill(carcass.herd, carcass.slot, now);
    herds.carved.push(Carved {
        key,
        taken: 0,
        kill,
    });
    if !below {
        herds.slain.push(carcass);
    }
}

/// Tells the world that the boss `beast` of `species` is slain.
fn told(commands: &mut Commands, beast: &Beast, species: &Species) {
    let msg = BossSlain {
        species: beast.index,
        name: species.name.clone(),
        planet: species.id.planet,
    };
    commands.queue(move |world: &mut World| {
        world.write_message(msg);
    });
}
