//! Tuning of the separation of creatures from each other.

/// Pairwise passes of separation in one frame, a count: each pass meets the bodies where the one before
/// left them, so a crowd settles without overlap.
pub(super) const PASSES: usize = 3;

/// Share of an overlap with a tail undone in one pass, a ratio from 0 to 1: a swaying tail pushes
/// softly, so two animals side by side do not jitter.
pub(super) const LASH_SHARE: f64 = 0.5;

/// Radius of the tail capsule as a share of the radius of the body capsule, a ratio.
pub(super) const LASH_GIRTH: f32 = 0.35;
