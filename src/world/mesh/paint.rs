//! The paint of a terrain vertex: what the ground at the vertex is, read from the planet, and its
//! colour by height, slope and biome, from the one rule of the lands.
//!
//! The colour is read at the vertex itself, never at a cell centre, and the slope from the smooth
//! normal of the vertex, so two meshes that share a vertex paint it alike and the colour flows across
//! every triangle.

use bevy::prelude::*;

use super::read::{read, scale};
use super::smooth::TERRAIN;
use super::span::Span;
use super::style::{Style, tone};
use super::tune::COARSE;
use crate::world::biome::Locale;
use crate::world::globe::Chart;
use crate::world::lands::Reading;
use crate::world::shapes::srgb;
use crate::world::{Biome, Surface, Terrain};

/// Least half width of a river bed a coarse mesh paints, in cell widths: a vertex this close to a river
/// is painted as its bed, so the river reads as an unbroken line from the air.
const BED_REACH: f32 = 0.6;

/// Half width of the biome border dither band in world units.
const DITHER_REACH: f32 = 12.0;

/// What the ground at one vertex is: its biome and the biome dithered for it across a border, the
/// surface a channel bed puts on it, its height and slope at the fixed scale of the colours where the
/// chart has a globe to read them from, how thick the turf grows, the place, and its stable key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Site {
    /// The biome of the vertex, then the biome dithered for it.
    pub biomes: [Biome; 2],
    /// The surface a channel bed puts on the vertex, where one runs.
    pub bed: Option<Surface>,
    /// Its height and slope read at the fixed scale of a coarse mesh, or nothing on finer meshes.
    pub reading: Option<Reading>,
    /// How thick the turf grows there, where the mesh has no turf of its own to read it from.
    pub cover: Option<f32>,
    /// What the place at the vertex is, which paints its ground, or nothing on the legacy plane.
    pub locale: Option<Locale>,
    /// The key of the vertex, see [`Span::key`], which seeds its tone and its dither.
    pub key: usize,
}

/// Returns the sRGB colour the home planet gives ground at `height` and `slope` in the biome `base`,
/// tinted by the dithered biome `near`.
#[cfg(test)]
pub fn ground(height: f32, slope: f32, base: Biome, near: Biome) -> (f32, f32, f32) {
    let home = crate::world::lands::Lands::of(&crate::universe::PlanetRecord::TEMPERATE);
    home.colour(Reading { height, slope }, [base, near], None, None)
        .0
}

/// Returns the ground at vertex `(i, j)` of `span`, with how thick the turf grows from `cover` when given.
pub fn site(
    terrain: &Terrain,
    span: &Span,
    (i, j): (usize, usize),
    cover: Option<&dyn Fn(Vec2) -> f32>,
) -> Site {
    let at = span.chart(i, j, 0.0);
    let key = span.key(i, j);
    let jitter =
        |salt: usize| (tone(key.wrapping_add(salt), key >> 16, 1) - 1.0) / 0.08 * DITHER_REACH;
    let near = [at, at + Vec2::new(jitter(7919), jitter(104_729)), at];
    let coarse = terrain.chart() != Chart::Flat && scale(span.step()) >= COARSE;
    let glanced = coarse.then(|| terrain.globe().glance(terrain.up(at.x, at.y)));
    let locale = match glanced {
        Some(seen) => terrain.locale_glanced(at, seen),
        None => terrain.locale(at.x, at.y),
    };
    let biomes = match &glanced {
        Some((_, spot)) => terrain.biomes_glanced(near, *spot),
        None => terrain.biomes(near),
    };
    Site {
        biomes: [biomes[0], biomes[1]],
        bed: terrain.bed(at.x, at.y, span.step() * BED_REACH),
        reading: glanced.map(|(height, spot)| Reading::glanced(height, &spot)),
        cover: cover.map(|cover| cover(at)),
        locale,
        key,
    }
}

/// Returns the linear colour of a vertex of `site` drawn at `height` on ground of `slope`, its strata
/// and its surface: the sea where it lies on the floor, else the ground of the lands, grass moved to
/// the mean colour of its carpet as thick as `thick` says, and toned when the style tones. The alpha
/// is laid out as [`TERRAIN`] says.
pub fn paint(
    site: &Site,
    (height, slope): (f32, f32),
    style: &Style,
    thick: Option<f32>,
) -> ([f32; 4], [f32; 4], Surface) {
    if height <= style.floor {
        let [r, g, b] = style.lands.sea_rgb();
        let [r, g, b, _] = srgb(r, g, b);
        return ([r, g, b, TERRAIN + 1.0], [0.0; 4], Surface::Water);
    }
    let reading = read(height, site.reading, || slope);
    let cover =
        |rgb: (f32, f32, f32), surface: Surface| carpet(style, surface, rgb, thick.or(site.cover));
    let place = (site.locale.as_ref(), site.bed);
    let (rgb, surface) = style.lands.colour_with(reading, site.biomes, place, &cover);
    let gain = match style.toned {
        true => tone(site.key, site.key >> 16, 0),
        false => 1.0,
    };
    let [r, g, b, _] = srgb(rgb.0 * gain, rgb.1 * gain, rgb.2 * gain);
    let strata = strata_at(reading, surface, site.locale.as_ref());
    ([r, g, b, TERRAIN], strata, surface)
}

/// Returns the sRGB colour `rgb` of ground of `surface` with grass moved to the mean colour of the
/// carpet of `style`, as thick as `thick` says or as the carpet grows over a wide stretch.
fn carpet(
    style: &Style,
    surface: Surface,
    rgb: (f32, f32, f32),
    thick: Option<f32>,
) -> (f32, f32, f32) {
    match (style.verdure, surface) {
        (Some(verdure), Surface::Grass) => verdure.carpeted(rgb, thick.unwrap_or(verdure.cover)),
        _ => rgb,
    }
}

/// Returns the slope, rise over run, of ground whose unit normal is `normal` against the local `up`.
pub fn slope(normal: Vec3, up: Vec3) -> f32 {
    let cos = normal.dot(up);
    (1.0 - cos * cos).max(0.0).sqrt() / cos.max(0.01)
}

/// Returns the shares of the strata over a vertex at `reading` whose surface is `surface`, at the place
/// `locale`: rock, scree, snow and sand, see [`super::smooth::ATTRIBUTE_STRATA`]. The hook the ground
/// materials fill in; until then every vertex is open ground.
pub fn strata_at(_reading: Reading, _surface: Surface, _locale: Option<&Locale>) -> [f32; 4] {
    [0.0; 4]
}
