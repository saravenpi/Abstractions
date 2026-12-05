//! The relief of the ball: for each texel of a face map, the normal of the height function of the ground
//! at the middle of the texel and how far the texel sits in a hollow, both read from the heights at the
//! corners of the texels. The corners are the vertices the world draws its nodes of the same spacing on,
//! read through the same height function at the same grain, so the light of the ball and of the ground
//! follow one shape.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::ball::NODE_CELLS;
use super::tune::{HOLLOW_DEPTH, HOLLOW_GAIN, READ_CELLS, READ_LEVEL, SEA_DROP};
use crate::world::SEA_LEVEL;
use crate::world::globe::{Face, Globe, Grain};

/// The relief of one face.
pub struct Relief {
    /// The tilt of each texel, row by row from `v = -1`, each from `u = -1`: the normal of the ground at
    /// its middle less the direction up there, in the planet frame, and in w the share of the open sky
    /// the texel sees, 1 on a crest and on level ground, less in a hollow.
    pub tilts: Vec<Vec4>,
    /// Highest ground of the face in metres above sea level, 0 where none stands above it.
    pub peak: f32,
}

/// The heights at the corners of the texels of one face: `side + 1` rows of `side + 1`.
struct Corners {
    face: Face,
    side: usize,
    radius: f64,
    heights: Vec<f32>,
}

impl Corners {
    /// Reads the heights at the corners of the `side` by `side` texels of `face` of `globe` at the
    /// [`grain`] the nodes of the map read the ground at, no lower than the flat sea of the coarse nodes
    /// of the world where the planet has one, [`SEA_DROP`] under sea level.
    fn read(globe: &Globe, face: Face, side: usize) -> Self {
        let grain = grain(globe, side);
        let floor = [f32::NEG_INFINITY, SEA_LEVEL - SEA_DROP][usize::from(globe.has_sea())];
        let corners = (0..=side).flat_map(|j| (0..=side).map(move |i| (i, j)));
        let heights = corners
            .map(|(i, j)| {
                globe
                    .height_seen(corner(face, side, i, j), grain)
                    .max(floor)
            })
            .collect();
        Self {
            face,
            side,
            radius: globe.radius(),
            heights,
        }
    }

    /// Returns the height at corner `(i, j)`, held to the face.
    fn height(&self, i: isize, j: isize) -> f32 {
        let last = self.side as isize;
        let at = |k: isize| k.clamp(0, last) as usize;
        self.heights[at(j) * (self.side + 1) + at(i)]
    }

    /// Returns the point of the ground at corner `(i, j)` in metres from the centre of the planet.
    fn point(&self, i: usize, j: usize) -> DVec3 {
        let up = corner(self.face, self.side, i, j);
        up * (self.radius + f64::from(self.height(i as isize, j as isize)))
    }

    /// Returns the share of the open sky texel `(i, j)` sees: less the deeper its middle lies under the
    /// ring of corners one texel around it, against the width of a texel.
    fn open(&self, i: usize, j: usize) -> f32 {
        let (i, j) = (i as isize, j as isize);
        let inner = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| self.height(i + a, j + b));
        let ring = (-1..=2).flat_map(|b| (-1..=2).map(move |a| (a, b)));
        let outer = ring.filter(|(a, b)| !(0..=1).contains(a) || !(0..=1).contains(b));
        let mean = outer.map(|(a, b)| self.height(i + a, j + b)).sum::<f32>() / 12.0;
        let spacing = (self.radius * std::f64::consts::FRAC_PI_2 / self.side as f64) as f32;
        let depth = (mean - inner.iter().sum::<f32>() / 4.0) / (spacing * HOLLOW_DEPTH);
        1.0 - HOLLOW_GAIN * depth.clamp(0.0, 1.0)
    }
}

/// Returns the grain the nodes that tile a map of `side` texels a side read the ground at, nodes of
/// [`NODE_CELLS`] cells or one node of `side` cells, as `fill_node` of the world reads a node: from
/// [`READ_LEVEL`] levels over the leaves at the spacing of [`READ_CELLS`] cells at most, else of its
/// own cells. The colour of the map comes from those nodes, and its relief from the same ground.
pub fn grain(globe: &Globe, side: usize) -> Grain {
    let cells = side.min(NODE_CELLS);
    let nodes = (side / cells).max(1);
    let sparse = globe.leaf_level() >= nodes.trailing_zeros() as u8 + READ_LEVEL;
    let read = [cells, cells.min(READ_CELLS)][usize::from(sparse)];
    Grain::of((globe.radius() * std::f64::consts::FRAC_PI_2 / (nodes * read) as f64) as f32)
}

/// Returns the unit direction of corner `(i, j)` of the `side` by `side` texels of `face`.
fn corner(face: Face, side: usize, i: usize, j: usize) -> DVec3 {
    let at = |k: usize| 2.0 * k as f64 / side as f64 - 1.0;
    face.dir(at(i), at(j))
}

/// Returns the normal at the middle of a cell of ground whose corners are `[low, along_u, along_v,
/// high]`: the cross product of its two mean edges, the derivative of the patch through its corners at
/// its middle, turned away from the centre of the planet.
pub fn normal([low, along_u, along_v, high]: [DVec3; 4]) -> DVec3 {
    let u = (along_u + high) - (low + along_v);
    let v = (along_v + high) - (low + along_u);
    v.cross(u).normalize_or_zero()
}

/// Returns the relief of `face` of `globe` at `side` texels a side.
pub fn relief(globe: &Globe, face: Face, side: usize) -> Relief {
    let corners = Corners::read(globe, face, side);
    let texel = |k: usize| {
        let (i, j) = (k % side, k / side);
        let cell =
            [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].map(|(a, b)| corners.point(a, b));
        let middle = |t: usize| (2.0 * t as f64 + 1.0) / side as f64 - 1.0;
        let up = face.dir(middle(i), middle(j));
        (normal(cell) - up).as_vec3().extend(corners.open(i, j))
    };
    Relief {
        tilts: (0..side * side).map(texel).collect(),
        peak: corners.heights.iter().copied().fold(0.0, f32::max),
    }
}
