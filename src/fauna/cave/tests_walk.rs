//! Tests of the walk of the animals of the caves: with the robot in their chamber they keep walking
//! about instead of standing still, and with no robot near they roam their chamber.

use bevy::prelude::*;

use super::rig::{Den, den, dwellers};
use crate::fauna::Beast;
use crate::fauna::stage::{put, run};

/// Seconds of one frame of the tests.
const FRAME: f32 = 1.0 / 30.0;

/// Seconds the animals are watched, sampled once a second.
const WATCH: u32 = 30;

/// Metres from the first animal of the cave the robot stands in its chamber.
const BESIDE: f32 = 3.0;

/// Metres over the floor the root of the robot stands, as the stage stands it over the ground.
const STAND: f32 = 1.0;

/// Metres over the chamber the robot stands when it is far: past every sense of the animals.
const AWAY: f32 = 150.0;

/// What one animal did over the watch.
struct Tally {
    /// The animal.
    entity: Entity,
    /// Its root at the last sample, in its frame.
    at: Vec3,
    /// Metres it walked, summed a second at a time.
    walked: f32,
    /// Samples at which it rested from a goal it gave up.
    rested: u32,
}

/// Returns a cave in the world with its animals peopled, and the first of them.
fn peopled() -> (Den, Beast) {
    let mut den = den();
    run(&mut den.app, 0.5, FRAME);
    let (_, first) = dwellers(&mut den.app).remove(0);
    (den, first)
}

/// Watches the animals of `den` for [`WATCH`] seconds and returns what each did.
fn watch(den: &mut Den) -> Vec<Tally> {
    let found = dwellers(&mut den.app);
    let mut tallies: Vec<Tally> = found
        .iter()
        .map(|(entity, beast)| Tally {
            entity: *entity,
            at: beast.motion.root.at,
            walked: 0.0,
            rested: 0,
        })
        .collect();
    for _ in 0..WATCH {
        run(&mut den.app, 1.0, FRAME);
        for tally in &mut tallies {
            let world = den.app.world();
            let beast = world.get::<Beast>(tally.entity).expect("the animal stays");
            let at = beast.motion.root.at;
            tally.walked += at.xz().distance(tally.at.xz());
            tally.rested += u32::from(beast.wits.mind.resting());
            tally.at = at;
        }
    }
    tallies
}

/// With the robot on the floor of their chamber, [`BESIDE`] metres from one of them, the animals of
/// a cave keep walking: each walks more than 1.5 metres over half a minute, and rests from a goal it
/// gave up at most half of it.
#[test]
fn cave_animals_walk_with_the_robot_in_the_chamber() {
    let (mut den, first) = peopled();
    let bound = first.cave.expect("bound to its cave");
    let from = first.motion.root.at.xz();
    let at = from + (bound.center - from).normalize_or(Vec2::X) * BESIDE;
    let stand = Vec3::new(at.x, bound.floor(at) + STAND, at.y);
    put(&mut den.app, first.spot.planet(stand));
    for tally in watch(&mut den) {
        assert!(tally.walked > 1.5, "walked {} m", tally.walked);
        assert!(tally.rested <= WATCH / 2, "rested {} s", tally.rested);
    }
}

/// With the robot far from their cave, its animals roam their chamber: each walks more than a metre
/// over half a minute.
#[test]
fn calm_cave_animals_roam() {
    let (mut den, first) = peopled();
    let bound = first.cave.expect("bound to its cave");
    let over = Vec3::new(
        bound.center.x,
        bound.floor(bound.center) + AWAY,
        bound.center.y,
    );
    put(&mut den.app, first.spot.planet(over));
    for tally in watch(&mut den) {
        assert!(tally.walked > 1.0, "walked {} m", tally.walked);
    }
}
