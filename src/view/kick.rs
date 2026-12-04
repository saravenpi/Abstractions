//! The kick of the camera: a blow on stone jolts the view down a little and lets it spring back, as a
//! hand-held camera jumps when the pick bites. The game asks for it with a [`Kick`] of a strength,
//! and the Screen shake setting scales it, to nothing when it is off.

use std::f32::consts::E;

use bevy::prelude::*;

use super::rig::Rig;
use super::smooth::Spring;
use super::system::ViewSet;
use super::tune::{KICK_PITCH, KICK_STIFF};
use crate::settings::{Persistent, Settings};

/// A kick asked of the camera, as a share of the full kick: about 1 for the blow of a pick that
/// breaks hard stone.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Kick(pub f32);

/// The kick under way: a critically damped spring whose x is the pitch of the view, in radians.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(super) struct Jolt {
    /// The spring of the pitch.
    spring: Spring,
}

impl Jolt {
    /// Kicks the view down by `share` of the full kick: the spring is given the speed that carries it
    /// to that pitch at its deepest.
    pub(super) fn push(&mut self, share: f32) {
        self.spring.velocity.x -= share.max(0.0) * KICK_PITCH * KICK_STIFF * E;
    }

    /// Lets the kick spring back for `dt` seconds, or puts it at rest after a cut.
    pub(super) fn step(&mut self, dt: f32, fresh: bool) {
        match fresh {
            true => *self = Jolt::default(),
            false => self.spring.step(Vec3::ZERO, KICK_STIFF, dt),
        }
    }

    /// Returns the pitch the kick adds to the view, in radians, negative down.
    pub(super) fn pitch(&self) -> f32 {
        self.spring.value.x
    }

    /// Returns true when the kick is a finite number.
    pub(super) fn sound(&self) -> bool {
        self.spring.value.is_finite() && self.spring.velocity.is_finite()
    }
}

/// Lays every kick asked this frame on the rig, scaled by the Screen shake setting.
pub(super) fn kick(
    mut kicks: MessageReader<Kick>,
    settings: Res<Persistent<Settings>>,
    mut rig: ResMut<Rig>,
) {
    let shake = settings.gameplay.shake.factor();
    for asked in kicks.read() {
        rig.sway.kick.push(asked.0 * shake);
    }
}

/// Registers the kick and lays it on the rig before the rig runs.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<Kick>().add_systems(
        Update,
        kick.run_if(on_message::<Kick>).in_set(ViewSet::Input),
    );
}
