//! The geometry of the marks: every effect is drawn as quads, each a tapered band from a base to a
//! tip with a colour at each end, written into its share of the one mesh. Sizes grow to full in the
//! first quarter of a life and fade over the rest, and nothing is drawn under [`LEAST_ROWS`] rows.

use bevy::prelude::*;

use super::burst::{flash, rake, star, streaks};
use super::floor::{cracks, dash, puffs, ring};
use super::fx::Effect;
use super::look::Form;
use super::tune::{LEAST_ROWS, POP, ROW};

/// The eye as the marks see it, in the frame of the canvas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// Where the eye is.
    pub eye: Vec3,
    /// The right of the picture.
    pub right: Vec3,
    /// The up of the picture.
    pub up: Vec3,
    /// The way the eye looks.
    pub ahead: Vec3,
}

/// One quad: corners 0 and 1 at its base, 2 and 3 at its tip, and the colour with opacity of each
/// end.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Quad {
    /// The four corners.
    pub corners: [Vec3; 4],
    /// Colour and opacity at the base.
    pub base: [f32; 4],
    /// Colour and opacity at the tip.
    pub tip: [f32; 4],
}

/// Returns how grown and how strong an effect is at `share` of its life, each 0 to 1: it grows to
/// full in the first [`POP`] of its life, easing out, and fades over the rest.
pub fn curve(share: f32) -> (f32, f32) {
    let rise = 1.0 - (share / POP).min(1.0);
    let fall = ((share - POP) / (1.0 - POP)).clamp(0.0, 1.0);
    (1.0 - rise * rise, 1.0 - fall * fall)
}

/// Returns the least size in metres of a mark at `at` seen from `view`: [`LEAST_ROWS`] rows.
pub fn least(view: &View, at: Vec3) -> f32 {
    LEAST_ROWS * ROW * view.eye.distance(at)
}

/// Returns colour `rgb` at opacity `alpha`.
pub fn rgba(rgb: Vec3, alpha: f32) -> [f32; 4] {
    rgb.extend(alpha.clamp(0.0, 1.0)).to_array()
}

/// Returns the corners of a band from `from` to `to`, `widths` wide at each end, lying across
/// `facing`: the way to the eye for a band that faces it, the up of the ground for one laid on it.
pub fn band(from: Vec3, to: Vec3, widths: (f32, f32), facing: Vec3) -> [Vec3; 4] {
    let side = (to - from).cross(facing).normalize_or_zero();
    let (a, b) = (side * 0.5 * widths.0, side * 0.5 * widths.1);
    [from - a, from + a, to + b, to - b]
}

/// Draws `effect` seen from `view` into `out`, and returns the number of quads written; the others
/// are left as they were.
pub fn draw(effect: &Effect, view: &View, out: &mut [Quad]) -> usize {
    match effect.spec.form {
        Form::Star(spikes) => star(effect, view, spikes, out),
        Form::Streaks(count) => streaks(effect, view, count, out),
        Form::Rake => rake(effect, view, out),
        Form::Flash => flash(effect, view, out),
        Form::Ring => ring(effect, view, false, out),
        Form::Floor => ring(effect, view, true, out),
        Form::Cracks => cracks(effect, out),
        Form::Puffs(count) => puffs(effect, view, count, out),
        Form::Dash => dash(effect, view, out),
    }
}
