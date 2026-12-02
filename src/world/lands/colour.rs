//! The one colour of the ground: what a place of a planet looks like, read the same way by the near mesh,
//! the far mesh, the ball and the map, so a place keeps its colour at every height of the camera.
//!
//! The surface follows from the height and the slope of the land, read for cells of 125 m or more at a fixed scale, as
//! [`Globe::glance`] reads them, and never from the facet of the mesh that happens to draw it, whose size
//! changes with the level of detail. A carpet of ground cover shifts the colour of grass to the mean colour
//! of its turf, and the ground shader adds only the detail of the turf around that mean.

use bevy::color::{LinearRgba, Srgba};
use bevy::math::{Vec2, Vec3};

use super::Lands;
use crate::world::SEA_LEVEL;
use crate::world::Terrain;
use crate::world::biome::{Biome, Blend, Locale};
use crate::world::globe::Globe;
use crate::world::scatter::{Flora, turf_of};
use crate::world::surface::{Lines, Surface};

/// A place of the land as the colour reads it: its height above the sea in metres and its slope as rise over run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    /// Height of the bare ground above the sea level, in metres.
    pub height: f32,
    /// Rise over run of the ground, measured over the same distance wherever it is read.
    pub slope: f32,
}

impl Reading {
    /// Returns the reading of a place [`Globe::glance`] gave as `height` and `spot`.
    pub fn glanced(height: f32, spot: &crate::climate::Spot) -> Self {
        Self {
            height,
            slope: spot.slope.length(),
        }
    }
}

/// The ground cover of a planet as the colour of its grass reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Verdure {
    /// Mean linear colour of the carpet its turf lays.
    pub mean: Vec3,
    /// How thick the carpet grows over a stretch too wide to see its patches, from 0 to 1.
    pub cover: f32,
}

impl Verdure {
    /// Returns the ground cover at chart position `at` of `terrain`, or nothing where no turf grows.
    ///
    /// The turf has two colours in patches, so its mean is halfway between them. A wide stretch is covered
    /// as much as the planet is on the whole: what its patchiness leaves, times the density of the turf.
    pub fn of(terrain: &Terrain, at: Vec2) -> Option<Self> {
        let flora = Flora::of(terrain, at)?;
        let turf = turf_of(&flora)?;
        let [low, high] = turf.colours.map(Vec3::from_array);
        Some(Self {
            mean: (low + high) * 0.5,
            cover: (1.0 - flora.patchiness) * turf.density.sqrt(),
        })
    }

    /// Returns the sRGB colour `rgb` of grass moved toward the mean colour of the carpet by `thick`, the
    /// share of the ground the carpet covers, mixed as light is.
    pub fn carpeted(self, rgb: (f32, f32, f32), thick: f32) -> (f32, f32, f32) {
        let grass = LinearRgba::from(Srgba::rgb(rgb.0, rgb.1, rgb.2));
        let grass = Vec3::new(grass.red, grass.green, grass.blue);
        let mixed = grass.lerp(self.mean, thick.clamp(0.0, 1.0));
        let shown = Srgba::from(LinearRgba::rgb(mixed.x, mixed.y, mixed.z));
        (shown.red, shown.green, shown.blue)
    }
}

/// Lays the ground cover over the sRGB colour of open ground of a surface: the carpet of turf a mesh bakes
/// into its grass, or nothing for a reader that draws the bare ground.
pub type Carpet<'a> = &'a dyn Fn((f32, f32, f32), Surface) -> (f32, f32, f32);

impl Lands {
    /// Returns the sRGB colour of the ground at `reading` in the biome `base`, tinted by the biome `near`
    /// dithered across a border when that biome covers it the same way, and the surface that colour is of.
    /// A channel `bed` above the sea takes the place of the surface. Where the `locale` of the place is known
    /// its tracts paint the open ground, sand and rock, the heights its climate gives draw the surface, and
    /// rock, scree and snow are laid over the open ground by their shares, see [`super::strata`]; a small
    /// world keeps the tuned heights of each biome, and the legacy plane its palette too.
    ///
    /// The surface always follows `base`: a dithered biome that would turn sand into grass or grass into
    /// rock would leave single triangles of the wrong surface on a border.
    pub fn colour(
        self,
        reading: Reading,
        biomes: [Biome; 2],
        locale: Option<&Locale>,
        bed: Option<Surface>,
    ) -> ((f32, f32, f32), Surface) {
        self.colour_with(reading, biomes, (locale, bed), &|rgb, _| rgb)
    }

    /// Returns the colour and the surface of the ground as [`Lands::colour`] does, at the place `locale`
    /// with the channel `bed`, `carpet` laying the ground cover over the open ground before anything else is
    /// laid over it.
    pub fn colour_with(
        self,
        reading: Reading,
        [base, near]: [Biome; 2],
        (locale, bed): (Option<&Locale>, Option<Surface>),
        carpet: Carpet,
    ) -> ((f32, f32, f32), Surface) {
        let Reading { height, slope } = reading;
        let climatic = locale.filter(|l| l.lines != Lines::of(l.family));
        let lines = |biome: Biome| climatic.map_or(Lines::of(biome), |l| l.lines);
        let surface = match bed {
            Some(bed) if height > SEA_LEVEL => bed,
            _ => self.surface_under(height, slope, base, lines(base)),
        };
        let tint = match self.surface_under(height, slope, near, lines(near)) == surface {
            true => near,
            false => base,
        };
        let strata = locale.and_then(|l| self.strata(reading, surface, (l, base, lines(base))));
        let rgb = match (locale, strata) {
            (Some(l), Some(strata)) => self.layered(&strata, tint, (height, l), carpet),
            (Some(l), None) => carpet(self.rgb_in(surface, tint, height, &l.blend), surface),
            (None, _) => carpet(self.rgb(surface, tint, height), surface),
        };
        (rgb, surface)
    }

    /// Returns the sRGB colour of `surface` in `biome` at `height` above the sea level, its open ground, sand
    /// and rock painted by the tracts of `blend` in their shares: on a world of seas and islands from the
    /// colours of each tract, elsewhere from the look of the class in the tone of each tract.
    pub fn rgb_in(
        self,
        surface: Surface,
        biome: Biome,
        height: f32,
        blend: &Blend,
    ) -> (f32, f32, f32) {
        let part = match surface {
            Surface::Grass => Some(0),
            Surface::Sand => Some(1),
            Surface::Rock => Some(2),
            _ => None,
        };
        match (self.temperate(), part) {
            (true, Some(k)) => blend.mix(|l| [l.ground, l.sand, l.rock][k]).into(),
            (true, None) => self.rgb(surface, biome, height),
            (false, _) => {
                let tone = Vec3::from_array(blend.mix(|l| l.tone));
                let c =
                    (self.bare(surface, height <= SEA_LEVEL) * tone).clamp(Vec3::ZERO, Vec3::ONE);
                (c.x, c.y, c.z)
            }
        }
    }
}

impl Globe {
    /// Returns the sRGB colour of the dry land of this planet at `reading` in the biome `biome`: the colour
    /// the meshes of the world draw there, without a carpet of ground cover.
    pub fn land_colour(&self, reading: Reading, biome: Biome) -> Vec3 {
        let ((r, g, b), _) = self.lands().colour(reading, [biome, biome], None, None);
        Vec3::new(r, g, b)
    }

    /// Returns the sRGB colour of the dry land of this planet at `reading` where its locale is `locale`: the
    /// colour the meshes of the world draw there, without a carpet of ground cover.
    pub fn locale_colour(&self, reading: Reading, locale: &Locale) -> Vec3 {
        let biomes = [locale.family; 2];
        let ((r, g, b), _) = self.lands().colour(reading, biomes, Some(locale), None);
        Vec3::new(r, g, b)
    }
}
