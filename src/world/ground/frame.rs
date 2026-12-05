//! The planet frame the ground materials are laid in, handed to the shader as four texels.
//!
//! The render axes turn and the render origin moves each time the anchor is rebased, so a texture laid in
//! render space would slide over the ground. The shader lays it in the planet frame: the turn from render
//! axes to frame axes, then the render origin in the frame. The origin is wrapped by [`PERIOD`] in 64 bits,
//! a whole number of repeats of every map, so the 32-bit shader keeps millimetres on a planet of any size.

use bevy::asset::RenderAssetUsages;
use bevy::math::{DMat3, DVec3};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::load::GroundLayers;
use super::tune::PERIOD;
use crate::space::Anchor;

/// Texels of the frame: the three columns of the turn from render axes to frame axes, then the wrapped
/// origin with 1 in w once it is written.
pub const TEXELS: usize = 4;

/// Returns the texels of the frame of `anchor`, in the order `probe_at` of `ground/layers.wesl` reads them.
pub fn texels(anchor: &Anchor) -> [Vec4; TEXELS] {
    let to_frame = DMat3::from_quat(anchor.rotation.inverse());
    let origin = anchor.origin.rem_euclid(DVec3::splat(PERIOD));
    let column = |c: DVec3| c.as_vec3().extend(0.0);
    [
        column(to_frame.x_axis),
        column(to_frame.y_axis),
        column(to_frame.z_axis),
        origin.as_vec3().extend(1.0),
    ]
}

/// Returns `texels` as the bytes of the frame texture, four 32 bit floats each.
fn bytes(texels: &[Vec4; TEXELS]) -> [u8; 16 * TEXELS] {
    let mut out = [0; 16 * TEXELS];
    let numbers = texels.iter().flat_map(|texel| texel.to_array());
    for (slot, number) in out.as_chunks_mut::<4>().0.iter_mut().zip(numbers) {
        *slot = number.to_le_bytes();
    }
    out
}

/// Builds the frame texture, all zero: no frame yet, so the shader keeps the plain colour.
pub fn frame_map() -> Image {
    let size = Extent3d {
        width: TEXELS as u32,
        height: 1,
        depth_or_array_layers: 1,
    };
    let usage = RenderAssetUsages::default();
    Image::new(
        size,
        TextureDimension::D2,
        vec![0; 16 * TEXELS],
        TextureFormat::Rgba32Float,
        usage,
    )
}

/// Writes the frame of the anchor into the frame texture of the ground materials, in place, whenever it
/// changed: after a rebase, a landing or a new planet.
pub fn follow(anchor: Res<Anchor>, layers: Res<GroundLayers>, mut images: ResMut<Assets<Image>>) {
    let written = bytes(&texels(&anchor));
    let image = images.get(&layers.frame);
    if image.is_none_or(|image| image.data.as_deref() == Some(&written[..])) {
        return;
    }
    let Some(mut image) = images.get_mut(&layers.frame) else {
        return;
    };
    if let Some(data) = image.data.as_mut() {
        data.copy_from_slice(&written);
    }
}
