//! The pitch keys: the forward key pushes the nose down as far as the back key pulls it up.

use bevy::prelude::*;

use super::pilot::{keys, powered};
use super::{Flight, flying, gliding};
use crate::gear::{GearInput, Mode};

/// Fewest radians a pitch key held for a second turns the flight frame, either way.
const TURNED: f32 = 0.15;

/// Largest share by which the two pitch keys may differ over a second.
const APART: f32 = 0.05;

/// Returns a body in `mode` in level flight at `speed` metres per second, held level by a view
/// that steers along `view` for half a second so the trim carries the weight.
fn level(mode: Mode, speed: f32, view: &GearInput) -> Flight {
    let mut flight = Flight::new(mode, Vec3::new(0.0, 0.0, -speed));
    flight.run(view, 0.5);
    flight
}

/// Returns how far `input` held for a second turns the pitch of `flight`, in radians.
fn pitched(mut flight: Flight, input: &GearInput) -> f32 {
    let from = flight.state.pitch;
    flight.run(input, 1.0);
    flight.state.pitch - from
}

/// From level flight, a fast glide and powered flight alike, the back key held for a second and
/// the forward key held for a second turn the nose opposite ways by the same angle within 5
/// percent, and by [`TURNED`] and more.
#[test]
fn forward_and_back_pitch_by_the_same_angle() {
    let flights = [
        (level(Mode::Glide, 45.0, &gliding(0.0)), keys(1.0, 0.0)),
        (level(Mode::Fly, 70.0, &flying(0.0)), powered(1.0, 0.0)),
    ];
    for (flight, back) in flights {
        let mode = flight.state.mode;
        let forward = GearInput {
            pitch: -1.0,
            ..back
        };
        let (up, down) = (pitched(flight, &back), pitched(flight, &forward));
        assert!(up > TURNED, "{mode:?}: the back key turned {up}");
        assert!(down < -TURNED, "{mode:?}: the forward key turned {down}");
        assert!(
            (up + down).abs() < APART * up.max(-down),
            "{mode:?}: up {up} against down {down}"
        );
    }
}

/// At the glide speed the forward key held for a second steepens the path by 25 degrees and
/// more, where the weight alone curved it by about 15.
#[test]
fn the_forward_key_pushes_the_path_down() {
    let mut flight = level(Mode::Glide, 30.0, &gliding(0.0));
    let path = |flight: &Flight| {
        let v = flight.state.velocity;
        v.y.atan2(v.with_y(0.0).length())
    };
    let from = path(&flight);
    flight.run(&keys(-1.0, 0.0), 1.0);
    let bent = (path(&flight) - from).to_degrees();
    assert!(bent < -25.0, "bent {bent} degrees");
}
