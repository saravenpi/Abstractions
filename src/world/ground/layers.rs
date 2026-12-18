//! The texture arrays of the ground materials and the block that describes them to the shader.
//!
//! Each map of every material is one layer of an array: the albedo array in sRGB, the pack array (normal,
//! roughness, height) in linear values, both with every mipmap level made at load by [`super::mips`]. A
//! sampler that repeats and filters across levels and at grazing angles reads both.

use bevy::asset::RenderAssetUsages;
use bevy::image::{
    CompressedImageFormats, ImageAddressMode, ImageSampler, ImageSamplerDescriptor, ImageType,
};
use bevy::math::Vec4;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, ShaderType, TextureDimension, TextureFormat, TextureViewDescriptor,
    TextureViewDimension,
};

use super::files;
use super::mips;
use super::tune::{ANISOTROPY, FAR, NEAR_TO_FAR, PERIOD, TILES, TO_PLAIN};
use crate::world::lands::GroundKind;

/// The ground materials as `ground/layers.wesl` reads them: the `Kinds` block.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct KindsUniform {
    /// Mean linear colour of each material in xyz, the side of its near repeat in metres in w.
    pub means: [Vec4; 8],
    /// Distances in metres where the near scale starts and ends giving way to the far one, then where the
    /// detail starts and ends fading to the plain colour.
    pub reach: Vec4,
    /// Period of the wrapped planet frame in metres, the factor from the near to the far repeat, 1 once the
    /// arrays are bound and 0 before, and 0.
    pub shape: Vec4,
}

impl KindsUniform {
    /// Returns the block of the materials of `kinds`, with the arrays bound when `bound`.
    pub fn of(kinds: &[GroundKind; 8], bound: bool) -> Self {
        Self {
            means: std::array::from_fn(|i| Vec3::from_array(kinds[i].mean).extend(TILES[i])),
            reach: Vec4::new(NEAR_TO_FAR.0, NEAR_TO_FAR.1, TO_PLAIN.0, TO_PLAIN.1),
            shape: Vec4::new(PERIOD as f32, FAR, f32::from(u8::from(bound)), 0.0),
        }
    }
}

/// The two texture arrays of the ground materials.
pub struct Arrays {
    /// The albedo of every material, sRGB.
    pub albedo: Image,
    /// The normal, roughness and height of every material, linear.
    pub pack: Image,
}

/// Returns the RGBA8 texels and side length of the square power-of-two PNG `file`, read as sRGB when
/// `srgb`, or nothing when it cannot be decoded or is not a square power-of-two RGBA8 image.
pub fn decode(file: &[u8], srgb: bool) -> Option<(Vec<u8>, u32)> {
    let (kind, formats) = (ImageType::Extension("png"), CompressedImageFormats::NONE);
    let usage = RenderAssetUsages::default();
    let image = Image::from_buffer(file, kind, formats, srgb, ImageSampler::Default, usage).ok()?;
    let (width, height) = (image.width(), image.height());
    let valid = width > 0 && width == height && width.is_power_of_two();
    let data = valid.then_some(image.data).flatten()?;
    (data.len() == (width as usize) * (width as usize) * 4).then_some((data, width))
}

/// Returns the sampler of the arrays: repeating along both axes, filtered between texels, between levels
/// and at grazing angles.
fn sampler() -> ImageSampler {
    let mut descriptor = ImageSamplerDescriptor::linear();
    descriptor.set_address_mode(ImageAddressMode::Repeat);
    descriptor.set_anisotropic_filter(ANISOTROPY);
    ImageSampler::Descriptor(descriptor)
}

/// Packs `data` into a `D2Array` image of `layers` square textures of side `side` with mipmaps, in sRGB when
/// `srgb`.
fn texture(data: Vec<u8>, side: u32, layers: u32, srgb: bool) -> Image {
    let format = match srgb {
        true => TextureFormat::Rgba8UnormSrgb,
        false => TextureFormat::Rgba8Unorm,
    };
    let size = Extent3d {
        width: side,
        height: side,
        depth_or_array_layers: layers,
    };
    let usage = RenderAssetUsages::RENDER_WORLD;
    let mut image = Image::new_uninit(size, TextureDimension::D2, format, usage);
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = mips::levels(side);
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    image.sampler = sampler();
    image
}

/// Returns the array of the PNG `files`, one layer each of matching square power-of-two size with every
/// mipmap level, in sRGB when `srgb`, or nothing when empty, unreadable or mismatched in size.
pub fn array(files: &[Vec<u8>], srgb: bool) -> Option<Image> {
    let mut layers = files.iter();
    let (first, side) = decode(layers.next()?, srgb)?;
    let mut data = mips::chain(first, side, srgb);
    for file in layers {
        let (texels, layer_side) = decode(file, srgb)?;
        if layer_side != side {
            return None;
        }
        data.extend(mips::chain(texels, side, srgb));
    }
    Some(texture(data, side, files.len() as u32, srgb))
}

/// Builds both arrays from the ground files on disk, or nothing when a file cannot be read. It reads only
/// the files and is safe on any thread.
pub fn build() -> Option<Arrays> {
    let albedo = files::load("albedo")?;
    let pack = files::load("pack")?;
    Some(Arrays {
        albedo: array(&albedo, true)?,
        pack: array(&pack, false)?,
    })
}
