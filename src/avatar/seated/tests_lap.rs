//! Tests of the passenger in the seat: its hands rest on its thighs, away from the controls,
//! and its body stays in the room a seat gives.

use bevy::prelude::*;

use super::sit::{posed, riding};
use super::tests::{bounds, in_hull, palm};
use super::{lap, seated};
use crate::avatar::pose::{Limb, Pose};
use crate::avatar::rig::Seg;
use crate::ship::cockpit::{BACK, FLOOR, Levers, PAN};

/// The palms of a passenger are where the lap is, within the reach of the arms, over the pan of
/// the seat and behind the grips of the stick and the lever, and the body stays in the box the
/// body of a pilot stays in, so it fits the passenger seat as the pilot fits the pilot seat.
#[test]
fn the_passenger_rests_its_hands_on_its_thighs() {
    let (grips, pose) = (lap(), seated(lap()));
    for (side, grip) in grips.into_iter().enumerate() {
        let off = palm(&pose, side).distance(grip);
        assert!(off < 0.015, "the palm {side} is {off} m off the lap");
    }
    let hands = bounds(&in_hull(&pose, &[Seg::HandL, Seg::HandR]));
    assert!(hands.0.y > PAN && hands.1.y < 0.4, "hands at {hands:?}");
    let reach = Levers::default().grips().map(|grip| grip.z);
    assert!(hands.0.z > reach[0].max(reach[1]) + 0.02, "{hands:?}");
    let (low, high) = bounds(&in_hull(&pose, &Seg::ALL));
    assert!(low.x > -0.36 && high.x < 0.36, "{low} {high}");
    assert!(low.y > FLOOR - 0.002 && high.y < 1.08, "{low} {high}");
    assert!(low.z > -1.95 && high.z < BACK + 0.002, "{low} {high}");
}

/// A passenger gives the controls nothing and takes nothing from them: whatever the stick and
/// the lever of the ship do, the pose of the passenger is the same, while the arms of a pilot
/// follow them.
#[test]
fn the_passenger_does_not_follow_the_controls() {
    let pushed = Levers {
        stick: Vec3::new(1.0, 0.0, -1.0),
        throttle: 1.0,
        ..default()
    };
    let rest = Pose::default();
    let passenger = riding(&rest, Vec2::ZERO, 1.0);
    assert_eq!(passenger, seated(lap()));
    let pilot = |levers: &Levers| posed(&rest, levers, Vec2::ZERO, 1.0);
    let (idle, held) = (pilot(&Levers::default()), pilot(&pushed));
    assert!((idle.limb(Limb::Shoulder, 1) - held.limb(Limb::Shoulder, 1)).abs() > 0.01);
    assert!(passenger.limb(Limb::Shoulder, 1) != held.limb(Limb::Shoulder, 1));
}
