//! The material of a star, and of a planet seen from afar before its surface is baked: the land
//! and the sea of its class, mixed by the share of its surface under liquid and moved a little by
//! its seed, or the bands of a giant.

use bevy::prelude::*;

use super::bake::shell_radius;
use super::giant::Giant;
use super::material::{BodyMaterial, BodyUniform};
use super::veil::top;
use crate::universe::{PlanetRecord, PlanetSpec, StarSpec};

/// Brightness of a star against plain white, enough for bloom to catch it.
const STAR_GAIN: f32 = 9.0;

/// How far the seed of a planet moves its share of sea seen from afar, up or down.
const SEA_SWING: f32 = 0.06;

/// How far the seed of a planet moves its brightness seen from afar, up or down.
const SHADE_SWING: f32 = 0.1;

/// Light a glowing sea sends out by itself, against the glow of its class.
const EMBER: f32 = 0.3;

/// Least share of a glowing world that shines from afar: the cracks glow where no pool shows.
const EMBER_FLOOR: f32 = 0.15;

/// A planet seen from afar, in linear colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Far {
    /// Colour of the surface under full light.
    pub color: Vec3,
    /// Light the surface gives off by itself, which the night side keeps.
    pub ember: Vec3,
}

/// Returns two shares from 0 to 1 drawn from the seed of a planet.
pub(super) fn shares(seed: u64) -> (f32, f32) {
    let mixed = (seed ^ (seed >> 29)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let unit = |bits: u64| (bits & 0xFFF) as f32 / 4096.0;
    (unit(mixed >> 52), unit(mixed >> 40))
}

/// Returns how a planet shows from afar: the land and the sea of its class mixed by the share of
/// its surface under liquid, and the glow of a molten sea. The seed moves the mix and the
/// brightness a little, so two planets of one class are not twins.
pub fn far(record: &PlanetRecord, seed: u64) -> Far {
    let look = record.class.look();
    let (wet, shade) = shares(seed);
    let sea = (record.ocean as f32 + SEA_SWING * (2.0 * wet - 1.0)).clamp(0.0, 1.0);
    let bright = 1.0 + SHADE_SWING * (2.0 * shade - 1.0);
    Far {
        color: look.land.lerp(look.sea, sea) * bright,
        ember: look.sea * (look.glow * EMBER * sea.max(EMBER_FLOOR)),
    }
}

impl BodyMaterial {
    /// Builds the material of a star, glowing in its own colour.
    pub fn star(star: &StarSpec) -> Self {
        Self {
            body: BodyUniform {
                color: star.color.extend(STAR_GAIN),
                ..default()
            },
            cover: None,
            surface: None,
            relief: None,
            place: default(),
            season: default(),
            veil: false,
            top: 0.0,
        }
    }

    /// Builds the material of a planet or moon, which shows only its own glow until it is lit.
    ///
    /// A gas giant shows its bands and its storm instead of land and sea; ringed planets carry
    /// the size of their rings, whose shadow falls on them.
    pub fn planet(planet: &PlanetSpec) -> Self {
        let far = far(&planet.record, planet.seed);
        let giant = Giant::of(&planet.record, planet.seed);
        let rings = planet.rings.map_or(Vec4::ZERO, |rings| {
            let (inner, outer) = (rings.inner / planet.radius, rings.outer / planet.radius);
            Vec4::new(inner as f32, outer as f32, rings.density, 0.0)
        });
        Self {
            body: BodyUniform {
                color: giant.map_or(far.color, |giant| giant.first).extend(0.0),
                light: Vec4::ZERO,
                ember: far.ember.extend(0.0),
                axis: Vec4::new(0.0, 1.0, 0.0, giant.map_or(0.0, |giant| giant.bands)),
                tone: giant.map_or(Vec4::ZERO, |giant| giant.second.extend(giant.phase)),
                storm: giant.map_or(Vec4::ZERO, |giant| giant.spot.as_vec3().extend(giant.size)),
                spot: giant.map_or(Vec4::ZERO, |giant| giant.storm.extend(0.0)),
                rings,
                veil: Vec4::new(1.0, 0.0, 0.0, 1.0),
                ..default()
            },
            cover: None,
            surface: None,
            relief: None,
            place: default(),
            season: default(),
            veil: false,
            top: top(planet.radius, 0.0, shell_radius(planet)),
        }
    }
}
