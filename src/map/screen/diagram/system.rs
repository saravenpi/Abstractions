//! Where the diagram of a system draws each body: a flat picture seen from above, not to
//! scale. The star is in the middle, each planet on its own ring at the bearing it really
//! has, the rings evenly apart in the order of the orbits, and the moons in a row under their
//! planet.

use bevy::prelude::*;

use crate::computer::{Line, Target, flat, host, is_moon};
use crate::universe::{PlanetClass, PlanetSpec};

/// Radius of the room kept around the star, in chart units from 0 to 1.
pub const STAR_ROOM: f32 = 0.14;

/// Radius of the ring of the outermost planet.
pub const RIM: f32 = 0.84;

/// How far under its planet the row of moons is drawn.
pub const MOON_DROP: f32 = 0.09;

/// Space between two moons of a row.
pub const MOON_PITCH: f32 = 0.06;

/// Width in pixels of the disc of a star on its system diagram.
pub const STAR: f32 = 28.0;

/// Width in pixels of the disc of a gas giant.
pub const GIANT: f32 = 24.0;

/// Width in pixels of the disc of a planet with ground of a middle size, and of one whose
/// record is not known.
pub const PLANET: f32 = 16.0;

/// Width in pixels of the disc of a small planet with ground.
pub const SMALL: f32 = 12.0;

/// Width in pixels of the disc of a large planet with ground.
pub const LARGE: f32 = 20.0;

/// Radius in metres under which a planet is drawn small, and from which it is drawn large.
pub const SIZES: (f64, f64) = (4.0e6, 1.0e7);

/// Width in pixels of the disc of a moon.
pub const MOON: f32 = 8.0;

/// Width in pixels of the disc of a star or a galaxy on a chart of far things.
pub const FAR: f32 = 10.0;

/// Returns the width in pixels of the disc of a planet with ground `radius` metres in radius,
/// in three steps, the middle one when the radius is not known.
pub fn solid(radius: Option<f64>) -> f32 {
    match radius {
        Some(radius) if radius < SIZES.0 => SMALL,
        Some(radius) if radius >= SIZES.1 => LARGE,
        _ => PLANET,
    }
}

/// Returns the width in pixels of the disc of `target`, in steps and not to scale: a star, a
/// gas giant, a planet with ground by its radius, a moon. `world` is its record when it is
/// known, and `system` is true on a system diagram.
pub fn disc(target: Target, world: Option<&PlanetSpec>, system: bool) -> f32 {
    let giant = world.is_some_and(|world| world.record.class == PlanetClass::GasGiant);
    match (target, system) {
        (Target::Star(_), true) => STAR,
        (Target::Body(id), _) if id.is_moon() => MOON,
        (Target::Body(_), _) if giant => GIANT,
        (Target::Body(_), _) => solid(world.map(|world| world.radius)),
        _ => FAR,
    }
}

/// Returns the radius of the ring of the planet that ranks `rank` outward among `count`.
pub fn ring(rank: usize, count: usize) -> f32 {
    let share = (rank + 1) as f32 / count.max(1) as f32;
    STAR_ROOM + (RIM - STAR_ROOM) * share
}

/// Returns the rows of the planets of `lines` with their offset from the star, flat, in
/// metres, the closest to the star first.
fn planets(lines: &[Line]) -> Vec<(usize, Vec2)> {
    let star = lines
        .iter()
        .find(|line| matches!(line.target, Target::Star(_)));
    let Some(origin) = star.or(lines.first()).map(|line| line.at) else {
        return Vec::new();
    };
    let planet = |line: &&Line| matches!(line.target, Target::Body(_)) && !is_moon(line.target);
    let mut found: Vec<(usize, Vec2)> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| planet(line))
        .map(|(index, line)| (index, flat(line.at - origin)))
        .collect();
    found.sort_by(|a, b| a.1.length().total_cmp(&b.1.length()));
    found
}

/// Returns where the moon of row `index` is drawn under its planet at `planet`, the row of
/// which is `home`: the moons of one planet stand in a row, centred under it.
fn moon(lines: &[Line], (index, home): (usize, usize), planet: Vec2) -> Vec2 {
    let siblings = (0..lines.len()).filter(|moon| host(lines, *moon) == Some(home));
    let ranks: Vec<usize> = siblings.collect();
    let rank = ranks.iter().position(|moon| *moon == index).unwrap_or(0);
    let across = rank as f32 - 0.5 * (ranks.len() as f32 - 1.0);
    planet + Vec2::new(across * MOON_PITCH, -MOON_DROP)
}

/// Returns where each row of the system chart `lines` is drawn, from -1 to 1 on both axes
/// with north up: the star in the middle, each planet on its ring and each moon under its
/// planet.
pub fn layout(lines: &[Line]) -> Vec<Vec2> {
    let ranked = planets(lines);
    let mut spots = vec![Vec2::ZERO; lines.len()];
    for (rank, (index, offset)) in ranked.iter().enumerate() {
        let bearing = offset.try_normalize().unwrap_or(Vec2::X);
        spots[*index] = bearing * ring(rank, ranked.len());
    }
    for index in 0..lines.len() {
        if let Some(home) = host(lines, index) {
            spots[index] = moon(lines, (index, home), spots[home]);
        }
    }
    spots
}

#[cfg(test)]
#[path = "system_tests.rs"]
pub(super) mod tests;
