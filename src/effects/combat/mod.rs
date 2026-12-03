//! The marks of a fight, in the manner of a fighting anime: the star of a blow with its sparks, the
//! three slashes of claws, the ring of a heavy blow, the white flash of a crushing blow, a parry and
//! a kill, the lines of a dodge, the red glint of a heavy windup, and the cracks a heavy foot lays on
//! the ground. They read the messages of `crate::combat` and [`Quake`] only, so the fights of animals
//! among themselves look as the fights of a boss do.
//!
//! The marks are drawn on one canvas: [`tune::SLOTS`] effects of [`tune::QUADS`] quads in one mesh
//! rewritten in place, one material, one draw call, 960 triangles at most, and nothing allocated
//! after the first frame. The sparks of a blow are glowing streaks of the soft sheet. The dust a shock
//! raises, its skirt and the spray of a shock in water are
//! soft sprites of the pool of `crate::effects::soft`; the chunks it throws and the drops of its
//! spray are flecks of the pool of `crate::effects`.

mod burst;
mod canvas;
mod draw;
mod dust;
mod floor;
mod fx;
mod hear;
mod look;
mod moves;
mod shape;
mod spark;
#[cfg(test)]
mod tests_fx;
#[cfg(test)]
mod tests_look;
#[cfg(test)]
mod tests_moves;
#[cfg(test)]
mod tests_shape;
#[cfg(test)]
mod tests_spark;
mod tune;

use bevy::prelude::*;

#[cfg(test)]
pub(super) use dust::raise;
pub(super) use tune::{LEAST_ROWS, ROW};

use super::Sight;
use crate::combat::{Evade, Hit, Swing};
use crate::screens::{Screen, playing};

/// What shook the ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shock {
    /// The footfall of a heavy animal: puffs of dust.
    Step,
    /// The stomp or the charge of a large one: billows of dust, a skirt of it at the ring, cracks and
    /// flying chunks; spray and drops in water.
    Stomp,
    /// A glob of spit bursting: a mist of the spit.
    Splash,
    /// An explosion: the marks and the chunks of a stomp, and a boom heard far off.
    Blast,
}

/// A shock of the ground to mark. Send it and the canvas draws it. A camera may read it for its
/// shake: see [`Quake::shake`].
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Quake {
    /// Where it struck, in render space, on the ground.
    pub at: Vec3,
    /// The unit up of the ground there, in render space.
    pub up: Vec3,
    /// Its reach in metres: how far its dust and its ring spread.
    pub size: f32,
    /// Linear RGB colour of the ground or of the spit.
    pub colour: [f32; 3],
    /// What shook it.
    pub shock: Shock,
    /// A point of the ground under it and the unit up of that ground, in render space: the floor of a
    /// cave chamber, or a slope. The dust rolls on it and fades into it, the cracks lie on it, and the
    /// chunks land on it when it lies under the terrain. With none, the ground is a plane through `at`
    /// across `up`, and the chunks land on the terrain.
    pub ground: Option<(Vec3, Vec3)>,
}

/// Registers the canvas, the effects and the systems that start, age and draw them.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<Quake>()
        .init_resource::<fx::Fx>()
        .add_systems(OnEnter(Screen::Gameplay), canvas::spawn)
        .add_systems(
            Update,
            (
                hear::hits.run_if(on_message::<Hit>),
                hear::evades.run_if(on_message::<Evade>),
                hear::swings.run_if(on_message::<Swing>),
                draw::quakes.run_if(on_message::<Quake>),
                draw::draw.run_if(fx::busy),
            )
                .chain()
                .after(Sight)
                .run_if(playing),
        );
}
