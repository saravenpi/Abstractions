//! The face of a head: the profile of its skull seen from the side and from above, as shares of the
//! box of the head. A cranium sits high at the back, a muzzle is projected downwards and forwards
//! from it, a stop steps the bridge of the nose up to the forehead, cheekbones flare behind the eye,
//! and a lower jaw deepens from the chin to its angle under the hinge. The outlines are read in
//! `profile`, the masses that model them past a plain wedge in `relief`.
//!
//! A face follows from the kin of the head, the diet, the size of the animal and the dice of the
//! species. The head part carries it in the number it has where a taper keeps its tip: the kin in
//! the whole part, and in the fraction the share of the length the muzzle takes. Everything else is
//! drawn again from that number, so the builder of the body, the seat of what grows on the head and
//! the near skin all read the same face from the part alone.

use bevy::math::Vec3;

use super::kin::Kin;
use super::mouth::{beaked, jawed};
use super::relief::Relief;
use super::shape::Shape;
use super::tune::{
    BEAK_TIP, BEAKED, BROWSER_TIP, CHEEK_VARY, FACE_GROWTH, FACE_RANGE, FACE_SIZE, GIRTH_VARY,
    GRAZER_TIP, HUNTER_TIP, JOWLS, MASSETER, MUZZLE_RANGE, MUZZLE_VARY, STOP_VARY, TIP_MOST,
    TIP_VARY,
};
use crate::life::Guild;
use crate::life::body::fine::math::lerp;
use crate::life::body::make::Make;
use crate::universe::hash::child;

/// The face of one species.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    /// The plain skull of that kin.
    pub shape: Shape,
    /// Share of the length of the head the muzzle takes, from the nose to the eye.
    pub muzzle: f32,
    /// Width and depth of the tip of the muzzle over those of the head.
    pub tip: [f32; 2],
    /// How deep the stop is: 0 is a straight profile, under 0 a convex nose.
    pub stop: f32,
    /// How far the cheekbones flare out of a parallel muzzle, from 0 to 1.
    pub cheek: f32,
    /// Width and height of the head over those of its kin.
    pub girth: [f32; 2],
    /// The masses that model the skull past its outline.
    pub relief: Relief,
}

/// Returns the factor the dice of the head numbered `code` draw for `salt`, from `1 - spread` to
/// `1 + spread`.
pub(super) fn vary(code: f32, salt: u64, spread: f32) -> f32 {
    let roll = (child(u64::from(code.to_bits()), salt) >> 40) as f32 / (1u64 << 24) as f32;
    1.0 + spread * (2.0 * roll - 1.0)
}

/// Returns how much wider than its kin's the tip of the muzzle of a species that eats as `guild` is.
fn broad(guild: Guild) -> f32 {
    match guild {
        Guild::Grazer => GRAZER_TIP,
        Guild::Browser => BROWSER_TIP,
        Guild::Hunter | Guild::Ambusher => HUNTER_TIP,
        _ => 1.0,
    }
}

impl Face {
    /// Draws the head of the body in `m`, of plain length `length`, and returns its extent and the
    /// number its part carries. The muzzle grows with the size of the animal and the cranium does
    /// not, so a large animal has a longer face on a head that is no wider. The dice of the species
    /// draw its muzzle around the length its planet gives every animal (`Traits::snout`).
    pub fn draw(m: &mut Make, length: f32) -> (Vec3, f32) {
        let shape = m.kin.shape();
        let (long, share) = match beaked(m.guild) {
            true => (BEAKED.0 * shape.long, BEAKED.1),
            false => (shape.long, shape.muzzle),
        };
        let grown = (m.t.size / FACE_SIZE).powf(FACE_GROWTH);
        let base = length * long;
        let drawn = m.vary(MUZZLE_VARY) * m.t.snout;
        let muzzle = base * share * drawn * grown.clamp(FACE_RANGE.0, FACE_RANGE.1);
        let whole = muzzle + base * (1.0 - share);
        let code = f32::from(m.kin as u8) + (muzzle / whole).clamp(MUZZLE_RANGE.0, MUZZLE_RANGE.1);
        let face = Self::read(code, m.guild);
        let size = Vec3::new(
            base * shape.wide * face.girth[0],
            base * shape.deep * face.girth[1],
            whole,
        );
        (size, code)
    }

    /// Returns the face a head part numbered `code` carries on a species that eats as `guild`.
    pub fn read(code: f32, guild: Guild) -> Self {
        let shape = Kin::ALL[(code.max(0.0) as usize).min(Kin::ALL.len() - 1)].shape();
        let hunts = f32::from(u8::from(jawed(guild)));
        let tip = match beaked(guild) {
            true => BEAK_TIP,
            false => shape.tip,
        };
        let wide = tip[0] * broad(guild) * vary(code, 1, TIP_VARY);
        let cheek = shape.cheek + vary(code, 4, CHEEK_VARY) - 1.0 + MASSETER * hunts;
        Self {
            shape,
            muzzle: code.fract().clamp(MUZZLE_RANGE.0, MUZZLE_RANGE.1),
            tip: [
                wide.min(TIP_MOST[0]),
                (tip[1] * vary(code, 2, TIP_VARY)).min(TIP_MOST[1]),
            ],
            stop: shape.stop + vary(code, 3, STOP_VARY) - 1.0,
            cheek: cheek.clamp(0.0, 1.0),
            girth: [
                vary(code, 5, GIRTH_VARY) * lerp(1.0, JOWLS, hunts),
                vary(code, 6, GIRTH_VARY),
            ],
            relief: Relief::read(code, guild, &shape),
        }
    }
}
