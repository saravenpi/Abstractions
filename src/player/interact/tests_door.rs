//! Tests of aiming at the door of the habitat: the doorway is the door to aim at from the hall and
//! from the landing, with the door open or shut, and the slid leaf from the landing. Nothing is
//! aimed at through the front wall. Everything is in the frame of the shut leaf: the hall lies
//! toward -z, the landing toward +z, the floor 1.12 m below the origin.

use bevy::math::Affine3A;
use bevy::prelude::*;

use super::pick::{Sighted, Wall, enters, nearest};
use super::tune::REACH;
use crate::home::{LEAF, OPENING, SLIDE};

/// The doorway, the leaf, the box that closes the doorway and the front wall, by number.
const DOORWAY: u32 = 1;
/// The leaf of the door.
const LEAF_ID: u32 = 2;
/// The box that closes the doorway while the door is shut.
const BARRIER: u32 = 3;
/// The front wall beside the doorway.
const WALL: u32 = 4;

/// Middle of the body of a robot standing in the hall 1.5 m from the shut leaf.
const HALL: Vec3 = Vec3::new(0.0, -0.17, -1.5);

/// Height of the eyes of the robot above the middle of its body, in metres.
const EYES: Vec3 = Vec3::new(0.0, 0.7, 0.0);

/// Returns the entity numbered `id`.
fn id(id: u32) -> Entity {
    Entity::from_raw_u32(id).expect("an entity")
}

/// Returns the door things the ray `ray` passes through with the door `open` or shut: the
/// doorway, which stays put, and the leaf, slid along the wall when open.
fn door(open: bool, ray: (Vec3, Vec3)) -> Vec<Sighted> {
    let opening = (Vec3::from(OPENING.center), Vec3::from(OPENING.half_extents));
    let slid = Affine3A::from_translation(Vec3::X * SLIDE * f32::from(u8::from(open)));
    let things = [
        (DOORWAY, Affine3A::IDENTITY, opening),
        (LEAF_ID, slid, (Vec3::ZERO, LEAF * 0.5)),
    ];
    let sighted = |(thing, pose, bounds): (u32, Affine3A, (Vec3, Vec3))| {
        let enter = enters(&pose, bounds, ray)?;
        Some(Sighted {
            entity: id(thing),
            enter,
            reach: REACH,
        })
    };
    things.into_iter().filter_map(sighted).collect()
}

/// Returns the first solid `id` the ray meets `at` metres along it.
fn wall(thing: u32, at: f32) -> Option<Wall> {
    Some(Wall {
        entity: id(thing),
        at,
    })
}

/// From the hall, in first and in third person, the doorway is aimed at whether the door is open
/// or shut. The slid leaf alone, as the door was aimed at before, is out of sight from the hall.
#[test]
fn the_door_is_aimed_at_from_the_hall_open_or_shut() {
    let ray = (HALL + EYES, Vec3::Z);
    assert_eq!(nearest(door(true, ray), ray, HALL, None), Some(id(DOORWAY)));
    let shut = wall(BARRIER, 1.5 - LEAF.z * 0.5);
    assert_eq!(
        nearest(door(false, ray), ray, HALL, shut),
        Some(id(DOORWAY))
    );
    let behind = (HALL + EYES + Vec3::new(0.0, 0.1, -3.0), Vec3::Z);
    assert_eq!(
        nearest(door(true, behind), behind, HALL, None),
        Some(id(DOORWAY))
    );
    let leaf_only = door(true, ray)
        .into_iter()
        .filter(|s| s.entity == id(LEAF_ID));
    assert_eq!(nearest(leaf_only, ray, HALL, None), None);
}

/// From the landing the door is aimed at by the doorway or the shut leaf, and by the leaf where it
/// has slid when open.
#[test]
fn the_door_is_aimed_at_from_the_landing_open_or_shut() {
    let landing = Vec3::new(0.0, -0.17, 1.5);
    let ray = (landing + EYES, Vec3::NEG_Z);
    let door_ids = [Some(id(DOORWAY)), Some(id(LEAF_ID))];
    let shut = wall(BARRIER, 1.5 - LEAF.z * 0.5);
    let picked = nearest(door(false, ray), ray, landing, shut);
    assert!(door_ids.contains(&picked), "{picked:?}");
    assert_eq!(
        nearest(door(true, ray), ray, landing, None),
        Some(id(DOORWAY))
    );
    let beside = landing + Vec3::X * SLIDE;
    let at_leaf = (beside + EYES, Vec3::NEG_Z);
    let front = wall(WALL, 1.5 + LEAF.z * 0.5);
    let picked = nearest(door(true, at_leaf), at_leaf, beside, front);
    assert_eq!(picked, Some(id(LEAF_ID)));
}

/// From the hall, the wall beside the doorway hides the open leaf behind it: nothing is aimed at.
#[test]
fn the_door_is_not_aimed_at_through_the_wall() {
    let beside = HALL + Vec3::X * SLIDE;
    let ray = (beside + EYES, Vec3::Z);
    let inner = wall(WALL, 1.5 + OPENING.center.z - OPENING.half_extents.z);
    assert_eq!(nearest(door(true, ray), ray, beside, inner), None);
}
