//! The colour of the disc of a body, on the diagram and in the list: a planet or a moon takes
//! the colour its class shows from afar, its land and its sea mixed by how much of it is under
//! liquid, and a star the colour of its light. A body whose record is not known has none.

use bevy::prelude::*;

use crate::computer::Target;
use crate::universe::{PlanetRecord, PlanetSpec, Universe};

/// The least the strongest channel of a disc is, in linear light, so that a dark world still
/// reads on the dark panel.
pub const FLOOR: f32 = 0.35;

/// Returns the linear colour `color` as a colour of the interface, raised so that its
/// strongest channel is at least [`FLOOR`] with its hue kept. Black becomes a grey.
pub fn lit(color: Vec3) -> Color {
    let peak = color.max_element();
    let shown = match peak > 0.0 {
        true => color * (peak.max(FLOOR) / peak),
        false => Vec3::splat(FLOOR),
    };
    Color::linear_rgb(shown.x, shown.y, shown.z)
}

/// Returns the colour of a planet or a moon of `record`: the land of its class and its sea,
/// mixed by the share of its surface under liquid, as it shows from afar.
pub fn world(record: &PlanetRecord) -> Color {
    let look = record.class.look();
    let wet = (record.ocean as f32).clamp(0.0, 1.0);
    lit(look.land.lerp(look.sea, wet))
}

/// Returns the colour of the disc of `target`: that of `known`, its record, for a planet or a
/// moon, and the light of the star for a star when `universe` is given. Nothing for a body
/// whose record is not known and for a galaxy.
pub fn of(
    target: Target,
    known: Option<&PlanetSpec>,
    universe: Option<&Universe>,
) -> Option<Color> {
    match target {
        Target::Body(_) => known.map(|planet| world(&planet.record)),
        Target::Star(id) => universe?.star(id).map(|star| lit(star.color)),
        Target::Galaxy(_) => None,
    }
}

#[cfg(test)]
#[path = "paint_tests.rs"]
mod tests;
