//! The grid a hide is sampled on: corners in rows along x, then y, then z, a fixed number of metres
//! apart.

use bevy::math::Vec3;

/// A regular grid of sample corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    /// The lowest corner in the body frame.
    pub origin: Vec3,
    /// Edge of one cell in metres.
    pub cell: f32,
    /// Corners along x, y and z.
    pub dims: [usize; 3],
}

impl Grid {
    /// Returns the index of the corner at `at`.
    pub fn index(&self, at: [usize; 3]) -> usize {
        at[0] + self.dims[0] * (at[1] + self.dims[1] * at[2])
    }

    /// Returns the corner of index `index`.
    pub fn at(&self, index: usize) -> [usize; 3] {
        let [nx, ny, _] = self.dims;
        [index % nx, (index / nx) % ny, index / (nx * ny)]
    }

    /// Returns the place in the body frame of the corner at `at`.
    pub fn point(&self, at: [usize; 3]) -> Vec3 {
        self.origin + Vec3::new(at[0] as f32, at[1] as f32, at[2] as f32) * self.cell
    }
}

/// Returns the corner of `grid` nearest `p`, kept inside the grid.
pub fn corner(grid: &Grid, p: Vec3) -> [usize; 3] {
    let q = ((p - grid.origin) / grid.cell).round().max(Vec3::ZERO);
    let most = |a: usize| grid.dims[a].saturating_sub(1);
    [
        (q.x as usize).min(most(0)),
        (q.y as usize).min(most(1)),
        (q.z as usize).min(most(2)),
    ]
}
