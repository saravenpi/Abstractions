//! Tests of who decides a death by poison: the machine that steers the animal lays it dead when the
//! drain kills it, and a machine that only draws it drains the same but waits for the kill.

use bevy::prelude::*;

use super::tests::{ailing, venom};
use crate::fauna::senses::Stance;
use crate::fauna::stage::run;
use crate::fauna::{Beast, Dead, Herds, RemoteFauna, SyncTarget};
use crate::space::Clock;

/// One frame of the rig, in seconds.
const FRAME: f32 = 1.0 / 30.0;

/// Tells the rig that another machine steers `victim`, where it stands now.
fn steered_elsewhere(app: &mut App, victim: Entity) {
    let world = app.world_mut();
    let time = world.resource::<Clock>().seconds;
    let beast = world.get::<Beast>(victim).expect("drawn");
    let target = SyncTarget {
        species: beast.index,
        pos: beast.spot.planet(beast.motion.root.at),
        vel: Vec3::ZERO,
        heading: Vec3::NEG_Z,
        stance: Stance::Calm,
        excite: 0.0,
        time,
    };
    let key = beast.lead.key();
    let mut remote = RemoteFauna::default();
    remote.targets.insert(key, target);
    world.insert_resource(remote);
}

/// Poisons `victim` through `part` with almost no health left, and runs a second.
fn drain(app: &mut App, (victim, part): (Entity, Entity)) {
    let world = app.world_mut();
    world
        .get_mut::<Beast>(victim)
        .expect("drawn")
        .wits
        .health
        .now = 1.0e-3;
    world.write_message(venom(victim, part));
    run(app, 1.0, FRAME);
}

/// A machine that steers the animal lays it dead when the drain kills it.
#[test]
fn the_steering_machine_lays_a_poisoned_animal_dead() {
    let (mut app, (victim, _, part)) = ailing();
    let slain = app.world().resource::<Herds>().slain.len();
    drain(&mut app, (victim, part));
    assert_eq!(app.world().resource::<Herds>().slain.len(), slain + 1);
}

/// A machine that only draws the animal drains its health the same, but leaves its death to the
/// machine that steers it: no carcass, no kill sent.
#[test]
fn a_drawing_machine_waits_for_the_kill() {
    let (mut app, (victim, _, part)) = ailing();
    let slain = app.world().resource::<Herds>().slain.len();
    steered_elsewhere(&mut app, victim);
    drain(&mut app, (victim, part));
    assert!(app.world().get::<Dead>(victim).is_none(), "left alive");
    assert_eq!(app.world().resource::<Herds>().slain.len(), slain);
    let left = app.world().get::<Beast>(victim).expect("drawn");
    assert_eq!(left.wits.health.now, 0.0);
}
