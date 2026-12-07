//! Crease-smoothed triangle soup: the building blocks of the ship meshes.

use bevy::prelude::*;

use super::tones::LAST;

/// Triangles with one flat normal each, wound counter-clockwise seen from outside. Each one
/// has a tone, the plain one unless the solid was told another with [`Solid::set_tone`].
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Solid {
    /// The corners of every triangle.
    pub(in crate::ship) tris: Vec<[Vec3; 3]>,
    /// The tone of every triangle.
    pub(in crate::ship) tones: Vec<u8>,
    /// The tone the next triangles take.
    tone: u8,
}

impl Solid {
    /// Adds a triangle wound so that its front faces the direction `out`.
    pub fn tri(&mut self, p: [Vec3; 3], out: Vec3) {
        let front = (p[1] - p[0]).cross(p[2] - p[0]).dot(out) >= 0.0;
        self.tris.push(if front { p } else { [p[0], p[2], p[1]] });
        self.tones.push(self.tone);
    }

    /// Sets the tone of the triangles added from now on: an index into the tones of the palette.
    pub fn set_tone(&mut self, tone: u8) {
        self.tone = tone.min(LAST);
    }

    /// Adds a quad wound so that its front faces the direction `out`.
    pub fn quad(&mut self, p: [Vec3; 4], out: Vec3) {
        self.tri([p[0], p[1], p[2]], out);
        self.tri([p[0], p[2], p[3]], out);
    }

    /// Adds a closed plate: the flat outline `base`, extruded by `depth`.
    pub fn plate(&mut self, base: [Vec3; 4], depth: Vec3) {
        let top = base.map(|p| p + depth);
        let centre = (base[0] + base[2] + depth) * 0.5;
        self.quad(base, -depth);
        self.quad(top, depth);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let side = [base[i], base[j], top[j], top[i]];
            self.quad(side, (base[i] + top[j]) * 0.5 - centre);
        }
    }

    /// Adds a closed box between two corners.
    pub fn slab(&mut self, lo: Vec3, hi: Vec3) {
        let base = [
            lo,
            Vec3::new(hi.x, lo.y, lo.z),
            Vec3::new(hi.x, lo.y, hi.z),
            Vec3::new(lo.x, lo.y, hi.z),
        ];
        self.plate(base, Vec3::Y * (hi.y - lo.y));
    }

    /// Adds the triangles of `other`, moved by `offset`.
    pub fn merge(&mut self, other: &Solid, offset: Vec3) {
        self.tris
            .extend(other.tris.iter().map(|tri| tri.map(|p| p + offset)));
        self.tones.extend(other.tones.iter());
    }

    /// Returns the solid with its mirror image on the other side of the ship added to it.
    pub fn mirrored(&self) -> Solid {
        let mut all = self.clone();
        for (tri, tone) in self.tris.iter().zip(&self.tones) {
            let [a, b, c] = tri.map(|p| Vec3::new(-p.x, p.y, p.z));
            all.tris.push([a, c, b]);
            all.tones.push(*tone);
        }
        all
    }

    /// Converts the triangles into a mesh: positions, crease-smoothed normals, box-projected UVs,
    /// tangents, `u32` indices, and vertex colours when any triangle is not of the plain tone.
    pub fn into_mesh(self) -> Mesh {
        super::mesh::build_mesh(&self.tris, &self.tones)
    }
}
