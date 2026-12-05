//! Where the robot stands against a dig: the depth gate of a pick stops a dig that goes down, and
//! never one that rises. A freeform dig whose whole cut lies at or above the soles of the robot is
//! not judged by its depth, so a robot at the bottom of a shaft with no pick cuts a step or a ramp
//! upward with its hands. The hardness of the stone is judged as everywhere.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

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

/// Returns the depth the gate of the pick judges a freeform dig by, when it reaches `reach` metres
/// at planet position `pos` on a face `deep` metres down and the robot's soles stand `soles` metres
/// from the centre of the planet: none for a dig that rises, see [`rises`], else `deep`.
pub fn gated(deep: f32, (pos, reach): (DVec3, f32), soles: Option<f64>) -> f32 {
    match rises(pos.length(), reach, soles) {
        true => 0.0,
        false => deep,
    }
}
