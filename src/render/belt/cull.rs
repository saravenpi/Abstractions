//! Which belt rocks are drawn at all: a rock too small to cover a pixel is drawn only as a dot,
//! and only when it is bright enough to see as one.

use super::tune::{DOT_ANGLE, FADE_BAND, FAINTEST};

/// Returns whether a rock is drawn at all, from its angular radius `angle` in radians as seen and
/// whether it is bright enough to see as a dot: it shows its true shape when it spans a dot, a
/// dot when it is bright, and nothing when it is neither, so a faint speck never shimmers.
pub(super) fn shown(angle: f64, bright: bool) -> bool {
    angle >= DOT_ANGLE || bright
}

/// Returns how much of a dot shows for a rock of apparent magnitude `seen`: all of it
/// [`FADE_BAND`] magnitudes below [`FAINTEST`], none at [`FAINTEST`], and a straight ramp between.
pub(super) fn fade(seen: f64) -> f64 {
    ((FAINTEST - seen) / FADE_BAND).clamp(0.0, 1.0)
}
