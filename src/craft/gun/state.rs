//! Runtime firearm state, shot events, and projectile or flash components.

use abstractions_net::log::PlayerId;
use bevy::prelude::*;

use super::{GunKind, Load};
use crate::craft::matter::Mineral;

/// Local player's active firearm state: cooldown, reload timer, ADS blend, recoil spring, and muzzle.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct GunState {
    /// Seconds remaining before the next shot can be fired.
    pub cooldown: f32,
    /// Seconds remaining on the current reload cycle.
    pub reloading: f32,
    /// Aim-down-sights blend from 0 (hipfire) to 1 (fully sighted).
    pub ads: f32,
    /// Current recoil rise and kickback displacement, unitless.
    pub recoil: f32,
    /// Current recoil velocity for spring-damper recovery.
    pub recoil_vel: f32,
    /// Seconds elapsed since the most recent muzzle flash.
    pub flash_age: f32,
    /// World-space muzzle tip position computed by the avatar gun placer.
    pub muzzle_world: Option<Vec3>,
    /// Seconds the trigger of a drawn or charged gun has been held, up to its full charge.
    pub charge: f32,
    /// Rounds of the current burst still to fire.
    pub burst: u8,
}

/// Emitted whenever a firearm discharges a round.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct ShotFired {
    /// Muzzle position in render space.
    pub origin: Vec3,
    /// Unit flight direction in render space.
    pub dir: Vec3,
    /// Chassis that fired the round.
    pub kind: GunKind,
    /// Barrel mineral of the firing gun.
    pub barrel: Mineral,
    /// Mineral of the discharged bullet.
    pub ammo: Mineral,
    /// Kind of the round.
    pub load: Load,
    /// True when fired by the local player.
    pub local: bool,
    /// Share of a full draw or charge the round left with, 1 for a plain trigger.
    pub power: f32,
}

/// A round or a burst of this machine that struck the robot of another player, in render space. The
/// session tells it to that player in the axes of the network.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct RobotStruck {
    /// The player whose robot was struck.
    pub victim: PlayerId,
    /// The middle of the puppet of that robot.
    pub body: Vec3,
    /// Where the blow landed.
    pub at: Vec3,
    /// The unit direction of the push.
    pub dir: Vec3,
    /// Energy of the blow, in joules.
    pub joules: f32,
    /// True when the blow cuts.
    pub cut: bool,
    /// Momentum of the blow, in kilogram metres per second.
    pub momentum: f32,
    /// What kind of blow it is.
    pub kind: crate::combat::Blow,
}

/// Flying projectile tracer stepped in render space until impact or expiry.
#[derive(Component, Debug, Clone, Copy)]
pub struct BulletTracer {
    /// Position at the start of the current step.
    pub prev: Vec3,
    /// Current tip position in render space.
    pub pos: Vec3,
    /// Velocity vector in metres per second.
    pub vel: Vec3,
    /// Seconds of flight remaining before despawn.
    pub life: f32,
    /// Base chassis damage carried by this round.
    pub damage: f32,
    /// Mineral the bullet was cast from.
    pub ammo: Mineral,
    /// Kind of the round.
    pub load: Load,
    /// Shooter entity excluded from solid raycasts, if known.
    pub shooter: Option<Entity>,
    /// Radius of the blast where it stops, in metres, or 0 for none.
    pub blast: f32,
    /// Its fall, in metres per second squared.
    pub drop: f32,
    /// Useful range of its gun in metres, past which its damage falls off.
    pub range: f32,
    /// Distance flown from the muzzle in metres, summed step by step so a rebase leaves it whole.
    pub flown: f32,
    /// True when this client owns hit detection for this bullet.
    pub local: bool,
}

/// Brief muzzle flash, a light and a flame, faded by the frame and despawned by
/// [`super::flash::fade`].
#[derive(Component, Debug, Clone, Copy)]
pub struct MuzzleFlash {
    /// Frames it has been lit.
    pub frames: u32,
    /// Its intensity in its first frame, in lumens.
    pub peak: f32,
}
