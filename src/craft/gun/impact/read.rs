//! What a round struck, read from the world where it stopped: the collider it met, named by a short
//! ray, the cover of the ground there, the sea, and the blood of an animal.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::Struck;
use super::tune::{HIDE, ON_GROUND, PAST, STONE};
use crate::craft::gun::ballistics::TraceWorld;
use crate::fauna::ground_colour;
use crate::space::{Anchor, altitude, up};
use crate::world::{NOT_ANIMALS, Surface, Terrain};

/// Returns the collider a round flying from `from` met at `at`, leaving out the body `own`.
fn body(world: &TraceWorld, (from, at): (Vec3, Vec3), own: Entity) -> Option<Entity> {
    let way = Dir3::new(at - from).ok()?;
    let filter = SpatialQueryFilter::from_mask(NOT_ANIMALS).with_excluded_entities([own]);
    let reach = from.distance(at) + PAST;
    world
        .world
        .cast_ray(from, way, reach, true, &filter)
        .map(|hit| hit.entity)
}

/// Returns true when `at` lies within [`ON_GROUND`] of the ground of `terrain`.
fn grounded((anchor, terrain): (&Anchor, &Terrain), at: Vec3) -> bool {
    let chart = terrain.locate(anchor.to_frame(at));
    (chart.y - terrain.height(chart.x, chart.z)).abs() < ON_GROUND
}

/// Returns what covers the ground at `at` and where its impact shows: the water of the sea over it
/// when it lies under the sea level, the water of a pond or a river, bare rock and reef, else soil in
/// the colour of the ground there.
fn ground((anchor, terrain): (&Anchor, &Terrain), at: Vec3) -> (Struck, Vec3) {
    let globe = terrain.globe();
    let (high, sea) = (altitude(anchor, globe, at), globe.sea_level());
    if high < sea {
        return (Struck::Water, at + up(anchor, at) * (sea - high));
    }
    let chart = terrain.locate(anchor.to_frame(at));
    let colour = ground_colour(terrain, anchor.to_frame(at));
    let struck = match terrain.surface(chart.x, chart.z) {
        Surface::Water | Surface::Shallows | Surface::Pond | Surface::River => Struck::Water,
        Surface::Rock | Surface::Reef => Struck::Rock(colour),
        Surface::Sand | Surface::Grass | Surface::Snow => Struck::Soil(colour),
    };
    (struck, at)
}

/// Returns where the impact of a round flying from `from` that met a solid at `at` with `normal`
/// shows, that normal, and what the solid is: a trunk is wood, a stone is rock, a collider on the
/// ground or the drawn ground is that ground, anything else is built and is metal. The body `own`
/// that fired it is left out.
pub fn solid(
    world: &TraceWorld,
    (from, at, normal): (Vec3, Vec3, Vec3),
    own: Entity,
) -> (Vec3, Vec3, Struck) {
    let (struck, at) = classify(world, (from, at), own);
    (at, normal, struck)
}

/// Returns what a round flying from `from` struck at `at`, a solid that is not `own`, and where its
/// impact shows: on the water over the ground for water.
fn classify(world: &TraceWorld, (from, at): (Vec3, Vec3), own: Entity) -> (Struck, Vec3) {
    let hit = body(world, (from, at), own);
    if hit.is_some_and(|e| world.timber.contains(e)) {
        return (Struck::Wood, at);
    }
    if hit.is_some_and(|e| world.stones.contains(e)) {
        return (Struck::Rock(STONE), at);
    }
    let land = world
        .land
        .0
        .as_deref()
        .zip(world.land.1.as_ref().map(|land| land.solid().terrain()));
    match land {
        Some(land) if hit.is_none() || grounded(land, at) => ground(land, at),
        Some(_) => (Struck::Metal, at),
        None if hit.is_some() => (Struck::Metal, at),
        None => (Struck::Rock(STONE), at),
    }
}

/// Returns what a round shows on the animal `victim`: the blood of its species when blood is shown,
/// else a dull dust of hide.
pub fn flesh(world: &TraceWorld, victim: Entity) -> Struck {
    let shown = world.settings.as_deref().is_none_or(|s| s.gameplay.blood);
    let beast = world.beasts.get(victim).ok();
    let blood = beast
        .zip(world.land.1.as_ref().map(|land| land.solid().terrain()))
        .and_then(|(beast, terrain)| {
            let life = terrain.globe().life()?;
            let species = life.species.get(usize::from(beast.index))?;
            crate::life::blood::species(life, species)
        });
    let colour = blood.filter(|_| shown).map(|b| b.drop(true));
    Struck::Flesh(colour.unwrap_or(HIDE))
}
