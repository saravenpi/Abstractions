//! Tandem tests: the passenger seat behind the pilot seat has room for a body under the glass,
//! and its eyes look out over the pilot seat.

use bevy::prelude::*;

use super::fittings::{accents, furniture, plates};
use super::shell::MOUTH;
use super::tests_cabin::outlines;
use super::tests_fit::{corners, crosses, inside};
use crate::ship::SEAT;
use crate::ship::cockpit::{BACK, TANDEM};

/// Half width of the head and of the shoulders of a seated body, in metres, and how far over
/// its eyes the top of its head is: the box the seated pose stays in, see `avatar::seated`.
const BODY: (f32, f32, f32) = (0.15, 0.345, 0.18);

/// The head and the shoulders of a body in the passenger seat are under the glass: the corners
/// of the box around the head, up to its top, and the ends of the shoulders, 0.2 m under the
/// eyes, are inside the outline of the canopy or of the hull.
#[test]
fn the_passenger_has_room_under_the_glass() {
    let (all, eye) = (outlines(), SEAT.as_vec3() + TANDEM);
    let back = BACK + TANDEM.z;
    assert!(back < MOUTH.1, "the backrest is behind the tub");
    let mut body = Vec::new();
    for (side, ahead) in [(-1.0, 0.3), (-1.0, 0.0), (1.0, 0.3), (1.0, 0.0)] {
        body.push(Vec3::new(side * BODY.0, eye.y + BODY.2, back - ahead));
        body.push(Vec3::new(side * BODY.0, eye.y, back - ahead));
        body.push(Vec3::new(side * BODY.1, eye.y - 0.2, back - ahead));
    }
    for point in body {
        let held = all.iter().any(|outline| inside(outline, point));
        assert!(held, "the passenger sticks out at {point}");
    }
}

/// From the eyes of the passenger nothing of the cabin is in the way level ahead, over the
/// headrest of the pilot seat, nor level to either side.
#[test]
fn the_passenger_sees_out_over_the_pilot_seat() {
    let eye = SEAT.as_vec3() + TANDEM;
    let cabin: Vec<Vec3> = [furniture(), plates(), accents()]
        .into_iter()
        .flat_map(corners)
        .collect();
    for dir in [Vec3::NEG_Z, Vec3::X, Vec3::NEG_X] {
        let hidden = cabin.chunks(3).any(|tri| crosses(tri, eye, dir));
        assert!(!hidden, "the cabin hides the view along {dir}");
    }
}
