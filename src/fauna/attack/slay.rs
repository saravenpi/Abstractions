//! A kill: the animal goes into the kill ledger with where and when, leaves a carcass that every
//! player sees, and falls where it stood.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::Dead;
use super::boss_loot::BossSlain;
use super::rest::Lain;
use super::slump::{Slump, framed};
use crate::craft::matter::Grade;
use crate::fauna::beast::Beast;
use crate::fauna::herds::Herds;
use crate::fauna::motion::dead::Fall;
use crate::fauna::want::{Lead, carcass_key};
use crate::life::{Species, hunt};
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

/// Returns how the carcass `key` of `beast` of `species` lies where the animal stood on `terrain`, the
/// way it faced, and how its body falls there from the pose it died in.
fn fall(beast: &Beast, species: &Species, (key, terrain): (u64, &Terrain)) -> (Lain, Slump) {
    let (root, spot, body) = (&beast.motion.root, beast.spot, &species.body);
    let lain = Lain::under(root.at.xz(), root.turn * Vec3::NEG_Z, body.length);
    let placed = lain.rest(&spot, &|p: Vec2| spot.ground(terrain, p));
    let mut pose = beast.motion.pose(body);
    framed(&spot, placed, &mut pose);
    let gravity = terrain.globe().gravity() as f32;
    let fall = Fall::new(body, key, &pose, gravity);
    (lain, Slump { fall, age: 0.0 })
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
    herds.ledger.kill(id, slot, now);
    herds.carved.push(Carved {
        key,
        taken: 0,
        kill,
    });
    herds.slain.push(carcass);
    commands
        .entity(entity)
        .insert((Dead, fall(beast, species, (key, terrain))));
    if species.boss {
        let msg = BossSlain {
            species: beast.index,
            name: species.name.clone(),
            planet: species.id.planet,
        };
        commands.queue(move |world: &mut World| {
            world.write_message(msg);
        });
    }
    beast.lead = Lead::Carcass { key, at };
}
