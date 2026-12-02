//! Tests of one group of small life: the same key gives the same group, members scatter from a
//! robot that comes close, walkers stay on the ground, and no group holds more than its members.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::{Pull, Swarm};
use crate::effects::bugs::habit::Habit;
use crate::effects::bugs::tune::MEMBERS;

/// Returns group `key` of `habit` at a flat home.
fn group(key: u64, habit: Habit) -> Swarm {
    Swarm::start(
        key,
        habit,
        (DVec3::ZERO, Vec2::ZERO),
        ([0.5; 3], 1.0),
        100.0,
    )
}

/// Steps `swarm` for `seconds` at 60 frames a second with the robot at `robot`, and returns the mean
/// distance of its members from `from`.
fn run(swarm: &mut Swarm, robot: Option<Vec3>, seconds: f32, from: Vec3) -> f32 {
    let frames = (seconds * 60.0) as u32;
    for frame in 0..frames {
        let time = 100.0 + frame as f32 / 60.0;
        swarm.step(&Pull {
            centre: swarm.centre(time),
            wind: Vec3::ZERO,
            robot,
            goal: None,
            time,
            dt: 1.0 / 60.0,
        });
    }
    let n = swarm.count;
    swarm.at[..n]
        .iter()
        .map(|at| at.distance(from))
        .sum::<f32>()
        / n as f32
}

/// The same key at the same time gives the same group, member for member.
#[test]
fn the_same_key_gives_the_same_group() {
    let (a, b) = (group(9, Habit::Cloud), group(9, Habit::Cloud));
    assert_eq!(
        (a.count, a.lift, a.at, a.centre(5.0)),
        (b.count, b.lift, b.at, b.centre(5.0))
    );
    assert_ne!(a.at, group(10, Habit::Cloud).at);
}

/// A robot standing in the middle of a swarm scatters it: its members end farther than a metre
/// beyond where the same swarm hangs with no robot about.
#[test]
fn bugs_scatter_from_a_close_robot() {
    let mut calm = group(21, Habit::Cloud);
    let centre = calm.centre(100.0);
    let still = run(&mut calm, None, 2.0, centre);
    let mut fled = group(21, Habit::Cloud);
    let away = run(&mut fled, Some(centre), 2.0, centre);
    assert!(
        away > still + 1.0,
        "{away} m with a robot, {still} m without"
    );
}

/// Walkers stay on the slope of their ground however they move.
#[test]
fn walkers_stay_on_the_ground() {
    let slope = Vec2::new(0.1, -0.2);
    let mut crawl = Swarm::start(5, Habit::Crawl, (DVec3::ZERO, slope), ([0.2; 3], 1.0), 0.0);
    run(&mut crawl, Some(Vec3::new(0.5, 0.0, 0.5)), 1.0, Vec3::ZERO);
    for at in &crawl.at[..crawl.count] {
        assert!(
            (at.y - (slope.x * at.x + slope.y * at.z)).abs() < 1e-4,
            "{at}"
        );
    }
}

/// No habit draws more members than a group has room for.
#[test]
fn no_group_holds_more_than_its_members() {
    for habit in Habit::ALL {
        assert!(usize::from(habit.shape().members.1) <= MEMBERS, "{habit:?}");
        for key in 1..50 {
            let swarm = group(key, habit);
            assert!(swarm.count <= MEMBERS && swarm.count >= usize::from(habit.shape().members.0));
        }
    }
}
