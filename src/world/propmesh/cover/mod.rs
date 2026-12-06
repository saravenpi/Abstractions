//! Coverings: the two materials of the plants near the camera, both drawn from one atlas baked once into a
//! tint, a normal map and a roughness map. Wood is opaque and wears a bark by species. Leaves are cut out of
//! their tile, show both faces, let the light through and sway in the wind: see [`sway`]. The colours stay
//! in the mesh, and both materials keep the light, the season and the haze of the ground material.

mod atlas;
mod bake;
mod coverage;
mod leafage;
mod relief;
mod sway;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_coverage;
#[cfg(test)]
mod tests_sway;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub use atlas::{Bark, Leaf, bark_v, centre, tile};
pub use bake::maps;
pub use sway::{LeafMaterial, plugin};

use crate::world::ground::{Daylit, GroundMaterial};
use crate::world::props::PropAssets;
use coverage::CUTOFF;
use sway::Swaying;

/// Share of the light that falls on the back of a leaf and shows through it.
const THROUGH: f32 = 0.35;

/// Returns the texture of `texels`, every level of a map of the atlas, in `format`: repeated along the trunk,
/// held at the edges across it, and read smoothly.
fn image(texels: &[u8], format: TextureFormat) -> Image {
    let size = Extent3d {
        width: atlas::SIDE as u32,
        height: atlas::SIDE as u32,
        depth_or_array_layers: 1,
    };
    let usage = RenderAssetUsages::default();
    let mut image = Image::new_uninit(size, TextureDimension::D2, format, usage);
    image.data = Some(texels.to_vec());
    image.texture_descriptor.mip_level_count = bake::LEVELS;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::ClampToEdge,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// Returns the standard material of the wood of near plants, with the maps of the atlas added to `images`.
/// The tint of the maps is made up for, so a surface is as bright on average as the plain material drawn
/// from afar.
fn wood(images: &mut Assets<Image>) -> StandardMaterial {
    let maps = maps();
    let linear = TextureFormat::Rgba8Unorm;
    let lift = 1.0 / (1.0 - 0.5 * bake::SHADE);
    StandardMaterial {
        base_color: Color::linear_rgb(lift, lift, lift),
        base_color_texture: Some(images.add(image(&maps.tint, TextureFormat::Rgba8UnormSrgb))),
        normal_map_texture: Some(images.add(image(&maps.normal, linear))),
        metallic_roughness_texture: Some(images.add(image(&maps.rough, linear))),
        perceptual_roughness: 1.0,
        reflectance: 0.05,
        ..default()
    }
}

/// Returns the material of the wood and the material of the leaves of near plants, lit like the ground of
/// `assets`, the leaves swaying in the wind of the texture `wind`, with the maps of the atlas added to
/// `images`.
pub fn materials(
    assets: &PropAssets,
    wind: Handle<Image>,
    images: &mut Assets<Image>,
) -> (GroundMaterial, LeafMaterial) {
    let wood = wood(images);
    let leaf = StandardMaterial {
        alpha_mode: AlphaMode::Mask(CUTOFF),
        double_sided: false,
        cull_mode: None,
        diffuse_transmission: THROUGH,
        reflectance: 0.3,
        ..wood.clone()
    };
    let still = Daylit {
        place: assets.place.clone(),
        turf: default(),
        season: assets.season.clone(),
        ..default()
    };
    let swaying = Swaying {
        place: assets.place.clone(),
        turf: default(),
        season: assets.season.clone(),
        wind,
    };
    let wood = GroundMaterial {
        base: wood,
        extension: still,
    };
    let leaf = LeafMaterial {
        base: leaf,
        extension: swaying,
    };
    (wood, leaf)
}
