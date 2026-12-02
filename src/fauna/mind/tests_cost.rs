//! Tests of what the mind costs by distance: an animal far from every robot reads far fewer heights of
//! the ground than one near, each within the budget of its tier, and the way of an animal that changes
//! tier does not jump.

use bevy::math::{Vec2, Vec3};

use super::level::Tier;
use super::rig::{DT, Lab};
use super::ring::SLOTS;
use super::tune::{MID, TURN};
use crate::fauna::tune::NEAR;

/// Seconds each animal of the cost test walks.
const SECONDS: f32 = 10.0;

/// Returns the heights of the ground an animal reads for its mind over [`SECONDS`] of a straight walk
/// on flat ground, with the nearest robot `metres` to its side all the way.
fn probes(metres: f32) -> u32 {
    let mut lab = Lab::new(4, Vec2::ZERO);
    let aim = Lab::aim(Vec2::new(4000.0, 0.0));
    for _ in 0..(SECONDS / DT) as usize {
        lab.robot = lab.beast.motion.root.at + Vec3::Z * metres;
        lab.step(&aim, &|_| 0.0);
    }
    lab.beast.wits.mind.probes
}

/// The tiers think less with distance: ten thoughts a second on three probes a way near a robot, four
/// on two at mid distance, two on one far away, and whiskers only up to mid distance.
#[test]
fn tiers_think_less_with_distance() {
    let (near, mid, far) = (
        Tier::at(5.0, 1.0),
        Tier::at(NEAR + 20.0, 1.0),
        Tier::at(MID + 20.0, 1.0),
    );
    assert!(near.every < mid.every && mid.every < far.every);
    assert!(near.rings > mid.rings && mid.rings > far.rings);
    assert!(near.whisk < mid.whisk && !far.whisk.is_finite());
    let budget = |t: Tier| t.budget(SLOTS);
    assert!(
        budget(near) <= 380.0,
        "{} heights a second near",
        budget(near)
    );
    assert!(budget(far) <= 30.0, "{} heights a second far", budget(far));
}

/// An animal walking far from every robot reads at most the budget of the far tier, with a tenth to
/// spare for the thoughts a turn of its wish brings forward, and less than a fifth of what the same
/// walk costs near a robot, which itself keeps to the budget of the near tier.
#[test]
fn a_far_animal_costs_less_than_a_near_one() {
    let (near, far) = (probes(5.0), probes(MID + 60.0));
    let budget = |metres: f32| Tier::at(metres, 0.0).budget(SLOTS) * SECONDS * 1.1 + 40.0;
    println!("mind: {near} heights near, {far} far, over {SECONDS} s");
    assert!(far as f32 <= budget(MID + 60.0), "{far} heights far");
    assert!(near as f32 <= budget(5.0), "{near} heights near");
    assert!(far * 5 < near, "far {far} against near {near}");
}

/// An animal whose robot goes from near to far in one frame keeps its way: its velocity turns by no
/// more than its turn rate allows on the frame it changes tier, so nothing pops.
#[test]
fn a_change_of_tier_does_not_turn_the_animal() {
    let mut lab = Lab::new(6, Vec2::ZERO);
    let aim = Lab::aim(Vec2::new(4000.0, 300.0));
    let mut last = Vec2::X;
    for frame in 0..300 {
        let metres = if frame < 150 { 5.0 } else { MID + 60.0 };
        lab.robot = lab.beast.motion.root.at + Vec3::Z * metres;
        lab.step(&aim, &|_| 0.0);
        let way = lab.beast.wits.mind.heading;
        let most = TURN * lab.beast.motion.tune.f * DT + 1e-3;
        if frame > 0 {
            let turned = way.perp_dot(last).atan2(way.dot(last)).abs();
            assert!(
                turned <= most.max(0.8 * DT),
                "frame {frame}: turned {turned} rad"
            );
        }
        last = way;
    }
}
