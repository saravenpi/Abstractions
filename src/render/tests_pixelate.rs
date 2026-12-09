//! The banding fades out where a game pixel is no wider than a window pixel.

use bevy::prelude::UVec2;

use super::{Fit, Pixelate};

/// Whole scales of 2 and up keep the banding, a scale of 1 drops it.
#[test]
fn only_a_scale_of_one_drops_the_banding() {
    assert_eq!(Pixelate::at(1).fade, 0.0);
    assert_eq!(Pixelate::at(2).fade, 1.0);
    assert_eq!(Pixelate::at(4).fade, 1.0);
    assert_eq!(Pixelate::default().fade, 1.0);
}

/// A small window fits at scale 1 and so drops the banding, a large one keeps it.
#[test]
fn small_windows_get_a_clean_picture() {
    let fade = |w: u32, h: u32| Pixelate::at(Fit::of(UVec2::new(w, h)).scale).fade;
    assert_eq!(fade(800, 450), 0.0);
    assert_eq!(fade(1920, 1080), 1.0);
}

/// The shader reads the fade.
#[test]
fn the_shader_reads_the_fade() {
    assert!(include_str!("pixelate.wgsl").contains("settings.fade"));
}
