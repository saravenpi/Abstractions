//! The palette of a coat, after No Man's Sky (Grant Duncan, GDC 2015,
//! https://www.youtube.com/watch?v=vcEA41eBOGs): no random colour, a base colour, and marks in a
//! related, duller colour that blends with it.

use super::super::math::{at_luma, luma, mix};
use super::tune::{DARK_GROUND, MARK_DARK, MARK_HUE, MARK_PALE, MARK_SAT};
use crate::life::{Species, Tissue};

/// Returns the saturation of a linear RGB colour, 0 for a grey to 1 for a pure hue.
pub fn saturation(colour: [f32; 3]) -> f32 {
    let most = colour.iter().copied().fold(0.0, f32::max);
    let least = colour.iter().copied().fold(1.0, f32::min);
    match most > 1e-4 {
        true => (most - least).max(0.0) / most,
        false => 0.0,
    }
}

/// Returns `colour` with its luminance and hue kept and its saturation brought down to at most `most`.
fn mute(colour: [f32; 3], most: f32) -> [f32; 3] {
    let (grey, top) = (luma(colour), colour.iter().copied().fold(0.0, f32::max));
    let spread = top - colour.iter().copied().fold(1.0, f32::min);
    let room = spread - most * (top - grey);
    let keep = match saturation(colour) > most && room > 1e-6 {
        true => (most * grey / room).clamp(0.0, 1.0),
        false => 1.0,
    };
    mix([grey; 3], colour, keep)
}

/// Returns the colour of the marks of `species` on the `colour` of its hide tissue `ground`: mostly the
/// hue of the hide, tinted by its first other tissue, no more saturated than [`MARK_SAT`] of the hide,
/// and dark on a pale ground or pale on a dark one, so a pattern always reads.
pub fn mark(species: &Species, ground: Option<&Tissue>, colour: [f32; 3]) -> [f32; 3] {
    let other = species
        .tissues
        .iter()
        .find(|t| ground.is_none_or(|g| !std::ptr::eq(*t, g)));
    let tint = mix(colour, other.map_or(colour, |t| t.colour), MARK_HUE);
    let hue = mute(tint, MARK_SAT * saturation(colour));
    let base = luma(colour);
    match base.powf(1.0 / 2.2) < DARK_GROUND {
        true => at_luma(hue, base + (1.0 - base) * MARK_PALE),
        false => at_luma(hue, base * MARK_DARK),
    }
}
