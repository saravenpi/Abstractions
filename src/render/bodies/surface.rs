//! The surface textures of a far body: the six baked faces of its ball as textures of six layers
//! with all their mipmaps, read smoothly. The colour texture holds the colour in sRGB and the
//! share of sea in alpha, so a dot reads the mean of its surface and a disc every coast; the
//! relief texture holds how far the ground leans from level, so a disc shows its mountains in
//! the light of its star and a dot, where the leans of its hills cancel out, shows none, and in
//! alpha the share of the open sky each texel sees.
//!
//! Each face is encoded on the task that baked it, so the numbers of a face are let go as soon as
//! its bytes are made: the finest level holds 25 million texels.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};

use crate::world::globe::far::Map;

/// Bytes of one texel.
const TEXEL: usize = 4;

/// Which texture of a ball is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The colour and the sea.
    Colour,
    /// The lean of the ground.
    Relief,
}

impl Kind {
    /// Returns the format of the texture: sRGB colour, or plain numbers for the lean, each
    /// component of it from -1 to 1 stored from 0 to 1.
    pub fn format(self) -> TextureFormat {
        match self {
            Kind::Colour => TextureFormat::Rgba8UnormSrgb,
            Kind::Relief => TextureFormat::Rgba8Unorm,
        }
    }
}

/// Returns the mipmap levels of a square texture of `side` texels, down to one texel.
pub fn mips(side: usize) -> u32 {
    side.max(1).ilog2() + 1
}

/// Returns the bytes a texture of faces of `side` texels takes with its mipmaps.
pub fn bytes(side: usize) -> usize {
    let layer: usize = (0..mips(side)).map(|k| (side >> k).max(1).pow(2)).sum();
    6 * layer * TEXEL
}

/// Returns `texels`, a square of `side` texels, at half the side: each the mean of the four it
/// covers.
pub fn halve(texels: &[Vec4], side: usize) -> Vec<Vec4> {
    let half = (side / 2).max(1);
    let at = |i: usize, j: usize| texels[j.min(side - 1) * side + i.min(side - 1)];
    let mean = |k: usize| {
        let (i, j) = (2 * (k % half), 2 * (k / half));
        (at(i, j) + at(i + 1, j) + at(i, j + 1) + at(i + 1, j + 1)) * 0.25
    };
    (0..half * half).map(mean).collect()
}

/// Adds `texels` to `bytes` as `kind` stores them: the linear colour encoded to sRGB and the
/// share of sea as it is, or the lean moved from -1 to 1 onto 0 to 1 and the open sky as it is.
fn encode(texels: &[Vec4], bytes: &mut Vec<u8>, kind: Kind) {
    let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    let colour = |value: f32| byte(Srgba::gamma_function_inverse(value));
    let lean = |value: f32| byte(0.5 + 0.5 * value);
    for t in texels {
        bytes.extend(match kind {
            Kind::Colour => [colour(t.x), colour(t.y), colour(t.z), byte(t.w)],
            Kind::Relief => [lean(t.x), lean(t.y), lean(t.z), byte(t.w)],
        });
    }
}

/// Returns the bytes of the layer `kind` of `map`, followed by its mipmaps, as the texture is laid
/// out on upload.
pub fn layer(map: &Map, kind: Kind) -> Vec<u8> {
    let side = map.side;
    let first = match kind {
        Kind::Colour => &map.texels,
        Kind::Relief => &map.tilts,
    };
    let mut bytes = Vec::with_capacity(bytes(side) / 6);
    encode(first, &mut bytes, kind);
    let (mut level, mut size) = (halve(first, side), side / 2);
    while size >= 1 {
        encode(&level, &mut bytes, kind);
        if size == 1 {
            break;
        }
        level = halve(&level, size);
        size /= 2;
    }
    bytes
}

/// Returns the texture `kind` of six faces of `side` texels whose layers, each with its mipmaps,
/// follow each other in `data`, read smoothly between texels and mipmaps. It lives only on the GPU
/// once uploaded.
pub fn image(data: Vec<u8>, side: usize, kind: Kind) -> Image {
    let side = side as u32;
    let size = Extent3d {
        width: side,
        height: side,
        depth_or_array_layers: 6,
    };
    let mut image = Image::new_uninit(
        size,
        TextureDimension::D2,
        kind.format(),
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = mips(side as usize);
    image.data = Some(data);
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    image.sampler = ImageSampler::linear();
    image
}
