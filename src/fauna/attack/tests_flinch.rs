//! Tests of the flinch: a living body is pushed at its hips, so no part leaves its socket and no planted
//! foot slides (see `crate::fauna::motion::tests_legs`), and on a dead body a
//! part hit as the animal dies, or cut from its carcass, stays where the carcass lies instead of
//! drifting away from it.

use std::time::Duration;

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::Dead;
use super::gesture::{Flinch, gesture};
use super::tune::FLINCH;
use crate::fauna::beast::Beast;
use crate::fauna::rig::app;
use crate::fauna::stage::run;

/// A dead body whose part was struck keeps that part where it lies over half a second, and its flinch
/// is dropped.
#[test]
fn a_dead_body_does_not_flinch_apart() {
    let (mut app, _) = app(true);
    run(&mut app, 1.0, 0.1);
    let world = app.world_mut();
    let mut beasts = world.query::<(Entity, &Beast)>();
    let (entity, part) = beasts
        .iter(world)
        .find_map(|(e, b)| Some((e, b.parts.first().copied().flatten()?)))
        .expect("a drawn animal with a part");
    let push = Flinch {
        push: Vec3::Y * 0.3,
        age: 0.0,
    };
    world.entity_mut(entity).insert((Dead, push));
    let before = *world.get::<Transform>(part).expect("the part");
    for _ in 0..15 {
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(1.0 / 30.0));
        world.run_system_once(gesture).expect("the flinches run");
    }
    let after = *world.get::<Transform>(part).expect("the part");
    let moved = after.translation.distance(before.translation);
    assert!(moved < 1e-6, "the part of the dead body drifted {moved} m");
    assert!(
        world.get::<Flinch>(entity).is_none(),
        "the dead body kept its flinch"
    );
}

/// A living body that flinches is pushed at its hips: the gesture hands the walk the push, fading over
/// the flinch, and the walk draws every part of the body but its legs moved by it.
#[test]
fn a_living_body_flinches_at_the_hips() {
    let (mut app, _) = app(true);
    run(&mut app, 1.0, 0.1);
    let world = app.world_mut();
    let mut beasts = world.query::<(Entity, &Beast)>();
    let entity = beasts
        .iter(world)
        .find(|(_, b)| b.parts.iter().flatten().count() > 1)
        .map(|(e, _)| e)
        .expect("a drawn animal with parts");
    let push = Flinch {
        push: Vec3::X * 0.3,
        age: 0.0,
    };
    world.entity_mut(entity).insert(push);
    let dt = 1.0 / 30.0;
    world
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f32(dt));
    world.run_system_once(gesture).expect("the flinches run");
    let beast = world.get::<Beast>(entity).expect("the animal");
    let want = 0.3 * (1.0 - dt / FLINCH);
    let got = beast.motion.push;
    assert!(
        (got.x - want).abs() < 1e-4 && got.y.abs() < 1e-6,
        "pushed {got}, not {want} m along x"
    );
}
