//! The fur texture: across, clumps of strands of different heights; down, one row per height above
//! the skin. A shell of fur reads the row of its height, so the texture cuts it away between the
//! clumps that do not reach it. Each row is paler than the one under it, dark roots to pale tips. The
//! last row is for what is not fur on a furred part: whole and plain.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::fauna::tune::{FUR_LIFT, FUR_ROOT};
use crate::life::body::fine::strand;

/// Texels across the fur texture.
pub const WIDE: usize = 64;

/// Rows of the fur texture, the last one plain. The hide coordinates of the shells are laid for it.
pub const ROWS: usize = 16;

/// Returns `v` from 0 to 1 in linear light as an sRGB byte.
fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8
}

/// Returns the texels of the fur texture, four bytes each, row by row: a grey tint, and whole where
/// the fur stands at least as high as the row.
pub fn texels() -> Vec<u8> {
    let mut texels = Vec::with_capacity(4 * WIDE * ROWS);
    for row in 0..ROWS {
        let height = row as f32 / (ROWS - 2) as f32;
        for column in 0..WIDE {
            let stands = strand((column as f32 + 0.5) / WIDE as f32);
            let (tint, whole) = match row + 1 == ROWS {
                true => (1.0 / FUR_LIFT, true),
                false => (FUR_ROOT + (1.0 - FUR_ROOT) * height, stands >= height),
            };
            let tint = byte(tint);
            texels.extend([tint, tint, tint, if whole { 255 } else { 0 }]);
        }
    }
    texels
}

/// Returns the fur texture: repeated across, held at its edges down, read smoothly, with no smaller
/// levels, which would blend the heights into one another.
fn image() -> Image {
    let size = Extent3d {
        width: WIDE as u32,
        height: ROWS as u32,
        depth_or_array_layers: 1,
    };
    let (format, usage) = (TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
    let mut image = Image::new_uninit(size, TextureDimension::D2, format, usage);
    image.data = Some(texels());
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::ClampToEdge,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// Returns the material of fur with its texture added to `images`: matt, cut away where the texture
/// is not whole, and as bright on average as the plain material drawn from afar.
pub fn material(images: &mut Assets<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::linear_rgb(FUR_LIFT, FUR_LIFT, FUR_LIFT),
        base_color_texture: Some(images.add(image())),
        perceptual_roughness: 0.95,
        reflectance: 0.2,
        alpha_mode: AlphaMode::Mask(0.5),
        ..default()
    }
}
