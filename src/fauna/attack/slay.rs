//! A kill: the animal goes into the kill ledger with where and when, leaves a carcass that every
//! player sees, and falls where it stood. An animal of a cave falls on the floor of its chamber and
//! leaves no carcass to the surface: its carcass is the body lying in the cave.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::Dead;
use super::boss_loot::BossSlain;
use super::rest::Lain;
use super::slump::{Slump, framed};
use crate::craft::matter::Grade;
use crate::fauna::beast::Beast;
use crate::fauna::cave::floor_or;
use crate::fauna::herds::Herds;
use crate::fauna::motion::dead::Fall;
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

/// Returns how the carcass `key` of `beast` of `species` lies where the animal stood, on `terrain` or
/// on the floor of its cave, the way it faced, and how its body falls there from the pose it died in.
fn fall(beast: &Beast, species: &Species, (key, terrain): (u64, &Terrain)) -> (Lain, Slump) {
    let (root, spot, body) = (&beast.motion.root, beast.spot, &species.body);
    let lain = Lain::under(root.at.xz(), root.turn * Vec3::NEG_Z, body.length);
    let cave = beast.cave.as_ref();
    let placed = lain.rest(&spot, &|p: Vec2| {
        floor_or(cave, p, |q| spot.ground(terrain, q))
    });
    let mut pose = beast.motion.pose(body);
    framed(&spot, placed, &mut pose);
    let gravity = terrain.globe().gravity() as f32;
    let fall = Fall::new(body, key, &pose, gravity);
    (lain, Slump { fall, age: 0.0 })
}

/// Records the death of the animal `entity`, whose `beast` of `species` was killed with `kill`: in
/// the ledger of its herd at universe time `now`, as a carcass at the place it stood, and as a body
/// that falls and stays. `ours` is true on the machine whose blow or drain killed it, the only one
/// that drops what a boss leaves; a machine told the kill of another draws it and drops nothing.
pub fn slay(
    commands: &mut Commands,
    (entity, beast): (Entity, &mut Beast),
    (herds, now): (&mut Herds, f64),
    (terrain, kill, ours): (&Terrain, Grade, bool),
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
    record(herds, carcass, (kill, beast.cave.is_some()), now);
    commands
        .entity(entity)
        .insert((Dead, fall(beast, species, (key, terrain))));
    if species.boss {
        told(commands, beast, species, ours);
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

/// Tells the world that the boss `beast` of `species` is slain, with its loot when `loot` is true.
fn told(commands: &mut Commands, beast: &Beast, species: &Species, loot: bool) {
    let msg = BossSlain {
        species: beast.index,
        name: species.name.clone(),
        planet: species.id.planet,
        loot,
    };
    commands.queue(move |world: &mut World| {
        world.write_message(msg);
    });
}
