//! Rocks and comets in the sky: the rocks of the belt near the camera at their true place and
//! size, and the comets of the system with their coma, jets and both tails.
//!
//! Nothing here is decoration. Every rock drawn is a rock of [`crate::universe::Belt`] found by
//! a query around the camera, from 10 m up, the nearest first, and every tail is the curve its
//! comet's grains and ions follow. A rock too small to cover a pixel is drawn as a dot only when
//! it is as bright as a star the eye could see. The belt as a whole is not drawn: its light is
//! far too faint for the eye.

mod comets;
mod cull;
mod form;
mod glow;
mod jets;
mod look;
mod material;
mod nucleus;
mod rocks;
mod tails;
mod tune;

#[cfg(test)]
mod tests_comets;
#[cfg(test)]
mod tests_rocks;
#[cfg(test)]
mod tests_shape;
#[cfg(test)]
mod tests_tails;

use bevy::asset::embedded_asset;
use bevy::math::DVec3;
use bevy::pbr::MaterialPlugin;
use bevy::prelude::*;

use super::vantage::{LocalSystem, Scene};
use crate::universe::{Belt, Comet, Probe, Sweep, comets as comet_orbits};
use glow::CometMaterial;
use material::RockMaterial;
use tune::{ASK_EVERY, ASK_MOVE, ROCK_REACH};

/// The small bodies of the current system and the rocks last found near the camera.
#[derive(Resource, Debug, Default)]
pub struct Field {
    /// The belts of the current system, none outside a world.
    belt: Option<Belt>,
    /// The comets of the current system.
    comets: Vec<Comet>,
    /// The work space of the rock query and the rocks it found.
    sweep: Sweep,
    /// Cached spin axes, periods and shapes for the nearest [`tune::MOST_ROCKS`] rocks.
    spins: Vec<rocks::RockSpin>,
    /// Where the camera was, in metres from the star, and the universe time, at the last query.
    asked: Option<(DVec3, f64)>,
}

/// Reads the belts and comets of the system the camera entered.
fn read(local: Res<LocalSystem>, mut field: ResMut<Field>) {
    let system = local.0.as_ref().map(|near| &near.system);
    *field = Field {
        belt: system.map(Belt::of),
        comets: system.map(comet_orbits::of).unwrap_or_default(),
        ..Field::default()
    };
}

/// Asks the belt for its rocks within [`ROCK_REACH`] of the camera, once every [`ASK_EVERY`]
/// seconds or once the camera moved a [`ASK_MOVE`] share of that reach, and puts the nearest
/// first, since only the first [`tune::MOST_ROCKS`] are drawn.
fn ask(scene: Scene, mut field: ResMut<Field>) {
    let (eye, now) = (scene.vantage.observer.eye, scene.clock.seconds);
    let due = field.asked.is_none_or(|(at, then)| {
        (now - then).abs() >= ASK_EVERY || at.distance(eye) >= ASK_MOVE * ROCK_REACH
    });
    if !due {
        return;
    }
    let Field {
        belt, sweep, spins, ..
    } = &mut *field;
    if let Some(belt) = belt.as_ref() {
        belt.near(&Probe::new(eye, ROCK_REACH, now), 0.0, sweep);
        sweep
            .found
            .sort_by_cached_key(|rock| rock.orbit.position(now).distance_squared(eye).to_bits());
        spins.clear();
        spins.extend(
            sweep
                .found
                .iter()
                .take(tune::MOST_ROCKS)
                .map(rocks::spin_of),
        );
    }
    field.asked = Some((eye, now));
}

/// Run condition: the camera is in a star system.
fn in_system(local: Res<LocalSystem>) -> bool {
    local.0.is_some()
}

/// Registers the field, the rocks and the comets. They follow the bodies: placed after the sun
/// tracked the camera.
pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "comet.wesl");
    embedded_asset!(app, "rock.wesl");
    app.init_resource::<Field>()
        .add_plugins((
            MaterialPlugin::<CometMaterial>::default(),
            MaterialPlugin::<RockMaterial>::default(),
        ))
        .add_systems(
            PostUpdate,
            (
                (read, rocks::spawn, comets::spawn)
                    .chain()
                    .run_if(resource_changed::<LocalSystem>),
                (ask, rocks::place, comets::shape, comets::place)
                    .chain()
                    .run_if(in_system),
            )
                .chain()
                .after(super::sun::track),
        );
}
