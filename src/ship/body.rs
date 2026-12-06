//! The ship state: where it is, how it moves and what its drive does, in an explicit frame.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::tune::SHIP_MASS;
use super::warp::Warp;
use crate::effects::Churn;
use crate::space::Frame;
use crate::universe::BodyId;

/// Seconds since a touch that a ship that never touched the ground is taken to have.
const FAR: f64 = 1.0e3;

/// The player's ship: a rigid body simulated in 64 bits.
///
/// Body axes follow Bevy: the nose points along -Z, the roof along +Y and the right wing along +X.
#[derive(Component, Debug, Clone, PartialEq)]
#[require(Churn)]
pub struct Ship {
    /// Frame `pos`, `vel` and `rot` are expressed in.
    pub frame: Frame,
    /// Position of the hull centre in metres.
    pub pos: DVec3,
    /// Velocity in metres per second, relative to the frame.
    pub vel: DVec3,
    /// Orientation: turns body axes into frame axes.
    pub rot: DQuat,
    /// Angular velocity in radians per second around the body axes: pitch up, yaw left, roll left.
    pub spin: DVec3,
    /// Main engine lever from 0 (idle) to 1.
    pub throttle: f64,
    /// True while the ship rests on its gear or floats at rest. A landed ship is not integrated.
    pub landed: bool,
    /// Damage taken from hard landings, from 0 (none) to 1.
    pub damage: f64,
    /// Whether the flight assist is on.
    pub assist: bool,
    /// State of the warp drive.
    pub warp: Warp,
    /// Extension of the landing gear, from 0 (folded into the hull) to 1 (down and locked).
    pub gear: f64,
    /// Whether the gear is on its way up or folded, rather than on its way down or down.
    pub stowed: bool,
    /// Whether any contact point touched the ground on the last step.
    pub touching: bool,
    /// Seconds since the gear last touched the ground or the sea, large once the ship has flown clear.
    pub since: f64,
    /// Seconds the ship has been slow and held by the ground or the sea, before it comes to rest.
    pub calm: f64,
    /// Whether the hull met a built solid on the last step.
    pub scraped: bool,
    /// Whether the headlight in the nose is switched on.
    pub headlight: bool,
    /// Mass in kilograms: the hull with its crew, its fittings and its cargo. The engines push
    /// the same at any mass, so a heavier ship accelerates less.
    pub mass: f64,
}

impl Ship {
    /// Returns a ship at rest at `pos` with orientation `rot` in `frame`, assist on, engines idle.
    pub fn at_rest(frame: Frame, pos: DVec3, rot: DQuat) -> Self {
        Self {
            frame,
            pos,
            vel: DVec3::ZERO,
            rot,
            spin: DVec3::ZERO,
            throttle: 0.0,
            landed: false,
            damage: 0.0,
            assist: true,
            warp: Warp::Off,
            gear: 1.0,
            stowed: false,
            touching: false,
            since: FAR,
            calm: 0.0,
            scraped: false,
            headlight: false,
            mass: f64::from(SHIP_MASS),
        }
    }

    /// Returns the unit direction of the nose in frame axes.
    pub fn forward(&self) -> DVec3 {
        self.rot * DVec3::NEG_Z
    }

    /// Returns the plain record of the ship for a save file.
    pub fn state(&self) -> ShipState {
        ShipState {
            frame: self.frame,
            pos: self.pos.to_array(),
            vel: self.vel.to_array(),
            rot: self.rot.to_array(),
            landed: self.landed,
            spin: self.spin.to_array(),
            throttle: self.throttle,
            damage: self.damage,
            manual: !self.assist,
            seated: false,
            headlight: self.headlight,
            gear: Some(self.gear),
            beside: None,
            hold: None,
        }
    }

    /// Rebuilds a ship from a saved record, with the drive off. A record that holds a number
    /// that is not finite gives nothing.
    pub fn from_state(state: &ShipState) -> Option<Self> {
        let read = DQuat::from_array(state.rot);
        let rot = match read.length_squared() {
            unit if (unit - 1.0).abs() < 1e-12 => read,
            long if long > 1e-12 => read.normalize(),
            _ => DQuat::IDENTITY,
        };
        let ship = Self {
            vel: DVec3::from_array(state.vel),
            spin: DVec3::from_array(state.spin),
            throttle: state.throttle.clamp(0.0, 1.0),
            damage: state.damage.clamp(0.0, 1.0),
            assist: !state.manual,
            landed: state.landed,
            touching: state.landed,
            headlight: state.headlight,
            gear: state.gear.map_or(1.0, |gear| gear.clamp(0.0, 1.0)),
            stowed: state.gear.is_some_and(|gear| gear < 1.0),
            ..Self::at_rest(state.frame, DVec3::from_array(state.pos), rot)
        };
        let sound = ship.pos.is_finite() && ship.vel.is_finite() && ship.spin.is_finite();
        let level = ship.throttle.is_finite() && ship.damage.is_finite() && ship.gear.is_finite();
        (sound && level).then_some(ship)
    }
}

/// What a save file keeps of the ship. Plain data: metres, metres per second, a unit quaternion.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct ShipState {
    /// Frame the other fields are expressed in.
    pub frame: Frame,
    /// Position of the hull centre.
    pub pos: [f64; 3],
    /// Velocity relative to the frame.
    pub vel: [f64; 3],
    /// Orientation as `[x, y, z, w]`.
    pub rot: [f64; 4],
    /// Whether the ship rests on the ground or on the sea.
    pub landed: bool,
    /// Angular velocity around the body axes in radians per second.
    #[serde(default)]
    pub spin: [f64; 3],
    /// Main engine lever from 0 to 1.
    #[serde(default)]
    pub throttle: f64,
    /// Damage from hard landings, from 0 to 1.
    #[serde(default)]
    pub damage: f64,
    /// Whether the flight assist is off.
    #[serde(default)]
    pub manual: bool,
    /// Whether the player sat in the ship when the record was taken.
    #[serde(default)]
    pub seated: bool,
    /// Whether the headlight was on. A record written before the headlight had a switch does
    /// not hold it, and reads as off.
    #[serde(default)]
    pub headlight: bool,
    /// Extension of the landing gear from 0 (folded) to 1 (down). A record written before the
    /// gear folded does not hold it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gear: Option<f64>,
    /// The planet or moon the ship is beside in the frame of a star, when it is inside its Hill
    /// sphere. The body moves on while nobody plays, so the ship is brought back by this and not
    /// by `pos`. A ship on a surface or in open space has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beside: Option<Beside>,
    /// World id of the hold of the ship among the chests of the world. A record written before
    /// ships had holds does not hold it, and the ship gets a new, empty hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<u64>,
}

/// Where a ship is against the body it is beside: what stays true while the body goes round
/// its star.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct Beside {
    /// The planet or the moon.
    pub body: BodyId,
    /// Position in metres from the centre of the body, in the axes of the system.
    pub pos: [f64; 3],
    /// Velocity in metres per second relative to the body, in the axes of the system.
    pub vel: [f64; 3],
    /// Universe time in seconds the record was taken at: at that time `pos` of the record is
    /// exact and is used as it is.
    pub clock: f64,
}
