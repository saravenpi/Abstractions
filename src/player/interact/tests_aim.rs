//! Tests of aiming: the ray picks the nearest thing it passes through, never one behind a wall,
//! never one out of reach or behind the robot, and every fixture of the habitat registers for the
//! action it is used for.

use bevy::math::Affine3A;
use bevy::prelude::*;

use super::Verb;
use super::aim::{Aimable, fixture, used};
use super::pick::{Sighted, Wall, enters, nearest};
use super::tune::REACH;
use crate::home::Fixture;

/// A level ray from the eyes of a robot standing at the origin, looking down -z.
const RAY: (Vec3, Vec3) = (Vec3::new(0.0, 0.7, 0.0), Vec3::NEG_Z);

/// Returns how far along [`RAY`] it enters a cube of half side `half` centred `ahead` metres in
/// front of the eyes, `aside` metres to the right.
fn cube(ahead: f32, aside: f32, half: f32) -> Option<f32> {
    let pose = Affine3A::from_translation(Vec3::new(aside, 0.7, -ahead));
    enters(&pose, (Vec3::ZERO, Vec3::splat(half)), RAY)
}

/// Returns `entity` seen by the ray `enter` metres along it, within the usual reach.
fn seen(entity: u32, enter: f32) -> Sighted {
    Sighted {
        entity: Entity::from_raw_u32(entity).expect("an entity"),
        enter,
        reach: REACH,
    }
}

/// The ray enters a cube at its near face, misses one beside it, enters at once one around the
/// eyes, and finds a turned, scaled box at its turned face.
#[test]
fn the_ray_enters_the_box_of_a_thing() {
    let near = cube(2.0, 0.0, 0.25).expect("hit");
    assert!((near - 1.75).abs() < 1e-5, "{near}");
    assert_eq!(cube(2.0, 1.0, 0.25), None);
    assert_eq!(cube(0.0, 0.0, 0.5), Some(0.0));
    assert_eq!(cube(-2.0, 0.0, 0.25), None);
    let turned = Affine3A::from_scale_rotation_translation(
        Vec3::splat(2.0),
        Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        Vec3::new(0.0, 0.7, -3.0),
    );
    let enter = enters(&turned, (Vec3::ZERO, Vec3::new(0.1, 0.1, 0.5)), RAY).expect("hit");
    assert!((enter - 2.8).abs() < 1e-4, "{enter}");
}

/// Of two things on the line of sight, the nearer is picked whichever comes first in the list.
#[test]
fn the_ray_picks_the_nearest_thing() {
    let robot = Vec3::ZERO;
    let both = [seen(1, 2.0), seen(2, 1.2)];
    assert_eq!(nearest(both, RAY, robot, None), Some(both[1].entity));
    let swapped = [seen(2, 1.2), seen(1, 2.0)];
    assert_eq!(nearest(swapped, RAY, robot, None), Some(both[1].entity));
}

/// A thing behind a wall is not picked; one in front of it is, and a thing whose own collider is
/// what the ray hit is picked where it hit.
#[test]
fn a_thing_behind_a_wall_is_not_picked() {
    let robot = Vec3::ZERO;
    let wall = Some(Wall {
        entity: Entity::from_raw_u32(9).expect("an entity"),
        at: 1.0,
    });
    assert_eq!(nearest([seen(1, 1.6)], RAY, robot, wall), None);
    let front = seen(1, 0.8);
    assert_eq!(nearest([front], RAY, robot, wall), Some(front.entity));
    let solid = seen(9, 1.0);
    assert_eq!(nearest([solid], RAY, robot, wall), Some(solid.entity));
}

/// Nothing out of reach of the robot is picked, nor a thing behind it on the ray of a camera that
/// looks from behind.
#[test]
fn nothing_out_of_reach_is_picked() {
    let robot = Vec3::ZERO;
    assert_eq!(nearest([seen(1, REACH + 0.5)], RAY, robot, None), None);
    let short = Sighted {
        reach: 1.0,
        ..seen(2, 1.5)
    };
    assert_eq!(nearest([short], RAY, robot, None), None);
    let behind = (Vec3::new(0.0, 2.0, 4.0), Vec3::NEG_Z);
    let over = seen(3, 3.0);
    assert_eq!(nearest([over], behind, robot, None), None);
    let past = seen(4, 5.0);
    assert_eq!(nearest([past], behind, robot, None), Some(past.entity));
}

/// Every fixture of the habitat becomes a thing to aim at for its own action, within the usual
/// reach.
#[test]
fn every_fixture_registers_for_its_action() {
    let mut world = World::new();
    world.add_observer(fixture);
    let kinds = [Fixture::Door, Fixture::Workshop, Fixture::Cradle];
    let things = kinds.map(|kind| world.spawn(kind).id());
    world.flush();
    let verbs = [Verb::Door, Verb::Open, Verb::Repair];
    for ((kind, thing), verb) in kinds.into_iter().zip(things).zip(verbs) {
        assert_eq!(used(kind), verb);
        let aim = world.get::<Aimable>(thing).expect("registered");
        assert_eq!((aim.verb, aim.reach), (verb, REACH), "{kind:?}");
    }
}
