//! The buffer one cave shell is built in: vertices shared between the triangles that meet at them, so
//! the collider is one closed skin. The mesh drawn from it is flat-shaded, as the ground and the dug
//! walls are: every triangle takes its own normal, so the light of the cave shows each facet of the rock.

use avian3d::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// Indexed triangle buffer of one merged cave shell and its trimesh collider.
#[derive(Default)]
pub(super) struct ShellBuf {
    /// Vertex positions in the cave tangent frame.
    positions: Vec<Vec3>,
    /// Linear RGBA vertex colours.
    colors: Vec<[f32; 4]>,
    /// Triangles as three vertex indices, wound so their normal faces into the cave.
    triangles: Vec<[u32; 3]>,
}

impl ShellBuf {
    /// Adds a vertex at `pos` coloured `col` and returns its index.
    pub fn vertex(&mut self, pos: Vec3, col: [f32; 4]) -> u32 {
        self.positions.push(pos);
        self.colors.push(col);
        self.positions.len() as u32 - 1
    }

    /// Returns the position of vertex `index`.
    pub fn position(&self, index: u32) -> Vec3 {
        self.positions[index as usize]
    }

    /// Mixes `share` of `tone` into the colour of vertex `index`.
    pub fn tint(&mut self, index: u32, tone: [f32; 3], share: f32) {
        let col = &mut self.colors[index as usize];
        for (c, t) in col.iter_mut().zip(tone) {
            *c += (t - *c) * share;
        }
    }

    /// Returns the triangle mesh of the faces pushed so far, with no drawn mesh: the rock a ray finds.
    pub fn solid(&self) -> Collider {
        Collider::trimesh(self.positions.clone(), self.triangles.clone())
    }

    /// Returns the triangles pushed so far.
    #[cfg(test)]
    pub fn triangles(&self) -> &[[u32; 3]] {
        &self.triangles
    }

    /// Adds the triangle of vertices `tri`, wound so its normal agrees with `hint`.
    pub fn tri(&mut self, [a, b, c]: [u32; 3], hint: Vec3) {
        let (pa, pb, pc) = (self.position(a), self.position(b), self.position(c));
        let facing = (pb - pa).cross(pc - pa).dot(hint) >= 0.0;
        self.triangles
            .push(if facing { [a, b, c] } else { [a, c, b] });
    }

    /// Adds a flat triangle at corners `a`, `b`, `c` with vertices of its own, coloured `col`, wound so
    /// its normal agrees with `hint`.
    pub fn push_tri(&mut self, (a, b, c): (Vec3, Vec3, Vec3), hint: Vec3, col: [f32; 4]) {
        let tri = [a, b, c].map(|p| self.vertex(p, col));
        self.tri(tri, hint);
    }

    /// Returns the shell mesh, flat-shaded as the ground and the dug walls are, each triangle with its own
    /// normal and the colours of its corners, and its trimesh collider.
    pub fn finish(self) -> (Mesh, Collider) {
        let indices = self.triangles.iter().flatten().copied().collect();
        let positions: Vec<[f32; 3]> = self.positions.iter().map(|p| p.to_array()).collect();
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(indices))
        .with_duplicated_vertices()
        .with_computed_flat_normals();
        let flags = TrimeshFlags::FIX_INTERNAL_EDGES;
        let collider = Collider::trimesh_with_config(self.positions, self.triangles, flags);
        (mesh, collider)
    }
}
