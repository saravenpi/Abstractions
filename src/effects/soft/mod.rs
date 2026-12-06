//! Soft sprites: every particle of the game that is not a solid chunk. Cool gas (dust, smoke, spray
//! mist), hot gas (flame, plasma), wet marks laid on a surface, sparks and embers drawn as streaks
//! stretched along their flight, falling drops and grains, and the trails of flying things. All of
//! them are quads of one pooled mesh drawn with one material, so they cost one draw call together and
//! nothing is allocated after the first frame. Cool gas and drops are lit and blended over what is
//! behind them; hot gas and sparks glow and add their light (premultiplied alpha with no coverage),
//! in the same draw call.
//!
//! The families follow common real-time practice: soft round sprites with a depth fade instead of
//! hard quads (<https://vfxdoc.readthedocs.io/en/latest/shaders/fading/>), sparks stretched along
//! their velocity, never round
//! (<https://docs.unity.com/en-us/engine/current/script-reference/unityengine/particlesystemrenderer/lengthscale>),
//! brightest early and at the leading edge, then a smooth fade with no linear curve, smoke lit and
//! blended, fire additive (<https://www.vfxapprentice.com/blog/10-league-of-legends-vfx-design-tips>).
//!
//! A sprite is round and soft: its opacity falls from its centre to its rim in the shader, it fades
//! where it meets its ground (by its height over the ground plane, and by the depth prepass when the
//! camera has one), and it is lit by the sun and the sky of the scene as the ground under it is. A
//! small far sprite never shrinks under a few rows of the low resolution picture, and a near one
//! fades before it fills the view.

mod draw;
mod heat;
mod material;
mod pool;
mod quad;
mod ribbon;
mod sim;
mod streak;
mod strip;
#[cfg(test)]
mod tests_leave;
#[cfg(test)]
mod tests_look;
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

pub use heat::ramp;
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
    /// Linear RGB colour of what it is made of, lit by the scene; for hot gas and sparks the colour
    /// it glows with at its start, cooling as [`ramp`] says.
    pub colour: [f32; 3],
    /// Its opacity at the middle, 0 to 1.
    pub alpha: f32,
    /// A point of its ground and the unit up of that ground, in render space: it fades where it meets
    /// that plane. For a mark, the surface it lies on.
    pub ground: (Vec3, Vec3),
    /// What it is, which tells how it moves and how it is drawn.
    pub look: Look,
}

/// The family of a soft sprite.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Look {
    /// Cool gas: dust, smoke, steam, spray mist. Round, facing the eye, lit and blended, swelling and
    /// thinning over its life, lifted by the air.
    #[default]
    Gas,
    /// Hot gas: flame, exhaust, the plasma of an entry. Round, facing the eye, glowing and added to
    /// what is behind it, cooling from its colour through orange to a dim red over its life.
    Hot,
    /// A mark laid flat on its ground, of the wetness given, 0 to 1: 1 is glossy.
    Laid(f32),
    /// A spark or an ember: a thin streak stretched along its flight, glowing and added, cooling as hot
    /// gas does, falling under gravity and skipping off its ground.
    Spark,
    /// A drop of a liquid or a grain of dust, of the wetness given: a streak stretched along its flight,
    /// lit and blended, glossy when wet, falling under gravity and gone where it meets its ground.
    Drop(f32),
}

impl Look {
    /// Returns true for the families that glow and add their light.
    pub fn hot(self) -> bool {
        matches!(self, Look::Hot | Look::Spark)
    }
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
    /// True for the wake of something hot: it glows and adds its light instead of being lit.
    pub hot: bool,
}

impl Trail {
    /// Returns an empty, wet trail `width` metres wide at its head, of linear RGB `colour`.
    pub fn new(width: f32, colour: [f32; 3]) -> Self {
        Self {
            points: [DVec3::ZERO; TRAIL_POINTS],
            count: 0,
            width,
            colour,
            hot: false,
        }
    }

    /// Returns an empty, glowing trail `width` metres wide at its head, of linear RGB `colour`.
    pub fn glowing(width: f32, colour: [f32; 3]) -> Self {
        Self {
            hot: true,
            ..Self::new(width, colour)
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
    leave(app);
    warm_material::<material::SoftMaterial>(app);
}

/// Clears the sheet when the anchor leaves the surface frame, where its systems stop running.
fn leave(app: &mut App) {
    app.add_systems(
        PostUpdate,
        clear
            .run_if(not(grounded))
            .before(TransformSystems::Propagate),
    );
}

/// Ends every sprite and hides the sheet, unless nothing is left to clear: once the anchor leaves
/// the surface frame nothing moves or draws the sprites, and a sheet left shown would hang frozen
/// in the view.
fn clear(mut soft: ResMut<pool::Soft>, mut sheet: Query<&mut Visibility, With<material::Sheet>>) {
    if !soft.shown && soft.live() == 0 {
        return;
    }
    *soft = pool::Soft::default();
    for mut shown in &mut sheet {
        shown.set_if_neq(Visibility::Hidden);
    }
}
