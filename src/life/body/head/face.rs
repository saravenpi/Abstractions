//! The face of a head: the profile of its skull seen from the side and from above, as shares of the
//! box of the head. A cranium sits high at the back, a muzzle is projected downwards and forwards
//! from it, a stop steps the bridge of the nose up to the forehead, cheekbones flare behind the eye,
//! and a lower jaw deepens from the chin to its angle under the hinge.
//!
//! A face follows from the kin of the head, the diet, the size of the animal and the dice of the
//! species. The head part carries it in the number it has where a taper keeps its tip: the kin in
//! the whole part, and in the fraction the share of the length the muzzle takes. Everything else is
//! drawn again from that number, so the builder of the body, the seat of what grows on the head and
//! the near skin all read the same face from the part alone.

use bevy::math::Vec3;

use super::kin::Kin;
use super::mouth::{beaked, jawed};
use super::shape::Shape;
use super::tune::{
    BEAK_TIP, BEAKED, BROWSER_TIP, CHEEK_VARY, DROP, FACE_GROWTH, FACE_RANGE, FACE_SIZE,
    GIRTH_VARY, GRAZER_TIP, HINGE, HINGE_LAST, HUNTER_TIP, JOWL, JOWLS, LIP, LIP_END, MASSETER,
    MUZZLE_RANGE, MUZZLE_VARY, NAPE, NAPE_LOW, RISE, RISE_LAST, STOP, STOP_VARY, TIP_MOST,
    TIP_VARY,
};
use crate::life::Guild;
use crate::life::body::fine::math::{ease, lerp};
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
}

/// Returns the factor the dice of the head numbered `code` draw for `salt`, from `1 - spread` to
/// `1 + spread`.
fn vary(code: f32, salt: u64, spread: f32) -> f32 {
    let roll = (child(u64::from(code.to_bits()), salt) >> 40) as f32 / (1u64 << 24) as f32;
    1.0 + spread * (2.0 * roll - 1.0)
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
        let broad = match guild {
            Guild::Grazer => GRAZER_TIP,
            Guild::Browser => BROWSER_TIP,
            Guild::Hunter | Guild::Ambusher => HUNTER_TIP,
            _ => 1.0,
        };
        let wide = tip[0] * broad * vary(code, 1, TIP_VARY);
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
        }
    }

    /// Returns the share along the head at which the lower jaw hinges, behind the eye: there the
    /// jaw is deepest and the cheekbones widest.
    pub fn hinge(&self) -> f32 {
        (self.muzzle + HINGE).min(HINGE_LAST)
    }

    /// Returns the height of the upper outline of the head at the share `t` of its length: the
    /// bridge of the nose, the stop, the forehead and the crown.
    pub fn crown(&self, t: f32) -> f32 {
        let reach = (self.muzzle + RISE).min(RISE_LAST);
        let nose = DROP + self.tip[1];
        let line = lerp(nose, 1.0, (t / reach).clamp(0.0, 1.0));
        let dip = match t < self.muzzle {
            true => (t / self.muzzle).max(0.0).powf(1.5),
            false => 1.0 - ease((t - self.muzzle) / (reach - self.muzzle)),
        };
        line - self.stop * STOP * (1.0 - nose) * dip
    }

    /// Returns the height of the lower outline of the head at the share `t` of its length: the
    /// chin, the jaw down to its angle under the hinge, and the throat behind it.
    pub fn chin(&self, t: f32) -> f32 {
        let (angle, nose) = (self.hinge(), DROP - self.tip[1]);
        match t < angle {
            true => lerp(nose, -1.0, (t / angle).max(0.0).powf(JOWL)),
            false => lerp(-1.0, NAPE_LOW, ease((t - angle) / (1.0 - angle))),
        }
    }

    /// Returns the height of the mouth line at the share `t` of the length of the head: from under
    /// the nose back to under the hinge of the jaw.
    pub fn lips(&self, t: f32) -> f32 {
        let from = DROP - LIP * self.tip[1];
        lerp(from, LIP_END, (t / self.hinge()).clamp(0.0, 1.0))
    }

    /// Returns the half width of the head at the share `t` of its length, over its half extent: the
    /// tip of the muzzle, the flare of the cheekbones and the narrower nape.
    pub fn wide(&self, t: f32) -> f32 {
        let arch = self.hinge();
        let from = 0.5 * self.muzzle;
        let wedge = (t / arch).clamp(0.0, 1.0);
        let grown = lerp(wedge, ease((t - from) / (arch - from)), self.cheek);
        let back = 1.0 - NAPE * ease((t - arch) / (1.0 - arch));
        lerp(self.tip[0], 1.0, grown) * back
    }
}
