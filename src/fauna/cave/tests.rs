//! Tests of the animals of the caves: a streamed cave is peopled with animals like any other, standing
//! on the floor of its chamber and not on the ground over it, they stay in the chamber, take a body
//! near the robot and despawn with their cave.

use bevy::prelude::*;

use super::people::{count, pick, room};
use super::rig::{Den, den, dwellers};
use crate::fauna::bulk::{Bulk, PartBulk};
use crate::fauna::collide::math::grounded;
use crate::fauna::stage::{put, run};
use crate::fauna::sunk::depth;
use crate::fauna::{Beast, Creature};
use crate::space::Placed;
use crate::world::Terrain;

/// Seconds of one frame of the tests.
const FRAME: f32 = 1.0 / 30.0;

/// Metres the root of an animal may stand off the floor the plan of its cave gives.
const ON_FLOOR: f32 = 0.6;

/// Returns how far over the floor of the plan of `den` the root of `beast` stands, in metres.
fn off_floor(den: &Den, beast: &Beast) -> f32 {
    let at = den.frame.local(beast.spot.planet(beast.motion.root.at));
    at.y - den.plan.floor_at(at.xz())
}

/// A cave in the world is peopled with animals: each a [`Creature`] and a [`Beast`] bound to the cave,
/// standing on the floor of its chamber, metres under the ground over it.
#[test]
fn a_cave_is_peopled_with_animals_on_its_floor() {
    let mut den = den();
    run(&mut den.app, 0.5, FRAME);
    let found = dwellers(&mut den.app);
    assert_eq!(
        found.len(),
        usize::from(count(&den.plan)),
        "animals of the cave"
    );
    let terrain = den.app.world().resource::<Terrain>().clone();
    for (entity, beast) in &found {
        assert!(
            den.app.world().get::<Creature>(*entity).is_some(),
            "a creature"
        );
        assert!(beast.cave.is_some(), "bound to its cave");
        let off = off_floor(&den, beast);
        assert!(off.abs() < ON_FLOOR, "{off} m off the floor");
        let root = beast.motion.root.at;
        let surface = beast.spot.ground(&terrain, root.xz());
        assert!(
            root.y < surface - 2.0,
            "at {} under ground at {surface}",
            root.y
        );
    }
}

/// Over a minute the animals of a cave stay drawn, inside the radius of their bound, on its floor with
/// no foot under it, and on the floor of the plan.
#[test]
fn cave_animals_stay_in_their_chamber() {
    let mut den = den();
    run(&mut den.app, 0.5, FRAME);
    let many = dwellers(&mut den.app).len();
    for _ in 0..60 {
        run(&mut den.app, 1.0, FRAME);
        let found = dwellers(&mut den.app);
        assert_eq!(found.len(), many, "an animal of the cave went");
        for (_, beast) in &found {
            let bound = beast.cave.expect("bound to its cave");
            let root = beast.motion.root.at;
            assert!(!beast.fade.leaving(), "fading out");
            assert!(root.xz().distance(bound.center) <= bound.radius + 1e-3);
            assert!((root.y - bound.floor(root.xz())).abs() < 1e-3);
            let deep = depth(beast, &|p| bound.floor(p)).unwrap_or(0.0);
            assert!(deep < 0.3, "a foot {deep} m under the floor");
            assert!(off_floor(&den, beast).abs() < ON_FLOOR);
        }
    }
}

/// An animal of a cave the robot stands beside gets a body the robot meets.
#[test]
fn a_cave_animal_near_the_robot_has_a_body() {
    let mut den = den();
    run(&mut den.app, 0.5, FRAME);
    let (entity, beast) = dwellers(&mut den.app).remove(0);
    let beside = beast
        .spot
        .planet(beast.motion.root.at + Vec3::new(1.5, 0.5, 0.0));
    put(&mut den.app, beside);
    run(&mut den.app, 0.1, FRAME);
    let world = den.app.world_mut();
    let bulked = world.get::<Bulk>(entity).is_some();
    let parts = beast.parts.iter().flatten();
    let fitted = parts
        .into_iter()
        .any(|p| world.get::<PartBulk>(*p).is_some());
    assert!(bulked || fitted, "no body near the robot");
}

/// Despawning a cave despawns its animals with it.
#[test]
fn cave_animals_despawn_with_their_cave() {
    let mut den = den();
    run(&mut den.app, 0.5, FRAME);
    assert!(!dwellers(&mut den.app).is_empty());
    let world = den.app.world_mut();
    world.entity_mut(den.cave).despawn();
    world.flush();
    let mut beasts = world.query::<&Beast>();
    assert!(
        beasts.iter(world).all(|b| b.cave.is_none()),
        "an animal outlived its cave"
    );
}

/// Every animal a cave is peopled with walks or crawls on the ground, is no boss, stands under the
/// roof of the chamber and is shorter than the room it roams.
#[test]
fn a_cave_holds_only_animals_that_fit_it() {
    let den = den();
    let terrain = den.app.world().resource::<Terrain>().clone();
    let life = terrain.globe().life().expect("a living planet").clone();
    let placed = Placed {
        pos: den.frame.origin,
        rot: den.frame.rot,
    };
    let (_, bound) = room(&den.plan, &placed);
    let roof = den.plan.chamber_ceiling_y - den.plan.chamber_floor_y;
    for slot in 0..count(&den.plan) {
        let index = pick(&life, &den.plan, &bound, slot).expect("a species fits");
        let species = &life.species[usize::from(index)];
        assert!(grounded(species.body.locomotion) && !species.boss);
        assert!(species.body.height < roof && species.body.length < 2.0 * bound.radius);
    }
}
