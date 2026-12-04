//! The trunk of a body as a loft: sections set along the torso from the head end to the tail end, each
//! with its half width, its back line and its belly line, which the hide joins into one surface.
//!
//! One ellipsoid draws every trunk as an egg. A real quadruped trunk has a back line (withers high
//! over the shoulders, a dip, the loin, the croup over the hips) and a belly line (a deep chest between
//! the front legs that rises to a tucked flank), and is flattened from side to side: Cuyer 1905,
//! "Anatomy for artists" (<https://www.gutenberg.org/files/38315/38315-h/38315-h.htm>), "In the horse
//! the spinous processes of the first dorsal vertebrae produce the prominence ... known as the withers".
//! Infinigen builds its creature bodies the same way, a centre line with section profiles along it
//! (<https://ar5iv.labs.arxiv.org/html/2306.09310>).
//!
//! Every value is a share of the half extents of the plain torso part, so a loft scales with its part.
//! The plain part stays: collisions, hits, reach and the far meshes read it, and only the hide reads
//! the loft.

/// One section of a loft, in shares of the half extents of the plain torso.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Station {
    /// Where it stands along the torso over its half length: -1 at the head end, 1 at the tail end.
    pub along: f32,
    /// Half width over the half width of the torso.
    pub wide: f32,
    /// Height of the back line over the half height of the torso, from its middle.
    pub top: f32,
    /// Height of the belly line over the half height of the torso, from its middle: negative under it.
    pub bottom: f32,
    /// Where the section is widest, from 0 on the belly line to 1 on the back line: 0.5 draws an
    /// ellipse, less an egg with its wide end down, as a chest is.
    pub girth: f32,
}

/// The sections of a trunk, from the head end to the tail end. A round cap closes each end, out to
/// the end of the plain torso.
#[derive(Debug, Clone, PartialEq)]
pub struct Loft {
    /// The stations, in the order of their place along the torso: 2 to [`Loft::MOST`].
    pub stations: Vec<Station>,
}

impl Loft {
    /// Most stations a hide reads from one loft.
    pub const MOST: usize = 8;

    /// Returns the loft of the stations `rows`, each its place along the torso, its half width, its
    /// back line, its belly line and where it is widest.
    pub fn of(rows: &[[f32; 5]]) -> Self {
        let station = |&[along, wide, top, bottom, girth]: &[f32; 5]| Station {
            along,
            wide,
            top,
            bottom,
            girth,
        };
        Self {
            stations: rows.iter().map(station).collect(),
        }
    }

    /// Returns the lowest back line among the stations within `share` of the half length from the
    /// middle of the torso, over the half height of the torso, or 1 when none stands there: how high
    /// a row laid level along that stretch of the back may sit without a blade in the air.
    pub fn back(&self, share: f32) -> f32 {
        let within = self.stations.iter().filter(|s| s.along.abs() <= share);
        within.map(|s| s.top).reduce(f32::min).unwrap_or(1.0)
    }
}
