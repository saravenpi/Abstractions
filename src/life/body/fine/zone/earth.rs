//! The natural colour of a hide. The chemistry of a tissue gives it any hue; an animal shows that hue
//! as an earth tone inside the band of its planet (`family`), duller and darker the heavier it is,
//! and only small scaled, feathered or wet species keep more of its strength. Horn, spikes and
//! plates are keratin: bone, grey, dark brown or black.
//!
//! The rule that mammals are drab follows their pigments (Caro 2005, "The adaptive significance of
//! coloration in mammals", BioScience 55(2):125-136); the ranges themselves are design rules, set in
//! `tune`. The colour of the tissue is left as it is for whatever else reads it.

use super::super::coat::Cover;
use super::super::math::{ease, lerp, mix};
use super::family::place;
use super::tune::{
    BAND, BOLD, BOLD_MASS, EARTH, GAMMA, HIDE_IN, HIDE_SAT, HIDE_SAT_MOST, HIDE_VALUE, KERATIN,
    PALE_HIDE, SHADES, VALUE_GAP,
};
use crate::life::{Habitat, Species};

/// Returns the hue in degrees, the saturation and the value of `colour`, each channel from 0 to 1.
pub fn hsv(colour: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = colour;
    let (top, low) = (r.max(g).max(b), r.min(g).min(b));
    let spread = top - low;
    if spread < 1e-5 || top < 1e-5 {
        return [0.0, 0.0, top];
    }
    let sixth = match top {
        t if t == r => ((g - b) / spread).rem_euclid(6.0),
        t if t == g => (b - r) / spread + 2.0,
        _ => (r - g) / spread + 4.0,
    };
    [60.0 * sixth, spread / top, top]
}

/// Returns the colour of hue `hue` in degrees, saturation `sat` and value `val`.
pub fn rgb([hue, sat, val]: [f32; 3]) -> [f32; 3] {
    let part = |n: f32| {
        let k = (n + hue / 60.0).rem_euclid(6.0);
        val - val * sat * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    [part(5.0), part(3.0), part(1.0)]
}

/// Returns a linear colour as display channels.
pub fn shown(colour: [f32; 3]) -> [f32; 3] {
    colour.map(|c| c.max(0.0).powf(1.0 / GAMMA))
}

/// Returns the earth hue in degrees that `hue` is pulled to, and the share of its saturation a
/// colour of that hue keeps, by [`EARTH`].
fn earth(hue: f32) -> (f32, f32) {
    let span = EARTH
        .windows(2)
        .find(|w| w[1].0 > w[0].0 && (w[0].0..w[1].0).contains(&hue));
    span.map_or((EARTH[0].1, EARTH[0].2), |w| {
        let t = (hue - w[0].0) / (w[1].0 - w[0].0);
        (lerp(w[0].1, w[1].1, t), lerp(w[0].2, w[1].2, t))
    })
}

/// Returns how bold the colours of `species` may be when `cover` is its hide, from 0 for the
/// dullest earth tones to 1 for the strength of its tissue: by its covering, and less the heavier
/// it is. Wet
/// tissue is bold at any size.
pub fn vivid(species: &Species, cover: Cover) -> f32 {
    let share = match (cover, species.role.habitat) {
        (Cover::Slick | Cover::Eye, _) => return 1.0,
        (Cover::Scales, _) | (Cover::Fur, Habitat::Air) => 1.0,
        (Cover::Fur | Cover::Horn, _) => BOLD.0,
        (Cover::Skin | Cover::Membrane, _) => BOLD.1,
        (Cover::Shell, _) => BOLD.2,
    };
    let (light, heavy) = BOLD_MASS;
    let weight = (species.history.mass.max(1e-3) / light).ln() / (heavy / light).ln();
    share * (1.0 - ease(weight))
}

/// Returns the display value of a hide whose tissue has the display value `val`, on a species as
/// bold as `vivid`. With the dice `shade` of the species, from 0 to 1, the hide is dark or pale and
/// never inside [`VALUE_GAP`], so the species of one planet differ in value and none has the value
/// of the ground; without it the value follows the tissue alone.
fn value(val: f32, vivid: f32, shade: Option<f32>) -> f32 {
    let lit = ((val - HIDE_IN.0) / (HIDE_IN.1 - HIDE_IN.0)).clamp(0.0, 1.0);
    let top = lerp(HIDE_VALUE.1, HIDE_VALUE.2, vivid);
    let Some(shade) = shade else {
        return lerp(HIDE_VALUE.0, top, lit);
    };
    let (dark, own) = SHADES;
    let pick = lerp(lit, shade, own);
    match pick < dark {
        true => lerp(HIDE_VALUE.0, VALUE_GAP.0, pick / dark),
        false => lerp(VALUE_GAP.1, top, (pick - dark) / (1.0 - dark)),
    }
}

/// Returns the linear colour a hide shows for a tissue of the linear `colour` on a species as bold
/// as `vivid`, of the `family` of its planet: the hue in degrees at which the band of hide hues of
/// the planet starts, and the dice of the species for its value. Its earth hue is placed in the
/// band, its saturation and its value brought into the natural ranges. A bold species keeps more
/// of its saturation and of its value, and a pale hide is cream, sand or grey. Without a family the
/// hue is kept.
pub fn natural(colour: [f32; 3], vivid: f32, family: Option<(f32, f32)>) -> [f32; 3] {
    let [hue, sat, val] = hsv(shown(colour));
    let (home, share) = earth(hue);
    let hue = family.map_or(hue, |(start, _)| start + BAND * place(home));
    let sat = sat * lerp(share, 1.0, vivid) * lerp(HIDE_SAT.0, HIDE_SAT.1, vivid);
    let sat = sat.min(lerp(HIDE_SAT_MOST.0, HIDE_SAT_MOST.1, vivid));
    let val = value(val, vivid, family.map(|(_, shade)| shade));
    let (hue, sat) = match family.is_some() && val >= VALUE_GAP.1 {
        true => (lerp(hue, PALE_HIDE.1, PALE_HIDE.2), sat.min(PALE_HIDE.0)),
        false => (hue, sat),
    };
    rgb([hue, sat, val]).map(|c| c.clamp(0.0, 1.0).powf(GAMMA))
}

/// Returns the linear colour of the keratin of a horn, a spike or a plate whose tissue has the
/// linear colour `own`, on a hide of the colour `ground`: tinted by the hide, pulled to an earth
/// hue, and never saturated.
pub fn keratin(own: [f32; 3], ground: [f32; 3]) -> [f32; 3] {
    let (body, most, kept) = KERATIN;
    let [hue, sat, val] = hsv(shown(mix(own, ground, body)));
    rgb([earth(hue).0, sat.min(most), val * kept]).map(|c| c.clamp(0.0, 1.0).powf(GAMMA))
}
