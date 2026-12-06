//! Sampling a span: the direction, height and planet position of each of its grid vertices, and of
//! the vertices one step around it.

use bevy::math::DVec3;

use super::lattice;
use super::span::Span;

impl Span {
    /// Returns the unit direction away from the planet centre at vertex `(i, j)`.
    pub fn dir(&self, i: usize, j: usize) -> DVec3 {
        self.dir_at(i as i64, j as i64)
    }

    /// Returns the ground height above sea level at vertex `(i, j)`.
    pub fn height(&self, i: usize, j: usize) -> f32 {
        self.height_at(i as i64, j as i64)
    }

    /// Returns the planet position of vertex `(i, j)` raised `y` metres above sea level.
    pub fn point(&self, i: usize, j: usize, y: f32) -> DVec3 {
        self.point_at(i as i64, j as i64, y)
    }

    /// Returns the unit direction away from the planet centre at vertex `(i, j)`, which may lie one
    /// step outside the span: the vertex the neighbour on that side draws, bit for bit.
    pub fn dir_at(&self, i: i64, j: i64) -> DVec3 {
        match self.node {
            Some(id) => lattice::dir_at(id, i, j, self.n),
            None => {
                let at = self.chart_at(i, j);
                self.terrain.up(at.x, at.y)
            }
        }
    }

    /// Returns the ground height above sea level at vertex `(i, j)`, which may lie one step outside
    /// the span.
    pub fn height_at(&self, i: i64, j: i64) -> f32 {
        match self.node {
            Some(_) => {
                let grain = self.terrain.grain();
                self.terrain.globe().height_seen(self.dir_at(i, j), grain)
            }
            None => {
                let at = self.chart_at(i, j);
                self.terrain.height(at.x, at.y)
            }
        }
    }

    /// Returns the planet position of vertex `(i, j)`, which may lie one step outside the span,
    /// raised `y` metres above sea level.
    pub fn point_at(&self, i: i64, j: i64, y: f32) -> DVec3 {
        match self.node {
            Some(_) => self.dir_at(i, j) * (self.terrain.globe().radius() + f64::from(y)),
            None => {
                let at = self.chart_at(i, j);
                self.terrain.embed(at.x, y, at.y)
            }
        }
    }

    /// Returns a stable number for vertex `(i, j)` that every mesh drawing that vertex gets alike: a
    /// hash of the bits of its direction, so the tone and the dither of a vertex agree on both sides
    /// of an edge.
    pub fn key(&self, i: usize, j: usize) -> usize {
        let bits = self.dir(i, j).to_array().map(f64::to_bits);
        let mixed = bits.iter().fold(0x9E37_79B9_7F4A_7C15u64, |h, b| {
            (h ^ b).wrapping_mul(0x0100_0000_01B3).rotate_left(29)
        });
        (mixed ^ (mixed >> 32)) as usize
    }

    /// Samples the ground height at every vertex; the first index runs along x, the second along z.
    pub fn heights(&self) -> Vec<Vec<f32>> {
        (0..=self.n)
            .map(|i| (0..=self.n).map(|j| self.height(i, j)).collect())
            .collect()
    }
}
