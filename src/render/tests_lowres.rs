//! The fit of the game image to the window: rows near 540, each game pixel a square of a whole
//! number of window pixels, and the image covering the window, centred, with less than one game
//! pixel cut off.

use bevy::prelude::*;

use super::lowres::Fit;
use super::tune::REFERENCE_ROWS;

/// Returns why the fit of a window of `physical` pixels fails to cover it exactly at its scale,
/// or nothing when it does.
fn uncovered(physical: UVec2) -> Option<String> {
    let fit = Fit::of(physical);
    let drawn = fit.size * fit.scale;
    let cover = fit.cover();
    let shown = fit.shown();
    let checks = [
        (drawn.cmpge(physical).all(), "the image falls short"),
        (
            drawn
                .saturating_sub(physical)
                .cmplt(UVec2::splat(fit.scale))
                .all(),
            "a whole pixel is cut",
        ),
        (cover.min.cmple(Vec2::ZERO).all(), "the image starts inside"),
        (
            cover.max.cmpge(physical.as_vec2()).all(),
            "the image ends inside",
        ),
        (
            (shown.size() * fit.scale as f32 - physical.as_vec2())
                .abs()
                .max_element()
                < 1e-3,
            "stretched",
        ),
        (fit.size.y <= REFERENCE_ROWS * 3 / 2, "too many rows"),
    ];
    let failed = checks.iter().find(|(held, _)| !held)?;
    Some(format!("{physical}: {} ({fit:?})", failed.1))
}

/// Common windows, in physical pixels, get the whole scale that keeps the rows nearest 540.
#[test]
fn common_windows_get_a_whole_scale() {
    let cases = [
        ((960, 540), 1, (960, 540)),
        ((1280, 720), 1, (1280, 720)),
        ((1920, 1080), 2, (960, 540)),
        ((2560, 1440), 3, (854, 480)),
        ((2560, 1664), 3, (854, 555)),
        ((2560, 1600), 3, (854, 534)),
        ((3440, 1440), 3, (1147, 480)),
        ((3840, 2160), 4, (960, 540)),
    ];
    for ((w, h), scale, (x, y)) in cases {
        let fit = Fit::of(UVec2::new(w, h));
        assert_eq!((fit.scale, fit.size), (scale, UVec2::new(x, y)), "{w}x{h}");
    }
}

/// The heights the owner plays at, and every other one, are drawn at a whole scale with the game
/// image covering the window and less than one game pixel cut off on either axis.
#[test]
fn the_picture_covers_every_window_at_a_whole_scale() {
    for h in [720, 1080, 1440, 1664, 2160] {
        assert_eq!(uncovered(UVec2::new(h * 16 / 9, h)), None);
    }
    for w in (480..4000).step_by(71) {
        for h in (270..2400).step_by(43) {
            assert_eq!(uncovered(UVec2::new(w, h)), None);
        }
    }
}

/// From 540 window rows up the image keeps between two thirds and one and a half times
/// [`REFERENCE_ROWS`], so no window is much blockier or much costlier than another.
#[test]
fn rows_stay_near_the_reference() {
    for h in (REFERENCE_ROWS..=2400).step_by(7) {
        let rows = Fit::of(UVec2::new(1920, h)).size.y;
        assert!(
            rows * 3 >= REFERENCE_ROWS * 2 && rows * 2 <= REFERENCE_ROWS * 3,
            "{h}: {rows}"
        );
    }
}

/// A tiny or empty window still gets an image big enough for the mip chains of the effects.
#[test]
fn tiny_windows_keep_a_usable_image() {
    assert_eq!(Fit::of(UVec2::ZERO).size, UVec2::splat(32));
    assert_eq!(Fit::of(UVec2::new(100, 20)).size.y, 32);
}
