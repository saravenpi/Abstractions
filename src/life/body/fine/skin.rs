//! What is done with a whole skin: painting it, joining another one to it, and the faceted skin of a
//! crystal.

use bevy::math::{Quat, Vec3};

use super::sheet::Skin;
use crate::life::body::Soup;

impl Skin {
    /// Paints every corner from `first` on with `tone` of its place and its normal.
    pub fn paint(&mut self, first: usize, tone: impl Fn(Vec3, Vec3) -> [f32; 3]) {
        let first = first.min(self.points.len());
        let places = self.points[first..].iter().zip(&self.normals[first..]);
        let tones: Vec<[f32; 3]> = places.map(|(p, n)| tone(*p, *n)).collect();
        self.colours.truncate(first);
        self.colours.extend(tones);
    }

    /// Adds every triangle of `other`, turned by `turn` and then moved by `at`.
    pub fn join(&mut self, other: &Skin, (at, turn): (Vec3, Quat)) {
        let base = self.points.len() as u32;
        let turned = |t: &[f32; 4]| {
            let v = turn * Vec3::new(t[0], t[1], t[2]);
            [v.x, v.y, v.z, t[3]]
        };
        self.points
            .extend(other.points.iter().map(|p| at + turn * *p));
        self.normals.extend(other.normals.iter().map(|n| turn * *n));
        self.tangents.extend(other.tangents.iter().map(turned));
        self.uvs.extend(&other.uvs);
        self.colours.extend(&other.colours);
        self.trim.resize(base as usize, false);
        self.trim.extend(&other.trim);
        self.corners.extend(other.corners.iter().map(|i| i + base));
    }

    /// Returns the flat triangles of `soup` as a skin that keeps its facets: every triangle has its own
    /// three corners, its own normal and its own colour.
    pub fn facets(soup: &Soup) -> Skin {
        let mut skin = Skin::default();
        for face in &soup.faces {
            let edge = (face.corners[1] - face.corners[0]).normalize_or(Vec3::X);
            for corner in face.corners {
                skin.corners.push(skin.points.len() as u32);
                skin.points.push(corner);
                skin.normals.push(face.normal);
                skin.tangents.push([edge.x, edge.y, edge.z, 1.0]);
                skin.uvs.push([0.0, 0.0]);
                skin.colours.push(face.colour);
            }
        }
        skin
    }

    /// Returns the number of triangles.
    pub fn triangles(&self) -> usize {
        self.corners.len() / 3
    }
}
