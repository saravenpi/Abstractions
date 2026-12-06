//! The smooth skin of the living flora of a cave: rows of knots joined into sheets that share their
//! corners, so a cap, a stem or a root is shaded round and not in facets. The vertex colour carries the
//! tint and the part, the first uv set the place on the pattern, and the second how far a corner swings
//! and the phase it swings in, which the flesh shader reads, see `caves/flesh.wesl`.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::lathe::Part;

/// One corner of a sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Knot {
    /// Where it is, in the cave frame.
    pub at: Vec3,
    /// Its place on the pattern: across or around, and metres along.
    pub uv: Vec2,
    /// Metres it swings in a full sway.
    pub swing: f32,
}

/// The paint of a row of knots: its linear colour, its part and the phase of its sway, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    /// Linear RGB.
    pub tone: [f32; 3],
    /// What it is.
    pub part: Part,
    /// The phase of its sway, shared by all of one strand.
    pub phase: f32,
}

/// One row of a sheet: its knots, the same count in every row of the sheet, and their paint.
pub struct Row {
    /// The knots, in order around or across.
    pub knots: Vec<Knot>,
    /// Their paint.
    pub paint: Paint,
}

/// The corners and triangles of the skin, laid around an origin.
#[derive(Default)]
pub struct Skin {
    /// Taken off every corner.
    origin: Vec3,
    /// Corners.
    positions: Vec<[f32; 3]>,
    /// Linear colour and part of each corner.
    colors: Vec<[f32; 4]>,
    /// Place on the pattern of each corner.
    uvs: Vec<[f32; 2]>,
    /// Swing and phase of each corner.
    sways: Vec<[f32; 2]>,
    /// Triangles, three corners each.
    indices: Vec<u32>,
    /// Pairs of corners at the same place on the seam of a closed sheet, which share their normal.
    twins: Vec<(u32, u32)>,
}

impl Skin {
    /// Returns an empty skin laid around `origin`.
    pub fn around(origin: Vec3) -> Self {
        Self {
            origin,
            ..default()
        }
    }

    /// Adds `knot` painted `paint` and returns its index.
    fn corner(&mut self, knot: &Knot, paint: &Paint) -> u32 {
        let index = self.positions.len() as u32;
        let [r, g, b] = paint.tone;
        self.positions.push((knot.at - self.origin).to_array());
        self.colors.push([r, g, b, paint.part.alpha()]);
        self.uvs.push(knot.uv.to_array());
        self.sways.push([knot.swing, paint.phase]);
        index
    }

    /// Adds the sheet joining each row of `rows` to the next, facing the side of (next row − row) ×
    /// (next knot − knot). A `closed` sheet runs round, its last knot of each row at its first.
    pub fn sheet(&mut self, rows: &[Row], closed: bool) {
        let width = rows.first().map_or(0, |row| row.knots.len());
        let start = self.positions.len() as u32;
        for row in rows {
            for knot in &row.knots {
                self.corner(knot, &row.paint);
            }
        }
        let at = |r: usize, c: usize| start + (r * width + c) as u32;
        for r in 1..rows.len() {
            for c in 1..width {
                let (a, b, d, e) = (at(r - 1, c - 1), at(r - 1, c), at(r, c - 1), at(r, c));
                self.indices.extend([a, d, e, a, e, b]);
            }
        }
        if closed && width > 1 {
            let seam = (0..rows.len()).map(|r| (at(r, 0), at(r, width - 1)));
            self.twins.extend(seam);
        }
    }

    /// Adds the fan closing the last `width` corners added, the last row of a sheet, on the point `hub`
    /// past them, painted `paint`, facing as the sheet does.
    pub fn fan(&mut self, width: usize, hub: Knot, paint: Paint) {
        let first = (self.positions.len() - width.min(self.positions.len())) as u32;
        let centre = self.corner(&hub, &paint);
        for c in first + 1..centre {
            self.indices.extend([c - 1, centre, c]);
        }
    }

    /// Returns the normal of each corner: the faces around it weighted by their area, shared across
    /// the seam of each closed sheet.
    fn normals(&self) -> Vec<[f32; 3]> {
        let mut sums = vec![Vec3::ZERO; self.positions.len()];
        for face in self.indices.as_chunks::<3>().0 {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(self.positions[face[k] as usize]));
            let n = (b - a).cross(c - a);
            for k in face {
                sums[*k as usize] += n;
            }
        }
        for (a, b) in &self.twins {
            let both = sums[*a as usize] + sums[*b as usize];
            (sums[*a as usize], sums[*b as usize]) = (both, both);
        }
        sums.iter()
            .map(|n| n.normalize_or(Vec3::Y).to_array())
            .collect()
    }

    /// Returns the mesh of the skin, its corners shared, its normals smooth.
    pub fn mesh(self) -> Mesh {
        let normals = self.normals();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.sways)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}
