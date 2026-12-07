//! Tests of the area hit shapes: the disc of ground a slam or a pounce shakes, read against the real
//! ground under the robot, and the blast of a roar all round, stopped by a pillar or the wall of a cave.

use bevy::math::{Vec2, Vec3};

use super::area::Disc;
use super::boss_roar::stuns;
use super::rig::{chamber, flat, on, open, robot};
use crate::fauna::cave::CaveBound;
use crate::player::{BODY_LENGTH, BODY_RADIUS};

/// A disc of ground 1 m wide at the origin.
const DISC: Disc = Disc {
    centre: Vec3::ZERO,
    radius: 1.0,
};

/// A robot standing beside the torso, its soles inside the disc, is struck; one 4 m off is not.
#[test]
fn a_slam_strikes_a_robot_beside_the_torso() {
    let ground = on(&flat, &open, None);
    let from = Vec2::new(0.0, 0.5);
    assert!(ground.shakes(&DISC, from, &robot(1.2, 0.0, 0.0)));
    assert!(!ground.shakes(&DISC, from, &robot(4.0, 0.0, 0.0)));
}

/// A robot on a ledge 0.8 m over the disc stands within it in plan, but the shake does not climb the
/// ledge; a robot that jumped 0.8 m over flat ground is passed under too.
#[test]
fn a_slam_misses_a_robot_on_a_ledge_or_in_the_air() {
    let ledge = |p: Vec2| if p.x > 1.0 { 0.8 } else { 0.0 };
    let high = on(&ledge, &open, None);
    let from = Vec2::new(0.0, 0.5);
    assert!(
        !high.shakes(&DISC, from, &robot(1.2, 0.8, 0.0)),
        "the ledge stops the shake"
    );
    let low = on(&flat, &open, None);
    assert!(
        !low.shakes(&DISC, from, &robot(1.2, 0.8, 0.0)),
        "a jump clears it"
    );
}

/// A pillar its whiskers felt 0.5 m along +x shelters a robot behind it; the way along -x is clear.
#[test]
fn a_slam_misses_a_robot_behind_a_pillar() {
    let pillar = |way: Vec2| if way.x > 0.9 { 0.5 } else { f32::INFINITY };
    let ground = on(&flat, &pillar, None);
    assert!(!ground.shakes(&DISC, Vec2::ZERO, &robot(1.2, 0.0, 0.0)));
    assert!(ground.shakes(&DISC, Vec2::ZERO, &robot(-1.2, 0.0, 0.0)));
}

/// On a 25° slope falling along +x, a robot standing downslope on the ground is struck, and one held
/// at the height of the feet of the animal, which a flat plane would take for the ground, is not.
#[test]
fn a_slam_on_a_slope_reads_the_ground_under_the_robot() {
    let fall = 25f32.to_radians().tan();
    let slope = move |p: Vec2| -fall * p.x;
    let ground = on(&slope, &open, None);
    let from = Vec2::new(-0.5, 0.0);
    assert!(
        ground.shakes(&DISC, from, &robot(1.3, -fall * 1.3, 0.0)),
        "downslope on the ground"
    );
    assert!(
        !ground.shakes(&DISC, from, &robot(1.3, 0.0, 0.0)),
        "at the height of the feet"
    );
}

/// A roar of a 6 m body along -z staggers a robot 5 m past its mouth and one 6.5 m behind it, all
/// round, but none past its 9 m reach; in a cave of 5 m radius a robot 8 m ahead stands past the wall
/// and is not reached, though in the open it would be.
#[test]
fn a_roar_reaches_all_round_and_not_through_a_cave_wall() {
    let cave = CaveBound {
        radius: 5.0,
        ..chamber(4.0)
    };
    let outside = on(&flat, &open, None);
    let inside = on(&flat, &open, Some(&cave));
    let mouth = (Vec3::new(0.0, 1.5, -2.5), Vec2::new(0.0, -1.0));
    let middle = |z: f32| Vec3::new(0.0, 0.5 * BODY_LENGTH + BODY_RADIUS, z);
    let body = (Vec2::ZERO, 6.0);
    assert!(stuns(&outside, mouth, body, middle(-7.5)), "in the open");
    assert!(stuns(&outside, mouth, body, middle(4.0)), "behind it");
    assert!(!stuns(&outside, mouth, body, middle(8.0)), "past its reach");
    assert!(
        stuns(&inside, mouth, body, middle(-6.0)),
        "within the chamber"
    );
    assert!(!stuns(&inside, mouth, body, middle(-8.0)), "past the wall");
    assert!(
        stuns(&outside, mouth, body, middle(-8.0)),
        "the same place in the open"
    );
}
