//! Soft sprites: puffs of dust, spray and mist, wet marks laid on a surface, and the trails of flying
//! globs. All of them are quads of one pooled mesh drawn with one lit, translucent material, so they
//! cost one draw call together and nothing is allocated after the first frame.
//!
//! A sprite is round and soft: its opacity falls from its centre to its rim in the shader, it fades
//! where it meets its ground (by its height over the ground plane, and by the depth prepass when the
//! camera has one), and it is lit by the sun and the sky of the scene as the ground under it is. A
//! small far sprite never shrinks under a few rows of the low resolution picture, and a near one
//! fades before it fills the view.

mod draw;
mod material;
mod pool;
mod quad;
mod ribbon;
mod sim;
mod strip;
#[cfg(test)]
mod tests_soft;
#[cfg(test)]
mod tests_wall;
mod tune;

use bevy::asset::embedded_asset;
use bevy::math::DVec3;
use bevy::pbr::MaterialPlugin;
use bevy::prelude::*;
use bevy::transform::TransformSystems;

use tune::TRAIL_POINTS;

use super::eye::grounded;
use crate::render::warm_material;
use crate::screens::{Screen, playing};

/// A soft sprite to start. Send it and the pool takes a slot for it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Puff {
    /// Where its middle starts, in render space.
    pub at: Vec3,
    /// Its velocity in metres per second, in render space. A mark laid on a surface stays still.
    pub velocity: Vec3,
    /// Its radius in metres when it starts.
    pub radius: f32,
    /// Metres per second its radius grows at first, slowing to nothing at its end.
    pub grow: f32,
    /// Seconds it lives.
    pub life: f32,
    /// Linear RGB colour of what it is made of: lit by the scene, not glowing.
    pub colour: [f32; 3],
    /// Its opacity at the middle, 0 to 1.
    pub alpha: f32,
    /// A point of its ground and the unit up of that ground, in render space: it fades where it meets
    /// that plane. For a mark, the surface it lies on.
    pub ground: (Vec3, Vec3),
    /// For a mark laid flat on its ground instead of facing the eye, its wetness, 0 to 1: 1 is glossy.
    pub lie: Option<f32>,
}

/// The trail of something flying: its past places, newest first, drawn as a soft ribbon that tapers
/// and fades to nothing at both ends. Its owner pushes a place every frame.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Trail {
    /// Past places in the planet frame, newest first.
    pub points: [DVec3; TRAIL_POINTS],
    /// Places pushed so far, up to [`TRAIL_POINTS`].
    pub count: usize,
    /// Width in metres at its head.
    pub width: f32,
    /// Linear RGB colour.
    pub colour: [f32; 3],
}

impl Trail {
    /// Returns an empty trail `width` metres wide at its head, of linear RGB `colour`.
    pub fn new(width: f32, colour: [f32; 3]) -> Self {
        Self {
            points: [DVec3::ZERO; TRAIL_POINTS],
            count: 0,
            width,
            colour,
        }
    }

    /// Pushes the place `at`, in the planet frame, as the newest; the oldest drops off the end.
    pub fn push(&mut self, at: DVec3) {
        self.points.copy_within(0..TRAIL_POINTS - 1, 1);
        self.points[0] = at;
        self.count = (self.count + 1).min(TRAIL_POINTS);
    }
}

/// Registers the pool of soft sprites, its material and the systems that start, move and draw them,
/// after every system of the frame wrote its puffs and trails.
pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "soft.wesl");
    app.add_message::<Puff>()
        .init_resource::<pool::Soft>()
        .add_plugins(MaterialPlugin::<material::SoftMaterial>::default())
        .add_systems(OnEnter(Screen::Gameplay), material::spawn)
        .add_systems(
            PostUpdate,
            (
                pool::take.run_if(on_message::<Puff>),
                sim::step.run_if(pool::busy),
                draw::draw.run_if(pool::busy),
            )
                .chain()
                .run_if(playing)
                .run_if(grounded)
                .before(TransformSystems::Propagate),
        );
    warm_material::<material::SoftMaterial>(app);
}
