//! Tests of where a robot wakes: on the round pad of the repair station inside the habitat on every
//! seed, its feet on the floor and its body clear of everything solid, and a second robot beside the
//! first, never inside it.

use bevy::math::{Affine3A, DVec3};
use bevy::prelude::*;

use super::Base;
use super::block::Block;
use super::habitat::{self, BERTHS, CIRCLE, CRADLE};
use super::plan::draw;
use super::tests::base;
use crate::player::{BODY_LENGTH, BODY_RADIUS};

/// Returns the distance in metres from the point `p` to the box `block`: zero inside it.
fn distance(block: &Block, p: Vec3) -> f32 {
    let local = block.rot.inverse() * (p - block.at);
    (local.abs() - block.size * 0.5).max(Vec3::ZERO).length()
}

/// Returns true when the body of a robot whose feet stand on the point `at` of the floor of the habitat
/// touches none of the solid boxes `blocks`, given in the frame of the habitat. Boxes that lie in the
/// floor, as the floor itself and the pad do, carry the feet and are left out.
fn clear(blocks: &[Block], at: Vec2) -> bool {
    let low = BODY_RADIUS + 0.02;
    let spine = (0..=8).map(|k| low + BODY_LENGTH * k as f32 / 8.0);
    let points: Vec<Vec3> = spine.map(|y| Vec3::new(at.x, y, at.y)).collect();
    let standing = |block: &&Block| block.corners().iter().any(|c| c.y > 0.03);
    let touches = |block: &Block| points.iter().any(|p| distance(block, *p) < BODY_RADIUS);
    !blocks.iter().filter(standing).any(touches)
}

/// Returns the solid boxes of the base of `base` on `globe`, moved into the frame of its habitat, with
/// the pose of the habitat.
fn local_blocks(
    base: &Base,
    globe: &std::sync::Arc<crate::world::Globe>,
) -> (Vec<Block>, Affine3A) {
    let lot = base.lot(globe);
    let pose = habitat::pose(&lot);
    let back = pose.inverse();
    let blocks = draw(&lot).blocks.iter().map(|b| b.moved(back)).collect();
    (blocks, pose)
}

/// On seeds 0 to 50 a new game wakes on the middle of the round pad of the repair station: indoors, in
/// the cradle, the feet on the floor of the habitat, and every berth clear of every solid box.
#[test]
fn every_seed_wakes_on_the_pad_inside() {
    for seed in 0..=50 {
        let (base, globe) = base(seed);
        let (blocks, pose) = local_blocks(&base, &globe);
        let (feet, _) = base.berth(&[]);
        let floor = base
            .lot(&globe)
            .planet(pose.transform_point3(Vec3::new(CRADLE.x, 0.0, CRADLE.y)));
        assert!(
            feet.distance(floor) < 1e-3,
            "seed {seed}: feet {} m off the floor",
            feet.distance(floor)
        );
        let middle = feet + base.up * f64::from(BODY_RADIUS + BODY_LENGTH * 0.5);
        assert!(
            base.indoors(middle) && base.at_repair(middle),
            "seed {seed}: not in the cradle"
        );
        let carried = blocks
            .iter()
            .any(|b| distance(b, Vec3::new(CRADLE.x, -0.01, CRADLE.y)) < 1e-3);
        assert!(carried, "seed {seed}: no floor under the pad");
        for (at, _) in BERTHS {
            assert!(
                clear(&blocks, at),
                "seed {seed}: the berth at {at} is blocked"
            );
        }
    }
}

/// The pad is round and the berth in its middle: the hazard ring is wider than the dark top, and every
/// berth but the one by the door lies within the reach of the station or a step from the ring.
#[test]
fn the_berths_are_on_and_around_the_pad() {
    assert!(CIRCLE.1 > CIRCLE.0 && CIRCLE.2 < 0.05);
    assert_eq!(BERTHS[0].0, CRADLE);
    for (at, _) in &BERTHS[1..4] {
        let off = at.distance(CRADLE);
        assert!(
            (CIRCLE.0..CIRCLE.1 + 0.5).contains(&off),
            "berth {at} is {off} m off"
        );
    }
}

/// Returns the horizontal distance in metres between two planet positions near `base`.
fn apart(base: &Base, a: DVec3, b: DVec3) -> f64 {
    let d = a - b;
    (d - base.up * d.dot(base.up)).length()
}

/// Two robots that wake one after the other stand apart, the second beside the first and not in it,
/// and so on for every berth; once all are taken the next wakes on the pad. Each looks level.
#[test]
fn robots_that_wake_together_never_overlap() {
    let (base, _) = base(1);
    let mut taken: Vec<DVec3> = Vec::new();
    for _ in BERTHS {
        let (feet, look) = base.berth(&taken);
        assert!(look.dot(base.up).abs() < 1e-9);
        let near = taken
            .iter()
            .map(|o| apart(&base, *o, feet))
            .fold(f64::MAX, f64::min);
        assert!(
            near > f64::from(BODY_RADIUS) * 2.0 + 0.1,
            "a robot woke {near} m from another"
        );
        taken.push(feet + base.up);
    }
    let (last, _) = base.berth(&taken);
    assert!(apart(&base, last, base.berth(&[]).0) < 1e-9);
}
