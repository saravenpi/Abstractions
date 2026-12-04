//! The pose of a remote companion follows the two records around the time it is drawn at,
//! and it rides in the seat its robot hangs from.

use abstractions_net::jitter::View;
use abstractions_net::wire::{self, CompanionBody, RobotBody};
use bevy::ecs::system::RunSystemOnce;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::companion::{Hung, aboard, posed, ride, seated};
use crate::avatar::{Avatar, Mode};
use crate::net::state::Remote;
use crate::net::state::track::Track;
use crate::space::Placed;

/// A record whose pose fields all hold `value`.
fn record(value: f32) -> CompanionBody {
    CompanionBody {
        lift: value,
        yaw: value,
        pitch: value,
        roll: value,
        spread: value,
        wave: value,
        ..CompanionBody::default()
    }
}

/// Halfway between two records, every pose field is halfway between theirs.
#[test]
fn the_pose_blends_between_records() {
    let view = View {
        time: 0.0,
        position: DVec3::ZERO,
        rotation: Quat::IDENTITY,
        older: record(0.2),
        newer: record(0.6),
        blend: 0.5,
    };
    let pose = posed(&view);
    for field in [
        pose.lift,
        pose.yaw,
        pose.pitch,
        pose.roll,
        pose.spread,
        pose.wave,
    ] {
        assert!((field - 0.4).abs() < 1e-6, "{field}");
    }
}

/// Returns the track of a robot that sits, drawn by the puppet `robot`.
fn sitting(robot: Entity) -> Track<RobotBody> {
    let mut track = Track::<RobotBody>::new(wire::Frame::Surface(Default::default()));
    let rank = Mode::ALL.iter().position(|mode| *mode == Mode::Seated);
    track.latest.mode = rank.expect("a seated mode") as u8;
    track.puppet = Some(robot);
    track
}

/// While the robot of a friend hangs from a seat of a hull, its companion hangs from that seat
/// too, beside it at cockpit size, instead of trailing at the place of its records; once the
/// robot stands, the companion is placed from its records again at its own size.
#[test]
fn a_seated_friend_keeps_its_companion_in_the_cockpit() {
    let mut world = World::new();
    let seat = world.spawn(Transform::default()).id();
    let robot = world.spawn((Avatar, Remote, ChildOf(seat))).id();
    let placed = Placed {
        pos: DVec3::new(40.0, 0.0, 0.0),
        rot: DQuat::IDENTITY,
    };
    let bot = world.spawn((placed, Transform::IDENTITY)).id();
    let track = sitting(robot);
    let found = world.run_system_once(move |mut commands: Commands, hung: Hung| {
        let (seated, at) = seated(Some(&track), &hung);
        ride(&mut commands, bot, (None, at), placed);
        (seated, at)
    });
    assert_eq!(found.expect("runs"), (true, Some(seat)));
    assert_eq!(world.get::<ChildOf>(bot).map(ChildOf::parent), Some(seat));
    assert!(world.get::<Placed>(bot).is_none());
    assert_eq!(world.get::<Transform>(bot), Some(&aboard()));
    let stood = world.run_system_once(move |mut commands: Commands| {
        ride(&mut commands, bot, (Some(seat), None), placed);
    });
    stood.expect("runs");
    assert!(world.get::<ChildOf>(bot).is_none());
    assert_eq!(world.get::<Placed>(bot), Some(&placed));
    assert_eq!(
        world.get::<Transform>(bot).map(|at| at.scale),
        Some(Vec3::ONE)
    );
}
