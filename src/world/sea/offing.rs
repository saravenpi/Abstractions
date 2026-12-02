//! The open sea: the one look of deep water that the near sea and the flat sea of every terrain mesh share.
//!
//! The near sea used to turn into a plainly lit copy of the flat sea before it faded out, and that copy was
//! lighter than the water under the camera: a dark disc with a light sea around it. Now `offing.wesl` holds
//! one function for deep water seen from any distance. The water shader ends in it, and the ground shader
//! draws the flat sea of the terrain with it, from the numbers this module writes after the light of the
//! place and the cloud shadow in the light texture of the ground material.

use bevy::prelude::*;

use super::liquid::Liquid;
use super::uniform::WaterUniform;
use super::{Planet, SeaInputs};
use crate::render::{CloudShade, PlaceUniform};
use crate::world::props::PropAssets;

/// Texels the open sea adds to the light texture of the ground material.
pub const TEXELS: usize = 5;

/// Texel of the light texture the open sea starts at, `OFFING_AT` in `offing.wesl`.
pub const AT: usize = PlaceUniform::FIELDS + CloudShade::TEXELS;

/// Returns the texels `offing_from` of `offing.wesl` reads, from the values of the water shader: the sky
/// straight up, the sky at the horizon with the share the liquid mirrors, the deep liquid with its own
/// light, the star with the day at the camera, and the texel of the flat sea with whether a sea is `shown`.
pub fn texels(water: &WaterUniform, shown: bool) -> [Vec4; TEXELS] {
    let key = water.far.truncate().truncate();
    [
        water.zenith,
        water.horizon.truncate().extend(water.deep.w),
        water.deep.truncate().extend(water.shallow.w),
        water.sun_color,
        key.extend(f32::from(u8::from(shown))).extend(0.0),
    ]
}

/// Returns `texels` as the bytes of the light texture, four 32 bit floats each.
fn bytes(texels: &[Vec4; TEXELS]) -> [u8; 16 * TEXELS] {
    let mut out = [0; 16 * TEXELS];
    let numbers = texels.iter().flat_map(|texel| texel.to_array());
    for (slot, number) in out.as_chunks_mut::<4>().0.iter_mut().zip(numbers) {
        *slot = number.to_le_bytes();
    }
    out
}

/// Writes the open sea of the streamed planet into the light texture of the ground material, in place,
/// whenever it changed: the flat sea of the terrain is then drawn with the sky, the day and the liquid the
/// near sea is drawn with, whether the near sea shows or not.
pub fn write(
    inputs: SeaInputs,
    planet: Res<Planet>,
    assets: Option<Res<PropAssets>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(assets) = assets else {
        return;
    };
    let liquid = Liquid::of(&planet.globe);
    let water = inputs.uniform(Quat::IDENTITY).of(&liquid);
    let fresh = bytes(&texels(&water.over(planet.globe.lands()), liquid.shown));
    let span = 16 * AT..16 * (AT + TEXELS);
    let same = |image: &Image| {
        let data = image.data.as_deref();
        data.and_then(|data| data.get(span.clone())) == Some(&fresh[..])
    };
    if images.get(&assets.place).is_none_or(same) {
        return;
    }
    let Some(mut image) = images.get_mut(&assets.place) else {
        return;
    };
    if let Some(slot) = image.data.as_mut().and_then(|data| data.get_mut(span)) {
        slot.copy_from_slice(&fresh);
    }
}

/// Loads the shader module the water and the ground import as `package::world::sea::offing`. An app
/// without shaders, as in a test, loads nothing.
pub(super) fn plugin(app: &mut App) {
    if app.world().contains_resource::<Assets<Shader>>() {
        bevy::shader::load_shader_library!(app, "offing.wesl");
    }
}

#[cfg(test)]
#[path = "tests_offing.rs"]
mod tests;
