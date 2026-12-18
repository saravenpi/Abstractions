//! Subtle red-to-orange accent tint shift for PBR materials and RGBA8 textures.
//!
//! Used when loading `.glb` models whose red accents should match the suit's warm orange trim
//! while leaving grey, white, dark hull and cool pixels untouched.

use bevy::prelude::*;

/// Shifts a single sRGB green value toward warm orange (`0.42 * r`) when red dominates.
fn shift_srgb(r: f32, g: f32, b: f32) -> f32 {
    if r <= g * 1.4 || r <= b * 1.4 {
        return g;
    }
    let redness = ((r - g.max(b)) / r.max(1e-6)).clamp(0.0, 1.0);
    let target = 0.42 * r;
    if target > g {
        g + (target - g) * redness
    } else {
        g
    }
}

/// Shifts red-dominant `base_color` and `emissive` tints on `material` toward warm orange.
pub fn shift_red_to_orange(material: &mut StandardMaterial) {
    let base = material.base_color.to_srgba();
    let green = shift_srgb(base.red, base.green, base.blue);
    material.base_color = Color::srgba(base.red, green, base.blue, base.alpha);
    if material.emissive != LinearRgba::BLACK {
        let e = material.emissive;
        let peak = e.red.max(e.green).max(e.blue).max(1.0);
        let srgb = Srgba::from(LinearRgba::rgb(e.red / peak, e.green / peak, e.blue / peak));
        let shifted = shift_srgb(srgb.red, srgb.green, srgb.blue);
        let lit = LinearRgba::from(Srgba::rgb(srgb.red, shifted, srgb.blue));
        material.emissive =
            LinearRgba::new(lit.red * peak, lit.green * peak, lit.blue * peak, e.alpha);
    }
}

/// Shifts red-dominant pixels in an 8-bit `RGBA` buffer toward warm orange, leaving alpha and
/// neutral or cool pixels unchanged.
pub fn shift_red_to_orange_rgba(pixels: &mut [u8]) {
    for px in pixels.chunks_exact_mut(4) {
        let (r, g, b) = (
            f32::from(px[0]) / 255.0,
            f32::from(px[1]) / 255.0,
            f32::from(px[2]) / 255.0,
        );
        let shifted = shift_srgb(r, g, b);
        px[1] = (shifted * 255.0).round().clamp(0.0, 255.0) as u8;
    }
}
