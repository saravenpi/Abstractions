//! Where the robot stands against a dig: the depth gate stops bare hands that dig down, and never
//! bare hands that dig up. A dig by hand whose whole cut lies at or above the soles of the robot is
//! not judged by its depth, so a robot at the bottom of a shaft with no pick cuts a step or a ramp
//! upward. The hardness of the stone is judged as everywhere, and every tool keeps its depth gate
//! whichever way it digs: a robot with a pick is never stuck, and no pick tunnels under its limit
//! through a hillside.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::dig::dig_power;
use super::tier::Breaker;
use crate::player::{BODY_LENGTH, BODY_RADIUS, Player};
use crate::sim::PlayerId;
use crate::space::Anchor;
use crate::world::vox::tune::FREE_REACH;

/// The robot a dig is measured against.
#[derive(SystemParam)]
pub(crate) struct Stance<'w, 's> {
    /// The robots of the world, each with its player.
    robots: Query<'w, 's, (&'static Transform, &'static PlayerId), With<Player>>,
}

impl Stance<'_, '_> {
    /// Returns how far the soles of the local robot stand from the centre of the planet, in metres,
    /// in the frame of `anchor`, or nothing while no robot stands.
    pub fn soles(&self, anchor: &Anchor) -> Option<f64> {
        let mut robots = self.robots.iter();
        let (body, _) = robots.find(|(_, id)| **id == PlayerId::LOCAL)?;
        let centre = anchor.to_frame(body.translation).length();
        Some(centre - f64::from(BODY_RADIUS + BODY_LENGTH * 0.5))
    }
}

/// Returns true when a freeform dig that reaches `reach` metres, at a face `face` metres from the
/// centre of the planet, cuts nothing under soles that stand `soles` metres from it: the round hole
/// it carves, [`FREE_REACH`] times its reach, lies at or above them. False with no robot.
pub fn rises(face: f64, reach: f32, soles: Option<f64>) -> bool {
    soles.is_some_and(|soles| face - f64::from(reach * FREE_REACH) >= soles)
}

/// Returns the depth the gate judges a freeform dig of `breaker` by, at planet position `pos` on a
/// face `deep` metres down, when the robot's soles stand `soles` metres from the centre of the
/// planet: none for bare hands that dig up, see [`rises`], else `deep`.
pub fn gated(deep: f32, pos: DVec3, breaker: Breaker, soles: Option<f64>) -> f32 {
    let reach = dig_power(Breaker::Hands).0;
    match breaker == Breaker::Hands && rises(pos.length(), reach, soles) {
        true => 0.0,
        false => deep,
    }
}
