//! Baking a covering into the three maps a material reads: a tint that darkens the hollows, a normal
//! map of the relief and a roughness map, each with its smaller levels so the detail does not shimmer
//! from a distance.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::Finish;
use super::relief::height;
use crate::life::body::fine::Cover;

/// Texels along one side of a map.
pub const SIDE: usize = 256;

/// Slope of the surface for a height step of 1 between the texels on both sides of one: the relief
/// stands a hundredth of a repeat high at depth 1.
const RELIEF: f32 = 1.28;

/// The maps of one covering, four bytes per texel, row by row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maps {
    /// Grey tint in sRGB, opaque.
    pub tint: Vec<u8>,
    /// Tangent space normals, green up.
    pub normal: Vec<u8>,
    /// Roughness in green, no metal in blue.
    pub rough: Vec<u8>,
}

/// Returns `v` from 0 to 1 as a byte.
fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Returns the maps of `cover` finished as `finish`.
pub fn maps(cover: Cover, finish: &Finish) -> Maps {
    let share = |i: usize| (i as f32 + 0.5) / SIDE as f32;
    let field: Vec<f32> = (0..SIDE * SIDE)
        .map(|i| height(cover, share(i % SIDE), share(i / SIDE)))
        .collect();
    let at = |x: usize, y: usize| field[(y % SIDE) * SIDE + x % SIDE];
    let mut maps = Maps {
        tint: Vec::with_capacity(4 * SIDE * SIDE),
        normal: Vec::with_capacity(4 * SIDE * SIDE),
        rough: Vec::with_capacity(4 * SIDE * SIDE),
    };
    for i in 0..SIDE * SIDE {
        let (x, y) = (i % SIDE, i / SIDE);
        let across = at(x + 1, y) - at(x + SIDE - 1, y);
        let down = at(x, y + 1) - at(x, y + SIDE - 1);
        let slope = Vec2::new(across, down) * finish.depth * RELIEF;
        let n = Vec3::new(-slope.x, slope.y, 1.0).normalize();
        let tint = byte((1.0 - finish.shade * (1.0 - at(x, y))).powf(1.0 / 2.2));
        let rough = byte(finish.rough[0] + (finish.rough[1] - finish.rough[0]) * at(x, y));
        maps.tint.extend([tint, tint, tint, 255]);
        maps.normal
            .extend([0.5 + 0.5 * n.x, 0.5 + 0.5 * n.y, 0.5 + 0.5 * n.z, 1.0].map(byte));
        maps.rough.extend([255, rough, 0, 255]);
    }
    maps
}

/// Returns the level half as wide as `texels`, a square level `side` texels wide: each texel the mean
/// of four.
fn halve(texels: &[u8], side: usize) -> Vec<u8> {
    let half = side / 2;
    let mean = |x: usize, y: usize, channel: usize| {
        let at = |dx: usize, dy: usize| {
            u32::from(texels[4 * ((2 * y + dy) * side + 2 * x + dx) + channel])
        };
        ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8
    };
    (0..4 * half * half)
        .map(|i| mean((i / 4) % half, (i / 4) / half, i % 4))
        .collect()
}

/// Returns `texels`, a level [`SIDE`] wide, followed by every smaller level down to one texel, and
/// the number of levels.
pub fn chain(texels: Vec<u8>) -> (Vec<u8>, u32) {
    let mut all = texels.clone();
    let (mut level, mut side, mut levels) = (texels, SIDE, 1);
    while side > 1 {
        level = halve(&level, side);
        side /= 2;
        levels += 1;
        all.extend(&level);
    }
    (all, levels)
}

/// Returns the texture of `texels` in `format` with all its levels, repeated in both directions and
/// read smoothly.
pub fn image(texels: Vec<u8>, format: TextureFormat) -> Image {
    let (data, levels) = chain(texels);
    let size = Extent3d {
        width: SIDE as u32,
        height: SIDE as u32,
        depth_or_array_layers: 1,
    };
    let usage = RenderAssetUsages::default();
    let mut image = Image::new_uninit(size, TextureDimension::D2, format, usage);
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}
