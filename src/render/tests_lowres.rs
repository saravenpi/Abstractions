//! The fit of the game image to the window: native (`1.0`), three-quarter (`0.75`) and half
//! (`0.5`) render scales with no cropping, keeping at least 32 pixels on a side for mips.

use bevy::prelude::*;

use super::lowres::Fit;

/// Returns why the fit of a window of `physical` pixels fails to cover it natively, or nothing
/// when it does.
fn uncovered(physical: UVec2, scale: f32) -> Option<String> {
    let fit = Fit::of(physical, scale);
    let cover = fit.cover();
    let shown = fit.shown();
    let checks = [
        (fit.scale == 1, "scale is not 1"),
        (fit.margin == UVec2::ZERO, "non-zero margin"),
        (cover.min == Vec2::ZERO, "the image starts inside"),
        (
            cover.max.cmpge(physical.as_vec2()).all(),
            "the image ends inside",
        ),
        (
            (shown.size() - fit.size.as_vec2()).abs().max_element() < 1e-3,
            "shown does not match render size",
        ),
        (
            (cover.size() - physical.as_vec2()).abs().max_element() < 1e-3,
            "cover does not match physical window",
        ),
    ];
    let failed = checks.iter().find(|(held, _)| !held)?;
    Some(format!("{physical} @ {scale}: {} ({fit:?})", failed.1))
}

/// Common windows in physical pixels scale cleanly at 100%, 75% and 50%.
#[test]
fn common_windows_get_scaled_sizes() {
    let cases = [
        ((1280, 720), 1.0, (1280, 720)),
        ((1920, 1080), 1.0, (1920, 1080)),
        ((1920, 1080), 0.75, (1440, 810)),
        ((1920, 1080), 0.5, (960, 540)),
        ((2560, 1440), 0.75, (1920, 1080)),
        ((3840, 2160), 0.5, (1920, 1080)),
    ];
    for ((w, h), factor, (rx, ry)) in cases {
        let fit = Fit::of(UVec2::new(w, h), factor);
        assert_eq!(
            (fit.scale, fit.size),
            (1, UVec2::new(rx, ry)),
            "{w}x{h}@{factor}"
        );
    }
}

/// Every window resolves cleanly across all render scales without cropping or stretching.
#[test]
fn the_picture_covers_every_window_at_each_scale() {
    for factor in [0.5, 0.75, 1.0] {
        for h in [720, 1080, 1440, 1664, 2160] {
            assert_eq!(uncovered(UVec2::new(h * 16 / 9, h), factor), None);
        }
        for w in (480..4000).step_by(71) {
            for h in (270..2400).step_by(43) {
                assert_eq!(uncovered(UVec2::new(w, h), factor), None);
            }
        }
    }
}

/// A tiny or empty window still gets an image big enough for the mip chains of the effects.
#[test]
fn tiny_windows_keep_a_usable_image() {
    assert_eq!(Fit::of(UVec2::ZERO, 1.0).size, UVec2::splat(32));
    assert_eq!(Fit::of(UVec2::new(100, 20), 0.5).size, UVec2::new(50, 32));
}
