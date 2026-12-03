//! Where the robot must be for each move, in the frame of the body as it is drawn: a slam and a spin
//! cover every side, a toss is short and in front, a leap and a rush go for a robot well ahead, in a
//! narrow cone, as far as their strike carries the body, and a dive as far as its run. The other
//! moves are placed as their kind is (see [`Kind::fits`]).

use bevy::math::Vec2;

use super::super::super::kinds::Kind;
use super::super::super::span::Drawn;
use super::super::super::tune::{CHARGE_CONE, CONTACT};
use super::Move;
use super::tune::{RUSH_RUN, SLAM_RING};
use crate::player::BODY_RADIUS;

/// Returns the metres from the root a slam of the body `drawn` strikes out to along the ground: the
/// torso as it lies, front or back, and the short ring of dust past it.
pub fn slam_reach(drawn: &Drawn) -> f32 {
    drawn.fore().max(drawn.aft()) + SLAM_RING * drawn.body.length
}

/// Returns true when `dist` lies between `near` and `far`.
fn within(dist: f32, (near, far): (f32, f32)) -> bool {
    dist >= near && dist <= far
}

impl Move {
    /// Returns true when the move can take on a robot whose middle is `gap` metres off in the frame
    /// of the body `drawn`, whose way is the unit `facing`, under `gravity`. A slam and a spin take it
    /// on at any side within their reach, a toss in front within the reach of the horns, a leap in a
    /// narrow cone past the reach of a bite and within its arc, a rush in that cone 2 to 4 body
    /// lengths ahead, and a dive in front within its run.
    pub fn fits(self, drawn: &Drawn, (gap, facing): (Vec2, Vec2), gravity: f32) -> bool {
        let length = drawn.body.length;
        let (dist, cos) = (gap.length(), facing.dot(gap.normalize_or_zero()));
        let skin = BODY_RADIUS + CONTACT;
        let ahead = cos > CHARGE_CONE.cos();
        let carried = drawn.fore() + self.travel(length, gravity) + skin;
        match self {
            Move::Slam => dist <= slam_reach(drawn) + skin,
            Move::Spin => dist <= Kind::Sweep.reach(drawn) + skin,
            Move::Toss => cos > 0.5 && dist <= Kind::Charge.reach(drawn) + skin,
            Move::Leap => ahead && within(dist, (Kind::Bite.reach(drawn) + skin, carried)),
            Move::Rush => ahead && within(dist, (RUSH_RUN.0 * length, carried)),
            Move::Dive => cos > 0.5 && dist <= carried,
            _ => self.kind().fits(drawn, (gap, facing)),
        }
    }
}
