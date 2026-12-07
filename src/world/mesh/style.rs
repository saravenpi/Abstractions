//! How a patch of terrain is drawn: its floor, its skirts, whether its triangles are toned apart and the
//! ground cover whose colour its grass takes.

use super::lod::Lod;
use super::tune::TONE_REACH;
use crate::world::SEA_LEVEL;
use crate::world::lands::{Lands, Verdure};

/// How far below sea level a coarse mesh draws its flat sea, in metres: deep enough that the water over it
/// is its own deep colour (`DEEP` in `water.wesl`), so the coarse mesh keeps the true bed of every shallow
/// the sea is drawn over, near and far.
pub(super) const SEA_DROP: f32 = 12.0;

/// How a patch is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    /// Lowest height drawn: lower ground is covered by a flat sea at this height.
    pub floor: f32,
    /// How far the skirts hang below the edges, in metres. Zero means no skirts.
    pub skirt: f32,
    /// The ground rules of the planet, which give the surfaces and their colours.
    pub lands: Lands,
    /// Whether the triangles are toned apart: only cells no wider than [`TONE_REACH`] are.
    pub toned: bool,
    /// The ground cover whose mean colour grass takes, where a turf grows.
    pub verdure: Option<Verdure>,
}

impl Style {
    /// Returns the style of a detail chunk on `lands`: the real sea bed and the skirts of the 2 m grid.
    pub fn detail(lands: Lands) -> Style {
        Style {
            floor: f32::NEG_INFINITY,
            skirt: 3.0,
            lands,
            toned: true,
            verdure: None,
        }
    }

    /// Returns the style of a coarse mesh on `lands` with cells `cell` metres wide: a flat sea where the
    /// planet has one, and skirts deep enough to hide the cracks along a finer neighbour.
    pub fn coarse(cell: f32, lands: Lands) -> Style {
        let floor = match lands.has_sea() {
            true => SEA_LEVEL - SEA_DROP,
            false => f32::NEG_INFINITY,
        };
        Style {
            floor,
            skirt: 3.0 + cell * 0.5,
            lands,
            toned: cell <= TONE_REACH,
            verdure: None,
        }
    }

    /// Returns the style of a detail chunk at level `lod` on `lands`, with cells `cell` metres wide. Only
    /// the finest level, around the focus, draws the bare sea bed, for who dives there. The others draw
    /// the flat sea in over ground under it: water hides that ground from above, the dark under the water
    /// hides it past 25 m from below, and with the flat sea in the mesh no chunk shows a bare bed where
    /// the near sea does not reach, however fast the focus flies.
    pub fn chunk(lod: Lod, cell: f32, lands: Lands) -> Style {
        let coarse = Style::coarse(cell, lands);
        match lod {
            Lod::Near => Style::detail(lands),
            Lod::Mid | Lod::Far => Style {
                floor: coarse.floor,
                ..Style::detail(lands)
            },
            Lod::Distant => coarse,
        }
    }

    /// Returns this style for cells `cell` metres wide with the ground cover `verdure`.
    pub fn grown(self, cell: f32, verdure: Option<Verdure>) -> Style {
        Style {
            toned: self.toned && cell <= TONE_REACH,
            verdure,
            ..self
        }
    }
}

/// Returns a stable value in `[0.97, 1.03]` for a grid cell and triangle index. At 8 percent either way
/// the tone moved a triangle by two of the 24 colour levels of the picture, and level ground read as a quilt
/// of triangles; at 3 percent it stays within one level, a grain, and the slope of each facet under the
/// light carries the relief.
pub fn tone(i: usize, j: usize, half: usize) -> f32 {
    let h = (i as u32).wrapping_mul(73_856_093)
        ^ (j as u32).wrapping_mul(19_349_663)
        ^ (half as u32 * 83_492_791);
    let h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    0.97 + ((h >> 10) & 0xFF) as f32 / 255.0 * 0.06
}
