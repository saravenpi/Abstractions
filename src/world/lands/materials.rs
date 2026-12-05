//! The ground materials: the photographed sets of `assets/ground` the terrain is made of up close, and the
//! shares of them the strata give each vertex of a terrain mesh.
//!
//! The ground shader draws each material as a detail around its mean colour: the texel over the mean of the
//! whole texture, times the colour of the place. Far away the detail fades to one and the place keeps its
//! colour, so the ground has the same colour from a step away, from the middle distance and from orbit. The
//! means here are those of the shipped files, checked by a test against the files themselves.

use super::Lands;
use super::colour::Reading;
use super::strata::Strata;
use crate::world::SEA_LEVEL;
use crate::world::biome::{Biome, Locale};
use crate::world::surface::{Lines, Surface};

/// One ground material: the stem of its two files under `assets/ground` and their mean colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundKind {
    /// Stem of the files: `<name>-albedo.png` and `<name>-pack.png`.
    pub name: &'static str,
    /// Mean linear colour of the albedo file, over all its texels.
    pub mean: [f32; 3],
}

/// The ground materials in the order of the layers of the texture arrays and of `ground/layers.wesl`.
pub const KINDS: [GroundKind; 8] = [
    GroundKind {
        name: "rock",
        mean: [0.0840, 0.0782, 0.0661],
    },
    GroundKind {
        name: "cliff",
        mean: [0.1353, 0.1258, 0.1040],
    },
    GroundKind {
        name: "soil",
        mean: [0.2032, 0.1440, 0.0856],
    },
    GroundKind {
        name: "sand",
        mean: [0.4616, 0.3424, 0.1650],
    },
    GroundKind {
        name: "grass",
        mean: [0.3305, 0.3061, 0.1114],
    },
    GroundKind {
        name: "snow",
        mean: [0.7353, 0.8597, 0.9713],
    },
    GroundKind {
        name: "scree",
        mean: [0.1328, 0.1324, 0.1117],
    },
    GroundKind {
        name: "beach",
        mean: [0.3455, 0.3137, 0.2215],
    },
];

/// Returns the lines of the place `locale` for the biome `biome`: the heights its climate gives where it
/// is known and differs from the tuned ones, else the tuned heights of the biome.
pub(super) fn lines_in(locale: Option<&Locale>, biome: Biome) -> Lines {
    let climatic = locale.filter(|l| l.lines != Lines::of(l.family));
    climatic.map_or(Lines::of(biome), |l| l.lines)
}

/// Returns the shares of a surface with no strata: all of the one material it is made of.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the smooth terrain builder calls it for each vertex at the merge"
    )
)]
fn by_surface(surface: Surface) -> [f32; 4] {
    match surface {
        Surface::Rock => [1.0, 0.0, 0.0, 0.0],
        Surface::Snow => [0.0, 0.0, 1.0, 0.0],
        Surface::Sand | Surface::Shallows | Surface::Water => [0.0, 0.0, 0.0, 1.0],
        Surface::Reef | Surface::River => [0.0, 1.0, 0.0, 0.0],
        Surface::Grass | Surface::Pond => [0.0; 4],
    }
}

/// Returns the shares of `strata` as the colour lays them: the open ground, then scree, rock and snow over
/// it by their shares, so each share counts only where the ones laid over it leave room.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the smooth terrain builder calls it for each vertex at the merge"
    )
)]
fn by_strata(strata: &Strata) -> [f32; 4] {
    let snow = strata.snow;
    let rock = strata.rock * (1.0 - snow);
    let scree = strata.scree * (1.0 - strata.rock) * (1.0 - snow);
    let open = (1.0 - strata.scree) * (1.0 - strata.rock) * (1.0 - snow);
    let sand = if strata.open == Surface::Sand {
        open
    } else {
        0.0
    };
    [rock, scree, snow - strata.wet, sand]
}

impl Lands {
    /// Returns the hard surface of the ground at `reading` in the biome `base`, at the place `locale` with
    /// the channel `bed`: the one [`Lands::colour_with`] paints and plants and footsteps follow.
    pub(super) fn hard(
        self,
        reading: Reading,
        base: Biome,
        (locale, bed): (Option<&Locale>, Option<Surface>),
    ) -> Surface {
        match bed {
            Some(bed) if reading.height > SEA_LEVEL => bed,
            _ => self.surface_under(reading.height, reading.slope, base, lines_in(locale, base)),
        }
    }

    /// Returns the shares of ground material at `reading` in the biomes `biomes`, at the place `locale` with
    /// the channel `bed`, read as [`Lands::colour_with`] reads the colour: rock, scree, snow less the share
    /// the sea soaks, and sand. The rest is open ground, grass or soil. The terrain builder writes them in
    /// each vertex as `ground::ATTRIBUTE_STRATA`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the smooth terrain builder calls it for each vertex at the merge"
        )
    )]
    pub fn shares(
        self,
        reading: Reading,
        [base, _]: [Biome; 2],
        (locale, bed): (Option<&Locale>, Option<Surface>),
    ) -> [f32; 4] {
        let surface = self.hard(reading, base, (locale, bed));
        let strata =
            locale.and_then(|l| self.strata(reading, surface, (l, base, lines_in(locale, base))));
        strata.map_or_else(|| by_surface(surface), |strata| by_strata(&strata))
    }
}
