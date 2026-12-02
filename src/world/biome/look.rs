//! The look of each tract: the sRGB colours of its open ground, its sand and its rock on a living world, and
//! the tone that scales the colours of the class on a world painted from its look.

use super::tract::{COUNT, Tract};

/// The colours of one tract.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// sRGB colour of open ground, the grass surface, on a world of seas and islands.
    pub ground: [f32; 3],
    /// sRGB colour of sand there.
    pub sand: [f32; 3],
    /// sRGB colour of rock there.
    pub rock: [f32; 3],
    /// Factor on each channel of the land colour of a class painted from its look: 1 keeps it.
    pub tone: [f32; 3],
}

/// Builds one look.
const fn look(ground: [f32; 3], sand: [f32; 3], rock: [f32; 3], tone: [f32; 3]) -> Look {
    Look {
        ground,
        sand,
        rock,
        tone,
    }
}

/// No change of the colours of a class.
const KEEP: [f32; 3] = [1.0, 1.0, 1.0];

/// The look of every tract, in the order of [`Tract::ALL`]. Living tracts follow the satellite colours of
/// their biomes on the Earth: dark green rainforest and boreal forest, straw savanna and steppe, olive tundra.
/// The values are spaced as a landscape painter spaces them: closed forests are the darkest and least
/// saturated masses, open grass and dry ground step up in value, sand and salt are the lightest, so the
/// kinds of land still read apart once the picture is cut to a few colour levels.
#[rustfmt::skip]
const LOOKS: [Look; COUNT] = [
    look([0.12, 0.34, 0.15], [0.86, 0.78, 0.56], [0.40, 0.40, 0.36], KEEP),
    look([0.66, 0.62, 0.30], [0.86, 0.70, 0.46], [0.56, 0.44, 0.34], KEEP),
    look([0.22, 0.34, 0.22], [0.52, 0.46, 0.34], [0.40, 0.38, 0.34], KEEP),
    look([0.18, 0.38, 0.18], [0.82, 0.74, 0.52], [0.42, 0.42, 0.40], KEEP),
    look([0.34, 0.48, 0.24], [0.80, 0.72, 0.52], [0.46, 0.44, 0.42], KEEP),
    look([0.54, 0.66, 0.30], [0.82, 0.74, 0.52], [0.48, 0.46, 0.45], KEEP),
    look([0.64, 0.64, 0.38], [0.80, 0.72, 0.54], [0.52, 0.48, 0.44], KEEP),
    look([0.54, 0.54, 0.34], [0.82, 0.72, 0.52], [0.54, 0.48, 0.42], KEEP),
    look([0.80, 0.66, 0.40], [0.90, 0.72, 0.40], [0.62, 0.45, 0.34], [1.06, 1.0, 0.9]),
    look([0.70, 0.46, 0.30], [0.80, 0.56, 0.36], [0.66, 0.38, 0.26], [1.12, 0.86, 0.74]),
    look([0.90, 0.89, 0.84], [0.93, 0.92, 0.88], [0.70, 0.66, 0.60], [1.7, 1.7, 1.7]),
    look([0.62, 0.58, 0.50], [0.74, 0.68, 0.56], [0.46, 0.44, 0.44], [0.94, 0.96, 1.02]),
    look([0.17, 0.27, 0.19], [0.70, 0.66, 0.54], [0.38, 0.38, 0.40], KEEP),
    look([0.50, 0.50, 0.36], [0.68, 0.64, 0.54], [0.44, 0.44, 0.44], KEEP),
    look([0.46, 0.58, 0.32], [0.70, 0.66, 0.56], [0.50, 0.50, 0.50], KEEP),
    look([0.30, 0.44, 0.24], [0.48, 0.44, 0.34], [0.40, 0.40, 0.36], KEEP),
    look([0.24, 0.22, 0.22], [0.20, 0.19, 0.19], [0.16, 0.15, 0.15], [0.5, 0.48, 0.48]),
    look([0.88, 0.92, 0.96], [0.86, 0.90, 0.94], [0.60, 0.64, 0.70], KEEP),
    look([0.70, 0.82, 0.92], [0.72, 0.82, 0.90], [0.56, 0.64, 0.74], [0.86, 0.95, 1.1]),
    look([0.62, 0.60, 0.58], [0.66, 0.64, 0.62], [0.46, 0.45, 0.44], KEEP),
    look([0.34, 0.34, 0.36], [0.38, 0.38, 0.40], [0.26, 0.26, 0.28], [0.55, 0.55, 0.58]),
    look([0.74, 0.72, 0.70], [0.78, 0.76, 0.74], [0.56, 0.55, 0.54], [1.18, 1.18, 1.15]),
    look([0.22, 0.18, 0.18], [0.24, 0.20, 0.19], [0.16, 0.13, 0.13], [0.6, 0.55, 0.55]),
    look([0.40, 0.38, 0.38], [0.44, 0.42, 0.41], [0.30, 0.29, 0.29], [0.82, 0.82, 0.84]),
    look([0.80, 0.80, 0.80], [0.80, 0.80, 0.80], [0.60, 0.60, 0.60], KEEP),
    look([0.82, 0.74, 0.52], [0.86, 0.80, 0.60], [0.48, 0.46, 0.45], KEEP),
    look([0.44, 0.48, 0.30], [0.80, 0.74, 0.56], [0.44, 0.42, 0.40], KEEP),
    look([0.46, 0.46, 0.44], [0.70, 0.66, 0.56], [0.48, 0.46, 0.45], KEEP),
    look([0.88, 0.92, 0.96], [0.86, 0.90, 0.94], [0.70, 0.74, 0.80], KEEP),
    look([0.12, 0.22, 0.32], [0.72, 0.84, 0.74], [0.48, 0.46, 0.45], KEEP),
    look([0.78, 0.50, 0.52], [0.72, 0.84, 0.74], [0.48, 0.46, 0.45], KEEP),
    look([0.24, 0.42, 0.46], [0.66, 0.62, 0.50], [0.48, 0.46, 0.45], KEEP),
    look([0.26, 0.40, 0.30], [0.66, 0.62, 0.50], [0.48, 0.46, 0.45], KEEP),
];

impl Tract {
    /// Returns the colours of the tract.
    pub fn look(self) -> &'static Look {
        &LOOKS[self as usize]
    }
}
