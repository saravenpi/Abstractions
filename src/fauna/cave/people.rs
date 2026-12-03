//! The peopling of a cave: once its root is in the world, one to [`MOST`] animals of species that fit
//! its chamber are spawned on its floor, as animals like any other, each tied to the cave by
//! [`InCave`]. A member killed is not spawned again while the ledger holds it dead.

use std::f32::consts::TAU;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::tune::{CAVE_KEY, HEADROOM, LEAST, MOST, ROOM};
use super::{CaveBound, InCave, Peopled};
use crate::fauna::beast::{Birth, spawn};
use crate::fauna::collide::math::grounded;
use crate::fauna::glow::{emissive, lit};
use crate::fauna::herds::Herds;
use crate::fauna::looks::Looks;
use crate::fauna::place::Spot;
use crate::fauna::want::{Lead, drawn};
use crate::life::{Life, Species};
use crate::space::{Clock, Placed};
use crate::universe::hash::{Rng, child};
use crate::world::Terrain;
use crate::world::caves::{CavePlan, Cavern};

/// What the peopling reads and writes.
#[derive(SystemParam)]
pub struct People<'w, 's> {
    commands: Commands<'w, 's>,
    terrain: Res<'w, Terrain>,
    clock: Res<'w, Clock>,
    time: Res<'w, Time>,
    herds: Res<'w, Herds>,
    looks: ResMut<'w, Looks>,
    stores: (
        ResMut<'w, Assets<Mesh>>,
        ResMut<'w, Assets<StandardMaterial>>,
    ),
    caverns: Query<'w, 's, (Entity, &'static Cavern, &'static Placed), Without<Peopled>>,
}

/// Peoples every cave in the world that is not peopled yet.
pub fn people(mut p: People) {
    let globe = p.terrain.globe().clone();
    let Some(life) = globe.life() else {
        return;
    };
    let caves: Vec<(Entity, Spot, CaveBound, CavePlan)> = p
        .caverns
        .iter()
        .map(|(cave, cavern, placed)| {
            let (spot, bound) = room(&cavern.0, placed);
            (cave, spot, bound, cavern.0.clone())
        })
        .collect();
    for (cave, spot, bound, plan) in caves {
        for slot in 0..count(&plan) {
            dwell(
                &mut p,
                (life, globe.seed()),
                (cave, &plan),
                (spot, bound),
                slot,
            );
        }
        p.commands.entity(cave).try_insert(Peopled);
    }
}

/// Returns how many animals the cave of `plan` holds: one to [`MOST`].
pub fn count(plan: &CavePlan) -> u8 {
    1 + Rng::new(child(plan.seed, 0xFA07)).below(MOST) as u8
}

/// Returns the flat frame the animals of the cave of `plan`, whose root is `placed`, move in, its
/// origin on the floor at the middle of the chamber, and the bound of that floor in it: [`ROOM`] of
/// the half-width of the chamber, the floor laid as a plane through the floor of the plan.
pub fn room(plan: &CavePlan, placed: &Placed) -> (Spot, CaveBound) {
    let middle = plan.chamber_center.xz();
    let floor = plan.floor_at(middle);
    let radius = (ROOM * plan.chamber_radius).max(LEAST);
    let half = 0.5 * radius;
    let slope = |way: Vec2| {
        (plan.floor_at(middle + way * half) - plan.floor_at(middle - way * half)) / (2.0 * half)
    };
    let origin = Vec3::new(middle.x, floor, middle.y).as_dvec3();
    let spot = Spot {
        origin: placed.pos + placed.rot * origin,
        rot: placed.rot,
    };
    let bound = CaveBound {
        floor_y: 0.0,
        tilt: Vec2::new(slope(Vec2::X), slope(Vec2::Y)),
        center: Vec2::ZERO,
        radius,
        height: plan.chamber_ceiling_y - plan.chamber_floor_y,
    };
    (spot, bound)
}

/// Returns the species index member `slot` of the cave of `plan` bound by `bound` is of: a species
/// of the planet's `life` adapted to caves when one fits, else any that fits. A species fits when it
/// walks or crawls on the ground, is no boss, stands under the roof and is shorter than the room.
pub fn pick(life: &Life, plan: &CavePlan, bound: &CaveBound, slot: u8) -> Option<u16> {
    let roof = plan.chamber_ceiling_y - plan.chamber_floor_y - HEADROOM;
    let fits = |s: &Species| {
        drawn(s)
            && grounded(s.body.locomotion)
            && !s.boss
            && s.body.height < roof
            && s.body.length < 2.0 * bound.radius
    };
    let among = |cave: bool| -> Vec<u16> {
        let kept = life.species.iter().enumerate();
        let kept = kept.filter(|&(_, s)| fits(s) && (s.cave || !cave));
        kept.map(|(i, _)| i as u16).collect()
    };
    let pool = Some(among(true))
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| among(false));
    let mut roll = Rng::new(child(plan.seed ^ CAVE_KEY, u64::from(slot)));
    let index = roll.below(pool.len().max(1) as u32) as usize;
    pool.get(index).copied()
}

/// Returns where member `slot` of the cave of `plan` comes into the world on the floor of `bound`,
/// and the way it faces: each on its own bearing from the middle, a seeded way out.
fn place(bound: &CaveBound, plan: &CavePlan, slot: u8) -> (Vec3, Vec3) {
    let mut rng = Rng::new(child(plan.seed, 0xCA7E + u64::from(slot)));
    let turn = TAU * f32::from(slot) / f32::from(count(plan)) + rng.unit() as f32 * 0.6;
    let metres = bound.radius * (0.2 + rng.unit() as f32 * 0.45);
    let at = bound.center + Vec2::from_angle(turn) * metres;
    let facing = Vec3::new(-turn.sin(), 0.0, turn.cos());
    (Vec3::new(at.x, bound.floor(at), at.y), facing)
}

/// Returns the materials of the parts of species `index` of `life`: its paints, its glowing parts lit
/// in full, as in the dark of a cave they always are.
fn skins(
    looks: &mut Looks,
    (life, index): (&Life, u16),
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Handle<StandardMaterial>> {
    let paints = looks.paints((life, index), materials);
    let glows = |s: &&Species| s.glow.is_some();
    let Some(species) = life.species.get(usize::from(index)).filter(glows) else {
        return paints;
    };
    let lamp = materials.add(StandardMaterial {
        emissive: emissive(species, 0.0),
        perceptual_roughness: 0.8,
        ..default()
    });
    let shown = lit(species).into_iter().zip(paints);
    shown
        .map(|(on, paint)| if on { lamp.clone() } else { paint })
        .collect()
}

/// Spawns member `slot` of the cave `cave` of `plan` on the planet of seed `seed`, unless the ledger
/// holds it dead: on the floor of `bound` in the frame `spot`, tied to the cave.
fn dwell(
    p: &mut People,
    (life, seed): (&Life, u64),
    (cave, plan): (Entity, &CavePlan),
    (spot, bound): (Spot, CaveBound),
    slot: u8,
) {
    let id = child(plan.seed, CAVE_KEY);
    let alive = !p.herds.ledger.dead(id, slot, p.clock.seconds);
    let Some(index) = pick(life, plan, &bound, slot).filter(|_| alive) else {
        return;
    };
    let (meshes, materials) = (&mut *p.stores.0, &mut *p.stores.1);
    let parts = p
        .looks
        .parts((seed, life), index, (&mut *meshes, &mut *materials));
    let parts = parts.to_vec();
    let skins = skins(&mut p.looks, (life, index), materials);
    let (at, facing) = place(&bound, plan, slot);
    let birth = Birth {
        lead: Lead::Herd { id, slot },
        species: (&life.species[usize::from(index)], index),
        at: (spot, at, facing),
        now: p.time.elapsed_secs(),
        cave: Some(bound),
    };
    let root = spawn(&mut p.commands, birth, &parts, &skins);
    p.commands.entity(root).try_insert(InCave(cave));
}
