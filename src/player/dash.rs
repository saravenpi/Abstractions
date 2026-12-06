//! The dash of a dodge inside the controller: the walk hands the body over to it on the ground,
//! along a fixed way, at the speed of [`crate::combat::dash`].
//!
//! Each step moves the body by what the curve covers over that step, so the dash reaches as far
//! at any frame rate. Move and slide carries it, so it stops at a wall and follows the ground,
//! slower uphill as a walk is. Off the ground it ends and the body flies on at the speed it had,
//! so it carries off a ledge; it ends on steep ground and in water as well.

use bevy::prelude::*;

use super::controller::Motion;
use super::ground::Ground;
use crate::combat::dash::covered;
use crate::combat::tune::DODGE_TIME;
use crate::space::footing;

/// Seconds into a dash the body is asked down, as a crouch is: the eyes dip, and come back up
/// by the end of the dash. The view never turns with the roll.
const LOW: f32 = 0.3;

/// A dash under way.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Dash {
    /// Flat unit way it goes, in the upright frame of the body.
    pub way: Vec3,
    /// Seconds since it began.
    pub age: f32,
}

impl Dash {
    /// Returns a dash along the flat direction `way`, just begun.
    pub fn new(way: Vec3) -> Self {
        Self {
            way: way.with_y(0.0).normalize_or_zero(),
            age: 0.0,
        }
    }

    /// Returns true while the dash asks the body down.
    pub(super) fn low(&self) -> bool {
        self.age < LOW
    }
}

/// Returns the flat velocity the dash of `motion` gives it this step of `dt` seconds on `ground`,
/// and ages the dash, or nothing once it is over or the body is off the ground, which ends it.
pub(super) fn flat(motion: &mut Motion, ground: Option<Ground>, dt: f32) -> Option<Vec3> {
    let dash = motion.feet.dash.take()?;
    let ground = ground.filter(|_| dash.age < DODGE_TIME)?;
    motion.feet.dash = Some(Dash {
        age: dash.age + dt,
        ..dash
    });
    let along = (covered(dash.age + dt) - covered(dash.age)) / dt.max(1e-4);
    Some(dash.way * along * footing::pace(dash.way, ground.normal))
}
