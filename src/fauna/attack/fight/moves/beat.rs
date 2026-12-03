//! The spans of the moves that physics sets, from the length of the body and the gravity: a slam and
//! a rear wind up at least as long as their body takes to rise and strike as it falls back, a spin
//! turns as fast as its hips can swing its tail, a leap flies its ballistic arc, and a rush or a dive
//! runs its way at the speed of its Froude number. The same scaling as the gaits.

use std::f32::consts::PI;

use super::Move;
use super::tune::{
    DIVE_FROUDE, DIVE_RUN, LEAP_ANGLE, LEAP_FROUDE, REAR_GAP, REAR_RISE, RUSH_FROUDE, RUSH_RUN,
    SLAM_RISE, SPIN_PULL,
};

/// Returns the seconds a body takes to fall `rise` metres from rest under `gravity`, `sqrt(2 h / g)`:
/// also the least time its legs take to raise it there.
pub fn fall(rise: f32, gravity: f32) -> f32 {
    (2.0 * rise.max(0.0) / gravity.max(1e-3)).sqrt()
}

/// Returns the speed in metres per second of Froude number `number` for a body `length` metres long
/// under `gravity`: `sqrt(number × g × L)`.
pub fn froude(number: f32, (length, gravity): (f32, f32)) -> f32 {
    (number * gravity.max(1e-3) * length.max(0.0)).sqrt()
}

/// Returns the seconds between the two forefeet of a rear of a body `length` metres long under
/// `gravity`: [`REAR_GAP`] of its pendulum time, within 0.2 to 0.35 s.
pub fn rear_gap(length: f32, gravity: f32) -> f32 {
    let pendulum = (length.max(0.0) / gravity.max(1e-3)).sqrt();
    (REAR_GAP.0 * pendulum).clamp(REAR_GAP.1, REAR_GAP.2)
}

/// Returns the seconds a spin of a body `length` metres long takes under `gravity`: its hips turn it
/// at [`SPIN_PULL`] `× g / L` radians per second squared through half the turn and brake it through
/// the other half, `2 sqrt(2 π L / (k g))`.
fn turn(length: f32, gravity: f32) -> f32 {
    2.0 * (2.0 * PI * length.max(0.0) / (SPIN_PULL * gravity.max(1e-3))).sqrt()
}

/// Returns the speed a leap of a body `length` metres long leaves at under `gravity`, along the
/// ground and up: [`LEAP_FROUDE`] at [`LEAP_ANGLE`].
fn launch(length: f32, gravity: f32) -> (f32, f32) {
    let speed = froude(LEAP_FROUDE, (length, gravity));
    (speed * LEAP_ANGLE.cos(), speed * LEAP_ANGLE.sin())
}

impl Move {
    /// Returns the least seconds of the wind-up of the move by a body `length` metres long under
    /// `gravity`, and the seconds of its strike when physics sets them: the rise and the fall of a
    /// slam, the rise, the fall and the gap between the forefeet of a rear, the turn of a spin, the
    /// flight of a leap, `2 v sin(a) / g`, and the run of a rush or a dive at its speed.
    pub fn spans(self, length: f32, gravity: f32) -> (f32, Option<f32>) {
        let g = gravity.max(1e-3);
        let drop = fall(self.rise(length, gravity), g);
        match self {
            Move::Slam => (drop, Some(drop)),
            Move::Rear => (drop, Some(drop + rear_gap(length, g))),
            Move::Spin => (0.0, Some(turn(length, g))),
            Move::Leap => (0.0, Some(2.0 * launch(length, g).1 / g)),
            Move::Rush => (
                0.0,
                Some(self.travel(length, g) / froude(RUSH_FROUDE, (length, g))),
            ),
            Move::Dive => (
                0.0,
                Some(self.travel(length, g) / froude(DIVE_FROUDE, (length, g))),
            ),
            _ => (0.0, None),
        }
    }

    /// Returns the metres the drawn body rises over where it stands in the move, by a body `length`
    /// metres long under `gravity`: the raised middle of a slam, the raised forequarters of a rear
    /// and the top of the arc of a leap, `(v sin a)² / 2 g`. The others stay on their feet.
    pub fn rise(self, length: f32, gravity: f32) -> f32 {
        match self {
            Move::Slam => SLAM_RISE * length,
            Move::Rear => REAR_RISE * length,
            Move::Leap => launch(length, gravity).1.powi(2) / (2.0 * gravity.max(1e-3)),
            _ => 0.0,
        }
    }

    /// Returns the metres along the ground the body covers in the strike of the move, by a body
    /// `length` metres long under `gravity`: the arc of a leap, the run of a rush and of a dive. A
    /// charge and a trample run as far as the robot is, and the other moves stay where they stand.
    pub fn travel(self, length: f32, gravity: f32) -> f32 {
        let g = gravity.max(1e-3);
        match self {
            Move::Leap => {
                let (along, up) = launch(length, g);
                along * 2.0 * up / g
            }
            Move::Rush => RUSH_RUN.1 * length,
            Move::Dive => DIVE_RUN * length,
            _ => 0.0,
        }
    }
}
