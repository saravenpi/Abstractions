//! Tests of boarding by aim: the ship is a thing to aim at, boarded by aiming at its hull from a
//! little farther than the usual reach.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::aimable;
use crate::player::{Aimable, Verb};
use crate::ship::Ship;
use crate::space::Frame;
use crate::universe::BodyId;

/// A new ship registers for boarding, aimed at by its own collider, from farther than a chest.
#[test]
fn the_ship_is_a_thing_to_aim_at() {
    let mut world = World::new();
    world.add_observer(aimable);
    let frame = Frame::Surface(BodyId::default());
    let ship = world
        .spawn(Ship::at_rest(frame, DVec3::ZERO, DQuat::IDENTITY))
        .id();
    world.flush();
    let aim = *world.get::<Aimable>(ship).expect("registered");
    assert_eq!((aim.verb, aim.bounds), (Verb::Board, None));
    assert!(aim.reach > Aimable::new(Verb::Open).reach);
}
