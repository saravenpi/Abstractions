//! Strata: what lies over the open ground of a known place, each with a share from 0 to 1. Bare rock
//! comes out on steep ground and above the rock line, scree lies at its angle of repose under crags, snow
//! lasts above the snow line on ground flat enough to hold it, and the sea soaks the foot of a beach.
//!
//! Every share is a smooth function of the height and the slope, read at the scale of the reader, so a
//! rock or snow line is a gradient that follows the ledges and the faces of the ground and never a
//! straight edge at one height. The surface of the place stays the hard one of the lands: plants,
//! footsteps and turf still follow it.

use bevy::math::Vec3;

use super::Lands;
use super::colour::{Carpet, Reading};
use super::tune::{
    CRAG, FADE, FADE_LEAST, HOLD, MASS, REPOSE, ROCK_ANGLE, ROCK_BAND, SCREE_LIGHT, SCREE_SAND,
    SHED, SHED_SLOPE, SOAK, SOAK_DARK,
};
use crate::universe::PlanetClass;
use crate::world::SEA_LEVEL;
use crate::world::biome::{Biome, Locale};
use crate::world::islands::smooth;
use crate::world::surface::{Lines, Surface};

/// The layers over the open ground of one place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strata {
    /// What the open ground would be if it were flat and under the rock line: grass or sand.
    pub open: Surface,
    /// Share of scree: broken rock lying at its angle of repose under crags.
    pub scree: f32,
    /// Share of bare rock, from the slope and from the rock line.
    pub rock: f32,
    /// Share of snow that lasts the year round.
    pub snow: f32,
    /// Share of ground the sea soaks, at the foot of a beach.
    pub wet: f32,
}

/// Returns the share from 0 to 1 of rock in ground rising `slope`: a smooth step over [`ROCK_BAND`]
/// degrees around [`ROCK_ANGLE`].
pub fn rock_share(slope: f32) -> f32 {
    let degrees = slope.atan().to_degrees();
    let t = ((degrees - (ROCK_ANGLE - ROCK_BAND / 2.0)) / ROCK_BAND).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Returns the share of lasting snow at `height` metres on ground rising `slope`, under the snow line
/// `line` faded over `band` metres: the line drops on flat ground and rises on steep ground, and no snow
/// holds on a face.
fn snow_share(height: f32, slope: f32, line: f32, band: f32) -> f32 {
    let lying = height + band * SHED * (0.5 - smooth(SHED_SLOPE.0, SHED_SLOPE.1, slope));
    smooth(line - band, line + band, lying) * smooth(HOLD.1, HOLD.0, slope)
}

/// Returns the share of scree on ground at `height` rising `slope` under the rock line `line` faded over
/// `band` metres, at a place whose ground rises `crag` over a region grid step: loose stone at its angle
/// of repose, near the rock line or under nearby cliffs.
fn scree_share(height: f32, slope: f32, (line, band): (f32, f32), crag: f32) -> f32 {
    let repose = smooth(REPOSE[0], REPOSE[1], slope) * smooth(REPOSE[3], REPOSE[2], slope);
    let rocky = smooth(line - 2.0 * band, line, height).max(smooth(CRAG.0, CRAG.1, crag));
    repose * rocky
}

impl Lands {
    /// Returns true when snow can last on the land of the class: on a world of seas and islands and on an
    /// ice world. The hot classes have rock where the snow would lie.
    pub fn snows(self) -> bool {
        matches!(
            self.class,
            PlanetClass::Ocean | PlanetClass::Island | PlanetClass::Ice
        )
    }

    /// Returns the strata of ground at `reading` whose hard surface is `surface`, at the place `locale` of
    /// the biome `base` under `lines`, or nothing where the ground is a floor under the sea or no land
    /// surface covers it: a bed, water or a pond keeps its own colour.
    pub(super) fn strata(
        self,
        reading: Reading,
        surface: Surface,
        (locale, base, lines): (&Locale, Biome, Lines),
    ) -> Option<Strata> {
        let land = matches!(
            surface,
            Surface::Grass | Surface::Sand | Surface::Rock | Surface::Snow
        );
        let Reading { height, slope } = reading;
        if !land || (self.has_sea() && height <= SEA_LEVEL) {
            return None;
        }
        let band = (lines.band * FADE).max(FADE_LEAST);
        let open_lines = Lines {
            rock: f32::INFINITY,
            snow: f32::INFINITY,
            ..lines
        };
        let rock = rock_share(slope).max(smooth(lines.rock - band, lines.rock + band, height));
        let snows = f32::from(u8::from(self.snows()));
        let soaks = f32::from(u8::from(self.has_sea() && self.watery()));
        Some(Strata {
            open: self.surface_under(height, 0.0, base, open_lines),
            scree: scree_share(height, slope, (lines.rock, band), locale.slope) * (1.0 - rock),
            rock,
            snow: snows * snow_share(height, slope, lines.snow, band),
            wet: soaks * smooth(SOAK, 0.0, height - SEA_LEVEL),
        })
    }

    /// Returns the sRGB colour of `strata` at the place `locale`, `height` metres above the sea, in the
    /// biome `biome`: the open ground with `carpet` laid over it, then scree, rock and snow by their shares,
    /// darkened where the sea soaks it and lightened or darkened a little by the slow character of the place.
    pub(super) fn layered(
        self,
        strata: &Strata,
        biome: Biome,
        (height, locale): (f32, &Locale),
        carpet: Carpet,
    ) -> (f32, f32, f32) {
        let paint =
            |surface: Surface| Vec3::from(self.rgb_in(surface, biome, height, &locale.blend));
        let open = self.rgb_in(strata.open, biome, height, &locale.blend);
        let open = Vec3::from(carpet(open, strata.open));
        let rock = paint(Surface::Rock);
        let scree = rock.lerp(paint(Surface::Sand), SCREE_SAND) * SCREE_LIGHT;
        let ground = open
            .lerp(scree, strata.scree)
            .lerp(rock, strata.rock)
            .lerp(paint(Surface::Snow), strata.snow);
        let value =
            (1.0 - SOAK_DARK * strata.wet) * (1.0 + MASS * locale.character.clamp(-1.0, 1.0));
        (ground * value).clamp(Vec3::ZERO, Vec3::ONE).into()
    }
}
