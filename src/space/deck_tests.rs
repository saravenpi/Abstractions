//! The motion a deck reads from its poses: the velocity of a point of a hull that moves
//! straight and of one that turns, its acceleration, and a change of frame that moves nothing.

use bevy::math::{DQuat, DVec3};

use super::{Deck, Frame, Placed};
use crate::universe::Universe;

/// Seconds of one frame of the tests.
const DT: f64 = 1.0 / 60.0;

/// Returns the surface frame of the home planet.
fn surface() -> Frame {
    Frame::Surface(Universe::new(4).home())
}

/// Returns a deck that was given the pose `pose(time)` of a hull on each of `frames` frames
/// after the first one.
fn seen(pose: &dyn Fn(f64) -> Placed, frames: usize) -> Deck {
    let mut deck = Deck::default();
    for frame in 0..=frames {
        deck.advance(surface(), pose(frame as f64 * DT), DT);
    }
    deck
}

/// Every point of a hull that moves straight has the velocity of the hull, and none of it
/// accelerates.
#[test]
fn a_translating_hull_carries_every_point_alike() {
    let speed = DVec3::new(30.0, 0.0, -4.0);
    let pose = |time: f64| Placed {
        pos: DVec3::Y * 3000.0 + speed * time,
        rot: DQuat::from_rotation_y(0.3),
    };
    let deck = seen(&pose, 30);
    for arm in [DVec3::ZERO, DVec3::X * 4.0, DVec3::new(-2.0, 1.0, 5.0)] {
        assert!((deck.velocity_at(arm) - speed).length() < 1e-6, "{arm}");
        assert!(deck.acceleration_at(arm).length() < 1e-6, "{arm}");
    }
}

/// A point of a hull that turns on the spot moves at the turn rate cross its arm, and is pulled
/// toward the axis by the rate squared times its distance from it.
#[test]
fn a_turning_hull_carries_a_point_round_its_axis() {
    let rate = 0.5;
    let pose = |time: f64| Placed {
        pos: DVec3::Y * 3000.0,
        rot: DQuat::from_rotation_y(rate * time),
    };
    let deck = seen(&pose, 120);
    let arm = DVec3::X * 4.0;
    let carried = deck.velocity_at(arm);
    let around = DVec3::NEG_Z * rate * 4.0;
    assert!((carried - around).length() < 1e-6, "{carried}");
    assert!(deck.velocity_at(DVec3::ZERO).length() < 1e-9);
    let pull = deck.acceleration_at(arm);
    let inward = DVec3::NEG_X * rate * rate * 4.0;
    assert!((pull - inward).length() < 1e-3, "{pull}");
}

/// A hull that gains 4 m/s each second reads that acceleration once the smoothing has settled.
#[test]
fn a_hull_that_speeds_up_reads_its_acceleration() {
    let pose = |time: f64| Placed {
        pos: DVec3::X * 2.0 * time * time,
        rot: DQuat::IDENTITY,
    };
    let deck = seen(&pose, 180);
    let gain = DVec3::X * 4.0;
    assert!((deck.accel - gain).length() < 0.05, "{}", deck.accel);
}

/// A hull that appears at speed did not speed up, and a hull whose pose is given in another
/// frame did not move.
#[test]
fn a_first_motion_and_a_new_frame_are_no_acceleration() {
    let pose = |time: f64| Placed {
        pos: DVec3::X * 50.0 * time,
        rot: DQuat::IDENTITY,
    };
    let mut deck = seen(&pose, 1);
    assert!((deck.linear - DVec3::X * 50.0).length() < 1e-6);
    assert_eq!(deck.accel, DVec3::ZERO);
    let star = Frame::System(Universe::new(4).home().star);
    let far = Placed {
        pos: DVec3::splat(1.0e9),
        rot: DQuat::IDENTITY,
    };
    deck.advance(star, far, DT);
    assert_eq!(deck.velocity_at(DVec3::X), DVec3::ZERO);
    assert_eq!(deck.accel, DVec3::ZERO);
}
