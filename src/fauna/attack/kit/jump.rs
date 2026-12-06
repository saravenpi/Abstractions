//! The jump of the robot, which the low blows are shaped against: how high its soles rise and how long
//! it stays off the ground, from its jump speed and the gravity of the planet.

use crate::player::JUMP_SPEED;

/// Returns the metres the soles of the robot rise at the top of its jump under `gravity`:
/// `v² / 2 g`, 1.11 m under 9.8 m/s².
pub fn apex(gravity: f32) -> f32 {
    JUMP_SPEED * JUMP_SPEED / (2.0 * gravity.max(1e-3))
}

/// Returns the seconds the robot stays off the ground in its jump under `gravity`: `2 v / g`, 0.95 s
/// under 9.8 m/s².
pub fn airborne(gravity: f32) -> f32 {
    2.0 * JUMP_SPEED / gravity.max(1e-3)
}
