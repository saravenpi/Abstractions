//! Test rig: contrast of text on a stack of glass fills over the blurred backdrop of a menu,
//! mixed in linear light. A render target in an sRGB format blends in linear light, and that is
//! the harder case for a light fill: it lightens what is under it more than a mix in sRGB.

use bevy::prelude::*;

use super::backdrop::{backdrop_luminance, contrast};
use super::color_rig::luminance;
use super::theme;

/// Lays `top` over a surface of luminance `under`, mixed in linear light, and returns the
/// luminance of the result.
pub fn laid(top: Color, under: f32) -> f32 {
    let top = top.to_srgba();
    luminance(top) * top.alpha + under * (1.0 - top.alpha)
}

/// Returns the luminance of `fills` laid one over the other, the first at the back, on the
/// backdrop of a menu over a scene of luminance `scene`.
pub fn stacked(fills: &[Color], scene: f32) -> f32 {
    let backdrop = backdrop_luminance(scene, theme::TINT);
    fills
        .iter()
        .fold(backdrop, |under, fill| laid(*fill, under))
}

/// Contrast of `text` on `fills` laid on the backdrop of a menu over a scene of luminance `scene`.
pub fn on_glass(text: Color, fills: &[Color], scene: f32) -> f32 {
    let back = stacked(fills, scene);
    contrast(laid(text, back), back)
}
