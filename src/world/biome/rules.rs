//! Tract rules: the weight each tract has at a place, from the soft shares of the biomes and the fields of
//! the locale, in the manner of the multi-noise biomes of Minecraft, <https://minecraft.wiki/w/World_generation>,
//! with physical fields in place of noise: each tract is near where its climate and ground are.

use super::Biome;
use super::blend::Blend;
use super::families::kinds;
use super::locale::Locale;
use super::tract::{COUNT, Tract};
use super::tune::{CONE, LOWLAND};
use super::worlds::{airless, desert, ice, lava};
use crate::universe::PlanetClass;
use crate::world::islands::smooth;

/// The weight of each tract, in the order of [`Tract::ALL`].
pub(super) type Weights = [f32; COUNT];

/// Inland measure under which a wet tropical lowland is a mangrove rather than a marsh.
const TIDE_REACH: f32 = 0.3;

/// Adds `weight`, at least 0, to `tract`.
pub(super) fn add(weights: &mut Weights, tract: Tract, weight: f32) {
    weights[tract as usize] += weight.max(0.0);
}

/// Gives `tract` the share `share` of the place, the other tracts keeping the rest in their proportions.
fn over(weights: &mut Weights, tract: Tract, share: f32) {
    let share = share.clamp(0.0, 1.0);
    let sum: f32 = weights.iter().sum();
    for weight in weights.iter_mut() {
        *weight *= 1.0 - share;
    }
    weights[tract as usize] += share * sum.max(f32::MIN_POSITIVE);
}

/// Returns the blend of tracts of the place `locale` on a planet of `class`, the biomes holding the soft
/// `shares` there in the order of [`Biome::ALL`], with the height of a volcano there as a share of the
/// highest mountains and the depth of an impact basin there in metres, in `marks`.
pub fn weigh(class: PlanetClass, locale: &Locale, shares: [f32; 6], marks: [f32; 2]) -> Blend {
    let mut weights = [0.0; COUNT];
    let volcano = smooth(CONE.0, CONE.1, marks[0]);
    let fallback = match class {
        PlanetClass::Ocean | PlanetClass::Island => living(&mut weights, locale, shares),
        PlanetClass::Desert => desert(&mut weights, locale),
        PlanetClass::Ice => ice(&mut weights, locale),
        PlanetClass::Lava => lava(&mut weights, locale, volcano),
        PlanetClass::Barren => airless(&mut weights, locale, marks[1]),
        PlanetClass::GasGiant => Tract::CloudDeck,
    };
    if matches!(
        class,
        PlanetClass::Ocean | PlanetClass::Island | PlanetClass::Desert
    ) {
        over(&mut weights, Tract::Volcano, volcano);
    }
    Blend::of(&weights, fallback)
}

/// Adds the weights of a world of seas and islands: the tracts of each biome by its share, the wet
/// lowlands, marsh or mangrove, and the alpine meadow above the tree line. Returns the tract of a place
/// that weighs nothing.
fn living(weights: &mut Weights, locale: &Locale, shares: [f32; 6]) -> Tract {
    for (family, share) in Biome::ALL.into_iter().zip(shares) {
        for (tract, weight) in kinds(family, locale) {
            add(weights, tract, share * weight);
        }
    }
    let wet = smooth(LOWLAND.0, LOWLAND.1, locale.height)
        * smooth(0.04, 0.01, locale.slope)
        * smooth(0.5, 1.0, locale.moisture)
        * f32::from(u8::from(locale.sea));
    let tropical = shares[5];
    let tide = smooth(TIDE_REACH, 0.0, locale.inland);
    add(weights, Tract::Marsh, 1.5 * wet * (1.0 - tropical * tide));
    add(weights, Tract::Mangrove, 1.5 * wet * tropical * tide);
    let lines = locale.lines;
    let alpine = smooth(
        lines.tree - lines.band,
        lines.tree + lines.band,
        locale.height,
    ) * smooth(0.0, lines.band, lines.tree)
        * smooth(0.1, 0.3, locale.moisture);
    over(weights, Tract::AlpineMeadow, alpine);
    Tract::Grassland
}
