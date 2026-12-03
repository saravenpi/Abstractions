//! Tests of the ground the moves need: a run stops short of a ledge and at a pillar, a leap refuses a
//! landing over its arc or an arc into a low roof, a spin refuses a trunk within its tail, and the
//! roof of a tilted chamber follows its floor.

use bevy::math::{Vec2, Vec3};

use super::area::walled;
use super::fight::moves::Move;
use super::fight::moves::fits::{leap, run};
use super::rig::{G, chamber, drawn, flat, on, open};
use super::span::Drawn;
use crate::fauna::cave::CaveBound;

/// A 2 m hunter refuses a charge and a rush at a robot past a 3 m drop 6 m ahead, and its run stops a
/// body length short of the edge; a robot 3 m ahead on the near side is run at.
#[test]
fn a_run_stops_a_body_length_short_of_a_ledge() {
    let (body, rest) = drawn("quadruped");
    let drawn = Drawn {
        body: &body,
        rest: &rest,
    };
    let cliff = |p: Vec2| if p.x > 6.0 { -3.0 } else { 0.0 };
    let ground = on(&cliff, &open, None);
    let metres = run(&ground, (Vec2::ZERO, Vec2::X), (10.0, body.length));
    assert!(
        metres <= 6.0 - body.length + 1e-4,
        "ran {metres} m toward the edge"
    );
    for mv in [Move::Charge, Move::Rush] {
        let (far, near) = (
            (Vec3::ZERO, Vec2::new(10.0, 0.0)),
            (Vec3::ZERO, Vec2::new(3.0, 0.0)),
        );
        assert!(!mv.room(&ground, &drawn, far, G), "{mv:?} off a cliff");
        assert!(mv.room(&ground, &drawn, near, G), "{mv:?} on the near side");
    }
}

/// A pillar its whiskers felt 2.5 m ahead ends the run there.
#[test]
fn a_run_stops_at_a_pillar() {
    let pillar = |way: Vec2| if way.x > 0.9 { 2.5 } else { f32::INFINITY };
    let metres = run(
        &on(&flat, &pillar, None),
        (Vec2::ZERO, Vec2::X),
        (10.0, 2.0),
    );
    assert!((metres - 2.5).abs() < 1e-4, "ran {metres} m");
}

/// A 2 m hunter leaps 3 m over flat ground, not onto a platform 1.5 m up, higher than its arc, and
/// not under a roof 2 m up, which its arc and its back would strike, though a 4 m roof lets it.
#[test]
fn a_leap_refuses_a_high_landing_and_a_low_roof() {
    let (body, rest) = drawn("quadruped");
    let drawn = Drawn {
        body: &body,
        rest: &rest,
    };
    let (from, to) = (Vec3::ZERO, Vec2::new(3.0, 0.0));
    assert!(
        leap(&on(&flat, &open, None), (from, to), (&drawn, G)),
        "over flat ground"
    );
    let platform = |p: Vec2| if p.x > 2.0 { 1.5 } else { 0.0 };
    assert!(
        !leap(&on(&platform, &open, None), (from, to), (&drawn, G)),
        "onto the platform"
    );
    let (low, tall) = (chamber(2.0), chamber(4.0));
    let (under, room) = (on(&flat, &open, Some(&low)), on(&flat, &open, Some(&tall)));
    assert!(!leap(&under, (from, to), (&drawn, G)), "under a low roof");
    assert!(!Move::Leap.room(&under, &drawn, (from, to), G));
    assert!(
        Move::Leap.room(&room, &drawn, (from, to), G),
        "under a high roof"
    );
}

/// A grazer with a long tail refuses a spin with a trunk 1 m off, and spins in the open.
#[test]
fn a_spin_refuses_a_trunk_within_its_tail() {
    let (body, rest) = drawn("tailed");
    let drawn = Drawn {
        body: &body,
        rest: &rest,
    };
    let trunk = |way: Vec2| if way.x > 0.9 { 1.0 } else { f32::INFINITY };
    let gap = (Vec3::ZERO, Vec2::new(0.0, 2.0));
    assert!(drawn.tail() > 1.0, "the tail reaches past the trunk");
    assert!(
        !Move::Spin.room(&on(&flat, &trunk, None), &drawn, gap, G),
        "by the trunk"
    );
    assert!(
        Move::Spin.room(&on(&flat, &open, None), &drawn, gap, G),
        "in the open"
    );
}

/// Returns a chamber `height` metres high whose floor rises 0.3 m per metre along x.
fn tilted(height: f32) -> CaveBound {
    CaveBound {
        tilt: Vec2::new(0.3, 0.0),
        ..chamber(height)
    }
}

/// In a chamber whose floor rises 0.3 m per metre along x, the roof stays its height over the floor
/// everywhere, and a robot under it is inside and one over it is not.
#[test]
fn a_tilted_chamber_keeps_its_headroom() {
    let cave = tilted(3.0);
    for x in [-5.0, 0.0, 5.0] {
        let at = Vec2::new(x, 0.0);
        assert!((cave.roof(at) - cave.floor(at) - 3.0).abs() < 1e-5);
    }
    let (under, over) = (Vec3::new(5.0, 4.4, 0.0), Vec3::new(5.0, 4.6, 0.0));
    assert!(!walled(Some(&cave), under), "under the roof");
    assert!(walled(Some(&cave), over), "over the roof");
}

/// In a tilted chamber a horned grazer does not slam under a roof lower than its back and its rise,
/// and slams under a high one.
#[test]
fn a_slam_needs_the_headroom_of_its_rise() {
    let (body, rest) = drawn("horned");
    let drawn = Drawn {
        body: &body,
        rest: &rest,
    };
    let (low, high) = (tilted(1.5), tilted(6.0));
    let floor = |p: Vec2| low.floor(p);
    let gap = (Vec3::ZERO, Vec2::new(0.0, -2.0));
    let (under, room) = (
        on(&floor, &open, Some(&low)),
        on(&floor, &open, Some(&high)),
    );
    assert!(!Move::Slam.room(&under, &drawn, gap, G), "under a low roof");
    assert!(Move::Slam.room(&room, &drawn, gap, G), "under a high roof");
}
