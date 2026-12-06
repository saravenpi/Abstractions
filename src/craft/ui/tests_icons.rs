//! Tests of the pictures of tools on the hotbar: a picture lands on whole pixels at every
//! interface size.

use bevy::math::Vec2;

use super::glyph::{HUD, snap};
use crate::settings::InterfaceSize;
use crate::ui::ui_scale;

/// Every scale the interface takes at the supported windows and sizes, times every screen density.
fn scales() -> Vec<(f32, f32)> {
    let windows = [
        Vec2::new(960.0, 540.0),
        Vec2::new(1280.0, 720.0),
        Vec2::new(1920.0, 1080.0),
        Vec2::new(2560.0, 1440.0),
    ];
    let interface = windows
        .into_iter()
        .flat_map(|window| InterfaceSize::ALL.map(|size| ui_scale(window, size)));
    interface
        .flat_map(|scale| [1.0, 1.25, 1.5, 2.0].map(|density| (scale, density)))
        .collect()
}

/// At every window, interface size and screen density, a picture covers a whole number of
/// physical pixels, its node exactly that many, and at a density of one it keeps its own size.
#[test]
fn pictures_are_pixel_aligned_at_every_interface_size() {
    for ((scale, density), size) in scales().into_iter().map(|s| (s, HUD)) {
        let (pixels, logical) = snap(size, scale * density);
        assert!(pixels >= 1);
        assert!(
            (logical * scale * density - pixels as f32).abs() < 1e-3,
            "{size} {scale}"
        );
        assert!(density != 1.0 || logical == size, "{size} at {scale}");
    }
}
