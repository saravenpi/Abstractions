//! The mesh of a cluster of giant fungi: each cap lathed from a curved profile, a crown that rounds down to
//! a rim curling under, and ridged gills in the shade beneath it; each stem a bowed tube tapering from its
//! bulb. Flat faces, as the game draws its life. The gills give the glow of the cave and the cap only a
//! little of it, by the grey ramp each face reads.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

use super::shroom::Shroom;
use super::tune::{
    BONE, CAP_GLOW, DOME, DROOP, GILL_DEPTH, GILL_INNER, RINGS, SIDES, STEM, STEM_PALE, UNDER,
};
use crate::world::caves::node::ramp_u;

/// The faces of a cluster, laid around its origin.
#[derive(Default)]
struct Faces {
    /// Where the cluster stands, taken off every corner.
    origin: Vec3,
    /// Corners.
    positions: Vec<[f32; 3]>,
    /// The normal of the face of each corner.
    normals: Vec<[f32; 3]>,
    /// Linear RGBA colour of each corner.
    colors: Vec<[f32; 4]>,
    /// Place on the grey ramp of each corner, its share of the glow.
    uvs: Vec<[f32; 2]>,
}

impl Faces {
    /// Adds the face `[a, b, c]` of colour `col` giving `glow` of the glow of the flora.
    fn push(&mut self, [a, b, c]: [Vec3; 3], col: [f32; 3], glow: f32) {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let corners = [a, b, c].map(|p| (p - self.origin).to_array());
        self.positions.extend(corners);
        self.normals.extend([n.to_array(); 3]);
        self.colors.extend([[col[0], col[1], col[2], 1.0]; 3]);
        self.uvs.extend([[ramp_u(glow), 0.5]; 3]);
    }

    /// Adds the band between the rings `low` and `high` of the same number of corners, facing the way the
    /// first ring turns to the second across the turn of the rings.
    fn band(&mut self, low: &[Vec3], high: &[Vec3], col: [f32; 3], glow: f32) {
        let n = low.len();
        for s in 0..n {
            let t = (s + 1) % n;
            self.push([low[s], low[t], high[t]], col, glow);
            self.push([low[s], high[t], high[s]], col, glow);
        }
    }
}

/// Returns the ring of [`SIDES`] corners of the cap of `shroom` at `radius` metres out and `rise` metres
/// along its axis from the top of its stem, every other corner lowered by `ridge` metres.
fn ring(shroom: &Shroom, (radius, rise): (f32, f32), ridge: f32) -> Vec<Vec3> {
    let turn = Quat::from_rotation_arc(Vec3::Y, shroom.axis);
    (0..SIDES)
        .map(|s| {
            let a = Vec2::from_angle(TAU * s as f32 / SIDES as f32) * radius;
            let drop = if s % 2 == 0 { ridge } else { 0.0 };
            shroom.top + turn * Vec3::new(a.x, rise - drop, a.y)
        })
        .collect()
}

/// Adds the cap of `shroom` in colour `col`: the crown down to the curled rim, and the gills under it.
fn cap(faces: &mut Faces, shroom: &Shroom, col: [f32; 3]) {
    let r = shroom.cap;
    let profile = (1..=RINGS).map(|k| {
        let s = k as f32 / RINGS as f32;
        (r * s, r * (DOME * (1.0 - s.powf(2.2)) - DROOP * s.powi(4)))
    });
    let mut last = vec![shroom.top + shroom.axis * (r * DOME); SIDES];
    for at in profile.chain([(r * 0.95, -r * (DROOP + 0.05))]) {
        let next = ring(shroom, at, 0.0);
        faces.band(&last, &next, col, CAP_GLOW);
        last = next;
    }
    let under = col.map(|c| c * UNDER);
    let gills = ring(shroom, (r * 0.6, -r * (DROOP * 0.6)), r * GILL_DEPTH);
    let inner = ring(shroom, (r * GILL_INNER, -r * 0.04), 0.0);
    faces.band(&last, &gills, under, 1.0);
    faces.band(&gills, &inner, under, 1.0);
    let hub = vec![shroom.top - shroom.axis * (r * 0.02); SIDES];
    faces.band(&inner, &hub, under, 1.0);
}

/// Adds the stem of `shroom` in colour `col`: six-sided rings along its bow, from its bulb to its top.
fn stem(faces: &mut Faces, shroom: &Shroom, col: [f32; 3]) {
    let r = shroom.cap;
    let ring_at = |t: f32| {
        let width = r * (STEM.0 + (STEM.1 - STEM.0) * t.sqrt());
        let up = (shroom.stem_at((t + 0.05).min(1.0)) - shroom.stem_at((t - 0.05).max(0.0)))
            .normalize_or(Vec3::Y);
        let turn = Quat::from_rotation_arc(Vec3::Y, up);
        let middle = shroom.stem_at(t);
        (0..6)
            .map(|k| {
                middle
                    + turn
                        * (Vec2::from_angle(TAU * k as f32 / 6.0) * width)
                            .extend(0.0)
                            .xzy()
            })
            .collect::<Vec<_>>()
    };
    let mut low = ring_at(0.0);
    for k in 1..=4 {
        let high = ring_at(k as f32 / 4.0);
        faces.band(&high, &low, col, CAP_GLOW);
        low = high;
    }
}

/// Returns the mesh of the cluster `shrooms`, laid around the foot of the first, in the linear colour `tone`
/// of its kind: the caps in it, shifted by the tint of each, the gills darker and the stems paler.
pub fn cluster_mesh(shrooms: &[Shroom], tone: [f32; 4]) -> Mesh {
    let mut faces = Faces {
        origin: shrooms.first().map_or(Vec3::ZERO, |s| s.base),
        ..default()
    };
    for shroom in shrooms {
        let col = [tone[0], tone[1], tone[2]].map(|c| c * shroom.tint);
        let pale = [0, 1, 2].map(|i| col[i] + (BONE[i] - col[i]) * STEM_PALE);
        stem(&mut faces, shroom, pale);
        cap(&mut faces, shroom, col);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, faces.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, faces.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, faces.colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, faces.uvs)
}
