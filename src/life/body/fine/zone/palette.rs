//! The palette of a coat, after No Man's Sky (Grant Duncan, GDC 2015,
//! https://www.youtube.com/watch?v=vcEA41eBOGs): no random colour, a base colour, and marks in a
//! related, duller colour that blends with it. A species has one accent at most: the warning colour
//! of its venom, or the accent hue its whole planet shares, shown on a small feature only.

use bevy::math::Vec3;

use super::super::Look;
use super::super::math::{at_luma, luma, mix};
use super::family::flag;
use super::tune::{ACCENTED, DARK_GROUND, MARK_DARK, MARK_HUE, MARK_LEAN, MARK_PALE, MARK_SAT};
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

/// Returns the cosine between the chroma of `a` and the chroma of `b`, 1 for one hue; a grey has
/// every hue.
fn lean(a: [f32; 3], b: [f32; 3]) -> f32 {
    let chroma = |c: [f32; 3]| Vec3::from_array(c) - Vec3::splat(luma(c));
    let (a, b) = (chroma(a), chroma(b));
    match a.length() > 1e-5 && b.length() > 1e-5 {
        true => a.normalize().dot(b.normalize()),
        false => 1.0,
    }
}

/// Returns the colour of the marks of `species` on the `colour` its hide shows, whose tissue is
/// `ground`: the hue of the hide, tinted by its first other tissue as far as [`MARK_HUE`] and no
/// further than [`MARK_LEAN`] lets the hue turn, no more saturated than [`MARK_SAT`] of the hide,
/// and dark on a pale ground or pale on a dark one, so a pattern always reads.
pub fn mark(species: &Species, ground: Option<&Tissue>, colour: [f32; 3]) -> [f32; 3] {
    let other = species
        .tissues
        .iter()
        .find(|t| ground.is_none_or(|g| !std::ptr::eq(*t, g)));
    let other = other.map_or(colour, |t| t.colour);
    let mut tints = (0..5).map(|halved| mix(colour, other, MARK_HUE * 0.5f32.powi(halved)));
    let tint = tints.find(|tint| lean(*tint, colour) >= MARK_LEAN);
    let hue = mute(tint.unwrap_or(colour), MARK_SAT * saturation(colour));
    let base = luma(colour);
    let seen = base.powf(1.0 / 2.2);
    match seen < DARK_GROUND {
        true => at_luma(
            hue,
            (seen * MARK_PALE.0).min(MARK_PALE.1).max(seen).powf(2.2),
        ),
        false => at_luma(hue, base * MARK_DARK),
    }
}

/// Returns the one accent of the species of `look`, whose hide tissue is `hide` and whose marks have
/// the colour `mark`: the colour of its `toxic` tissue as a warning, else on some species the accent
/// of its planet or a near neighbour, else its mark colour, which is no accent at all.
pub fn accent(
    look: &Look,
    toxic: Option<&Tissue>,
    (hide, mark): (Option<&Tissue>, [f32; 3]),
) -> [f32; 3] {
    match (toxic, hide) {
        (Some(toxic), _) => toxic.colour,
        (None, Some(hide)) if look.roll(0xACC7) < ACCENTED => {
            flag(look.species.id.planet, look.roll(0x4EA2), hide.colour)
        }
        _ => mark,
    }
}
