//! A smooth skin as plain data: shared corners with their own normal, tangent, hide coordinate and
//! colour, and the tube, the one way a skin grows: a surface stretched over a stack of rings.

use std::collections::HashMap;

use bevy::math::{IVec3, Vec3};

use super::pipe::{around, heart, span};

/// Cells in one metre of the grid that welds corners at the same place.
const WELD: f32 = 20_000.0;

/// A smooth-shaded mesh: one entry per corner in every list, and three corner numbers per triangle.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Skin {
    /// Corner positions in metres, in the frame of the part.
    pub points: Vec<Vec3>,
    /// Unit normals.
    pub normals: Vec<Vec3>,
    /// Unit tangents along the hide detail, and the sign of the bitangent.
    pub tangents: Vec<[f32; 4]>,
    /// Hide coordinates, one unit per repeat of the hide detail.
    pub uvs: Vec<[f32; 2]>,
    /// Linear RGB colours.
    pub colours: Vec<[f32; 3]>,
    /// Corner numbers, three per triangle, wound counter-clockwise seen from the front.
    pub corners: Vec<u32>,
    /// Number of corners that are fur: the skin under a coat and its shells, the first ones. Their
    /// hide coordinates read the fur texture.
    pub furred: usize,
    /// True for each corner that is trim and no hide: a tooth, a gum, a tongue, a nose pad, a
    /// nostril, a lid. The corners past its end are hide.
    pub trim: Vec<bool>,
}

/// Returns the cell of the welding grid that holds `p`.
fn weld(p: Vec3) -> IVec3 {
    (p * WELD).round().as_ivec3()
}

impl Skin {
    /// Adds a white surface through `rings`, each a closed outline of as many points, facing away from
    /// the middles of the rings, with one repeat of the hide detail every `tile` metres. A ring whose
    /// points all lie at one place closes an end. Returns the number of the first corner added.
    pub fn tube(&mut self, rings: &[Vec<Vec3>], tile: f32) -> usize {
        let (first, start) = (self.points.len(), self.corners.len());
        let n = rings.first().map_or(0, Vec::len);
        if rings.len() < 2 || n < 3 || rings.iter().any(|ring| ring.len() != n) {
            return first;
        }
        self.lay(rings, tile.max(1e-4));
        self.stitch(first, rings.len(), n + 1);
        let hearts: Vec<Vec3> = rings.iter().map(|ring| heart(ring)).collect();
        if self.outward((start, first), &hearts, n + 1) < 0.0 {
            let triangles = self.corners[start..].as_chunks_mut::<3>().0;
            triangles.iter_mut().for_each(|corners| corners.swap(1, 2));
        }
        self.smooth(first, start);
        self.comb(first, rings.len(), n + 1);
        self.colours.resize(self.points.len(), [1.0; 3]);
        first
    }

    /// Adds the corners of `rings` and their hide coordinates: each ring once more than its points, so
    /// the hide detail wraps a whole number of times around.
    fn lay(&mut self, rings: &[Vec<Vec3>], tile: f32) {
        let n = rings[0].len();
        let girth = rings.iter().map(|ring| around(ring)).fold(0.0, f32::max);
        let wraps = (girth / tile).round().max(1.0);
        let mut along = 0.0;
        for (row, ring) in rings.iter().enumerate() {
            if row > 0 {
                along += span(ring, &rings[row - 1]);
            }
            for column in 0..=n {
                self.points.push(ring[column % n]);
                self.uvs
                    .push([column as f32 / n as f32 * wraps, along / tile]);
            }
        }
    }

    /// Adds the triangles between `rows` rings of `columns` corners that start at corner `first`.
    fn stitch(&mut self, first: usize, rows: usize, columns: usize) {
        for row in 0..rows - 1 {
            for column in 0..columns - 1 {
                let a = (first + row * columns + column) as u32;
                let b = a + columns as u32;
                self.corners.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
    }

    /// Returns a positive number when the triangles from corner number `start` on, over rings of
    /// `columns` corners from corner `first` with the middles `hearts`, face away from those middles.
    fn outward(&self, (start, first): (usize, usize), hearts: &[Vec3], columns: usize) -> f32 {
        let last = hearts.len() - 1;
        let facing = |corners: &[u32; 3]| {
            let [a, b, c] = [corners[0], corners[1], corners[2]].map(|i| self.points[i as usize]);
            let row = ((corners[0] as usize - first) / columns).min(last);
            let middle = (hearts[row] + hearts[(row + 1).min(last)]) * 0.5;
            (b - a).cross(c - a).dot((a + b + c) / 3.0 - middle)
        };
        self.corners[start..]
            .as_chunks::<3>()
            .0
            .iter()
            .map(facing)
            .sum()
    }

    /// Gives every corner from `first` on its normal: the mean of the triangles from corner number
    /// `start` on that meet at its place, so seams and closed ends shade smoothly.
    fn smooth(&mut self, first: usize, start: usize) {
        let mut sums: HashMap<IVec3, Vec3> = HashMap::new();
        for corners in self.corners[start..].as_chunks::<3>().0 {
            let [a, b, c] = [corners[0], corners[1], corners[2]].map(|i| self.points[i as usize]);
            let normal = (b - a).cross(c - a);
            for p in [a, b, c] {
                *sums.entry(weld(p)).or_default() += normal;
            }
        }
        let normal = |p: &Vec3| {
            let sum = sums.get(&weld(*p)).copied().unwrap_or(Vec3::Y);
            sum.normalize_or(Vec3::Y)
        };
        self.normals.extend(self.points[first..].iter().map(normal));
    }

    /// Gives every corner of `rows` rings of `columns` corners from `first` on its tangent: around its
    /// ring, with the sign that makes the bitangent run back along the rings.
    fn comb(&mut self, first: usize, rows: usize, columns: usize) {
        let at = |row: usize, column: usize| self.points[first + row * columns + column];
        let ring = columns - 1;
        let mut tangents = Vec::with_capacity(rows * columns);
        for row in 0..rows {
            for column in 0..columns {
                let normal = self.normals[first + row * columns + column];
                let across = at(row, (column + 1) % ring) - at(row, (column + ring - 1) % ring);
                let down = at((row + 1).min(rows - 1), column) - at(row.saturating_sub(1), column);
                let t = across
                    .reject_from(normal)
                    .normalize_or(normal.any_orthonormal_vector());
                let sign = if normal.cross(t).dot(down) > 0.0 {
                    -1.0
                } else {
                    1.0
                };
                tangents.push([t.x, t.y, t.z, sign]);
            }
        }
        self.tangents.extend(tangents);
    }
}
