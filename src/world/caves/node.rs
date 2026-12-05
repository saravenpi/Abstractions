//! The mesh of a mineral node: a cluster of crystal spires or of squat ore lumps, flat-shaded, in the
//! colours of [`Mineral::linear`]. Each face also carries how much of the glow of the node it shows,
//! as a place on the grey ramp of [`ramp`], so a glowing crystal keeps its facets: the glow of
//! `StandardMaterial` is one colour for a whole mesh unless a texture scales it.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::props::crystal;
use crate::universe::hash::Rng;
use crate::world::rocks::Mineral;

/// The way the glow of a node falls in its own frame, a unit vector: from one side and a little
/// above, so the faces of a spire differ and those turned to the wall are the darkest.
const KEY: Vec3 = Vec3::new(0.8, 0.48, 0.36);

/// Share of its glow the face turned furthest from [`KEY`] still shows. Unit: none.
const DIM: f32 = 0.15;

/// Texels of the grey ramp, from black to white.
const RAMP_STEPS: u32 = 256;

/// Returns the share of the glow of its node a face of unit `normal` shows, from [`DIM`] to 1.
pub fn shade(normal: Vec3) -> f32 {
    let lit = 0.5 + 0.5 * normal.dot(KEY);
    DIM + (1.0 - DIM) * lit * lit
}

/// Returns the place along the grey ramp whose texel holds `shade`, the middle of that texel, so
/// nearest and linear sampling both read it.
pub fn ramp_u(shade: f32) -> f32 {
    (0.5 + shade.clamp(0.0, 1.0) * (RAMP_STEPS - 1) as f32) / RAMP_STEPS as f32
}

/// Returns the grey ramp the glow of a node is scaled by: one row of texels from black to white, in
/// linear values.
pub fn ramp() -> Image {
    let size = Extent3d {
        width: RAMP_STEPS,
        height: 1,
        depth_or_array_layers: 1,
    };
    let grey = |step: u32| [step as u8, step as u8, step as u8, 255];
    Image::new(
        size,
        TextureDimension::D2,
        (0..RAMP_STEPS).flat_map(grey).collect(),
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    )
}

/// The vertex buffers of a node mesh: positions, normals, colours and places on the grey ramp.
#[derive(Default)]
struct Bufs {
    /// Positions.
    pos: Vec<[f32; 3]>,
    /// Unit normals, one per face.
    norm: Vec<[f32; 3]>,
    /// Linear colours.
    col: Vec<[f32; 4]>,
    /// Places on the grey ramp, one per face.
    uv: Vec<[f32; 2]>,
}

impl Bufs {
    /// Appends one pointed 5-sided spire in colour `rgba`, leaning `tilt` toward `ang`, `h` tall and
    /// `r` wide at its base.
    fn push_spire(&mut self, (ang, tilt, h, r): (f32, f32, f32, f32), rgba: [f32; 4]) {
        let tip = Vec3::new(ang.cos() * tilt * h, h, ang.sin() * tilt * h);
        let ring: [Vec3; 5] = std::array::from_fn(|k| {
            let a = TAU * k as f32 / 5.0;
            Vec3::new(
                a.cos() * r + ang.cos() * 0.18,
                0.0,
                a.sin() * r + ang.sin() * 0.18,
            )
        });
        for k in 0..5 {
            let (a, b) = (ring[k], ring[(k + 1) % 5]);
            let n = (tip - a).cross(b - a).normalize_or(Vec3::Y);
            self.pos
                .extend([b.to_array(), a.to_array(), tip.to_array()]);
            self.norm.extend([n.to_array(); 3]);
            self.col.extend([rgba; 3]);
            self.uv.extend([[ramp_u(shade(n)), 0.5]; 3]);
        }
    }

    /// Returns the flat-shaded triangle list of the buffers.
    fn mesh(self) -> Mesh {
        let count = self.pos.len() as u32;
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.norm)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_indices(Indices::U32((0..count).collect()))
    }
}

/// Builds the node mesh of `mineral`, growing up its Y axis: a cluster of five tall crystal spires, or
/// five squat lumps of ore spread wide.
pub(crate) fn build_node_mesh(mineral: Mineral, seed: u64) -> Mesh {
    let mut rng = Rng::new(seed);
    let tone = mineral.linear();
    let (tall, wide, lean) = if crystal(mineral) {
        (1.0, 1.0, 0.38)
    } else {
        (0.42, 1.45, 0.9)
    };
    let mut bufs = Bufs::default();
    for spire in 0..5 {
        let ang = TAU * spire as f32 / 5.0 + rng.unit() as f32 * 0.6;
        let (h, r) = if spire == 0 {
            (1.2, 0.36)
        } else {
            (0.6 + rng.unit() as f32 * 0.4, 0.24)
        };
        let params = (
            ang,
            if spire == 0 { 0.06 } else { lean },
            h * tall,
            r * wide,
        );
        let s = 0.85 + spire as f32 * 0.06;
        let rgba = [tone[0] * s, tone[1] * s, tone[2] * s, 1.0];
        bufs.push_spire(params, rgba);
    }
    bufs.mesh()
}
