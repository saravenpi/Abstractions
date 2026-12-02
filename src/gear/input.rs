//! What the flight gear reads each step.

use bevy::prelude::*;

use super::tune::{SEA_DENSITY, WATER_DENSITY};
use crate::universe::TOP_SCALES;

/// Share of the atmosphere height that makes one scale height, as in `ship::drag`.
const SCALE_SHARE: f32 = 1.0 / TOP_SCALES as f32;

/// Everything the gear needs to know about the player and the air for one step.
///
/// Vectors are in the upright frame of the body: +Y is the local up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GearInput {
    /// Whether the wingsuit is wanted open. A level, not an edge: toggle it outside.
    pub deploy: bool,
    /// Whether the boot boosters are held on.
    pub boost: bool,
    /// Pitch stick from -1 (dive, or forward with the boots alone) to 1 (pull toward the back of
    /// the body, or back). On the wings it is a rate, not an attitude, the same both ways.
    pub pitch: f32,
    /// Roll stick from -1 (left) to 1 (right): on the wings a roll rate. With the boots alone it
    /// strafes.
    pub roll: f32,
    /// Yaw stick from -1 (toward the left wing) to 1 (toward the right wing): on the wings a turn
    /// of the flight path round the back of the body, flat with the wings level.
    pub yaw: f32,
    /// Unit direction the camera looks along. With the wings folded the body faces its heading
    /// and the boots drift along it. Zero keeps the current heading and a level nose.
    pub look: Vec3,
    /// Heading and pitch in radians of the view that aims the body, when the caller has them.
    /// Folded, both angles otherwise come from `look`. On the wings the view steers only while
    /// this is given, inside fixed attitude limits: without it the wings fly by
    /// the keys alone and the camera looks around freely.
    pub aim: Option<Vec2>,
    /// Whether the controller found walkable ground under the body this frame.
    pub grounded: bool,
    /// Whether the body is in water deep enough to swim.
    pub in_water: bool,
    /// Density in kilograms per cubic metre of the liquid of the sea of the planet, which the
    /// boots jet through: 0 where the sea is frozen or there is no liquid. See
    /// [`super::liquid_density`].
    pub liquid: f32,
    /// Density in kilograms per cubic metre that home air would have at this height. See
    /// [`air_density`]. It says how high the gear still works: the boots follow it alone.
    pub density: f32,
    /// How thick the air of the planet is against the home planet: 0 without air, 1 at home.
    /// The wings and every other force of the air scale with it on top of `density`; the boots
    /// do not, so they brake a fall on a planet without air.
    pub air: f32,
    /// Gravity in metres per second squared, a magnitude.
    pub gravity: f32,
    /// Free height under the body in metres, for the ground assist. Infinite when unknown.
    pub clearance: f32,
    /// Strength of the ground assist from 0 (off) to 1.
    pub assist: f32,
    /// Velocity of the air over the ground in metres per second. The gear flies through this
    /// air: lift, drag and airspeed all count from it. Zero is still air.
    pub wind: Vec3,
    /// Share of its push the boots keep, from 0 to 1: less for boots that are hurt.
    pub boots: f32,
}

impl Default for GearInput {
    /// Standing in the air of the home planet at sea level with nothing held, by its sea.
    fn default() -> Self {
        Self {
            deploy: false,
            boost: false,
            pitch: 0.0,
            roll: 0.0,
            yaw: 0.0,
            look: Vec3::NEG_Z,
            aim: None,
            grounded: false,
            in_water: false,
            liquid: WATER_DENSITY,
            density: SEA_DENSITY,
            air: 1.0,
            gravity: super::tune::REF_GRAVITY,
            clearance: f32::INFINITY,
            assist: 1.0,
            wind: Vec3::ZERO,
            boots: 1.0,
        }
    }
}

/// Returns the air density in kilograms per cubic metre `altitude` metres above the sea of a
/// planet whose atmosphere is `atmosphere_height` metres deep.
///
/// The same exponential atmosphere as `ship::drag::density`: it thins by a factor e over each
/// scale height, a twelfth of the atmosphere, and is zero above the top.
pub fn air_density(atmosphere_height: f32, altitude: f32) -> f32 {
    if altitude >= atmosphere_height || atmosphere_height <= 0.0 {
        return 0.0;
    }
    SEA_DENSITY * (-altitude.max(0.0) / (atmosphere_height * SCALE_SHARE)).exp()
}
