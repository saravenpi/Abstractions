//! Tests of the door of the habitat: it blocks the doorway shut and lets a body through open, it takes
//! the time its mass asks for, it never shuts on a body and it never opens by itself.

use avian3d::prelude::*;
use bevy::math::Affine3A;
use bevy::prelude::*;

use super::door::{Door, Hinge, LEAF, seconds, stepped, travel};
use super::habitat::{self, DOOR, SIZE};
use super::plan::draw;
use super::spawn::solid;
use super::stage::{pushed, stage};
use super::tests::base;
use super::tune::{DOOR_PASS, DOOR_REACH};

/// Height in metres of the middle of the body of the robot above the floor it stands on, with a
/// little air under it.
const STAND: f32 = 0.95;

/// Returns a physics stage that holds the solid boxes of the base of the world of `seed`, the box
/// that closes its doorway as a body of its own, and the pose of its habitat.
fn raised(seed: u64) -> (App, Entity, Affine3A) {
    let (base, globe) = base(seed);
    let lot = base.lot(&globe);
    let pose = habitat::pose(&lot);
    let hinge = Hinge::on(pose);
    let mut app = stage(solid(&draw(&lot).blocks));
    let shut = Transform::from_translation(hinge.shut).with_rotation(hinge.rot);
    let leaf = Collider::cuboid(LEAF.x, LEAF.y, LEAF.z);
    let barrier = app.world_mut().spawn((RigidBody::Static, leaf, shut)).id();
    (0..3).for_each(|_| app.update());
    (app, barrier, pose)
}

/// Walks the body of the robot from the landing straight at the doorway for three seconds and
/// returns how far in front of the middle of the front wall it ends, in metres: negative inside.
fn walked_in(app: &mut App, pose: Affine3A) -> f32 {
    let from = pose.transform_point3(Vec3::new(DOOR.x, STAND, SIZE.z * 0.5 + 1.2));
    let inward = pose.transform_vector3(Vec3::NEG_Z);
    let end = pushed(app, from, inward * 2.0, (90, 30.0));
    pose.inverse().transform_point3(end).z - DOOR.z
}

/// Walks the body of the robot from the hall straight out of the doorway for three seconds and
/// returns how far in front of the middle of the front wall it ends, in metres.
fn walked_out(app: &mut App, pose: Affine3A) -> f32 {
    let hall = pose.transform_point3(Vec3::new(DOOR.x, STAND, 1.0));
    let outward = pose.transform_vector3(Vec3::Z) * 2.0;
    let out = pushed(app, hall, outward, (90, 30.0));
    pose.inverse().transform_point3(out).z - DOOR.z
}

/// With the door shut a body that walks at it stays outside. With the box of the doorway taken out, as
/// the open door does, the same walk ends in the hall, and from the hall back out on the landing.
/// With the box put back the body is stopped again.
#[test]
fn the_door_blocks_shut_and_passes_open() {
    for seed in [1, 7, 42] {
        let (mut app, barrier, pose) = raised(seed);
        let shut = walked_in(&mut app, pose);
        assert!(shut > 0.3, "seed {seed}: shut, the body got to {shut}");
        app.world_mut().entity_mut(barrier).insert(ColliderDisabled);
        (0..3).for_each(|_| app.update());
        let open = walked_in(&mut app, pose);
        assert!(open < -3.0, "seed {seed}: open, the body got to {open}");
        let left = walked_out(&mut app, pose);
        assert!(left > 0.8, "seed {seed}: the body left to {left}");
        let mut shutter = app.world_mut().entity_mut(barrier);
        shutter.remove::<ColliderDisabled>();
        (0..3).for_each(|_| app.update());
        let again = walked_in(&mut app, pose);
        assert!(again > 0.3, "seed {seed}: shut again, at {again}");
    }
}

/// The door takes the time its mass and its motor give, between one and two and a half seconds; the
/// leaf starts and ends at rest, is half way at half time, and never goes back while it opens. A body
/// passes only once the leaf has slid far enough.
#[test]
fn the_door_takes_the_time_of_its_mass() {
    let time = seconds();
    assert!((1.0..2.5).contains(&time), "{time} s");
    assert_eq!((travel(0.0), travel(1.0)), (0.0, 1.0));
    assert!((travel(0.5) - 0.5).abs() < 1e-6);
    let share = |i: u32| travel(i as f32 * 0.01);
    assert!((0..100).all(|i| share(i) <= share(i + 1)));
    assert!(share(1) < 0.001 && share(99) > 0.999);
    let opened = (0..120).fold(0.0, |phase, _| stepped(phase, true, 1.0 / 60.0));
    assert_eq!(opened, 1.0);
    let part = stepped(opened, false, time * 0.25);
    assert!((part - 0.75).abs() < 1e-4);
    assert_eq!(stepped(part, false, 10.0), 0.0);
    let door = |phase: f32| Door {
        phase,
        ..Door::default()
    };
    assert!(!door(0.0).passable() && door(1.0).passable());
    assert!((0..=100).all(|i| door(i as f32 * 0.01).passable() == (share(i) >= DOOR_PASS)));
}

/// On three worlds, wherever the body of a robot would touch the box that closes the doorway, the
/// base says it stands in the doorway. A body that waits a step away on either side does not, and
/// reaches the switch of the door; the wake point does not.
#[test]
fn a_body_at_the_leaf_stands_in_the_doorway() {
    for seed in [1, 7, 42] {
        let (base, globe) = base(seed);
        let lot = base.lot(&globe);
        let pose = habitat::pose(&lot);
        let planet = |x: f32, z: f32| lot.planet(pose.transform_point3(Vec3::new(x, STAND, z)));
        let leaf = SIZE.z * 0.5 + LEAF.z * 0.5;
        let offsets =
            (-19..=19).flat_map(|i| (-7..=7).map(move |k| (i as f32 * 0.05, k as f32 * 0.05)));
        for (x, z) in offsets {
            let seen = base.in_doorway(planet(DOOR.x + x, leaf + z));
            assert!(seen, "seed {seed}: a body {x} m aside, {z} m off the leaf");
        }
        let depth = DOOR_REACH.1 as f32 + 0.1;
        for z in [DOOR.z - depth, DOOR.z + depth] {
            assert!(!base.in_doorway(planet(DOOR.x, z)));
            assert!(base.at_door(planet(DOOR.x, z)));
        }
        assert!(!base.at_door(base.wake));
    }
}

/// The door never moves by itself: a shut door with a body in the doorway stays shut, a door asked shut
/// with a body in the doorway stops where it is, and once the doorway is free it runs shut. A door asked
/// open opens whoever stands there.
#[test]
fn a_held_door_neither_opens_nor_shuts() {
    let shut = Door {
        open: false,
        held: true,
        phase: 0.0,
    };
    assert_eq!(shut.run(0.1), 0.0);
    let halfway = Door { phase: 0.4, ..shut };
    assert_eq!(halfway.run(0.1), 0.4);
    let free = Door {
        held: false,
        ..halfway
    };
    assert!(free.run(0.1) < free.phase);
    let asked = Door {
        open: true,
        ..halfway
    };
    assert!(asked.run(0.1) > asked.phase);
}
