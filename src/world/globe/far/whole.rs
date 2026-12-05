//! What a planet shows as a whole: the mean of its surface for a dot, and its highest ground, summed
//! from the six face maps of its ball.

use bevy::prelude::*;

use super::Map;
use crate::world::globe::Globe;
use crate::world::sea::sea_glow;

/// What one face map adds to the whole planet, kept once the map itself is let go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tally {
    /// Sum over the face of the colour and the sea of every cell times its area in square metres.
    pub total: Vec4,
    /// Area of the face in square metres.
    pub area: f32,
    /// Highest ground of the face in metres above sea level.
    pub peak: f32,
}

impl From<&Map> for Tally {
    /// Returns what `map` adds to the whole planet.
    fn from(map: &Map) -> Self {
        Self {
            total: map.total,
            area: map.area,
            peak: map.peak,
        }
    }
}

/// What a planet shows as a dot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ball {
    /// Linear colour of the whole surface, each cell counted by its area.
    pub mean: Vec3,
    /// Share of the surface the flat sea covers.
    pub sea: f32,
    /// Linear light the flat sea gives off by itself, none for water.
    pub glow: Vec3,
    /// Highest ground of the planet in metres above sea level, as the bake read it.
    pub peak: f32,
}

/// Returns what `globe` shows as a dot from the `faces` of its six maps.
pub fn ball(globe: &Globe, faces: &[Tally]) -> Ball {
    let total = faces.iter().map(|face| face.total).sum::<Vec4>();
    let area = faces.iter().map(|face| face.area).sum::<f32>();
    let mean = total / area.max(f32::MIN_POSITIVE);
    let glow = sea_glow(Some(globe));
    Ball {
        mean: mean.truncate(),
        sea: mean.w,
        glow: Vec3::new(glow.red, glow.green, glow.blue),
        peak: faces.iter().map(|face| face.peak).fold(0.0, f32::max),
    }
}
