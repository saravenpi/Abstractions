//! The planet under the player: terrain, quadtree chunk streaming, props and sea.

mod biome;
mod blades;
mod calendar;
pub mod canopy;
pub mod caves;
mod chunks;
mod colormap;
#[cfg(test)]
pub(crate) mod cpu;
pub mod digs;
mod enter;
mod focus;
mod footing;
pub mod globe;
mod ground;
mod islands;
mod lands;
mod layers;
mod mesh;
mod meter;
pub mod prefetch;
mod propmesh;
mod props;
mod reserve;
pub mod rocks;
mod scatter;
mod schedule;
mod sea;
mod shapes;
mod solids;
mod surface;
mod terrain;
#[cfg(test)]
mod tests_aboard;
#[cfg(test)]
mod tests_enter;
#[cfg(test)]
mod tests_footing;
pub mod trees;
mod underground;
pub mod vox;

pub use biome::{Biome, Blend, Locale, Look, Tract, ground_rgb};
pub use blades::{BladeAssets, BladeMaterial, Cropped, TurfUniform, turf_at};
pub use chunks::{Calm, Chunks, Drawn, Reach, STEPS as RENDER_STEPS, Sited, dither, leaf_arc};
pub use enter::{Resettled, enter_planet};
pub use focus::{Link, spin};
pub use globe::Globe;
pub use ground::{GroundMaterial, NodeMaterial, Solid, SolidGround};
pub use lands::Reading;
pub use layers::{ANIMALS, GROUND, NOT_ANIMALS, is_ground};
pub use meter::{Cost, Meter, STEPS as METER_STEPS};
#[cfg(test)]
pub use propmesh::boulder;
pub use props::{PropAssets, Stone, Timber};
pub use scatter::{Forest, Site, Wood, canopy_shade, forest};
pub use sea::{Liquid, Reflected, wake};
pub use surface::{Lines, Surface};
pub use terrain::Terrain;

use std::sync::Arc;

use bevy::prelude::*;

use enter::arrive;

use crate::home::Base;
use crate::saves::{ActiveWorld, WorldSave};
use crate::screens::Screen;
use crate::space::{Anchor, Location, Travel};
use crate::universe::{BodyId, HOME_RULE, Universe};

/// Height of the sea surface in world units.
pub const SEA_LEVEL: f32 = 0.0;

/// Width of one square terrain chunk in world units.
pub const CHUNK_SIZE: f32 = 64.0;

/// Seed of the world to generate, inserted by the new game menu before `Screen::Loading`.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldSeed(pub u64);

/// Where the player spawns, inserted by the world when entering `Screen::Loading`.
///
/// A resumed world uses its saved body position.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct SpawnPoint(pub Vec3);

/// Whether the chunks around the spawn point have meshes and colliders.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WorldReady(pub bool);

/// Chunks stream in around the entity carrying this component.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct StreamAnchor;

/// The planet the world streams: the one the player stands on or flies around.
#[derive(Resource, Clone)]
pub struct Planet {
    /// Which planet of the universe this is.
    pub body: BodyId,
    /// Its ground.
    pub globe: Arc<Globe>,
    /// Seconds for one turn around its +Y axis.
    pub day_seconds: f64,
}

/// Returns the view of the cube face that holds the spot `save` was taken at, rooted near it, or
/// `north` when there is no such spot.
fn saved_view(north: &Terrain, save: Option<&WorldSave>) -> Terrain {
    let globe = north.globe();
    let place = save.and_then(|save| save.place);
    let Some(at) = place.and_then(|place| place.position(globe.radius())) else {
        return north.clone();
    };
    Terrain::near(globe, at)
}

/// Returns the terrain view and chart position a world starts at (saved spot, or home base).
fn start(north: &Terrain, save: Option<&WorldSave>) -> (Terrain, Vec3) {
    if let Some(save) = save.filter(|save| save.place.is_some()) {
        let view = saved_view(north, Some(save));
        return chunks::rehome(&view, save.spawn(&view));
    }
    let globe = north.globe();
    let at = Base::landing(globe);
    let view = Terrain::near(globe, at);
    let spawn = view.locate(at);
    (view, spawn)
}

/// Builds the universe, starting planet, terrain view, spawn point, anchor and readiness flag.
/// A new game starts at the home base; a resumed save starts at its saved spot if valid.
fn begin_world(
    mut commands: Commands,
    seed: Option<Res<WorldSeed>>,
    mut active: Option<ResMut<ActiveWorld>>,
) {
    let rule = active
        .as_ref()
        .map_or(HOME_RULE, |active| active.0.save.home);
    let universe = Universe::under(seed.map_or(0, |s| s.0), rule);
    let (body, north) = arrive(&mut commands, &universe, active.as_mut());
    let save = active.as_ref().map(|active| &active.0.save);
    let (terrain, spawn) = start(&north, save);
    commands.insert_resource(SpawnPoint(spawn));
    commands.insert_resource(Anchor::surface(body, &terrain, spawn));
    commands.insert_resource(Location {
        body,
        travel: Travel::OnFoot,
    });
    commands.insert_resource(universe);
    commands.insert_resource(terrain);
    commands.insert_resource(WorldReady(false));
}

/// Drops the world resources and pending chunk work.
fn end_world(mut commands: Commands, mut chunks: ResMut<chunks::Chunks>) {
    chunks.clear();
    commands.remove_resource::<Terrain>();
    commands.remove_resource::<Planet>();
    commands.remove_resource::<SpawnPoint>();
    commands.remove_resource::<WorldReady>();
    commands.remove_resource::<Resettled>();
    commands.remove_resource::<Universe>();
    commands.remove_resource::<Anchor>();
    commands.remove_resource::<Location>();
}

/// Run condition: the planet exists and the player is loading or playing.
fn streaming(
    screen: Res<State<Screen>>,
    terrain: Option<Res<Terrain>>,
    planet: Option<Res<Planet>>,
) -> bool {
    terrain.is_some()
        && planet.is_some()
        && matches!(screen.get(), Screen::Loading | Screen::Gameplay)
}

/// Registers the world systems.
pub(super) fn plugin(app: &mut App) {
    schedule::resources(app);
    schedule::loading(app);
    schedule::stores(app);
    app.add_plugins((
        ground::plugin,
        blades::plugin,
        caves::plugin,
        caves::flora::plugin,
        underground::plugin,
        vox::plugin,
    ));
    schedule::stream_systems(app);
    chunks::near_looks(app);
    schedule::edits(app);
}
