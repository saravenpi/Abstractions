//! Tests of the flinch: a living body moves whole, so no part leaves its socket, and on a dead body a
//! part hit as the animal dies, or cut from its carcass, stays where the carcass lies instead of
//! drifting away from it.

use std::time::Duration;

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::Dead;
use super::gesture::{Flinch, gesture};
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

/// A living body that flinches moves whole: every part by the same push, so the part hit does not
/// slide out of its socket and nothing that hangs on it is left behind.
#[test]
fn a_living_body_flinches_whole() {
    let (mut app, _) = app(true);
    run(&mut app, 1.0, 0.1);
    let world = app.world_mut();
    let mut beasts = world.query::<(Entity, &Beast)>();
    let drawn = |b: &Beast| b.parts.iter().flatten().copied().collect::<Vec<Entity>>();
    let (entity, parts) = beasts
        .iter(world)
        .map(|(e, b)| (e, drawn(b)))
        .find(|(_, parts)| parts.len() > 1)
        .expect("a drawn animal with parts");
    let push = Flinch {
        push: Vec3::X * 0.3,
        age: 0.0,
    };
    world.entity_mut(entity).insert(push);
    let place =
        |world: &World, part: &Entity| world.get::<Transform>(*part).expect("the part").translation;
    let before: Vec<Vec3> = parts.iter().map(|p| place(&*world, p)).collect();
    world
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f32(1.0 / 30.0));
    world.run_system_once(gesture).expect("the flinches run");
    let after = parts.iter().map(|p| place(&*world, p));
    let moved: Vec<Vec3> = after.zip(&before).map(|(a, b)| a - *b).collect();
    assert!(moved[0].length() > 0.1, "the body moved {} m", moved[0]);
    let apart = moved
        .iter()
        .map(|m| m.distance(moved[0]))
        .fold(0.0, f32::max);
    assert!(apart < 1e-4, "a part moved {apart} m away from the others");
}
