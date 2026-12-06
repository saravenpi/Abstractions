//! What the colour of a vertex reads of the ground under it.

use super::tune::{COARSE, FINE};
use crate::world::SEA_LEVEL;
use crate::world::lands::Reading;

/// Metres above the sea level the bare land of a place is read at least, where the mesh draws it above the sea.
const ABOVE: f32 = 0.01;

/// Returns what the colour reads of a vertex drawn at the height `drawn`: the `reading` at the fixed scale
/// of a coarse mesh, with the drawn height where the vertex lies under the sea, so a coast follows the
/// mesh. Without a reading, on finer meshes and the legacy plane, the drawn height and the slope `facet`
/// gives, the slope of the smooth normal of the vertex.
pub fn read(drawn: f32, reading: Option<Reading>, facet: impl FnOnce() -> f32) -> Reading {
    match reading {
        Some(r) if drawn > SEA_LEVEL => Reading {
            height: r.height.max(SEA_LEVEL + ABOVE),
            ..r
        },
        Some(r) => Reading { height: drawn, ..r },
        None => Reading {
            height: drawn,
            slope: facet(),
        },
    }
}

/// Returns the scale in metres a cell `cell` metres wide is classed at: its own width, from [`FINE`] to
/// [`COARSE`].
pub fn scale(cell: f32) -> f32 {
    cell.clamp(FINE, COARSE)
}
