//! The home base on the home planet: the habitat the robot lives in, its yard, the station and the
//! landing pad.
//!
//! [`Base`] says where it is. The rest draws it once per world, spawns it while the player is
//! near it on the home planet, and gives it a little life.

mod base;
mod berth;
mod bevel;
mod block;
mod cables;
mod cast;
mod choose;
mod door;
mod draft;
mod far;
mod fixture;
mod found;
mod glow;
mod ground;
mod habitat;
mod hull;
mod lights;
mod lot;
mod models;
mod pad;
mod paint;
mod parts;
mod path;
mod plan;
mod props;
mod rise;
mod rooms;
mod shapes;
mod site;
mod soup;
mod spawn;
mod station;
mod tune;
mod walls;
mod works;
mod yard;

#[cfg(test)]
mod cover;
#[cfg(test)]
mod stage;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_app;
#[cfg(test)]
mod tests_berth;
#[cfg(test)]
mod tests_cover;
#[cfg(test)]
mod tests_door;
#[cfg(test)]
mod tests_found;
#[cfg(test)]
mod tests_ground;
#[cfg(test)]
mod tests_home;
#[cfg(test)]
mod tests_live;
#[cfg(test)]
mod tests_look;
#[cfg(test)]
mod tests_models;
#[cfg(test)]
mod tests_pane;
#[cfg(test)]
mod tests_paths;
#[cfg(test)]
mod tests_points;
#[cfg(test)]
mod tests_rooms;
#[cfg(test)]
mod tests_solid;
#[cfg(test)]
mod tests_sun;
#[cfg(test)]
mod tests_tract;

pub use base::Base;
pub use door::Door;
#[cfg(test)]
pub use door::{LEAF, OPENING, SLIDE};
pub use fixture::Fixture;
pub use rooms::Bay;
pub use tune::{FOOTPRINT, PAD_HALF, PAD_LIFT};
pub use walls::{HALL, Walls};
pub use works::Works;

use bevy::prelude::*;

use crate::render::Warm;
use crate::screens::Screen;
use crate::universe::Universe;

/// Forgets the base of the world that ended, with any work still running for it, and shuts its door.
fn forget(mut commands: Commands, mut works: ResMut<works::Works>) {
    *works = works::Works::default();
    commands.remove_resource::<Base>();
    commands.insert_resource(Door::default());
    commands.insert_resource(Bay::default());
}

/// Run condition: a world exists and its base is not known yet.
fn unfound(universe: Option<Res<Universe>>, base: Option<Res<Base>>) -> bool {
    universe.is_some() && base.is_none()
}

/// Run condition: the base is found and its parts are built, which takes a frame or more after it
/// is found, so it stands with its solid boxes wherever the player is near it. A new game waits for
/// it before play: the robot wakes on the floor of the habitat.
pub fn built(base: Option<Res<Base>>, works: Option<Res<works::Works>>) -> bool {
    base.is_some() && works.is_some_and(|works| works.kit.is_some())
}

/// Run condition: not on the home planet, or the home base is found and built.
pub fn ready(
    planet: Option<Res<crate::world::Planet>>,
    universe: Option<Res<Universe>>,
    base: Option<Res<Base>>,
    works: Option<Res<works::Works>>,
) -> bool {
    let on_home = planet
        .zip(universe)
        .is_some_and(|(p, u)| p.body == u.home());
    !on_home || built(base, works)
}

/// Run condition: the base is known and spawned.
fn raised(base: Option<Res<Base>>, homes: Query<(), With<spawn::Home>>) -> bool {
    base.is_some() && !homes.is_empty()
}

/// Registers the systems that find, build, spawn and light the base.
fn systems(app: &mut App) {
    app.init_resource::<works::Works>()
        .init_resource::<Door>()
        .init_resource::<Bay>();
    app.add_systems(
        Update,
        (
            works::locate.run_if(unfound),
            (works::prepare, spawn::tend)
                .chain()
                .run_if(resource_exists::<Base>),
            (
                lights::notice,
                lights::glow,
                lights::beacon,
                lights::inside,
                door::slide,
            )
                .chain()
                .run_if(raised),
            models::fit_props.run_if(
                any_with_component::<models::FitProp>.and_then(resource_exists::<Assets<Mesh>>),
            ),
            (
                far::raise.run_if(resource_exists::<Base>),
                far::shine.run_if(any_with_component::<far::Dot>),
            )
                .chain(),
        ),
    );
}

/// Registers the home base systems.
pub(super) fn plugin(app: &mut App) {
    hull::plugin(app);
    systems(app);
    app.add_systems(OnEnter(Screen::Title), forget)
        .add_systems(Startup, works::warm.run_if(resource_exists::<Warm>));
}
