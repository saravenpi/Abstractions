//! Tests that the base is solid where it is drawn: its roofs carry a body, and a body that glides into
//! them from the side is stopped.

use bevy::math::Affine3A;
use bevy::prelude::*;

use super::plan::draw;
use super::spawn::solid;
use super::stage::{BALL, dropped, pushed, stage};
use super::tests::base;
use super::{habitat, station};

/// Height in metres of the top of the canopy of the station above its origin.
const CANOPY: f32 = 2.72;

/// Height in metres of the top of the roof of the habitat above its floor.
const ROOF: f32 = habitat::SIZE.y + habitat::THICK.3;

/// Returns a physics stage that holds the solid boxes of the base of the world of `seed`, in the frame
/// of the base, with the poses of its habitat and of its station.
fn raised(seed: u64) -> (App, Affine3A, Affine3A) {
    let (base, globe) = base(seed);
    let lot = base.lot(&globe);
    let app = stage(solid(&draw(&lot).blocks));
    (app, habitat::pose(&lot), station::pose(&lot))
}

/// A body dropped on the roof of the habitat comes to rest on it: it does not fall into the rooms.
#[test]
fn bodies_rest_on_the_habitat_roof() {
    for seed in [1, 7, 42] {
        let (mut app, habitat, _) = raised(seed);
        let roof = habitat.transform_point3(Vec3::new(0.6, ROOF, 0.2));
        let (at, speed) = dropped(&mut app, roof + Vec3::Y * 2.0);
        let off = at - roof - Vec3::Y * BALL;
        assert!(
            off.length() < 0.05 && speed < 0.05,
            "seed {seed}: the ball is {off} from the roof at {speed} m/s"
        );
    }
}

/// A body dropped on the canopy of the station comes to rest on it.
#[test]
fn bodies_rest_on_the_station_canopy() {
    for seed in [1, 7, 42] {
        let (mut app, _, station) = raised(seed);
        let roof = station.transform_point3(Vec3::new(0.5, CANOPY, 0.3));
        let (at, speed) = dropped(&mut app, roof + Vec3::Y * 2.0);
        let off = at - roof - Vec3::Y * BALL;
        assert!(
            off.length() < 0.05 && speed < 0.05,
            "seed {seed}: the ball is {off} from the canopy at {speed} m/s"
        );
    }
}

/// A body that glides level into the base at wingsuit speed is stopped: by the edge of the canopy of the
/// station between its posts, and by the west wall of the habitat, clear of its window and of the mast.
#[test]
fn glides_into_the_roofs_are_stopped() {
    for seed in [1, 7, 42] {
        let (mut app, habitat, station) = raised(seed);
        let cases = [
            ("canopy", station, Vec2::new(CANOPY - 0.08, 0.0), 3.1),
            ("habitat", habitat, Vec2::new(ROOF - 0.65, -3.0), 7.0),
        ];
        for (what, pose, at, edge) in cases {
            let from = pose.transform_point3(Vec3::new(-edge - 6.0, at.x, at.y));
            let along = pose.transform_vector3(Vec3::X);
            let end = pushed(&mut app, from, along * 22.0, (60, 60.0));
            let reached = pose.inverse().transform_point3(end).x;
            assert!(
                reached < -edge,
                "seed {seed}: the glide into the {what} reached x = {reached}"
            );
        }
    }
}
